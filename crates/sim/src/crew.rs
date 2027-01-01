//! Those who belong together by more than a group: a crew in a boat that is not there any more, and
//! whoever hangs on a rope.

use knell_protocol::{Act, EnemyId, PlayerId, ServerMsg};

use crate::content::{Area, Content, Mind};
use crate::foe::Prey;
use crate::geom::{V2, turn};
use crate::run::{Run, Scope};

/// So many sit in one boat, and with fewer than so many nobody counts any more.
const BENCHES: usize = 8;
const LEAST: usize = 5;
/// Seconds from count to count. The boat goes first, then the left side strikes, then the right.
const COUNT: f32 = 3.6;
const PULLS: f32 = 0.9;
const LEFT: f32 = 1.0;
const RIGHT: f32 = 2.2;
/// Metres it goes with each count; radians a second it turns.
const FAR: f32 = 2.9;
const TURNS: f32 = 0.55;
/// They strike when somebody is so near; each third time all of them ram.
const NEAR: f32 = 6.5;
const RAMS: u32 = 3;
/// So long nobody knows the count when two of them are off balance at once.
const LOST: f32 = 6.0;
/// Whoever hangs on his own buoy lies there for so long after a Pouring.
pub(crate) const DOWN: f32 = 5.0;

#[derive(Debug, Clone, Default)]
pub struct Crew {
    pos: V2,
    dir: f32,
    clock: f32,
    counts: u32,
    lost: f32,
}

impl Run {
    /// Rows, all together.
    pub(crate) fn row(&mut self, c: &Content, area: &Area, dt: f32, prey: &[Option<Prey>; 8]) {
        let sits = |f: &crate::foe::Foe| {
            f.awake && f.has(&c.foes[f.def], |m| matches!(m, Mind::Row {})) && f.act != Act::Hidden
        };
        let mut boats: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
        for (i, f) in self.foes.iter().enumerate().filter(|(_, f)| sits(f)) {
            boats.entry(f.group).or_default().push(i);
        }
        let mut old = std::mem::take(&mut self.crews);
        for (group, all) in boats {
            for (n, crew) in all.chunks(BENCHES).enumerate() {
                let mut boat = old.remove(&(group, n)).unwrap_or_default();
                self.boat(c, area, dt, prey, crew, &mut boat);
                self.crews.insert((group, n), boat);
            }
        }
    }

    fn boat(
        &mut self,
        c: &Content,
        area: &Area,
        dt: f32,
        prey: &[Option<Prey>; 8],
        crew: &[usize],
        b: &mut Crew,
    ) {
        let n = crew.len() as f32;
        let sum = crew.iter().map(|i| self.foes[*i].pos);
        let middle = sum.fold(V2::ZERO, |a, p| a + p) * (1.0 / n);
        let near = prey.iter().flatten().map(|p| p.pos);
        let near = near.min_by(|x, y| x.dist(middle).total_cmp(&y.dist(middle)));
        let falls = crew.iter().filter(|i| self.foes[**i].act == Act::Stagger);
        b.lost = (b.lost - dt).max(0.0);
        if falls.count() >= 2 || crew.len() < LEAST {
            b.lost = LOST;
        }
        let Some(goal) = near.filter(|_| b.lost <= 0.0) else {
            for i in crew {
                self.foes[*i].seat = None;
            }
            (b.clock, b.pos) = (0.0, middle);
            b.dir = near.map_or(b.dir, |p| (p - middle).angle());
            return;
        };
        if b.pos == V2::ZERO {
            (b.pos, b.dir) = (middle, (goal - middle).angle());
        }
        let (was, off) = (b.clock, goal - b.pos);
        b.clock += dt;
        b.dir += turn(b.dir, off.angle()).clamp(-TURNS * dt, TURNS * dt);
        let ahead = V2::from_angle(b.dir);
        if b.clock < PULLS && off.len() > 1.6 {
            // (Round corners, like everybody.)
            let seat = prey.iter().position(|p| p.is_some_and(|p| p.pos == goal));
            let way = seat.and_then(|s| self.flows[s].as_ref()?.next(b.pos));
            let clear = area.ground.clear(b.pos, goal, 1.0, self.open);
            let way = if clear { ahead } else { way.unwrap_or(ahead) };
            b.dir += turn(b.dir, way.angle()).clamp(-TURNS * dt, TURNS * dt);
            let by = way * (FAR / PULLS * dt);
            b.pos = area.ground.slide(b.pos, by, 1.0, self.open);
        }
        let comes = |t: f32| was < t && b.clock >= t;
        let rams = (b.counts + 1).is_multiple_of(RAMS)
            && off.unit().dot(ahead) > 0.8
            && (2.0..8.0).contains(&off.len());
        let side = ahead.side();
        for (k, i) in crew.iter().enumerate() {
            let left = if k % 2 == 0 { -1.0 } else { 1.0 };
            let seat = b.pos + side * (left * 0.9) + ahead * (1.65 - (k / 2) as f32 * 1.1);
            let f = &mut self.foes[*i];
            f.seat = Some((seat, b.dir));
            let time = if left < 0.0 { LEFT } else { RIGHT };
            let (key, goal) = if rams {
                ("ram", f.pos + ahead * 5.0)
            } else {
                ("stroke", f.pos + side * (left * 3.0))
            };
            let now = if rams { comes(LEFT) } else { comes(time) };
            if now && off.len() < if rams { 8.0 } else { NEAR } {
                let attacks = &c.foes[f.def].attacks;
                let which = attacks.iter().position(|a| a.key == key);
                f.order = which.map(|i| (i, goal));
            }
        }
        if b.clock >= COUNT {
            (b.clock, b.counts, b.pos) = (0.0, b.counts + 1, middle);
        }
    }

    /// A player says that a rope has caught them, or that they have cut it.
    pub(crate) fn tie(&mut self, c: &Content, seat: usize, enemy: EnemyId, on: bool) {
        let rope = self.foes.iter().find(|f| f.id == enemy);
        let rope = rope.and_then(|f| c.foes[f.def].attacks.iter().find_map(|a| a.ties));
        self.free(seat);
        if let Some(t) = rope.filter(|_| on) {
            self.ties.push((seat, enemy, t.secs));
            self.tell_tie(seat, enemy, true);
        }
    }

    fn free(&mut self, seat: usize) {
        if let Some(i) = self.ties.iter().position(|t| t.0 == seat) {
            let (_, enemy, _) = self.ties.remove(i);
            self.tell_tie(seat, enemy, false);
        }
    }

    fn tell_tie(&mut self, seat: usize, enemy: EnemyId, on: bool) {
        let player = PlayerId(seat as u8);
        let tied = ServerMsg::Tied { player, enemy, on };
        self.out.push((Scope::Area, tied));
    }

    /// Whoever has somebody on his rope is dragged along when they get away faster than he likes.
    pub(crate) fn pulls(&mut self, c: &Content, area: &Area, dt: f32, prey: &[Option<Prey>; 8]) {
        let mut over = vec![];
        for (seat, enemy, left) in &mut self.ties {
            *left -= dt;
            let f = self.foes.iter_mut().find(|f| f.id == *enemy);
            let rope = |f: &&mut crate::foe::Foe| {
                let ties = c.foes[f.def].attacks.iter().find_map(|a| a.ties);
                ties.map(|t| t.length)
            };
            let (Some(p), Some(f)) = (prey[*seat], f) else {
                over.push(*seat);
                continue;
            };
            let length = rope(&f).unwrap_or(0.0);
            if *left <= 0.0 {
                over.push(*seat);
                continue;
            }
            let off = p.pos - f.pos;
            if off.len() > length {
                let by = off.unit() * (off.len() - length);
                f.pos = area
                    .ground
                    .slide(f.pos, by, c.foes[f.def].radius, self.open);
            }
        }
        for seat in over {
            self.free(seat);
        }
        for i in 0..self.foes.len() {
            let id = self.foes[i].id;
            self.foes[i].ties = self.ties.iter().any(|t| t.1 == id);
        }
    }
}
