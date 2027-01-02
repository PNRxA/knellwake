//! An area as `tools/artgen/area.py` built it: recipe of its ground, wall modules, props, lights, candles, rain. Any size; only what the picture shows costs anything.

use super::pose::smooth;
use super::topple::{Topple, Wall};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    MeshInstance3D, MultiMesh, MultiMeshInstance3D, Node3D, RenderingServer, ShaderMaterial,
};
use godot::obj::NewAlloc;
use godot::prelude::*;
use serde::Deserialize;

use super::assets::{Assets, GEN, json, material, param, texture};
use super::breaks::{self, Piece};
use super::flora::Flora;
use super::fx::{Fx, Rng, snap};
use super::ground::{Ground, Studio};
use super::hens::Hen;
use super::homes::{Home, Homes, smoke};
use super::lights::{Hue, PPM};
use super::over::Over;
use super::painter::{Inks, Painter, Recipe};

type V3 = Vector3;

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(default)]
pub struct Palette {
    pub moon_tint: [f32; 3],
    pub fog_color: [f32; 3],
    pub shaft_color: [f32; 3],
}
impl Default for Palette {
    fn default() -> Self {
        Self {
            moon_tint: [0.66, 0.92, 1.08],
            fog_color: [0.150, 0.205, 0.290],
            shaft_color: [0.028, 0.050, 0.068],
        }
    }
}
#[derive(Deserialize, Clone, Copy, Debug, Default)]
#[serde(default)]
pub struct Weather {
    /// strokes in the picture
    pub rain: u32,
    /// leaves in the air
    pub leaves: u32,
}
/// mesh, x, z, yaw in degrees, scale x y z, height that can hide a figure (0 = never fades)
type Place = (String, f32, f32, f32, f32, f32, f32, f32);

/// The maps of act 1: there lamps and the moon fall on the side of a thing that looks at them (`outward` in `common.gdshaderinc`).
const OUTWARD: [&str; 8] = [
    "lych_lane",
    "gatehouse",
    "almonry",
    "graveyard",
    "cloister",
    "scriptorium",
    "undercroft",
    "high_table",
];

/// A gateway that is part of the picture: how far from its middle the leaves of a door hang in it.
fn gateway(mesh: &str) -> Option<f32> {
    match mesh {
        "gatehouse_front" | "ht_high_m" | "uc_stair" | "uc_stair_b" => Some(1.92),
        // (the two towers before the Cloister have moved apart)
        "gr_gate" => Some(2.42),
        _ => None,
    }
}
#[derive(Deserialize, Clone, Debug)]
struct Lamp {
    p: [f32; 3],
    r: f32,
    s: f32,
    k: u8,
    #[serde(default)]
    cast: u8,
    #[serde(default)]
    flick: u8,
    #[serde(default)]
    flame: Option<[f32; 3]>,
    /// the light of a thing that breaks, by its number
    #[serde(default)]
    of: Option<usize>,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Spawn {
    pub id: String,
    pub x: f32,
    pub z: f32,
}
/// A crown is five metres up and hides what lies six further north.
pub const CROWNS: f32 = 6.5;

/// Whoever paints the ground of this area, with one thread. The description is read aside, too: that of a large area takes a while.
pub fn studio_of(a: &Assets, name: &str) -> Studio {
    #[derive(Deserialize)]
    struct Part {
        ground: Recipe,
        walk: Vec<Vec<[f32; 2]>>,
        rect: [f32; 4],
        moon: [f32; 3],
    }
    let ink = Inks {
        stone: a.ramp.stone,
        moss: a.ramp.moss,
        earth: a.ramp.earth,
        water: a.ramp.water,
        leaf: a.ramp.leather,
        pale: a.ramp.bone,
        dry: a.ramp.wheat,
        wood: a.ramp.wood,
        red: a.ramp.red,
        gold: a.ramp.gold,
    };
    let text = super::assets::bytes(&format!("{GEN}area/{name}/area.json"));
    let make = move || {
        let p: Part = serde_json::from_slice(&text).expect("the tests read them all");
        Painter::new(p.ground, &p.walk, p.rect, p.moon, ink)
    };
    Studio::new(make, 1)
}

/// The built description. The gameplay part (`walk`, `walls`, `spawns`) is carried through unchanged for whoever needs it.
#[derive(Deserialize, Clone, Debug)]
pub struct Desc {
    pub name: String,
    pub title: String,
    /// x0 z0 width depth, metres
    pub rect: [f32; 4],
    pub moon: [f32; 3],
    #[serde(default)]
    pub look: Palette,
    /// 1 = sunlight: shade is cool and light is warm
    #[serde(default)]
    day: f32,
    #[serde(default)]
    palette: Option<String>,
    /// 1 = before sunrise: light from everywhere, no shadows
    #[serde(default)]
    dawn: f32,
    /// the sea comes over it, see `tools/artgen/shore.py`
    #[serde(default)]
    tide: bool,
    /// middle x z, width, depth, level from which it swims
    #[serde(default)]
    rafts: Vec<[f32; 5]>,
    /// squares of plants: corner x z, first card, number of cards
    #[serde(default)]
    plants: bool,
    #[serde(default)]
    pub weather: Weather,
    /// the ground is painted from this, not read from a picture
    #[serde(default)]
    ground: Option<Recipe>,
    place: Vec<Place>,
    /// what lies on top of something: mesh, x y z, stretch, and from which height up it hides somebody behind it
    #[serde(default)]
    roofs: Vec<(String, [f32; 3], [f32; 3], f32)>,
    /// houses made of parts, see `homes`
    #[serde(default)]
    pub homes: Vec<Home>,
    /// the mouths of chimneys under which somebody lives
    #[serde(default)]
    smoke: Vec<[f32; 3]>,
    /// what is mended step by step: mesh, x, z, yaw, there from so many steps on, and until so many
    #[serde(default)]
    grows: Vec<(String, f32, f32, f32, u8, u8)>,
    /// under one roof: the sun only comes through the gaps between its boards
    #[serde(default)]
    roofed: bool,
    /// the wheel of a mill: its hub. It turns as long as the first gate is open; shut, the brook stands over the ford
    #[serde(default)]
    wheel: Option<[f32; 3]>,
    /// hens: where they like to be, there from so many steps on
    #[serde(default)]
    hens: Vec<(f32, f32, u8)>,
    /// crows that sit on the way: middle, how many
    #[serde(default)]
    crows: Vec<(f32, f32, u8)>,
    /// rooms: x0 z0 x1 z1, no rain falls there
    #[serde(default)]
    dry: Vec<[f32; 4]>,
    /// one sees as far as one's light
    #[serde(default)]
    pub dark: bool,
    lights: Vec<Lamp>,
    /// x, base height, z, size 0..2, phase
    wicks: Vec<(f32, f32, f32, u8, f32)>,
    #[serde(default)]
    pub walk: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    pub walls: Vec<[f32; 4]>,
    /// The solid things as the game has them: mesh, x, z, yaw, scale
    #[serde(default)]
    pub props: Vec<(String, f32, f32, f32, f32)>,
    /// what breaks, in the order of the game: mesh, x, z, yaw, scale, kind
    #[serde(default)]
    pub breaks: Vec<(String, f32, f32, f32, f32, String)>,
    #[serde(default)]
    pub gates: Vec<[f32; 5]>,
    /// which of the gates are a wall of straw: it burns down, and ashes stay
    #[serde(default)]
    pub straw: Vec<usize>,
    /// sea fog behind a way that is shut: middle, half its width, the line it ends at, depth
    #[serde(default)]
    pub bank: [f32; 4],
    #[serde(default)]
    pub spawns: Vec<Spawn>,
}

/// So many drops or leaves for a picture of this size, that there are as many in every metre as in one of 640 x 360.
fn as_thick(n: usize, half: (f32, f32)) -> usize {
    (n as f32 * half.0 * half.1 / 42.5).round() as usize
}

/// Something that stands there. It is built only while the camera is near: a large map has thousands.
struct Thing {
    mesh: String,
    sub: usize,
    at: Transform3D,
    /// width and depth line, and from which height up it hides somebody behind it (0: never)
    x: (f32, f32),
    z: f32,
    h: f32,
    /// it throws no shadow: what lies on the floor of the Scriptorium or hangs high up in it, where hardly any moonlight comes,
    /// and what is no higher than a knee among the graves, the long tables and the casks
    flat: bool,
    node: Option<Gd<MeshInstance3D>>,
    /// 0 whole .. 1 only a grid of it
    faded: f32,
}
impl Thing {
    fn stand(&self, a: &Assets, root: &mut Gd<Node3D>) -> Gd<MeshInstance3D> {
        let mut n = a.named(&self.mesh, 13.0, self.sub);
        if self.flat {
            n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        }
        n.set_transform(self.at);
        root.add_child(&n);
        n
    }
}
/// What throws no shadow: in the rooms and among the graves, and of all that stands about in act 1 (`lo_`), whatever is no
/// higher than a knee.
fn lies_low(mesh: &str, top: f32) -> bool {
    let of = |all: &[&str]| all.iter().any(|k| mesh.starts_with(k));
    of(&["sc_", "gr_", "ht_", "uc_", "lo_"]) && top < 0.62 || of(&["sc_lamp", "uc_heap"])
}
/// The ground goes on so far beyond the rectangle of the map: whoever stands at its edge sees farther than that.
const BEYOND: f32 = 12.0;
/// Candles are drawn in one call for each square of so many metres.
const CANDLES: f32 = 40.0;
/// metres of a square of things
const PLOT: f32 = 8.0;

/// All things, and which of them stand now.
#[derive(Default)]
struct Things {
    all: Vec<Thing>,
    plots: HashMap<(i32, i32), Vec<usize>>,
    built: HashSet<(i32, i32)>,
}
impl Things {
    fn add(&mut self, a: &Assets, mesh: &str, sub: usize, at: Transform3D, h: f32) {
        // (Asking for it now also fetches it: later, on the way, there is no time for that.)
        let b = a.mesh(mesh).get_aabb();
        let half = b.size.x * 0.5 * at.basis.col_a().length();
        let p = at.origin;
        // whatever is taller than somebody and broader than a post gives way, whether the map says so or not
        let top = (b.position.y + b.size.y) * at.basis.col_b().length();
        let flat = lies_low(mesh, top);
        let h = if p.y < 0.5 && top > 1.5 && half > 0.45 {
            h.max(top * 0.96)
        } else if h > 0.0 && p.y >= 0.5 {
            // A roof rises away from us: it hides whoever stands behind its ridge, not behind its eaves.
            let ridge = p.z + b.position.z * at.basis.col_c().length();
            h.max((p.z - ridge + (p.y + top) * 1.2 + 0.35) / 1.44)
        } else {
            h
        };
        let plot = ((p.x / PLOT).floor() as i32, (p.z / PLOT).floor() as i32);
        self.plots.entry(plot).or_default().push(self.all.len());
        self.all.push(Thing {
            mesh: mesh.into(),
            sub,
            at,
            x: (p.x - half, p.x + half),
            z: p.z,
            h,
            flat,
            node: None,
            faded: 0.0,
        });
    }
    /// Another thing in its place, or the same one another way. What is left of something lies low.
    fn change(
        &mut self,
        a: &Assets,
        root: &mut Gd<Node3D>,
        i: usize,
        mesh: Option<&str>,
        at: Transform3D,
    ) {
        let t = &mut self.all[i];
        t.at = at;
        if let Some(mesh) = mesh.filter(|m| **m != *t.mesh) {
            t.mesh = mesh.into();
            t.faded = 0.0;
            let b = a.mesh(mesh).get_aabb();
            t.flat = lies_low(mesh, (b.position.y + b.size.y) * at.basis.col_b().length());
            if let Some(mut old) = t.node.take() {
                old.queue_free();
                let mut n = a.named(mesh, 13.0, t.sub);
                if t.flat {
                    n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                }
                root.add_child(&n);
                t.node = Some(n);
            }
        }
        if let Some(n) = &mut t.node {
            n.set_transform(at);
        }
    }
    /// Builds what the picture round `c` can show, and takes away what has been left behind.
    fn near(&mut self, a: &Assets, root: &mut Gd<Node3D>, c: V3, half: (f32, f32)) {
        // wide and tall things reach into the picture from beside and from below
        let within = |more: f32| {
            let to = |v: f32| (v / PLOT).floor() as i32;
            (
                to(c.x - half.0 - 4.0 - more)..=to(c.x + half.0 + 4.0 + more),
                to(c.z - half.1 - 4.0 - more)..=to(c.z + half.1 + 8.0 + more),
            )
        };
        let (xs, zs) = within(0.0);
        let shown = zs.flat_map(|z| xs.clone().map(move |x| (x, z)));
        let mut todo: Vec<_> = shown.filter(|p| !self.built.contains(p)).collect();
        if todo.is_empty() {
            // what comes next, one plot a frame
            let (xs, zs) = within(PLOT);
            let next = zs.flat_map(|z| xs.clone().map(move |x| (x, z)));
            todo.extend(next.into_iter().find(|p| !self.built.contains(p)));
        }
        for p in todo {
            self.built.insert(p);
            for i in self.plots.get(&p).into_iter().flatten() {
                let t = &mut self.all[*i];
                t.node = Some(t.stand(a, root));
                t.faded = 0.0;
            }
        }
        let (xs, zs) = within(PLOT * 1.5);
        let gone: Vec<_> = self
            .built
            .iter()
            .filter(|p| !xs.contains(&p.0) || !zs.contains(&p.1))
            .copied()
            .collect();
        for p in gone {
            self.built.remove(&p);
            for i in self.plots.get(&p).into_iter().flatten() {
                if let Some(mut n) = self.all[*i].node.take() {
                    n.queue_free();
                }
            }
        }
    }
    /// What stands between the camera and somebody, or a warning on the floor, turns to a grid.
    fn part(&mut self, seen: &[V3], dt: f32) {
        let here = self.built.iter().filter_map(|p| self.plots.get(p));
        for i in here.flatten() {
            let t = &mut self.all[*i];
            let Some(n) = t.node.as_mut().filter(|_| t.h > 0.0) else {
                continue;
            };
            let hide = seen.iter().any(|w| {
                w.x > t.x.0 - 0.55
                    && w.x < t.x.1 + 0.55
                    && w.z < t.z - 0.15
                    && w.z > t.z - t.h * 1.44 - 0.15
            });
            // (not at once: a wall of pale straw that is gone in one picture is a flash)
            let to = if hide { 1.0 } else { 0.0 };
            if to != t.faded {
                t.faded += (to - t.faded).clamp(-dt / 0.25, dt / 0.25);
                let fade = if t.faded > 0.0 {
                    1.51 + 0.49 * t.faded
                } else {
                    0.0
                };
                param(n, "fade", fade);
            }
        }
    }
}

/// An iron gate that sinks into the floor.
struct Gate {
    nodes: Vec<Gd<MeshInstance3D>>,
    /// 0 shut .. 1 open
    at: f32,
    open: bool,
    /// what is left of a wall of straw once it has burnt; none: not straw
    ash: Vec<Gd<MeshInstance3D>>,
    /// not iron: the brook that stands over its ford (`Area::spill`)
    low: bool,
}
const GATE: f32 = 2.6;

pub struct Area {
    pub desc: Desc,
    gates: Vec<Gate>,
    /// the doors to other maps
    ways: Vec<super::ways::Way>,
    root: Gd<Node3D>,
    live: Ground,
    things: Things,
    homes: Homes,
    /// what lies in the way and is stepped on
    over: Over,
    /// flocks that still sit there, each with its birds
    crows: Vec<(V3, Vec<Gd<MeshInstance3D>>)>,
    /// milliseconds of the last frames: handing over the ground, building things
    took: Vec<[f32; 2]>,
    flora: Option<Flora>,
    assets: Rc<Assets>,
    ground: Gd<ShaderMaterial>,
    /// direction, strength now, where its front is
    pub gust: Vector4,
    sea: Option<Sea>,
    /// where a brook can stand over its ford: x0 z0 x1 z1
    spill: Option<[f32; 4]>,
    /// how many candles burn on the hearse in the gatehouse
    pub tables: u8,
    /// what comes and goes with the steps of mending
    grown: Vec<(Gd<MeshInstance3D>, u8, u8)>,
    hens: Vec<Hen>,
    /// the mill's wheel, how far it has turned, how fast it goes
    wheel: Option<(Gd<MeshInstance3D>, f32, f32)>,
    /// walls of books that fall or have fallen
    fallen: Vec<Topple>,
    /// what breaks, in the order of the game
    pieces: Vec<Piece>,
}

/// The water of the area.
struct Sea {
    level: f32,
    /// how high it has been lately
    dry: f32,
    turning: f32,
    last: f32,
    rafts: Vec<(Gd<MeshInstance3D>, [f32; 5])>,
}

/// A roof nobody sees: it only keeps the sun out, in long boards with a gap here and there. So the light comes down in bundles, and lies on whoever
/// walks through them.
fn roof(a: &Rc<Assets>, rect: [f32; 4]) -> Gd<MultiMeshInstance3D> {
    const HIGH: f32 = 6.0;
    const BOARD: f32 = 0.45;
    let mut at: Vec<[f32; 3]> = Vec::new();
    let (x0, x1) = (rect[0] - 12.0, rect[0] + rect[2] + 12.0);
    for j in 0..((rect[3] + 24.0) / BOARD) as i32 {
        let z = rect[1] - 12.0 + (j as f32 + 0.5) * BOARD;
        // nine boards share their gaps, each a little further on: together they are one slanted slit
        let mut g = Rng::new(9000 + (j / 11) as u64);
        let (row, shut) = ((j % 11) as f32, j % 11 > 8);
        let mut x = x0;
        while x < x1 {
            let long = g.range(5.0, 15.0);
            let gap = g.range(0.35, 1.0);
            let lean = row * BOARD * 1.1;
            let to = if shut { long + gap } else { long };
            at.push([x + lean + to * 0.5, z, to]);
            x += long + gap;
        }
    }
    let mut mm = MultiMesh::new_gd();
    mm.set_transform_format(TransformFormat::TRANSFORM_3D);
    mm.set_mesh(&a.plane);
    mm.set_instance_count(at.len() as i32);
    for (i, [x, z, long]) in at.into_iter().enumerate() {
        // (they overlap: no light between two boards that lie close)
        let b = Basis::from_scale(V3::new(long, 1.0, BOARD * 1.12));
        mm.set_instance_transform(i as i32, Transform3D::new(b, V3::new(x, HIGH, z)));
    }
    let mut n = MultiMeshInstance3D::new_alloc();
    n.set_multimesh(&mm);
    n.set_cast_shadows_setting(ShadowCastingSetting::SHADOWS_ONLY);
    n
}
impl Gate {
    fn put(&mut self) {
        if !self.ash.is_empty() {
            let gone = self.at > 0.62;
            // (it leans and sinks before it is gone)
            for m in &mut self.nodes {
                let mut p = m.get_position();
                p.y = -1.5 * smooth(0.35, 0.62, self.at);
                m.set_position(p);
                m.set_visible(!gone);
            }
            for m in &mut self.ash {
                m.set_visible(self.at > 0.40);
            }
            return;
        }
        for m in &mut self.nodes {
            let p = m.get_position();
            // (Height on the pixel grid as well, or it would shimmer.)
            let y = (-GATE * self.at * PPM).round() / PPM;
            m.set_position(V3::new(p.x, y, p.z));
            m.set_visible(self.at < 1.0);
        }
    }
}

impl Area {
    /// Puts a single thing somewhere, for looking at it.
    pub fn show(&mut self, mesh: &str, at: V3, turn: f32) {
        let mut n = self.assets.named(mesh, 13.0, 30);
        let turn = Basis::from_axis_angle(V3::UP, turn.to_radians());
        n.set_transform(Transform3D::new(turn, snap(at)));
        self.root.add_child(&n);
    }
    /// So much of what is broken here has been mended.
    pub fn mended(&mut self, steps: u8) {
        for (n, from, to) in &mut self.grown {
            n.set_visible((*from..*to).contains(&steps));
        }
        for h in &mut self.hens {
            h.here = steps >= h.from;
        }
    }
    /// One candle for every place that has its table laid again; the room grows brighter with each.
    fn hearse(&self, fx: &mut Fx, beat: f32) {
        // x and height of the wicks, as in `hearse` of homeprops.py, in the order in which they are lit
        const WICKS: [(f32, f32); 8] = [
            (0.0, 1.81),
            (-0.62, 1.29),
            (0.62, 1.29),
            (-0.40, 1.81),
            (0.40, 1.81),
            (-0.34, 1.29),
            (0.34, 1.29),
            (0.0, 1.29),
        ];
        let lit = usize::from(self.tables).min(WICKS.len());
        let fire = fx.ramp_fire();
        for h in self.desc.place.iter().filter(|m| m.0 == "hearse") {
            for (i, (x, y)) in WICKS.iter().take(lit).enumerate() {
                let high = 9.0 + 2.0 * (beat * 1.3 + i as f32 * 2.1).sin();
                let at = V3::new(h.1 + x, *y, h.2);
                fx.flame(at, high, 2.1, i as f32 * 0.37, fire, 0.6);
            }
            if lit > 0 {
                let n = lit as f32;
                let at = V3::new(h.1, 1.5, h.2 + 0.3);
                fx.light(at, 2.4 + 0.55 * n, 1.7 + 0.18 * n, Hue::Candle, false);
            }
        }
    }
    /// Thing number `i` holds `left` blows more (0: it is broken). `dir`: the way it was struck, if one sees it happen;
    /// otherwise it is just so. Says what it is if something has changed.
    pub fn broke(&mut self, fx: &mut Fx, i: usize, left: u8, dir: Option<V3>) -> Option<&str> {
        let p = self.pieces.get_mut(i).filter(|p| left < p.left)?;
        p.left = left;
        let (a, root) = (&self.assets, &mut self.root);
        let foot = p.at.origin;
        let falls = matches!(&*p.kind, "shelf" | "stack" | "cart");
        match dir {
            Some(d) if left > 0 => {
                let at = p.struck(d);
                self.things.change(a, root, p.thing, None, at);
                breaks::chips(fx, &p.kind, foot);
            }
            Some(d) if falls => p.tips = Some((d, 0.0)),
            Some(d) => {
                self.things
                    .change(a, root, p.thing, Some(p.wreck), p.rests(d));
                breaks::burst(fx, &p.kind, foot, d);
            }
            None if left > 0 => {
                // (Whoever comes later finds it leaning; which way nobody has told them.)
                let at = p.struck(V3::BACK);
                self.things.change(a, root, p.thing, None, at);
            }
            None => {
                self.things
                    .change(a, root, p.thing, Some(p.wreck), p.rests(V3::ZERO));
            }
        }
        Some(&p.kind)
    }
    /// Everything that breaks within `r` of `c` does, away from there: for looking at it (`render.sh tour --smash`).
    pub fn smash(&mut self, fx: &mut Fx, c: V3, r: f32) {
        for i in 0..self.pieces.len() {
            let by = self.pieces[i].at.origin - c;
            if by.length() < r {
                self.broke(fx, i, 0, Some(by.normalized_or_zero()));
            }
        }
    }
    /// How many things here break.
    pub fn breakable(&self) -> usize {
        self.pieces.len()
    }
    /// Everything stands again.
    pub fn mend(&mut self) {
        for (p, d) in self.pieces.iter_mut().zip(&self.desc.breaks) {
            if p.left == u8::MAX {
                continue;
            }
            (p.left, p.lean, p.tips) = (u8::MAX, Basis::IDENTITY, None);
            let (a, root) = (&self.assets, &mut self.root);
            self.things.change(a, root, p.thing, Some(&d.0), p.at);
        }
    }
    /// What falls over just now.
    fn tip(&mut self, fx: &mut Fx, dt: f32) {
        for p in &mut self.pieces {
            let Some((dir, t)) = p.tips else { continue };
            let t = t + dt;
            let (a, root) = (&self.assets, &mut self.root);
            if t < breaks::TIPS {
                p.tips = Some((dir, t));
                self.things
                    .change(a, root, p.thing, None, p.tipping(dir, t));
                continue;
            }
            p.tips = None;
            self.things
                .change(a, root, p.thing, Some(p.wreck), p.rests(dir));
            breaks::burst(fx, &p.kind, p.at.origin + dir * 0.9, dir);
            fx.dust(p.at.origin + dir * 1.3, 8, 1.1, 2.0, true);
        }
    }
    /// The walls of books that stand, fall and lie here now, all of them, always in the same order.
    pub fn walls(&mut self, all: &[Wall]) {
        let same = |t: &Topple, w: &Wall| t.wall.at == w.at && t.wall.many == w.many;
        let as_before =
            self.fallen.len() == all.len() && self.fallen.iter().zip(all).all(|(t, w)| same(t, w));
        if !as_before {
            self.fallen.drain(..).for_each(Topple::free);
            for w in all {
                let new = Topple::new(&self.assets, &mut self.root, *w);
                self.fallen.push(new);
            }
        }
        for (t, w) in self.fallen.iter_mut().zip(all) {
            t.wall = *w;
        }
    }
    pub fn load(
        a: &Rc<Assets>,
        name: &str,
        (threads, ahead): (Option<usize>, Option<Studio>),
        stage: &mut Gd<Node3D>,
        resolve: &mut Gd<ShaderMaterial>,
        marks: &mut Gd<ShaderMaterial>,
    ) -> Result<Self, String> {
        let dir = format!("{GEN}area/{name}/");
        let desc: Desc = json(&format!("{dir}area.json"))?;
        let mut root = Node3D::new_alloc();
        stage.add_child(&root);
        let r = desc.rect;
        let rect = Vector4::new(r[0], r[1], r[2], r[3]).to_variant();
        let mut mat = material(
            "ground",
            &[("rect", rect.clone()), ("flow", desc.day.to_variant())],
        );
        for m in [&mut *marks, &mut *resolve] {
            m.set_shader_parameter("rect", &rect);
            // (These two stay from map to map, and would hold on to the pictures of the last one.)
            for of_last in ["squares", "live_air", "tides"] {
                m.set_shader_parameter(of_last, &Variant::nil());
            }
        }
        let live = {
            if desc.ground.is_none() {
                return Err("no ground in the area file".into());
            }
            let studio = match ahead {
                Some(s) => s.at_full_strength(threads, 1),
                None => studio_of(a, name).at_full_strength(threads, 1),
            };
            let g = Ground::new(studio, desc.tide)?;
            for m in [&mut mat, &mut *marks, &mut *resolve] {
                m.set_shader_parameter("squares", &g.texture.to_variant());
            }
            resolve.set_shader_parameter("live_air", &g.air.to_variant());
            g
        };
        let mut g = MeshInstance3D::new_alloc();
        g.set_mesh(&a.plane);
        g.set_material_override(&mat);
        g.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        root.add_child(&g);
        g.set_transform(Transform3D::new(
            Basis::from_scale(V3::new(r[2] + BEYOND * 2.0, 1.0, r[3] + BEYOND * 2.0)),
            V3::new(r[0] + r[2] * 0.5, 0.0, r[1] + r[3] * 0.5),
        ));
        let v = |c: [f32; 3]| V3::new(c[0], c[1], c[2]).to_variant();
        for (k, x) in [
            ("moon_dir", desc.moon),
            ("moon_tint", desc.look.moon_tint),
            ("fog_color", desc.look.fog_color),
            ("shaft_color", desc.look.shaft_color),
        ] {
            resolve.set_shader_parameter(k, &v(x));
        }
        RenderingServer::singleton()
            .global_shader_parameter_set("outward", &OUTWARD.contains(&name).to_variant());
        resolve.set_shader_parameter("day", &desc.day.to_variant());
        let gloom = if desc.dark { 1.0f32 } else { 0.0 };
        resolve.set_shader_parameter("gloom", &gloom.to_variant());
        let ramps = desc.palette.as_ref().map_or(a.ramps_tex.clone(), |p| {
            texture(&format!("{GEN}tex/{p}.kpng"))
        });
        resolve.set_shader_parameter("ramps", &ramps.to_variant());
        if let Some(mut sun) = stage.try_get_node_as::<Node3D>("Sun") {
            let m = desc.moon;
            sun.look_at_from_position(V3::new(m[0], m[1], m[2]), V3::ZERO);
        }
        resolve.set_shader_parameter("dawn", &desc.dawn.to_variant());
        resolve.set_shader_parameter("sky_ramp", &f32::from(a.ramp.sky).to_variant());
        resolve.set_shader_parameter("ink_ramp", &f32::from(a.ramp.ink).to_variant());
        let skins = Vector2::new(f32::from(a.ramp.skin), f32::from(a.ramp.skind));
        resolve.set_shader_parameter("skin_ramps", &skins.to_variant());
        if let Some(mut sun) = stage.try_get_node_as::<Node3D>("Sun") {
            sun.set_visible(desc.dawn < 0.5);
        }
        mat.set_shader_parameter("soft_light", &desc.dawn.to_variant());
        marks.set_shader_parameter("soft_light", &desc.dawn.to_variant());
        for m in [&mut mat, &mut *marks] {
            m.set_shader_parameter("sea", &desc.tide.to_variant());
        }
        let sea = if desc.tide {
            let t = live.tides.clone().ok_or("a sea without a shore")?;
            for m in [&mut mat, &mut *marks] {
                m.set_shader_parameter("tides", &t.to_variant());
                m.set_shader_parameter("sky_ramp", &f32::from(a.ramp.sky).to_variant());
                m.set_shader_parameter("foam_ramp", &f32::from(a.ramp.shell).to_variant());
            }
            let rafts = desc
                .rafts
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    let n = a.named("raft", 13.0, 90 + i);
                    root.add_child(&n);
                    (n, *r)
                })
                .collect();
            Some(Sea {
                level: 0.0,
                dry: 0.0,
                turning: 0.0,
                last: 0.0,
                rafts,
            })
        } else {
            None
        };
        let flora = desc.plants.then(|| Flora::new(a, r, &root));
        let mut live = live;
        if desc.plants && desc.day > 0.5 {
            live.tall = CROWNS;
        }
        let mut things = Things::default();
        let mut over = Over::default();
        for (i, (mesh, x, z, yaw, sx, sy, sz, h)) in desc.place.iter().enumerate() {
            let b = Basis::from_axis_angle(V3::UP, yaw.to_radians())
                * Basis::from_scale(V3::new(*sx, *sy, *sz));
            let at = Transform3D::new(b, snap(V3::new(*x, 0.0, *z)));
            things.add(a, mesh, i, at, *h);
            over.add(a, mesh, at);
        }
        let mut pieces = Vec::new();
        for (i, (mesh, x, z, yaw, s, kind)) in desc.breaks.iter().enumerate() {
            let b =
                Basis::from_axis_angle(V3::UP, yaw.to_radians()) * Basis::from_scale(V3::splat(*s));
            let at = Transform3D::new(b, snap(V3::new(*x, 0.0, *z)));
            let piece = Piece::new(kind, things.all.len(), at);
            // (So that nothing has to be fetched in the middle of a fight.)
            let s = breaks::stuff(kind);
            for m in s.bits.iter().map(|b| b.0).chain([piece.wreck]) {
                a.mesh(m);
            }
            pieces.push(piece);
            things.add(a, mesh, 20 + i % 90, at, 0.0);
        }
        for (i, (mesh, p, s, h)) in desc.roofs.iter().enumerate() {
            let b = Basis::from_scale(V3::new(s[0], s[1], s[2]));
            let at = Transform3D::new(b, snap(V3::new(p[0], p[1], p[2])));
            things.add(a, mesh, 50 + i % 60, at, *h);
        }
        let mut grown = Vec::new();
        for (i, (mesh, x, z, yaw, from, to)) in desc.grows.iter().enumerate() {
            let mut n = a.named(mesh, 13.0, 110 + i % 60);
            let turn = Basis::from_axis_angle(V3::UP, yaw.to_radians());
            n.set_transform(Transform3D::new(turn, snap(V3::new(*x, 0.0, *z))));
            n.set_visible(*from == 0);
            root.add_child(&n);
            grown.push((n, *from, *to));
        }
        let hens = desc.hens.iter().enumerate();
        let hens = hens
            .map(|(i, &(x, z, from))| Hen::new(a, &mut root, i, x, z, from))
            .collect();
        let mut crows = Vec::new();
        for (x, z, n) in &desc.crows {
            let mut r = Rng::new((x * 100.0) as u64 ^ (((z * 100.0) as u64) << 20));
            let birds = (0..*n)
                .map(|i| {
                    let p = V3::new(x + r.range(-1.3, 1.3), 0.0, z + r.range(-0.9, 0.9));
                    let mut b = a.named("rk_sit", 13.0, 100 + usize::from(i));
                    let turn = Basis::from_axis_angle(V3::UP, r.range(0.0, std::f32::consts::TAU));
                    b.set_transform(Transform3D::new(turn, snap(p)));
                    root.add_child(&b);
                    b
                })
                .collect();
            crows.push((V3::new(*x, 0.0, *z), birds));
        }
        // (by size and by part of the map: what is far away is not drawn at all)
        let part = |w: &(f32, f32, f32, u8, f32)| {
            let to = |v: f32| (v / CANDLES).floor() as i32;
            (w.3.min(2), to(w.0), to(w.2))
        };
        let mut lit: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for w in &desc.wicks {
            lit.entry(part(w)).or_default().push(w);
        }
        for ((size, ..), of) in &lit {
            let (mut node, mut mm) = a.batch(
                &a.mesh(&format!("candle{size}")),
                &a.figure_material(),
                of.len(),
            );
            node.set_instance_shader_parameter("sub", &120.0f32.to_variant());
            root.add_child(&node);
            let (mut lo, mut hi) = (V3::splat(f32::MAX), V3::splat(f32::MIN));
            for (i, w) in of.iter().enumerate() {
                let p = snap(V3::new(w.0, w.1, w.2));
                (lo, hi) = (lo.coord_min(p), hi.coord_max(p));
                mm.set_instance_transform(i as i32, Transform3D::new(Basis::IDENTITY, p));
            }
            mm.set_visible_instance_count(of.len() as i32);
            let size = hi - lo + V3::splat(1.6);
            node.set_custom_aabb(Aabb::new(lo - V3::splat(0.6), size));
        }
        let [x, w, z, d] = desc.bank;
        resolve.set_shader_parameter("bank", &Vector4::new(x, w, z, d).to_variant());
        let mut gates = Vec::new();
        resolve.set_shader_parameter(
            "roofed",
            &if desc.roofed { 1.0f32 } else { 0.0 }.to_variant(),
        );
        if desc.roofed {
            root.add_child(&roof(a, desc.rect));
        }
        let wheel = desc.wheel.map(|[x, y, z]| {
            let mut n = a.named("mill_wheel", 13.0, 39);
            n.set_position(snap(V3::new(x, y, z)));
            root.add_child(&n);
            (n, 0.0, 1.0)
        });
        let bar = if desc.wheel.is_some() {
            "flood"
        } else if desc.day > 0.5 && !desc.tide {
            "hurdle"
        } else {
            "railing"
        };
        let mut spill = None;
        for (gate, [x0, z0, x1, z1, wide]) in desc.gates.iter().copied().enumerate() {
            let straw = desc.straw.contains(&gate);
            let (dx, dz) = (x1 - x0, z1 - z0);
            let l = dx.hypot(dz);
            let n = (l / 2.25).round().max(1.0);
            let yaw = (-dz).atan2(dx);
            let water = bar == "flood";
            if water {
                // (no thing at all: the painted brook itself rises over its stones)
                let (z, w) = (z0, wide * 0.5);
                let bed = Vector4::new(x0.min(x1), z - w, x0.max(x1), z + w);
                for (k, v) in [
                    ("spill", bed.to_variant()),
                    ("water_ramp", f32::from(a.ramp.weed).to_variant()),
                    ("white_ramp", f32::from(a.ramp.foam).to_variant()),
                ] {
                    mat.set_shader_parameter(k, &v);
                }
                spill = Some([bed.x, bed.y, bed.z, bed.w]);
            }
            let mut nodes = Vec::new();
            let mut ash = Vec::new();
            for i in 0..if water { 0 } else { n as usize } {
                let u = (i as f32 + 0.5) / n;
                let mut m = a.named(if straw { "straw_wall" } else { bar }, 13.0, 40 + i);
                root.add_child(&m);
                if straw {
                    let b = Basis::from_axis_angle(V3::UP, yaw)
                        * Basis::from_scale(V3::new(l / n / 2.05, 1.0, 1.2));
                    let p = snap(V3::new(x0 + dx * u, 0.0, z0 + dz * u));
                    m.set_transform(Transform3D::new(b, p));
                    let mut left = a.named("straw_wall_ash", 13.0, 60 + i);
                    left.set_transform(Transform3D::new(b, p));
                    left.set_visible(false);
                    root.add_child(&left);
                    ash.push(left);
                    nodes.push(m);
                    continue;
                }
                let b = Basis::from_axis_angle(V3::UP, yaw)
                    * Basis::from_scale(V3::new(l / n / 2.25, 1.55, 1.6));
                let p = V3::new(x0 + dx * u, 0.0, z0 + dz * u);
                m.set_transform(Transform3D::new(b, snap(p)));
                nodes.push(m);
            }
            gates.push(Gate {
                low: water,
                nodes,
                ash,
                at: 0.0,
                open: false,
            });
        }
        Ok(Self {
            gates,
            ways: vec![],
            root,
            live,
            crows,
            things,
            homes: Homes::new(a, &desc.homes),
            over,
            took: vec![],
            flora,
            assets: a.clone(),
            ground: mat,
            gust: Vector4::ZERO,
            sea,
            spill,
            tables: 0,
            fallen: vec![],
            pieces,
            grown,
            hens,
            wheel,
            desc,
        })
    }
    pub fn free(mut self) {
        self.root.queue_free();
    }

    pub fn open(&mut self, bits: u32, now: bool) {
        for (i, g) in self.gates.iter_mut().enumerate() {
            g.open = bits >> i & 1 == 1;
            if now {
                g.at = if g.open { 1.0 } else { 0.0 };
                g.put();
            }
        }
    }

    /// The doors to other maps: the wall, where one stands before it, how it stands. Every frame.
    pub fn ways(&mut self, all: &[([f32; 5], [f32; 2], super::ways::Door)]) {
        use super::ways::{Way, parts};
        if self.ways.len() != all.len() {
            // (Built once, when it is known what there is.)
            for (wall, from, door) in all.iter().skip(self.ways.len()) {
                let near = |m: &Place| (m.1 - (wall[0] + wall[2]) / 2.0).hypot(m.2 - wall[1]) < 2.0;
                let mut here = self.desc.place.iter().filter(|m| near(m));
                let arch = here.find_map(|m| gateway(&m.0));
                let parts = parts(*wall, *from, arch);
                let way = Way::new(&self.assets, &mut self.root, parts, *door);
                self.ways.push(way);
            }
        }
        for (w, (_, _, door)) in self.ways.iter_mut().zip(all) {
            w.set(*door);
        }
    }

    /// How many squares of the ground were seen before they were painted.
    pub fn late(&self) -> u32 {
        self.live.late
    }
    /// What the last frames have cost on the way, without jumps: middle, 99 of 100, slowest.
    pub fn took(&self) -> [f32; 3] {
        let mut t: Vec<f32> = self.took.iter().map(|t| t[0] + t[1]).collect();
        t.sort_by(f32::total_cmp);
        let at = |k: f32| {
            let i = (t.len() as f32 * k) as usize;
            t.get(i.min(t.len().saturating_sub(1)))
                .copied()
                .unwrap_or(0.0)
        };
        [at(0.5), at(0.99), at(1.0)]
    }
    /// How high the sea stands (0..=1) and whether it is about to turn: `Some(true)` to rise.
    pub fn tide(&mut self, level: f32, turns: Option<bool>) {
        if let Some(s) = &mut self.sea {
            s.level = level;
            s.turning = turns.map_or(0.0, |up| if up { 1.0 } else { -1.0 });
        }
    }
    /// Metres of water over the ground there, and whether one swims.
    pub fn depth(&self, p: V3) -> (f32, bool) {
        let Some(s) = &self.sea else {
            // a brook, a pond: to the ankles; where it stands over its ford, to the knees
            let up = self.gates.iter().find(|g| g.low).map_or(1.0, |g| g.at);
            let over = self.spill.is_some_and(|q| {
                p.x > q[0] + 0.3 && p.x < q[2] - 0.3 && p.z > q[1] && p.z < q[3] && up < 0.5
            });
            let wet = self.desc.day > 0.5 && self.live.wetness(p) == 2;
            return (
                if over {
                    0.34
                } else if wet {
                    0.13
                } else {
                    0.0
                },
                false,
            );
        };
        let Some(c) = self.live.tide(p) else {
            return (0.0, false);
        };
        let [from, deep] = c.map(|v| f32::from(v) / 255.0);
        if from > 0.985 || from * 1.02 >= s.level + 0.03 {
            return (0.0, false);
        }
        // on a raft that swims one stands dry
        let afloat = |q: &[f32; 5]| {
            s.level >= q[4] && (p.x - q[0]).abs() < q[2] * 0.5 && (p.z - q[1]).abs() < q[3] * 0.5
        };
        if s.rafts.iter().any(|q| afloat(&q.1)) {
            return (0.0, false);
        }
        // a puddle on the causeway: wet feet, no more
        if deep > 0.99 && deep < 0.998 {
            return (0.03, false);
        }
        let over = (s.level - from).max(0.0);
        if s.level >= deep {
            (0.62, true)
        } else {
            ((0.06 + over * 0.42).min(0.30), false)
        }
    }
    fn sea_tick(&mut self, t: f32, marks: &mut Gd<ShaderMaterial>) {
        let Some(s) = &mut self.sea else { return };
        let dt = (t - s.last).clamp(0.0, 0.2);
        s.last = t;
        // sand stays dark for a while after the water has left it
        s.dry = s.level.max(s.dry - dt * 0.028);
        for m in [&mut self.ground, marks] {
            for (k, v) in [
                ("tide", s.level),
                ("dry_line", s.dry),
                ("turning", s.turning),
                ("tick", (t * 12.0).floor()),
            ] {
                m.set_shader_parameter(k, &v.to_variant());
            }
        }
        let beat = (t * 12.0).floor() / 12.0;
        for (i, (n, r)) in s.rafts.iter_mut().enumerate() {
            // it lies on the bottom of its channel, and lifts with the water
            let up = ((s.level - r[4] + 0.30) / 0.30).clamp(0.0, 1.0);
            let bob = up * 0.012 * (beat * 1.3 + i as f32).sin();
            let b = Basis::from_euler(
                EulerOrder::YXZ,
                V3::new(
                    0.07 * (1.0 - up) + 0.008 * up * (beat * 0.9).sin(),
                    0.0,
                    -0.035 * (1.0 - up) + 0.006 * up * (beat * 1.1).cos(),
                ),
            );
            n.set_transform(Transform3D::new(
                b * Basis::from_scale(V3::new(r[2] / 8.0, 1.0, r[3] / 5.0)),
                snap(V3::new(r[0], -0.34 * (1.0 - up) + 0.02 + bob, r[1])),
            ));
        }
    }
    pub fn has_sea(&self) -> bool {
        self.sea.is_some()
    }
    /// Something one can sit on: a gate in a field, within reach.
    pub fn seat(&self, p: V3) -> bool {
        let near = |m: &Place| (m.1 - p.x).hypot(m.2 - p.z) < 1.3;
        let place = self.desc.place.iter();
        place.filter(|m| m.0 == "field_gate").any(near)
    }
    /// How high one stands on what lies there.
    pub fn step(&self, p: V3) -> f32 {
        self.over.at(p)
    }
    /// One can stand in water here.
    pub fn has_water(&self) -> bool {
        self.sea.is_some() || self.desc.day > 0.5
    }
    /// What stands here and may be mirrored: middle, half width, height.
    pub fn tall(&self) -> impl Iterator<Item = (V3, f32, f32)> {
        let a = self.assets.clone();
        self.desc
            .place
            .iter()
            .map(move |(m, x, z, _, sx, sy, sz, _)| {
                let b = a.mesh(m).get_aabb();
                let half = b.size.x.max(b.size.z) * 0.5 * sx.max(*sz);
                (V3::new(*x, 0.0, *z), half, (b.position.y + b.size.y) * sy)
            })
    }

    /// 0 dry, 1 damp, 2 standing water
    pub fn wetness(&self, p: V3) -> u8 {
        if self.depth(p).0 > 0.0 {
            return 2;
        }
        self.live.wetness(p)
    }

    /// How long the last arrival has waited for its ground.
    pub fn waited(&self) -> std::time::Duration {
        self.live.waited
    }

    /// Candles, lamps and rain round the centre of the picture. half = half its width and depth in metres.
    pub fn tick(
        &mut self,
        fx: &mut Fx,
        (t, dt): (f32, f32),
        centre: V3,
        half: (f32, f32),
        wardens: &[V3],
        behind: &[V3],
    ) {
        let from = std::time::Instant::now();
        let g = &mut self.live;
        g.tick(centre, half, dt);
        if !g.jumped {
            self.took.push([from.elapsed().as_secs_f32() * 1000.0, 0.0]);
        }
        let from = std::time::Instant::now();
        self.things.near(&self.assets, &mut self.root, centre, half);
        self.homes.near(&self.assets, &mut self.root, centre, half);
        if let Some(t) = self.took.last_mut() {
            t[1] = from.elapsed().as_secs_f32() * 1000.0;
        }
        // (the last half minute)
        if self.took.len() > 2000 {
            self.took.drain(..1000);
        }
        for f in &mut self.fallen {
            f.tick(fx, dt);
        }
        self.tip(fx, dt);
        for w in &mut self.ways {
            w.tick(fx, fx.real);
        }
        for g in &mut self.gates {
            let to = if g.open { 1.0 } else { 0.0 };
            if g.at != to {
                // (a flood takes two seconds to come)
                let by = fx.real
                    * match g.open {
                        _ if !g.ash.is_empty() => 0.25,
                        o if o || g.low => 0.55,
                        _ => 2.5,
                    };
                g.at += (to - g.at).clamp(-by, by);
                g.put();
                if !g.ash.is_empty() {
                    // four seconds: it catches at one end, stands in flames, sinks together
                    let n = g.ash.len() as f32;
                    for (i, m) in g.ash.iter().enumerate() {
                        let u = (g.at * 1.35 - 0.35 * i as f32 / n).clamp(0.0, 1.0);
                        let p = m.get_position();
                        let high = 2.4 * smooth(0.0, 0.3, u) * (1.0 - 0.85 * smooth(0.5, 1.0, u));
                        if u > 0.0 {
                            let p = V3::new(p.x, (1.7 * (1.0 - u)).max(0.1), p.z);
                            fx.blaze(p, 0.95, high, 13, i as f32 * 0.31);
                            let soot = (fx.ramp_char(), 1.9, true);
                            let lean = V3::new(1.1, 0.0, 0.0);
                            let k = (10.0 * (1.0 - u * u)) as usize;
                            let top = p + V3::UP * (0.6 * high);
                            fx.plume(720 + i as u32, top, k, (lean, 2.6, 0.5), soot);
                            fx.light(p + V3::UP, 4.5, 2.2 * (1.0 - u * u), Hue::Candle, i == 1);
                        }
                    }
                    continue;
                }
                let n = fx.rng.below(g.nodes.len().max(1));
                if let Some(m) = g.nodes.get(n).filter(|_| !g.low) {
                    let p = m.get_position();
                    fx.dust(V3::new(p.x, 0.0, p.z + 0.1), 1, 0.9, 1.2, false);
                }
            }
        }
        let still = fx.soft;
        let tk = if still { 0.0 } else { (t * 12.0).floor() };
        let near = |x: f32, z: f32, m: f32| {
            (x - centre.x).abs() < half.0 + m && (z - centre.z).abs() < half.1 + m
        };
        let fire = fx.ramp_fire();
        let flames = (t * 12.0).floor();
        self.hearse(fx, flames);
        for (i, w) in self.desc.wicks.iter().enumerate() {
            if near(w.0, w.2, 1.0) {
                let y = w.1 + [0.16, 0.27, 0.40][usize::from(w.3.min(2))];
                // A Feast goes through the candles: they duck, and flare up behind it.
                let (lean, push) = fx.swept(V3::new(w.0, 0.0, w.2));
                fx.flame(
                    V3::new(w.0, y - 0.02, w.2) + push * 0.12,
                    (1.0 + lean) * 8.0 + 2.0 * (flames * 1.3 + i as f32 * 2.1).sin(),
                    1.9,
                    w.4,
                    fire,
                    0.6,
                );
            }
        }
        for (i, l) in self.desc.lights.iter().enumerate() {
            if !near(l.p[0], l.p[2], l.r + 1.0) {
                continue;
            }
            // (Its candles are out.)
            if l.of
                .and_then(|i| self.pieces.get(i))
                .is_some_and(|p| p.left == 0)
            {
                continue;
            }
            let p = V3::new(l.p[0], l.p[1], l.p[2]);
            let hue = match l.k {
                2 => Hue::Soul,
                3 => Hue::Crimson,
                4 => Hue::White,
                5 => Hue::Glass,
                _ => Hue::Candle,
            };
            let breath = if l.flick > 0 && ((tk / 3.0) as usize + i).is_multiple_of(3) {
                0.07
            } else {
                0.0
            };
            fx.light(p, l.r + breath, l.s, hue, l.cast > 0);
            if let Some(f) = l.flame {
                for k in 0..5 {
                    let k = k as f32;
                    let q = V3::new(
                        f[0] + (k - 2.0) * 0.10,
                        f[1] - 0.06 + 0.03 * (k * 2.0).sin(),
                        f[2] + 0.05 * (k * 1.7).cos(),
                    );
                    fx.flame(
                        q,
                        26.0 - 5.0 * (k - 2.0).abs() + 4.0 * (flames * 0.9 + k * 1.9).sin(),
                        5.0,
                        k * 0.23,
                        fire,
                        0.2,
                    );
                }
            }
        }
        // long slanted strokes, thinner over the middle where the fight is
        let mut r = Rng::new(1000 + (t * 24.0) as u64);
        for _ in 0..as_thick(self.desc.weather.rain as usize, half) {
            let p = V3::new(
                centre.x + r.range(-half.0, half.0),
                r.range(0.2, 4.0),
                centre.z + r.range(-half.1, half.1),
            );
            let l = r.range(0.5, 2.4);
            if (p.x - centre.x).hypot((p.z - p.y - centre.z) * 1.3) < 3.3 {
                continue;
            }
            // (where a drop is seen is not where it falls: its foot lies further south by what it is high)
            let foot = p.z + p.y * 1.2;
            let roof = |r: &[f32; 4]| p.x > r[0] && p.x < r[2] && foot > r[1] - 3.2 && p.z < r[3];
            if self.desc.dry.iter().any(roof) {
                continue;
            }
            fx.stroke(p, p + V3::new(-0.10, -0.62, 0.0), 1.0, fx.ramp_rain(), l);
        }
        self.ground
            .set_shader_parameter("tick", &(t * 12.0).floor().to_variant());
        if self.spill.is_some() {
            let come = self
                .gates
                .iter()
                .find(|g| g.low)
                .map_or(0.0, |g| 1.0 - g.at);
            self.ground
                .set_shader_parameter("spill_k", &come.to_variant());
        }
        self.sea_tick(t, &mut fx.mark_mat);
        self.leaves(fx, t, centre, half);
        if let Some(f) = &mut self.flora {
            f.near(&self.assets, &self.live, self.live.jumped);
            f.char(&fx.take_burnt(), true);
            f.char(&fx.take_grown(), false);
            f.tick(if still { (tk / 4.0).floor() * 4.0 } else { tk }, self.gust);
        }
        // the pots smoke, the bees have work to do
        let homes = self.desc.place.iter().enumerate();
        for (i, m) in homes.filter(|(_, m)| near(m.1, m.2, 2.5)) {
            let p = V3::new(m.1, 0.0, m.2);
            match &*m.0 {
                "smudge_pot" => fx.reek(i as u32, p, 24),
                "bee_skeps" => fx.swarm(i as u32, p + V3::new(0.0, 0.2, 0.3), 1.0, 9, 0),
                _ => {}
            }
        }
        smoke(fx, &self.desc.smoke, near);
        self.things.part(behind, dt);
        self.homes.part(behind, dt);
        let turns = self.gates.first().is_none_or(|g| g.open);
        if let Some((n, turned, speed)) = &mut self.wheel {
            // (heavy: it needs a while to stand, and longer to go again)
            let want = if turns { 1.0 } else { 0.0 };
            *speed += (want - *speed).clamp(-0.6 * dt, 0.35 * dt);
            *turned = (*turned + *speed * 0.8 * dt) % std::f32::consts::TAU;
            // in key drawings, like everything
            let a = (*turned * 24.0).floor() / 24.0;
            n.set_basis(Basis::from_axis_angle(V3::RIGHT, a));
            let p = n.get_position();
            if *speed > 0.2 && fx.rng.unit() < dt * 4.0 * *speed {
                let x = p.x + fx.rng.range(-0.4, 0.4);
                fx.splash(V3::new(x, 0.1, p.z + 1.2), 2, 0.2, 0.9);
            }
        }
        for h in &mut self.hens {
            h.tick(t, dt, wardens);
        }
        // crows let nobody come near
        for (p, birds) in &mut self.crows {
            if !birds.is_empty() && wardens.iter().any(|w| w.distance_to(*p) < 4.6) {
                fx.rooks(*p + V3::UP * 0.3, birds.len(), true);
                birds.drain(..).for_each(|mut b| b.queue_free());
            }
        }
    }

    /// Leaves come down slanting and turning over. Each has its own place in a box that goes along with the picture, so none pops up inside it.
    fn leaves(&self, fx: &mut Fx, t: f32, centre: V3, half: (f32, f32)) {
        let (w, d) = (half.0 * 2.0 + 3.0, half.1 * 2.0 + 6.0);
        let r = self.assets.ramp;
        let sheet = &self.assets.sheet.leaf;
        let t = (t * 24.0).floor() / 24.0;
        let blow = self.gust.z;
        for i in 0..as_thick(self.desc.weather.leaves as usize, half) {
            let mut g = Rng::new(i as u64 * 7919 + 13);
            let (a, b, p) = (g.unit(), g.unit(), g.unit());
            let fall = g.range(0.45, 0.85);
            let h = 4.6 * (1.0 - (t * fall / 4.6 + p).fract());
            let turn = t * g.range(1.6, 3.0) + p * 6.0;
            let x = a * w + t * g.range(0.35, 0.9) + turn.sin() * 0.35 + self.gust.x * blow * 3.0;
            let z = b * d + t * 0.12 + (turn * 0.7).cos() * 0.2;
            let q = V3::new(
                centre.x - w * 0.5 + (x - centre.x).rem_euclid(w),
                h,
                centre.z - d * 0.5 + (z - centre.z).rem_euclid(d),
            );
            let cell = sheet[((turn * 1.3).rem_euclid(4.0) as usize).min(sheet.len() - 1)];
            let ramp = if i % 3 == 0 { r.leafred } else { r.leafgold };
            fx.leaf(q, cell, ramp, 0.2 + 1.2 * turn.sin(), i % 2 == 0);
        }
    }
    pub fn plants(&mut self) -> Option<&mut Gd<ShaderMaterial>> {
        self.flora.as_mut().map(Flora::material)
    }
    pub fn open_land(&self) -> bool {
        self.desc.day > 0.5
    }
    /// Crowns open over these: x, z, radius, height of the middle.
    pub fn part(&mut self, at: &[Vector4]) {
        if let Some(f) = &mut self.flora {
            f.open(at);
        }
    }

    pub fn spawn(&self, id: &str) -> Option<V3> {
        self.desc
            .spawns
            .iter()
            .find(|s| s.id == id)
            .map(|s| V3::new(s.x, 0.0, s.z))
    }
}

#[cfg(test)]
mod tests {
    use super::super::assets;
    use super::*;

    /// Of a house one sees what stops one, and is stopped by what one sees: its front and its sides, sheds and chimneys too.
    #[test]
    fn a_crooked_house_stands_where_its_walls_are() {
        use knell_sim::{V2, geom::Shape, v2};
        let gen_ = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/");
        let c = knell_sim::Content::game().unwrap();
        let mut houses = 0;
        for a in &c.areas {
            let path = format!("{gen_}area/{}/area.json", a.def.key);
            let Ok(text) = std::fs::read(path) else {
                continue;
            };
            let d: Desc = serde_json::from_slice(&text).unwrap();
            // Every spot of a wall between a doorstep and the eaves.
            let mut wall: Vec<V2> = vec![];
            for (name, x, z, yaw, side) in &d.homes {
                houses += 1;
                let raw = |k: &str| {
                    let b = std::fs::read(format!("{gen_}mesh/{name}_{k}.kmsh")).unwrap();
                    assets::Raw::parse(&b).unwrap()
                };
                let (w, r, s) = (raw("w"), raw("r"), raw("s"));
                let many = (w.i.len() + r.i.len()) / 3;
                assert!(many < 10_000 && s.i.len() / 3 < 120, "{name}: {many}");
                let (sin, cos) = yaw.to_radians().sin_cos();
                let of = |m: &assets::Raw| -> Vec<[V3; 3]> {
                    let all = m.i.as_chunks::<3>().0.iter();
                    all.map(|t| t.map(|i| m.v[i as usize])).collect()
                };
                for [a, b, c] in of(&w).into_iter().chain(of(&r)) {
                    for (u, v) in [(0.0, 0.0), (0.33, 0.33), (0.5, 0.0), (0.0, 0.5), (0.5, 0.5)] {
                        let p = a + (b - a) * u + (c - a) * v;
                        if p.y > 0.22 && p.y < 1.1 {
                            let (px, pz) = (p.x * side, p.z);
                            wall.push(v2(x + cos * px + sin * pz, z - sin * px + cos * pz));
                        }
                    }
                }
            }
            if d.homes.is_empty() {
                continue;
            }
            for p in &wall {
                let out = a.ground.clearance(*p, 0);
                assert!(out < 0.25, "one walks {out:.2} m into the wall at {p:?}");
            }
            for s in &a.def.block {
                let (lo, hi) = s.bounds();
                let m = (lo + hi) * 0.5;
                // (A part of a house is a rectangle that is turned a little; thorn lies square.)
                let house = |p: &[knell_sim::V2]| p.len() == 4 && (p[0].z - p[1].z).abs() > 0.01;
                let near = d.homes.iter().any(|h| m.dist(v2(h.1, h.2)) < 5.0);
                if !near || !matches!(s, Shape::Poly(p) if house(p)) {
                    continue;
                }
                s.edge(0.3, |p, out| {
                    // (Its back is not drawn; where two parts meet there is no edge.)
                    let seen = out.z > -0.5 && a.ground.clearance(p + out * 0.4, 0) > 0.0;
                    let gap = wall.iter().map(|w| w.dist(p)).fold(f32::MAX, f32::min);
                    assert!(!seen || gap < 0.4, "nothing to be seen at {p:?}: {gap:.2}");
                });
            }
        }
        assert!(houses >= 5);
    }

    /// The maps of the other acts were painted with light from behind, and stay as they are.
    #[test]
    fn light_falls_on_the_right_side_in_act_one_and_only_there() {
        let c = knell_sim::Content::game().unwrap();
        for a in &c.areas {
            let right = OUTWARD.contains(&&*a.def.key);
            assert_eq!(right, a.def.act == 1, "{}", a.def.key);
        }
    }

    #[test]
    fn the_built_area_reads_back_and_names_known_meshes() {
        let gen_ = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/");
        let read = |n: &str| -> Desc {
            serde_json::from_slice(&std::fs::read(format!("{gen_}area/{n}/area.json")).unwrap())
                .unwrap()
        };
        let (d, open) = (read("cloister"), read("rowanfall"));
        // The picture is built from the same ground, things and gates that the game has.
        let c = knell_sim::Content::game().unwrap();
        // What one steps over, by its height.
        let mut high: std::collections::HashMap<String, f32> = std::collections::HashMap::new();
        let mut low = |mesh: &str, size: f32| {
            let top = *high.entry(mesh.into()).or_insert_with(|| {
                let b = std::fs::read(format!("{gen_}mesh/{mesh}.kmsh")).unwrap();
                let r = assets::Raw::parse(&b).unwrap();
                r.v.iter().map(|v| v.y).fold(0.0, f32::max)
            });
            top * size <= 0.62
        };
        // What one goes through or under: a gate, a lamp on a rope, a swing, ribbons on a line. The shrine marks a place to
        // travel to; the game wants nothing solid there.
        const PASSED: [&str; 6] = [
            "gatehouse_front",
            "lamp_hang",
            "sc_lamp",
            "swing",
            "ribbons",
            "shrine",
        ];
        let mut ghosts = vec![];
        // (What this release keeps shut need not be drawn from its newest data yet.)
        for a in c.areas.iter().filter(|a| c.released(a.def.act)) {
            let path = format!("{gen_}area/{}/area.json", a.def.key);
            if !std::path::Path::new(&path).exists() {
                // (Not built yet: the game keeps the way there shut.)
                assert_ne!(a.def.key, "cloister");
                continue;
            }
            let d: Desc = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            let again = "run tools/artgen/area.py";
            let near = |x: f32, y: f32| (x - y).abs() < 1e-3;
            assert_eq!(d.walk.len(), a.def.walk.len(), "{again}");
            for (p, w) in d.walk.iter().zip(&a.def.walk) {
                if let knell_sim::geom::Shape::Poly(w) = w {
                    let same =
                        |(a, b): (&[f32; 2], &knell_sim::V2)| near(a[0], b.x) && near(a[1], b.z);
                    assert!(p.len() == w.len() && p.iter().zip(w).all(same), "{again}");
                }
            }
            assert_eq!(d.props.len(), a.def.props.len(), "{again}");
            for (p, q) in d.props.iter().zip(&a.def.props) {
                let same = p.0 == q.mesh && near(p.1, q.at.x) && near(p.2, q.at.z);
                assert!(
                    same && near(p.3, q.yaw) && near(p.4, q.scale),
                    "{again}: {p:?}"
                );
                let drawn = d.place.iter().any(|m| near(m.1, p.1) && near(m.2, p.2));
                assert!(drawn != q.breaks.is_some(), "{again}: {p:?}");
            }
            // What breaks is drawn by itself, each at the place where the game has it.
            let things = a.things.iter().map(|t| &a.def.props[t.prop]);
            assert_eq!(d.breaks.len(), a.things.len(), "{again}");
            for (p, q) in d.breaks.iter().zip(things) {
                let same =
                    near(p.1, q.at.x) && near(p.2, q.at.z) && Some(&p.5) == q.breaks.as_ref();
                assert!(
                    same && near(p.3, q.yaw) && near(p.4, q.scale),
                    "{again}: {p:?}"
                );
                assert!(low(&p.0, 0.0), "(it is there)");
            }
            for l in d.lights.iter().filter_map(|l| l.of) {
                assert!(["candles", "oil"].contains(&&*d.breaks[l].5));
            }
            let gates: Vec<_> = a.def.gates.iter().map(|g| g.wall).collect();
            assert_eq!(d.gates, gates, "{again}");
            // Nothing tall and solid stands where one can walk: everything drawn on open ground is
            // either known to the game or low enough to step over.
            for m in &d.place {
                if low(&m.0, m.5) || PASSED.contains(&&*m.0) {
                    continue;
                }
                let room = a.ground.clearance(knell_sim::v2(m.1, m.2), u32::MAX);
                if room >= 0.3 {
                    ghosts.push(format!(
                        "{} in {}: {}, {} ({room:.1} m)",
                        m.0, a.def.key, m.1, m.2
                    ));
                }
            }
            // And the other way round: whatever stops one inside of the ground can be seen.
            for b in &a.def.block {
                let (lo, hi) = b.bounds();
                let seen = |m: &&Place| m.1 > lo.x && m.1 < hi.x && m.2 > lo.z && m.2 < hi.z;
                let water = d
                    .ground
                    .as_ref()
                    .is_some_and(|g| g.is_water(lo.x, lo.z, hi.x, hi.z));
                let house = d
                    .homes
                    .iter()
                    .any(|h| (h.1 - lo.x.max(h.1.min(hi.x))).hypot(h.2 - hi.z) < 8.0);
                if !water && !house && !d.place.iter().any(|m| seen(&m)) {
                    ghosts.push(format!("in {}: {b:?} is invisible", a.def.key));
                }
            }
        }
        assert!(
            ghosts.is_empty(),
            "one walks through it, or against nothing:\n{}",
            ghosts.join("\n")
        );
        assert!(!d.walk.is_empty() && d.lights.len() > 40);
        assert!(open.day > 0.5 && open.plants);
        for p in d.place.iter().chain(&open.place) {
            assert!(
                std::path::Path::new(&format!("{gen_}mesh/{}.kmsh", p.0)).exists(),
                "{}",
                p.0
            );
        }
    }
}
