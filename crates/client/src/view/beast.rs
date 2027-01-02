//! Figures without a skeleton: stiff parts that are put together anew for every drawing. Straw, wicker and wood do not bend, so nothing here is skinned.
//!
//! Each creature is a list of meshes (`tools/artgen/beasts.py`) and one function that says where they are. Feet are put where the ground is: a leg stands
//! still while the body passes over it, then swings; how far the body has come drives the gait, so nothing slides. Limbs of two parts find their knee by themselves.
//! Attacks are written over `u`: 0..1 is the warning, however long the game makes it, 1 the blow, beyond it seconds.

use std::f32::consts::{PI, TAU};

pub mod choir;
mod home;
mod nest;
mod orchard;
mod road;
mod salt;
mod tide;
mod village;

use godot::builtin::{Basis, EulerOrder, Transform3D, Vector3};

use super::figure::Kind;
use super::moves::Act;
use super::pose::DEG;

type V3 = Vector3;
type X = Transform3D;

/// What a drawing is made from.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub act: Option<Act>,
    /// see above
    pub u: f32,
    /// clock of this figure, seconds
    pub t: f32,
    /// 0 stands, 1 walks
    pub gait: f32,
    pub speed: f32,
    /// direction of travel, seen from the figure
    pub dir: V3,
    /// spring that blows push: pitch, -, roll
    pub shock: V3,
    /// Tatterjack: stands among the scarecrows
    /// Cockler: still in the sand
    pub posed: bool,
    /// metres of water where it stands
    pub wet: f32,
    /// Netmender: where the other one is, seen from her
    pub pull: Option<V3>,
    /// Rookwife: rooks at home, 0..=ROOKS
    pub flock: usize,
    /// Thurifer: where his censer is, seen from him; none: it hangs still
    pub swing: Option<V3>,
    /// the Heap: how many arms it has
    pub arms: usize,
    /// the Reeve: how full his scales are, 0..=5
    pub scales: usize,
    /// Mother Rook: 1 = up in the air, 0 = on the ground; and whether she is on her way down
    pub lift: f32,
    pub falls: bool,
}

pub const ROOKS: usize = 7;
/// Links of one chain of the harrow.
const LINKS: usize = 7;
/// How far the harrow follows behind the middle of the horse.
const TRACE: f32 = 3.0;

pub struct Beast {
    kind: Kind,
    pub parts: Vec<&'static str>,
    /// where each part is, in the figure's own space; None = not there now
    pub at: Vec<Option<X>>,
    pub hips: V3,
    pub chest: V3,
    pub head: V3,
    pub hand: V3,
    /// metres walked
    dist: f32,
    steps: i32,
    seed: f32,
    /// Old Harrow: where the thing he drags is in the world, and its heading; angle and height while he swings it
    pub drag: Option<(V3, f32)>,
}

// --- small tools ----------------------------------------------------------------------------------------------------------------------
fn v(x: f32, y: f32, z: f32) -> V3 {
    V3::new(x, y, z)
}
/// Pitch (down in front), turn, roll in degrees.
fn e(x: f32, y: f32, z: f32) -> Basis {
    Basis::from_euler(EulerOrder::YXZ, v(x, y, z) * DEG)
}
fn at(p: V3, b: Basis) -> X {
    X::new(b, p)
}
fn sm(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Eased from key to key.
fn tr(u: f32, k: &[(f32, f32)]) -> f32 {
    let Some(first) = k.first() else { return 0.0 };
    if u <= first.0 {
        return first.1;
    }
    for w in k.windows(2) {
        if u <= w[1].0 {
            return w[0].1 + (w[1].1 - w[0].1) * sm((u - w[0].0) / (w[1].0 - w[0].0).max(1e-5));
        }
    }
    k[k.len() - 1].1
}
/// A part that hangs along -y, laid along `d`; its front looks towards `f`.
fn along(p: V3, d: V3, f: V3) -> X {
    let y = -d.normalized_or_zero();
    let mut z = f - y * f.dot(y);
    if z.length() < 1e-3 {
        z = v(1.0, 0.0, 0.0) - y * y.x;
    }
    let z = z.normalized_or_zero();
    X::new(Basis::from_cols(y.cross(z), y, z), p)
}
/// Two stiff parts from `a` towards `b`; the joint gives way towards `knee`.
fn limb(a: V3, b: V3, l: (f32, f32), knee: V3) -> (X, X) {
    let mut d = b - a;
    let r = d
        .length()
        .clamp((l.0 - l.1).abs() + 1e-3, (l.0 + l.1) * 0.9995);
    d = d.normalized_or_zero();
    let k = (knee - d * knee.dot(d)).normalized_or_zero();
    let c = ((l.0 * l.0 + r * r - l.1 * l.1) / (2.0 * l.0 * r)).clamp(-1.0, 1.0);
    let j = a + d * (l.0 * c) + k * (l.0 * (1.0 - c * c).sqrt());
    (along(a, j - a, knee), along(j, a + d * r - j, knee))
}
/// Where a foot is, measured from below its hip: forward, up. `ph` 0..1, it stands during `duty`.
fn tread(ph: f32, duty: f32, stride: f32, high: f32) -> (f32, f32) {
    let ph = ph.rem_euclid(1.0);
    let reach = stride * duty;
    if ph < duty {
        (reach * (0.5 - ph / duty), 0.0)
    } else {
        let s = (ph - duty) / (1.0 - duty);
        (reach * (sm(s) - 0.5), high * (s * PI).sin())
    }
}
fn turn(k: X, by: X) -> X {
    by * k
}

/// Old Harrow's harrow on its way round, degrees from behind him.
fn swing(u: f32) -> f32 {
    tr(
        u,
        &[
            (0.0, 0.0),
            (0.88, 52.0),
            (0.96, 60.0),
            (1.40, 296.0),
            (1.70, 334.0),
            (2.3, 360.0),
        ],
    )
}

impl Beast {
    pub fn new(kind: Kind, seed: f32) -> Option<Self> {
        let parts: Vec<&'static str> = match kind {
            Kind::Stookling => vec!["st_body", "st_leg", "st_leg"],
            Kind::HurdleRam => {
                let mut p = vec!["hr_body", "hr_head", "hr_tail"];
                p.extend(["hr_leg_u", "hr_leg_l"].repeat(4));
                p
            }
            Kind::Gleaner => vec![
                "gl_torso", "gl_head", "gl_rake", "gl_leg_u", "gl_leg_l", "gl_leg_u", "gl_leg_l",
                "gl_arm_u", "gl_arm_l", "gl_arm_u", "gl_arm_l",
            ],
            Kind::Pressman => vec![
                "pm_body", "pm_screw", "pm_head", "pm_cask", "pm_leg_u", "pm_leg_l", "pm_leg_u",
                "pm_leg_l", "pm_arm_u", "pm_arm_l", "pm_arm_u", "pm_arm_l",
            ],
            Kind::Rookwife => {
                let mut p = vec!["rw_body", "rw_cloak", "rw_head", "rw_arm", "rw_arm"];
                p.extend(["rk_sit"; ROOKS]);
                p
            }
            Kind::Rook => vec!["rk_body", "rk_wing", "rk_tip", "rk_wing", "rk_tip"],
            Kind::Tatterjack => vec![
                "tj_pole", "tj_coat", "tj_head", "tj_arm", "tj_arm", "tj_blade",
            ],
            Kind::OldHarrow => {
                let mut p = vec![
                    "oh_body",
                    "oh_neck",
                    "oh_head",
                    "oh_collar",
                    "oh_tail",
                    "oh_harrow",
                ];
                p.extend(["oh_leg_f", "oh_leg_l", "oh_leg_f", "oh_leg_l"]);
                p.extend(["oh_leg_h", "oh_leg_l", "oh_leg_h", "oh_leg_l"]);
                p.extend(["oh_link"; LINKS * 2]);
                p
            }
            Kind::Reeve => Self::village_parts(kind)?,
            Kind::MotherRook | Kind::NestRoot | Kind::RookwifeOld => Self::nest_parts(kind)?,
            Kind::SaltSaint
            | Kind::Oarsman
            | Kind::Buoyman
            | Kind::Wrackman
            | Kind::Harbourmaster
            | Kind::Children
            | Kind::EelFather => Self::tide_parts(kind)?,
            Kind::Penny | Kind::Dog => Self::home_parts(kind)?,
            Kind::Windfall | Kind::Toper | Kind::ToperHome => Self::orchard_parts(kind)?,
            Kind::Drover
            | Kind::StrawBeast
            | Kind::RibbonCow
            | Kind::Weathercock
            | Kind::NineRooks
            | Kind::Scarecrow => Self::road_parts(kind)?,
            Kind::Novice
            | Kind::Delver
            | Kind::OpenGrave
            | Kind::Scrivener
            | Kind::Thurifer
            | Kind::Chorister
            | Kind::TheHeap
            | Kind::Choirmaster
            | Kind::Candle
            | Kind::NoviceFree(_) => Self::choir_parts(kind)?,
            _ => Self::salt_parts(kind)?,
        };
        let at = vec![None; parts.len()];
        Some(Self {
            kind,
            parts,
            at,
            hips: V3::ZERO,
            chest: V3::ZERO,
            head: V3::ZERO,
            hand: V3::ZERO,
            dist: seed * 3.0,
            steps: 0,
            seed,
            drag: None,
        })
    }

    fn stride(&self, speed: f32) -> f32 {
        match self.kind {
            Kind::Stookling => 0.62,
            Kind::HurdleRam => {
                if speed > 3.0 {
                    2.6
                } else {
                    1.15
                }
            }
            Kind::Gleaner => 2.3,
            Kind::Pressman => 1.05,
            Kind::Rookwife => 0.8,
            Kind::Reeve => 1.25,
            Kind::MotherRook => 1.3,
            Kind::Tatterjack => 1.25,
            Kind::Cockler | Kind::Dog => 0.62,
            Kind::Penny => 1.1,
            // once round
            Kind::Windfall => 2.07,
            Kind::Toper | Kind::ToperHome => 1.05,
            Kind::StrawBeast | Kind::RibbonCow => {
                if speed > 3.0 {
                    3.2
                } else {
                    1.35
                }
            }
            Kind::Novice | Kind::NoviceFree(_) => 0.95,
            Kind::Delver => 1.0,
            Kind::Thurifer | Kind::Chorister => 0.8,
            Kind::TheHeap => 1.5,
            Kind::Creelman => 1.1,
            Kind::Netmender => 1.3,
            Kind::GreyAngler => 1.9,
            Kind::Strandling => 1.7,
            Kind::Tidewife => 2.6,
            Kind::OldHarrow => {
                if speed > 4.0 {
                    4.6
                } else {
                    2.3
                }
            }
            _ => 1.0,
        }
    }
    /// Go on by what the body really moved. Returns true when a foot comes down hard enough to be seen.
    pub fn walk(&mut self, dt: f32, speed: f32, turning: f32) -> bool {
        self.dist += (speed + turning.abs() * 0.25) * dt / self.stride(speed);
        let beats = match self.kind {
            Kind::Stookling | Kind::Tatterjack => 1.0,
            _ => 2.0,
        };
        let n = (self.dist * beats).floor() as i32;
        let hit = n != self.steps && speed > 0.4;
        self.steps = n;
        hit && !matches!(
            self.kind,
            Kind::Rook
                | Kind::Rookwife
                | Kind::RookwifeOld
                | Kind::MotherRook
                | Kind::NestRoot
                | Kind::Netmender
                | Kind::Strandling
                | Kind::Creel
                | Kind::Dog
                | Kind::Novice
                | Kind::Scrivener
                | Kind::Thurifer
                | Kind::Chorister
                | Kind::Choirmaster
                | Kind::Weathercock
                | Kind::Windfall
        )
    }
    /// The harrow follows like something heavy on a rope; `spin` = angle about the horse and height while he swings it.
    pub fn pull(&mut self, pos: V3, yaw: f32, act: Option<Act>, u: f32) {
        if self.kind != Kind::OldHarrow {
            return;
        }
        let back = v(-yaw.sin(), 0.0, -yaw.cos());
        let (p, h) = self.drag.unwrap_or((pos + back * TRACE, yaw));
        if act == Some(Act::HarrowSwing) {
            // he turns on the spot and lets it fly round behind him: from one flank across the front to the other
            let a = swing(u) * DEG;
            let r = tr(
                u,
                &[
                    (0.0, TRACE),
                    (0.9, 2.8),
                    (1.08, 3.7),
                    (1.5, 3.7),
                    (2.3, TRACE),
                ],
            );
            let up = tr(
                u,
                &[
                    (0.0, 0.0),
                    (0.8, 0.10),
                    (1.05, 0.65),
                    (1.4, 0.50),
                    (1.6, 0.0),
                ],
            );
            let q = Basis::from_axis_angle(V3::UP, a) * back;
            self.drag = Some((
                pos + q * r + v(0.0, up, 0.0),
                (-q.x).atan2(-q.z) - 0.3 * (u - 0.9).clamp(0.0, 0.5),
            ));
            return;
        }
        let mut d = pos + back * 0.9 - v(p.x, 0.0, p.z);
        d.y = 0.0;
        let l = d.length();
        let rope = TRACE - 0.9;
        let q = if l > 12.0 {
            pos + back * TRACE
        } else if l > rope {
            v(p.x, 0.0, p.z) + d * ((l - rope) / l)
        } else {
            // he backs up: it is pushed aside, never into him
            let away = pos - v(p.x, 0.0, p.z);
            let near = away.length();
            if near < 1.9 && near > 1e-3 {
                pos - away * (1.9 / near)
            } else {
                v(p.x, 0.0, p.z)
            }
        };
        let want = if l > 0.05 { d.x.atan2(d.z) } else { h };
        let turn = (want - h + PI).rem_euclid(TAU) - PI;
        let moved = (q - v(p.x, 0.0, p.z)).length();
        self.drag = Some((q, h + turn * (moved * 0.9).min(1.0)));
    }

    /// Put the parts where they belong.
    pub fn pose(&mut self, n: &Now) {
        match self.kind {
            Kind::Stookling => self.stookling(n),
            Kind::HurdleRam => self.ram(n),
            Kind::Gleaner => self.gleaner(n),
            Kind::Pressman => self.pressman(n),
            Kind::Rookwife => self.rookwife(n),
            Kind::Rook => self.rook(n),
            Kind::Reeve => self.reeve(n),
            Kind::MotherRook => self.mother_rook(n),
            Kind::NestRoot => self.nest_root(n),
            Kind::RookwifeOld => self.rookwife_old(n),
            Kind::Tatterjack => self.tatterjack(n),
            Kind::OldHarrow => self.harrow(n),
            Kind::Cockler => self.cockler(n),
            Kind::Creelman => self.creelman(n),
            Kind::Creel => self.creel(n),
            Kind::Penny => self.penny(n),
            Kind::Dog => self.dog(n),
            Kind::Drover => self.drover(n),
            Kind::StrawBeast => self.strawbeast(n, false),
            Kind::RibbonCow => self.strawbeast(n, true),
            Kind::Weathercock => self.weathercock(n),
            Kind::Windfall => self.windfall(n),
            Kind::Toper => self.toper(n, false),
            Kind::ToperHome => self.toper(n, true),
            Kind::Scarecrow => self.waits(n),
            Kind::NineRooks => self.nine(n),
            Kind::Novice | Kind::NoviceFree(_) => self.novice(n),
            Kind::Delver => self.delver(n),
            Kind::OpenGrave => self.grave(n),
            Kind::Scrivener => self.scrivener(n),
            Kind::Thurifer => self.thurifer(n),
            Kind::Chorister => self.chorister(n),
            Kind::TheHeap => self.heap(n),
            Kind::Choirmaster => self.choirmaster(n),
            Kind::Candle => self.candle(n),
            Kind::Netmender => self.netmender(n),
            Kind::GreyAngler => self.angler(n),
            Kind::Strandling => self.strandling(n),
            Kind::Tidewife => self.tidewife(n),
            Kind::SaltSaint => self.salt_saint(n),
            Kind::Children => self.children(n),
            Kind::Oarsman => self.oarsman(n),
            Kind::Buoyman => self.buoyman(n),
            Kind::Wrackman => self.wrackman(n),
            Kind::Harbourmaster => self.harbourmaster(n),
            Kind::EelFather => self.eel_father(n),
            _ => {}
        }
    }
    fn whole(&mut self, by: X) {
        for a in self.at.iter_mut().flatten() {
            *a = turn(*a, by);
        }
        for p in [
            &mut self.hips,
            &mut self.chest,
            &mut self.head,
            &mut self.hand,
        ] {
            *p = by * *p;
        }
    }
    fn shocked(&mut self, n: &Now, pivot: f32, k: f32) {
        let b = Basis::from_euler(EulerOrder::YXZ, n.shock * k);
        let p = v(0.0, pivot, 0.0);
        self.whole(X::new(b, p - b * p));
    }

    // --- a sheaf that got up: both feet at once, never still ---------------------------------------------------------------------------
    fn stookling(&mut self, n: &Now) {
        let ph = self.dist.rem_euclid(1.0);
        let side = if (self.dist.floor() as i64) % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        let g = n.gait;
        let mut up = 0.30 * (ph * PI).sin() * g;
        // flat when it lands, long in the air
        let mut sq = 1.0 + g * (0.16 * (ph * PI).sin() - 0.20 * (1.0 - (ph * 6.0).min(1.0)));
        let mut pitch = g * (16.0 - 26.0 * ph);
        let mut roll = side * 9.0 * g * (ph * PI).sin();
        let mut yaw = 0.0;
        let mut fwd = 0.0;
        // standing it breathes, rustles and looks about
        let idle = 1.0 - g;
        sq += idle * 0.025 * (n.t * 5.2 + self.seed * 9.0).sin();
        roll += idle * 4.0 * (n.t * 2.1 + self.seed * 20.0).sin();
        yaw += idle * 26.0 * (n.t * 0.9 + self.seed * 40.0).sin().powi(5);
        let mut fat = 1.0;
        match n.act {
            Some(Act::Peck) => {
                pitch = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.75, -34.0),
                        (0.93, -38.0),
                        (1.02, 58.0),
                        (1.16, 50.0),
                        (1.45, 0.0),
                    ],
                );
                fwd = tr(n.u, &[(0.0, 0.0), (0.9, -0.14), (1.02, 0.30), (1.4, 0.0)]);
                sq = tr(n.u, &[(0.0, 1.0), (0.8, 0.84), (1.02, 1.14), (1.4, 1.0)]);
            }
            Some(Act::Hop) => {
                sq = tr(
                    n.u,
                    &[
                        (0.0, 1.0),
                        (0.55, 0.62),
                        (0.66, 0.60),
                        (0.74, 1.30),
                        (0.94, 1.12),
                        (1.0, 0.60),
                        (1.18, 1.1),
                        (1.35, 1.0),
                    ],
                );
                up = if n.u > 0.66 && n.u < 1.0 {
                    1.15 * ((n.u - 0.66) / 0.34 * PI).sin()
                } else {
                    0.0
                };
                pitch = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.6, 14.0),
                        (0.76, -24.0),
                        (0.98, 30.0),
                        (1.3, 0.0),
                    ],
                );
            }
            Some(Act::Flare) => {
                // swells, trembles faster and faster
                let k = sm(n.u);
                fat = 1.0 + 0.42 * k;
                sq = 1.0 - 0.14 * k;
                roll = k * 11.0 * (n.t * (30.0 + 26.0 * k)).sin();
                pitch = -10.0 * k;
            }
            Some(Act::Hit | Act::Stagger) => {
                pitch = -24.0 * tr(n.u, &[(0.0, 0.0), (0.3, 1.0), (1.0, 0.0)]);
            }
            _ => {}
        }
        let body = v(0.0, 0.13 + up, fwd);
        let b = e(pitch, yaw, roll) * Basis::from_scale(v(fat / sq.sqrt(), sq, fat / sq.sqrt()));
        self.at[0] = Some(at(body, b));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let tuck = if up > 0.02 { 0.06 } else { 0.0 };
            let kick = g * (0.12 - 0.24 * ph) * if up > 0.05 { 1.0 } else { 0.5 };
            let d = if n.act == Some(Act::Hop) && up > 0.05 {
                34.0
            } else {
                0.0
            };
            self.at[1 + i] = Some(at(
                v(s * 0.10, 0.22 + up + tuck, fwd * 0.4 + kick),
                e(d - kick * 90.0, s * 10.0, 0.0),
            ));
        }
        self.hips = body + v(0.0, 0.2, 0.0);
        self.chest = body + b * v(0.0, 0.5, 0.0);
        self.head = body + b * v(0.0, 0.8, 0.0);
        self.hand = body + b * v(0.3, 0.3, 0.2);
        self.shocked(n, 0.0, 0.8);
    }

    // --- hurdles on four posts: trots stiffly, gallops when it charges --------------------------------------------------------------------
    fn ram(&mut self, n: &Now) {
        const HIGH: f32 = 0.93;
        let run = sm((n.speed - 2.4) / 1.4);
        let charge = n.act == Some(Act::Charge);
        let g = n.gait;
        let ph = self.dist;
        let mut pitch =
            g * (2.5 * (ph * TAU * 2.0).sin() * (1.0 - run) + run * 11.0 * (ph * TAU).sin());
        let mut roll = g * 4.0 * (ph * TAU).sin() * (1.0 - run);
        let mut y = HIGH
            + g * (0.03 * (ph * TAU * 2.0).cos().abs()
                + run * 0.15 * (ph * TAU + 1.0).sin().max(0.0));
        let mut back = 0.0;
        let mut head = (
            8.0 + 5.0 * (n.t * 1.3 + self.seed * 9.0).sin(),
            12.0 * (n.t * 0.7 + self.seed * 5.0).sin() * (1.0 - g),
        );
        let mut paw = 0.0;
        let mut splay = 0.0;
        match n.act {
            Some(Act::Charge) => {
                if n.u < 1.0 {
                    head.0 = tr(n.u, &[(0.0, 8.0), (0.35, -22.0), (0.8, 44.0), (1.0, 48.0)]);
                    head.1 = 0.0;
                    pitch = tr(n.u, &[(0.0, 0.0), (0.4, -6.0), (1.0, 9.0)]);
                    back = tr(n.u, &[(0.0, 0.0), (1.0, -0.30)]);
                    y -= tr(n.u, &[(0.0, 0.0), (1.0, 0.13)]);
                    paw = (n.u * 3.0).fract();
                } else {
                    head = (46.0, 0.0);
                }
            }
            Some(Act::Butt) => {
                head.0 = tr(
                    n.u,
                    &[
                        (0.0, 8.0),
                        (0.7, 50.0),
                        (0.92, 54.0),
                        (1.03, -42.0),
                        (1.2, -34.0),
                        (1.6, 8.0),
                    ],
                );
                head.1 = 0.0;
                back = tr(n.u, &[(0.0, 0.0), (0.9, -0.24), (1.02, 0.36), (1.5, 0.0)]);
                pitch = tr(n.u, &[(0.0, 0.0), (0.9, 8.0), (1.04, -9.0), (1.5, 0.0)]);
            }
            Some(Act::Crash) => {
                // reels back, drops on its knees, hangs there askew, shakes itself
                splay = tr(n.u, &[(0.0, 0.0), (0.16, 1.0), (2.3, 1.0), (2.75, 0.0)]);
                y -= 0.34 * splay;
                roll = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.10, -20.0),
                        (0.34, 17.0),
                        (0.6, 13.0),
                        (2.3, 13.0),
                        (2.75, 0.0),
                    ],
                );
                pitch = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.08, -26.0),
                        (0.34, 13.0),
                        (2.3, 10.0),
                        (2.75, 0.0),
                    ],
                );
                back = tr(n.u, &[(0.0, 0.0), (0.2, -0.5), (2.8, -0.4)]);
                head = (
                    34.0 + 6.0 * (n.t * 3.0).sin(),
                    24.0 * (n.t * 4.2).sin() * splay,
                );
                if n.u > 2.35 {
                    roll += 11.0 * (n.t * 38.0).sin() * (1.0 - sm((n.u - 2.35) / 0.4));
                }
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                head.0 -= 30.0 * k;
                pitch -= 8.0 * k;
                back = -0.15 * k;
            }
            _ => {}
        }
        let root = at(v(0.0, y, back), e(pitch, 0.0, roll));
        self.at[0] = Some(root);
        let hb = e(head.0, head.1, 0.0);
        self.at[1] = Some(root * at(v(0.0, 0.22, 0.86), hb));
        let wag = 16.0 * (n.t * 7.0 + self.seed).sin() * (0.4 + g);
        self.at[2] = Some(root * at(v(0.0, 0.26, -0.86), e(28.0 + 36.0 * run, 0.0, wag)));
        // trot: the diagonal pairs together. gallop: hind feet, then fore feet
        let trot = [0.0, 0.5, 0.5, 0.0];
        let leap = [0.42, 0.54, 0.0, 0.12];
        for i in 0..4 {
            let (s, front) = (if i % 2 == 0 { 1.0 } else { -1.0 }, i < 2);
            let hip = v(s * 0.30, -0.26, if front { 0.60 } else { -0.60 });
            let p = if run > 0.5 { leap[i] } else { trot[i] };
            let (f, h) = tread(
                ph + p,
                0.62 - 0.27 * run,
                self.stride(n.speed),
                0.16 + 0.24 * run,
            );
            let mut foot = v(s * (0.34 + 0.24 * splay), h * g, hip.z) + n.dir * (f * g);
            if splay > 0.0 {
                foot.z += if front { 0.40 } else { -0.10 } * splay;
            }
            if paw > 0.0 && i == 0 {
                foot += v(0.0, 0.20 * (paw * PI).sin(), 0.30 * (paw * TAU).cos());
            }
            if charge && n.u >= 1.0 && n.speed < 1.0 {
                foot.y = 0.0;
            }
            let knee = v(0.0, 0.0, if front { 1.0 } else { -1.0 });
            let (a, b) = limb(root * hip, foot + v(0.0, 0.02, 0.0), (0.42, 0.44), knee);
            self.at[3 + i * 2] = Some(a);
            self.at[4 + i * 2] = Some(b);
        }
        self.hips = root * v(0.0, 0.0, -0.4);
        self.chest = root * v(0.0, 0.1, 0.3);
        self.head = root * v(0.0, 0.35, 1.1);
        self.hand = root * (v(0.0, 0.22, 0.86) + hb * v(0.0, 0.0, 0.5));
        self.shocked(n, 0.4, 0.45);
    }

    // --- a stork: long slow strides, the head waits and then darts ------------------------------------------------------------------------
    fn gleaner(&mut self, n: &Now) {
        const LEG: (f32, f32) = (0.60, 1.20);
        let g = n.gait;
        let ph = self.dist;
        let mut y = 1.72
            + g * 0.05 * (ph * TAU * 2.0).cos()
            + (1.0 - g) * 0.025 * (n.t * 1.4 + self.seed).sin();
        let mut lean = v(8.0 + g * 4.0, 0.0, g * 5.0 * (ph * TAU).sin());
        let mut fwd = 0.0;
        let mut nod = (
            4.0,
            16.0 * (n.t * 0.8 + self.seed * 7.0).sin().powi(3) * (1.0 - g),
            0.0,
        );
        let dart = (ph * 2.0).fract();
        let mut poke = g * 0.10 * (sm(dart * 4.0) - dart);
        // the rake: where the right hand holds it, which way its head points, and how far the shaft has slid out
        let mut hold = v(-0.42, 0.42, 0.34);
        let mut to = v(-0.18, 1.0, -0.22);
        let mut face = v(0.0, 0.0, 1.0);
        let mut slide = -0.55;
        let mut long = 1.0;
        let mut stab = 0.0;
        let mut fall = 0.0;
        let mut spin = 0.0;
        let mix = |a: V3, b: V3, k: f32| a.lerp(b, k);
        match n.act {
            Some(Act::RakeIn) => {
                let up = tr(n.u, &[(0.0, 0.0), (0.7, 1.0)]);
                let out = tr(n.u, &[(0.86, 0.0), (1.0, 1.0)]);
                let home = tr(n.u, &[(1.16, 0.0), (1.62, 1.0)]);
                let rest = tr(n.u, &[(1.75, 0.0), (2.15, 1.0)]);
                to = mix(mix(to, v(0.0, 0.92, -0.45), up), v(0.0, -0.46, 0.89), out)
                    .lerp(v(-0.18, 1.0, -0.22), rest);
                face = mix(face, v(0.0, -1.0, -0.3), out * (1.0 - rest));
                hold = mix(
                    mix(hold, v(-0.12, 0.95, 0.05), up),
                    v(-0.08, 0.34, 1.0 - 0.85 * home),
                    out,
                )
                .lerp(v(-0.42, 0.42, 0.34), rest);
                slide = -0.55 + (0.2 * up + 1.25 * out - 1.0 * home) * (1.0 - rest);
                long = 1.0 + 0.62 * out * (1.0 - home);
                lean.x = tr(
                    n.u,
                    &[
                        (0.0, 8.0),
                        (0.8, -20.0),
                        (1.0, 62.0),
                        (1.16, 60.0),
                        (1.65, 22.0),
                        (2.1, 8.0),
                    ],
                );
                y -= tr(
                    n.u,
                    &[(0.0, 0.0), (0.8, 0.0), (1.0, 0.34), (1.6, 0.16), (2.1, 0.0)],
                );
                fwd = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.8, -0.18),
                        (1.0, 0.30),
                        (1.6, -0.1),
                        (2.1, 0.0),
                    ],
                );
            }
            Some(Act::StiltStab) => {
                stab = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.8, 1.0),
                        (0.93, 1.05),
                        (1.0, 2.0),
                        (1.22, 2.0),
                        (1.6, 0.0),
                    ],
                );
                lean.x = tr(n.u, &[(0.0, 8.0), (0.85, -16.0), (1.0, 22.0), (1.6, 8.0)]);
                y += tr(n.u, &[(0.0, 0.0), (0.85, 0.05), (1.0, -0.16), (1.6, 0.0)]);
            }
            Some(Act::Ring) => {
                // leans back, then once round with the rake at arm's length
                let up = tr(n.u, &[(0.0, 0.0), (0.75, 1.0), (1.95, 1.0), (2.4, 0.0)]);
                spin = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.88, -70.0),
                        (0.97, -64.0),
                        (1.10, 60.0),
                        (1.40, 296.0),
                        (1.62, 352.0),
                        (2.0, 360.0),
                    ],
                );
                to = mix(to, v(0.0, -0.24, 0.97), up);
                face = mix(face, v(1.0, 0.0, 0.0), up);
                hold = mix(hold, v(-0.05, 0.42, 0.62), up);
                slide = -0.55 + 1.35 * up;
                long = 1.0 + 0.45 * up;
                lean.x = 8.0 + 16.0 * up;
                y -= 0.18 * up;
            }
            Some(Act::Topple) => {
                fall = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.18, 0.10),
                        (0.55, 1.0),
                        (0.66, 0.955),
                        (0.78, 1.0),
                        (2.45, 1.0),
                        (3.15, 0.0),
                    ],
                );
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                lean.x -= 16.0 * k;
                nod.0 -= 18.0 * k;
            }
            _ => {}
        }
        poke += lean.x.max(0.0) * 0.001;
        let chest = at(v(0.0, y, fwd), e(lean.x, spin, lean.z));
        self.at[0] = Some(chest);
        self.at[1] = Some(
            chest
                * at(
                    v(0.0, 0.76, 0.08 + poke),
                    e(nod.0 - lean.x * 0.75, nod.1, -lean.z),
                ),
        );
        let to = to.normalized_or_zero();
        let mut rake = along(hold + to * slide, to, face);
        rake.basis = rake.basis * Basis::from_scale(v(1.0, long, 1.0));
        let rake = chest * rake;
        let duty = 0.60;
        for i in 0..2 {
            let s = if i == 0 { 1.0 } else { -1.0 };
            let (f, h) = tread(ph + 0.5 * i as f32, duty, self.stride(n.speed), 0.50);
            let mut foot = v(
                s * (0.17 + 0.10 * (1.0 - g) + 0.16 * (spin.abs() / 180.0).min(1.0)),
                h * g,
                (1.0 - g) * s * 0.10,
            ) + n.dir * (f * g);
            if stab > 0.0 && i == 1 {
                let a = stab.min(1.0);
                let b = (stab - 1.0).clamp(0.0, 1.0);
                foot = foot
                    .lerp(v(s * 0.12, 0.85, 0.42), a)
                    .lerp(v(0.0, 0.02, 1.42), b);
            }
            if fall > 0.0 {
                foot = foot.lerp(v(s * 0.62, 0.14 + 0.1 * s, 0.30 * s), fall);
            }
            let (a, b) = limb(
                chest * v(s * 0.10, -0.02, 0.0),
                foot,
                LEG,
                v(0.12 * s, 0.0, 1.0),
            );
            self.at[3 + i * 2] = Some(a);
            self.at[4 + i * 2] = Some(b);
        }
        let grip = rake.basis.col_b().normalized_or_zero();
        let mut hands = [chest * hold, chest * hold - grip * 0.62];
        if fall > 0.0 {
            hands[1] = hands[1].lerp(chest * v(0.55, 0.9, 0.35), fall);
        }
        self.at[2] = Some(rake);
        for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (a, b) = limb(
                chest * v(s * 0.20, 0.58, 0.05),
                hands[i],
                (0.48, 0.55),
                chest.basis * v(s * 0.8, -0.8, -0.4),
            );
            self.at[7 + i * 2] = Some(a);
            self.at[8 + i * 2] = Some(b);
        }
        self.hips = v(0.0, y, fwd);
        self.chest = chest * v(0.0, 0.45, 0.0);
        self.head = chest * v(0.0, 1.0, 0.1);
        self.hand = rake * v(0.0, -2.1, 0.0);
        if fall > 0.0 {
            // over like a felled pole, about the foot of the stilts
            self.whole(at(v(0.0, 0.16 * fall, 0.0), e(0.0, 0.0, 86.0 * fall)));
        }
        self.shocked(n, 0.0, 0.35);
    }

    // --- a cider press on two legs: waddles, everything about him is heavy ----------------------------------------------------------------
    fn pressman(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let breath = (n.t * 1.9 + self.seed * 6.0).sin();
        let mut y = 1.0 + g * 0.045 * (ph * TAU * 2.0).cos().abs() + (1.0 - g) * 0.012 * breath;
        let mut b = v(
            2.0 + g * 3.0,
            g * 7.0 * (ph * TAU).cos(),
            g * 8.0 * (ph * TAU).sin(),
        );
        let mut fwd = 0.0;
        let mut press = 0.10 + 0.05 * breath;
        let mut turn_ = n.t * 14.0 + self.dist * 80.0;
        let mut head = (0.0, 12.0 * (n.t * 0.9).sin(), 0.0);
        // left hand hangs, the right one steadies the cask on the shoulder
        let swing = g * 0.20 * (ph * TAU).sin();
        let mut hl = v(0.80, -0.34, 0.16 + swing);
        let mut hr = v(-0.72, 0.62, 0.30);
        let mut cask = Some((v(-0.66, 0.92, 0.02), e(84.0, 0.0, 0.0)));
        let mut lift = [0.0f32; 2];
        match n.act {
            Some(Act::Lob) => {
                let up = tr(n.u, &[(0.0, 0.0), (0.45, 1.0)]);
                let go = tr(n.u, &[(0.82, 0.0), (1.0, 1.0)]);
                let rest = tr(n.u, &[(1.3, 0.0), (1.9, 1.0)]);
                let over = v(0.0, 1.32, -0.30).lerp(v(0.0, 1.02, 0.95), go);
                let c = v(-0.66, 0.92, 0.02).lerp(over, up);
                cask = (n.u < 1.0).then(|| (c, e(84.0 - 30.0 * up + 60.0 * go, 90.0 * up, 0.0)));
                if n.u > 1.55 {
                    // the next one comes up out of the press
                    cask = Some((v(-0.66, 0.40 + 0.52 * rest, 0.02), e(84.0, 0.0, 0.0)));
                }
                hr = hr
                    .lerp(over + v(-0.24, -0.08, 0.0), up)
                    .lerp(v(-0.72, 0.62, 0.30), rest);
                hl = hl
                    .lerp(over + v(0.24, -0.08, 0.0), up)
                    .lerp(v(0.80, -0.34, 0.16), rest);
                b.x = tr(
                    n.u,
                    &[
                        (0.0, 2.0),
                        (0.5, -8.0),
                        (0.85, -19.0),
                        (1.0, 24.0),
                        (1.25, 20.0),
                        (1.8, 2.0),
                    ],
                );
                fwd = tr(n.u, &[(0.0, 0.0), (0.85, -0.14), (1.0, 0.18), (1.7, 0.0)]);
            }
            Some(Act::Backhand) => {
                b.y = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.7, 62.0),
                        (0.92, 68.0),
                        (1.08, -62.0),
                        (1.25, -58.0),
                        (1.7, 0.0),
                    ],
                );
                b.x = 6.0;
                let k = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (1.3, 1.0), (1.7, 0.0)]);
                hl = hl.lerp(v(0.94, 0.16, 0.62), k);
                fwd = tr(n.u, &[(0.0, 0.0), (0.9, -0.10), (1.06, 0.22), (1.6, 0.0)]);
            }
            Some(Act::Tread) => {
                // up goes the leg, down goes the press
                lift[0] = tr(n.u, &[(0.0, 0.0), (0.75, 0.52), (0.92, 0.56), (1.0, 0.0)]);
                b.z = tr(n.u, &[(0.0, 0.0), (0.8, -17.0), (1.0, 7.0), (1.3, 0.0)]);
                b.x = tr(n.u, &[(0.0, 2.0), (0.8, -10.0), (1.0, 17.0), (1.5, 2.0)]);
                y -= tr(n.u, &[(0.0, 0.0), (0.95, -0.05), (1.02, 0.16), (1.5, 0.0)]);
                press = tr(
                    n.u,
                    &[
                        (0.0, 0.10),
                        (0.85, 0.0),
                        (1.0, 0.46),
                        (1.3, 0.42),
                        (1.9, 0.10),
                    ],
                );
                turn_ += tr(n.u, &[(0.0, 0.0), (0.85, -160.0), (1.0, 380.0)]);
                hl = v(0.92, 0.10, 0.10);
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 13.0 * k;
                head.0 -= 20.0 * k;
                hl += v(0.15, 0.3, 0.1) * k;
            }
            _ => {}
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        self.at[1] = Some(root * at(v(0.0, 1.06 - press, -0.05), e(0.0, turn_, 0.0)));
        self.at[2] = Some(root * at(v(0.0, 0.40, 0.33), e(head.0 - b.x * 0.4, head.1, 0.0)));
        self.at[3] = cask.map(|(p, q)| root * at(p, q));
        for (i, raised) in lift.into_iter().enumerate() {
            let s = if i == 0 { 1.0 } else { -1.0 };
            let (f, h) = tread(ph + 0.5 * i as f32, 0.62, self.stride(n.speed), 0.17);
            let foot = v(s * 0.27, 0.29 + h * g + raised, 0.06 + raised * 0.7) + n.dir * (f * g);
            let (a, k) = limb(
                root * v(s * 0.23, -0.47, 0.0),
                foot,
                (0.28, 0.02),
                v(0.25 * s, 0.0, 1.0),
            );
            self.at[4 + i * 2] = Some(a);
            // the clog stays level
            self.at[5 + i * 2] = Some(at(k.origin, e(b.x * 0.2, s * 9.0, 0.0)));
        }
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let hand = root * if i == 0 { hl } else { hr };
            let (a, k) = limb(
                root * v(s * 0.60, 0.34, 0.0),
                hand,
                (0.36, 0.44),
                root.basis * v(s * 0.8, -0.3, -0.6),
            );
            self.at[8 + i * 2] = Some(a);
            self.at[9 + i * 2] = Some(k);
        }
        self.hips = root * v(0.0, -0.3, 0.0);
        self.chest = root * v(0.0, 0.1, 0.0);
        self.head = root * v(0.0, 0.6, 0.2);
        self.hand = cask.map_or(root * hl, |c| root * c.0);
        self.shocked(n, 0.1, 0.35);
    }

    // --- walks like a bird in a long coat: the head stays behind, then jerks on -----------------------------------------------------------
    fn rookwife(&mut self, n: &Now) {
        let g = n.gait;
        let ph = (self.dist * 2.0).fract();
        let jerk = sm(ph * 4.0) - ph;
        let away = n.flock == 0;
        let still = 1.0 - g;
        let mut lean = v(7.0 + g * 6.0, 0.0, g * 3.0 * (self.dist * TAU).sin());
        let mut head = (
            -4.0,
            22.0 * (n.t * 0.55 + self.seed * 6.0).sin().signum()
                * sm(((n.t * 0.55 + self.seed * 6.0).sin().abs() - 0.3) * 6.0)
                * still,
            9.0 * (n.t * 0.8).sin() * still,
        );
        let mut up = 0.03 * (self.dist * TAU * 2.0).cos().abs() * g;
        // arms: 0 folded away, 1 spread like wings, 2 thrown forward
        let mut arms = [v(0.28, -0.52, 0.30), v(-0.28, -0.52, 0.30)];
        let spread = |k: f32, y: f32, z: f32| [v(0.78 * k, y, z), v(-0.78 * k, y, z)];
        let mut swell = 1.0 + 0.02 * (n.t * 2.0).sin();
        let blend = |a: [V3; 2], b: [V3; 2], k: f32| [a[0].lerp(b[0], k), a[1].lerp(b[1], k)];
        match n.act {
            Some(Act::SendRooks) => {
                let up_ = tr(n.u, &[(0.0, 0.0), (0.75, 1.0), (1.5, 1.0), (1.9, 0.0)]);
                let go = tr(n.u, &[(0.9, 0.0), (1.03, 1.0)]);
                arms = blend(
                    arms,
                    blend(spread(0.7, 0.52, -0.25), spread(0.62, 0.10, 0.62), go),
                    up_,
                );
                lean.x = tr(
                    n.u,
                    &[
                        (0.0, 7.0),
                        (0.85, -17.0),
                        (1.03, 27.0),
                        (1.4, 22.0),
                        (1.9, 7.0),
                    ],
                );
                swell = tr(n.u, &[(0.0, 1.0), (0.85, 0.86), (1.0, 1.22), (1.3, 1.0)]);
                up += tr(n.u, &[(0.0, 0.0), (0.85, 0.12), (1.05, 0.0)]);
            }
            Some(Act::CallRooks) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.4, 1.0), (1.0, 1.0), (1.3, 0.0)]);
                arms = blend(arms, spread(1.0, 0.30, 0.0), k);
                lean.x = 7.0 - 24.0 * k;
                head.0 -= 28.0 * k;
                swell = tr(n.u, &[(0.0, 1.0), (0.95, 1.0), (1.05, 1.25), (1.4, 1.0)]);
            }
            Some(Act::Scold) => {
                // three pecks with one long finger
                let k = tr(n.u, &[(0.0, 0.0), (0.6, 1.0), (1.8, 1.0), (2.2, 0.0)]);
                let beat = if n.u > 0.95 {
                    ((n.u - 0.95) / 0.26).fract()
                } else {
                    1.0
                };
                let jab = if n.u < 1.75 {
                    1.0 - sm(beat * 1.6)
                } else {
                    0.0
                };
                arms[1] = arms[1].lerp(v(-0.20, 0.10 + 0.14 * jab, 0.62 + 0.18 * jab), k);
                arms[0] = arms[0].lerp(v(0.42, -0.42, -0.10), k);
                lean.x += k * (6.0 + 12.0 * jab);
                head.0 += 16.0 * jab * k;
                head.1 = 0.0;
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                lean.x -= 20.0 * k;
                arms = blend(arms, spread(0.8, 0.0, 0.2), k);
            }
            _ => {}
        }
        let root = at(v(0.0, up, 0.0), e(lean.x * 0.6, 0.0, lean.z));
        let wide = Basis::from_scale(v(swell, 1.0, swell));
        self.at[0] = away.then_some(root);
        self.at[1] = (!away).then(|| root * at(V3::ZERO, wide));
        let neck = v(0.0, 1.38, 0.05 + 0.09 * jerk * g + lean.x * 0.002);
        self.at[2] = Some(root * at(neck, e(head.0 - lean.x * 0.3, head.1, head.2)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let sh = v(s * 0.20, 1.26, 0.04);
            self.at[3 + i] = Some(root * along(sh, arms[i], v(0.0, 0.3, 1.0)));
        }
        // the ones that ride on her
        const SEAT: [(f32, f32, f32, f32); ROOKS] = [
            (0.30, 1.42, 0.04, 34.0),
            (-0.31, 1.40, 0.05, -40.0),
            (0.45, 1.12, 0.12, 74.0),
            (-0.46, 1.10, 0.10, -80.0),
            (0.05, 1.42, -0.27, 160.0),
            (0.52, 0.80, 0.18, 60.0),
            (-0.51, 0.78, 0.20, -58.0),
        ];
        for (i, q) in SEAT.iter().enumerate() {
            let t = n.t * 1.7 + i as f32 * 2.3 + self.seed * 8.0;
            let look = 34.0 * t.sin().signum() * sm((t.sin().abs() - 0.4) * 9.0);
            let bob = if (t * 0.37).fract() > 0.9 { 24.0 } else { 0.0 };
            let seat = if i < n.flock {
                Some(v(q.0 * swell, q.1 + 0.09, q.2))
            } else {
                None
            };
            self.at[5 + i] = seat.map(|p| root * at(p, e(bob, q.3 + look * 0.5, 0.0)));
        }
        self.hips = root * v(0.0, 0.8, 0.0);
        self.chest = root * v(0.0, 1.15, 0.0);
        self.head = root * v(0.0, 1.55, 0.1);
        self.hand = root * (v(-0.20, 1.26, 0.04) + arms[1].normalized_or_zero() * 0.8);
        self.shocked(n, 0.1, 0.4);
    }

    // --- flies; its place on the ground is only its shadow --------------------------------------------------------------------------------
    fn rook(&mut self, n: &Now) {
        let beat = n.t * 3.0 + self.seed * 7.0;
        let glide = sm(((n.t * 0.7 + self.seed * 9.0).sin() - 0.55) * 6.0);
        let mut flap = (beat * TAU).cos() * (1.0 - 0.85 * glide);
        let mut y = 1.55 + 0.10 * (n.t * 1.7 + self.seed * 5.0).sin() - 0.05 * (beat * TAU).sin();
        let mut b = v(4.0, 0.0, 10.0 * (n.t * 1.1 + self.seed * 3.0).sin());
        let mut fold = 0.0;
        match n.act {
            Some(Act::Stoop) => {
                y = tr(
                    n.u,
                    &[
                        (0.0, 1.55),
                        (0.7, 2.35),
                        (0.85, 2.30),
                        (1.0, 0.85),
                        (1.12, 0.80),
                        (1.6, 1.55),
                    ],
                );
                b.x = tr(
                    n.u,
                    &[
                        (0.0, 4.0),
                        (0.6, -38.0),
                        (0.85, 52.0),
                        (1.0, 46.0),
                        (1.15, -24.0),
                        (1.6, 4.0),
                    ],
                );
                fold = tr(n.u, &[(0.7, 0.0), (0.88, 1.0), (1.0, 0.9), (1.12, 0.0)]);
                b.z = 0.0;
            }
            Some(Act::Hit | Act::Stagger) => {
                b.z = 360.0 * sm(n.u);
                y -= 0.4 * (n.u.min(1.0) * PI).sin();
            }
            _ => {}
        }
        flap *= 1.0 - fold;
        let root = at(v(0.0, y, 0.0), e(b.x, 0.0, b.z));
        self.at[0] = Some(root);
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let m = Basis::from_scale(v(s, 1.0, 1.0));
            let up = 12.0 + 48.0 * flap;
            // the hand of the wing answers late
            let late = 40.0 * ((beat - 0.14) * TAU).cos() * (1.0 - fold) * (1.0 - 0.85 * glide);
            let w = X::new(m * e(0.0, 62.0 * fold, up), v(s * 0.05, 0.04, 0.02));
            self.at[1 + i * 2] = Some(root * w);
            let t = X::new(e(0.0, 40.0 * fold, late - up * 0.35), v(0.26, 0.0, 0.0));
            self.at[2 + i * 2] = Some(root * w * t);
        }
        for p in [
            &mut self.hips,
            &mut self.chest,
            &mut self.head,
            &mut self.hand,
        ] {
            *p = root.origin;
        }
    }

    // --- one leg, two stiff arms, all of it from the pole ---------------------------------------------------------------------------------
    fn tatterjack(&mut self, n: &Now) {
        // the numbers of JACK in beasts.py: standing among the others he must be one of them
        let still = n.posed && n.act.is_none();
        let ph = self.dist.rem_euclid(1.0);
        let g = if still { 0.0 } else { n.gait };
        let mut up = 0.42 * (ph * PI).sin() * g;
        let mut root = v(
            g * (15.0 - 30.0 * ph),
            0.0,
            g * 8.0 * (self.dist * PI).sin(),
        );
        let mut coat = v(0.0, 0.0, 2.0);
        let mut head = v(4.0, 0.0, -7.0);
        // arms: how far from hanging, how far forward, in degrees
        let mut al = (84.0, 0.0);
        let mut ar = (-88.0, 0.0);
        let mut cut = 0.0;
        if still {
            // what gives him away: now and then the pail turns a little, a sleeve twitches, and the coat stirs against the wind
            let k = (n.t * 0.21 + self.seed * 3.0).fract();
            let look = sm((k - 0.60) * 14.0) - sm((k - 0.86) * 14.0);
            head.y = 26.0 * look;
            head.z += 5.0 * look;
            al.0 -= 5.0 * (sm((k - 0.30) * 30.0) - sm((k - 0.34) * 30.0));
            coat.x = 1.5 * (n.t * 1.6).sin();
        } else {
            let loose = 15.0 * (n.t * 4.0 + self.seed).sin() * (0.4 + g);
            al = (58.0 + loose + 30.0 * g * (ph * PI).sin(), 14.0);
            ar = (-52.0 + loose * 0.6 - 24.0 * g * (ph * PI).sin(), 24.0);
            head = v(
                8.0,
                14.0 * (n.t * 1.7).sin() * (1.0 - g),
                10.0 * (n.t * 2.3 + 1.0).sin(),
            );
            root.z += (1.0 - g) * 4.0 * (n.t * 1.9).sin();
            coat.y = 8.0 * (n.t * 1.3).sin();
        }
        match n.act {
            Some(Act::Scythe) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.6, 1.0), (1.45, 1.0), (1.8, 0.0)]);
                let a = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.75, -96.0),
                        (0.93, -104.0),
                        (1.10, 104.0),
                        (1.3, 122.0),
                        (1.8, 0.0),
                    ],
                );
                coat = v(10.0 * k, a, 0.0);
                ar = (ar.0 + (-84.0 - ar.0) * k, 80.0 * k);
                al = (al.0 + (70.0 - al.0) * k, -30.0 * k);
                head.y = -a * 0.7;
                root.x += 10.0 * k;
                root.z -= 9.0 * k * (a / 104.0);
                cut = k;
            }
            Some(Act::Vault) => {
                let down = tr(n.u, &[(0.0, 0.0), (0.42, 1.0), (0.52, 0.0)]);
                let air = ((n.u - 0.5) / 0.5).clamp(0.0, 1.0);
                up = 1.7 * (air * PI).sin() - 0.10 * down;
                root = v(
                    tr(
                        n.u,
                        &[
                            (0.0, 0.0),
                            (0.42, 26.0),
                            (0.6, -30.0),
                            (0.96, 24.0),
                            (1.1, 30.0),
                            (1.5, 0.0),
                        ],
                    ),
                    0.0,
                    0.0,
                );
                let r = tr(n.u, &[(0.4, 0.0), (0.7, 1.0), (0.95, 1.0), (1.08, 0.0)]);
                al = (al.0 + (150.0 - al.0) * r, 10.0);
                ar = (ar.0 + (-150.0 - ar.0) * r, 40.0);
                cut = r;
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.15, 1.0), (1.0, 0.0)]);
                root.x -= 22.0 * k;
                coat.y += 40.0 * k * (n.u * 12.0).sin();
                head.y += 200.0 * k;
            }
            _ => {}
        }
        let r = at(v(0.0, up, 0.0), e(root.x, root.y, root.z));
        let c = r * at(v(0.0, 1.0, 0.0), e(coat.x, coat.y, coat.z));
        self.at[0] = Some(r * at(v(0.0, 1.0, 0.0), Basis::IDENTITY));
        self.at[1] = Some(c);
        self.at[2] = Some(c * at(v(0.0, 0.47, 0.02), e(head.x, head.y, head.z)));
        let arm = |s: f32, a: (f32, f32)| {
            at(
                v(s * 0.17, 0.37, 0.0),
                e(0.0, -s * a.1, 0.0) * e(0.0, 0.0, a.0),
            )
        };
        let (l, q) = (c * arm(1.0, al), c * arm(-1.0, ar));
        self.at[3] = Some(l);
        self.at[4] = Some(q);
        // at rest the old blade hangs under the sleeve, edge down; when he mows it turns into the cut
        self.at[5] = Some(q * at(v(0.0, -0.55, 0.0), e(0.0, 90.0 * cut, 0.0)));
        self.hips = c.origin;
        self.chest = c * v(0.0, 0.3, 0.0);
        self.head = c * v(0.0, 0.7, 0.0);
        self.hand = q * v(0.0, -1.3, 0.0);
        self.shocked(n, 0.0, 0.5);
    }

    // --- the plough-horse -----------------------------------------------------------------------------------------------------------------
    fn harrow(&mut self, n: &Now) {
        const HIGH: f32 = 1.75;
        const LEG: (f32, f32) = (0.86, 0.89);
        let run = sm((n.speed - 3.4) / 1.6);
        let g = n.gait;
        let ph = self.dist;
        let breath = (n.t * 1.5).sin();
        let mut y = HIGH - 0.04
            + 0.02 * breath
            + g * (0.035 * (ph * TAU * 2.0).cos() * (1.0 - run)
                + 0.24 * run * (ph * TAU + 0.6).sin().max(0.0));
        let mut b = v(
            g * (1.6 * (ph * TAU * 2.0).sin() * (1.0 - run) + 8.0 * run * (ph * TAU).sin()),
            0.0,
            g * 3.0 * (ph * TAU).sin() * (1.0 - run),
        );
        let mut fwd = 0.0;
        // neck: 0 = straight up, 90 = straight ahead. head: 0 = level
        let mut neck = 40.0 + 3.0 * breath + g * (4.0 * (ph * TAU * 2.0).sin() + 14.0 * run);
        let mut head = 36.0 + 3.0 * (n.t * 1.1).sin();
        let mut look = 10.0 * (n.t * 0.5).sin() * (1.0 - g);
        // front feet: how far up and forward they are held
        let mut fore = [(0.0f32, 0.0f32); 2];
        let mut rear = 0.0;
        let mut kneel = 0.0;
        let mut wind = 1.0;
        let mut spin = 0.0;
        let u = n.u;
        match n.act {
            Some(Act::Plough | Act::Blaze) => {
                if n.u < 1.0 {
                    // scrapes with one foot, the neck comes down, steam
                    let k = (n.u * 3.0).fract();
                    fore[0] = (0.42 * (k * PI).sin(), 0.35 * (k * TAU).cos());
                    neck = tr(n.u, &[(0.0, 40.0), (0.25, 22.0), (0.8, 82.0), (1.0, 86.0)]);
                    head = tr(n.u, &[(0.0, 36.0), (0.25, 20.0), (0.8, 62.0)]);
                    fwd = tr(n.u, &[(0.0, 0.0), (1.0, -0.40)]);
                    y -= tr(n.u, &[(0.0, 0.0), (1.0, 0.16)]);
                } else {
                    neck = 80.0;
                    head = 58.0;
                }
            }
            Some(Act::Rear) => {
                rear = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.55, 0.92),
                        (0.82, 1.0),
                        (0.9, 0.96),
                        (1.0, 0.0),
                    ],
                );
                neck = tr(
                    n.u,
                    &[
                        (0.0, 40.0),
                        (0.5, 4.0),
                        (0.88, 12.0),
                        (1.0, 74.0),
                        (1.25, 66.0),
                        (1.9, 40.0),
                    ],
                );
                head = tr(n.u, &[(0.0, 36.0), (0.5, 10.0), (0.88, 46.0), (1.05, 40.0)]);
                b.x += tr(n.u, &[(0.97, 0.0), (1.03, 9.0), (1.4, 0.0)]);
                y -= tr(n.u, &[(0.97, 0.0), (1.03, 0.22), (1.6, 0.0)]);
                for (i, f) in fore.iter_mut().enumerate() {
                    let beat = (n.t * 9.0 + i as f32 * 2.4).sin();
                    *f = (rear * (0.25 + 0.22 * beat), rear * (0.35 + 0.25 * beat));
                }
            }
            Some(Act::HarrowSwing) => {
                spin = swing(u) - 16.0 * tr(u, &[(0.0, 0.0), (0.9, 1.0), (1.3, 1.0), (1.7, 0.0)]);
                b.z = tr(
                    u,
                    &[
                        (0.0, 0.0),
                        (0.9, 7.0),
                        (1.15, -13.0),
                        (1.5, -8.0),
                        (2.0, 0.0),
                    ],
                );
                neck = tr(u, &[(0.0, 40.0), (0.9, 24.0), (1.15, 64.0), (2.0, 40.0)]);
                look = tr(u, &[(0.0, 0.0), (0.9, 30.0), (1.2, 40.0), (1.8, 0.0)]);
                y += tr(
                    u,
                    &[
                        (0.0, 0.0),
                        (0.9, -0.16),
                        (1.12, 0.10),
                        (1.4, 0.06),
                        (1.55, -0.12),
                        (2.0, 0.0),
                    ],
                );
                if (1.0..1.5).contains(&u) {
                    fore[usize::from((u * 12.0) as i32 % 2 == 0)] = (0.45, 0.2);
                }
            }
            Some(Act::Chaff | Act::Gather) => {
                // shakes himself until straw flies; the voice goes up
                let k = tr(n.u, &[(0.0, 0.0), (0.3, 1.0), (1.2, 1.0), (1.7, 0.0)]);
                b.z = 5.0 * k * (n.t * 31.0).sin();
                neck = 40.0 - 26.0 * k;
                head = 36.0 - 50.0 * k;
                look = 16.0 * k * (n.t * 26.0).sin();
                wind = 1.0 + 2.0 * k;
            }
            Some(Act::Kindle) => {
                // sinks down, lies nearly still, then the fire finds air
                kneel = tr(n.u, &[(0.0, 0.0), (0.6, 1.0), (0.95, 1.0), (1.3, 0.0)]);
                rear = tr(n.u, &[(1.0, 0.0), (1.5, 0.9), (2.1, 0.95), (2.35, 0.0)]);
                neck = tr(
                    n.u,
                    &[
                        (0.0, 40.0),
                        (0.6, 96.0),
                        (1.0, 96.0),
                        (1.4, 2.0),
                        (2.1, 6.0),
                        (2.4, 70.0),
                        (2.8, 40.0),
                    ],
                );
                head = tr(
                    n.u,
                    &[
                        (0.0, 36.0),
                        (0.6, 50.0),
                        (1.4, -16.0),
                        (2.1, 10.0),
                        (2.6, 36.0),
                    ],
                );
                b.z = 4.0 * (n.t * 40.0).sin() * tr(n.u, &[(0.5, 0.0), (0.95, 1.0), (1.4, 0.0)]);
                for (i, f) in fore.iter_mut().enumerate() {
                    *f = (
                        rear * (0.3 + 0.2 * (n.t * 8.0 + i as f32 * 2.0).sin()),
                        rear * 0.4,
                    );
                }
            }
            Some(Act::Stumble) => {
                // over his own furrow: down on the knees, up again
                kneel = tr(n.u, &[(0.0, 0.0), (0.22, 1.0), (2.3, 0.92), (3.0, 0.0)]);
                neck = tr(
                    n.u,
                    &[
                        (0.0, 80.0),
                        (0.2, 104.0),
                        (0.5, 88.0),
                        (2.3, 84.0),
                        (3.0, 40.0),
                    ],
                );
                head = 40.0 + 7.0 * (n.t * 2.6).sin();
                look = 16.0 * (n.t * 1.9).sin();
                b.z = tr(n.u, &[(0.0, 0.0), (0.2, -10.0), (0.6, 5.0), (3.0, 0.0)]);
            }
            Some(Act::HarrowFall) => {
                kneel = tr(n.u, &[(0.0, 0.0), (0.5, 0.8), (0.9, 0.55), (1.5, 1.0)]);
                neck = tr(n.u, &[(0.0, 40.0), (0.5, 80.0), (0.95, 10.0), (1.7, 112.0)]);
                head = tr(n.u, &[(0.0, 36.0), (0.95, -20.0), (1.7, 40.0)]);
                b.z = tr(n.u, &[(0.0, 0.0), (0.5, -7.0), (1.0, 9.0), (1.9, 26.0)]);
                y -= 0.45 * sm((n.u - 1.2) / 0.7);
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                neck -= 16.0 * k;
                look += 20.0 * k;
            }
            _ => {}
        }
        y -= 0.62 * kneel;
        let mut root = at(v(0.0, y, fwd), e(b.x + 13.0 * kneel, b.y, b.z));
        if rear > 0.0 {
            // up about the hind feet
            let p = v(0.0, 1.35, -0.85);
            let q = e(-52.0 * rear, 0.0, 0.0);
            root = at(p - q * p + v(0.0, 0.10 * rear, 0.0), q) * root;
        }
        self.at[0] = Some(root);
        let nb = e(neck, look * 0.5, 0.0);
        let nx = root * at(v(0.0, 0.40, 0.86), nb);
        self.at[1] = Some(nx);
        self.at[2] = Some(
            nx * at(
                v(0.0, 1.08, 0.08),
                e(head - neck, 0.0, 0.0) * e(0.0, look * 0.6, look * 0.3),
            ),
        );
        self.at[3] = Some(root * at(v(0.0, 0.20, 1.02), e(12.0 + neck * 0.2, 0.0, 0.0)));
        let sway = (16.0 * (n.t * 2.3).sin() + 24.0 * (n.t * 5.0).sin().powi(3)) * wind;
        self.at[4] = Some(
            root * at(
                v(0.0, 0.52, -1.24),
                e(18.0 + 40.0 * run + 30.0 * rear, 0.0, sway * 0.6),
            ),
        );
        let plod = [0.25, 0.75, 0.0, 0.5];
        let leap = [0.46, 0.60, 0.0, 0.14];
        for i in 0..4 {
            let (s, front) = (if i % 2 == 0 { 1.0 } else { -1.0 }, i < 2);
            let hip = v(
                s * 0.38,
                if front { -0.18 } else { -0.10 },
                if front { 0.76 } else { -0.86 },
            );
            let p = if run > 0.5 { leap[i] } else { plod[i] };
            let (f, h) = tread(
                ph + p,
                0.66 - 0.30 * run,
                self.stride(n.speed),
                0.34 + 0.32 * run,
            );
            let mut foot = v(s * 0.42, h * g, hip.z) + n.dir * (f * g);
            if front {
                foot += v(0.0, fore[i].0, fore[i].1);
                if rear > 0.0 {
                    let held =
                        root * (hip + v(s * 0.05, -0.75 + fore[i].0 * 0.8, 0.62 + fore[i].1 * 0.5));
                    foot = foot.lerp(held, sm(rear * 1.6));
                }
                if kneel > 0.0 {
                    foot = foot.lerp(v(s * 0.50, 0.10, -0.10), kneel);
                }
            }
            // fore legs break forwards at the knee, hind legs backwards at the hock
            let joint = v(0.05 * s, 0.0, if front { 1.0 } else { -1.0 });
            let (a, c) = limb(root * hip, foot, LEG, joint);
            self.at[6 + i * 2] = Some(a);
            self.at[7 + i * 2] = Some(c);
        }
        self.hips = root * v(0.0, 0.0, -0.5);
        self.chest = root * v(0.0, 0.1, 0.4);
        self.head = nx * v(0.0, 1.1, 0.4);
        self.hand = root * v(0.0, -1.2, 0.8);
        if spin != 0.0 {
            self.whole(at(V3::ZERO, e(0.0, spin, 0.0)));
        }
        self.shocked(n, 1.0, 0.12);
        self.at[5] = None;
        for i in 0..LINKS * 2 {
            self.at[14 + i] = None;
        }
    }
    /// The harrow and its chains live in the world; `inv` brings them into the figure's space.
    pub fn hitch(&mut self, inv: X) {
        let (Some((p, yaw)), Some(body)) = (self.drag, self.at.first().copied().flatten()) else {
            return;
        };
        if self.kind != Kind::OldHarrow {
            return;
        }
        let h = inv * X::new(Basis::from_axis_angle(V3::UP, yaw), p);
        // front beam towards him
        let h = h * at(v(0.0, 0.0, 0.62), Basis::IDENTITY);
        self.at[5] = Some(h);
        for c in 0..2 {
            let s = if c == 0 { 1.0 } else { -1.0 };
            let a = body * v(s * 0.50, -0.05, -0.95);
            let b = h * v(s * 0.80, 0.26, 0.14);
            let sag = (2.2 - (b - a).length()).clamp(0.05, 0.9) * 0.5;
            let q = |k: f32| a.lerp(b, k) - v(0.0, sag * 4.0 * k * (1.0 - k), 0.0);
            for i in 0..LINKS {
                let (k0, k1) = (i as f32 / LINKS as f32, (i + 1) as f32 / LINKS as f32);
                let (p0, p1) = (q(k0), q(k1));
                let mut x = along(
                    p0,
                    p1 - p0,
                    if i % 2 == 0 {
                        v(0.0, 1.0, 0.2)
                    } else {
                        v(1.0, 0.0, 0.2)
                    },
                );
                x.basis = x.basis * Basis::from_scale(v(1.5, (p1 - p0).length() / 0.15, 1.5));
                self.at[14 + c * LINKS + i] = Some(x);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 48] = [
        Kind::Children,
        Kind::SaltSaint,
        Kind::Oarsman,
        Kind::Buoyman,
        Kind::Wrackman,
        Kind::Harbourmaster,
        Kind::EelFather,
        Kind::NineRooks,
        Kind::Reeve,
        Kind::MotherRook,
        Kind::NestRoot,
        Kind::RookwifeOld,
        Kind::Drover,
        Kind::StrawBeast,
        Kind::RibbonCow,
        Kind::Weathercock,
        Kind::Windfall,
        Kind::Toper,
        Kind::ToperHome,
        Kind::NoviceFree(0),
        Kind::NoviceFree(6),
        Kind::Novice,
        Kind::Delver,
        Kind::OpenGrave,
        Kind::Scrivener,
        Kind::Thurifer,
        Kind::Chorister,
        Kind::TheHeap,
        Kind::Choirmaster,
        Kind::Candle,
        Kind::Penny,
        Kind::Scarecrow,
        Kind::Dog,
        Kind::Cockler,
        Kind::Creelman,
        Kind::Creel,
        Kind::Netmender,
        Kind::GreyAngler,
        Kind::Strandling,
        Kind::Tidewife,
        Kind::Stookling,
        Kind::HurdleRam,
        Kind::Gleaner,
        Kind::Pressman,
        Kind::Rookwife,
        Kind::Rook,
        Kind::Tatterjack,
        Kind::OldHarrow,
    ];
    fn now(act: Option<Act>, u: f32) -> Now {
        Now {
            act,
            u,
            t: 0.7 + u,
            gait: 0.0,
            speed: 0.0,
            dir: V3::new(0.0, 0.0, 1.0),
            shock: V3::ZERO,
            posed: false,
            wet: 0.0,
            pull: None,
            flock: ROOKS,
            swing: None,
            arms: 4,
            scales: 3,
            lift: 0.5,
            falls: true,
        }
    }

    #[test]
    fn every_part_has_a_mesh_and_a_finite_place() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/mesh");
        for k in ALL {
            let mut b = Beast::new(k, 0.3).unwrap();
            for p in &b.parts {
                assert!(
                    std::path::Path::new(&format!("{dir}/{p}.kmsh")).exists(),
                    "{p}"
                );
            }
            for act in Act::BEASTS
                .iter()
                .map(|a| Some(*a))
                .chain([None, Some(Act::Hit)])
            {
                for i in 0..40 {
                    b.walk(0.08, i as f32 * 0.2, 0.0);
                    b.pull(V3::new(i as f32 * 0.1, 0.0, 0.0), 1.0, act, i as f32 * 0.08);
                    let mut n = now(act, i as f32 * 0.08);
                    n.gait = (i % 3) as f32 * 0.5;
                    n.wet = (i % 4) as f32 * 0.2;
                    n.pull = (i % 5 > 0).then(|| V3::new(i as f32 - 20.0, 0.0, 2.0));
                    n.speed = i as f32 * 0.2;
                    b.pose(&n);
                    b.hitch(X::IDENTITY);
                    for x in b.at.iter().flatten() {
                        assert!(x.is_finite(), "{k:?} {act:?} {i}");
                    }
                    assert!(b.head.is_finite() && b.head.length() < 9.0, "{k:?} {act:?}");
                }
            }
        }
    }

    #[test]
    fn a_limb_reaches_its_foot() {
        let (a, b) = limb(
            v(0.0, 1.4, 0.0),
            v(0.2, 0.0, 0.3),
            (0.86, 0.89),
            v(0.0, 0.0, 1.0),
        );
        assert!((a * v(0.0, -0.86, 0.0)).distance_to(b.origin) < 1e-3);
        assert!((b * v(0.0, -0.89, 0.0)).distance_to(v(0.2, 0.0, 0.3)) < 1e-2);
    }

    #[test]
    fn a_standing_foot_does_not_slide() {
        // while the foot stands, it goes back exactly as fast as the body goes on
        let (s, d) = (2.3, 0.66);
        let (a, b) = (tread(0.1, d, s, 0.3), tread(0.3, d, s, 0.3));
        assert!((a.0 - b.0 - 0.2 * s).abs() < 1e-4 && a.1 == 0.0 && b.1 == 0.0);
    }

    #[test]
    fn tatterjack_stands_like_the_prop() {
        let mut b = Beast::new(Kind::Tatterjack, 0.0).unwrap();
        let mut n = now(None, 0.0);
        n.posed = true;
        n.t = 0.0;
        b.pose(&n);
        let arm = b.at[3].unwrap();
        assert!(arm.origin.distance_to(v(0.17, 1.38, 0.0)) < 0.03);
        assert!(b.at[2].unwrap().origin.distance_to(v(0.0, 1.47, 0.02)) < 0.03);
    }
}
