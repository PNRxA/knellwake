//! Review scenes of Rowanfall: one figure and one motion (`beasts --who=gleaner --do=rake`), a fight in the orchard and stubble (`harvest`), the boss (`harrow`).
//! Bodies follow a script; nobody decides anything here.

use godot::prelude::*;

use super::figure::Kind;
use super::fx::Shape;
use super::moves::{self, Act};
use super::outfit::{Outfit, Wear};
use super::{Death, Id, View};

type V3 = Vector3;

#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Act(Act),
    /// drinks for so many seconds
    Sip(f32),
    /// to a point, metres a second, looking where it goes
    Go(f32, f32, f32),
    /// look at a point
    Face(f32, f32),
    Lit,
    Posed(bool),
    Dress(Outfit),
    Flock(usize),
    /// power of the blow, from this side (x, z)
    Hit(f32, f32, f32),
    Kill(f32, f32),
    /// throw a cask there
    Cask(f32, f32),
    /// throw an arm there
    Arm(f32, f32),
    Warn(Shape),
    /// warning in front of it, metres ahead
    WarnAt(Shape, f32),
    /// the ground heaves: radius
    Tremor(f32),
    /// water shoots up there
    Spout(f32, f32),
    /// a ring runs out: how far, in how long, how wide
    Wave(f32, f32, f32),
    /// tear a furrow from where it is to there
    Furrow(f32, f32, f32),
}

pub struct Actor {
    pub id: Id,
    pub p: V3,
    yaw: f32,
    go: Option<(V3, f32)>,
    script: Vec<(f32, Cmd)>,
}

#[derive(Default)]
pub struct Stage {
    pub actors: Vec<Actor>,
    pub look: V3,
    /// rings on their way: middle, start, reach, seconds, width
    /// wasps: where, how wide, their mood
    swarms: Vec<(V3, f32, u8)>,
    waves: Vec<(V3, f32, f32, f32, f32)>,
    /// squares of stubble and when they catch
    fires: Vec<(f32, V3)>,
    /// a wall of fire: from where, where to, how fast, how wide
    pub front: Option<(V3, V3, f32, f32)>,
    /// a picture for a cover: nothing is announced on the floor
    pub plain: bool,
    /// somebody else holds the camera
    pub held: bool,
    /// the camera goes with this actor
    pub with: Option<(usize, f32)>,
    /// between the hero and the first actor
    pub lean: Option<f32>,
}

pub fn yaw(d: V3) -> f32 {
    d.x.atan2(d.z)
}

impl Stage {
    pub fn add(
        &mut self,
        v: &mut View,
        kind: Kind,
        p: V3,
        yaw: f32,
        script: Vec<(f32, Cmd)>,
    ) -> usize {
        let id = v.spawn(kind, p, yaw);
        self.actors.push(Actor {
            id,
            p,
            yaw,
            go: None,
            script,
        });
        self.actors.len() - 1
    }
    /// Fire spreads from here from square to square, faster with the wind.
    pub fn fire(&mut self, from: V3) {
        for x in -3..6 {
            for z in -2..2 {
                let (a, b) = (x as f32, z as f32);
                let late = 0.4 + (a * if x < 0 { -1.1 } else { 0.55 }) + b.abs() * 0.5;
                let q = V3::new((from.x + a).floor() + 0.5, 0.0, (from.z + b).floor() + 0.5);
                self.fires
                    .push((late + ((a * 3.7 + b * 1.9).sin() * 0.3).abs(), q));
            }
        }
    }
    pub fn step(&mut self, v: &mut View, t: f32, dt: f32) {
        // what the game would say: where the censer is
        for a in &self.actors {
            let Some(f) = v.figure_mut(a.id) else {
                continue;
            };
            if f.kind == Kind::Thurifer {
                let at = t * std::f32::consts::TAU / 1.7;
                let calm = f.act.is_some();
                f.swing = (!calm).then(|| a.p + V3::new(at.cos(), 0.0, at.sin()) * 3.0);
            }
        }
        for f in self.fires.iter().filter(|f| f.0 <= t) {
            v.fx.burn(f.1, 0.5, 4.0);
        }
        self.fires.retain(|f| f.0 > t);
        if let Some((a, b, speed, half)) = self.front {
            let d = b - a;
            let at = a + d.normalized() * (speed * t).min(d.length());
            v.fx.fire_front(at, d, half, dt);
            // as the game does it: whatever can burn within a circle behind the front, square by square
            let q = |x: f32| x.floor() + 0.5;
            let mid = at - d.normalized() * 2.2;
            for (i, j) in (-3..=3).flat_map(|i| (-3..=3).map(move |j| (i, j))) {
                let p = mid + V3::new(i as f32, 0.0, j as f32);
                let p = V3::new(q(p.x), 0.0, q(p.z));
                let ragged = 2.6 + 0.7 * (p.x * 1.7 + p.z * 2.9).sin();
                if p.distance_to(mid) < ragged && !v.fx.on_fire(p) {
                    v.fx.burn(p, 0.5, 3.0);
                }
            }
            for (k, at) in [(0.5f32, a.lerp(b, 0.62)), (1.6, a.lerp(b, 0.85))] {
                if t >= k && t - dt < k {
                    v.fx.beam(at, 1.2);
                }
                if t >= k && t < k + 1.2 && !self.plain {
                    v.fx.wave(9300 + (k * 10.0) as u32, at, 1.6, 0.12, v.assets.ramp.ember);
                }
            }
        }
        for (i, (p, r, mood)) in self.swarms.iter().enumerate() {
            v.fx.swarm(i as u32, *p, *r, 40, *mood);
            let ramp = if *mood == 1 {
                v.assets.ramp.ember
            } else {
                v.assets.ramp.dust
            };
            v.fx.wave(9100 + i as u32, *p, *r, 0.10, ramp);
        }
        self.waves.retain(|w| t - w.1 < w.3);
        for (i, w) in self.waves.iter().enumerate() {
            let r = w.4 + (w.2 - w.4) * (t - w.1) / w.3;
            v.fx.wave(9000 + i as u32, w.0, r, w.4, v.assets.ramp.ember);
        }
        for a in &mut self.actors {
            while a.script.first().is_some_and(|c| c.0 <= t) {
                match a.script.remove(0).1 {
                    Cmd::Sip(secs) => {
                        if let Some(f) = v.figure_mut(a.id) {
                            f.sip(secs);
                        }
                    }
                    Cmd::Act(x) => {
                        a.go = a.go.filter(|_| matches!(x, Act::Charge | Act::Plough));
                        v.act(a.id, x, 1.0);
                    }
                    Cmd::Go(x, z, s) => {
                        let to = V3::new(x, 0.0, z);
                        a.yaw = yaw(to - a.p);
                        a.go = Some((to, s));
                    }
                    Cmd::Face(x, z) => a.yaw = yaw(V3::new(x, 0.0, z) - a.p),
                    Cmd::Lit => {
                        if let Some(f) = v.figure_mut(a.id) {
                            f.ignite();
                        }
                    }
                    Cmd::Dress(o) => v.dress(a.id, o),
                    Cmd::Posed(on) => {
                        if let Some(f) = v.figure_mut(a.id) {
                            f.posed = on;
                        }
                    }
                    Cmd::Flock(n) => {
                        if let Some(f) = v.figure_mut(a.id) {
                            f.flock = n;
                        }
                    }
                    Cmd::Hit(p, x, z) => v.hit(a.id, V3::new(x, 0.0, z).normalized(), p, true),
                    Cmd::Kill(x, z) => {
                        v.kill(a.id, Death::Burst, V3::new(x, 0.0, z).normalized(), 2.0);
                    }
                    Cmd::Arm(x, z) => {
                        let at = a.p + V3::new(0.0, 1.9, 0.0);
                        v.fx.arm(at, V3::new(x, 0.0, z), 0.75);
                    }
                    Cmd::Cask(x, z) => {
                        let at = a.p + V3::new(0.0, 2.0, 0.0);
                        v.fx.lob("pm_cask", at, V3::new(x, 0.0, z), 0.75);
                    }
                    Cmd::Warn(s) => {
                        let at = match s {
                            Shape::Lane(_, l) => {
                                a.p + V3::new(a.yaw.sin(), 0.0, a.yaw.cos()) * (l * 0.0)
                            }
                            _ => a.p,
                        };
                        v.warn(s, at, a.yaw, 0.9);
                    }
                    Cmd::WarnAt(s, d) => {
                        let f = V3::new(a.yaw.sin(), 0.0, a.yaw.cos());
                        v.warn(s, a.p + f * d, a.yaw, 0.95);
                    }
                    Cmd::Spout(x, z) => v.fx.spout(V3::new(x, 0.0, z), 1.9),
                    Cmd::Wave(r, dur, w) => self.waves.push((a.p, t, r, dur, w)),
                    Cmd::Tremor(r) => v.fx.tremor(a.p, r, 1.3),
                    Cmd::Furrow(x, z, hot) => {
                        let b = V3::new(x, 0.0, z);
                        let d = (b - a.p).length();
                        v.fx.furrow(a.p, b, 0.85, d / 10.0, hot);
                    }
                }
            }
            if let Some((to, s)) = a.go {
                let d = to - a.p;
                if d.length() < 0.05 {
                    a.go = None;
                } else {
                    a.p += d.normalized() * (s * dt).min(d.length());
                }
            }
            v.place(a.id, a.p, a.yaw);
        }
        if let Some((k, h)) = self.lean.zip(v.hero_at()) {
            // hero and beast both in the picture
            v.frame(h.lerp(self.actors[0].p, k) + V3::new(0.0, 0.0, -0.9));
            return;
        }
        if self.held {
            return;
        }
        let at = self
            .with
            .map_or(self.look, |(i, k)| self.look.lerp(self.actors[i].p, k));
        v.frame(at);
    }
}

fn key(kind: Kind) -> &'static str {
    match kind {
        Kind::Stookling => "stookling",
        Kind::HurdleRam => "hurdle_ram",
        Kind::Gleaner => "gleaner",
        Kind::Pressman => "pressman",
        Kind::Rookwife => "rookwife",
        Kind::Rook => "rook",
        Kind::Tatterjack => "tatterjack",
        Kind::Cockler => "cockler",
        Kind::Creelman => "creelman",
        Kind::Creel => "creel",
        Kind::Netmender => "netmender",
        Kind::GreyAngler => "grey_angler",
        Kind::Twin(_) => "shallow_twin",
        Kind::Strandling => "strandling",
        Kind::Tidewife => "tidewife",
        Kind::Drover => "drover",
        Kind::StrawBeast => "strawbeast",
        Kind::RibbonCow => "ribbon_cow",
        Kind::Weathercock => "weathercock",
        Kind::Windfall => "windfall",
        Kind::Toper => "toper",
        Kind::SaltSaint => "salt_saint",
        Kind::Oarsman => "oarsman",
        Kind::Buoyman => "buoyman",
        Kind::Wrackman => "wrackman",
        Kind::Harbourmaster => "harbourmaster",
        Kind::EelFather => "eel_father",
        Kind::Reeve => "the_reeve",
        Kind::MotherRook => "mother_rook",
        Kind::NestRoot => "nest_root",
        Kind::ToperHome => "toper_home",
        Kind::Novice => "novice",
        Kind::Delver => "delver",
        Kind::OpenGrave => "open_grave",
        Kind::Scrivener => "scrivener",
        Kind::Thurifer => "thurifer",
        Kind::Chorister => "chorister",
        Kind::TheHeap => "the_heap",
        Kind::Choirmaster => "choirmaster",
        Kind::Candle => "candle",
        _ => "old_harrow",
    }
}

/// `who` in the middle does `what` again and again; idle, walk, run, posed, lit, fall and the attacks by the names of the game.
pub fn beasts(v: &mut View, c: V3, who: &str, what: &str, face: f32, dress: usize) -> Stage {
    let mut s = Stage {
        look: c + V3::new(0.0, 0.0, -0.4),
        ..Stage::default()
    };
    if who == "all" {
        let all = [
            (Kind::Stookling, -1.2, 1.9),
            (Kind::Stookling, -0.2, 2.3),
            (Kind::Stookling, 0.8, 1.8),
            (Kind::HurdleRam, -4.6, 0.8),
            (Kind::Gleaner, -2.6, -0.6),
            (Kind::Pressman, 4.4, 1.2),
            (Kind::Rookwife, 2.3, -0.2),
            (Kind::Rook, 3.4, -1.8),
            (Kind::Tatterjack, 0.0, -0.2),
        ];
        for (k, x, z) in all {
            s.add(v, k, c + V3::new(x, 0.0, z), face, vec![]);
        }
        return s;
    }
    if who == "gatehouse" {
        // everybody where they belong of an evening
        let all = [
            (Kind::Osk, 1.6, -1.6, -0.4),
            (Kind::Tamsin, 4.6, 0.8, -0.8),
            (Kind::Dog, -1.4, -0.7, 0.4),
            (Kind::Warden(set(dress)), 1.4, 0.9, 2.6),
        ];
        for (k, x, z, turn) in all {
            s.add(v, k, c + V3::new(x, 0.0, z), turn, vec![]);
        }
        return s;
    }
    if who == "road" {
        // everybody of the drove road, and those of the inn
        let all = [
            (Kind::Drover, -1.4, -1.0),
            (Kind::RibbonCow, -4.4, 0.9),
            (Kind::StrawBeast, 1.6, 0.7),
            (Kind::Weathercock, 4.4, -0.6),
            (Kind::Stookling, 3.2, 2.3),
            (Kind::Jory, -2.4, 2.8),
            (Kind::Villager(0), -1.1, 3.0),
            (Kind::Villager(1), 0.1, 2.8),
            (Kind::Villager(2), 1.3, 3.0),
            (Kind::Warden(set(dress)), 5.2, 1.7),
        ];
        for (k, x, z) in all {
            s.add(v, k, c + V3::new(x, 0.0, z), face, vec![]);
        }
        return s;
    }
    if who == "more" {
        for (k, x, z) in [
            (Kind::Maud, -2.8, 0.2),
            (Kind::NoviceFree, -1.2, 1.0),
            (Kind::NoviceFree, -0.3, 0.6),
            (Kind::NoviceFree, 0.5, 1.2),
            (Kind::GreyCloak, 2.4, 0.0),
            (Kind::Candle, 1.4, 1.6),
            (Kind::Osk, -4.4, 0.4),
        ] {
            s.add(v, k, c + V3::new(x, 0.0, z), face, vec![]);
        }
        return s;
    }
    if who == "choir" {
        let all = [
            (Kind::Novice, -5.0, 1.5),
            (Kind::Delver, -3.4, 0.2),
            (Kind::OpenGrave, -2.6, 2.4),
            (Kind::Scrivener, -1.4, -0.4),
            (Kind::Thurifer, 0.6, 0.6),
            (Kind::Chorister, 2.7, -0.6),
            (Kind::Chorister, 3.7, 0.2),
            (Kind::Chorister, 2.6, 1.0),
            (Kind::Candle, 1.0, 2.6),
            (Kind::Warden(set(dress)), 5.2, 1.2),
        ];
        for (k, x, z) in all {
            s.add(v, k, c + V3::new(x, 0.0, z), face, vec![]);
        }
        return s;
    }
    if who == "song" {
        // three sing, and hold the others upright; the Heap throws
        let mut ids = (vec![], vec![]);
        for (k, x, z) in [
            (Kind::Chorister, -3.4, -1.9),
            (Kind::Chorister, 0.2, -2.6),
            (Kind::Chorister, 3.6, -1.6),
            (Kind::Gaunt, -3.6, 1.0),
            (Kind::Gaunt, -1.4, 0.6),
            (Kind::Mourner, 0.8, 0.2),
            (Kind::Gaunt, 2.4, 1.0),
            (Kind::Penitent, 4.8, 1.2),
        ] {
            let i = s.add(v, k, c + V3::new(x, 0.0, z), face, vec![]);
            let to = if k == Kind::Chorister {
                &mut ids.0
            } else {
                &mut ids.1
            };
            to.push(s.actors[i].id);
        }
        s.add(
            v,
            Kind::Warden(set(dress)),
            c + V3::new(0.4, 0.0, 1.9),
            3.0,
            vec![],
        );
        v.choir(&ids.0, &ids.1);
        return s;
    }
    if who == "masters" {
        for (k, x, z) in [
            (Kind::TheHeap, -2.6, 0.2),
            (Kind::Choirmaster, 2.4, 0.0),
            (Kind::Warden(set(dress)), 0.2, 1.4),
        ] {
            s.add(v, k, c + V3::new(x, 0.0, z), face, vec![]);
        }
        return s;
    }
    if who == "home" {
        let all = [
            (Kind::Osk, -2.6, 0.0),
            (Kind::Tamsin, -0.7, -0.2),
            (Kind::Penny, 2.0, -0.4),
            (Kind::Dog, 0.6, 1.3),
            (Kind::Warden(set(dress)), -4.6, 0.6),
        ];
        for (k, x, z) in all {
            s.add(v, k, c + V3::new(x, 0.0, z), face, vec![]);
        }
        return s;
    }
    if who == "sea" {
        let all = [
            (Kind::Cockler, -3.6, 1.6),
            (Kind::Creelman, -1.7, 0.2),
            (Kind::Creel, -0.9, 1.9),
            (Kind::Netmender, 0.6, -1.2),
            (Kind::Netmender, 4.6, -0.6),
            (Kind::GreyAngler, 1.6, 1.4),
            (Kind::Strandling, 4.0, 2.0),
            (Kind::Twin(set(3)), -4.4, -1.0),
        ];
        for (k, x, z) in all {
            s.add(v, k, c + V3::new(x, 0.0, z), face, vec![]);
        }
        v.nets(&[(s.actors[3].id, s.actors[4].id)]);
        return s;
    }
    if who == "wasps" {
        // a swarm that stings, one that is beside itself; the old woman, still in her tree
        s.swarms = vec![
            (c + V3::new(-2.6, 0.0, 0.4), 1.3, 1),
            (c + V3::new(2.6, 0.0, 0.4), 1.3, 2),
        ];
        s.add(v, Kind::Windfall, c + V3::new(-0.6, 0.0, 2.2), face, vec![]);
        let i = s.add(
            v,
            Kind::Villager(0),
            c + V3::new(0.0, 0.0, 0.0),
            face,
            vec![(0.0, Cmd::Posed(true)), (2.6, Cmd::Posed(false))],
        );
        s.actors[i].yaw = 0.7;
        let i = s.add(
            v,
            Kind::Warden(set(dress)),
            c + V3::new(1.0, 0.0, 2.0),
            3.4,
            vec![],
        );
        v.me = Some(s.actors[i].id);
        return s;
    }
    if who == "hungry" {
        // the four of Rowanfall: two ask, one has just been given something, one eats; and she who sits in her tree
        for q in 0..4u8 {
            let script = match q {
                0 | 1 => vec![(0.0, Cmd::Posed(true))],
                2 => vec![(0.0, Cmd::Posed(true)), (1.0, Cmd::Posed(false))],
                _ => vec![],
            };
            let p = c + V3::new(-3.0 + 1.6 * f32::from(q), 0.0, 0.3 * f32::from(q % 2));
            s.add(v, Kind::Hungry(q), p, 0.3, script);
        }
        s.add(
            v,
            Kind::RookwifeOld,
            c + V3::new(3.6, 0.0, 0.4),
            -0.3,
            vec![],
        );
        return s;
    }
    if who == "shore" {
        let all = [
            Kind::Lampman,
            Kind::Fenn,
            Kind::FisherA,
            Kind::FisherB,
            Kind::Ferryman,
            Kind::Wrecker,
            Kind::Teacher,
            Kind::SluiceKeeper,
            Kind::Mason,
            Kind::Sister,
        ];
        for (i, k) in all.into_iter().enumerate() {
            let (col, row) = ((i % 5) as f32, (i / 5) as f32);
            let p = c + V3::new(-3.2 + 1.6 * col + 0.5 * row, 0.0, -1.2 + 2.0 * row);
            s.add(v, k, p, 0.3, vec![]);
        }
        return s;
    }
    if who == "tide" {
        for (k, x, z) in [
            (Kind::SaltSaint, -4.8, -1.0),
            (Kind::Oarsman, -2.9, 0.4),
            (Kind::Buoyman, -1.0, -0.6),
            (Kind::Wrackman, 1.3, 0.6),
            (Kind::Harbourmaster, 3.6, -0.8),
            (Kind::Warden(set(dress)), 5.4, 0.8),
        ] {
            s.add(v, k, c + V3::new(x, 0.0, z), 0.3, vec![]);
        }
        return s;
    }
    if let Some(which) = who.strip_prefix("cover_") {
        // pictures for the cover: four wardens from behind, and what they have come for
        // (Room above them for the name. By night all of it keeps off the upper and the lower edge, which some cards cut away.)
        s.look = c + match which {
            "night" => V3::new(0.0, 0.0, -2.62),
            "rook" => V3::new(0.0, 0.0, -1.7),
            _ => V3::new(-1.2, 0.0, -1.7),
        };
        let mut four = vec![];
        let places = match which {
            "night" => [(-3.2, 1.8), (-1.35, 2.0), (1.3, 2.0), (3.2, 1.75)],
            _ => [(-3.1, 2.5), (-1.1, 3.3), (1.0, 3.2), (3.0, 2.3)],
        };
        for (i, (x, z)) in places.into_iter().enumerate() {
            let (body, hair) = ((i % 2) as u8, [3, 1, 2, 4][i]);
            let o = Outfit {
                body,
                hair,
                cloak: i as u8,
                ..set([2, 3, 5, 4][i])
            };
            four.push((Kind::Warden(o), x, z));
        }
        match which {
            "night" => {
                let boss = c + V3::new(0.0, 0.0, -1.6);
                let i = s.add(v, Kind::Wheelbearer, boss, 0.2, vec![(0.3, Cmd::Lit)]);
                s.actors[i].script.push((1.0, Cmd::Act(Act::WheelSlam)));
                for (k, x, z) in four {
                    let p = c + V3::new(x, 0.0, z - 1.3);
                    s.add(v, k, p, yaw(boss - p), vec![]);
                }
            }
            "rook" => {
                let boss = c + V3::new(0.0, 0.0, 0.2);
                s.add(
                    v,
                    Kind::MotherRook,
                    boss,
                    0.15,
                    vec![(1.0, Cmd::Act(Act::WingBlast))],
                );
                s.add(v, Kind::NestRoot, c + V3::new(4.4, 0.0, 0.2), 0.4, vec![]);
                s.add(v, Kind::NestRoot, c + V3::new(-4.6, 0.0, 0.0), 0.9, vec![]);
                for (k, x, z) in four {
                    let p = c + V3::new(1.15 * x, 0.0, z - 0.6);
                    s.add(v, k, p, yaw(boss - p), vec![]);
                }
                for (x, z) in [(-2.4, -0.6), (2.6, -0.8), (0.4, -2.6)] {
                    v.fx.rooks(c + V3::new(x, 2.6, z), 7, true);
                }
            }
            _ => {
                let (a, b) = (c + V3::new(-9.5, 0.0, 0.0), c + V3::new(9.0, 0.0, 0.0));
                s.front = Some((a, b, 2.0, 4.6));
                s.plain = true;
                for (n, (k, x, z)) in four.into_iter().enumerate() {
                    let p = c + V3::new(-5.0 + 0.95 * x, 0.0, (z - 2.6) * 2.9);
                    let go = vec![(0.0, Cmd::Go(b.x, p.z + 0.4, 2.5))];
                    let i = s.add(v, k, p, 1.5, go);
                    if n == 1 {
                        let by = s.actors[i].id;
                        let j = s.add(v, Kind::Jory, p, 1.5, vec![]);
                        let id = s.actors[j].id;
                        if let Some(f) = v.figures.get_mut(&id) {
                            f.rides = Some(by);
                        }
                    }
                }
            }
        }
        return s;
    }
    if who == "step" {
        // across what lies in the way (the middle of the picture): walking, dodging, struck on it, and an enemy after them
        let at = |x: f32, z: f32| c + V3::new(x, 0.0, z);
        let go = |t: f32, x: f32, z: f32, s: f32| (t, Cmd::Go(at(x, z).x, at(x, z).z, s));
        let w = Kind::Warden(set(dress));
        s.add(v, w, at(-0.5, -2.2), 0.0, vec![go(0.2, -0.5, 2.4, 2.2)]);
        s.add(
            v,
            w,
            at(1.0, 2.2),
            std::f32::consts::PI,
            vec![go(0.5, 1.0, -2.2, 7.5), (0.5, Cmd::Act(Act::Roll))],
        );
        s.add(
            v,
            w,
            at(0.2, 0.0),
            0.0,
            vec![
                (0.4, Cmd::Act(Act::LightA)),
                (1.2, Cmd::Hit(1.0, 1.0, 0.2)),
                (1.9, Cmd::Act(Act::Heavy)),
            ],
        );
        s.add(
            v,
            Kind::Gaunt,
            at(-1.3, -2.4),
            0.0,
            vec![go(0.6, -1.3, 2.4, 2.6)],
        );
        s.add(
            v,
            Kind::HurdleRam,
            at(4.4, 0.1),
            -1.57,
            vec![go(1.0, -4.0, 0.1, 4.0)],
        );
        v.warn(super::Shape::Circle(1.7), at(0.0, 0.0), 0.0, 2.0);
        return s;
    }
    if who == "flight" {
        // the last leg through the barn: somebody runs with Jory on their back, the fire comes after them
        let (a, b) = (c + V3::new(-7.5, 0.0, 0.0), c + V3::new(9.0, 0.0, 0.0));
        s.front = Some((a, b, 1.6, 3.2));
        let p = c + V3::new(-2.5, 0.0, 0.4);
        let go = vec![(0.0, Cmd::Go(b.x, p.z, 2.6))];
        let i = s.add(v, Kind::Warden(set(dress)), p, 1.57, go);
        let by = s.actors[i].id;
        let j = s.add(v, Kind::Jory, p, 1.57, vec![]);
        let id = s.actors[j].id;
        if let Some(f) = v.figures.get_mut(&id) {
            f.rides = Some(by);
        }
        v.me = Some(by);
        return s;
    }
    if who == "pells" {
        // Jory's people, somebody dead who is polite, nine on a wall; and Jory on a back
        for (k, x, z) in [
            (Kind::MumPell, -4.2, 0.0),
            (Kind::DadPell, -2.8, 0.2),
            (Kind::FarmerDead, -1.3, 0.0),
            (Kind::NineRooks, 3.6, -1.0),
        ] {
            s.add(v, k, c + V3::new(x, 0.0, z), 0.3, vec![]);
        }
        for (x, yaw) in [(0.4, 0.8), (1.9, 3.6)] {
            let p = c + V3::new(x, 0.0, 1.2);
            let i = s.add(v, Kind::Warden(set(dress)), p, yaw, vec![]);
            let by = s.actors[i].id;
            let j = s.add(v, Kind::Jory, p, yaw, vec![]);
            let id = s.actors[j].id;
            if let Some(f) = v.figures.get_mut(&id) {
                f.rides = Some(by);
            }
            v.me = Some(by);
        }
        return s;
    }
    if who == "pack" {
        // twelve of the drove road at once: does every one of them stand out from the ground, and every warning?
        let all = [
            (Kind::Drover, -4.6, -2.2, 0.9),
            (Kind::Drover, 3.9, -2.6, -0.7),
            (Kind::StrawBeast, -2.6, -2.9, 0.7),
            (Kind::StrawBeast, -5.0, 0.8, 1.5),
            (Kind::StrawBeast, 1.4, -3.2, -0.2),
            (Kind::StrawBeast, 4.8, 0.6, -1.4),
            (Kind::StrawBeast, 2.6, 2.6, -2.4),
            (Kind::Weathercock, -0.6, -1.9, 0.2),
            (Kind::Stookling, -2.4, 1.2, 1.2),
            (Kind::Stookling, -1.6, 2.5, 2.2),
            (Kind::Stookling, 1.9, 0.1, -1.2),
            (Kind::Stookling, 0.5, 2.9, 3.0),
        ];
        for (i, (k, x, z, turn)) in all.into_iter().enumerate() {
            let cmd = match i {
                0 if what != "idle" => vec![(0.3, Cmd::Act(Act::GoadThrust))],
                1 if what != "idle" => vec![(0.1, Cmd::Act(Act::Whistle))],
                4 if what != "idle" => vec![
                    (0.3, Cmd::Act(Act::Startle)),
                    (0.3, Cmd::Warn(Shape::Lane(0.75, 9.0))),
                ],
                5 if what != "idle" => vec![(0.3, Cmd::Warn(Shape::Lane(0.75, 9.0)))],
                7 if what != "idle" => vec![(0.2, Cmd::Act(Act::Feathers))],
                9 if what != "idle" => vec![(0.3, Cmd::Warn(Shape::Circle(1.4)))],
                _ => vec![],
            };
            s.add(v, k, c + V3::new(x, 0.0, z), turn, cmd);
        }
        s.add(
            v,
            Kind::Warden(set(dress)),
            c + V3::new(0.0, 0.0, 0.6),
            0.6,
            vec![],
        );
        // (crowns open and large ones give way only for somebody who plays)
        v.me = s.actors.last().map(|a| a.id);
        return s;
    }
    if who == "warnings" {
        // every shape of warning on this ground, with a hero and an enemy standing in them
        let shapes = [
            (Shape::Circle(1.6), -5.2, 1.4),
            (Shape::Lane(0.7, 5.0), -2.8, -1.4),
            (Shape::Cone(3.4, 1.2), 1.4, -1.2),
            (Shape::Ring(2.6, 1.3), 5.2, 1.0),
        ];
        for (i, (shape, x, z)) in shapes.into_iter().enumerate() {
            let p = c + V3::new(x, 0.0, z);
            let cmd = vec![(0.2, Cmd::Warn(shape))];
            let kind = [
                Kind::Cockler,
                Kind::GreyAngler,
                Kind::Netmender,
                Kind::Strandling,
            ][i];
            s.add(v, kind, p, [0.6, 1.1, 0.2, -0.6][i], cmd);
        }
        s.add(
            v,
            Kind::Warden(set(2)),
            c + V3::new(1.6, 0.0, 0.9),
            0.3,
            vec![],
        );
        return s;
    }
    let mut kind = Kind::by_name(who).unwrap_or(Kind::Stookling);
    if kind.is_reflection() {
        // `--set=2`: whose reflection it is; that warden stands beside it, or on it
        kind = Kind::Twin(set(dress));
        let beside = if what == "own" { 0.0 } else { -1.5 };
        let at = c + V3::new(beside, 0.0, 0.0);
        s.add(v, Kind::Warden(set(dress)), at, face, vec![]);
    }
    let big = kind == Kind::OldHarrow;
    let way = V3::new(face.sin(), 0.0, face.cos());
    let mut script = Vec::new();
    let speed = match (kind, what) {
        (Kind::Stookling, _) => 3.1,
        (Kind::StrawBeast, "run") => 7.5,
        (Kind::HurdleRam, "run") => 7.0,
        (Kind::OldHarrow, "run") => 9.0,
        (Kind::Rook, _) => 4.0,
        (Kind::Cockler, _) => 2.6,
        (Kind::GreyAngler, _) => 1.9,
        (Kind::Strandling, _) => 3.4,
        (Kind::Twin(_), _) => 5.0,
        (Kind::Tidewife, _) => 2.2,
        (Kind::Gleaner | Kind::OldHarrow, _) => 1.7,
        _ => 1.5,
    };
    match what {
        "idle" | "own" => {}
        "posed" => script.push((0.0, Cmd::Posed(true))),
        "lit" => script.push((0.0, Cmd::Lit)),
        "away" => script.push((0.0, Cmd::Flock(0))),
        "die" => script.push((0.6, Cmd::Kill(0.3, -1.0))),
        "walk" | "run" => {
            let e = c + way * 60.0;
            script.push((0.0, Cmd::Go(e.x, e.z, speed)));
        }
        "emerge" => {
            script.extend([
                (0.0, Cmd::Posed(true)),
                (0.4, Cmd::Act(Act::Emerge)),
                (1.4, Cmd::Posed(false)),
            ]);
        }
        "strand" => script.push((0.4, Cmd::Act(Act::Strand))),
        "kindle" => {
            script.extend([(0.4, Cmd::Act(Act::Kindle)), (1.4, Cmd::Lit)]);
        }
        _ => {
            let act = Act::of(key(kind), what).unwrap_or(Act::Hit);
            let m = moves::get(act);
            script.push((0.4, Cmd::Act(act)));
            if matches!(act, Act::Charge | Act::Plough) {
                let e = c + way * if big { 14.0 } else { 9.0 };
                script.push((
                    0.4 + m.contact,
                    Cmd::Go(e.x, e.z, if big { 10.0 } else { 9.5 }),
                ));
                if big {
                    script.push((0.41 + m.contact, Cmd::Furrow(e.x, e.z, 0.0)));
                }
            }
            if act == Act::Lob {
                let e = c + way * 5.0;
                script.push((0.4 + m.contact, Cmd::Cask(e.x, e.z)));
            }
            let lands = 0.4 + m.contact;
            match act {
                Act::Breaker => script.push((lands, Cmd::Wave(18.0, 2.0, 1.1))),
                Act::Spouts => {
                    for k in 0..8 {
                        let a = k as f32 * 2.4 + 0.5;
                        let r = 2.6 + 0.8 * k as f32;
                        let q = c + V3::new(a.cos() * r, 0.0, a.sin() * r);
                        script.push((lands, Cmd::Spout(q.x, q.z)));
                    }
                }
                _ => {}
            }
            if act == Act::ThrowArm {
                let e = c + way * 4.2;
                script.push((0.4 + m.contact, Cmd::Arm(e.x, e.z)));
            }
            if act == Act::SendRooks {
                script.push((0.4 + m.contact, Cmd::Flock(0)));
            }
        }
    }
    let i = s.add(v, kind, c, face, script);
    // `--set=`: how full the Reeve's scales are; whoever breaks his balance has it raining
    if kind == Kind::Reeve
        && let Some(f) = v.figure_mut(s.actors[i].id)
    {
        f.scales = dress;
        f.had = dress;
    }
    // the eel in the whole picture: whom he means, and what is announced
    if kind == Kind::EelFather && matches!(what, "bite" | "coil" | "spray") {
        let (f, side) = (way, V3::new(way.z, 0.0, -way.x));
        let at = c + f * 5.0;
        let marks: Vec<V3> = match what {
            "coil" => (-2..=2).map(|k| at + side * (k as f32 * 3.0)).collect(),
            _ => vec![at],
        };
        let size = if what == "coil" { 1.7 } else { 2.4 };
        for m in &marks {
            v.fx.warn(Shape::Circle(size), *m, 0.0, 1.5);
        }
        let j = s.add(v, Kind::Warden(set(2)), at, face + 3.1, vec![]);
        v.me = Some(s.actors[j].id);
        if let Some(e) = v.figure_mut(s.actors[i].id) {
            e.net = Some(marks[0]);
        }
    }
    // `--set=1`: high water
    if matches!(kind, Kind::Buoyman | Kind::EelFather)
        && let Some(f) = v.figure_mut(s.actors[i].id)
    {
        f.aloft = dress > 0;
    }
    // Mother Rook flies while a root stands
    if kind == Kind::MotherRook
        && matches!(
            what,
            "idle" | "roots" | "branches" | "wing" | "send" | "fall"
        )
    {
        let script = if what == "fall" {
            vec![(1.2, Cmd::Kill(0.0, 1.0))]
        } else {
            vec![]
        };
        s.add(v, Kind::NestRoot, c + V3::new(3.4, 0.0, 1.6), 0.4, script);
    }
    // `--set=`: how many arms the Heap has
    if let Some(f) = v
        .figure_mut(s.actors[i].id)
        .filter(|f| f.kind == Kind::TheHeap)
    {
        f.arms = dress;
    }
    if kind == Kind::Netmender && what != "alone" {
        let j = s.add(v, kind, c + V3::new(4.6, 0.0, -0.8), face, vec![]);
        v.nets(&[(s.actors[i].id, s.actors[j].id)]);
    }
    if matches!(what, "walk" | "run" | "charge" | "plough" | "fire_plough") {
        s.with = Some((i, 1.0));
    }
    s
}

/// The scripted hero of the boss scene.
#[derive(Clone, Copy)]
pub enum Hero {
    Go(f32, f32),
    Roll(f32, f32),
    Light,
    Heavy,
    Leap,
}

/// Old Harrow: plough, swing, stamp, fire, the burning plough, the end.
pub fn harrow(v: &mut View, c: V3) -> (Stage, Vec<(f32, Hero)>) {
    let mut s = Stage {
        lean: Some(0.58),
        ..Stage::default()
    };
    let at = |x: f32, z: f32| (c.x + x, c.z + z);
    let go = |t: f32, x: f32, z: f32, s: f32| (t, Cmd::Go(at(x, z).0, at(x, z).1, s));
    let (fx, fz) = at(-6.2, 3.6);
    let script = vec![
        go(0.0, 2.2, -1.6, 1.7),
        (2.2, Cmd::Face(fx, fz)),
        (2.3, Cmd::Act(Act::Plough)),
        (2.35, Cmd::Warn(Shape::Lane(1.15, 12.0))),
        (3.45, Cmd::Furrow(fx, fz, 0.0)),
        go(3.45, -6.2, 3.6, 10.0),
        (5.3, Cmd::Face(c.x - 1.0, c.z + 1.0)),
        go(5.4, -3.4, 1.8, 1.8),
        (7.2, Cmd::Act(Act::HarrowSwing)),
        (7.2, Cmd::Warn(Shape::Cone(4.8, 2.0))),
        (9.8, Cmd::Face(c.x + 1.0, c.z + 1.4)),
        (9.9, Cmd::Act(Act::Rear)),
        (9.9, Cmd::WarnAt(Shape::Circle(2.9), 2.3)),
        (10.9, Cmd::Tremor(9.0)),
        (12.6, Cmd::Hit(3.0, -1.0, -0.3)),
        (13.0, Cmd::Act(Act::Kindle)),
        (14.0, Cmd::Lit),
        (16.2, Cmd::Face(c.x + 6.6, c.z + 0.2)),
        (16.3, Cmd::Act(Act::Plough)),
        (16.35, Cmd::Warn(Shape::Lane(1.15, 12.0))),
        (17.45, Cmd::Furrow(at(6.6, 0.2).0, at(6.6, 0.2).1, 4.0)),
        go(17.45, 6.6, 0.2, 10.0),
        (19.2, Cmd::Face(c.x, c.z + 1.0)),
        (19.8, Cmd::Hit(3.0, 1.0, 0.0)),
        (20.6, Cmd::Hit(3.0, 1.0, 0.0)),
        (20.62, Cmd::Kill(1.0, 0.0)),
    ];
    s.add(
        v,
        Kind::OldHarrow,
        c + V3::new(5.4, 0.0, -3.4),
        -0.9,
        script,
    );
    let hero = vec![
        (0.0, Hero::Go(-2.6, 1.8)),
        (3.0, Hero::Roll(1.2, 2.4)),
        (4.0, Hero::Go(-1.0, 2.4)),
        (6.2, Hero::Go(-1.4, 2.6)),
        (7.4, Hero::Roll(2.6, 1.2)),
        (9.0, Hero::Go(0.2, 2.6)),
        (10.2, Hero::Roll(1.8, 1.8)),
        (11.4, Hero::Go(-0.2, 2.2)),
        (12.2, Hero::Heavy),
        (13.4, Hero::Go(1.6, 3.4)),
        (16.9, Hero::Roll(0.4, 2.6)),
        (18.2, Hero::Go(4.2, 1.4)),
        (19.4, Hero::Light),
        (20.1, Hero::Leap),
    ];
    (s, hero)
}

/// Six sets of things: weapon, hood, coat, gloves, boots; colour; rarity.
pub fn set(i: usize) -> Outfit {
    const SETS: [([u8; 5], u8, u8); 6] = [
        ([0, 0, 0, 0, 0], 0, 0),
        ([1, 1, 1, 1, 1], 0, 1),
        ([2, 2, 2, 2, 2], 0, 2),
        ([3, 1, 2, 2, 1], 1, 3),
        ([1, 2, 1, 2, 2], 2, 4),
        ([3, 0, 1, 1, 2], 3, 2),
    ];
    let (looks, cloak, rarity) = SETS[i % SETS.len()];
    Outfit {
        cloak,
        wear: looks.map(|look| Wear { look, rarity }),
        ..Outfit::default()
    }
}
/// The six side by side; two of them change places with their things while they stand there.
pub fn outfits(v: &mut View, c: V3, face: f32) -> Stage {
    let mut s = Stage {
        look: c,
        ..Stage::default()
    };
    for i in 0..6 {
        let p = c + V3::new((i as f32 - 2.5) * 2.05, 0.0, 0.5);
        // the first is dressed only after they stand there, as in the inventory
        let first = if i == 0 { Outfit::plain(1) } else { set(i) };
        s.add(
            v,
            Kind::Warden(first),
            p,
            face,
            vec![(0.3, Cmd::Dress(set(i)))],
        );
    }
    s
}

/// The two bodies next to each other in plain cloth, middle gear and full plate: standing, running or striking.
pub fn bodies(v: &mut View, c: V3, what: &str, face: f32) -> Stage {
    let mut s = Stage {
        look: c,
        ..Stage::default()
    };
    for (i, dress) in [0usize, 0, 1, 1, 2, 2].into_iter().enumerate() {
        // (the camera runs with the third)
        let mid = if matches!(what, "run" | "walk") {
            0.9
        } else {
            0.0
        };
        let gap = 0.45 * (i / 2) as f32 - 0.45 + mid;
        let p = c + V3::new((i as f32 - 2.5) * 1.75 + gap, 0.0, 0.5);
        let e = p + V3::new(face.sin(), 0.0, face.cos()) * 60.0;
        let script = match what {
            "run" => vec![(0.0, Cmd::Go(e.x, e.z, 5.6))],
            "walk" => vec![(0.0, Cmd::Go(e.x, e.z, 1.7))],
            "sip" => vec![(0.4, Cmd::Sip(0.6))],
            "strike" => vec![(0.4, Cmd::Act(Act::LightA)), (0.9, Cmd::Act(Act::Heavy))],
            _ => vec![],
        };
        let o = set(dress).on((i % 2) as u8, [0, 4, 1, 2, 5, 3][i], [1, 0, 4, 2, 0, 3][i]);
        // (from every side)
        let face = if what == "sip" { i as f32 * 1.05 } else { face };
        s.add(v, Kind::Warden(o), p, face, script);
    }
    if matches!(what, "run" | "walk") {
        s.with = Some((2, 1.0));
    }
    s
}

/// Everything one can choose: hair along, skin down, for one body. Or (`cloak`) the four colours of the cloak in a row.
pub fn heads(v: &mut View, c: V3, dress: usize, body: u8, face: f32) -> Stage {
    let mut s = Stage {
        look: c,
        ..Stage::default()
    };
    for i in 0..30u8 {
        let (hair, skin) = (i % 6, i / 6);
        let p = c + V3::new(
            f32::from(hair) * 1.5 - 3.75,
            0.0,
            f32::from(skin) * 1.9 - 3.0,
        );
        let o = set(dress).on(body, hair, skin);
        s.add(v, Kind::Warden(o), p, face, vec![]);
    }
    s
}
pub fn cloaks(v: &mut View, c: V3, dress: usize, face: f32) -> Stage {
    let mut s = Stage {
        look: c,
        ..Stage::default()
    };
    for i in 0..8u8 {
        let p = c + V3::new((f32::from(i) - 3.5) * 1.6, 0.0, 0.5);
        let mut o = set(dress).on(i / 4, i % 4, i % 5);
        o.cloak = i % 4;
        let turn = if i % 2 == 0 { face } else { -face - 0.3 };
        s.add(v, Kind::Warden(o), p, turn, vec![]);
    }
    s
}
