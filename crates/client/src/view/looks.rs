//! Throwaway: the hands a mockup scene (`godot/looks/looks.gd`) needs to put the game's own figures, effects and HUD
//! into a world with real lights. Only used by `scripts/looks.sh`; the game never makes this node.
use super::assets::{LOOK, LOOK_DAY};
use super::figure::Kind;
use super::fx::Shape;
use super::hud::{Hud, Slot};
use super::moves::Act;
use super::outfit::Outfit;
use super::{Death, Id, Options, View};
use godot::classes::{Camera3D, INode, MeshInstance3D, Node, Node3D, SubViewport, Texture2D};
use godot::prelude::*;
use std::sync::atomic::Ordering;

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct KnellLooks {
    view: Option<View>,
    hud: Option<Hud>,
    base: Base<Node>,
}

fn kind(name: &str) -> Kind {
    match name {
        "warden" => Kind::Warden(Outfit::knight(0)),
        "warden_ice" => Kind::Warden(super::demo_harvest::set(3)),
        "mourner" => Kind::Mourner,
        "penitent" => Kind::Penitent,
        "pallbearer" => Kind::Pallbearer,
        "candler" => Kind::Candler,
        "stookling" => Kind::Stookling,
        "gleaner" => Kind::Gleaner,
        "tatterjack" => Kind::Tatterjack,
        "hurdleram" => Kind::HurdleRam,
        _ => Kind::Gaunt,
    }
}
fn act(name: &str) -> Act {
    match name {
        "light_a" => Act::LightA,
        "light_b" => Act::LightB,
        "heavy" => Act::Heavy,
        "leap" => Act::Leap,
        "mow" => Act::Mow,
        "toll" => Act::Toll,
        "reap" => Act::Reap,
        "thrust" => Act::Thrust,
        "bash" => Act::Bash,
        "fling" => Act::Fling,
        "hit" => Act::Hit,
        "stagger" => Act::Stagger,
        "hop" => Act::Hop,
        "rakein" => Act::RakeIn,
        _ => Act::Claw,
    }
}
fn id(i: i64) -> Id {
    i as Id
}

#[godot_api]
impl INode for KnellLooks {}

#[godot_api]
impl KnellLooks {
    /// `look` 1..3, the size of the real pixels' picture; it fills 1920 x 1080.
    #[func]
    fn open(&mut self, look: i64, day: bool, w: i32, h: i32) {
        LOOK.store(look as u8, Ordering::Relaxed);
        LOOK_DAY.store(day, Ordering::Relaxed);
        let me = self.to_gd().upcast::<Node>();
        if let Some(mut r) = me.get_viewport() {
            r.set_disable_3d(true);
        }
        let mut v = match View::new(&me, Options::default()) {
            Ok(v) => v,
            Err(e) => {
                godot_error!("looks: {e}");
                return;
            }
        };
        v.resize((1920, 1080));
        v.vp.set_size(Vector2i::new(w, h));
        v.screen.set_position(Vector2::ZERO);
        v.screen.set_size(Vector2::new(1920.0, 1080.0));
        for mut c in v.cam.get_children().iter_shared() {
            c.queue_free(); // the pass that turns data into colours
        }
        for mut c in v.stage.get_children().iter_shared() {
            if c.is_class("WorldEnvironment") || c.is_class("DirectionalLight3D") {
                c.queue_free();
            }
        }
        self.hud = Hud::new(&me, &v).ok();
        if let Some(h) = &mut self.hud {
            h.visible(false);
        }
        self.view = Some(v);
    }
    #[func]
    fn stage(&self) -> Option<Gd<Node3D>> {
        self.view.as_ref().map(|v| v.stage.clone())
    }
    #[func]
    fn cam(&self) -> Option<Gd<Camera3D>> {
        self.view.as_ref().map(|v| v.cam.clone())
    }
    #[func]
    fn vp(&self) -> Option<Gd<SubViewport>> {
        self.view.as_ref().map(|v| v.vp.clone())
    }
    #[func]
    fn ramps(&self) -> Option<Gd<Texture2D>> {
        Some(super::assets::look_ramps().upcast())
    }
    #[func]
    fn thing(&self, name: String) -> Option<Gd<MeshInstance3D>> {
        self.view.as_ref().map(|v| v.assets.named(&name, 13.0, 0))
    }
    #[func]
    fn spawn(&mut self, name: String, at: Vector3, yaw: f32) -> i64 {
        self.view
            .as_mut()
            .map_or(0, |v| i64::from(v.spawn(kind(&name), at, yaw)))
    }
    #[func]
    fn follow(&mut self, i: i64) {
        if let Some(v) = &mut self.view {
            v.follow(id(i));
        }
    }
    #[func]
    fn place(&mut self, i: i64, at: Vector3, yaw: f32) {
        if let Some(v) = &mut self.view {
            v.place(id(i), at, yaw);
        }
    }
    #[func]
    fn act(&mut self, i: i64, name: String, rate: f32) -> f32 {
        self.view
            .as_mut()
            .map_or(0.0, |v| v.act(id(i), act(&name), rate))
    }
    #[func]
    fn hit(&mut self, i: i64, dir: Vector3, power: f32) {
        if let Some(v) = &mut self.view {
            v.hit(id(i), dir, power, true);
        }
    }
    #[func]
    fn burst(&mut self, i: i64, dir: Vector3, power: f32) {
        if let Some(v) = &mut self.view {
            v.kill(id(i), Death::Burst, dir, power);
        }
    }
    /// 0 circle, 1 cone, 2 lane, 3 ring
    #[func]
    fn warn(&mut self, shape: i64, a: f32, b: f32, at: Vector3, yaw: f32, dur: f32) {
        let s = match shape {
            0 => Shape::Circle(a),
            1 => Shape::Cone(a, b),
            2 => Shape::Lane(a, b),
            _ => Shape::Ring(a, b),
        };
        if let Some(v) = &mut self.view {
            v.warn(s, at, yaw, dur);
        }
    }
    #[func]
    fn number(&mut self, at: Vector3, text: String, tier: i64) {
        if let Some(h) = &mut self.hud {
            h.number(at, &text, tier as u8);
        }
    }
    #[func]
    fn flame(&mut self, at: Vector3, h: f32, w: f32, seed: f32) {
        if let Some(v) = &mut self.view {
            let ramp = v.assets.ramp.fire;
            v.fx.flame(at, h, w, seed, ramp, 5.0);
        }
    }
    #[func]
    fn advance(&mut self, dt: f32) {
        if let Some(v) = &mut self.view {
            v.advance(dt);
        }
    }
    #[func]
    fn hud(&mut self, on: bool, toll: f32, level: i64, dt: f32) {
        let (Some(v), Some(h)) = (&self.view, &mut self.hud) else {
            return;
        };
        h.visible(on);
        h.level = (level as u8, 0.4);
        h.health = 0.78;
        h.hp = (205, 263);
        h.toll = toll;
        h.slots = [
            ("slash", 0.0, "LMB"),
            ("bolt", 0.0, "RMB"),
            ("nova", 0.35, "1"),
            ("roll", 0.0, "Spc"),
        ]
        .map(|(icon, cool, key)| Slot {
            icon,
            cool,
            secs: cool * 6.0,
            key: key.into(),
        })
        .to_vec();
        h.advance(v, dt);
    }
}
