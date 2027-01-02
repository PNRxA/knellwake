//! Scripted, seeded, fixed-step scenes for looking at the view without the game: `gallery`, `crowd`, `boss`, `tour`, `hud`.
//! They are the scenes in `godot/scenes/` and are rendered by `scripts/render.sh`. The little choreography in here is a stand-in, not a simulation.

use std::collections::HashMap;

use godot::classes::{DirAccess, INode, Node, Os};
use godot::prelude::*;

use super::fx::{Poured, Rng};
use super::hud::{Hud, Slot, Tip};
use super::moves;
use super::*;

/// One actor of the stand-in choreography.
struct Mob {
    id: Id,
    kind: Kind,
    p: V3,
    yaw: f32,
    v: V3,
    hp: f32,
    /// seconds until the running action is over, and until its blow lands
    busy: f32,
    lands: f32,
    wait: f32,
    act: Option<Act>,
}

fn reach(k: Kind) -> f32 {
    match k {
        Kind::Penitent => 1.9,
        Kind::Candler => 6.0,
        Kind::Wheelbearer => 3.0,
        Kind::Gleaner => 4.6,
        Kind::Pressman | Kind::Rookwife => 5.0,
        Kind::HurdleRam => 5.5,
        Kind::Rook => 2.2,
        Kind::Tatterjack => 1.7,
        _ => 1.35,
    }
}
fn pace(k: Kind) -> f32 {
    match k {
        Kind::Gaunt => 3.3,
        Kind::Mourner => 1.7,
        Kind::Penitent => 1.5,
        Kind::Pallbearer => 1.35,
        Kind::Candler => 1.2,
        Kind::Stookling | Kind::Rook => 3.0,
        _ => 1.6,
    }
}
fn health(k: Kind) -> f32 {
    match k {
        Kind::Gaunt | Kind::Stookling | Kind::Rook => 1.0,
        Kind::Mourner | Kind::Candler => 2.0,
        Kind::Wheelbearer => 1e9,
        _ => 4.0,
    }
}
fn flat(v: V3) -> V3 {
    V3::new(v.x, 0.0, v.z).normalized_or_zero()
}
fn yaw_of(v: V3) -> f32 {
    v.x.atan2(v.z)
}

/// What the scripted warden does next.
#[derive(Clone, Copy, Debug)]
enum Do {
    Go(f32, f32),
    Light,
    Light2,
    Heavy,
    Leap,
    Dash(f32, f32),
    Roll(f32, f32),
    Shoot(f32, f32),
    Nova,
    Pour,
    Feast,
}

struct Shot {
    id: u32,
    p: V3,
    d: V3,
    v: f32,
    left: f32,
    hostile: bool,
}

struct Play {
    rng: Rng,
    hero: Mob,
    mobs: Vec<Mob>,
    script: Vec<(f32, Do)>,
    goal: Option<V3>,
    glide: Option<(V3, V3, f32, f32)>,
    late: Vec<(f32, Late)>,
    shots: Vec<Shot>,
    calm: bool,
    kills: u32,
    numbers: Vec<(V3, String, u8)>,
    next_shot: u32,
    centre: V3,
    /// the boss, who is not one of the crowd
    giant: Option<V3>,
}
enum Late {
    Strike {
        reach: f32,
        half: f32,
        power: f32,
    },
    Loose(V3),
    NovaGoes(V3, f32),
    PourGoes(bool),
    /// A friend pours there, and both are one.
    Joins(V3, V3),
    Loot(V3, u8),
    Spill(V3),
}

impl Play {
    fn new(view: &mut View, at: V3, script: Vec<(f32, Do)>) -> Self {
        let id = view.spawn(Kind::Warden(Outfit::knight(0)), at, 1.2);
        view.follow(id);
        Self {
            rng: Rng::new(7),
            hero: Mob {
                id,
                kind: Kind::Warden(Outfit::knight(0)),
                p: at,
                yaw: 1.2,
                v: V3::ZERO,
                hp: 1e9,
                busy: 0.0,
                lands: 0.0,
                wait: 0.0,
                act: None,
            },
            mobs: vec![],
            script,
            goal: None,
            glide: None,
            late: vec![],
            shots: vec![],
            calm: false,
            kills: 0,
            numbers: vec![],
            next_shot: 1,
            centre: at,
            giant: None,
        }
    }
    fn add(&mut self, view: &mut View, kind: Kind, p: V3) {
        let yaw = yaw_of(self.hero.p - p);
        let id = view.spawn(kind, p, yaw);
        let wait = self.rng.range(0.2, 2.6);
        self.mobs.push(Mob {
            id,
            kind,
            p,
            yaw,
            v: V3::ZERO,
            hp: health(kind),
            busy: 0.0,
            lands: 0.0,
            wait,
            act: None,
        });
    }
    fn nearest(&self, max: f32) -> Option<V3> {
        self.mobs
            .iter()
            .filter(|m| m.hp > 0.0)
            .map(|m| m.p)
            .chain(self.giant)
            .filter(|p| p.distance_to(self.hero.p) < max)
            .min_by(|a, b| {
                a.distance_to(self.hero.p)
                    .total_cmp(&b.distance_to(self.hero.p))
            })
    }

    fn command(&mut self, view: &mut View, t: f32, d: Do) {
        let me = self.hero.id;
        let here = self.hero.p;
        let face = |s: &mut Self, max: f32| {
            if let Some(p) = s.nearest(max) {
                s.hero.yaw = yaw_of(p - s.hero.p);
            }
            V3::new(s.hero.yaw.sin(), 0.0, s.hero.yaw.cos())
        };
        let mut act = |s: &mut Self, a: Act, rate: f32| {
            let c = view.act(me, a, rate);
            s.hero.busy = moves::get(a).len / rate;
            s.goal = None;
            c
        };
        match d {
            Do::Go(x, z) => self.goal = Some(self.centre + V3::new(x, 0.0, z)),
            Do::Light | Do::Light2 | Do::Heavy => {
                let f = face(self, 4.0);
                let (a, r, h, p, step) = match d {
                    Do::Light => (Act::LightA, 2.3, 1.2, 1.0, 0.7),
                    Do::Light2 => (Act::LightB, 2.3, 1.2, 1.0, 0.7),
                    _ => (Act::Heavy, 2.7, 1.0, 2.0, 1.0),
                };
                let c = act(self, a, 1.0);
                self.glide = Some((here, here + f * step, 0.0, c));
                self.late.push((
                    t + c,
                    Late::Strike {
                        reach: r,
                        half: h,
                        power: p,
                    },
                ));
            }
            Do::Leap => {
                let f = face(self, 7.0);
                let to = self.nearest(7.0).unwrap_or(here + f * 3.0)
                    - f * if self.giant.is_some() { 1.9 } else { 1.3 };
                let c = act(self, Act::Leap, 1.0);
                self.glide = Some((here, to, -0.19, c - 0.19));
                self.late.push((
                    t + c,
                    Late::Strike {
                        reach: 2.9,
                        half: 3.2,
                        power: 3.0,
                    },
                ));
            }
            Do::Dash(x, z) | Do::Roll(x, z) => {
                let to = V3::new(x, 0.0, z);
                let dash = matches!(d, Do::Dash(..));
                self.hero.yaw = if dash { yaw_of(-to) } else { yaw_of(to) };
                act(self, if dash { Act::Dash } else { Act::Roll }, 1.0);
                self.glide = Some((here, here + to, 0.0, 0.45));
            }
            Do::Shoot(x, z) => {
                let aim = self.nearest(9.0).map_or(V3::new(x, 0.0, z), |p| p - here);
                self.hero.yaw = yaw_of(aim);
                let c = act(self, Act::Shoot, 1.0);
                view.charge(me, c);
                self.late.push((t + c, Late::Loose(flat(aim))));
            }
            Do::Nova => {
                let c = act(self, Act::Nova, 1.0);
                view.fx.nova(here, 5.0, c);
                self.late.push((t + c, Late::NovaGoes(here, 5.0)));
            }
            Do::Pour | Do::Feast => {
                let c = act(self, Act::Pour, 1.0);
                self.late
                    .push((t + c, Late::PourGoes(matches!(d, Do::Feast))));
            }
        }
    }

    /// Whoever a wave reaches is thrown off balance.
    fn sways(&mut self, view: &mut View, from: V3, r: f32) {
        for m in &mut self.mobs {
            let d = m.p - from;
            if d.length() < r && m.hp > 0.0 && m.kind != Kind::Wheelbearer && m.busy < 0.8 {
                view.act(m.id, Act::Stagger, 0.8);
                (m.busy, m.lands, m.act) = (1.1, 0.0, None);
                m.v += flat(d) * 4.5;
            }
        }
    }

    fn hurt(&mut self, view: &mut View, i: usize, dir: V3, power: f32, spell: bool, mine: bool) {
        let m = &mut self.mobs[i];
        if m.hp <= 0.0 {
            return;
        }
        let shielded = m.kind == Kind::Pallbearer
            && !spell
            && dir.dot(V3::new(m.yaw.sin(), 0.0, m.yaw.cos())) < -0.5
            && power < 2.0;
        if shielded {
            view.clang(m.id, dir);
            m.v += dir * 1.5;
            return;
        }
        m.hp -= power;
        view.hit(m.id, dir, if spell { 1.0 } else { power }, mine);
        let n = (power * self.rng.range(38.0, 52.0)) as i32;
        self.numbers.push((
            m.p + V3::new(0.0, 1.9, 0.0),
            n.to_string(),
            u8::from(power >= 2.0),
        ));
        if m.kind == Kind::Wheelbearer {
            return;
        }
        if m.hp <= 0.0 {
            let how = if spell {
                if self.rng.unit() < 0.5 {
                    Death::Dissolve
                } else {
                    Death::Burst
                }
            } else if power >= 2.0 {
                if self.rng.unit() < 0.4 {
                    Death::Burst
                } else {
                    Death::Thrown
                }
            } else if self.rng.unit() < 0.6 {
                Death::Thrown
            } else {
                Death::Fold
            };
            view.kill(m.id, how, dir, power);
            self.kills += 1;
            if self.kills % 6 == 3 {
                let tier = (self.kills / 6 % 3) as u8;
                let p = m.p;
                self.late.push((-1.0, Late::Loot(p, tier)));
            }
        } else {
            view.act(m.id, if power > 1.5 { Act::Stagger } else { Act::Hit }, 1.0);
            m.busy = 0.5;
            m.lands = 0.0;
            m.act = None;
            m.v += dir * (2.0 + power);
        }
    }

    fn step(&mut self, view: &mut View, t: f32, dt: f32) {
        while self.script.first().is_some_and(|c| c.0 <= t) {
            let c = self.script.remove(0);
            self.command(view, t, c.1);
        }
        let due: Vec<Late> = {
            let (a, b) = std::mem::take(&mut self.late)
                .into_iter()
                .partition(|l| l.0 <= t);
            self.late = b;
            let a: Vec<(f32, Late)> = a;
            a.into_iter().map(|l| l.1).collect()
        };
        for l in due {
            let here = self.hero.p;
            let fwd = V3::new(self.hero.yaw.sin(), 0.0, self.hero.yaw.cos());
            match l {
                Late::Strike { reach, half, power } => {
                    for i in 0..self.mobs.len() {
                        let d = self.mobs[i].p - here;
                        let big = if self.mobs[i].kind == Kind::Wheelbearer {
                            0.9
                        } else {
                            0.0
                        };
                        if d.length() < reach + big && fwd.angle_to(d) < half {
                            self.hurt(view, i, flat(d + fwd * 0.4), power, false, true);
                        }
                    }
                    if power >= 2.0 {
                        view.shake(0.25);
                    }
                }
                Late::Loose(d) => {
                    let p = view.muzzle(self.hero.id) + d * 0.3;
                    let id = 1000 + self.next_shot;
                    self.next_shot += 1;
                    self.shots.push(Shot {
                        id,
                        p: V3::new(p.x, 1.1, p.z),
                        d,
                        v: 13.0,
                        left: 0.9,
                        hostile: false,
                    });
                    view.shake(0.12);
                }
                Late::NovaGoes(p, r) => {
                    for i in 0..self.mobs.len() {
                        let d = self.mobs[i].p - p;
                        if d.length() < r {
                            self.hurt(view, i, flat(d), 3.0, true, false);
                        }
                    }
                }
                Late::PourGoes(feast) => {
                    // (As in the game: one is always a little later than the other, and there are two waves.)
                    view.fx.pour(here, 5.0, Poured::Own);
                    if feast {
                        let there = here + V3::new(5.0, 0.0, -1.0);
                        self.late.push((t + 0.2, Late::Joins(here, there)));
                    }
                    self.sways(view, here, 5.0);
                }
                Late::Joins(a, b) => {
                    view.fx.pour(b, 5.0, Poured::Friend);
                    view.fx.feast(a, b, 7.5);
                    self.sways(view, (a + b) * 0.5, 10.0);
                }
                Late::Spill(p) => {
                    view.fx.slick(p, 2.4, 7.0);
                }
                Late::Loot(p, tier) => {
                    view.fx.loot(p, tier);
                }
            }
        }
        // hero
        let h = &mut self.hero;
        h.busy -= dt;
        if let Some((a, b, u, dur)) = &mut self.glide {
            *u += dt;
            let k = (*u / *dur).clamp(0.0, 1.0);
            h.p = a.lerp(*b, 1.0 - (1.0 - k) * (1.0 - k));
            if k >= 1.0 {
                self.glide = None;
            }
        } else if let Some(g) = self.goal.filter(|_| h.busy <= 0.0) {
            let d = g - h.p;
            if d.length() < 0.12 {
                self.goal = None;
                h.v = V3::ZERO;
            } else {
                h.v = h.v.move_toward(flat(d) * 5.4, dt * 40.0);
                h.p += h.v * dt;
                let want = yaw_of(d);
                let off = (want - h.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                h.yaw += off * (1.0 - (-16.0 * dt).exp());
            }
        }
        view.place(h.id, h.p, h.yaw);
        let hero = (h.p, h.busy > 0.0);
        // the crowd
        let all: Vec<(V3, f32)> = self
            .mobs
            .iter()
            .map(|m| (m.p, if m.hp > 0.0 { 1.0 } else { 0.0 }))
            .collect();
        let mut order: Vec<usize> = (0..all.len()).filter(|i| all[*i].1 > 0.0).collect();
        order.sort_by(|a, b| {
            all[*a]
                .0
                .distance_to(hero.0)
                .total_cmp(&all[*b].0.distance_to(hero.0))
        });
        let mut ranks = vec![0usize; all.len()];
        for (r, i) in order.into_iter().enumerate() {
            ranks[i] = r;
        }
        let mut busy = self.mobs.iter().filter(|m| m.act.is_some()).count();
        for (i, m) in self.mobs.iter_mut().enumerate() {
            if m.hp <= 0.0 {
                continue;
            }
            m.busy -= dt;
            m.wait -= dt;
            m.p += m.v * dt * if m.busy > 0.0 { 1.0 } else { 0.0 };
            let to = hero.0 - m.p;
            let dist = to.length();
            if m.busy > 0.0 {
                let drag = if m.kind == Kind::HurdleRam && m.busy > 0.2 {
                    0.4
                } else {
                    6.0
                };
                m.v *= (-drag * dt).exp();
                if m.lands > 0.0 {
                    m.lands -= dt;
                    if m.lands <= 0.0 && m.kind == Kind::HurdleRam {
                        m.v = V3::new(m.yaw.sin(), 0.0, m.yaw.cos()) * 9.0;
                    }
                    if m.lands <= 0.0 && m.kind == Kind::Pressman {
                        let to = m.p + flat(to) * dist.min(5.5);
                        view.fx
                            .lob("pm_cask", m.p + V3::new(0.0, 2.0, 0.0), to, 0.7);
                        self.late.push((t + 0.7, Late::Spill(to)));
                    }
                    if m.lands <= 0.0 && m.kind == Kind::Candler {
                        let p = view.muzzle(m.id);
                        let id = 1000 + self.next_shot;
                        self.next_shot += 1;
                        self.shots.push(Shot {
                            id,
                            p: V3::new(p.x, 1.1, p.z),
                            d: flat(to),
                            v: 6.0,
                            left: 1.6,
                            hostile: true,
                        });
                    }
                }
            } else {
                m.act = None;
                let mut want = V3::ZERO;
                let r = reach(m.kind) + 0.7 * (-flat(to).z).max(0.0);
                if dist > r * 0.95 {
                    want = flat(to) * pace(m.kind);
                }
                // a few press in, the others circle in a wider ring, as attack tokens in the simulation make them
                let rank = ranks[i];
                let far = matches!(
                    m.kind,
                    Kind::Candler
                        | Kind::Gleaner
                        | Kind::Pressman
                        | Kind::Rookwife
                        | Kind::HurdleRam
                );
                if rank >= 5 && !far {
                    let ring = 2.9 + 0.36 * (rank as f32 - 5.0).sqrt();
                    let round = V3::new(to.z, 0.0, -to.x).normalized_or_zero()
                        * if i % 2 == 0 { 0.8 } else { -0.8 };
                    if dist < ring {
                        want = flat(to) * -1.4 + round;
                    } else if dist < ring + 0.5 {
                        want = round;
                    }
                } else if dist < r * 0.75 {
                    want = flat(to) * -0.8;
                }
                for (k, (p, w)) in all.iter().enumerate() {
                    let d = m.p - *p;
                    let q = d.length();
                    if k != i && q < 1.25 && q > 0.001 {
                        want += d / q * ((1.25 - q) * 7.0 * w);
                    }
                }
                m.v = m.v.lerp(want, 1.0 - (-7.0 * dt).exp());
                m.p += m.v * dt;
                // more room below him than beside him: whoever stands there covers him
                let south = (-flat(to).z).max(0.0);
                let room = 1.0 + 0.75 * south;
                if dist < room {
                    m.p -= flat(to) * ((room - dist) * (8.0 * dt).min(1.0));
                }
                let y = yaw_of(to);
                let off = (y - m.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                m.yaw += off * (1.0 - (-7.0 * dt).exp());
                if !self.calm && dist < r + 0.25 && m.wait <= 0.0 && busy < 4 {
                    let a = match m.kind {
                        Kind::Gaunt => Act::Claw,
                        Kind::Mourner => Act::Reap,
                        Kind::Penitent => Act::Thrust,
                        Kind::Pallbearer => Act::Bash,
                        Kind::Candler => Act::Fling,
                        Kind::Stookling if i % 3 == 0 => Act::Hop,
                        Kind::Stookling => Act::Peck,
                        Kind::HurdleRam => Act::Charge,
                        Kind::Gleaner => Act::RakeIn,
                        Kind::Pressman => Act::Lob,
                        Kind::Rookwife => Act::Scold,
                        Kind::Rook => Act::Stoop,
                        Kind::Tatterjack => Act::Scythe,
                        _ => continue,
                    };
                    m.lands = view.act(m.id, a, 1.0);
                    m.busy = moves::get(a).len;
                    m.act = Some(a);
                    m.wait = 1.5 + 0.13 * i as f32 % 2.0;
                    m.v = flat(to) * 0.6;
                    busy += 1;
                    let at = m.p + flat(to) * 0.2;
                    match m.kind {
                        Kind::Penitent => {
                            view.warn(Shape::Lane(0.45, 2.7), at, y, m.lands);
                        }
                        Kind::HurdleRam => {
                            view.warn(Shape::Lane(0.7, 9.0), at, y, m.lands);
                        }
                        Kind::Gleaner => {
                            view.warn(Shape::Lane(0.55, 6.6), at, y, m.lands);
                        }
                        Kind::Pressman => {
                            let p = m.p + flat(to) * dist.min(5.5);
                            view.warn(Shape::Circle(1.6), p, 0.0, m.lands + 0.7);
                        }
                        Kind::Tatterjack => {
                            view.warn(Shape::Cone(2.3, 1.7), m.p, y, m.lands);
                        }
                        Kind::Pallbearer => {
                            view.warn(Shape::Cone(1.9, 0.6), at, y, m.lands);
                        }
                        Kind::Candler => {
                            view.warn(Shape::Circle(0.9), hero.0, 0.0, m.lands + 0.5);
                        }
                        _ => {}
                    }
                }
            }
            view.place(m.id, m.p, m.yaw);
        }
        // shots
        let mut hits = Vec::new();
        for s in &mut self.shots {
            s.p += s.d * s.v * dt;
            s.left -= dt;
            if !s.hostile {
                let hit = self.mobs.iter().position(|m| {
                    m.hp > 0.0 && V3::new(m.p.x - s.p.x, 0.0, m.p.z - s.p.z).length() < 0.6
                });
                if let Some(i) = hit {
                    hits.push((i, s.d));
                    s.left = -1.0;
                }
            }
            if s.left > 0.0 {
                view.fx.bolt(s.id, s.p, s.d, s.hostile);
            } else {
                view.fx.bolt_end(s.id, true);
            }
        }
        self.shots.retain(|s| s.left > 0.0);
        for (i, d) in hits {
            self.hurt(view, i, d, 2.5, true, false);
        }
    }
}

struct Boss {
    id: Id,
    p: V3,
    yaw: f32,
    script: Vec<(f32, BossDo)>,
    walk: Option<V3>,
    wheel: Option<(V3, f32, f32, f32)>,
    slide: Option<(V3, V3, f32, f32)>,
    lit: bool,
}
#[derive(Clone, Copy)]
enum BossDo {
    Act(Act, f32, f32),
    Walk(f32, f32),
    Card,
    Strike,
    Die,
    FinisherCam,
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct KnellDemo {
    /// gallery, crowd, boss, tour, hud
    #[export]
    show: GString,
    view: Option<View>,
    hud: Option<Hud>,
    play: Option<Play>,
    boss: Option<Boss>,
    stage: Option<super::demo_harvest::Stage>,
    args: HashMap<String, String>,
    t: f32,
    frame: i64,
    fps: f32,
    saves: Vec<(i64, String)>,
    out: String,
    last: i64,
    after: Option<String>,
    card: f32,
    base: Base<Node>,
}

#[godot_api]
impl INode for KnellDemo {
    fn ready(&mut self) {
        for a in Os::singleton().get_cmdline_user_args().as_slice() {
            let a = a.to_string();
            let a = a.trim_start_matches("--").to_string();
            let (k, v) = a.split_once('=').map_or((a.clone(), "1".into()), |(k, v)| {
                (k.to_string(), v.to_string())
            });
            self.args.insert(k, v);
        }
        if let Err(e) = self.open() {
            godot_error!("demo: {e}");
            self.base().get_tree().quit_ex().exit_code(1).done();
        }
    }
    fn process(&mut self, _dt: f64) {
        if let Some(path) = self.after.take() {
            self.save(&path);
        }
        if self.view.is_none() {
            return;
        }
        // simulate up to the next picture that is wanted; only that one is drawn
        let live = self.out.is_empty();
        let target = if live {
            self.frame + 1
        } else {
            self.saves.first().map_or(-1, |s| s.0)
        };
        if target < 0 || self.frame > self.last {
            self.base().get_tree().quit();
            self.view = None;
            return;
        }
        while self.frame < target {
            self.frame += 1;
            self.t = self.frame as f32 / self.fps;
            self.step(1.0 / self.fps);
        }
        if !live {
            let (_, name) = self.saves.remove(0);
            self.after = Some(format!("{}/{name}", self.out));
            if self.args.contains_key("stats")
                && self.frame % 15 == 0
                && let Some(v) = &self.view
            {
                godot_print!("t={:.2} {}", self.t, v.stats());
            }
        }
    }
}

/// `--at=x,z`
fn place_of(args: &HashMap<String, String>) -> V3 {
    let at = args.get("at").map_or("", String::as_str);
    let mut c = at.split(',').filter_map(|x| x.parse::<f32>().ok());
    V3::new(c.next().unwrap_or(0.0), 0.0, c.next().unwrap_or(0.0))
}

impl KnellDemo {
    fn num(&self, k: &str, or: f32) -> f32 {
        self.args.get(k).and_then(|v| v.parse().ok()).unwrap_or(or)
    }
    fn save(&mut self, path: &str) {
        let vp = self.base().get_viewport();
        if let Some(img) = vp.and_then(|v| v.get_texture()).and_then(|t| t.get_image()) {
            let e = if path.ends_with(".jpg") {
                img.save_jpg(path)
            } else {
                img.save_png(path)
            };
            if e != godot::global::Error::OK {
                godot_error!("cannot write {path}");
            }
        }
        if let Some(v) = self
            .view
            .as_ref()
            .filter(|_| self.args.contains_key("stats") && self.args.contains_key("times"))
        {
            godot_print!("{path}: {}", v.stats());
        }
    }

    fn open(&mut self) -> Result<(), String> {
        if let Some(s) = self.args.get("show") {
            self.show = s.into();
        }
        self.fps = self.num("fps", 30.0);
        self.out = self.args.get("out").cloned().unwrap_or_default();
        let (from, to) = (self.num("from", 0.0), self.num("to", 12.0));
        let f = |t: f32| (t * self.fps).round() as i64;
        if let Some(ts) = self.args.get("times") {
            self.saves = ts
                .split(',')
                .filter_map(|x| x.parse::<f32>().ok())
                .map(|x| (f(x).max(1), format!("t{x:05.2}.png")))
                .collect();
        } else {
            let a = f(from).max(1);
            self.saves = (a..=f(to))
                .map(|i| (i, format!("f{:06}.png", i - a)))
                .collect();
        }
        self.last = self.saves.iter().map(|s| s.0).max().unwrap_or(0);
        if self.out.is_empty() {
            self.last = f(to);
        } else {
            DirAccess::make_dir_recursive_absolute(&self.out);
        }
        let mut opts = Options {
            reduced_flash: self.args.contains_key("soft"),
            outline: self.args.contains_key("outline"),
            ..Options::default()
        };
        opts.quality = match self.args.get("quality").map(String::as_str) {
            Some("low") => Quality::Low,
            Some("medium") => Quality::Medium,
            _ => Quality::High,
        };
        // (The numbers in docs/STYLE.md were counted near.)
        opts.camera = match self.args.get("camera").map(String::as_str) {
            Some("far") => super::Distance::Far,
            Some("middle") => super::Distance::Middle,
            _ => super::Distance::Near,
        };
        let me = self.to_gd().upcast::<Node>();
        if let Some(mut r) = me.get_viewport() {
            r.set_disable_3d(true);
        }
        let mut v = View::new(&me, opts)?;
        let size = me
            .get_viewport()
            .map_or(Vector2::new(1280.0, 720.0), |r| r.get_visible_rect().size);
        v.resize((size.x as i32, size.y as i32));
        v.show_reads(self.args.contains_key("reads"));
        let area = self.args.get("area").cloned().unwrap_or_else(|| {
            let land = matches!(
                self.show.to_string().as_str(),
                "beasts" | "harvest" | "harrow"
            );
            if land { "rowanfall" } else { "cloister" }.into()
        });
        v.painters = self.args.get("painters").and_then(|x| x.parse().ok());
        v.load_area(&area)?;
        if let Some(a) = v.area.as_mut().filter(|_| self.args.contains_key("pan")) {
            a.desc.weather.rain = 0;
        }
        let mut hud = Hud::new(&me, &v)?;
        let place = |v: &View, id: &str| {
            v.area
                .as_ref()
                .and_then(|a| a.spawn(id))
                .unwrap_or(V3::ZERO)
        };
        match self.show.to_string().as_str() {
            "crowd" => self.open_crowd(&mut v, 40),
            "outfits" => {
                let at = self.args.get("at").cloned().unwrap_or("0,0".into());
                let mut c = at.split(',').filter_map(|x| x.parse::<f32>().ok());
                let p = V3::new(c.next().unwrap_or(0.0), 0.0, c.next().unwrap_or(0.0));
                let face = self.num("face", 0.35);
                v.cut_to(p);
                self.stage = Some(match self.args.get("bodies") {
                    // `--bodies=stand`, run, walk, strike or sip: the two bodies side by side
                    Some(x) if x == "heads" => {
                        let body = self.num("body", 0.0) as u8;
                        super::demo_harvest::heads(
                            &mut v,
                            p,
                            self.num("set", 0.0) as usize,
                            body,
                            face,
                        )
                    }
                    Some(x) if x == "cloaks" => {
                        super::demo_harvest::cloaks(&mut v, p, self.num("set", 1.0) as usize, face)
                    }
                    Some(what) => super::demo_harvest::bodies(&mut v, p, what, face),
                    None => super::demo_harvest::outfits(&mut v, p, face),
                });
            }
            "harvest" => self.open_harvest(&mut v),
            "harrow" => {
                let c = place(&v, "threshing");
                let (stage, script) = super::demo_harvest::harrow(&mut v, c);
                let script = script.into_iter().map(|(t, d)| (t, d.into())).collect();
                self.play = Some(Play::new(&mut v, c + V3::new(-5.0, 0.0, 3.4), script));
                self.stage = Some(stage);
            }
            "boss" => self.open_boss(&mut v),
            "pack" => self.open_pack(&mut v, &area)?,
            "beasts" => {
                let text = |k: &str, or: &str| self.args.get(k).cloned().unwrap_or(or.into());
                let at = text("at", "start");
                let mut c = at.split(',').filter_map(|x| x.parse::<f32>().ok());
                let p = match (c.next(), c.next()) {
                    (Some(x), Some(z)) => V3::new(x, 0.0, z),
                    _ => place(&v, &at),
                };
                let face = self.num("face", 0.6);
                let dress = self.num("set", 3.0) as usize;
                v.cut_to(p);
                self.stage = Some(super::demo_harvest::beasts(
                    &mut v,
                    p,
                    &text("who", "all"),
                    &text("do", "idle"),
                    face,
                    dress,
                ));
            }
            "tour" => {
                let at = self.args.get("at").cloned().unwrap_or_default();
                let mut c = at.split(',').filter_map(|x| x.parse::<f32>().ok());
                let p = match (c.next(), c.next()) {
                    (Some(x), Some(z)) => V3::new(x, 0.0, z),
                    _ => place(&v, if at.is_empty() { "start" } else { &at }),
                };
                // `--plain`: in the clothes one begins with
                let o = if self.args.contains_key("plain") {
                    Outfit::plain(0)
                } else {
                    Outfit::knight(0)
                };
                let id = v.spawn(Kind::Warden(o), p, 0.6);
                v.follow(id);
                // `--things=oak:0:-4:20,milestone:2:1`: single things round the warden, for looking at them
                if let Some(a) = v.area.as_mut() {
                    for one in self
                        .args
                        .get("things")
                        .into_iter()
                        .flat_map(|t| t.split(','))
                    {
                        let mut q = one.split(':');
                        let name = q.next().unwrap_or_default();
                        let mut n = || q.next().and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
                        let (x, z, turn) = (n(), n(), n());
                        if name == "tables" {
                            a.tables = x as u8;
                        } else if name == "open" {
                            a.open(x as u32, true);
                        } else if name == "mended" {
                            a.mended(x as u8);
                        } else {
                            a.show(name, p + V3::new(x, 0.0, z), turn);
                        }
                    }
                }
            }
            _ => self.open_gallery(&mut v),
        }
        hud.visible(
            matches!(self.show.to_string().as_str(), "hud" | "boss")
                || self.args.contains_key("hud"),
        );
        // another set of things for the hero
        if let (Some(i), Some(p)) = (
            self.args.get("outfit").and_then(|x| x.parse().ok()),
            &self.play,
        ) {
            v.dress(p.hero.id, super::demo_harvest::set(i));
        }
        self.hud = Some(hud);
        self.view = Some(v);
        Ok(())
    }

    fn open_gallery(&mut self, v: &mut View) {
        let c = v
            .area
            .as_ref()
            .and_then(|a| a.spawn("chapter"))
            .unwrap_or(V3::ZERO);
        let script = vec![
            (0.0, Do::Go(-1.0, 0.4)),
            (1.35, Do::Light),
            (1.88, Do::Light2),
            (2.45, Do::Heavy),
            (3.65, Do::Dash(-2.6, 0.8)),
            (4.3, Do::Shoot(1.0, 0.0)),
            (5.0, Do::Shoot(1.0, 0.0)),
            (5.7, Do::Go(-0.4, 0.4)),
            (6.3, Do::Nova),
            (8.3, Do::Roll(2.2, 0.9)),
            (8.95, Do::Pour),
            (10.1, Do::Leap),
        ];
        let mut p = Play::new(v, c + V3::new(-6.5, 0.0, 1.0), script);
        p.centre = c;
        for (k, x, z) in [
            (Kind::Gaunt, 1.5, 0.2),
            (Kind::Gaunt, 2.4, -1.4),
            (Kind::Mourner, 3.0, -0.4),
            (Kind::Penitent, 5.4, 1.0),
            (Kind::Mourner, 6.0, -2.2),
            (Kind::Gaunt, 7.4, 2.2),
            (Kind::Gaunt, 7.0, 3.4),
            (Kind::Pallbearer, 7.9, 0.4),
            (Kind::Candler, 8.2, -2.0),
            (Kind::Gaunt, -4.0, -5.2),
            (Kind::Penitent, 0.0, 5.6),
            (Kind::Mourner, -7.0, 3.0),
        ] {
            p.add(v, k, c + V3::new(x, 0.0, z));
        }
        self.play = Some(p);
    }

    /// `--pack=mourners`: a pack of the map where the map has it, and a warden who goes at it
    fn open_pack(&mut self, v: &mut View, area: &str) -> Result<(), String> {
        let path = format!("res://data/{area}.json");
        let text = godot::classes::FileAccess::get_file_as_string(&path).to_string();
        let map: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
        let key = self.args.get("pack").cloned().unwrap_or("first".into());
        let group = map["groups"]
            .as_array()
            .and_then(|g| g.iter().find(|g| g["key"] == key.as_str()))
            .ok_or(format!("{path} has no pack {key}"))?;
        let at = |p: &serde_json::Value| {
            let n = |i: usize| p[i].as_f64().unwrap_or(0.0) as f32;
            V3::new(n(0), 0.0, n(1))
        };
        let c = at(&group["zone"]);
        let script = vec![
            (0.0, Do::Go(-1.2, 0.5)),
            (1.6, Do::Light),
            (2.15, Do::Light2),
            (2.7, Do::Heavy),
            (3.9, Do::Dash(-2.4, 0.8)),
            (4.6, Do::Shoot(1.0, 0.0)),
            (5.6, Do::Nova),
            (7.4, Do::Go(0.4, 0.4)),
            (8.0, Do::Pour),
        ];
        let mut p = Play::new(v, c + V3::new(-5.4, 0.0, 1.4), script);
        p.centre = c;
        let mut rng = Rng::new(11);
        for of in group["waves"][0].as_array().into_iter().flatten() {
            let kind = match of["foe"].as_str().unwrap_or_default() {
                "gaunt" => Kind::Gaunt,
                "mourner" => Kind::Mourner,
                "penitent" => Kind::Penitent,
                "pallbearer" => Kind::Pallbearer,
                "candler" => Kind::Candler,
                other => return Err(format!("the demo has no {other}")),
            };
            let wide = of["within"].as_f64().unwrap_or(1.0) as f32;
            for i in 0..of["n"].as_u64().unwrap_or(1) {
                let a = i as f32 * 2.399 + rng.range(0.0, 0.8);
                let r = wide * rng.range(0.45, 1.0);
                p.add(
                    v,
                    kind,
                    at(&of["at"]) + V3::new(a.cos() * r, 0.0, a.sin() * r),
                );
            }
        }
        self.play = Some(p);
        Ok(())
    }

    /// A Feast; with `--alone` a Pouring.
    fn two(&self) -> Do {
        match self.args.contains_key("alone") {
            true => Do::Pour,
            false => Do::Feast,
        }
    }

    fn open_crowd(&mut self, v: &mut View, n: usize) {
        let c = v
            .area
            .as_ref()
            .and_then(|a| a.spawn("boss"))
            .unwrap_or(V3::ZERO)
            + V3::new(-1.0, 0.0, 2.6);
        let two = self.two();
        let script = vec![
            (0.2, Do::Go(-0.5, 0.6)),
            (1.25, Do::Light),
            (1.80, Do::Light2),
            (2.40, Do::Heavy),
            (3.60, Do::Dash(-2.4, -1.0)),
            (4.15, two),
            (5.05, Do::Go(0.8, 1.2)),
            (5.55, Do::Light),
            (6.10, Do::Light2),
            (6.75, Do::Roll(2.4, 0.6)),
            (7.30, Do::Nova),
            (9.10, Do::Go(-1.0, -0.6)),
            (9.70, Do::Heavy),
            (11.0, Do::Shoot(1.0, 0.0)),
        ];
        let mut p = Play::new(v, c + V3::new(-4.0, 0.0, 0.8), script);
        p.centre = c;
        let kinds = [
            Kind::Gaunt,
            Kind::Gaunt,
            Kind::Mourner,
            Kind::Gaunt,
            Kind::Penitent,
            Kind::Gaunt,
            Kind::Pallbearer,
            Kind::Mourner,
            Kind::Gaunt,
            Kind::Candler,
        ];
        for i in 0..n {
            let a = i as f32 * 2.399;
            let r = 2.6 + 4.4 * ((i as f32 + 0.5) / n as f32).sqrt();
            p.add(
                v,
                kinds[i % kinds.len()],
                c + V3::new(a.cos() * r + 0.8, 0.0, a.sin() * r * 0.78),
            );
        }
        self.play = Some(p);
    }

    fn open_harvest(&mut self, v: &mut View) {
        let c = V3::new(78.0, 0.0, -13.0);
        // a strip of the stubble behind them is on fire
        let mut fire = super::demo_harvest::Stage::default();
        fire.fire(c + V3::new(3.0, 0.0, -4.5));
        self.stage = Some(fire);
        let two = self.two();
        let script = vec![
            (0.10, Do::Go(-1.6, 0.5)),
            (0.95, Do::Light),
            (1.45, Do::Light2),
            (2.05, Do::Heavy),
            (3.20, Do::Dash(-2.2, 1.0)),
            (3.80, Do::Go(0.4, 0.8)),
            (4.35, Do::Light),
            (4.90, Do::Light2),
            (5.55, Do::Roll(2.4, -1.0)),
            (6.15, Do::Leap),
            (7.60, Do::Light),
            (8.15, two),
            (9.10, Do::Go(-0.6, 0.2)),
            (9.60, Do::Heavy),
        ];
        let mut p = Play::new(v, c + V3::new(-3.6, 0.0, 1.2), script);
        p.centre = c;
        use Kind as K;
        for (k, x, z) in [
            (K::HurdleRam, 5.6, 2.6),
            (K::Gleaner, 2.2, -4.0),
            (K::Pressman, 6.6, -1.6),
            (K::Rookwife, -2.6, -4.6),
            (K::Tatterjack, 3.4, 3.8),
            (K::Rook, -0.5, -4.4),
            (K::Rook, 0.6, -5.0),
            (K::Rook, 4.4, -4.2),
        ] {
            p.add(v, k, c + V3::new(x, 0.0, z));
        }
        for i in 0..20 {
            let a = i as f32 * 2.399;
            let r = 1.8 + 0.85 * (i as f32).sqrt();
            p.add(
                v,
                K::Stookling,
                c + V3::new(a.cos() * r + 0.4, 0.0, a.sin() * r * 0.8),
            );
        }
        self.play = Some(p);
    }

    fn open_boss(&mut self, v: &mut View) {
        let c = v
            .area
            .as_ref()
            .and_then(|a| a.spawn("boss"))
            .unwrap_or_else(|| place_of(&self.args))
            + V3::new(-0.5, 0.0, 2.2);
        let script = vec![
            (0.0, Do::Go(-2.9, 2.4)),
            (4.6, Do::Go(-1.6, 1.2)),
            (5.95, Do::Roll(-2.6, 0.5)),
            (7.0, Do::Go(-2.0, 1.4)),
            (7.6, Do::Light),
            (8.15, Do::Light2),
            (9.35, Do::Dash(-1.4, 1.9)),
            (10.4, Do::Go(-3.4, 1.6)),
            (11.9, Do::Roll(0.4, -2.2)),
            (13.2, Do::Go(-3.2, 0.8)),
            (17.6, Do::Go(-2.4, 1.6)),
            (18.85, Do::Roll(-2.4, 0.8)),
            (20.2, Do::Go(-2.2, 1.0)),
            (22.6, Do::Leap),
        ];
        let mut p = Play::new(v, c + V3::new(-5.6, 0.0, 3.0), script);
        p.centre = c;
        let id = v.spawn(Kind::Wheelbearer, c + V3::new(0.6, 0.0, -1.0), 0.0);
        if let Some(f) = v.figure_mut(id) {
            f.name = "The Wheelbearer".into();
        }
        v.act(id, Act::WheelIntro, 1.0);
        use BossDo as B;
        self.boss = Some(Boss {
            id,
            p: c + V3::new(0.6, 0.0, -1.0),
            yaw: 0.0,
            script: vec![
                (1.45, B::Card),
                (4.45, B::Walk(0.2, -0.2)),
                (5.2, B::Act(Act::WheelSlam, 1.0, 0.7)),
                (8.35, B::Act(Act::WheelSweep, 1.0, 0.5)),
                (10.9, B::Act(Act::WheelRoll, 1.0, 0.0)),
                (13.9, B::Act(Act::WheelPhase, 1.0, 0.0)),
                (18.0, B::Act(Act::WheelSlam, 1.12, 0.8)),
                (20.7, B::Act(Act::WheelKneel, 1.0, 0.0)),
                (22.4, B::FinisherCam),
                (23.3, B::Strike),
                (23.32, B::Die),
            ],
            walk: None,
            wheel: None,
            slide: None,
            lit: false,
        });
        self.play = Some(p);
    }

    fn step(&mut self, dt: f32) {
        let t = self.t;
        let Some(view) = self.view.as_mut() else {
            return;
        };
        if let Some(p) = &mut self.play {
            p.giant = self.boss.as_ref().map(|b| b.p);
            if self.show == "harrow" {
                p.giant = self.stage.as_ref().map(|s| s.actors[0].p);
            }
            p.step(view, t, dt);
            // the camera leads a little towards the thick of it
            let near: Vec<V3> = p
                .mobs
                .iter()
                .filter(|m| m.hp > 0.0 && m.p.distance_to(p.hero.p) < 7.0)
                .map(|m| m.p)
                .collect();
            let mid = near.iter().fold(V3::ZERO, |a, b| a + *b) / near.len().max(1) as f32;
            let at = if near.is_empty() {
                p.hero.p
            } else {
                p.hero.p.lerp(mid, 0.25)
            };
            view.frame(at);
        }
        if let (Some(b), Some(p)) = (&mut self.boss, &mut self.play) {
            while b.script.first().is_some_and(|c| c.0 <= t) {
                match b.script.remove(0).1 {
                    BossDo::Act(a, rate, step) => {
                        b.walk = None;
                        let to = flat(p.hero.p - b.p);
                        if !matches!(a, Act::WheelPhase | Act::WheelKneel) {
                            b.yaw = yaw_of(to);
                        } else {
                            b.yaw = -0.2;
                        }
                        let c = view.act(b.id, a, rate);
                        b.slide = Some((b.p, b.p + to * step, -c * 0.75, c * 0.25));
                        match a {
                            Act::WheelSlam => {
                                view.warn(Shape::Circle(2.0), b.p + to * (step + 2.1), 0.0, c);
                            }
                            Act::WheelSweep => {
                                view.warn(Shape::Cone(3.6, 2.4), b.p + to * step, b.yaw, c);
                            }
                            Act::WheelRoll => {
                                view.warn(Shape::Lane(0.75, 9.0), b.p + to * 1.4, b.yaw, c);
                                b.wheel = Some((b.p + to * 1.7, b.yaw, -c, 0.0));
                            }
                            _ => {}
                        }
                        if a == Act::WheelPhase {
                            b.lit = true;
                        }
                    }
                    BossDo::Walk(x, z) => b.walk = Some(p.centre + V3::new(x, 0.0, z)),
                    BossDo::Card => self.card = 3.0,
                    BossDo::FinisherCam => {}
                    BossDo::Strike => {
                        let d = flat(b.p - p.hero.p);
                        view.hit(b.id, d, 3.0, true);
                    }
                    BossDo::Die => {
                        let d = flat(b.p - p.hero.p);
                        view.kill(b.id, Death::Wheel, d, 3.0);
                        view.fx.loot(b.p + V3::new(1.6, 0.0, 1.2), 2);
                    }
                }
            }
            if let Some(w) = b.walk {
                let d = w - b.p;
                if d.length() < 0.1 {
                    b.walk = None;
                } else {
                    b.p += flat(d) * (1.9 * dt).min(d.length());
                    b.yaw += (yaw_of(p.hero.p - b.p) - b.yaw) * (1.0 - (-4.0 * dt).exp());
                }
            }
            if let Some((a, c, u, dur)) = &mut b.slide {
                *u += dt;
                b.p = a.lerp(*c, (*u / *dur).clamp(0.0, 1.0));
                if *u >= *dur {
                    b.slide = None;
                }
            }
            if let Some((q, yaw, u, _)) = &mut b.wheel {
                *u += dt;
                if *u >= 0.0 {
                    // out, a turn at the far end, and home
                    let way = V3::new(yaw.sin(), 0.0, yaw.cos());
                    let side = V3::new(way.z, 0.0, -way.x);
                    let s = *u / 1.75;
                    let far = 8.0 * (std::f32::consts::PI * s.min(1.0)).sin();
                    let bow = 1.5 * (std::f32::consts::TAU * s.min(1.0)).sin();
                    let at = *q + way * far + side * bow;
                    let ds = 0.01;
                    let s2 = s + ds;
                    let nxt = *q
                        + way * (8.0 * (std::f32::consts::PI * s2).sin())
                        + side * (1.5 * (std::f32::consts::TAU * s2).sin());
                    view.fx.wheel(1, at, yaw_of(nxt - at), b.lit);
                    if s >= 1.0 {
                        view.fx.wheel_end(1);
                        b.wheel = None;
                        view.act(b.id, Act::WheelCatch, 1.0);
                    }
                }
            }
            view.place(b.id, b.p, b.yaw);
            let mix = if t < 4.3 {
                0.72
            } else if t > 20.7 {
                0.6
            } else {
                0.42
            };
            view.frame(p.hero.p.lerp(b.p, mix));
        }
        if let Some(s) = &mut self.stage {
            s.held = self.play.is_some();
            s.step(view, t, dt);
        }
        if let Some(v) = self.args.get("pan").and_then(|v| v.parse::<f32>().ok()) {
            // a slow glide for the crawl test: only the camera moves
            let at = view
                .area
                .as_ref()
                .and_then(|a| a.spawn("chapter"))
                .unwrap_or_else(|| place_of(&self.args));
            view.cut_to(at + V3::new(v * t, 0.0, v * 0.6 * t));
        }
        // a wall of books behind the warden that comes down: --topple
        if self.args.contains_key("topple") {
            use super::topple::{State, Wall};
            let left = 2.2 - t;
            let wall = |x: f32, z: f32, turn: f32, many: usize, state: State| Wall {
                at: view.middle() + V3::new(x, 0.0, z),
                turn,
                many,
                state,
            };
            let state = match left {
                l if l > 1.75 => State::Stands,
                l if l > 0.0 => State::Falls { left },
                _ => State::Lies,
            };
            let all = [
                wall(0.5, -4.4, 0.0, 3, state),
                wall(-4.8, 1.0, 90.0, 2, State::Lies),
            ];
            view.walls(&all);
        }
        // a barrel that rolls by and breaks: --roll
        if self.args.contains_key("roll") {
            let c = view.middle();
            let at = c + V3::new(-4.6 + 4.6 * t, 0.0, 0.9 + 0.35 * t);
            let yaw = 4.6f32.atan2(0.35);
            if t < 1.75 {
                view.barrel(1, at, yaw);
            } else if t - dt < 1.75 {
                view.fx.barrel_end(1, true);
            }
        }
        // everything that breaks nearby does, after so many seconds: --smash=1
        if let Some(at) = self.args.get("smash").and_then(|a| a.parse::<f32>().ok())
            && t >= at
            && t - dt < at
        {
            let c = view.middle();
            if let Some(a) = &mut view.area {
                a.smash(&mut view.fx, c, 9.0);
            }
        }
        // --stops=12:40,24:40: half a second at each place, to see what a road looks like
        if let Some(all) = self.args.get("stops") {
            let i = (t / 0.5) as usize;
            let mut q = all.split(',').skip(i).take(1).flat_map(|p| p.split(':'));
            let mut n = || q.next().and_then(|x| x.parse::<f32>().ok());
            if let Some((x, z)) = n().zip(n()) {
                let at = V3::new(x, 0.0, z);
                view.cut_to(at);
                if let Some(me) = view.me.filter(|_| (t % 0.5) < dt * 1.5) {
                    view.place(me, at, 0.6);
                }
            }
        }
        // --walk=12:40,24:40 --speed=6: along these places, to see a road as one goes it
        if let Some(all) = self.args.get("walk") {
            let num = |x: &str| x.parse::<f32>().unwrap_or(0.0);
            let spot = |p: &str| p.split_once(':').map(|(x, z)| (num(x), num(z)));
            let all: Vec<V3> = all
                .split(',')
                .filter_map(spot)
                .map(|(x, z)| V3::new(x, 0.0, z))
                .collect();
            let along = |mut left: f32| {
                for two in all.windows(2) {
                    let long = (two[1] - two[0]).length();
                    if left < long {
                        return two[0] + (two[1] - two[0]) * (left / long);
                    }
                    left -= long;
                }
                all.last().copied().unwrap_or(V3::ZERO)
            };
            let gone = t * self.args.get("speed").map_or(6.0, |v| num(v));
            // (Corners are cut a little.)
            let of = |gone: f32| (along((gone - 1.2).max(0.0)) + along(gone + 1.2)) * 0.5;
            let (at, next) = (of(gone), of(gone + 0.4));
            if let Some(me) = view.me {
                view.place(me, at, yaw_of(next - at));
            }
            if t < dt * 1.5 {
                view.cut_to(at);
            }
            view.frame(at);
        }
        // the sea to show: --tide=0.4, or --tide=run for a quick ebb and flood
        if let Some(a) = self.args.get("tide") {
            let k = a.parse().unwrap_or_else(|_| {
                let u = (t * 0.075 + 0.02).fract();
                let up = |x: f32| {
                    x.clamp(0.0, 1.0) * x.clamp(0.0, 1.0) * (3.0 - 2.0 * x.clamp(0.0, 1.0))
                };
                up((u - 0.12) / 0.32) - up((u - 0.60) / 0.32)
            });
            view.tide(k, None);
        }
        // wind to show: announced at 2 s
        if self.args.contains_key("burn")
            && t >= 1.0
            && let Some(a) = &mut view.area
        {
            a.open(1, false);
        }
        if self.args.contains_key("gust") && t >= 2.0 && t - dt < 2.0 {
            view.fx.gust(V3::new(1.0, 0.0, 0.25), 1.6, 1.6);
        }
        view.advance(dt);
        self.card -= dt;
        if let Some(h) = &mut self.hud {
            if let Some(p) = &mut self.play {
                for (at, s, k) in p.numbers.drain(..) {
                    h.number(at, &s, k);
                }
                h.kills = p.kills;
                h.plate = p
                    .mobs
                    .iter()
                    .filter(|m| m.hp > 0.0 && m.kind != Kind::Wheelbearer)
                    .min_by(|a, b| {
                        a.p.distance_to(p.hero.p)
                            .total_cmp(&b.p.distance_to(p.hero.p))
                    })
                    .map(|m| {
                        (
                            m.id,
                            format!("{:?}", m.kind),
                            (m.hp / health(m.kind)).clamp(0.0, 1.0),
                        )
                    });
            }
            h.health = 0.72 + 0.02 * (t * 0.7).sin();
            h.pour = (0.15 + t * 0.09) % 1.0;
            h.slots = [
                ("slash", 0.0),
                ("bolt", (0.8 - t * 0.21).rem_euclid(1.0)),
                ("nova", (0.95 - t * 0.12).max(0.0)),
                ("roll", 0.0),
            ]
            .map(|(icon, cool)| Slot {
                icon,
                cool,
                secs: cool * 6.0,
                key: "1".into(),
                again: false,
                counts: false,
            })
            .to_vec();
            h.hp = ((h.health * 240.0) as i32, 240);
            h.boss = self.boss.as_ref().filter(|_| t > 3.6).map(|b| {
                (
                    b.id,
                    "The Wheelbearer".to_string(),
                    (1.0 - (t - 6.0).max(0.0) / 17.4).clamp(0.0, 1.0),
                )
            });
            h.card = self.boss.as_ref().filter(|_| self.card > 0.0).map(|b| {
                (
                    b.id,
                    "The Wheelbearer".to_string(),
                    "bound to what broke him".to_string(),
                    3.0 - self.card,
                )
            });
            h.tip = (self.show == "hud").then(Tip::sample);
            // `--say=2`: the third of those on the stage says something
            if let (None, Some(i), Some(s)) = (&h.talk, self.args.get("say"), &self.stage) {
                let i: usize = i.parse().unwrap_or(0);
                let (name, text) = [
                    (
                        "Brother Osk",
                        "They are not wicked, you know. They are awake, and nobody has told them why. I tell them. It rarely helps, and then I run.",
                    ),
                    (
                        "Tamsin Vane",
                        "Cracked is not broken. Cracked is a thing that has something to say. Give it here.",
                    ),
                    ("Penny", "(She looks at you as if you were late.)"),
                    ("A dog", "(It has decided about you.)"),
                ][i.min(3)];
                if let Some(f) = s.actors.get(i).and_then(|a| view.figure_mut(a.id)) {
                    f.talking = true;
                }
                h.talk = Some(super::talk::Talk {
                    who: s.actors.get(i).map(|a| a.id),
                    face: ["osk", "tamsin", "penny", "dog"][i.min(3)].into(),
                    name: name.into(),
                    text: text.into(),
                    hint: "E  go on".into(),
                    t: 0.0,
                });
            }
            h.advance(view, dt);
        }
    }
}

impl From<super::demo_harvest::Hero> for Do {
    fn from(h: super::demo_harvest::Hero) -> Self {
        use super::demo_harvest::Hero as H;
        match h {
            H::Go(x, z) => Do::Go(x, z),
            H::Roll(x, z) => Do::Roll(x, z),
            H::Light => Do::Light,
            H::Heavy => Do::Heavy,
            H::Leap => Do::Leap,
        }
    }
}
