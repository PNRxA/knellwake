//! Everything that is drawn. The look is described in `docs/STYLE.md`.
//!
//! The view knows no rules. The game tells it who stands where and what happens; the view moves limbs, cloth, light, blood and camera by itself.
//!
//! ```text
//! let mut view = View::new(&parent, Options::default())?;      // adds its nodes under `parent`
//! view.load_area("cloister")?;
//! let me = view.spawn(Kind::Warden(Outfit::plain(0)), pos, yaw);
//! view.follow(me);
//! // every frame:
//! view.place(me, pos, yaw);           // walking, running, standing follow from the motion
//! view.advance(delta);
//! // when something happens:
//! let lands_in = view.act(me, Act::LightA, 1.0);               // trail, dust and footwork are part of the act
//! view.hit(foe, dir, 1.0, true);                               // sparks, blood, flash, recoil, hit-stop, shake
//! view.kill(foe, Death::Burst, dir, 2.0);                      // the body belongs to the view from here on
//! let w = view.warn(Shape::Circle(2.4), at, yaw, 1.06);
//! ```
//!
//! Positions are metres: x right, z down the screen, y up. Yaw 0 looks down the screen (+z), positive turns to the right (+x).

pub mod area;
pub mod assets;
mod beast;
pub mod breaks;
pub mod clips;
pub mod cloth;
pub mod demo;
mod demo_harvest;
pub mod figure;
pub mod finds;
mod flora;
pub mod fx;
mod ground;
pub use ground::lay_down_brushes;
mod hens;
mod homes;
pub mod hud;
pub mod hud_flask;
pub mod lights;
mod mirror;
pub mod moves;
pub mod outfit;
mod over;
mod painter;
pub mod pose;
pub mod signpost;
pub mod talk;
pub mod topple;
mod warned;
pub mod ways;

use std::collections::BTreeMap;
use std::rc::Rc;

use godot::classes::environment::{AmbientSource, BgMode, ToneMapper};
use godot::classes::image::Format;
use godot::classes::rendering_server::{ShadowQuality, ViewportRenderInfo, ViewportRenderInfoType};
use godot::classes::texture_rect::{ExpandMode, StretchMode};
use godot::classes::{
    Camera3D, CanvasLayer, ColorRect, DirectionalLight3D, Environment, Image, ImageTexture,
    Material, MeshInstance3D, Node3D, RenderingServer, ShaderMaterial, SubViewport, TextureRect,
    WorldEnvironment, canvas_item, directional_light_3d, sub_viewport, viewport,
};
use godot::obj::{NewAlloc, NewGd};
use godot::prelude::*;

use area::Area;
use assets::{Assets, material};
use clips::Bone;
pub use figure::Kind;
use figure::{Event, Figure};
pub use fx::Shape;
use fx::{Fx, Seen, snap};
use lights::{CP, Hue, PPM, SP, Tables, YS};
pub use moves::Act;
pub use outfit::Outfit;

type V3 = Vector3;
/// Spare pixels round the picture for the sub-pixel remainder of the camera.
const EDGE: i32 = 4;
const PITCH: f32 = -39.7918;
/// The camera looks at the middle of the bodies, not at the feet.
const LIFT: f32 = 1.05;

pub type Id = u32;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Quality {
    /// no reflections, no shafts, small shadow map
    Low,
    /// shafts, no reflections
    Medium,
    #[default]
    High,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub quality: Quality,
    /// No white frames, capped contrast steps, no flicker.
    pub reduced_flash: bool,
    /// 0..1
    pub shake: f32,
    /// A thin pale line round the local warden.
    pub outline: bool,
    pub camera: Distance,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            quality: Quality::High,
            reduced_flash: false,
            shake: 1.0,
            outline: false,
            camera: Distance::Far,
        }
    }
}

/// How much of the world one sees. The pixels of the figures stay as they are, there are more of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Distance {
    /// 640 x 360
    Near,
    /// 800 x 450
    Middle,
    /// 960 x 540
    #[default]
    Far,
}

/// How a body leaves the world.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Death {
    /// comes apart where it stands
    Burst,
    /// flies, bounces, lies in one of five ways, then burns up
    Thrown,
    /// falls on the spot and burns up
    Fold,
    /// eaten by green fire on the spot (spells)
    Dissolve,
    /// the boss on his knees: his own death, then the wheel breaks
    Wheel,
}

/// Low-resolution size and magnification for a window. Near: the largest whole number that shows 640 x 360 or a little more, never less.
/// Else 800 x 450 or 960 x 540 (wider for wide windows): a whole number only where it is one, or as good as one.
pub fn fit(win: (i32, i32), camera: Distance) -> (i32, i32, f32) {
    let (w, h) = (win.0.max(640) as f32, win.1.max(360) as f32);
    let (bw, bh) = match camera {
        Distance::Near => (640.0, 360.0),
        Distance::Middle => (800.0, 450.0),
        Distance::Far => (960.0, 540.0),
    };
    let k = (w / bw).min(h / bh).max(1.0);
    let k = match camera {
        Distance::Near => k.floor(),
        _ if (k - k.round()).abs() < 0.04 * k => k.round(),
        _ => k,
    };
    let even = |a: f32| {
        let n = (a / k - 0.01).ceil() as i32;
        n + n % 2
    };
    (even(w), even(h), k)
}

/// Where the low-resolution picture lies in the window.
#[derive(Clone, Copy, Debug)]
struct Glass {
    /// world pixel in the corner of the picture
    org: Vector2,
    /// by so many pixels of the window it is moved: the sub-pixel remainder of the camera
    shift: Vector2,
    k: f32,
}
impl Glass {
    fn of(q: Vector2, k: f32, frac: Vector2) -> Self {
        // (Whole numbers stay on the pixels of the window. Else every edge moves as smoothly as the camera, or it would tremble.)
        let shift = frac * k;
        Self {
            org: q,
            shift: if k.fract() == 0.0 {
                shift.round()
            } else {
                shift
            },
            k,
        }
    }
    fn window(&self, q: Vector2) -> Vector2 {
        (q - Vector2::splat(EDGE as f32)) * self.k + self.shift
    }
    /// The point on the floor under a pixel of the window.
    fn floor(&self, p: Vector2) -> V3 {
        let q = (p - self.shift) / self.k + Vector2::splat(EDGE as f32) + self.org;
        V3::new(q.x / PPM, 0.0, q.y / (PPM * SP))
    }
}

pub struct View {
    /// Footfalls of the last frames, for the ear: where, and whether in water. The game takes them out.
    pub steps: Vec<(V3, bool)>,
    pub opts: Options,
    /// how many threads paint the ground; `None`: as many as the machine can spare
    pub painters: Option<usize>,
    /// The area one is likely to go to next: its ground is painted while one still walks towards the way out.
    /// several may be asked for in one frame: what is chosen in the list, and a way out close by
    ahead: Vec<(String, ground::Studio)>,
    /// The followed figure is looked at in a menu: no friend stands before it.
    pub mirrored: bool,
    pub fx: Fx,
    pub time: f32,
    /// Frames until what the last map needed is forgotten: its nodes go at the end of a frame.
    stale: u8,
    /// Stands in a menu, turned like this.
    pub model: Option<(Id, f32)>,
    /// Time of `turntable`.
    turned: f32,
    pub area: Option<Area>,
    pub assets: Rc<Assets>,
    figures: BTreeMap<Id, Figure>,
    next: Id,
    me: Option<Id>,
    vp: Gd<SubViewport>,
    stage: Gd<Node3D>,
    cam: Gd<Camera3D>,
    resolve: Gd<ShaderMaterial>,
    screen: Gd<TextureRect>,
    layer: Gd<CanvasLayer>,
    tables: Tables,
    tiles_tex: Option<Gd<ImageTexture>>,
    lights_tex: Option<Gd<ImageTexture>>,
    mirror_tex: Option<Gd<ImageTexture>>,
    size: (i32, i32),
    win: (i32, i32),
    scale: f32,
    /// enlarges by what is not a whole number
    sharp: Gd<ShaderMaterial>,
    /// camera: where it wants to be, where it is, speed
    goal: V3,
    look: V3,
    vel: V3,
    centre: V3,
    /// world pixel in the upper left corner of the low-resolution picture
    org: Vector2,
    /// shift of the shown picture in window pixels
    shift: Vector2,
    slow: f32,
    last_white: f32,
    count: bool,
    fades: Vec<(Id, f32)>,
    /// nets between two figures
    nets: Vec<(Id, Id)>,
    /// who sings, and whom that holds upright
    choir: (Vec<Id>, Vec<Id>),
}

impl View {
    pub fn new(parent: &Gd<Node>, opts: Options) -> Result<Self, String> {
        let assets = Assets::load()?;
        let mut parent = parent.clone();
        let mut vp = SubViewport::new_alloc();
        vp.set_use_own_world_3d(true);
        vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
        vp.set_msaa_3d(viewport::Msaa::DISABLED);
        vp.set_screen_space_aa(viewport::ScreenSpaceAa::DISABLED);
        vp.set_use_debanding(false);
        parent.add_child(&vp);
        let mut stage = Node3D::new_alloc();
        vp.add_child(&stage);
        RenderingServer::singleton()
            .directional_soft_shadow_filter_set_quality(ShadowQuality::HARD);
        let mut cam = Camera3D::new_alloc();
        cam.set_projection(godot::classes::camera_3d::ProjectionType::ORTHOGONAL);
        cam.set_near(0.05);
        cam.set_far(44.0);
        stage.add_child(&cam);
        cam.set_current(true);
        let mut env = Environment::new_gd();
        env.set_background(BgMode::COLOR);
        env.set_bg_color(Color::BLACK);
        env.set_ambient_source(AmbientSource::DISABLED);
        env.set_tonemapper(ToneMapper::LINEAR);
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&env);
        stage.add_child(&we);
        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_shadow(true);
        sun.set_shadow_mode(directional_light_3d::ShadowMode::ORTHOGONAL);
        sun.set_param(godot::classes::light_3d::Param::SHADOW_MAX_DISTANCE, 44.0);
        sun.set_param(godot::classes::light_3d::Param::SHADOW_BLUR, 0.0);
        sun.set_param(godot::classes::light_3d::Param::SHADOW_BIAS, 0.02);
        sun.set_param(godot::classes::light_3d::Param::SHADOW_NORMAL_BIAS, 0.2);
        sun.set_name("Sun");
        stage.add_child(&sun);
        sun.look_at_from_position(V3::new(-0.42, 0.78, -0.46), V3::ZERO);
        let mut resolve = material("resolve", &[("ramps", assets.ramps_tex.to_variant())]);
        resolve.set_render_priority(100);
        let mut q = MeshInstance3D::new_alloc();
        q.set_mesh(&assets.quad);
        q.set_material_override(&resolve);
        q.set_extra_cull_margin(16000.0);
        cam.add_child(&q);
        q.set_position(V3::new(0.0, 0.0, -5.0));
        let mut layer = CanvasLayer::new_alloc();
        layer.set_layer(0);
        parent.add_child(&layer);
        let mut bg = ColorRect::new_alloc();
        bg.set_color(Color::BLACK);
        bg.set_size(Vector2::new(8000.0, 5000.0));
        layer.add_child(&bg);
        let mut screen = TextureRect::new_alloc();
        if let Some(t) = vp.get_texture() {
            screen.set_texture(&t);
        }
        screen.set_texture_filter(canvas_item::TextureFilter::NEAREST);
        screen.set_expand_mode(ExpandMode::IGNORE_SIZE);
        screen.set_stretch_mode(StretchMode::SCALE);
        layer.add_child(&screen);
        let fx = Fx::new(&assets, &stage);
        let mut v = Self {
            steps: Vec::new(),
            opts,
            fx,
            time: 0.0,
            stale: 0,
            model: None,
            turned: 0.0,
            area: None,
            assets,
            figures: BTreeMap::new(),
            next: 1,
            me: None,
            vp,
            stage,
            cam,
            resolve,
            screen,
            layer,
            tables: Tables::default(),
            tiles_tex: None,
            lights_tex: None,
            mirror_tex: None,
            size: (0, 0),
            win: (1280, 720),
            scale: 1.0,
            sharp: material("sharp", &[("edge", (EDGE as f32).to_variant())]),
            goal: V3::ZERO,
            look: V3::ZERO,
            vel: V3::ZERO,
            centre: V3::ZERO,
            org: Vector2::ZERO,
            shift: Vector2::ZERO,
            slow: 0.0,
            last_white: -1.0,
            count: false,
            fades: Vec::new(),
            painters: None,
            ahead: vec![],
            mirrored: false,
            nets: vec![],
            choir: (vec![], vec![]),
        };
        v.resize((1280, 720));
        v.set_options(opts);
        Ok(v)
    }

    /// Who is carried on a back goes where that back goes; and nine rooks that remember leave when somebody comes.
    fn pair_up(&mut self) {
        let riders = self.figures.iter().filter(|x| !x.1.dead);
        let on: Vec<(Id, Id)> = riders.filter_map(|(id, f)| Some((*id, f.rides?))).collect();
        for (id, f) in &mut self.figures {
            f.bears = on.iter().any(|x| x.1 == *id);
        }
        for (id, by) in on {
            let Some(b) = self.figures.get(&by) else {
                continue;
            };
            let (mut p, yaw) = (b.pose.pos, b.pose.yaw);
            let up = b.pose.bone(Bone::Chest).origin.y - 1.36;
            p -= V3::new(yaw.sin(), 0.0, yaw.cos()) * 0.31;
            // (looking over the left shoulder)
            p += V3::new(yaw.cos(), 0.0, -yaw.sin()) * 0.17;
            if let Some(f) = self.figures.get_mut(&id) {
                f.pose.pos = p;
                f.pose.yaw = yaw;
                f.pose.hips_offset = V3::new(0.0, 0.78 + up.clamp(-0.4, 0.2), 0.0);
            }
        }
        let wardens = self.figures.values().filter(|f| f.kind.is_warden());
        let wardens: Vec<V3> = wardens.map(|f| f.pose.pos).collect();
        for f in self.figures.values_mut() {
            let p = f.pose.pos;
            let come = |w: &V3| w.distance_to(p) < 6.0;
            if f.kind == Kind::NineRooks && f.posed && f.visible && wardens.iter().any(come) {
                self.fx.rooks(p + V3::UP * 0.9, 9, true);
                f.show(false);
            }
        }
    }
    // --- the stage ---------------------------------------------------------------------------------------------------------------------
    /// Tell the view the size of the window, in real pixels.
    pub fn resize(&mut self, win: (i32, i32)) {
        let same = std::mem::replace(&mut self.win, win) == win;
        let (w, h, k) = fit(win, self.opts.camera);
        if !same || (w, h) != self.size || k != self.scale {
            self.size = (w, h);
            self.scale = k;
            self.vp.set_size(Vector2i::new(w + EDGE * 2, h + EDGE * 2));
            self.cam.set_size((h + EDGE * 2) as f32 / PPM);
            let whole = k.fract() == 0.0;
            let sharp = (!whole).then(|| self.sharp.clone().upcast::<Material>());
            self.screen.set_material(sharp.as_ref());
            self.screen.set_texture_filter(if whole {
                canvas_item::TextureFilter::NEAREST
            } else {
                canvas_item::TextureFilter::LINEAR
            });
            let all = if whole {
                Vector2::new((w + EDGE * 2) as f32, (h + EDGE * 2) as f32) * k
            } else {
                self.window()
            };
            self.screen.set_size(all);
            self.tiles_tex = None;
            self.mirror_tex = None;
        }
    }
    /// So many pixels of the window one of the world is.
    pub fn magnified(&self) -> f32 {
        self.scale
    }
    /// The same if one stood near: texts and gauges go by that, however far away the camera is.
    pub fn plain(&self) -> i32 {
        fit(self.win, Distance::Near).2 as i32
    }
    /// The size of the window, or the smallest one that is drawn for.
    pub fn window(&self) -> Vector2 {
        Vector2::new(self.win.0.max(640) as f32, self.win.1.max(360) as f32)
    }
    pub fn set_options(&mut self, o: Options) {
        self.opts = o;
        self.resize(self.win);
        let own = match o.camera {
            Distance::Near => 0.40,
            Distance::Middle => 0.55,
            Distance::Far => 0.70,
        };
        self.resolve
            .set_shader_parameter("own_line", &own.to_variant());
        self.fx.soft = o.reduced_flash;
        let calm = f32::from(u8::from(o.reduced_flash));
        self.fx
            .warn_mat
            .set_shader_parameter("calm", &calm.to_variant());
        let on = |b: bool| b.to_variant();
        self.resolve
            .set_shader_parameter("reflections", &on(o.quality == Quality::High));
        self.resolve
            .set_shader_parameter("shafts", &on(o.quality != Quality::Low));
        self.resolve
            .set_shader_parameter("hero_line", &on(o.outline));
        self.fx.budget = match o.quality {
            Quality::Low => 350,
            Quality::Medium => 650,
            Quality::High => 900,
        };
        let px = if o.quality == Quality::Low {
            2048
        } else {
            4096
        };
        RenderingServer::singleton().directional_shadow_atlas_set_size(px, true);
    }
    pub fn load_area(&mut self, name: &str) -> Result<(), String> {
        if let Some(a) = self.area.take() {
            a.free();
        }
        // (What has been begun for some other area is of no use any more.)
        let mut all = std::mem::take(&mut self.ahead).into_iter();
        let ahead = all.find(|x| x.0 == name).map(|x| x.1);
        drop(all);
        let a = Area::load(
            &self.assets,
            name,
            (self.painters, ahead),
            &mut self.stage,
            &mut self.resolve,
            &mut self.fx.mark_mat,
        )?;
        self.fx.ground = a.desc.walk.clone();
        self.fx.daylight(a.open_land());
        self.area = Some(a);
        self.stale = 3;
        Ok(())
    }
    /// Half the width and half the depth of the picture, in metres.
    fn half(&self) -> (f32, f32) {
        (
            self.size.0 as f32 / 2.0 / PPM,
            self.size.1 as f32 / 2.0 / (PPM * SP),
        )
    }
    /// Somebody comes near a way to this area, and would stand at `at` there. Call it as long as that is so.
    pub fn prepare(&mut self, name: &str, at: V3) {
        // (The last one is what was asked for last.)
        const AHEAD: usize = 3;
        let new = match self.ahead.iter().position(|x| x.0 == name) {
            Some(i) => self.ahead.remove(i),
            None => (name.to_owned(), area::studio_of(&self.assets, name)),
        };
        if self.ahead.len() >= AHEAD {
            self.ahead.remove(0);
        }
        self.ahead.push(new);
        let half = self.half();
        if let Some((_, s)) = self.ahead.last_mut() {
            // (Whether there are trees nobody has read yet: a row more does no harm.)
            s.look_ahead((at.x, at.z), half, area::CROWNS);
        }
    }
    /// How high the sea stands, 0..=1, and whether it is about to turn (`Some(true)`: to rise). Every frame, where there is a tide.
    pub fn tide(&mut self, level: f32, turns: Option<bool>) {
        if let Some(a) = &mut self.area {
            a.tide(level, turns);
        }
    }
    /// The nets that hang between two Netmenders now, all of them. A pair that is missing lets its net fall.
    pub fn nets(&mut self, pairs: &[(Id, Id)]) {
        self.nets.clear();
        self.nets.extend_from_slice(pairs);
    }
    /// Those who sing now and those who cannot die while they do, all of them. A thread goes to each from the singer nearest to it,
    /// so that one sees whom to silence.
    pub fn choir(&mut self, singers: &[Id], kept: &[Id]) {
        self.choir = (singers.to_vec(), kept.to_vec());
    }
    fn hold_choir(&mut self) {
        let head = |id: &Id| {
            let f = self.figures.get(id).filter(|f| !f.dead && f.visible)?;
            Some(f.bone(clips::Bone::Head).origin + V3::UP * 0.36)
        };
        let singers: Vec<V3> = self.choir.0.iter().filter_map(head).collect();
        let mut threads = vec![];
        for id in self.choir.1.iter().filter(|i| !self.choir.0.contains(i)) {
            let Some(to) = head(id) else { continue };
            let near = singers
                .iter()
                .min_by(|a, b| a.distance_to(to).total_cmp(&b.distance_to(to)));
            if let Some(from) = near {
                threads.push((*from, to, *id as f32 * 0.37));
            }
        }
        for (from, to, seed) in threads {
            self.fx.song(from, to, self.time, seed);
        }
    }
    fn hold_nets(&mut self) {
        for f in self.figures.values_mut() {
            f.net = None;
        }
        for (a, b) in &self.nets {
            let live = |i| self.figures.get(i).filter(|f| !f.dead);
            let Some((x, y)) = live(a).zip(live(b)) else {
                continue;
            };
            let (p, q) = (x.pose.pos, y.pose.pos);
            self.fx.net((*a, *b), x.net_hand(), y.net_hand());
            for (i, to) in [(a, q), (b, p)] {
                if let Some(f) = self.figures.get_mut(i) {
                    f.net = Some(to);
                }
            }
        }
    }
    /// Stop drawing the world (menus, or fast-forward in the review scenes).
    pub fn set_drawn(&mut self, on: bool) {
        self.vp.set_update_mode(if on {
            sub_viewport::UpdateMode::ALWAYS
        } else {
            sub_viewport::UpdateMode::DISABLED
        });
    }

    // --- figures -----------------------------------------------------------------------------------------------------------------------
    pub fn spawn(&mut self, kind: Kind, pos: V3, yaw: f32) -> Id {
        let id = self.next;
        self.next += 1;
        // numbers that tell neighbours apart; 0..3 stay with the wardens
        let mut f = Figure::new(
            &self.assets,
            kind,
            (id as usize * 5 + 4) % 127,
            &mut self.stage,
        );
        f.pose.pos = pos;
        f.pose.yaw = yaw;
        f.advance(0.0, &mut Vec::new());
        self.figures.insert(id, f);
        id
    }
    /// A warden puts on other things, whatever they are doing.
    pub fn dress(&mut self, id: Id, o: Outfit) {
        if let Some(f) = self.figures.get_mut(&id) {
            f.dress(o);
        }
    }
    pub fn despawn(&mut self, id: Id) {
        if let Some(f) = self.figures.remove(&id) {
            f.free();
        }
        if self.me == Some(id) {
            self.me = None;
        }
    }
    /// Everybody leaves.
    pub fn clear(&mut self) {
        self.fades.clear();
        for f in std::mem::take(&mut self.figures).into_values() {
            f.free();
        }
        self.me = None;
    }
    /// How many bodies there are, the dying included.
    pub fn bodies(&self) -> usize {
        self.figures.len()
    }
    pub fn figure(&self, id: Id) -> Option<&Figure> {
        self.figures.get(&id)
    }
    pub fn figure_mut(&mut self, id: Id) -> Option<&mut Figure> {
        self.figures.get_mut(&id)
    }
    /// The game's position for this frame. Ignored for bodies.
    pub fn place(&mut self, id: Id, pos: V3, yaw: f32) {
        if let Some(f) = self.figures.get_mut(&id).filter(|f| !f.dead) {
            f.pose.pos = pos;
            f.pose.yaw = yaw;
        }
    }
    /// Start an action. Returns the seconds until its blow lands, so that game and picture agree.
    /// A thing on the ground, the first of these that is drawn; none if none of them is.
    pub fn prop(&mut self, names: &[&str], at: V3, yaw: f32) -> Option<Gd<MeshInstance3D>> {
        let there = |n: &&&str| {
            godot::classes::FileAccess::file_exists(&format!("{}mesh/{n}.kmsh", assets::GEN))
        };
        let name = names.iter().find(there)?;
        let mut m = self.assets.named(name, 20.0, 7);
        self.stage.add_child(&m);
        m.set_transform(Transform3D::new(Basis::from_axis_angle(V3::UP, yaw), at));
        Some(m)
    }

    pub fn act(&mut self, id: Id, act: Act, rate: f32) -> f32 {
        if let Some(f) = self.figures.get_mut(&id).filter(|f| !f.dead) {
            f.play(act, rate);
        }
        moves::get(act).contact / rate
    }
    /// The running action lands in `secs` seconds from now, or goes on at `rate` when it has landed.
    pub fn pace(&mut self, id: Id, secs: f32, rate: f32) {
        if let Some(f) = self.figures.get_mut(&id).filter(|f| !f.dead)
            && let Some((act, t, _)) = f.act
        {
            let left = moves::get(act).contact - t;
            let k = if left > 0.0 && secs > 0.0 {
                (left / secs).clamp(0.05, 8.0)
            } else {
                rate
            };
            f.pace(k);
        }
    }
    /// Gates of the area by index: one bit for each that is open. `now`: without the way down.
    pub fn gates(&mut self, open: u32, now: bool) {
        if let Some(a) = &mut self.area {
            a.open(open, now);
        }
    }
    /// The doors to other maps: the wall, where one stands before it, how it stands. Every frame.
    pub fn ways(&mut self, all: &[([f32; 5], [f32; 2], ways::Door)]) {
        if let Some(a) = &mut self.area {
            a.ways(all);
        }
    }
    /// Break off what the figure is doing.
    pub fn settle(&mut self, id: Id) {
        if let Some(f) = self.figures.get_mut(&id) {
            f.stop();
        }
    }
    /// The head follows another figure.
    pub fn watch(&mut self, id: Id, other: Option<Id>) {
        let p = other.and_then(|o| self.figures.get(&o)).map(|f| f.pose.pos);
        if let Some(f) = self.figures.get_mut(&id) {
            f.look_at(p);
        }
    }

    // --- blows -------------------------------------------------------------------------------------------------------------------------
    /// A blow lands on a figure. power: 1 light, 2 heavy, 3 finisher. `mine` = the local player struck or was struck: hit-stop and full shake.
    pub fn hit(&mut self, id: Id, dir: V3, power: f32, mine: bool) {
        let Some(f) = self.figures.get_mut(&id) else {
            return;
        };
        let boss = f.kind.is_boss();
        // white is for one figure at a time; when a blow hits many, the others only light up
        let white = self.time - self.last_white > 0.12;
        if white {
            self.last_white = self.time;
        }
        f.flash(white);
        f.pose.recoil(dir, power * if boss { 0.4 } else { 1.0 });
        let p = f.center() - dir * (0.25 * f.scale());
        let had = self.fx.trauma;
        let made = f.is_made();
        self.fx.impact(p, dir, power, !made);
        if f.kind.of_the_sea() {
            self.fx.splash(p, 6 + (3.0 * power) as usize, 0.2, 2.4);
        } else if made {
            self.fx
                .straw(p, 5 + (4.0 * power) as usize, 2.4 + power, dir * 0.8);
        }
        if mine {
            let stop = [0.05, 0.10, 0.18][((power as usize).max(1) - 1).min(2)];
            self.hitstop(&[id], stop);
        } else {
            self.fx.trauma = had + (self.fx.trauma - had) * 0.3;
        }
    }
    /// The same for the third and further ones of one blow: they feel it, but the picture stays readable.
    pub fn graze(&mut self, id: Id, dir: V3, power: f32) {
        if let Some(f) = self.figures.get_mut(&id) {
            f.flash(false);
            f.pose.recoil(dir, power);
            let p = f.center() - dir * 0.25;
            self.fx.graze(p, dir);
        }
    }
    /// Freeze the local warden and these figures for a moment; effects creep on.
    pub fn hitstop(&mut self, ids: &[Id], sec: f32) {
        for id in ids.iter().copied().chain(self.me) {
            if let Some(f) = self.figures.get_mut(&id) {
                f.freeze = f.freeze.max(sec);
            }
        }
        self.slow = self.slow.max(sec);
    }
    pub fn clang(&mut self, id: Id, dir: V3) {
        if let Some(f) = self.figures.get_mut(&id) {
            f.pose.recoil(dir, 0.6);
            let p = f.center() - dir * 0.45;
            self.fx.clang(p, dir);
        }
    }
    /// The figure dies; the view owns what is left and clears it away. The id becomes invalid for the game.
    pub fn kill(&mut self, id: Id, how: Death, dir: V3, power: f32) {
        let Some(f) = self.figures.get_mut(&id).filter(|f| !f.dead) else {
            return;
        };
        f.dead = true;
        f.look_at(None);
        // what is made falls to pieces; the horse sinks down first
        let how = match (f.is_made(), f.kind) {
            (true, Kind::OldHarrow) => {
                f.play(Act::HarrowFall, 1.0);
                self.fades.push((id, 2.6));
                return;
            }
            (true, Kind::NestRoot) => {
                f.play(Act::Split, 1.0);
                self.fades.push((id, 1.5));
                // the whole tree feels it: twigs and must come down, some of her brood go up
                let at = f.pose.pos;
                let mother = |f: &&Figure| f.kind == Kind::MotherRook && !f.dead;
                let nest = self.figures.values().find(mother).map(|f| f.pose.pos);
                if let Some(p) = nest.filter(|p| p.distance_to(at) < 26.0) {
                    self.fx.straw(p + V3::UP * 4.2, 26, 1.6, V3::ZERO);
                    self.fx.rooks(p + V3::UP * 3.4, 6, true);
                    self.fx.tremor(p, 4.5, 0.7);
                    let much = if self.opts.reduced_flash { 0.2 } else { 0.55 };
                    self.fx.trauma = self.fx.trauma.max(much);
                }
                return;
            }
            (true, _) if how != Death::Dissolve => Death::Burst,
            _ => how,
        };
        match how {
            Death::Burst => {
                self.fx.burst(f, dir, power);
                f.show(false);
                self.fades.push((id, 0.0));
            }
            Death::Thrown => {
                let r = &mut self.fx.rng;
                let (style, spin) = (r.below(5), r.range(-0.9, 0.9));
                let up = 3.6 + power * r.range(0.6, 1.2);
                f.throw(dir, 2.2 + power * 1.7, up, spin, style, &mut |a, b| {
                    r.range(a, b)
                });
                self.fades.push((id, 1.5));
            }
            Death::Fold => {
                f.play(Act::Collapse, 1.0);
                self.fades.push((id, 1.6));
            }
            Death::Dissolve => {
                f.play(Act::Stagger, 0.6);
                f.act = None;
                f.fade = Some((0.0, -1.7));
                let c = f.center();
                let soul = self.assets.ramp.soul;
                self.fx.sparks(c, V3::UP, 14, 5.0, soul, 1.0);
                self.fades.push((id, 0.7));
            }
            Death::Wheel => {
                if let Some(x) = f.wheel_at() {
                    self.fx.break_wheel(x);
                }
                f.play(Act::WheelDeath, 1.0);
                self.fades.push((id, 3.2));
            }
        }
    }

    // --- spells, warnings, loot ----------------------------------------------------------------------------------------------------------
    pub fn warn(&mut self, shape: Shape, at: V3, yaw: f32, dur: f32) -> u32 {
        self.fx.warn(shape, at, yaw, dur)
    }
    /// Gathers in the left hand for `dur` seconds.
    pub fn charge(&mut self, id: Id, dur: f32) {
        if let Some(f) = self.figures.get(&id) {
            self.fx.charge(id, f.bone(Bone::HandL).origin, dur);
        }
    }
    /// Where a spell leaves the hand.
    pub fn muzzle(&self, id: Id) -> V3 {
        self.figures.get(&id).map_or(V3::ZERO, |f| {
            let hand = if f.kind == Kind::Candler {
                Bone::HandR
            } else {
                Bone::HandL
            };
            f.bone(hand).origin
        })
    }

    // --- camera ------------------------------------------------------------------------------------------------------------------------
    /// The local warden: the camera follows, a soft light goes along, hit-stops count.
    pub fn follow(&mut self, id: Id) {
        self.me = Some(id);
        if let Some(f) = self.figures.get_mut(&id) {
            f.mark_local(&mut self.stage);
            self.goal = f.pose.pos;
            self.look = f.pose.pos;
            self.vel = V3::ZERO;
        }
    }
    /// Where the followed figure is.
    pub fn hero_at(&self) -> Option<V3> {
        self.me
            .and_then(|m| self.figures.get(&m))
            .map(|f| f.pose.pos)
    }
    /// What the camera should frame this frame (hero, or a point between hero and boss). Without a call it is the followed figure.
    pub fn frame(&mut self, at: V3) {
        self.goal = at;
    }
    /// The place in the middle of the picture.
    pub fn middle(&self) -> V3 {
        self.goal
    }
    /// Jump there without gliding (a door, a new area).
    pub fn cut_to(&mut self, at: V3) {
        (self.goal, self.look, self.vel) = (at, at, V3::ZERO);
    }
    /// How many places of the act have their tables laid again, 0..=8: as many candles burn on the hearse in the gatehouse.
    pub fn tables(&mut self, places: u8) {
        if let Some(a) = &mut self.area {
            a.tables = places;
        }
    }
    /// How far the roof of the Rowan Inn has been mended, 0..=7: beams, laths, thatch, a wreath.
    pub fn mended(&mut self, steps: u8) {
        if let Some(a) = &mut self.area {
            a.mended(steps);
        }
    }
    /// A barrel that rolls towards `yaw`, every frame; it throws up water or dust by what lies under it. `Fx::barrel_end` takes it away.
    pub fn barrel(&mut self, id: u32, at: V3, yaw: f32) {
        let wet = self.area.as_ref().is_some_and(|a| a.wetness(at) == 2);
        self.fx.barrel(id, at, yaw, wet);
    }
    /// The walls of books of the area, every frame, all of them in the same order: they stand, creak and fall, or lie.
    pub fn walls(&mut self, all: &[topple::Wall]) {
        if let Some(a) = &mut self.area {
            a.walls(all);
        }
    }
    /// A thing that breaks (by its number in the area) holds `left` blows more. `dir`: it was struck that way just now;
    /// nobody has seen it: `None`. Says what kind it is, if something has changed.
    pub fn broke(&mut self, thing: usize, left: u8, dir: Option<V3>) -> Option<String> {
        let a = self.area.as_mut()?;
        a.broke(&mut self.fx, thing, left, dir).map(str::to_owned)
    }
    /// How many there are here; and all of them whole again.
    pub fn breakable(&self) -> usize {
        self.area.as_ref().map_or(0, area::Area::breakable)
    }
    pub fn mend(&mut self) {
        if let Some(a) = &mut self.area {
            a.mend();
        }
    }
    pub fn shake(&mut self, trauma: f32) {
        self.fx.trauma = (self.fx.trauma + trauma).min(1.0);
    }
    /// World -> window pixels, for text and bars. Moves with the picture, so nothing swims.
    pub fn to_window(&self, p: V3) -> Vector2 {
        self.glass().window(self.to_picture(p).round())
    }
    /// Window pixels -> the point on the floor under them.
    pub fn to_floor(&self, p: Vector2) -> V3 {
        self.glass().floor(p)
    }
    fn glass(&self) -> Glass {
        Glass {
            org: self.org,
            shift: self.shift,
            k: self.scale,
        }
    }
    /// The low-resolution picture itself, for portraits cut out of the living scene.
    pub fn picture(&self) -> Option<Gd<godot::classes::ViewportTexture>> {
        self.vp.get_texture()
    }
    /// How large it is.
    pub fn picture_size(&self) -> Vector2 {
        let (w, h) = (self.size.0 + EDGE * 2, self.size.1 + EDGE * 2);
        Vector2::new(w as f32, h as f32)
    }
    /// The middle of somebody's face in the world.
    pub fn face_of(&self, id: Id) -> Option<V3> {
        let f = self.figure(id)?;
        let up = V3::new(0.0, 0.06, 0.0);
        Some(f.bone(clips::Bone::Head).origin + if f.is_made() { V3::ZERO } else { up })
    }
    /// Position in the low-resolution picture.
    pub fn to_picture(&self, p: V3) -> Vector2 {
        let q = lights::project([p.x, p.y, p.z], [self.org.x, self.org.y]);
        Vector2::new(q[0], q[1])
    }

    fn move_camera(&mut self, dt: f32) {
        // critically damped: starts and stops softly, never overshoots
        let w = 7.0;
        let n = (dt / 0.008).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            self.vel += ((self.goal - self.look) * (w * w) - self.vel * (2.0 * w)) * h;
            self.look += self.vel * h;
        }
        let calm = if self.opts.reduced_flash { 0.5 } else { 1.0 };
        let s = self.fx.trauma * self.fx.trauma * self.opts.shake * calm;
        let q = (self.time * 30.0).floor();
        let fx = self.look.x * PPM + (q * 2.7).sin() * s * 5.0;
        let fy = (LIFT * YS * CP - self.look.z * SP) * PPM + (q * 3.9 + 1.0).cos() * s * 5.0;
        // whole pixels for the world, the rest moves the enlarged picture
        let (ix, iy) = (fx.round(), fy.round());
        let b = Basis::from_axis_angle(V3::RIGHT, PITCH.to_radians());
        // the eye keeps its distance from the floor it looks at, wherever in the area that is
        let away = 22.0 + (self.look.z * CP).round();
        self.cam
            .set_global_transform(Transform3D::new(b, b * V3::new(ix / PPM, iy / PPM, away)));
        self.centre = V3::new(ix / PPM, 0.0, -iy / PPM / SP);
        let (w, h) = (self.size.0 + EDGE * 2, self.size.1 + EDGE * 2);
        self.org = Vector2::new(ix - w as f32 / 2.0, -iy - h as f32 / 2.0);
        let k = self.scale;
        self.shift = Glass::of(self.org, k, Vector2::new(ix - fx, fy - iy)).shift;
        if k.fract() == 0.0 {
            self.screen
                .set_position(self.shift - Vector2::splat(EDGE as f32) * k);
        } else {
            // (A picture that covers the window lies on whole pixels; what is left over goes to the shader.)
            self.screen.set_position(Vector2::ZERO);
            for (name, v) in [
                ("glass", self.window().to_variant()),
                ("shift", self.shift.to_variant()),
                ("k", k.to_variant()),
            ] {
                self.sharp.set_shader_parameter(name, &v);
            }
        }
    }

    /// Whoever burns, burns: flames over the straw.
    fn fires(&mut self) {
        for (id, f) in self
            .figures
            .iter()
            .filter(|x| x.1.visible && x.1.lit && x.1.is_made())
        {
            let s = *id as f32 * 0.31;
            let c = f.center();
            if f.kind == Kind::OldHarrow {
                // While he gathers for the lanes of fire they are to be seen, not his own flames.
                let gathers =
                    matches!(f.act, Some((Act::Blaze, t, _)) if t < moves::get(Act::Blaze).contact);
                if gathers {
                    self.fx.blaze(c + V3::new(0.0, 0.9, 0.0), 0.4, 0.6, 5, s);
                    self.fx
                        .light(c + V3::new(0.0, 0.6, 0.8), 3.0, 1.4, Hue::Candle, true);
                    continue;
                }
                let h = f.bone(Bone::Hips).origin;
                self.fx.blaze(c + V3::new(0.0, 0.45, 0.0), 0.8, 1.05, 9, s);
                self.fx
                    .blaze(h + V3::new(0.0, 0.45, 0.0), 0.75, 0.85, 8, s + 0.5);
                let n = f.bone(Bone::Head).origin;
                self.fx.blaze(
                    n.lerp(c, 0.5) + V3::new(0.0, 0.3, 0.0),
                    0.35,
                    0.7,
                    3,
                    s + 0.2,
                );
                self.fx
                    .light(c + V3::new(0.0, 0.6, 0.8), 5.2, 2.2, Hue::Candle, true);
            } else {
                self.fx.blaze(c, f.radius(), 0.55, 3, s);
                self.fx.light(c, 2.4, 1.3, Hue::Candle, false);
            }
        }
    }
    /// Whoever is larger than the warden and stands before them is half-drawn where he covers them.
    fn veil(&mut self, hero: Option<V3>) {
        let Some(h) = hero else { return };
        // World pixels, as in the shader.
        let at = |p: V3| Vector2::new(p.x, p.y * 1.2 * 0.768_375 - p.z * SP) * PPM;
        let mid = at(h + V3::new(0.0, 0.9, 0.0));
        let size = 34.0;
        self.assets
            .figure
            .clone()
            .set_shader_parameter("hole", &V3::new(mid.x, mid.y, size).to_variant());
        let me = self.me;
        for (id, f) in &mut self.figures {
            let large = f.radius() > 0.55 || f.bone(Bone::Head).origin.y > 2.15;
            let before = f.pose.pos.z > h.z - 0.2 && f.pose.pos.z < h.z + 5.0;
            let near = (f.pose.pos.x - h.x).abs() < f.radius() + 1.3;
            // (Never the living: a friend is no wall.)
            let foe = !f.kind.is_warden() && !f.kind.is_friend();
            f.veil(Some(*id) != me && foe && large && before && near);
            let close = f.pose.pos.distance_to(h) < 2.0;
            f.tuck(self.mirrored && close && Some(*id) != me && !foe);
        }
    }
    /// Crowns must not hide the hero nor whoever stands near them.
    fn part_leaves(&mut self, hero: Option<V3>) {
        let Some((h, a)) = hero.zip(self.area.as_mut()) else {
            return;
        };
        let mut near: Vec<(f32, Vector4)> = self
            .figures
            .iter()
            .filter(|(id, f)| !f.dead && f.visible && Some(**id) != self.me)
            .map(|(_, f)| {
                // (where it is seen: somebody may sit in the tree)
                let (p, r) = (f.center(), 0.55 + f.radius() * 0.9);
                (
                    f.pose.pos.distance_squared_to(h),
                    Vector4::new(p.x, p.z, r, p.y),
                )
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut at = vec![Vector4::new(h.x, h.z, 1.45, 0.85)];
        at.extend(near.iter().take(flora::CUTS - 1).map(|x| x.1));
        a.part(&at);
    }

    /// Only the followed figure goes on, turned to `yaw`: for a mirror while the world waits.
    /// Whom a menu shows: the figure on its screen, else the followed one.
    pub fn standing(&self) -> Option<V3> {
        let model = self.model.and_then(|m| self.figures.get(&m.0));
        model.map(|f| f.pose.pos).or_else(|| self.hero_at())
    }
    pub fn turntable(&mut self, dt: f32, yaw: f32) {
        self.turned += dt;
        let (t, soft) = (self.turned, self.opts.reduced_flash);
        if let Some(f) = self.me.and_then(|m| self.figures.get_mut(&m)) {
            f.upright(true);
            f.pose.yaw = yaw;
            f.blow(V3::ZERO);
            f.advance(dt.min(0.1), &mut Vec::new());
            f.draw(t, dt, snap, soft);
        }
    }

    // --- every frame -------------------------------------------------------------------------------------------------------------------
    pub fn advance(&mut self, dt: f32) {
        let dt = dt.min(0.1);
        self.time += dt;
        if self.stale > 0 {
            self.stale -= 1;
            if self.stale == 0 {
                self.assets.sweep();
            }
        }
        let creep = if self.slow > 0.0 { 0.3 } else { 1.0 };
        self.slow -= dt;
        let fx_dt = dt * creep;
        self.fx.centre = self.centre;
        self.fx.half = self.half();
        let throws = |f: &&Figure| {
            f.kind == Kind::Weathercock && f.act.is_some_and(|a| a.0 == Act::Feathers)
        };
        let cocks = self.figures.values().filter(throws);
        self.fx.cocks = cocks.map(|f| f.pose.pos).collect();
        self.fx.sky = self.figures.values().find_map(|f| match f.kind {
            Kind::MotherRook => Some("fall_bough"),
            Kind::OldHarrow => Some("fall_sheaf"),
            _ => None,
        });
        // Mother Rook stays up there as long as one root holds her tree; the Reeve's scales spill what was in them
        let holds: Vec<V3> = self
            .figures
            .values()
            .filter(|f| f.kind == Kind::NestRoot && !f.dead)
            .map(|f| f.pose.pos)
            .collect();
        for f in self.figures.values_mut() {
            match f.kind {
                Kind::MotherRook => {
                    let near = |p: &V3| p.distance_to(f.pose.pos) < 26.0;
                    f.aloft = holds.iter().any(near);
                }
                // (nobody sits on air)
                Kind::Jory if f.posed => {
                    f.posed = self.area.as_ref().is_some_and(|a| a.seat(f.pose.pos));
                }
                Kind::Reeve => {
                    let had = std::mem::replace(&mut f.had, f.scales);
                    if had > f.scales + 1 {
                        self.fx.coins(f.bone(Bone::Head).origin, 6 + had * 4);
                    }
                }
                _ => {}
            }
        }
        self.pair_up();
        self.fx.sea = self.area.as_ref().is_some_and(|a| a.has_sea());
        // limbs
        let mut events = Vec::new();
        let wind = self.fx.wind();
        for (id, f) in &mut self.figures {
            let shown = self.model.filter(|m| m.0 == *id);
            f.upright(shown.is_some());
            if let Some((_, yaw)) = shown {
                f.pose.yaw = yaw;
            }
            // The front of a Feast takes hold of bodies and cloaks as it passes.
            let (lean, push) = self.fx.swept(f.pose.pos);
            if lean != 0.0 && !f.dead {
                f.pose
                    .recoil(push, if f.kind.is_warden() { 1.6 } else { 9.0 } * dt);
            }
            f.blow(wind.0 * (wind.1 * 11.0) + push * 9.0);
            let mut out = Vec::new();
            f.advance(dt, &mut out);
            events.extend(out.into_iter().map(|e| (*id, e)));
            if let Some(at) = f.pours() {
                self.fx.runs_over(at, dt);
            }
            if let Some((from, much)) = self.fx.laps(f.pose.pos)
                && !f.dead
                && !f.kind.is_warden()
            {
                self.fx.licks(f.pose.pos, from, f.radius(), much);
            }
        }
        if let Some(a) = &self.area {
            let water = a.has_water();
            for f in self.figures.values_mut() {
                let depth = if water {
                    a.depth(f.pose.pos)
                } else {
                    (0.0, false)
                };
                // (whoever is as large as a cart does not notice)
                let step = if f.dead || f.kind.is_boss() {
                    0.0
                } else {
                    a.step(f.pose.pos)
                };
                f.wade(depth, step, dt);
                if water && !a.has_sea() && f.wet > 0.05 && !f.dead {
                    self.fx.wades(f.pose.pos, f.radius(), f.wet);
                }
            }
        }
        self.pair_up();
        for f in self.figures.values_mut() {
            f.draw(self.time, dt, snap, self.opts.reduced_flash);
        }
        self.hold_nets();
        self.hold_choir();
        for (id, e) in events {
            let Some(f) = self.figures.get_mut(&id) else {
                continue;
            };
            match e {
                Event::Cue(moves::Cue::Ignite) => {
                    f.ignite();
                    self.fx.cue(moves::Cue::Ignite, f);
                }
                Event::Cue(c) => self.fx.cue(c, f),
                Event::Step(p, _) => {
                    let wet = self.area.as_ref().is_some_and(|a| a.wetness(p) == 2);
                    let heavy = f.kind.is_boss();
                    if f.kind.is_warden() && self.steps.len() < 8 {
                        self.steps.push((p, wet));
                    }
                    self.fx.step(p, wet, heavy);
                    if heavy {
                        self.fx.trauma = self.fx.trauma.max(0.30);
                    }
                }
                Event::Fell(k) => {
                    let p = f.pose.pos;
                    self.fx
                        .dust(p, 4 + (6.0 * k) as usize, 0.3, 1.5 + 2.0 * k, k > 0.5);
                }
            }
        }
        // bodies burn up after a while
        for (id, wait) in &mut self.fades {
            let Some(f) = self.figures.get_mut(id) else {
                continue;
            };
            if f.visible && !f.flying() {
                // (On burning ground nothing lies for long.)
                *wait -= dt
                    * if self.fx.on_fire(f.pose.pos) {
                        5.0
                    } else {
                        1.0
                    };
                if *wait <= 0.0 && f.kind == Kind::OldHarrow {
                    self.fx.burst(f, V3::ZERO, 2.0);
                    self.fx.trauma = 1.0;
                    f.show(false);
                    continue;
                }
                if *wait <= 0.0 && f.fade.is_none() {
                    f.fade = Some((0.0, 1.1));
                }
            } else if !f.visible {
                *wait -= 1.0;
            }
            if f.fade.is_some() && self.fx.rng.unit() < dt * 24.0 {
                let r = &mut self.fx.rng;
                let p =
                    f.pose.pos + V3::new(r.range(-0.5, 0.5), r.range(0.0, 0.5), r.range(-0.3, 0.3));
                let ramp = if f.fade.is_some_and(|x| x.1 < 0.0) {
                    self.assets.ramp.soul
                } else {
                    self.assets.ramp.ember
                };
                self.fx.sparks(p, V3::UP, 1, 2.5, ramp, 0.4);
            }
        }
        let gone: Vec<Id> = self
            .fades
            .iter()
            .filter(|(id, w)| {
                self.figures
                    .get(id)
                    .is_none_or(|f| f.fade.is_some_and(|x| x.0 >= 1.0) || (!f.visible && *w < -1.0))
            })
            .map(|x| x.0)
            .collect();
        for id in gone {
            self.fades.retain(|x| x.0 != id);
            self.despawn(id);
        }
        // where to look
        let hero = self.me.and_then(|m| self.figures.get(&m));
        let hero_pos = hero.map(|h| h.shown.origin);
        self.veil(hero_pos);
        self.move_camera(dt);
        // light, effects
        self.fx.lights.clear();
        let half = self.half();
        let wardens: Vec<V3> = self
            .figures
            .values()
            .filter(|f| f.kind.is_warden() && f.visible)
            .map(|f| V3::new(f.pose.pos.x, 0.0, f.pose.pos.z))
            .collect();
        // nothing may stand in front of these: whoever lives, friend or foe, and every warning
        let near = |p: &V3| {
            (p.x - self.centre.x).abs() < half.0 + 1.0 && (p.z - self.centre.z).abs() < half.1 + 2.0
        };
        let alive = self.figures.values().filter(|f| f.visible && !f.dead);
        let mut behind: Vec<V3> = alive.map(|f| f.pose.pos).filter(near).collect();
        for rim in self.fx.rims() {
            behind.extend(rim.into_iter().step_by(5).filter(near));
        }
        if let Some(a) = &mut self.area {
            let (d, k) = self.fx.wind();
            a.gust = Vector4::new(d.x, d.z, k, 1e4);
            a.tick(
                &mut self.fx,
                (self.time, dt),
                self.centre,
                half,
                &wardens,
                &behind,
            );
        }
        if let Some(p) = hero_pos {
            // deep under the ground one carries a lamp
            let dark = self.area.as_ref().is_some_and(|a| a.desc.dark);
            let (far, strong, hue) = if dark {
                (6.4, 2.6, Hue::Candle)
            } else {
                // (Smaller in a larger picture: a little more light goes along.)
                match self.opts.camera {
                    Distance::Near => (2.6, 1.25, Hue::Warden),
                    Distance::Middle => (2.8, 1.4, Hue::Warden),
                    Distance::Far => (3.0, 1.55, Hue::Warden),
                }
            };
            // (held right above the head: it must not throw one's own shadow over what one wants to see)
            let at = if dark {
                V3::new(p.x, 2.0, p.z)
            } else {
                V3::new(p.x, 1.5, p.z + 0.55)
            };
            self.fx.light(at, far, strong, hue, true);
        }
        self.part_leaves(hero_pos);
        self.fires();
        let mut seen = Vec::new();
        let mut bodies = Vec::new();
        for (id, f) in &self.figures {
            if !f.visible {
                continue;
            }
            let hips = f.bone(Bone::Hips).origin;
            let up = (1.0 - f.pose.air * 0.5).clamp(0.25, 1.0);
            let r = f.radius();
            let floats = f.kind.is_reflection();
            if !floats && f.fade.is_none_or(|x| x.0 < 0.5) {
                let long = if f.dead && !f.flying() { 1.8 } else { 1.0 };
                // (On straw and embers a figure needs a darker place to stand on.)
                let deep = if self.fx.soil { 2.7 } else { 1.5 };
                self.fx
                    .mark(hips, r * 1.35 * up * long, r * 0.95 * up, deep);
            }
            if f.pose.air < 1.2 && !floats {
                bodies.push(lights::Body {
                    x: hips.x,
                    z: hips.z,
                    r,
                    h: f.bone(Bone::Head).origin.y + 0.15,
                });
            }
            if !f.dead {
                seen.push(Seen {
                    id: *id,
                    p: f.pose.pos,
                    chest: f.center(),
                    r,
                });
            }
            if !f.dead {
                let ember = self.assets.ramp.ember;
                let hot = f.act.is_some_and(|(a, t, _)| {
                    let c = moves::get(a).contact;
                    !f.kind.is_warden() && c > 0.5 && t < c
                });
                for p in f.eyes_below().into_iter().flatten() {
                    let (white, k) = (self.assets.ramp.white, if hot { 2.0 } else { 0.5 });
                    self.fx.dot(p, true, white, k, 0.10);
                }
                for (p, n) in f.eyes().into_iter().flatten() {
                    if n.dot(V3::new(0.0, 0.45, 0.89)) > 0.12 {
                        let big = hot && f.kind != Kind::Wheelbearer;
                        self.fx.dot(
                            p,
                            big,
                            ember,
                            if f.kind == Kind::Wheelbearer {
                                -2.0
                            } else if hot {
                                1.8
                            } else {
                                1.0
                            },
                            0.16,
                        );
                    }
                }
                if f.kind == Kind::Candler {
                    let fire = self.assets.ramp.fire;
                    for (i, w) in self.assets.wicks.iter().enumerate() {
                        let p = f.at(Bone::Head, V3::new(w[0], w[1], w[2]));
                        let k = if hot { 1.5 } else { 1.0 };
                        self.fx
                            .flame(p, 8.0 * k, 1.9 * k, i as f32 * 0.31, fire, 0.6);
                    }
                    let h = f.bone(Bone::Head).origin;
                    self.fx.light(
                        h + V3::new(0.0, 0.3, 0.2),
                        if hot { 2.3 } else { 1.6 },
                        2.0,
                        Hue::Candle,
                        false,
                    );
                }
                if f.kind == Kind::Wheelbearer
                    && f.lit
                    && let Some(x) = f
                        .wheel_at()
                        .filter(|_| !f.away && f.pose.wheel.is_some_and(|w| w.hold > -0.5))
                {
                    self.fx.light(x.origin, 3.0, 2.4, Hue::Candle, true);
                    for k in 0..8 {
                        let a = std::f32::consts::TAU * k as f32 / 8.0;
                        let p = x * V3::new(a.cos() * 0.86, a.sin() * 0.86, 0.0);
                        self.fx
                            .flame(p, 14.0, 3.6, k as f32 * 0.37, self.assets.ramp.fire, 0.3);
                    }
                }
            }
        }
        for s in &seen {
            let h = self.figures[&s.id].bone(Bone::HandL).origin;
            self.fx.charge_at(s.id, h);
        }
        let foes: Vec<Seen> = seen
            .into_iter()
            .filter(|s| !self.figures[&s.id].kind.is_warden())
            .collect();
        self.fx.real = dt;
        self.fx.advance(fx_dt, &foes);
        self.upload(&bodies);
        let plants = self.area.as_mut().and_then(area::Area::plants);
        let size = [self.size.0 as usize, self.size.1 as usize];
        self.fx.free_rims(size, [self.org.x, self.org.y], plants);
        self.fx.flush();
    }

    fn upload(&mut self, bodies: &[lights::Body]) {
        let size = [
            (self.size.0 + EDGE * 2) as usize,
            (self.size.1 + EDGE * 2) as usize,
        ];
        self.tables
            .build(size, [self.org.x, self.org.y], &self.fx.lights, bodies);
        let t = &self.tables;
        let bytes: Vec<u8> = t.lights.iter().flat_map(|f| f.to_le_bytes()).collect();
        let put = |slot: &mut Option<Gd<ImageTexture>>,
                   w: usize,
                   h: usize,
                   f: Format,
                   data: &[u8],
                   name: &str,
                   m: &mut Gd<ShaderMaterial>| {
            let Some(img) =
                Image::create_from_data(w as i32, h as i32, false, f, &PackedByteArray::from(data))
            else {
                return;
            };
            if let Some(t) = slot {
                t.update(&img);
            } else if let Some(t) = ImageTexture::create_from_image(&img) {
                m.set_shader_parameter(name, &t.to_variant());
                *slot = Some(t);
            }
        };
        put(
            &mut self.tiles_tex,
            t.across * 2,
            t.down,
            Format::RGBA8,
            &t.tiles,
            "tiles",
            &mut self.resolve,
        );
        put(
            &mut self.lights_tex,
            lights::MAX_LIGHTS,
            lights::ROWS,
            Format::RGBAF,
            &bytes,
            "lights",
            &mut self.resolve,
        );
        let sea = self.area.as_ref().is_some_and(Area::has_sea);
        self.resolve
            .set_shader_parameter("masked", &sea.to_variant());
        if let Some(a) = self.area.as_ref().filter(|_| sea) {
            let size = (self.size.0 + EDGE * 2, self.size.1 + EDGE * 2);
            let mut m = mirror::Mask::new(size, [self.org.x, self.org.y]);
            for f in self.figures.values().filter(|f| f.visible) {
                let (p, h) = (f.pose.pos, f.bone(Bone::Head).origin.y + 0.6);
                m.add(p.x, p.z, 1.3 + f.radius() * 1.4, h);
            }
            let near = self.half();
            let near = (near.0 + 5.0, near.1 + 10.0);
            for (p, half, h) in a.tall() {
                if (p.x - self.centre.x).abs() < near.0 && (p.z - self.centre.z).abs() < near.1 {
                    m.add(p.x, p.z, half, h);
                }
            }
            put(
                &mut self.mirror_tex,
                m.across,
                m.down,
                Format::L8,
                &m.bytes,
                "mirror",
                &mut self.resolve,
            );
        }
        let dim = self.fx.dim_now();
        for (k, v) in [
            ("dim", dim),
            (
                "moon",
                if self.opts.reduced_flash {
                    1.0
                } else {
                    1.0 - dim
                },
            ),
            ("tick", (self.time * 12.0).floor()),
        ] {
            self.resolve.set_shader_parameter(k, &v.to_variant());
        }
        self.resolve
            .set_shader_parameter("org", &self.org.to_variant());
    }

    /// The two pictures of `logic::readable`: this one says what every pixel is.
    pub fn review(&mut self, on: bool) {
        self.resolve
            .set_shader_parameter("review", &on.to_variant());
    }
    /// The rims of all warnings on the floor, as points in the picture.
    pub fn rims(&self) -> Vec<Vec<(f32, f32)>> {
        let of = |p: V3| {
            let q = self.to_picture(p);
            (q.x, q.y)
        };
        let all = self.fx.rims();
        all.into_iter()
            .map(|r| r.into_iter().map(of).collect())
            .collect()
    }

    // --- review ------------------------------------------------------------------------------------------------------------------------
    /// Without the lines that keep the warden visible: only to see that the check of it notices.
    pub fn unline(&mut self) {
        self.resolve
            .set_shader_parameter("unlined", &true.to_variant());
    }
    /// Show texture reads per pixel instead of the picture (white = 255).
    pub fn show_reads(&mut self, on: bool) {
        self.count = on;
        self.resolve.set_shader_parameter("count", &on.to_variant());
    }
    /// What the last frame cost: numbers, not times.
    pub fn stats(&self) -> String {
        let mut rs = RenderingServer::singleton();
        let r = self.vp.get_viewport_rid();
        let mut get =
            |t: ViewportRenderInfoType, i: ViewportRenderInfo| rs.viewport_get_render_info(r, t, i);
        use ViewportRenderInfo as I;
        use ViewportRenderInfoType as T;
        let took = self.area.as_ref().map_or([0.0; 3], Area::took);
        format!(
            "ground and things {:.1} ms, 99 % {:.1}, slowest {:.1}, {} squares late | figures {} | visible: {} objects, {} draw calls, {} triangles | shadow: {} objects, {} draw calls, {} triangles | lights {} (most in a tile {})",
            took[0],
            took[1],
            took[2],
            self.area.as_ref().map_or(0, Area::late),
            self.figures.len(),
            get(T::VISIBLE, I::OBJECTS_IN_FRAME),
            get(T::VISIBLE, I::DRAW_CALLS_IN_FRAME),
            get(T::VISIBLE, I::PRIMITIVES_IN_FRAME),
            get(T::SHADOW, I::OBJECTS_IN_FRAME),
            get(T::SHADOW, I::DRAW_CALLS_IN_FRAME),
            get(T::SHADOW, I::PRIMITIVES_IN_FRAME),
            self.tables.used,
            self.tables.crowding,
        )
    }
    pub fn layer(&self) -> Gd<CanvasLayer> {
        self.layer.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use Distance::{Far, Middle, Near};
    const WINDOWS: [(i32, i32); 9] = [
        (1280, 720),
        (1366, 768),
        (1280, 800),
        (1600, 900),
        (1920, 1080),
        (2560, 1440),
        (3440, 1440),
        (3840, 2160),
        (1917, 1033),
    ];

    #[test]
    fn whole_pixels_for_every_window() {
        let near = |w| fit(w, Near);
        assert_eq!(near((1280, 720)), (640, 360, 2.0));
        assert_eq!(near((1920, 1080)), (640, 360, 3.0));
        assert_eq!(near((2560, 1440)), (640, 360, 4.0));
        assert_eq!(near((1280, 800)), (640, 400, 2.0));
        assert_eq!(near((3440, 1440)), (860, 360, 4.0));
        for camera in [Near, Middle, Far] {
            for win in WINDOWS {
                let (w, h, k) = fit(win, camera);
                assert!(w as f32 * k >= win.0 as f32 - 0.1 && h as f32 * k >= win.1 as f32 - 0.1);
                assert!(w % 2 == 0 && h % 2 == 0);
            }
        }
    }
    #[test]
    fn every_window_shows_as_much_of_the_world() {
        assert_eq!(fit((1920, 1080), Far), (960, 540, 2.0));
        assert_eq!(fit((3840, 2160), Far), (960, 540, 4.0));
        assert_eq!(fit((2560, 1440), Far), (960, 540, 1440.0 / 540.0));
        assert_eq!(fit((1280, 720), Far), (960, 540, 720.0 / 540.0));
        assert_eq!(fit((1920, 1080), Middle), (800, 450, 2.4));
        assert_eq!(fit((640, 360), Far), (640, 360, 1.0));
        for win in WINDOWS {
            for (camera, high) in [(Middle, 450), (Far, 540)] {
                let (w, h, _) = fit(win, camera);
                assert!(h >= high * 95 / 100 && w >= high * 16 / 9 * 95 / 100);
                assert!(h <= high * 9 / 8, "{win:?}: {w} x {h}");
            }
        }
    }
    /// Where one points is where one points, whatever the window, the distance and the place of the camera between two pixels.
    #[test]
    fn a_pixel_of_the_window_is_a_place_on_the_floor_and_back() {
        for camera in [Near, Middle, Far] {
            for win in WINDOWS {
                let (w, h, k) = fit(win, camera);
                for frac in [(0.0, 0.0), (0.31, -0.47), (-0.5, 0.5), (0.123, 0.01)] {
                    let org = Vector2::new(2911.0 - w as f32 / 2.0, -731.0 - h as f32 / 2.0);
                    let g = Glass::of(org, k, Vector2::new(frac.0, frac.1));
                    for (x, y) in [(0.5, 0.5), (0.31, 0.77), (0.0, 0.0), (1.0, 1.0)] {
                        let p = Vector2::new(x * win.0 as f32, y * win.1 as f32);
                        let f = g.floor(p);
                        let q = lights::project([f.x, 0.0, f.z], [org.x, org.y]);
                        let q = Vector2::new(q[0], q[1]);
                        let back = g.window(q);
                        assert!(back.distance_to(p) < 0.02, "{win:?} {camera:?}: {p} {back}");
                        // (Texts go with the pixel of the world they stand on.)
                        let off = g.window(q.round()) - p;
                        assert!(off.x.abs().max(off.y.abs()) <= k * 0.5 + 0.02);
                        // The shader reads the same place.
                        let read = (p - g.shift) / k + Vector2::splat(EDGE as f32);
                        assert!(read.distance_to(q) < 0.02);
                    }
                }
            }
        }
    }
}
