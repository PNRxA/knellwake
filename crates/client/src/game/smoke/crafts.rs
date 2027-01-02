//! Every skill and every variant once, in a real fight: for pictures, a film, and to see that nothing about them breaks.
//! `--crafts=1`: all of them; `--crafts=7:0,7:3`: only these; `--nodes=39,40`: with this of the tree. Nobody dies of it: whoever shows them is never down.

use godot::prelude::godot_print;
use knell_sim::{Content, FoeView, Hero, Input, Mirror, V2};

use super::super::Game;

#[derive(Default)]
pub struct Bout {
    list: Vec<(u8, u8)>,
    nodes: Vec<u8>,
    at: usize,
    /// Seconds since this one was begun, or `None`: it is still waiting for somebody.
    since: Option<f32>,
    waits: f32,
    /// It is in the slot, and ready.
    laid: bool,
    pub over: bool,
    /// A picture of this moment is wanted, by this name.
    pub shot: Option<String>,
    /// Just before and while it is taken.
    pub near: bool,
}

/// So long one watches what comes of it.
fn long(h: &Hero) -> f32 {
    let own = &h.kit.skills[0].own;
    if own.stands.is_some() || own.ribbon.is_some() {
        6.5
    } else if own.held || own.later > 0.0 {
        4.0
    } else {
        2.6
    }
}

/// When there is something to be seen of it, in seconds since the button.
fn moments(h: &Hero) -> [f32; 3] {
    let own = &h.kit.skills[0].own;
    if own.stands.is_some() || own.ribbon.is_some() {
        [0.5, 1.6, 4.2]
    } else if own.later > 0.0 {
        [0.9, 1.36, 1.5]
    } else if own.gathers.is_some() {
        [0.8, 1.42, 1.55]
    } else if own.held || own.again > 0.0 {
        [0.32, 0.8, 1.3]
    } else {
        [0.22, 0.34, 0.5]
    }
}

impl Bout {
    pub fn new(list: &str, nodes: &str) -> Self {
        let one = |s: &str| {
            let (a, b) = s.split_once(':')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        };
        let some: Vec<_> = list.split(',').filter_map(one).collect();
        let all = (1..=9).flat_map(|s| (0..=3).map(move |w| (s, w)));
        Self {
            nodes: nodes.split(',').filter_map(|n| n.parse().ok()).collect(),
            list: if some.is_empty() { all.collect() } else { some },
            ..Default::default()
        }
    }

    /// Before each frame: the next one is put into the slot.
    pub fn step(&mut self, g: &mut Game, t: f32, dt: f32) {
        let Some(r) = &mut g.run else { return };
        let h = &mut r.hero;
        if h.save.sheet.level < 20 {
            h.save.sheet.level = 20;
        }
        // (Weak enough that somebody is left to show the next one on.)
        // (And without relics, and of the tree only what was asked for, or one would see what those do.)
        let relics = h.save.worn.iter().any(|i| i.relic != 0);
        if relics || h.save.learned != self.nodes {
            h.save.worn.retain(|i| i.relic == 0);
            h.save.learned.clone_from(&self.nodes);
            h.dress();
            self.laid &= self.since.is_some();
        }
        if self.since.is_some() {
            h.stats.power = 24.0;
        } else if h.stats.power <= 24.0 {
            h.dress();
            h.save.skills.slots[1..].fill(0);
        }
        h.hp = h.stats.hp;
        h.bowl = 0.0;
        self.waits += dt;
        if let Some(s) = &mut self.since {
            let before = *s;
            *s += dt;
            let now = moments(h);
            let now = now.iter().position(|m| before < *m && *s >= *m);
            let s = *s;
            self.near = moments(h)
                .iter()
                .any(|m| (*m - 0.15..*m + 0.04).contains(&s));
            if let (Some(k), Some((id, way))) = (now, self.list.get(self.at)) {
                self.shot = Some(format!("craft_{id}_{way}_{k}"));
            }
            if s < long(h) {
                return;
            }
            (self.since, self.laid, self.waits) = (None, false, 0.0);
            self.at += 1;
        }
        let Some(&(id, way)) = self.list.get(self.at) else {
            self.over = true;
            return;
        };
        if !self.laid {
            let s = &mut h.save.skills;
            s.slots = [id, 0, 0, 0];
            s.ways = vec![(id, way)];
            h.dress();
            h.save.skills.slots = [id, 0, 0, 0];
            (h.cooldowns, h.stock) = ([0.0; 4], [1 + h.kit.skills[0].charges, 0, 0, 0]);
            self.laid = true;
        }
        if h.act.skill_id().is_some() && self.since.is_none() {
            let s = g.content.hero.skill(id);
            let name = s.map_or("", |s| match way {
                0 => s.name(),
                w => &s.ways[usize::from(w) - 1].name,
            });
            godot_print!("CRAFT {t:.2} {id}:{way} {name}");
            self.since = Some(0.0);
        }
    }

    pub fn input(&self, c: &Content, h: &Hero, m: &Mirror, bot: Input) -> Input {
        let up = |f: &&FoeView| f.can_be_hit() && !f.is_calm();
        let near = m.foes.values().filter(up);
        let near = near.min_by(|a, b| a.pos.dist(h.pos).total_cmp(&b.pos.dist(h.pos)));
        let own = &h.kit.skills[0].own;
        if let Some(t) = self.since {
            let aim = near.map_or(h.pos + V2::from_angle(h.face) * 3.0, |f| f.pos);
            // (What works by itself or remembers blows is helped along with the blade.)
            let helps = own.ribbon.is_some() && t > 0.6;
            let to = aim - h.pos;
            // A second candle on the other side: they stand in the fire between the two.
            if own.stands.is_some_and(|s| s.links > 0.0) && (0.9..1.0).contains(&t) {
                return Input {
                    aim: h.pos + to.unit() * 1.5 - to.unit().side() * 2.8,
                    skill: Some(0),
                    ..Input::default()
                };
            }
            let go = helps && to.len() > 1.6;
            return Input {
                aim,
                go: if go { to.unit() } else { V2::ZERO },
                attack: helps && !go,
                keep: [own.held && t < 2.2, false, false, false],
                ..Input::default()
            };
        }
        let many = m.foes.values().filter(up);
        let many = many.filter(|f| f.pos.dist(h.pos) < 5.0).count();
        // (Not more than one can see.)
        if many > 6 {
            return Input {
                drink: false,
                ..bot
            };
        }
        let enough = many >= 3 || self.waits > 8.0 && many >= 2 || self.waits > 16.0 && many >= 1;
        let far = near.is_some_and(|f| f.pos.dist(h.pos) > 1.8) || self.waits > 6.0;
        // A lid waits for somebody who strikes.
        let soon = m.threats.iter().any(|t| {
            let left = f64::from(t.lands) - m.now;
            let hits = knell_sim::attack_def(c, t.kind, t.attack).is_some_and(|d| {
                (0..4).any(|i| {
                    let at = d.active * i as f32 / 3.0;
                    d.touches(t.from, t.dir, &t.marks, at, h.pos, 0.3)
                })
            });
            hits && (0.0..380.0).contains(&left)
        });
        let now = if own.guards.is_some() {
            soon
        } else {
            enough && far
        };
        if let Some(f) = near.filter(|_| now) {
            let to = (f.pos - h.pos).unit();
            let two = own.stands.is_some_and(|s| s.links > 0.0);
            return Input {
                aim: if two {
                    h.pos + to * 1.5 + to.side() * 2.8
                } else {
                    f.pos
                },
                skill: Some(0),
                keep: [own.held, false, false, false],
                ..Input::default()
            };
        }
        // On to somebody, and let them come.
        let waits = many >= 1 && self.waits < 20.0;
        Input {
            go: if waits { V2::ZERO } else { bot.go },
            aim: bot.aim,
            attack: self.waits > 20.0 && bot.attack,
            ..Input::default()
        }
    }
}
