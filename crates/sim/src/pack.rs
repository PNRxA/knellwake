//! How a pack comes in the open: not one by one, but together. Those who wake first gather out of
//! reach, on two sides, one or two run round to cut off the way back; then all come at once.

use knell_protocol::{Act, ServerMsg};

use crate::content::{Content, Mind};
use crate::foe::Prey;
use crate::geom::V2;
use crate::run::{Run, Scope, Stage};

/// They gather at this distance from whom they are after.
const RING: f32 = 8.0;
/// For so many seconds at most.
const GATHERS: f32 = 2.6;
/// So many of ten have to be there before they come.
const READY: usize = 7;
/// Whoever is attacked or run into does not wait for the others.
const CLOSE: f32 = 3.2;
/// How often a pack calls the next one, how near that has to be, and when it hears it.
const CALLS: f32 = 0.12;
const HEARD: f32 = 34.0;
const ANSWERS: f32 = 1.6;
/// Awake at once: so many, and so many more for each player.
const AWAKE: usize = 12;
const EACH: usize = 7;

/// A pack that is gathering.
#[derive(Debug, Clone, Copy)]
pub struct Gather {
    pub group: usize,
    since: f32,
}

impl Run {
    /// Whether no more should wake just now.
    pub(crate) fn crowded(&self) -> bool {
        let up = self.foes.iter().filter(|f| f.awake && !f.friend).count();
        up >= AWAKE + EACH * self.crowd
    }

    /// A pack has woken.
    pub(crate) fn roused(&mut self, c: &Content, group: usize) {
        let def = &c.areas[self.area].def;
        if !def.groups.get(group).is_some_and(|g| g.pack) {
            return;
        }
        self.gathers.push(Gather { group, since: 0.0 });
        if self.rng.unit() >= CALLS || self.crowded() {
            return;
        }
        // Now and then it calls for help.
        let middle = |g: usize| crate::geom::v2(def.groups[g].zone[0], def.groups[g].zone[1]);
        let from = middle(group);
        let sleeps = |g: &usize| {
            let up = self.foes.iter().any(|f| f.group == *g && f.awake);
            *g != group && def.groups[*g].pack && self.stages[*g] != Stage::Cleared && !up
        };
        let near = (0..def.groups.len())
            .filter(sleeps)
            .map(|g| (middle(g).dist(from), g))
            .filter(|(d, _)| *d < HEARD)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, g)) = near {
            self.called.push((g, ANSWERS));
            self.out
                .push((Scope::Area, ServerMsg::Called { pos: from.into() }));
        }
    }

    pub(crate) fn packs(&mut self, c: &Content, dt: f32, prey: &[Option<Prey>; 8]) {
        let mut answers = vec![];
        self.called.retain_mut(|(g, left)| {
            *left -= dt;
            if *left <= 0.0 {
                answers.push(*g);
            }
            *left > 0.0
        });
        for g in answers {
            if self.stages[g] == Stage::Waiting {
                let wave = &c.areas[self.area].def.groups[g].waves[0];
                self.stages[g] = Stage::Fighting(1);
                self.spawn(c, g, wave, self.crowd, false);
            }
            self.wake(c, g);
        }
        let mut all = std::mem::take(&mut self.gathers);
        all.retain_mut(|g| {
            g.since += dt;
            self.gather(c, g, prey)
        });
        self.gathers = all;
    }

    /// `false`: they come now.
    fn gather(&mut self, c: &Content, g: &Gather, prey: &[Option<Prey>; 8]) -> bool {
        let mine = |f: &&mut crate::foe::Foe| f.group == g.group && f.awake;
        let (mut n, mut middle) = (0, V2::ZERO);
        for f in self.foes.iter_mut().filter(mine) {
            (n, middle) = (n + 1, middle + f.pos);
        }
        let middle = middle * (1.0 / n.max(1) as f32);
        let all = prey.iter().flatten();
        let target = all.min_by(|a, b| a.pos.dist(middle).total_cmp(&b.pos.dist(middle)));
        let release = |run: &mut Run| {
            for f in run.foes.iter_mut().filter(mine) {
                f.slot = None;
            }
            false
        };
        // (Few do not need a plan.)
        let Some(p) = target.filter(|_| n >= 4 && g.since < GATHERS) else {
            return release(self);
        };
        let from = (middle - p.pos).unit();
        let area = &c.areas[self.area];
        let cutters = if n >= 7 { 2 } else { 1 };
        let mut cut = 0;
        let mut there = 0;
        let mut near = false;
        for (i, f) in self.foes.iter_mut().filter(mine).enumerate() {
            let d = &c.foes[f.def];
            let keeps = d
                .mind
                .iter()
                .any(|m| matches!(m, Mind::Keep { .. } | Mind::Tend { .. }));
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let turn = if keeps {
                0.15 * side
            } else if cut < cutters && d.speed >= 2.6 {
                // The way back.
                cut += 1;
                2.3 * side
            } else {
                // Two wings, each a little deep.
                (0.55 + 0.16 * (i / 2 % 4) as f32) * side
            };
            let far = RING + if keeps { 1.5 } else { (i % 3) as f32 * 0.7 };
            let slot = p.pos + V2::from_angle(from.angle() + turn) * far;
            let slot = area.ground.free(slot, d.radius + 0.1, self.open);
            near |= f.pos.dist(p.pos) < CLOSE || f.act == Act::Stagger;
            there += usize::from(f.pos.dist(slot) < 2.0);
            f.slot = Some(slot);
        }
        if near || there * 10 >= n * READY {
            return release(self);
        }
        true
    }
}
