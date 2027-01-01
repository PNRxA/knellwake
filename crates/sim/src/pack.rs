//! How a pack comes in the open: not one by one, but together. Those who wake first gather out of
//! reach, on two sides, one or two run round to cut off the way back; then all come at once.
//! And what else concerns a group as a whole: runners, holes they climb out of, choirs.

use knell_protocol::{Act, ServerMsg};

use crate::content::{Area, Content, Mind, Strike};
use crate::foe::Prey;
use crate::geom::V2;
use crate::place::NOBODY;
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
        // (What belongs to the place does not count: it may be many.)
        let up = self.foes.iter();
        let up = up.filter(|f| f.awake && f.group != NOBODY).count();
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
        let crowd = self.crowd;
        let mut behind = false;
        for (i, f) in self.foes.iter_mut().filter(mine).enumerate() {
            let d = &c.foes[f.def];
            let keeps = d
                .mind
                .iter()
                .any(|m| matches!(m, Mind::Keep { .. } | Mind::Tend { .. }));
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let cuts = !keeps && cut < cutters && d.speed >= 2.6;
            let turn = if keeps {
                0.15 * side
            } else if cuts {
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
            behind |= cuts && f.pos.dist(slot) < 2.0;
            f.slot = Some(slot);
        }
        // (A large pack is soon together: it waits for those who go round.)
        let behind = behind || cut == 0 || crowd < 2;
        if near || behind && there * 10 >= n * READY {
            return release(self);
        }
        true
    }
}

/// A runner is there when it is as near as this.
const THERE: f32 = 4.0;
/// One who has given the alarm and is as far away as this is not seen again.
const GONE: f32 = 26.0;
/// How far it looks for somebody to wake.
const LOOKS: f32 = 70.0;

impl Run {
    /// Those who run to wake others.
    pub(crate) fn runners(&mut self, c: &Content, area: &Area, prey: &[Option<Prey>; 8]) {
        self.runs
            .retain(|id, _| self.foes.iter().any(|f| f.id == *id));
        let middle = |g: usize| {
            let z = area.def.groups[g].zone;
            crate::geom::v2(z[0], z[1])
        };
        let mut away = vec![];
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            let d = &c.foes[f.def];
            let runs = f.has(d, |m| matches!(m, Mind::Runs {}));
            if !runs || !f.awake || f.act != Act::Move {
                continue;
            }
            let (id, pos, mine, called) = (f.id, f.pos, f.group, f.filled > 0.0);
            let sleeps = |g: usize| {
                let up = self.foes.iter().any(|f| f.group == g && f.awake);
                g != mine && self.stages[g] != Stage::Cleared && !up
            };
            let known = self.runs.get(&id).is_some_and(|e| sleeps(e.0));
            if !known && !called {
                let near = (0..area.def.groups.len())
                    .filter(|g| sleeps(*g) && middle(*g).dist(pos) < LOOKS)
                    .min_by(|a, b| middle(*a).dist(pos).total_cmp(&middle(*b).dist(pos)));
                match near {
                    Some(g) => {
                        let way = area.ground.flow(middle(g), self.open, LOOKS * 2.0);
                        self.runs.insert(id, (g, way));
                    }
                    None => {
                        self.runs.remove(&id);
                        self.foes[i].filled = 1.0;
                    }
                }
            }
            let hunter = prey.iter().flatten().map(|p| p.pos);
            let hunter = hunter.min_by(|a, b| a.dist(pos).total_cmp(&b.dist(pos)));
            let f = &mut self.foes[i];
            if called {
                // It has done what it could: nobody has to hunt it down to be done here.
                f.group = crate::place::NOBODY;
                if hunter.is_none_or(|h| h.dist(pos) > GONE) {
                    away.push(id);
                }
            }
            f.slot = match self.runs.get(&id).filter(|_| !called) {
                Some((_, way)) if way.distance(pos).is_some_and(|d| d < THERE) => {
                    let mut all = d.attacks.iter();
                    let alarm = all.position(|a| matches!(a.strike, Strike::Alarm { .. }));
                    (f.order, f.filled) = (alarm.map(|k| (k, pos)), 1.0);
                    None
                }
                Some((_, way)) => way.next(pos).map(|d| pos + d * 1.5),
                // (Nobody left to wake: away.)
                None => hunter.filter(|h| h.dist(pos) < 9.0).map(|h| {
                    let off = pos + (pos - h).unit() * 3.0;
                    area.ground.free(off, 0.5, self.open)
                }),
            };
        }
        self.foes.retain(|f| !away.contains(&f.id));
    }

    /// Somebody makes a noise: all around wake, however many are awake already.
    pub(crate) fn alarm(&mut self, c: &Content, pos: V2, radius: f32) {
        self.out
            .push((Scope::Area, ServerMsg::Called { pos: pos.into() }));
        let groups = &c.areas[self.area].def.groups;
        for (g, def) in groups.iter().enumerate() {
            let middle = crate::geom::v2(def.zone[0], def.zone[1]);
            if middle.dist(pos) > radius || self.stages[g] == Stage::Cleared {
                continue;
            }
            if self.stages[g] == Stage::Waiting {
                self.stages[g] = Stage::Fighting(1);
                self.spawn(c, g, &def.waves[0], self.crowd, false);
            }
            self.wake(c, g);
        }
    }

    /// Whoever was thrown or shoved into a gap that no warden fits into, behind shelves or graves, comes out of it again:
    /// nobody could ever clear that group.
    pub(crate) fn walled_in(
        &mut self,
        c: &Content,
        area: &Area,
        dt: f32,
        prey: &[Option<Prey>; 8],
    ) {
        const WAITS: f32 = 3.0;
        for f in &mut self.foes {
            let d = &c.foes[f.def];
            let walks = d.speed > 0.0 && !d.flies && !d.thing && !d.is_boss();
            let to = f
                .target
                .and_then(|t| Some((prey[t].as_ref()?, self.flows[t].as_ref()?)));
            let Some((p, way)) = to.filter(|_| walks && f.awake && f.act == Act::Move) else {
                f.walled = 0.0;
                continue;
            };
            let near = p.pos.dist(f.pos) < 20.0;
            let shut = near
                && way.distance(f.pos).is_none()
                && area.ground.clearance(f.pos, self.open) < c.hero.radius;
            f.walled = if shut { f.walled + dt } else { 0.0 };
            if f.walled < WAITS {
                continue;
            }
            let around = (1..=24).flat_map(|k| {
                (0..16).map(move |i| {
                    V2::from_angle(i as f32 * std::f32::consts::TAU / 16.0) * (k as f32 * 0.25)
                })
            });
            let mut around = around.map(|off| f.pos + off);
            let free = around.find(|q| {
                area.ground.clearance(*q, self.open) >= c.hero.radius && way.distance(*q).is_some()
            });
            if let Some(q) = free {
                (f.pos, f.walled) = (q, 0.0);
            }
        }
    }

    /// Holes in the ground are closed by whoever stands in them.
    pub(crate) fn holes(&mut self, c: &Content, dt: f32, prey: &[Option<Prey>; 8]) {
        let mut shut = vec![];
        for f in &mut self.foes {
            let d = &c.foes[f.def];
            if d.closes <= 0.0 {
                continue;
            }
            let in_it = |p: &Prey| p.pos.dist(f.pos) < d.radius + 0.4;
            let by = if prey.iter().flatten().any(in_it) {
                dt
            } else {
                -dt
            };
            f.filled = (f.filled + by).max(0.0);
            if f.filled > d.closes {
                shut.push(f.id);
            }
        }
        for id in shut {
            if let Some(i) = self.foes.iter().position(|f| f.id == id) {
                self.die(c, i, None);
            }
        }
    }

    /// Whether enough of them sing that nobody in the group of number `i` can die.
    pub(crate) fn sung(&self, c: &Content, i: usize) -> bool {
        let group = self.foes[i].group;
        let (mut sing, mut needed) = (0, 0);
        for f in self.foes.iter().filter(|f| f.group == group && f.awake) {
            let d = &c.foes[f.def];
            if d.choir > 0 && !matches!(f.act, Act::Stagger | Act::Rise | Act::Hidden) {
                (sing, needed) = (sing + 1, d.choir);
            }
        }
        group != crate::place::NOBODY && sing > 0 && sing >= needed
    }
}
