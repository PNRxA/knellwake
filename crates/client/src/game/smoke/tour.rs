//! From waystone to waystone through all areas: how long each way through the dark is, and what its frames are made of.
//! `GATES=1`: on foot through every gate and door instead, as most people go: nothing is chosen beforehand, and what is behind
//! it can only be prepared while they come near. `scripts/smoke.sh tour`. (With a renderer in software: only our own part says something about real machines.)

use super::super::Game;
use super::super::menus::Do;
use super::Smoke;
use godot::prelude::*;
use knell_protocol::ClientMsg;
use knell_sim::{Content, ExitDef, Hero, Input, Mirror, V2, v2};

/// So long somebody looks at the list before they choose.
const LOOKS: f32 = 1.5;
/// ms; longer than this is reported as too long.
const MOST: u128 = 1000;

#[derive(Default)]
pub struct Tour {
    n: usize,
    t: f32,
    asked: bool,
    slow: Vec<String>,
}

/// On foot through all of them, each from the nearest place where somebody can have come in.
#[derive(Default)]
pub struct Gates {
    n: usize,
    /// since the last gate, or the last waystone
    t: f32,
    asked: bool,
    /// for how long what is behind it could be prepared: since it was near enough for that
    near: Option<f32>,
    /// where to, and which way that is from here
    to: Option<V2>,
    way: V2,
    look_in: f32,
    slow: Vec<String>,
    least: Option<(f32, String)>,
}

impl Gates {
    pub fn input(&mut self, c: &Content, h: &Hero, m: &Mirror) -> Option<Input> {
        let to = self.to?;
        self.look_in -= 1.0 / 60.0;
        if self.look_in <= 0.0 {
            self.look_in = 0.2;
            let a = c.area(m.area.area)?;
            let way = a.ground.flow(to, m.area.open, 400.0).next(h.pos);
            self.way = way.unwrap_or((to - h.pos).unit());
        }
        Some(Input {
            go: self.way,
            aim: h.pos + self.way * 3.0,
            ..Input::default()
        })
    }
}

/// All of the released acts that lead somewhere, in an order in which one can go through them: into a side room and out again,
/// and on last of all.
fn gates(g: &Game) -> Vec<(u8, usize)> {
    let mut out: Vec<(u8, usize)> = vec![];
    let c = &g.content;
    let open = |e: &ExitDef| g.built.contains(&e.to) && c.leads(&e.to).is_some();
    let stone = |key: &str| {
        c.area_by_key(key)
            .is_some_and(|a| !a.def.waypoints.is_empty())
    };
    for a in c
        .areas
        .iter()
        .filter(|a| stone(&a.def.key) && g.built.contains(&a.def.key))
    {
        for (i, e) in a.def.exits.iter().enumerate().filter(|(_, e)| open(e)) {
            out.push((a.def.id, i));
            if let Some(room) = c.area_by_key(&e.to).filter(|b| !stone(&b.def.key)) {
                let back = room.def.exits.iter().position(open);
                out.extend(back.map(|i| (room.def.id, i)));
            }
        }
    }
    out
}

impl Smoke {
    pub(super) fn gates(&mut self, g: &mut Game, dt: f32) {
        /// As far as `Game` looks ahead.
        const NEAR: f32 = 50.0;
        let Some(mut x) = self.gates.take() else {
            return;
        };
        let c = g.content.clone();
        let all = gates(g);
        let Some(&(area, exit)) = all.get(x.n) else {
            let s = format!(
                "{} gates; longer than {MOST} ms: {:?}; the shortest time to prepare one: {:?}",
                x.n, x.slow, x.least
            );
            return self.end(g, Ok(s));
        };
        let Some((from, r)) = c.area(area).zip(g.run.as_ref()) else {
            return self.end(g, Err("the game is over".into()));
        };
        let e = &from.def.exits[exit];
        let at = v2(e.at[0], e.at[1]);
        let here = r.session.mirror.area.area;
        let pos = r.hero.pos;
        x.t += dt;
        let name = format!("{} to {}", from.def.key, e.to);
        if x.t > 90.0 {
            return self.end(
                g,
                Err(format!(
                    "{name}: not through after 90 s, at {pos:?} in {here}"
                )),
            );
        }
        let quiet = g.going.is_none() && g.hud.dark <= 0.0;
        if x.asked {
            let there = c.area_by_key(&e.to).is_some_and(|b| b.def.id == here);
            if let Some((_, load, Some(took))) = g.loaded.filter(|_| there) {
                let took = took.as_millis();
                let ahead = x.near.unwrap_or(0.0);
                // (The rest is the engine and its renderer, here one in software.)
                let own: u128 = self.frames.iter().map(|f| f.2).sum();
                let n = self.frames.len();
                godot_print!(
                    "SMOKE: gate {name}: {took} ms in {n} frames, {own} ms of all this our own, of which loading {} ms and the ground {} ms; prepared for {ahead:.1} s or a little more",
                    load.as_millis(),
                    g.view.area.as_ref().map_or(0, |a| a.waited().as_millis())
                );
                if took > MOST {
                    x.slow.push(format!("{name} {took} ms"));
                }
                if x.least.as_ref().is_none_or(|l| ahead < l.0) {
                    x.least = Some((ahead, name));
                }
                self.frames.clear();
                x = Gates {
                    n: x.n + 1,
                    slow: x.slow,
                    least: x.least,
                    ..Gates::default()
                };
            } else if there && g.loaded.is_none() {
                return self.end(g, Err(format!("{name}: nothing was loaded")));
            }
        } else if quiet && (here != area || x.to.is_none()) {
            // (From where somebody has just come in, if that is not far; otherwise from the nearest waystone.)
            let near = |p: V2| p.dist(at);
            let stones = from.def.waypoints.iter().enumerate();
            let stone = stones.min_by(|a, b| near(a.1.at).total_cmp(&near(b.1.at)));
            if here == area
                && (near(pos) < 60.0 || stone.is_none_or(|s| near(s.1.at) > near(pos) - 5.0))
            {
                x.to = Some(at);
            } else if let Some((way, _)) = stone
                && x.t > 0.5
            {
                g.act(Do::Travel(area, way as u8));
                x.t = 0.0;
            }
        } else if here == area && x.to.is_some() {
            if pos.dist(at) < NEAR {
                x.near = Some(x.near.unwrap_or(0.0) + dt);
            }
            // (A bot has to say that it wants through.)
            if quiet && pos.dist(at) < e.at[2] + 1.2 {
                g.loaded = None;
                self.frames.clear();
                g.going = Some((0.0, ClientMsg::Exit { exit: exit as u8 }));
                (x.asked, x.to) = (true, None);
            }
        }
        self.gates = Some(x);
    }

    pub(super) fn tour(&mut self, g: &mut Game, dt: f32) {
        let Some(mut x) = self.tour.take() else {
            return;
        };
        x.t += dt;
        // (All areas with a waystone, twice: the second time everything has been drawn before.)
        let c = g.content.clone();
        let built = |k: &String| g.built.contains(k);
        let all = c.areas.iter().filter(|a| built(&a.def.key));
        let all: Vec<_> = all.filter(|a| !a.def.waypoints.is_empty()).collect();
        let Some(a) = all
            .get(x.n % all.len().max(1))
            .filter(|_| x.n < all.len() * 2)
        else {
            let s = format!("{} ways; longer than {MOST} ms: {:?}", x.n, x.slow);
            return self.end(g, Ok(s));
        };
        let here = g.run.as_ref().map(|r| r.session.mirror.area.area);
        if !x.asked {
            g.act(Do::Ahead(a.def.id, 0));
            if x.t > LOOKS {
                g.loaded = None;
                self.frames.clear();
                g.act(Do::Travel(a.def.id, 0));
                (x.asked, x.t) = (true, 0.0);
            }
        } else if let Some((_, load, Some(took))) = g.loaded.filter(|_| here == Some(a.def.id)) {
            let took = took.as_millis();
            let frames = std::mem::take(&mut self.frames);
            let frames: Vec<String> = frames
                .iter()
                .map(|(all, world, own)| format!("{all}/{world}/{own}"))
                .collect();
            let key = &a.def.key;
            godot_print!(
                "SMOKE: to {key}, time {}: {took} ms, of which loading {} ms and the ground {} ms; frames, ms in all/to the figures/all of our own: {}",
                x.n / all.len() + 1,
                load.as_millis(),
                g.view.area.as_ref().map_or(0, |a| a.waited().as_millis()),
                frames.join(" ")
            );
            if took > MOST {
                x.slow.push(format!("{key} {took} ms"));
            }
            x = Tour {
                n: x.n + 1,
                slow: x.slow,
                ..Tour::default()
            };
        } else if x.t > 60.0 {
            let near = Self::awake(g);
            let s = format!(
                "no way to {} within a minute, now in {here:?}; awake there: {near:?}",
                a.def.key
            );
            return self.end(g, Err(s));
        } else if x.t > 8.0 && here == Some(a.def.id) && g.going.is_none() && g.loaded.is_none() {
            // Already there: nothing to load.
            godot_print!("SMOKE: to {}: was there already", a.def.key);
            x = Tour {
                n: x.n + 1,
                slow: x.slow,
                ..Tour::default()
            };
        }
        self.tour = Some(x);
    }

    /// Who is awake in this area: kind, place, and how far from the hero.
    fn awake(g: &Game) -> Vec<(u8, V2, f32)> {
        let Some(r) = &g.run else { return vec![] };
        let all = r.session.mirror.foes.values().filter(|f| !f.is_calm());
        all.map(|f| (f.snap.kind, f.pos, f.pos.dist(r.hero.pos)))
            .collect()
    }

    /// Every waystone burns for whoever goes on this tour.
    /// (On foot all that is in the way has been done, too.)
    pub(super) fn all_ways(g: &Game, on_foot: bool) -> Result<(), String> {
        let crate::logic::saves::Place::Taken(mut w) = g.saves.load(0) else {
            return Err("nobody to travel".into());
        };
        let all = g
            .content
            .areas
            .iter()
            .filter(|a| g.built.contains(&a.def.key));
        w.save.ways = all
            .map(|a| (a.def.id, (1 << a.def.waypoints.len()) - 1))
            .collect();
        // (And nobody lies in wait beside it: with enemies near one can't go on. All others are there, and are drawn.)
        for a in g.content.areas.iter().map(|a| &a.def) {
            let stone = a.waypoints.first().map_or(v2(0.0, 0.0), |w| w.at);
            let near =
                |z: &[f32; 3]| on_foot || (z[0] - stone.x).hypot(z[1] - stone.z) < z[2] + 30.0;
            let beside = a.groups.iter().enumerate().filter(|(_, g)| near(&g.zone));
            let bits = beside.fold(0u32, |b, (i, _)| b | 1 << i);
            if bits != 0 {
                w.save.quiet.push((0, a.id, bits));
            }
        }
        if on_foot {
            for a in g.content.areas.iter().map(|a| &a.def) {
                for e in &a.events {
                    w.save.story.insert(format!("{}/{}", a.key, e.key), 0);
                }
            }
        }
        g.saves.store(0, &w)
    }
}
