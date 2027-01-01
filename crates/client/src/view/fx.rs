//! Effects, drawn anew each frame from small lists: stepped light, crescents in five key drawings, drawn sprites, strokes, flames, loose parts, spells.
//! `soft` is the reduced-flash mode: the same shapes, but no white frames, lower peaks, light that swells instead of jumping, lightning that stands
//! instead of flickering.

use std::f32::consts::{PI, TAU};
use std::rc::Rc;

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::{
    ArrayMesh, Image, ImageTexture, MeshInstance3D, MultiMesh, Node3D, ShaderMaterial,
};
use godot::obj::NewAlloc;
use godot::prelude::*;

use super::assets::{Assets, material, param};
use super::figure::Figure;
use super::lights::{CP, Hue, Light, PPM, SP, YS};
use super::moves::Cue;
use super::warned::{self, Rim};

mod choir;
mod crafts;
mod harvest;
mod salt;

type V3 = Vector3;
const PPM_F: f32 = PPM;
const FLOATS: usize = 20;
/// Loose parts on the floor at one time; the oldest go first.
const MAX_LOOSE: usize = 110;

/// Position on the pixel grid of the camera; moves by less than half a pixel, height errors go along the floor.
pub fn snap(p: V3) -> V3 {
    let v = p.y * YS * CP - p.z * SP;
    let e = (v * PPM).round() / PPM - v;
    V3::new((p.x * PPM).round() / PPM, p.y, p.z - e / SP)
}

fn inside(polys: &[Vec<[f32; 2]>], p: V3) -> bool {
    polys.iter().any(|q| {
        let mut odd = false;
        for i in 0..q.len() {
            let ([ax, az], [bx, bz]) = (q[i], q[(i + 1) % q.len()]);
            if (az > p.z) != (bz > p.z) && p.x < (bx - ax) * (p.z - az) / (bz - az) + ax {
                odd = !odd;
            }
        }
        odd
    })
}
/// Turn a loose thing the short way until its thinnest side is up; returns that and the height of its middle.
fn lie_down(b: Basis, half: V3) -> (Basis, f32) {
    let axes = b.to_cols();
    let k = if half.x <= half.y && half.x <= half.z {
        0
    } else {
        1 + usize::from(half.z < half.y)
    };
    let up = if axes[k].y < 0.0 { V3::DOWN } else { V3::UP };
    let turn = match axes[k].try_normalized() {
        Some(a) if a.dot(up) < 0.9999 => {
            Basis::from_quaternion(Quaternion::from_rotation_arc(a, up))
        }
        _ => Basis::IDENTITY,
    };
    (turn * b, [half.x, half.y, half.z][k].max(0.02))
}

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32) / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.saturating_sub(1))
    }
    fn ball(&mut self) -> V3 {
        V3::new(
            self.range(-1.0, 1.0),
            self.range(-1.0, 1.0),
            self.range(-1.0, 1.0),
        )
    }
}

struct Batch {
    mm: Gd<MultiMesh>,
    buf: Vec<f32>,
    n: usize,
    max: usize,
}
impl Batch {
    fn push(&mut self, p: V3, sx: f32, sz: f32, color: [f32; 4], custom: [f32; 4]) {
        if self.n >= self.max {
            return;
        }
        let at = self.n * FLOATS;
        self.buf[at..at + 12]
            .copy_from_slice(&[sx, 0.0, 0.0, p.x, 0.0, 1.0, 0.0, p.y, 0.0, 0.0, sz, p.z]);
        self.buf[at + 12..at + 16].copy_from_slice(&color);
        self.buf[at + 16..at + 20].copy_from_slice(&custom);
        self.n += 1;
    }
    fn flush(&mut self) {
        if self.n > 0 {
            self.mm.set_buffer(&PackedFloat32Array::from(&self.buf[..]));
        }
        self.mm.set_visible_instance_count(self.n as i32);
        self.n = 0;
    }
}

#[derive(Clone, Copy)]
pub struct Look {
    pub g: f32,
    pub drag: f32,
    /// shade level at the start and at the end
    pub l0: f32,
    pub l1: f32,
    pub bounce: f32,
    pub tail: f32,
    pub delay: f32,
    /// class of the drawing: 10 is above fog and light, 11 also gets no fog
    pub cls: f32,
    /// 2 shines, 0 is lit by the scene
    pub flag: f32,
}
const LOOK: Look = Look {
    g: 0.0,
    drag: 0.0,
    l0: 0.0,
    l1: 0.0,
    bounce: 0.0,
    tail: 0.0,
    delay: 0.0,
    cls: 10.0,
    flag: 2.0,
};

/// half as thick as a barrel that rolls, metres
const BARREL: f32 = 0.42;

struct Part {
    p: V3,
    v: V3,
    f: &'static str,
    ramp: u8,
    life: f32,
    t: f32,
    o: Look,
    mirror: bool,
}
struct Stroke {
    a: V3,
    o: V3,
    len: f32,
    w: f32,
    ramp: u8,
    life: f32,
    t: f32,
}
struct Slash {
    node: Gd<MeshInstance3D>,
    t: f32,
    hold: f32,
    x: V3,
    y: V3,
    p: V3,
    rad: f32,
    s: f32,
    sweep: f32,
    ramp: u8,
    last: i32,
    hot: bool,
}
struct Chunk {
    node: Gd<MeshInstance3D>,
    p: V3,
    b: Basis,
    v: V3,
    w: V3,
    r: f32,
    t: f32,
    rest: bool,
    life: f32,
    /// half extents of the mesh, scaled
    half: V3,
    fade: f32,
    tick: i64,
    trail: bool,
}
struct Glow {
    p: V3,
    r: f32,
    s: f32,
    hue: Hue,
    t: f32,
    life: f32,
}
struct Splat {
    p: V3,
    cell: u16,
    from: f32,
    mirror: bool,
    ramp: u8,
}
struct Crack {
    a: V3,
    b: V3,
    w: f32,
    t0: f32,
    hot: f32,
    ramp: u8,
}
struct Bolt {
    id: u32,
    p: V3,
    dir: V3,
    hue: Hue,
    ramp: u8,
    size: f32,
    small: bool,
    /// a feather of sheet iron, not a flame
    feather: Option<Gd<MeshInstance3D>>,
    age: f32,
}
struct Charge {
    who: u32,
    p: V3,
    t: f32,
    dur: f32,
}
/// The warning shapes a blow can have.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Circle(f32),
    /// reach, half angle in radians
    Cone(f32, f32),
    /// half width, length; starts at the position and runs forward
    Lane(f32, f32),
    /// outer and inner radius
    Ring(f32, f32),
}
impl Shape {
    /// As the shaders have it: number, half width, half length, inner radius or half angle, and how far ahead its middle lies.
    fn sizes(self) -> (f32, f32, f32, f32, f32) {
        match self {
            Shape::Circle(r) => (0.0, r, r, 0.0, 0.0),
            Shape::Cone(r, a) => (1.0, r, r, a, 0.0),
            Shape::Lane(w, l) => (2.0, w, l * 0.5, 0.0, l * 0.5),
            Shape::Ring(r, i) => (3.0, r, r, i, 0.0),
        }
    }
}
struct Warning {
    id: u32,
    node: Gd<MeshInstance3D>,
    t: f32,
    dur: f32,
    out: f32,
    shape: Shape,
    at: Transform3D,
}
/// A ring that runs outwards over the floor.
struct Wave {
    id: u32,
    node: Gd<MeshInstance3D>,
    p: V3,
    r: f32,
    inner: f32,
    /// a warning, not something of ours
    hostile: bool,
    seen: bool,
}
/// Something that comes down from above.
struct Falling {
    node: Gd<MeshInstance3D>,
    p: V3,
    left: f32,
    spin: V3,
    hot: bool,
}
struct Nova {
    p: V3,
    r: f32,
    /// time since the cast began, and since it went off
    cast: f32,
    dur: f32,
    fired: Option<f32>,
    ring: Gd<MeshInstance3D>,
    angel: Gd<MeshInstance3D>,
    blades: Vec<Gd<MeshInstance3D>>,
    trail: f32,
    /// Somebody else's, or one that a newer spell has pushed aside: only the drawing on the floor and a few low blades.
    quiet: bool,
}
struct Pour {
    last: f32,
    p: V3,
    r: f32,
    t: f32,
    feast: bool,
    quiet: f32,
    /// The other one of a Feast: where this wave is inside of it there is no rim, and nothing splashes.
    other: Option<V3>,
    /// It belongs to a Feast, as one of its waves or as what was poured before. Of those round one middle only the one that is
    /// farthest out has a rim; `under`: how far this one is behind it, 0 to 1.
    joined: bool,
    under: f32,
    node: Gd<MeshInstance3D>,
}
/// Whose bowl it was, and how much of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Poured {
    /// Two as one.
    Feast,
    Own,
    Friend,
    /// A little of it, by a rule of the tree or of a thing.
    Splash,
}
impl Poured {
    /// 0: all of it is seen; towards 1 it is lower, paler and dries sooner.
    fn quiet(self) -> f32 {
        match self {
            Poured::Feast | Poured::Own => 0.0,
            Poured::Friend => 0.5,
            Poured::Splash => 1.0,
        }
    }
}
/// Waves whose middles are no farther from each other are round the same one.
const JOINS: f32 = 1.5;
/// So long the floor stays wet.
const DRIES: f32 = 2.6;
impl Pour {
    fn long(&self) -> f32 {
        0.62 + 0.05 * self.r
    }
    fn dries(&self) -> f32 {
        DRIES * (1.0 - 0.65 * self.quiet)
    }
    /// Whether its front at `p` has run into the other one.
    fn sunk(&self, p: V3) -> bool {
        let inside = |o: V3| (p - o).length() < self.last - 0.4;
        self.under > 0.5 || self.other.is_some_and(inside)
    }
    /// How far it has come: fast out of the bowl, slower as it spreads.
    fn front(&self) -> f32 {
        let u = self.t / self.long();
        self.r * (1.0 - (1.0 - u.min(1.0)).powf(1.9)) + (u - 1.0).max(0.0) * 0.3
    }
}
/// Two who pour as one: a table laid between them, for a moment.
struct Feast {
    t: f32,
    /// what stands there, its place, how it is turned, and when its cup goes up (below 0: it has none)
    set: Vec<(Gd<MeshInstance3D>, V3, f32, f32)>,
    along: Vec<V3>,
}
const FEAST: f32 = 1.9;
struct Beam {
    id: u32,
    p: V3,
    node: Gd<MeshInstance3D>,
    t: f32,
    gone: Option<f32>,
    tier: u8,
}
struct Rolling {
    id: u32,
    node: Gd<MeshInstance3D>,
    p: V3,
    yaw: f32,
    turned: f32,
    /// a wheel burns; a barrel rolls through water
    lit: bool,
    dust: f32,
    barrel: bool,
}

/// What the effects have to know about the figures.
#[derive(Clone, Copy)]
pub struct Seen {
    pub id: u32,
    pub p: V3,
    pub chest: V3,
    pub r: f32,
}

pub struct Fx {
    /// Seconds of this frame without any slow motion: warnings keep the time of the world.
    pub real: f32,
    /// Lights for this frame only: place, radius, strength, hue.
    pub steady: Vec<(V3, f32, f32, Hue)>,
    waves: Vec<Wave>,
    falling: Vec<Falling>,
    pub soft: bool,
    /// So many particles at once, at most; loose pieces a tenth of that.
    pub budget: usize,
    /// Where anybody stands who is alive.
    fighters: Vec<V3>,
    pub t: f32,
    pub lights: Vec<Light>,
    /// 1 while a great spell burns
    pub dim: f32,
    dim_now: f32,
    pub trauma: f32,
    pub rng: Rng,
    /// walkable polygons: loose parts stay inside
    pub ground: Vec<Vec<[f32; 2]>>,
    a: Rc<Assets>,
    root: Gd<Node3D>,
    sprites: Batch,
    strokes_mm: Batch,
    flames: Batch,
    marks: Batch,
    ticking: Vec<Gd<ShaderMaterial>>,
    /// effects that leave the rims of warnings free
    cleared: Vec<Gd<ShaderMaterial>>,
    /// where rims are in this frame, and which of them cross which tile of the picture
    hot: Vec<Rim>,
    /// weathercocks that throw their feathers in this moment
    pub cocks: Vec<V3>,
    rim_tiles: Option<Gd<ImageTexture>>,
    slash_mat: Gd<ShaderMaterial>,
    ring_mat: Gd<ShaderMaterial>,
    pub warn_mat: Gd<ShaderMaterial>,
    pour_mat: Gd<ShaderMaterial>,
    beam_mat: Gd<ShaderMaterial>,
    pub mark_mat: Gd<ShaderMaterial>,
    parts: Vec<Part>,
    strokes: Vec<Stroke>,
    slashes: Vec<Slash>,
    chunks: Vec<Chunk>,
    glows: Vec<Glow>,
    splats: Vec<Splat>,
    cracks: Vec<Crack>,
    bolts: Vec<Bolt>,
    charges: Vec<Charge>,
    /// times of the last impacts, for the reduced-flash budget
    struck: Vec<f32>,
    harvest: harvest::Harvest,
    crafts: crafts::Crafts,
    nets: Vec<salt::Net>,
    spouts: Vec<salt::Spout>,
    /// pieces of the wall of water, and how many of them are used
    breaker: Vec<Gd<MeshInstance3D>>,
    breaking: usize,
    /// open water lies around: waves are of water
    pub sea: bool,
    /// middle of the picture on the ground
    pub centre: V3,
    /// half its width and depth in metres
    pub half: (f32, f32),
    /// earth and grass do not crack like stone
    pub soil: bool,
    /// what falls out of the sky where the game says it is skulls
    pub sky: Option<&'static str>,
    warnings: Vec<Warning>,
    novas: Vec<Nova>,
    pours: Vec<Pour>,
    feasts: Vec<Feast>,
    beams: Vec<Beam>,
    rolling: Vec<Rolling>,
    next: u32,
}

impl Fx {
    pub fn new(a: &Rc<Assets>, root: &Gd<Node3D>) -> Self {
        let mut root = root.clone();
        let slash_mat = material("slash", &[]);
        let sprite = material("sprite", &[("atlas", a.atlas.to_variant())]);
        let stroke = material("stroke", &[]);
        let flame = material("flame", &[]);
        let mark_mat = material("ground", &[("mark", true.to_variant())]);
        let mut batch = |n: usize, m: &Gd<ShaderMaterial>, flat: bool| {
            let (node, mm) = if flat {
                a.batch(&a.plane, m, n)
            } else {
                a.batch(&a.quad, m, n)
            };
            root.add_child(&node);
            Batch {
                mm,
                buf: vec![0.0; n * FLOATS],
                n: 0,
                max: n,
            }
        };
        let (sprites, strokes_mm) = (batch(3200, &sprite, false), batch(2400, &stroke, false));
        let (flames, marks) = (batch(700, &flame, false), batch(260, &mark_mat, true));
        let ring_mat = material("ring", &[("r_a", f32::from(a.ramp.soul).to_variant())]);
        let (warn_mat, pour_mat, beam_mat) = (
            material("telegraph", &[]),
            material("pour", &[]),
            material("beam", &[]),
        );
        Self {
            real: 0.0,
            steady: Vec::new(),
            waves: Vec::new(),
            falling: Vec::new(),
            soft: false,
            budget: 900,
            fighters: vec![],
            t: 0.0,
            lights: Vec::new(),
            dim: 0.0,
            dim_now: 0.0,
            trauma: 0.0,
            rng: Rng::new(77),
            ground: vec![],
            a: a.clone(),
            root,
            sprites,
            strokes_mm,
            flames,
            marks,
            ticking: vec![
                sprite.clone(),
                flame.clone(),
                ring_mat.clone(),
                warn_mat.clone(),
                pour_mat.clone(),
                beam_mat.clone(),
            ],
            cleared: vec![
                sprite.clone(),
                stroke.clone(),
                flame.clone(),
                ring_mat.clone(),
                warn_mat.clone(),
                pour_mat.clone(),
                beam_mat.clone(),
                slash_mat.clone(),
            ],
            hot: vec![],
            cocks: vec![],
            rim_tiles: None,
            slash_mat,
            ring_mat,
            warn_mat,
            pour_mat,
            beam_mat,
            mark_mat,
            parts: vec![],
            strokes: vec![],
            slashes: vec![],
            chunks: vec![],
            glows: vec![],
            splats: vec![],
            cracks: vec![],
            bolts: vec![],
            charges: vec![],
            struck: vec![],
            harvest: harvest::Harvest::default(),
            crafts: crafts::Crafts::default(),
            nets: vec![],
            spouts: vec![],
            breaker: vec![],
            breaking: 0,
            sea: false,
            centre: V3::ZERO,
            half: (7.0, 6.1),
            soil: false,
            sky: None,
            warnings: vec![],
            novas: vec![],
            pours: vec![],
            feasts: vec![],
            beams: vec![],
            rolling: vec![],
            next: 1,
        }
    }

    // --- immediate drawing: valid for one frame ----------------------------------------------------------------------------------------
    #[allow(clippy::too_many_arguments)]
    fn sprite(
        &mut self,
        p: V3,
        cell: u16,
        ramp: u8,
        level: f32,
        cls: f32,
        flag: f32,
        mirror: bool,
        bias: f32,
    ) {
        let m = if mirror { 1.0 } else { 0.0 };
        self.sprites.push(
            p,
            1.0,
            1.0,
            [0.0, 0.0, m, bias],
            [f32::from(cell), f32::from(ramp), level, cls + flag * 0.25],
        );
    }
    pub fn dot(&mut self, p: V3, big: bool, ramp: u8, level: f32, bias: f32) {
        let c = if big {
            self.a.sheet.dot2[0]
        } else {
            self.a.sheet.dot1[0]
        };
        self.sprite(p, c, ramp, level, 10.0, 2.0, false, bias);
    }
    /// Rings of the water round whoever stands in it.
    pub fn wades(&mut self, p: V3, r: f32, deep: f32) {
        let rain = self.a.ramp.foam;
        let beat = (self.t * 8.0).floor();
        for k in 0..2 {
            let u = ((beat / 8.0) * 0.7 + 0.5 * k as f32 + p.x * 0.3).fract();
            let q = r + 0.10 + deep * 0.3 + 0.32 * u;
            for i in 0..14 {
                let a = TAU * (i as f32 + 0.5 * k as f32) / 14.0;
                // broken, and thinner the wider it runs
                if (i * 5 + k * 3 + beat as i32 / 3) % 7 < 2 + (u * 4.0) as i32 {
                    continue;
                }
                let at = |a: f32| p + V3::new(q * a.cos(), 0.03, q * 0.85 * a.sin());
                self.stroke(at(a), at(a + 0.34), 1.0, rain, 5.5 - 2.5 * u);
            }
        }
    }
    /// Wasps round `p`, `r` metres wide. `mood` 0: bees at home, 1: they sting, 2: beside themselves, low over the ground, and harmless.
    pub fn swarm(&mut self, seed: u32, p: V3, r: f32, n: usize, mood: u8) {
        let t = (self.t * 24.0).floor() / 24.0;
        let (ink, gold) = (self.a.ramp.ink, self.a.ramp.gold);
        let at = |i: usize, t: f32| {
            let mut g = Rng::new(u64::from(seed) * 977 + i as u64);
            let (a, q, h, w) = (
                g.range(0.0, TAU),
                g.unit().sqrt(),
                g.unit(),
                g.range(0.6, 1.4),
            );
            let (fast, low, high) =
                [(1.1, 0.5, 1.2), (4.6, 0.15, 1.0), (1.5, 0.05, 0.30)][usize::from(mood.min(2))];
            let turn = a + t * fast * w * if i.is_multiple_of(2) { 1.0 } else { -1.0 };
            // each on a crooked loop of its own, that comes back through the middle
            let q = r * (0.25 + 0.75 * q) * (0.72 + 0.28 * (t * fast * 1.7 + a * 3.0).sin());
            let y = low + (high - low) * h + 0.16 * (t * fast * 1.3 * w + a).sin();
            p + V3::new(q * turn.cos(), y, q * turn.sin() * 0.9)
        };
        for i in 0..n {
            let (now, was) = (at(i, t), at(i, t - 0.045));
            if mood == 1 {
                self.stroke(was, now, 1.0, gold, 4.5);
            }
            // a dark half and a yellow one
            let big = mood > 0;
            self.dot(now, big, ink, 0.8, 0.0);
            let half = if big { 0.045 } else { 0.022 };
            let side = if (now.x - was.x) > 0.0 { half } else { -half };
            self.dot(now + V3::new(side, 0.0, 0.03), big, gold, -0.8, 0.0);
        }
    }
    /// Smoke that stands over a pot of wet straw and leans with the wind. It needs no memory, and no place among the sparks.
    pub fn reek(&mut self, seed: u32, p: V3, n: usize) {
        let ramp = self.a.ramp.dust;
        self.plume(
            seed,
            p,
            n,
            (V3::new(0.9, 0.0, 0.0), 1.8, 0.16),
            (ramp, 0.6, false),
        );
    }
    /// The same with a wind of its own: where it leans to, how high it goes, how far it spreads; its colour and shade.
    pub fn plume(
        &mut self,
        seed: u32,
        p: V3,
        n: usize,
        (lean, high, wide): (V3, f32, f32),
        (ramp, level, big): (u8, f32, bool),
    ) {
        let t = (self.t * 12.0).floor() / 12.0;
        for i in 0..n {
            let turn = t * 0.30 + i as f32 / n as f32;
            let mut g = Rng::new(u64::from(seed) * 131 + i as u64 * 7 + turn.floor() as u64 * 7919);
            let u = turn.fract();
            let q = p
                + lean * (u * u)
                + V3::new(
                    (0.03 + wide * u) * g.range(-1.0, 1.0) + 0.08 * (u * 8.0 - t).sin(),
                    0.45 + high * u + 0.05 * g.unit(),
                    g.range(-0.06, 0.06),
                );
            if big {
                // billows that grow, turn and fray
                let of = &self.a.sheet.smoke;
                let cell = of[((u * of.len() as f32) as usize).min(of.len() - 1)];
                self.sprite(q, cell, ramp, level, 10.0, 0.0, g.unit() < 0.5, 0.0);
                continue;
            }
            let of = if u < 0.18 {
                &self.a.sheet.dustS
            } else {
                &self.a.sheet.dust
            };
            // thick where it leaves the pot, a few flakes at the end
            let k = ((u - 0.18).max(0.0) / 0.82 * of.len() as f32) as usize;
            let cell = of[if u < 0.18 { 0 } else { k.min(of.len() - 1) }];
            self.sprite(
                q,
                cell,
                ramp,
                level - 1.4 * u,
                10.0,
                0.0,
                g.unit() < 0.5,
                0.0,
            );
        }
    }
    pub fn leaf(&mut self, p: V3, cell: u16, ramp: u8, level: f32, mirror: bool) {
        self.sprite(p, cell, ramp, level, 10.0, 0.0, mirror, 0.0);
    }
    pub fn stroke(&mut self, a: V3, b: V3, w: f32, ramp: u8, level: f32) {
        let o = b - a;
        self.strokes_mm.push(
            a,
            1.0,
            1.0,
            [
                f32::from(ramp) / 255.0,
                level / 8.0,
                0.0,
                (10.0 + 0.5 + 0.05) / 32.0,
            ],
            [o.x, o.y, o.z, w],
        );
    }
    /// height and half width in pixels
    pub fn flame(&mut self, p: V3, h: f32, w: f32, seed: f32, ramp: u8, level: f32) {
        let (mut h, mut w) = (h, w);
        // fire on the floor burns low and thin where a blow is about to fall
        if p.y < 0.4 && self.hot.iter().any(|r| r.inside(p.x, p.z) > 0.0) {
            if (seed * 7.31).fract() < 0.4 {
                return;
            }
            (h, w) = (h * 0.55, w * 0.8);
        }
        self.flames.push(
            p,
            1.0,
            1.0,
            [(level + 4.0) / 8.0, 0.0, 0.0, 0.0],
            [h, w, seed, f32::from(ramp)],
        );
    }
    pub fn light(&mut self, p: V3, r: f32, s: f32, hue: Hue, casts: bool) {
        self.lights.push(Light {
            p: [p.x, p.y, p.z],
            r,
            s,
            hue,
            casts,
        });
    }
    /// Contact shadow: the floor itself, darker, under something. Half sizes in metres.
    pub fn mark(&mut self, p: V3, rx: f32, rz: f32, depth: f32) {
        self.marks.push(
            V3::new(p.x, 0.004, p.z),
            rx * 2.0,
            rz * 2.0,
            [0.0; 4],
            [depth, 0.0, 0.0, 0.0],
        );
    }

    // --- emitters ----------------------------------------------------------------------------------------------------------------------
    fn cells(&self, f: &str) -> &[u16] {
        let s = &self.a.sheet;
        match f {
            "dust" => &s.dust,
            "dustS" => &s.dustS,
            "smoke" => &s.smoke,
            "dot1" => &s.dot1,
            "dot2" => &s.dot2,
            "dot3" => &s.dot3,
            "twinkle" => &s.twinkle,
            "hit" => &s.hit,
            "splash" => &s.splash,
            "ripple" => &s.ripple,
            "shard" => &s.shard,
            _ => &s.glow2,
        }
    }
    fn part(&mut self, p: V3, v: V3, f: &'static str, ramp: u8, life: f32, o: Look) {
        // What only fills the air goes first when there is much.
        let filler = f.starts_with("dust");
        let most = if filler { self.budget / 3 } else { self.budget };
        if self.parts.len() >= most {
            return;
        }
        let mirror = self.rng.unit() < 0.5;
        self.parts.push(Part {
            p,
            v,
            f,
            ramp,
            life,
            t: -o.delay,
            o,
            mirror,
        });
    }
    pub fn sparks(&mut self, p: V3, dir: V3, n: usize, v: f32, ramp: u8, spread: f32) {
        for i in 0..n {
            let u = (dir + self.rng.ball() * spread + V3::new(0.0, 0.35, 0.0)).normalized_or_zero()
                * (v * self.rng.range(0.35, 1.0));
            let at = p + self.rng.ball() * 0.1;
            let life = self.rng.range(0.18, 0.55);
            let tail = self.rng.range(0.02, 0.05);
            let o = Look {
                g: 9.0,
                drag: 2.0,
                l0: if self.soft { 0.0 } else { 1.5 },
                l1: -3.0,
                bounce: 0.35,
                tail,
                ..LOOK
            };
            self.part(
                at,
                u,
                if i % 3 == 0 { "dot2" } else { "dot1" },
                ramp,
                life,
                o,
            );
        }
    }
    pub fn dust(&mut self, p: V3, n: usize, r: f32, v: f32, big: bool) {
        for i in 0..n {
            let a = TAU * i as f32 / n as f32 + self.rng.range(-0.3, 0.3);
            let o = V3::new(a.cos(), 0.0, a.sin() * 0.85);
            let vel =
                o * (v * self.rng.range(0.6, 1.1)) + V3::new(0.0, self.rng.range(0.1, 0.7), 0.0);
            let life = self.rng.range(0.40, 0.70) * if big { 1.0 } else { 0.7 };
            let l0 = self.rng.range(-0.4, 0.4);
            let f = if big && i % 3 != 2 { "dust" } else { "dustS" };
            self.part(
                p + o * r + V3::new(0.0, 0.12, 0.0),
                vel,
                f,
                self.a.ramp.dust,
                life,
                Look {
                    drag: 5.0,
                    l0,
                    l1: 0.0,
                    flag: 0.0,
                    ..LOOK
                },
            );
        }
    }
    pub fn blood(&mut self, p: V3, dir: V3, n: usize, v: f32) {
        let ramp = self.a.ramp.gore;
        for i in 0..n {
            let u = (dir * 1.3 + self.rng.ball() * 0.55 + V3::new(0.0, 0.55, 0.0))
                .normalized_or_zero()
                * (v * self.rng.range(0.35, 1.0));
            let at = p + self.rng.ball() * 0.08;
            let life = self.rng.range(0.35, 0.8);
            let tail = self.rng.range(0.02, 0.06);
            let f = if i % 5 == 0 {
                "dot3"
            } else if i % 2 == 1 {
                "dot2"
            } else {
                "dot1"
            };
            self.part(
                at,
                u,
                f,
                ramp,
                life,
                Look {
                    g: 11.0,
                    drag: 1.2,
                    l0: 0.2,
                    l1: -1.6,
                    tail,
                    ..LOOK
                },
            );
        }
        for i in 0..1 + n / 16 {
            let b = self.rng.ball();
            let at = V3::new(p.x, 0.02, p.z)
                + dir * self.rng.range(0.3, 1.5)
                + V3::new(b.x, 0.0, b.z) * 0.5;
            let from = self.t + self.rng.range(0.05, 0.22);
            let cell = self.a.sheet.splat[i % self.a.sheet.splat.len()];
            self.splats.push(Splat {
                p: snap(V3::new(at.x, 0.02, at.z)),
                cell,
                from,
                mirror: dir.x < 0.0,
                ramp,
            });
        }
        // old stains go, they are a budget like everything else
        let over = self.splats.len().saturating_sub(40);
        self.splats.drain(..over);
    }
    pub fn twinkle(&mut self, p: V3, n: usize, r: f32, ramp: u8) {
        for _ in 0..n {
            let at = p + self.rng.ball() * r;
            let v = V3::new(0.0, self.rng.range(0.0, 0.5), 0.0);
            let o = Look {
                delay: self.rng.range(0.0, 0.25),
                l0: 0.5,
                l1: 0.5,
                ..LOOK
            };
            let life = self.rng.range(0.22, 0.34);
            self.part(at, v, "twinkle", ramp, life, o);
        }
    }
    pub fn rays(&mut self, p: V3, n: usize, r0: f32, r1: f32, w: f32, ramp: u8, life: f32) {
        for i in 0..n {
            let a = TAU * (i as f32 + self.rng.range(-0.3, 0.3)) / n as f32;
            let o = V3::new(a.cos(), a.sin() / 0.85, 0.0);
            let len = (r1 - r0) * self.rng.range(0.6, 1.0);
            let s = Stroke {
                a: p + o * r0,
                o,
                len,
                w: w * self.rng.range(0.6, 1.0),
                ramp,
                life: life * self.rng.range(0.8, 1.2),
                t: 0.0,
            };
            self.strokes.push(s);
        }
    }
    pub fn glow(&mut self, p: V3, r: f32, s: f32, hue: Hue, life: f32) {
        self.glows.push(Glow {
            p,
            r,
            s,
            hue,
            t: 0.0,
            life,
        });
    }
    fn hit_star(&mut self, p: V3, ramp: u8) {
        let l = if self.soft { -3.4 } else { 0.0 };
        self.part(
            p,
            V3::ZERO,
            "hit",
            ramp,
            0.17,
            Look {
                cls: 11.0,
                l0: l,
                l1: l,
                ..LOOK
            },
        );
    }
    pub fn floor_cracks(&mut self, p: V3, n: usize, r: f32, hot: f32, ramp: u8) {
        for i in 0..n {
            let mut a = TAU * i as f32 / n as f32 + self.rng.range(-0.25, 0.25);
            let mut q = p;
            let l = r * self.rng.range(0.5, 1.0) / 4.0;
            for k in 0..4 {
                let o = V3::new(a.cos(), 0.0, a.sin()) * l;
                self.cracks.push(Crack {
                    a: q,
                    b: q + o,
                    w: 3.4 - 0.8 * k as f32,
                    t0: self.t,
                    hot,
                    ramp,
                });
                q += o;
                a += self.rng.range(-0.4, 0.4);
            }
        }
        let over = self.cracks.len().saturating_sub(320);
        self.cracks.drain(..over);
    }

    /// A crescent in the plane of `fwd` and across `up`.
    #[allow(clippy::too_many_arguments)]
    fn slash(
        &mut self,
        p: V3,
        fwd: V3,
        up: V3,
        rad: f32,
        dirn: f32,
        sweep: f32,
        thick: f32,
        ramp: u8,
        hot: bool,
    ) {
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&self.a.quad);
        m.set_material_override(&self.slash_mat);
        m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        self.root.add_child(&m);
        let y = fwd.normalized();
        let z = (up - y * up.dot(y)).normalized();
        let x = y.cross(z);
        m.set_global_transform(Transform3D::new(
            Basis::from_cols(x * rad * 2.0, y * rad * 2.0, z),
            p,
        ));
        let seed = self.rng.range(0.0, 9.0);
        for (k, v) in [
            ("ramp", f32::from(ramp)),
            ("sweep", sweep),
            ("thick", thick),
            ("dirn", dirn),
            ("seed", seed),
            ("key", 0.0),
            ("cool", if self.soft { 1.0 } else { 0.0 }),
        ] {
            param(&mut m, k, v);
        }
        self.slashes.push(Slash {
            node: m,
            t: 0.0,
            hold: 0.05,
            x,
            y,
            p,
            rad,
            s: dirn,
            sweep,
            ramp,
            last: -1,
            hot,
        });
    }
    /// Speed strokes and sparkles thrown off the head of the crescent.
    fn dress_slash(&mut self, i: usize, k: usize) {
        let s = &self.slashes[i];
        let (p, x, y, sg, sweep, rad, ramp, hot) =
            (s.p, s.x, s.y, s.s, s.sweep, s.rad, s.ramp, s.hot);
        for n in 0..[5, 6, 4, 2, 0, 0][k.min(5)] {
            let a = sweep
                * ([0.05, 0.42, 0.48, 0.5, 0.5, 0.5][k.min(5)] - self.rng.range(0.0, 0.32))
                * sg;
            let q = x * a.sin() + y * a.cos();
            let tan = (x * a.cos() - y * a.sin()) * sg;
            let r = rad * self.rng.range(0.86, 1.12);
            let st = Stroke {
                a: p + q * r,
                o: (tan + q * 0.25).normalized(),
                len: self.rng.range(0.5, 1.1) * rad * 0.6,
                w: self.rng.range(1.0, 2.4),
                ramp,
                life: self.rng.range(0.10, 0.17),
                t: 0.0,
            };
            self.strokes.push(st);
            if hot && n % 2 == 0 {
                let v = tan * self.rng.range(1.5, 4.0);
                let life = self.rng.range(0.2, 0.4);
                self.part(
                    p + q * r,
                    v,
                    if n % 4 == 0 { "twinkle" } else { "dot2" },
                    ramp,
                    life,
                    Look {
                        g: 3.0,
                        drag: 3.0,
                        l0: 1.0,
                        l1: -1.5,
                        ..LOOK
                    },
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn chunk(
        &mut self,
        mesh: &Gd<ArrayMesh>,
        x: Transform3D,
        v: V3,
        w: V3,
        life: f32,
        trail: bool,
    ) {
        if self.chunks.len() >= MAX_LOOSE.min(self.budget / 5) {
            let mut c = self.chunks.remove(0);
            c.node.queue_free();
        }
        let mut n = self.a.thing(mesh, 12.0, self.chunks.len());
        self.root.add_child(&n);
        n.set_global_transform(x);
        let half = mesh.get_aabb().size * 0.5 * x.basis.get_scale();
        let r = half.x.min(half.y).min(half.z).max(0.03);
        self.chunks.push(Chunk {
            node: n,
            p: x.origin,
            b: x.basis,
            v,
            w,
            r,
            t: 0.0,
            rest: false,
            life,
            half,
            fade: 0.0,
            tick: -1,
            trail,
        });
    }
    pub fn toss(&mut self, name: &str, p: V3, n: usize, v: f32, up: f32) {
        // out in the open it is clods that fly, not stones
        let name = if self.soil && name == "rock" {
            "clod"
        } else {
            name
        };
        let mesh = self.a.mesh(name);
        let n = n.min((self.budget / 10).saturating_sub(self.chunks.len()));
        for _ in 0..n {
            let mut o = self.rng.ball();
            o.y = 0.0;
            let s = self.rng.range(0.75, 1.25);
            let b = Basis::from_euler(EulerOrder::YXZ, self.rng.ball() * PI)
                * Basis::from_scale(V3::splat(s));
            let vel = o.normalized_or_zero() * (v * self.rng.range(0.4, 1.0))
                + V3::new(0.0, up * self.rng.range(0.6, 1.1), 0.0);
            let spin = self.rng.ball() * 14.0;
            let life = self.rng.range(0.8, 1.9);
            self.chunk(
                &mesh,
                Transform3D::new(b, p + o * 0.25),
                vel,
                spin,
                life,
                false,
            );
        }
    }
    /// The body comes apart where it stands.
    pub fn burst(&mut self, f: &Figure, dir: V3, power: f32) {
        if f.is_made() {
            return self.break_up(f, dir, power);
        }
        if f.kind.is_reflection() {
            return self.shatter(f.pose.pos);
        }
        let names = f.mesh_names();
        let ps: Vec<_> = names
            .iter()
            .flat_map(|n| self.a.pieces(n).to_vec())
            .collect();
        let c = f.center();
        for q in ps.iter() {
            let bone = f.gs[q.bone]
                * self.a.lib.rest_g[q.bone].affine_inverse()
                * Transform3D::new(Basis::IDENTITY, q.at);
            let x = f.shown * bone;
            let mut out = x.origin - c;
            out.y *= 0.4;
            let v = out.normalized_or_zero() * self.rng.range(0.8, 2.2)
                + dir * (power * self.rng.range(0.7, 1.3))
                + V3::new(0.0, self.rng.range(1.8, 4.4), 0.0);
            let spin = self.rng.ball() * self.rng.range(3.0, 9.0);
            let life = self.rng.range(1.6, 3.0);
            self.chunk(&q.mesh, x, v, spin, life, true);
        }
        self.drop_weapon(f, dir * (power * 0.8));
        self.toss("bone", c, 5, 3.0, 4.4);
    }
    pub fn drop_weapon(&mut self, f: &Figure, push: V3) {
        if let Some((w, x)) = f.weapon() {
            let v = push
                + V3::new(
                    self.rng.range(-1.0, 1.0),
                    self.rng.range(3.0, 5.0),
                    self.rng.range(-1.0, 1.0),
                );
            let spin = self.rng.ball() * 12.0;
            self.chunk(&self.a.mesh(&w), x, v, spin, 2.4, false);
        }
    }
    /// The boss's wheel breaks in pieces.
    /// Gold comes down like rain.
    pub fn coins(&mut self, at: V3, n: usize) {
        self.toss("coin_loose", at, n, 3.6, 4.2);
        let gold = self.a.ramp.gold;
        self.twinkle(at, 12, 0.8, gold);
        self.sparks(at, V3::UP, 16, 5.0, gold, 0.9);
    }
    pub fn break_wheel(&mut self, x: Transform3D) {
        let c = x.origin;
        self.toss("bone", c, 10, 5.0, 6.0);
        self.toss("skull", c, 3, 4.0, 6.0);
        self.toss("rock", c, 8, 5.0, 5.0);
        let (ember, dust) = (self.a.ramp.ember, self.a.ramp.dust);
        self.sparks(c, V3::UP, 50, 10.0, ember, 1.2);
        self.rays(c, 12, 0.4, 2.8, 3.0, dust, 0.2);
        let mesh = self.a.mesh("wheel");
        let v = V3::new(self.rng.range(-1.5, 1.5), 5.5, -2.0);
        self.chunk(&mesh, x, v, V3::new(2.0, 3.0, 5.0), 9.0, false);
    }

    fn lightning(&mut self, a: V3, b: V3, w: f32, ramp: u8, n: usize, amp: f32, level: f32) {
        // drawn anew 15 times a second; reduced-flash: four times, and less bright
        let rate = if self.soft { 4.0 } else { 15.0 };
        let level = if self.soft { level - 2.4 } else { level };
        let seed =
            (self.t * rate).floor() as u64 * 7919 + (a.x * 91.0 + b.z * 37.0 + 5000.0).abs() as u64;
        let mut r = Rng::new(seed + 11);
        let mut p = a;
        for i in 0..n {
            let mut q = a.lerp(b, (i + 1) as f32 / n as f32);
            if i + 1 < n {
                q += V3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), 0.0) * amp;
            }
            self.stroke(p, q, w, ramp, level);
            self.stroke(q, p, w, ramp, level);
            if i % 3 == 1 {
                self.stroke(
                    q,
                    q + V3::new(r.range(-1.0, 1.0), r.range(-1.0, 0.6), 0.0) * (amp * 1.8),
                    1.0,
                    ramp,
                    level - 1.0,
                );
            }
            p = q;
        }
    }

    // --- things the game asks for ------------------------------------------------------------------------------------------------------
    /// Effect that belongs to a motion.
    pub fn cue(&mut self, c: Cue, f: &Figure) {
        if f.kind.is_reflection() {
            return self.cue_below(c, f);
        }
        let (p, yaw, k) = (f.shown.origin, f.pose.yaw, f.scale());
        let p = V3::new(p.x, 0.0, p.z);
        let fwd = V3::new(yaw.sin(), 0.0, yaw.cos());
        let side = fwd.cross(V3::UP).normalized();
        let ramp = self.a.ramp;
        // the plane of a falling cut is turned a little towards the camera, or it would be a line
        let chop = |lean: f32| {
            let s = if side.dot(V3::new(0.0, 0.7, 0.7)) > 0.0 {
                1.0
            } else {
                -1.0
            };
            let n = (side * s + V3::new(0.0, 0.22, lean)).normalized();
            (n, if side.dot(n) > 0.0 { 1.0 } else { -1.0 })
        };
        match c {
            Cue::Slash(s) => {
                let up = (V3::new(0.0, 1.0, 0.45).normalized() + side * (0.28 * s)).normalized();
                self.slash(
                    p + V3::new(0.0, 1.0, 0.0) + fwd * 0.15,
                    fwd,
                    up,
                    1.95 * f.sweep(),
                    s,
                    3.9,
                    0.36,
                    ramp.slash,
                    true,
                );
                self.glow(
                    p + fwd + V3::new(0.0, 0.9, 0.0),
                    2.4,
                    1.6,
                    Hue::Candle,
                    0.22,
                );
            }
            Cue::Mow(r) => {
                let up = V3::new(0.0, 1.0, 0.25).normalized();
                for (way, thick) in [(fwd, 0.30), (-fwd, 0.16)] {
                    self.slash(
                        p + V3::new(0.0, 0.95, 0.0),
                        way,
                        up,
                        r,
                        1.0,
                        3.7,
                        thick,
                        ramp.slash,
                        true,
                    );
                }
                self.dust(p, 14, 1.2, 5.0, false);
                self.glow(p + V3::new(0.0, 0.9, 0.0), 3.6, 2.0, Hue::Candle, 0.28);
            }
            Cue::Chop(r) => {
                let (n, s) = chop(0.5);
                let warden = f.kind.is_warden();
                let col = if warden { ramp.slash } else { ramp.slashb };
                self.slash(
                    p + V3::new(0.0, 1.2 * k, 0.0) + fwd * (0.35 * k),
                    (fwd * 0.75 + V3::new(0.0, 0.65, 0.0)).normalized(),
                    n,
                    r * f.sweep(),
                    s,
                    4.2,
                    0.42,
                    col,
                    warden,
                );
                if warden {
                    self.glow(p + fwd, 2.9, 2.4, Hue::Candle, 0.35);
                }
            }
            Cue::Swipe(s) => {
                let up = (V3::new(0.0, 1.0, 0.45).normalized() + side * (0.35 * s)).normalized();
                self.slash(
                    p + V3::new(0.0, 1.05, 0.0) + fwd * 0.2,
                    fwd,
                    up,
                    1.35,
                    s,
                    3.0,
                    0.26,
                    ramp.slashb,
                    false,
                );
            }
            Cue::Whirl => {
                let up = V3::new(0.0, 1.0, 0.15).normalized();
                let col = if f.lit { ramp.ember } else { ramp.slashb };
                self.slash(
                    p + V3::new(0.0, 1.55, 0.0),
                    fwd,
                    up,
                    3.35,
                    1.0,
                    5.2,
                    0.34,
                    col,
                    f.lit,
                );
                self.slash(
                    p + V3::new(0.0, 1.35, 0.0),
                    fwd,
                    up,
                    2.7,
                    1.0,
                    4.4,
                    0.22,
                    col,
                    false,
                );
                if f.lit {
                    self.glow(
                        p + fwd * 1.5 + V3::new(0.0, 1.0, 0.0),
                        4.0,
                        2.6,
                        Hue::Candle,
                        0.4,
                    );
                }
            }
            Cue::Dust(s) => {
                let foot = p + fwd * (0.2 * k);
                self.dust(
                    foot,
                    5 + (6.0 * s) as usize,
                    0.25 * k,
                    1.6 + 2.6 * s,
                    s > 0.5,
                );
            }
            Cue::Quake => {
                let g = p + fwd * (1.35 * k);
                self.quake(g, 1.0, f.lit);
            }
            Cue::Ignite => {
                let at = p + V3::new(0.0, 2.4 * k, 0.0);
                self.sparks(at, V3::UP, 60, 9.0, ramp.ember, 1.6);
                self.glow(at, 7.0, 3.6, Hue::Candle, 1.4);
                self.rays(at, 14, 1.2, 3.6, 3.0, ramp.fire, 0.24);
                self.floor_cracks(p, 9, 3.6, 1.0, ramp.ember);
                self.trauma = (self.trauma + 0.6).min(1.0);
            }
            _ => {
                if !self.salt_cue(c, f) {
                    self.made_cue(c, f);
                }
            }
        }
    }
    /// Something very heavy meets the floor.
    pub fn quake(&mut self, g: V3, power: f32, hot: bool) {
        let r = self.a.ramp;
        self.dust(g, 16, 0.7, 8.0 * power, true);
        self.rays(
            g + V3::new(0.0, 0.3, 0.0),
            12,
            0.6,
            3.2 * power,
            3.4,
            r.dust,
            0.18,
        );
        self.toss("rock", g + V3::new(0.0, 0.2, 0.0), 9, 4.0, 6.0);
        self.floor_cracks(g, 10, 3.0 * power, if hot { 1.2 } else { 0.2 }, r.ember);
        if hot {
            self.sparks(g + V3::new(0.0, 0.3, 0.0), V3::UP, 40, 9.0, r.ember, 1.2);
            self.glow(g + V3::new(0.0, 0.7, 0.0), 4.6, 3.0, Hue::Candle, 0.6);
        }
        self.trauma = (self.trauma + 0.62 * power).min(1.0);
    }
    /// A blow lands. power 1 = light attack, 2 = heavy, 3 = finisher.
    pub fn impact(&mut self, p: V3, dir: V3, power: f32, blood: bool) {
        let r = self.a.ramp;
        if self.soft {
            // a blow that lands on a whole crowd lights up only for the first three
            self.struck.retain(|t| self.t - *t < 0.2);
            self.struck.push(self.t);
            if self.struck.len() > 3 {
                self.blood(p, dir, 10, 6.0);
                return;
            }
        }
        // On earth less flies up, and on burning ground there is enough in the air already.
        let less = if self.on_fire(p) {
            4
        } else if self.soil {
            2
        } else {
            1
        };
        self.hit_star(p, r.slash);
        let k = power.clamp(0.4, 3.0);
        self.sparks(p, dir, (7.0 + 5.0 * k) as usize, 7.0 + k, r.slash, 0.7);
        self.rays(
            p,
            (4.0 + 2.6 * k) as usize,
            0.3,
            1.0 + 0.6 * k,
            1.8 + 0.5 * k,
            r.slash,
            0.14,
        );
        if blood {
            self.blood(p, dir, (8.0 + 12.0 * k) as usize, 6.0 + k);
        }
        if power > 1.6 {
            let g = V3::new(p.x, 0.0, p.z);
            self.dust(g, 9 / less, 0.5, 5.0, true);
            self.toss("rock", g + V3::new(0.0, 0.2, 0.0), 5 / less, 3.2, 5.0);
            self.floor_cracks(g, 5 + k as usize, 1.0 + 0.5 * k, 0.6, r.ember);
            self.glow(p, 3.2 + 0.6 * k, 3.2, Hue::Candle, 0.5);
            self.glow(p, 2.6, 2.4, Hue::White, 0.30);
        } else {
            self.glow(p, 2.2, 1.6, Hue::Candle, 0.2);
        }
        self.trauma =
            (self.trauma + [0.14, 0.45, 0.8][(k as usize).saturating_sub(1).min(2)]).min(1.0);
    }
    /// A blow stopped by a shield.
    /// One more of many who are hit at once: a few sparks, no star, no light.
    pub fn graze(&mut self, p: V3, dir: V3) {
        let r = self.a.ramp;
        self.sparks(p, dir, 3, 6.0, r.slash, 0.6);
        self.blood(p, dir, 5, 5.0);
    }
    pub fn clang(&mut self, p: V3, dir: V3) {
        let r = self.a.ramp;
        self.sparks(p, -dir, 16, 8.0, r.steel, 0.9);
        self.sparks(p, V3::UP, 6, 6.0, r.fire, 0.9);
        self.rays(p, 7, 0.2, 1.0, 1.6, r.steel, 0.12);
        self.trauma = (self.trauma + 0.1).min(1.0);
    }
    pub fn charge(&mut self, who: u32, p: V3, dur: f32) {
        self.charges.retain(|c| c.who != who);
        self.charges.push(Charge {
            who,
            p,
            t: 0.0,
            dur,
        });
    }
    pub fn charge_at(&mut self, who: u32, p: V3) {
        self.charges
            .iter_mut()
            .filter(|c| c.who == who)
            .for_each(|c| c.p = p);
    }
    /// Create or move a flying spell. Foes' fire is red, the wardens' is green.
    pub fn bolt(&mut self, id: u32, p: V3, dir: V3, hostile: bool) {
        let ramp = if hostile {
            self.a.ramp.ember
        } else {
            self.a.ramp.soul
        };
        let hue = if hostile { Hue::Crimson } else { Hue::Soul };
        if let Some(b) = self.bolts.iter_mut().find(|b| b.id == id) {
            (b.p, b.dir) = (p, dir);
        } else {
            let from_him = |c: &V3| (p.x - c.x).hypot(p.z - c.z) < 1.5;
            let feather = (hostile && self.cocks.iter().any(from_him)).then(|| {
                let n = self.a.named("wc_feather", 3.0, 100 + (id % 20) as usize);
                self.root.add_child(&n);
                n
            });
            self.bolts.push(Bolt {
                feather,
                age: 0.0,
                id,
                p,
                dir,
                hue,
                ramp,
                size: if hostile { 0.7 } else { 1.0 },
                small: false,
            });
        }
    }
    /// One of a handful: smaller, and without a great light of its own.
    pub fn bolt_small(&mut self, id: u32) {
        if let Some(b) = self.bolts.iter_mut().find(|b| b.id == id) {
            (b.size, b.small) = (0.7, true);
        }
    }
    pub fn bolt_end(&mut self, id: u32, hit: bool) {
        if let Some(i) = self.bolts.iter().position(|b| b.id == id) {
            let mut b = self.bolts.swap_remove(i);
            if let Some(n) = &mut b.feather {
                n.queue_free();
                let r = self.a.ramp.steel;
                self.sparks(b.p, b.dir * -1.0, 7, 4.0, r, 0.4);
            }
            if hit && b.small {
                // (One of a handful: a star, and no great light for each.)
                self.hit_star(b.p, b.ramp);
                self.sparks(b.p, b.dir, 7, 6.0, b.ramp, 0.7);
                self.glow(b.p, 1.8, 1.0, b.hue, 0.25);
            } else if hit {
                self.hit_star(b.p, b.ramp);
                self.sparks(b.p, b.dir, 22, 8.0, b.ramp, 0.7);
                self.rays(b.p, 7, 0.2, 1.3, 2.0, b.ramp, 0.14);
                self.glow(b.p, 3.8 * b.size, 3.0, b.hue, 0.35);
                self.trauma = (self.trauma + 0.18).min(1.0);
            }
        }
    }
    pub fn warn(&mut self, shape: Shape, p: V3, yaw: f32, dur: f32) -> u32 {
        let id = self.next;
        self.next += 1;
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&self.a.plane);
        m.set_material_override(&self.warn_mat);
        m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        m.set_custom_aabb(Aabb::new(V3::splat(-20.0), V3::splat(40.0)));
        self.root.add_child(&m);
        let (k, sx, sz, arg, fwd) = shape.sizes();
        let b = Basis::from_axis_angle(V3::UP, yaw);
        m.set_global_transform(Transform3D::new(
            b,
            snap(V3::new(p.x, 0.012, p.z) + b * V3::new(0.0, 0.0, fwd)),
        ));
        param(&mut m, "shape", k);
        param(&mut m, "arg", arg);
        param(&mut m, "ramp", f32::from(self.a.ramp.ember));
        m.set_instance_shader_parameter("size", &Vector2::new(sx, sz).to_variant());
        self.warnings.push(Warning {
            id,
            node: m,
            t: 0.0,
            dur: dur.max(0.05),
            out: 0.0,
            shape,
            at: Transform3D::new(b, V3::new(p.x, 0.012, p.z)),
        });
        id
    }
    /// Points along the rim of every warning that is on, a little inside where its line is.
    pub fn rims(&self) -> Vec<Vec<V3>> {
        let on = self.warnings.iter().filter(|w| w.out <= 0.0 && w.t > 0.05);
        on.map(|w| {
            let turn = |a: f32, r: f32| V3::new(a.sin() * r, 0.0, a.cos() * r);
            let all: Vec<V3> = (0..72)
                .map(|i| {
                    let u = i as f32 / 72.0;
                    match w.shape {
                        Shape::Circle(r) | Shape::Ring(r, _) => turn(u * TAU, r - 0.06),
                        Shape::Cone(r, a) if u < 0.5 => turn(a * (u * 4.0 - 1.0) * 0.98, r - 0.06),
                        Shape::Cone(r, a) => {
                            let side = if i % 2 == 0 { a } else { -a };
                            turn(side * 0.98, r * (u * 2.0 - 1.0))
                        }
                        Shape::Lane(h, l) => {
                            let side = if i % 2 == 0 { h } else { -h };
                            V3::new(side * 0.95, 0.0, l * u)
                        }
                    }
                })
                .collect();
            all.into_iter().map(|p| w.at * p).collect()
        })
        .collect()
    }
    /// Only to see that somebody notices.
    pub fn unwarn_all(&mut self) {
        let all: Vec<u32> = self.warnings.iter().map(|w| w.id).collect();
        all.into_iter().for_each(|id| self.unwarn(id));
    }
    pub fn unwarn(&mut self, id: u32) {
        self.warnings
            .iter_mut()
            .filter(|w| w.id == id)
            .for_each(|w| w.out = w.out.max(0.01));
    }
    /// What the front of a Feast does to a thing at `p` in this moment: how much a flame ducks (below 0) or flares, and the way it pushes.
    pub fn swept(&self, p: V3) -> (f32, V3) {
        let mut all = (0.0f32, V3::ZERO);
        for t in self.pours.iter().filter(|t| t.feast) {
            let d = V3::new(p.x - t.p.x, 0.0, p.z - t.p.z);
            let behind = t.front() - d.length();
            if (-0.7..0.5).contains(&behind) {
                all.0 = -0.7;
                all.1 += d.normalized_or_zero();
            } else if (0.5..3.0).contains(&behind) {
                all.0 = all.0.max(0.9 * (1.0 - (behind - 0.5) / 2.5));
            }
        }
        all
    }
    /// Create or move a ring of force on the floor: middle, outer radius, width (all of it: a burning patch), and its colour. Call it every frame; without a call it is gone.
    pub fn wave(&mut self, id: u32, p: V3, r: f32, width: f32, ramp: u8) {
        let own = f32::from(u8::from(ramp != self.a.ramp.ember));
        if !self.waves.iter().any(|w| w.id == id) {
            let mat = self.warn_mat.clone();
            let mut node = self.floor_disc(&mat, p);
            for (k, v) in [
                ("shape", 3.0),
                ("ramp", f32::from(ramp)),
                ("prog", 1.0),
                ("gone", 0.0),
                ("own", own),
            ] {
                param(&mut node, k, v);
            }
            self.waves.push(Wave {
                id,
                node,
                p,
                r: 0.0,
                inner: 0.0,
                hostile: own < 0.5,
                seen: true,
            });
        }
        let Some(w) = self.waves.iter_mut().find(|w| w.id == id) else {
            return;
        };
        w.seen = true;
        param(&mut w.node, "arg", (r - width).max(0.0));
        w.node
            .set_instance_shader_parameter("size", &Vector2::splat(r.max(0.1)).to_variant());
        // dust and stones are thrown up along the front
        let (from, p) = (w.r, w.p);
        w.r = r;
        w.inner = (r - width).max(0.0);
        // (thin rings only mark something)
        if self.sea && own < 0.5 && width > 0.5 {
            return self.wall_of_water(p, r, width);
        }
        let n = ((r - from).max(0.0) * r * 2.2).min(26.0);
        let n = n as usize + usize::from(self.rng.unit() < n.fract());
        for _ in 0..n {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let at = p + V3::new(a.cos(), 0.0, a.sin()) * (r - width * 0.5);
            if self.rng.unit() < 0.25 {
                self.toss("rock", at, 1, 0.8, 4.0);
            }
            self.dust(at, 1, 0.2, 1.4, true);
        }
    }
    /// Something falls from high above and is on the floor in `dur` seconds.
    pub fn fall(&mut self, mesh: &str, p: V3, size: f32, dur: f32, hot: bool) {
        // by day nobody throws skulls: a bough out of her tree, a sheaf off his back
        let (mesh, size, hot) = match self.sky.filter(|_| mesh == "skull") {
            Some(m) => (m, 1.0, false),
            None => (mesh, size, hot),
        };
        let mut node = self.a.named(mesh, 13.0, 90 + self.falling.len() % 20);
        self.root.add_child(&node);
        node.set_visible(false);
        node.set_scale(V3::splat(size));
        // (A skull looks at you all the way down.)
        let spin = if mesh == "skull" {
            node.set_rotation(V3::new(-0.6, self.rng.range(-0.7, 0.7), 0.0));
            V3::new(0.5, 0.0, self.rng.range(-1.5, 1.5))
        } else {
            self.rng.ball() * 7.0
        };
        self.falling.push(Falling {
            node,
            p,
            left: dur,
            spin,
            hot,
        });
    }
    fn tick_falling(&mut self, dt: f32) {
        self.waves.retain_mut(|w| {
            let on = std::mem::take(&mut w.seen);
            if !on {
                w.node.queue_free();
            }
            on
        });
        let ember = self.a.ramp.ember;
        for mut f in std::mem::take(&mut self.falling) {
            f.left -= dt;
            if f.left <= 0.0 {
                f.node.queue_free();
                self.toss("rock", f.p + V3::new(0.0, 0.2, 0.0), 6, 2.6, 5.0);
                self.dust(f.p, 9, 0.5, 4.5, true);
                self.floor_cracks(f.p, 6, 1.3, if f.hot { 0.8 } else { 0.1 }, ember);
                if f.hot {
                    self.sparks(f.p + V3::new(0.0, 0.2, 0.0), V3::UP, 16, 6.0, ember, 1.0);
                }
                self.trauma = (self.trauma + 0.16).min(1.0);
                continue;
            }
            // seen only for the last part of its way; the shadow on the floor grows before
            let y = 26.0 * f.left * f.left.max(0.25);
            f.node.set_visible(y < 11.0);
            f.node
                .set_global_position(snap(f.p + V3::new(0.0, y + 0.2, 0.0)));
            let turn = f.node.get_rotation() + f.spin * dt;
            f.node.set_rotation(turn);
            let k = (1.2 - f.left).clamp(0.0, 1.0);
            self.mark(f.p, 0.75 * k, 0.6 * k, 1.6);
            if f.hot {
                self.light(f.p + V3::new(0.0, y, 0.0), 2.0, 1.6, Hue::Candle, false);
            }
            self.falling.push(f);
        }
    }
    fn spectre(&mut self, name: &str, sub: usize) -> Gd<MeshInstance3D> {
        let mut m = self.a.named(name, 10.0 + (sub % 2) as f32, sub);
        param(&mut m, "flag", 2.0);
        m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        m.set_visible(false);
        param(&mut m, "lift", if self.soft { -2.2 } else { 0.0 });
        self.root.add_child(&m);
        m
    }
    /// One of which only some pixels are drawn (`thin`: the part that is not), so that one sees who stands behind it.
    fn ghostly(&mut self, name: &str, sub: usize, thin: f32) -> Gd<MeshInstance3D> {
        let mut m = self.spectre(name, sub);
        param(&mut m, "thin", thin);
        param(&mut m, "lift", if self.soft { -2.2 } else { -0.8 });
        m
    }
    fn floor_disc(&mut self, mat: &Gd<ShaderMaterial>, p: V3) -> Gd<MeshInstance3D> {
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&self.a.plane);
        m.set_material_override(mat);
        m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        m.set_custom_aabb(Aabb::new(V3::splat(-20.0), V3::splat(40.0)));
        self.root.add_child(&m);
        m.set_global_position(snap(p + V3::new(0.0, 0.012, 0.0)));
        m
    }
    /// The rose window draws itself on the floor for `dur` seconds, then goes off by itself.
    pub fn nova(&mut self, p: V3, r: f32, dur: f32) {
        let mat = self.ring_mat.clone();
        let mut ring = self.floor_disc(&mat, p);
        param(&mut ring, "R", r);
        let angel = self.spectre("angel", 0);
        let blades = (0..22).map(|i| self.spectre("blade", i + 1)).collect();
        // One great light at a time.
        self.novas.iter_mut().for_each(|n| n.quiet = true);
        self.novas.push(Nova {
            p,
            r,
            cast: 0.0,
            dur,
            fired: None,
            ring,
            angel,
            blades,
            trail: 0.0,
            quiet: false,
        });
    }
    /// A friend's: it must not draw the eye from what one does oneself.
    pub fn nova_of_friend(&mut self, p: V3, r: f32, dur: f32) {
        let mine: Vec<bool> = self.novas.iter().map(|n| n.quiet).collect();
        self.nova(p, r, dur);
        for (n, q) in self.novas.iter_mut().zip(mine) {
            n.quiet = q;
        }
        if let Some(n) = self.novas.last_mut() {
            n.quiet = true;
        }
    }
    /// The bowl is emptied: a dark wave in a ring.
    pub fn pour(&mut self, p: V3, r: f32, how: Poured) {
        let feast = how == Poured::Feast;
        // (So much of it at once is too much for reduced flash.)
        let quiet = if feast && self.soft { 0.6 } else { how.quiet() };
        let mat = self.pour_mat.clone();
        let mut node = self.floor_disc(&mat, p);
        for (k, v) in [
            ("size", r + 1.1),
            ("ramp", f32::from(self.a.ramp.plumcloth)),
            ("foam", f32::from(self.a.ramp.shell)),
            ("front", 0.0),
            ("feast", f32::from(u8::from(feast))),
            ("quiet", quiet),
            ("cool", f32::from(u8::from(self.soft))),
            ("seed", self.rng.range(0.0, 90.0).floor()),
        ] {
            param(&mut node, k, v);
        }
        self.drops(
            p + V3::new(0.0, 0.2, 0.0),
            match how {
                Poured::Feast => 26,
                Poured::Own => 14,
                Poured::Friend => 6,
                Poured::Splash => 5,
            },
            2.6,
            2.4,
        );
        let shakes = match how {
            Poured::Feast => 0.6,
            Poured::Own => 0.35,
            _ => 0.0,
        };
        self.trauma = (self.trauma + shakes).min(1.0);
        self.pours.push(Pour {
            last: 0.0,
            p,
            r,
            t: 0.0,
            feast,
            quiet,
            other: None,
            joined: false,
            under: 0.0,
            node,
        });
    }
    /// Drops of it, dark ones and pale ones: `out` along the floor, `up` into the air.
    fn drops(&mut self, p: V3, n: usize, out: f32, up: f32) {
        let (dark, pale) = (self.a.ramp.plumcloth, self.a.ramp.shell);
        for i in 0..n {
            let b = self.rng.ball();
            let v = V3::new(b.x * out, up * self.rng.range(0.4, 1.0), b.z * out);
            let light = i % 3 == 0;
            let o = Look {
                g: 9.0,
                l0: if light { 0.0 } else { -0.4 },
                l1: -1.6,
                ..LOOK
            };
            let life = self.rng.range(0.3, 0.6);
            let f = if light { "dot1" } else { "dot2" };
            self.part(p, v, f, if light { pale } else { dark }, life, o);
        }
    }
    /// What runs over the lip of a bowl held at `p`, this frame.
    pub fn runs_over(&mut self, p: V3, dt: f32) {
        let (dark, pale) = (self.a.ramp.plumcloth, self.a.ramp.shell);
        for k in 0..4 {
            let o = V3::new((k as f32 - 1.5) * 0.055, 0.0, 0.0);
            let foot = V3::new(p.x + o.x * 1.7, 0.02, p.z + 0.16);
            let (ramp, l) = if k == 1 {
                (pale, 5.6)
            } else {
                (dark, 3.4 - k as f32 * 0.4)
            };
            self.stroke(p + o, foot, 3.0, ramp, l);
        }
        if self.rng.unit() < dt * 40.0 {
            self.drops(V3::new(p.x, 0.05, p.z + 0.16), 2, 1.4, 1.8);
        }
    }
    /// True in the moment in which a front goes past `p`, and from where it comes.
    pub fn laps(&self, p: V3) -> Option<(V3, bool)> {
        self.pours.iter().find_map(|t| {
            let d = V3::new(p.x - t.p.x, 0.0, p.z - t.p.z);
            let (r, now) = (d.length(), t.front());
            let over = t.quiet < 1.0 && r > 0.5 && t.last < r && now >= r;
            over.then(|| (d / r, t.feast))
        })
    }
    /// It meets somebody: it climbs up at them, breaks, and leaves a stain behind them.
    pub fn licks(&mut self, p: V3, from: V3, wide: f32, much: bool) {
        let (dark, pale) = (self.a.ramp.plumcloth, self.a.ramp.shell);
        let side = V3::new(-from.z, 0.0, from.x);
        let foot = p - from * (wide * 0.7) + V3::new(0.0, 0.03, 0.06);
        for k in 0..if much { 9 } else { 6 } {
            let o = side * (self.rng.range(-1.0, 1.0) * wide);
            let tall = self.rng.range(0.35, 1.0) * if much { 1.2 } else { 0.85 };
            let s = Stroke {
                a: foot + o,
                o: (V3::new(0.0, 1.0, 0.0) + from * 0.25).normalized_or_zero(),
                len: tall,
                w: self.rng.range(2.0, 4.0),
                ramp: if k % 3 == 0 { pale } else { dark },
                life: self.rng.range(0.25, 0.42),
                t: 0.0,
            };
            self.strokes.push(s);
        }
        self.drops(
            foot + V3::new(0.0, 0.3, 0.0),
            if much { 8 } else { 5 },
            1.6,
            2.6,
        );
    }
    /// Two who pour as one: their waves, each `r` metres, run into one, and what they had poured already goes under in it.
    pub fn feast(&mut self, a: V3, b: V3, r: f32) {
        for p in [a, b] {
            self.pour(p, r, Poured::Feast);
        }
        let n = self.pours.len() - 2;
        for (i, q) in self.pours.iter_mut().enumerate() {
            let (to_a, to_b) = ((q.p - a).length(), (q.p - b).length());
            let before = !q.feast && q.quiet < 1.0 && to_a.min(to_b) < JOINS;
            if i < n && !before {
                continue;
            }
            q.joined = true;
            let other = if to_a < to_b { b } else { a };
            let o = other - q.p;
            // (On one spot they are one anyway.)
            if o.length() > 0.3 {
                q.other = Some(other);
                let o = Vector2::new(o.x, o.z).to_variant();
                q.node.set_instance_shader_parameter("other", &o);
            }
        }
        self.table(a, b);
    }
    /// The table from the one to the other.
    fn table(&mut self, a: V3, b: V3) {
        const PIECE: f32 = 1.1;
        let mut way = V3::new(b.x - a.x, 0.0, b.z - a.z);
        let far = way.length();
        // (Too near to each other for a table between them: it stands behind both.)
        let (mid, n) = if far > 3.0 {
            let n = ((far - 1.5) / PIECE).floor().clamp(1.0, 11.0) as usize;
            (a + way * 0.5, n)
        } else {
            way = V3::new(1.0, 0.0, 0.0);
            (a.lerp(b, 0.5) - V3::new(0.0, 0.0, 1.7), 4)
        };
        let way = way.normalized_or_zero();
        let yaw = (-way.z).atan2(way.x);
        let across = V3::new(-way.z, 0.0, way.x);
        let (mut set, mut along) = (vec![], vec![]);
        for i in 0..n {
            let at = mid + way * ((i as f32 - (n as f32 - 1.0) * 0.5) * PIECE);
            along.push(at);
            set.push((self.ghostly("feast_table", i, 0.75), at, yaw, -1.0));
            for (k, side) in [(0, -1.0f32), (1, 1.0)] {
                let o = across * (side * 0.50) + way * (0.24 * side);
                let turn = yaw
                    + if side > 0.0 {
                        0.0
                    } else {
                        std::f32::consts::PI
                    };
                let late = 0.12 + 0.05 * ((i * 2 + k) % 5) as f32;
                set.push((self.ghostly("feast_arm", i + 1, 0.5), at + o, turn, late));
            }
        }
        self.feasts.push(Feast { t: 0.0, set, along });
    }
    /// Loot on the floor, marked by a column of light. tier 0 plain, 1 rare, 2 brimming.
    pub fn loot(&mut self, p: V3, tier: u8) -> u32 {
        let id = self.next;
        self.next += 1;
        let mut m = MeshInstance3D::new_alloc();
        m.set_mesh(&self.a.quad);
        m.set_material_override(&self.beam_mat);
        m.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        m.set_custom_aabb(Aabb::new(V3::splat(-4.0), V3::splat(8.0)));
        self.root.add_child(&m);
        m.set_global_position(snap(p + V3::new(0.0, 0.03, 0.0)));
        let r = self.a.ramp;
        let ramp = [r.bone, r.gold, r.soul][usize::from(tier.min(2))];
        for (k, v) in [
            ("ramp", f32::from(ramp)),
            ("height", [1.3, 2.4, 3.4][usize::from(tier.min(2))]),
            ("half_w", [3.0, 6.0, 9.0][usize::from(tier.min(2))]),
            ("grow", 0.0),
            ("seed", id as f32 % 7.0),
        ] {
            param(&mut m, k, v);
        }
        self.twinkle(p + V3::new(0.0, 0.3, 0.0), 6, 0.4, ramp);
        self.beams.push(Beam {
            id,
            p,
            node: m,
            t: 0.0,
            gone: None,
            tier: tier.min(2),
        });
        id
    }
    pub fn loot_taken(&mut self, id: u32) {
        let gold = self.a.ramp.gold;
        if let Some(i) = self.beams.iter().position(|b| b.id == id) {
            self.beams[i].gone = Some(0.0);
            let p = self.beams[i].p;
            self.twinkle(p + V3::new(0.0, 0.5, 0.0), 10, 0.5, gold);
        }
    }
    /// The boss's wheel while it rolls on its own: create or move.
    pub fn wheel(&mut self, id: u32, p: V3, yaw: f32, lit: bool) {
        if !self.rolling.iter().any(|w| w.id == id) {
            let node = self.a.named(
                if lit { "wheel_lit" } else { "wheel" },
                2.0,
                60 + id as usize,
            );
            self.root.add_child(&node);
            self.rolling.push(Rolling {
                id,
                node,
                p,
                yaw,
                turned: 0.0,
                lit,
                dust: 0.0,
                barrel: false,
            });
        }
        if let Some(w) = self.rolling.iter_mut().find(|w| w.id == id) {
            let way = V3::new(yaw.sin(), 0.0, yaw.cos());
            w.turned += (p - w.p).dot(way) / 1.27;
            w.dust += (p - w.p).length();
            (w.p, w.yaw) = (p, yaw);
        }
    }
    /// A barrel that rolls towards `yaw`, through water if `wet`: create or move.
    pub fn barrel(&mut self, id: u32, p: V3, yaw: f32, wet: bool) {
        if !self.rolling.iter().any(|w| w.id == id) {
            let node = self.a.named("barrel", 2.0, 60 + (id % 60) as usize);
            self.root.add_child(&node);
            self.rolling.push(Rolling {
                id,
                node,
                p,
                yaw,
                turned: 0.0,
                lit: false,
                dust: 0.0,
                barrel: true,
            });
        }
        if let Some(w) = self.rolling.iter_mut().find(|w| w.id == id) {
            let way = V3::new(yaw.sin(), 0.0, yaw.cos());
            w.turned += (p - w.p).dot(way) / BARREL;
            w.dust += (p - w.p).length();
            (w.p, w.yaw, w.lit) = (p, yaw, wet);
        }
    }
    /// It is gone, or it goes to pieces against something: staves, hoops and wine.
    pub fn barrel_end(&mut self, id: u32, broken: bool) {
        let Some(i) = self.rolling.iter().position(|w| w.id == id) else {
            return;
        };
        let mut w = self.rolling.swap_remove(i);
        w.node.queue_free();
        if !broken {
            return;
        }
        let way = V3::new(w.yaw.sin(), 0.0, w.yaw.cos());
        let c = w.p + V3::UP * 0.4;
        self.toss("stave", c, 10, 3.4, 4.0);
        self.toss("hoop", c, 2, 2.2, 3.0);
        self.dust(w.p, 5, 0.6, 1.8, false);
        // (dark wine, thrown on in the direction it came)
        self.blood(c, way, 16, 3.2);
        self.trauma = self.trauma.max(0.25);
    }
    pub fn wheel_end(&mut self, id: u32) {
        if let Some(i) = self.rolling.iter().position(|w| w.id == id) {
            self.rolling.swap_remove(i).node.queue_free();
        }
    }
    pub fn step(&mut self, p: V3, wet: bool, heavy: bool) {
        if wet {
            self.part(
                p + V3::new(0.0, 0.05, 0.0),
                V3::ZERO,
                "ripple",
                self.a.ramp.rain,
                0.30,
                Look {
                    flag: 0.0,
                    l1: -2.0,
                    ..LOOK
                },
            );
            self.part(
                p + V3::new(0.0, 0.10, 0.0),
                V3::new(0.0, 0.3, 0.0),
                "splash",
                self.a.ramp.rain,
                0.22,
                LOOK,
            );
        } else if heavy {
            self.dust(p, 5, 0.3, 1.8, false);
        }
    }

    // --- every frame -------------------------------------------------------------------------------------------------------------------
    /// Particles and loose pieces now.
    pub fn count(&self) -> (usize, usize) {
        (self.parts.len(), self.chunks.len())
    }
    pub fn advance(&mut self, dt: f32, seen: &[Seen]) {
        self.fighters.clear();
        self.fighters.extend(seen.iter().map(|s| s.p));
        self.t += dt;
        let t = self.t;
        self.step_chunks(dt);
        // particles
        let mut parts = std::mem::take(&mut self.parts);
        for q in &mut parts {
            q.t += dt;
            if q.t < 0.0 {
                continue;
            }
            q.v.y -= q.o.g * dt;
            q.v *= (-q.o.drag * dt).exp();
            q.p += q.v * dt;
            if q.p.y < 0.03 && q.v.y < 0.0 {
                q.p.y = 0.03;
                q.v = V3::new(q.v.x * 0.5, -q.v.y * q.o.bounce, q.v.z * 0.5);
            }
            let u = q.t / q.life;
            if u >= 1.0 {
                continue;
            }
            let c = self.cells(q.f);
            let cell = c[((u * c.len() as f32) as usize).min(c.len() - 1)];
            let l = q.o.l0 + (q.o.l1 - q.o.l0) * u;
            self.sprite(q.p, cell, q.ramp, l, q.o.cls, q.o.flag, q.mirror, 0.06);
            if q.o.tail > 0.0 && q.v.length() > 2.5 {
                self.stroke(q.p - q.v * q.o.tail, q.p, 1.0, q.ramp, 4.5 + l);
            }
        }
        parts.retain(|q| q.t < q.life);
        self.parts = parts;
        // stains sink into the floor
        const STAIN: f32 = 9.0;
        self.splats.retain(|s| t < s.from + STAIN);
        for i in 0..self.splats.len() {
            let s = &self.splats[i];
            if t >= s.from {
                let age = ((t - s.from) / STAIN * 4.0).floor() * 0.7;
                let (p, c, r, m) = (s.p, s.cell, s.ramp, s.mirror);
                self.sprite(p, c, r, -age, 22.0, 1.0, m, 0.02);
            }
        }
        for i in 0..self.strokes.len() {
            let s = &mut self.strokes[i];
            s.t += dt;
            let u = (s.t / s.life).clamp(0.0, 1.0);
            let e = 1.0 - (1.0 - u).powf(2.5);
            let tail = ((u - 0.25) / 0.75).max(0.0).powi(2);
            let (a, b, w, r) = (
                s.a + s.o * (s.len * tail),
                s.a + s.o * (s.len * e),
                s.w * (1.0 - 0.6 * u),
                s.ramp,
            );
            self.stroke(a, b, w, r, if self.soft { 4.8 } else { 6.2 } - 2.6 * u);
        }
        self.strokes.retain(|s| s.t < s.life);
        for i in 0..self.slashes.len() {
            let s = &mut self.slashes[i];
            s.t += dt;
            let k = (s.t / s.hold) as i32;
            s.node.set_visible(k < 5);
            if k != s.last {
                s.last = k;
                param(&mut s.node, "key", k as f32);
                self.dress_slash(i, k as usize);
            }
        }
        self.slashes.retain_mut(|s| {
            let on = s.t < s.hold * 6.0;
            if !on {
                s.node.queue_free();
            }
            on
        });
        let (peak, swell) = match (self.soft, self.soil) {
            (true, true) => (0.34, 0.2),
            (true, false) => (0.5, 0.16),
            _ => (1.0, 0.0),
        };
        for i in 0..self.glows.len() {
            let g = &mut self.glows[i];
            g.t += dt;
            let life = g.life + swell;
            let u = g.t / life;
            if u < 1.0 {
                let up = if swell > 0.0 {
                    (g.t / swell).min(1.0)
                } else {
                    1.0
                };
                let (p, r, s, h) = (
                    g.p,
                    g.r * (0.75 + 0.35 * (u * 5.0).min(1.0)),
                    g.s * (1.0 - u * u) * peak * up,
                    g.hue,
                );
                self.light(p, r, s, h, true);
            }
        }
        self.glows.retain(|g| g.t < g.life + swell);
        for i in 0..self.cracks.len() {
            let c = &self.cracks[i];
            let hot = t - c.t0 < c.hot;
            let (a, b, w) = (
                c.a + V3::new(0.0, 0.02, 0.0),
                c.b + V3::new(0.0, 0.02, 0.0),
                c.w,
            );
            if hot {
                self.stroke(b, a, w + 1.0, c.ramp, if self.soft { 4.2 } else { 5.6 });
            } else if !self.soil {
                self.stroke(b, a, (w * 0.55).max(1.0), self.a.ramp.ink, 0.0);
            }
        }
        self.cracks.retain(|c| t - c.t0 < c.hot + 5.0);
        self.tick_bolts(dt);
        self.tick_floor(dt);
        self.tick_novas(dt, seen);
        self.tick_wheels();
        self.tick_harvest(dt);
        self.tick_nets(dt);
        self.tick_spouts(dt);
        self.tick_crafts(dt);
        self.tick_falling(self.real);
        for (p, r, s, hue) in std::mem::take(&mut self.steady) {
            self.light(p, r, s, hue, false);
        }
        // everything around a great spell sinks away; eased in the reduced-flash mode
        let k = if self.soft {
            1.0 - (-3.0 * dt).exp()
        } else {
            1.0
        };
        self.dim_now += (self.dim - self.dim_now) * k;
        self.trauma = (self.trauma - dt * 1.5).max(0.0);
    }
    pub fn ramp_char(&self) -> u8 {
        self.a.ramp.char
    }
    pub fn ramp_fire(&self) -> u8 {
        self.a.ramp.fire
    }
    pub fn ramp_rain(&self) -> u8 {
        self.a.ramp.rain
    }
    pub fn dim_now(&self) -> f32 {
        self.dim_now
    }

    fn step_chunks(&mut self, dt: f32) {
        let t = self.t;
        let gore = self.a.ramp.gore;
        let (mut drops, mut shades) = (Vec::new(), Vec::new());
        let ground = std::mem::take(&mut self.ground);
        for c in &mut self.chunks {
            c.t += dt;
            if !c.rest {
                let n = (dt / 0.012).ceil().max(1.0);
                let h = dt / n;
                for _ in 0..n as usize {
                    c.v.y -= 17.0 * h;
                    let to = c.p + c.v * h;
                    if !ground.is_empty() && inside(&ground, c.p) && !inside(&ground, to) {
                        // walls throw things back into the court
                        c.v = V3::new(-c.v.x * 0.35, c.v.y, -c.v.z * 0.35);
                    } else {
                        c.p = to;
                    }
                    if c.p.y < c.r && c.v.y < 0.0 {
                        c.p.y = c.r;
                        if c.v.y < -1.6 {
                            c.v = V3::new(c.v.x * 0.62, -c.v.y * 0.42, c.v.z * 0.62);
                            c.w *= 0.6;
                        } else {
                            c.rest = true;
                            c.v = V3::ZERO;
                            break;
                        }
                    }
                }
                if c.rest {
                    (c.b, c.p.y) = lie_down(c.b, c.half);
                    c.tick = -1;
                } else {
                    c.b = Basis::from_euler(EulerOrder::YXZ, c.w * dt) * c.b;
                    if c.trail && c.t < 0.4 {
                        drops.push((c.p, c.v * 0.25));
                    }
                }
            }
            if c.t > c.life {
                c.fade += dt * 2.2;
            }
            let long = c.half.x.max(c.half.y).max(c.half.z);
            // Small ones shrink away: eaten into, a clod of ten pixels has two holes and looks at us.
            let small = long < 0.32;
            if c.fade > 0.0 && !small {
                param(&mut c.node, "fade", c.fade.clamp(0.001, 1.0));
            }
            let shape = if small {
                c.b * Basis::from_scale(V3::splat((1.0 - c.fade).max(0.02)))
            } else {
                c.b
            };
            let near = 1.0 - (c.p.y / 1.6).min(1.0);
            if near > 0.05 && c.fade < 0.5 && long > 0.08 {
                shades.push((c.p, long * near, (long * 0.55).max(c.r * 1.3) * near));
            }
            // drawn on the same grid as the figures, twice as often in the first moments
            let k = (t * if c.t < 0.35 { 24.0 } else { 12.0 }) as i64;
            if k != c.tick {
                c.tick = k;
                c.node
                    .set_global_transform(Transform3D::new(shape, snap(c.p)));
            } else if !c.rest {
                c.node.set_global_position(snap(c.p));
            }
        }
        self.ground = ground;
        self.chunks.retain_mut(|c| {
            let on = c.fade < 1.0;
            if !on {
                c.node.queue_free();
            }
            on
        });
        for (p, rx, rz) in shades {
            self.mark(p, rx, rz, 1.3);
        }
        for (i, (p, v)) in drops.into_iter().enumerate() {
            if i % 2 == 0 {
                self.part(
                    p,
                    v,
                    "dot1",
                    gore,
                    0.3,
                    Look {
                        g: 9.0,
                        l1: -1.5,
                        ..LOOK
                    },
                );
            }
        }
    }

    fn tick_bolts(&mut self, dt: f32) {
        let soul = self.a.ramp.soul;
        for i in 0..self.charges.len() {
            let c = &mut self.charges[i];
            c.t += dt;
            let (u, p) = ((c.t / c.dur).clamp(0.0, 1.0), c.p);
            self.flame(
                p - V3::new(0.0, 0.12, 0.0),
                10.0 + 18.0 * u,
                3.0 + 5.0 * u,
                0.3,
                soul,
                0.0,
            );
            // (reduced flash: one step of light that grows with the spell, not three at once)
            let s = if self.soft {
                0.3 + 0.7 * u
            } else {
                1.0 + 2.0 * u
            };
            self.light(p, 1.6 + 2.0 * u, s, Hue::Soul, true);
        }
        self.charges.retain(|c| c.t < c.dur);
        for i in 0..self.bolts.len() {
            let b = &mut self.bolts[i];
            b.age += dt;
            if let Some(n) = &mut b.feather {
                // it turns about its quill as it flies, so that it flashes, and a thin red line shows where it came from
                let roll = Basis::from_axis_angle(V3::BACK, (b.age * 24.0).floor() * 0.52);
                let way = Basis::from_axis_angle(V3::UP, b.dir.x.atan2(b.dir.z));
                let big = Basis::from_scale(V3::new(2.0, 2.0, 1.5));
                n.set_transform(Transform3D::new(way * roll * big, snap(b.p)));
                let (p, d, r) = (b.p, b.dir, b.ramp);
                let long = (b.age * 9.0).min(1.5);
                let steel = self.a.ramp.steel;
                self.stroke(p - d * long, p - d * 0.3, 3.0, r, 4.4);
                self.stroke(p - d * (long * 0.6), p, 1.5, steel, 6.0);
                self.mark(p, 0.30, 0.16, 1.4);
                continue;
            }
            let (p, d, r, h, s, age) = (b.p, b.dir, b.ramp, b.hue, b.size, b.age);
            for k in 0..5 {
                let k = k as f32;
                self.flame(
                    p - d * (0.22 * k * s) - V3::new(0.0, 0.15 * s, 0.0),
                    (24.0 - 4.0 * k) * s,
                    (7.0 - k) * s,
                    k * 0.3,
                    r,
                    0.6 - 0.5 * k,
                );
            }
            self.stroke(
                p - d * (1.8 * s),
                p,
                5.0 * s,
                r,
                if self.soft { 5.0 } else { 6.5 },
            );
            let bright = if self.soft {
                0.9 * (age / 0.25).min(1.0)
            } else {
                2.4
            };
            let small = self.bolts[i].small;
            let (wide, bright) = if small {
                (1.4, bright * 0.4)
            } else {
                (3.0 * s, bright)
            };
            self.light(p, wide, bright, h, true);
            if self.rng.unit() < dt * 40.0 {
                let v = self.rng.ball() * 0.6 - d * 1.5;
                self.part(
                    p,
                    v,
                    "dot1",
                    r,
                    0.35,
                    Look {
                        g: 2.0,
                        l0: 1.0,
                        l1: -2.0,
                        ..LOOK
                    },
                );
            }
        }
    }

    fn tick_floor(&mut self, dt: f32) {
        let real = self.real;
        for w in &mut self.warnings {
            w.t += real;
            if w.t >= w.dur {
                w.out = w.out.max(0.01);
            }
            if w.out > 0.0 {
                // (a large one that is gone at once is a flash, too)
                w.out += dt * if self.soft { 2.4 } else { 7.0 };
            }
            param(
                &mut w.node,
                "prog",
                ((w.t / w.dur).min(1.0) * 24.0).floor() / 24.0,
            );
            param(&mut w.node, "gone", w.out.min(1.0));
        }
        self.warnings.retain_mut(|w| {
            let on = w.out < 1.0;
            if !on {
                w.node.queue_free();
            }
            on
        });
        // (Where the waves of Feasts are by now, and how far out.)
        let joined = self.pours.iter().filter(|q| q.joined);
        let joined: Vec<(V3, f32)> = joined.map(|q| (q.p, q.front())).collect();
        for i in 0..self.pours.len() {
            let q = &mut self.pours[i];
            q.t += dt;
            let u = q.t / (0.62 + 0.05 * q.r);
            let front = q.front();
            let was = std::mem::replace(&mut q.last, front);
            let long = q.long();
            param(&mut q.node, "front", front);
            param(&mut q.node, "gone", ((u - 0.80) / 0.55).clamp(0.0, 1.0));
            let dry = ((q.t - long * 0.6) / q.dries()).clamp(0.0, 1.0);
            param(&mut q.node, "dry", dry);
            if q.joined {
                let all = joined.iter().filter(|o| (o.0 - q.p).length() < JOINS);
                let most = all.map(|o| o.1).fold(front, f32::max);
                q.under = ((most - front - 0.05) / 0.3).clamp(0.0, 1.0);
                param(&mut q.node, "under", q.under);
            }
            if u < 1.0 {
                // The crest breaks here and there, and throws drops ahead.
                let (mid, feast) = (q.p, q.feast);
                let many = if feast { 14.0 } else { 7.0 * (1.0 - q.quiet) };
                let n = ((front - was).max(0.0) * many).min(24.0) as usize;
                for _ in 0..n {
                    let a = self.rng.range(0.0, TAU);
                    let o = V3::new(a.cos(), 0.0, a.sin());
                    let h = if feast { 0.5 } else { 0.3 };
                    if self.pours[i].sunk(mid + o * front) {
                        continue;
                    }
                    self.drops(mid + o * front + V3::new(0.0, h, 0.0), 1, 1.2, 2.0);
                }
                if feast {
                    // Light travels with it, at eight places.
                    for k in 0..8 {
                        let a = k as f32 * TAU / 8.0 + 0.4;
                        let at = mid + V3::new(a.cos() * front, 0.6, a.sin() * front);
                        if self.pours[i].sunk(at) {
                            continue;
                        }
                        let s = 1.3 * (1.1 - u) * if self.soft { 0.6 } else { 1.0 };
                        self.light(at, 1.9, s, Hue::White, false);
                    }
                }
            }
            // It glows, but faintly: the floor before it is lit, not the whole place.
            let q = &self.pours[i];
            let s = if q.feast { 1.5 } else { 1.1 }
                * (1.0 - 0.7 * q.quiet)
                * (1.0 - (u / 1.3).clamp(0.0, 1.0))
                * if self.soft {
                    0.6 * (q.t / 0.12).min(1.0)
                } else {
                    1.0
                };
            let at = q.p + V3::new(0.0, 1.2, 0.0);
            self.light(at, (front * 0.9 + 1.0).min(7.0), s, Hue::White, true);
        }
        self.pours.retain_mut(|q| {
            let on = q.t < q.long() * 0.6 + q.dries();
            if !on {
                q.node.queue_free();
            }
            on
        });
        for i in 0..self.feasts.len() {
            let f = &mut self.feasts[i];
            f.t += dt;
            let t = f.t;
            let up = if self.soft { 0.35 } else { 0.16 };
            let gone = ((t - FEAST + 0.55) / 0.55).clamp(0.0, 1.0);
            let fade = (1.0 - t / up).max(gone).clamp(0.0, 1.0);
            for (n, at, yaw, late) in &mut f.set {
                n.set_visible(fade < 1.0);
                param(n, "fade", fade);
                let mut at = *at;
                let mut lean = 0.0;
                if *late >= 0.0 {
                    // The cups go up, meet over the table, and stay there.
                    let k = ((t - *late) / 0.28).clamp(0.0, 1.0);
                    let k = 1.0 - (1.0 - k) * (1.0 - k);
                    at.y = 0.72 + 0.52 * k;
                    lean = -0.34 * k;
                }
                let turn =
                    Basis::from_axis_angle(V3::UP, *yaw) * Basis::from_axis_angle(V3::RIGHT, lean);
                n.set_global_transform(Transform3D::new(turn, at));
            }
            let s = (1.0 - fade) * if self.soft { 0.8 } else { 1.2 };
            for at in f.along.clone().into_iter().step_by(2) {
                self.light(at + V3::new(0.0, 1.1, 0.0), 2.6, s, Hue::Candle, false);
            }
        }
        self.feasts.retain_mut(|f| {
            let on = f.t < FEAST;
            if !on {
                f.set.iter_mut().for_each(|s| s.0.queue_free());
            }
            on
        });
        for i in 0..self.beams.len() {
            let b = &mut self.beams[i];
            b.t += dt;
            let mut g = ((b.t - 0.05) / 0.25).clamp(0.0, 1.0);
            g = 1.0 - (1.0 - g).powi(3);
            if let Some(o) = &mut b.gone {
                *o += dt * 5.0;
                g *= 1.0 - o.min(1.0);
            }
            param(&mut b.node, "grow", g.max(0.01));
            let (p, tier) = (b.p, b.tier);
            let hue = [Hue::White, Hue::Candle, Hue::Soul][usize::from(tier)];
            self.light(
                p + V3::new(0.0, 0.5, 0.0),
                0.9 + 0.4 * f32::from(tier),
                2.2 * g,
                hue,
                false,
            );
            self.sprite(
                p + V3::new(0.0, 0.10, 0.0),
                self.a.sheet.glow2[0],
                self.a.ramp.gold,
                0.8,
                10.0,
                2.0,
                false,
                0.08,
            );
            if self.rng.unit() < dt * (1.5 + f32::from(tier)) {
                let at = p + V3::new(self.rng.range(-0.3, 0.3), self.rng.range(0.1, 0.5), 0.0);
                let ramp =
                    [self.a.ramp.bone, self.a.ramp.gold, self.a.ramp.soul][usize::from(tier)];
                self.part(at, V3::new(0.0, 0.5, 0.0), "twinkle", ramp, 0.4, LOOK);
            }
        }
        self.beams.retain_mut(|b| {
            let on = b.gone.is_none_or(|g| g < 1.0);
            if !on {
                b.node.queue_free();
            }
            on
        });
    }

    fn roll_barrel(&mut self, i: usize) {
        let w = &mut self.rolling[i];
        // it lies across its way, wobbles because it is thicker in the middle, and jumps a little on the joints
        let turn = (w.turned * 6.0).round() / 6.0;
        let b = Basis::from_axis_angle(V3::UP, w.yaw + 0.10 * (w.turned * 0.7).sin())
            * Basis::from_axis_angle(V3::RIGHT, turn)
            * Basis::from_axis_angle(V3::BACK, PI / 2.0);
        let size = BARREL / 0.32;
        let hop = (w.turned * 2.6).sin().abs() * 0.04;
        let c = V3::new(w.p.x, BARREL + hop, w.p.z);
        let b = b * Basis::from_scale(V3::splat(size));
        w.node
            .set_global_transform(Transform3D::new(b, snap(c) - b * V3::new(0.0, 0.44, 0.0)));
        let (p, wet) = (w.p, w.lit);
        let way = V3::new(w.yaw.sin(), 0.0, w.yaw.cos());
        let due = w.dust > if wet { 0.45 } else { 0.7 };
        if due {
            w.dust = 0.0;
        }
        self.mark(p, 0.30 + 0.25 * way.z.abs(), 0.28 + 0.2 * way.x.abs(), 1.8);
        if due {
            if wet {
                self.step(p - way * 0.3, true, true);
            } else {
                self.dust(p - way * 0.35, 2, 0.2, 0.9, false);
            }
        }
    }
    fn tick_wheels(&mut self) {
        for i in 0..self.rolling.len() {
            if self.rolling[i].barrel {
                self.roll_barrel(i);
                continue;
            }
            let w = &mut self.rolling[i];
            let b = Basis::from_axis_angle(V3::UP, w.yaw + PI / 2.0)
                * Basis::from_axis_angle(V3::new(0.0, 0.0, 1.0), -(w.turned * 12.0).round() / 12.0);
            // the lean and the small jumps of something heavy on uneven stones
            let hop = (w.turned * 3.3).sin().abs() * 0.05;
            let c = V3::new(w.p.x, 1.30 + hop, w.p.z);
            w.node.set_global_transform(Transform3D::new(
                b * Basis::from_scale(V3::splat(1.55)),
                snap(c),
            ));
            let (p, lit) = (w.p, w.lit);
            let way = V3::new(w.yaw.sin(), 0.0, w.yaw.cos());
            let due = w.dust > 0.45;
            if due {
                w.dust = 0.0;
            }
            self.mark(p, 0.30 + 0.7 * way.x.abs(), 0.30 + 0.7 * way.z.abs(), 2.0);
            if due {
                self.dust(p - way * 0.9, 3, 0.2, 1.8, true);
                let (ramp, n) = if lit {
                    (self.a.ramp.ember, 10)
                } else {
                    (self.a.ramp.fire, 5)
                };
                self.sparks(
                    p - way * 0.4 + V3::new(0.0, 0.05, 0.0),
                    -way,
                    n,
                    6.0,
                    ramp,
                    0.6,
                );
                self.trauma = self.trauma.max(0.22);
            }
            if lit {
                self.light(c, 3.4, 2.8, Hue::Candle, true);
                for k in 0..7 {
                    let a = TAU * k as f32 / 7.0 + self.t * 2.0;
                    let q = c + b * V3::new(a.cos(), a.sin(), 0.0) * 1.3;
                    self.flame(q, 16.0, 4.0, k as f32 * 0.37, self.a.ramp.fire, 0.4);
                }
            }
        }
    }

    fn tick_novas(&mut self, dt: f32, seen: &[Seen]) {
        let mut all = std::mem::take(&mut self.novas);
        let soul = self.a.ramp.soul;
        let mut dim: f32 = 0.0;
        for n in &mut all {
            n.cast += dt;
            let (g, big) = (n.p, n.r / 5.0);
            let Some(u) = &mut n.fired else {
                let u = (n.cast / (n.dur * 0.88)).clamp(0.0, 1.0);
                param(&mut n.ring, "draw", (u * 24.0).floor() / 24.0);
                param(&mut n.ring, "heat", 0.5 * u);
                self.light(
                    g + V3::new(0.0, 0.6, 0.0),
                    (2.4 + 3.0 * u) * big,
                    1.4 + 1.6 * u,
                    Hue::Soul,
                    true,
                );
                if n.cast > 0.3 * n.dur && n.r >= 4.0 && !n.quiet {
                    dim = 1.0;
                }
                if n.cast >= n.dur {
                    n.fired = Some(0.0);
                    self.dust(g, 14, 1.0, 9.0, true);
                    self.sparks(g + V3::new(0.0, 0.5, 0.0), V3::UP, 30, 11.0, soul, 1.2);
                    self.toss("rock", g + V3::new(0.0, 0.2, 0.0), 5, 5.5, 6.0);
                    self.floor_cracks(g, 7, 4.2 * big, 1.2, soul);
                    self.trauma = (self.trauma + 0.75).min(1.0);
                }
                continue;
            };
            // a small one is over sooner and hides nothing: it is used in the thick of a fight
            let small = n.r < 4.0;
            *u += dt * if small { 1.9 } else { 1.0 };
            let u = *u;
            // For a moment it is all there; then only what tells where it was stays, and one sees the fight again.
            let calm = if n.quiet {
                1.0
            } else {
                ((u - 0.28) / 0.14).clamp(0.0, 1.0)
            };
            if calm < 0.5 && !small {
                dim = 1.0;
            }
            let out = ((u - 1.15) / 0.5).clamp(0.0, 1.0);
            // reduced flash: the light swells for most of a second and the shapes grow instead of standing there at once
            let up = if self.soft {
                (u / 0.7).min(1.0) * 0.55
            } else {
                1.0
            };
            let slow = if self.soft { 3.2 } else { 1.0 };
            for (k, v) in [
                ("draw", 1.0),
                ("heat", (if self.soft { 0.3 } else { 1.0 }) - calm * 1.6),
                ("thin", calm),
                ("gone", out),
            ] {
                param(&mut n.ring, k, v);
            }
            self.light(
                g + V3::new(0.0, 1.5, -0.2),
                6.3 * big,
                (4.3 - 3.3 * calm) * (1.0 - out) * up,
                Hue::Soul,
                true,
            );
            self.light(
                g + V3::new(-0.25, 1.6, -3.4 * big),
                4.4 * big,
                3.2 * (1.0 - calm) * (1.0 - out) * up,
                Hue::Soul,
                false,
            );
            self.light(
                g + V3::new(0.0, 0.8, 0.0),
                2.6,
                2.6 * (1.0 - calm) * (1.0 - out) * up,
                Hue::White,
                false,
            );
            let q = (u * 15.0).floor() / 15.0;
            for (i, m) in n.blades.iter_mut().enumerate() {
                let outer = i < 14;
                let a = if outer {
                    TAU * (i as f32 + 0.5) / 14.0
                } else {
                    TAU * (i as f32 - 14.0) / 8.0
                } + 0.05;
                let r = if outer { 0.95 } else { 0.55 } * n.r;
                let mut w = ((q - r * 0.014 * slow) / (0.08 * slow)).clamp(0.0, 1.0);
                let o = V3::new(a.cos(), 0.0, a.sin());
                let at = g + o * r;
                // nobody is hidden behind a blade
                if seen.iter().any(|c| {
                    (at.x - c.p.x).abs() < c.r + 0.35 && at.z - c.p.z > -0.2 && at.z - c.p.z < 2.2
                }) {
                    w = 0.0;
                }
                if (small || calm > 0.0) && (i % 2 == 1 || calm > 0.0 && !outer) {
                    w = 0.0;
                }
                m.set_visible(w > 0.0 && out < 1.0);
                // (2: every other pixel.)
                param(m, "fade", if out > 0.0 { -out } else { 2.0 * calm.ceil() });
                let i = i as f32;
                let sc = if outer { 1.05 } else { 0.72 }
                    * (0.85 + 0.22 * (i * 2.7).sin())
                    * if small { 0.5 } else { 1.0 }
                    * (1.0 - 0.62 * calm);
                let b = Basis::from_axis_angle(V3::new(0.0, 0.0, 1.0), -0.34 * o.x)
                    * Basis::from_axis_angle(V3::RIGHT, 0.20 * o.z)
                    * Basis::from_axis_angle(V3::UP, 0.35 * (i * 1.9).sin());
                m.set_global_transform(Transform3D::new(
                    b * Basis::from_scale(V3::new(1.55, 1.25, 1.4) * sc),
                    snap(at + V3::new(0.0, -3.0 * sc * (1.0 - w), 0.0)),
                ));
                if w > 0.0 && calm <= 0.0 {
                    let h = 13.0 + 5.0 * (i * 2.0 + self.t * 7.0).sin();
                    self.flame(at + V3::new(0.0, 0.0, 0.12), h, 4.0, i * 0.31, soul, -0.4);
                }
            }
            let rise = 1.0 - (1.0 - (q / (0.16 * slow)).clamp(0.0, 1.0)).powi(2);
            // The angel is gone with the blow, half-drawn from the start.
            n.angel.set_visible(calm < 1.0);
            param(&mut n.angel, "fade", if calm > 0.0 { -calm } else { 2.0 });
            let y = -3.8 + 3.85 * rise + 0.04 * (self.t * 5.0).sin();
            n.angel.set_global_transform(Transform3D::new(
                Basis::from_axis_angle(V3::UP, 0.06)
                    * Basis::from_scale(V3::splat(if small { 0.5 } else { 0.90 })),
                snap(g + V3::new(-0.25, y, -3.55 * big)),
            ));
            if calm <= 0.0 {
                for s in seen.iter().filter(|s| s.p.distance_to(g) < n.r + 1.0) {
                    self.lightning(
                        g + V3::new(0.25, 0.9, -0.1),
                        s.chest,
                        2.0,
                        soul,
                        8,
                        0.26,
                        6.4,
                    );
                }
                let rate = if self.soft { 4.0 } else { 15.0 };
                for i in 0..7 {
                    let k = (i * 3 + (self.t * rate) as usize) % 14;
                    let at = |k: usize| {
                        let a = TAU * (k as f32 + 0.5) / 14.0 + 0.05;
                        g + V3::new(a.cos() * n.r * 0.98, 1.25, a.sin() * n.r * 0.98)
                    };
                    self.lightning(at(k), at(k + 1), 1.0, soul, 5, 0.16, 5.4);
                }
            }
            n.trail += dt;
            while n.trail > 1.0 / 30.0 {
                n.trail -= 1.0 / 30.0;
                for i in 0..if calm > 0.0 { 1 } else { 3 } {
                    let a = self.rng.range(0.0, TAU);
                    let r = self.rng.range(0.8, 4.8) * big;
                    let v = V3::new(0.0, self.rng.range(1.2, 3.2), 0.0);
                    let life = self.rng.range(0.4, 0.9);
                    self.part(
                        g + V3::new(a.cos(), 0.0, a.sin()) * r,
                        v,
                        if i % 2 == 1 { "dot2" } else { "twinkle" },
                        soul,
                        life,
                        Look {
                            l0: 1.0,
                            l1: -2.0,
                            ..LOOK
                        },
                    );
                }
            }
        }
        all.retain_mut(|n| {
            let on = n.fired.is_none_or(|u| u < 2.2);
            if !on {
                n.ring.queue_free();
                n.angel.queue_free();
                n.blades.iter_mut().for_each(|b| b.queue_free());
            }
            on
        });
        self.novas = all;
        self.dim = dim;
    }

    /// The rims that everything else has to leave free, the nearest to the middle of the picture first.
    pub fn hot_rims(&self) -> Vec<Rim> {
        let mut all: Vec<(f32, Rim)> = vec![];
        for w in self.warnings.iter().filter(|w| w.out <= 0.0) {
            let (k, sx, sz, arg, fwd) = w.shape.sizes();
            let p = w.at * V3::new(0.0, 0.0, fwd);
            let turn = w.at.basis.col_c();
            let rim = Rim {
                shape: [k, sx, sz, arg],
                at: [p.x, p.z, turn.x, turn.z],
            };
            all.push((p.distance_to(self.centre), rim));
        }
        for w in self.waves.iter().filter(|w| w.hostile && w.r > 0.1) {
            let rim = Rim {
                shape: [3.0, w.r, w.r, w.inner],
                at: [w.p.x, w.p.z, 0.0, 1.0],
            };
            all.push((w.p.distance_to(self.centre) * 0.5, rim));
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().take(warned::MOST).map(|a| a.1).collect()
    }
    /// Tells every effect and every plant where the rims are. `size` and `org` of the picture as for the lights.
    pub fn free_rims(
        &mut self,
        size: [usize; 2],
        org: [f32; 2],
        plants: Option<&mut Gd<ShaderMaterial>>,
    ) {
        let was = !self.hot.is_empty();
        self.hot = self.hot_rims();
        if self.hot.is_empty() && !was {
            return;
        }
        let mut t = warned::Tiles::default();
        t.build(size, org, &self.hot);
        let bytes = PackedByteArray::from(&t.ids[..]);
        let (w, h) = (t.across as i32 * 2, t.down as i32);
        let Some(img) = Image::create_from_data(w, h, false, Format::RGBA8, &bytes) else {
            return;
        };
        let same = self
            .rim_tiles
            .as_mut()
            .filter(|t| t.get_width() == w && t.get_height() == h);
        match same {
            Some(t) => t.update(&img),
            None => self.rim_tiles = ImageTexture::create_from_image(&img),
        }
        let mut all = [Vector4::ZERO; warned::MOST * 2];
        for (i, r) in self.hot.iter().enumerate() {
            for (k, [x, y, z, w]) in [r.shape, r.at].into_iter().enumerate() {
                all[i * 2 + k] = Vector4::new(x, y, z, w);
            }
        }
        let all = PackedVector4Array::from(&all[..]).to_variant();
        let n = (self.hot.len() as i32).to_variant();
        for m in self.cleared.iter_mut().chain(plants) {
            m.set_shader_parameter("warns", &all);
            m.set_shader_parameter("warns_n", &n);
            if let Some(t) = &self.rim_tiles {
                m.set_shader_parameter("warn_tiles", &t.to_variant());
            }
        }
    }
    /// Hand the lists to the renderer and forget them.
    pub fn flush(&mut self) {
        self.sprites.flush();
        self.strokes_mm.flush();
        self.flames.flush();
        self.marks.flush();
        // (reduced flash: fire sways, it does not dance)
        let rate = if self.soft { 4.0 } else { 12.0 };
        let tick = (self.t * rate).floor().to_variant();
        for m in &mut self.ticking {
            m.set_shader_parameter("tick", &tick);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_things_come_to_rest_flat() {
        let half = V3::new(0.03, 0.8, 0.2); // a blade
        let mut r = Rng::new(3);
        for _ in 0..50 {
            let b = Basis::from_euler(EulerOrder::YXZ, r.ball() * PI);
            let (b, y) = lie_down(b, half);
            assert!(b.to_cols()[1].y.abs() < 1e-3, "the long side is level");
            assert!((y - 0.03).abs() < 1e-6);
        }
    }

    #[test]
    fn walls_are_known() {
        let q = vec![vec![[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]]];
        assert!(inside(&q, V3::new(1.0, 0.0, 1.0)) && !inside(&q, V3::new(5.0, 0.0, 1.0)));
    }
}
