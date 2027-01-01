//! What a place does by itself: water, clouds, roots, nets. (Fire and wind: `run.rs`, things to do:
//! `errand.rs`.)

use knell_protocol::{Act, EnemyId, PlayerId, ServerMsg};

use crate::cloud::{Cloud, CloudDef};
use crate::content::{Area, Content, FindKind, Mind};
use crate::foe::{Foe, Prey};
use crate::geom::{V2, on_segment, v2};
use crate::run::{Run, Scope};

/// A group for all who belong to none: nobody has to kill them to get on.
pub const NOBODY: usize = usize::MAX;
/// So long a root takes to grow. The way is still open then.
pub const GROWS: f32 = 1.7;
/// Roots do not close on anybody nearer than this.
const SPACE: f32 = 1.1;
/// Clouds that seek look where to go so often.
const AIMS: u32 = 500;
/// A Pouring drives a cloud away for so long, and so fast.
const BLOWN: u32 = 1700;
const BLOWS: f32 = 4.5;
/// Those who seek are scattered for so long.
const SCATTERED: u32 = 5000;
const CLOUDS: usize = 24;
/// m/s of those on their rounds.
const STROLL: f32 = 1.3;

impl Run {
    // ---- Water ---------------------------------------------------------------------------------

    pub fn level(&self, area: &Area, at: u32) -> f32 {
        area.waters.level(f64::from(at), self.shift)
    }

    /// Somebody calls the water.
    pub(crate) fn call_water(&mut self, area: &Area, at: u32, high: bool) {
        // (It is there already, or on its way.)
        let level = self.level(area, at);
        if area.waters.has_tide() && high != (level > 0.5) {
            self.shift = area.waters.call(f64::from(at), self.shift, high);
            self.out.push((Scope::Area, self.tide_msg()));
        }
    }

    pub fn tide_msg(&self) -> ServerMsg {
        ServerMsg::Tide {
            shift: (self.shift * 1000.0) as u32,
        }
    }

    /// The water sinks: those it leaves behind.
    pub(crate) fn water(&mut self, c: &Content, area: &Area, at: u32) {
        let level = self.level(area, at);
        let sinks = self.water_was >= 0.35 && level < 0.35;
        self.water_was = level;
        if !sinks {
            return;
        }
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            let secs = c.foes[f.def].strands;
            if secs > 0.0 && f.awake && !f.untouchable() && area.waters.sand(f.pos) {
                self.unbalance(c, at, i, secs);
            }
        }
    }

    // ---- Clouds --------------------------------------------------------------------------------

    pub(crate) fn cloud(&mut self, c: &Content, at: u32, kind: u8, pos: V2, d: &CloudDef) {
        if self.clouds.len() >= CLOUDS {
            return;
        }
        self.cloud_ids = self.cloud_ids.wrapping_add(1);
        let k = self.hits(c);
        let dir = V2::from_angle(self.rng.range(0.0, std::f32::consts::TAU));
        let new = Cloud {
            id: self.cloud_ids,
            kind,
            pos,
            vel: if d.seeks { V2::ZERO } else { dir * d.speed },
            radius: d.radius,
            at,
            until: at + (d.secs * 1000.0) as u32,
            damage: d.damage * k,
            flash: d.flash * k,
            seeks: None,
            stunned: 0,
        };
        self.out.push((Scope::Area, ServerMsg::Cloud(new.into())));
        let aims = at + AIMS;
        self.clouds.push(Drift {
            cloud: new,
            def: *d,
            turns: if d.seeks { aims } else { u32::MAX },
        });
    }

    pub(crate) fn drift(&mut self, c: &Content, area: &Area, at: u32, prey: &[Option<Prey>; 8]) {
        let now = f64::from(at);
        let mut said = Vec::new();
        for d in &mut self.clouds {
            if at < d.turns {
                continue;
            }
            let pos = d.cloud.pos(now);
            (d.cloud.pos, d.cloud.at) = (pos, at);
            if d.def.seeks {
                let all = prey
                    .iter()
                    .enumerate()
                    .filter_map(|(i, p)| Some((i, p.as_ref()?.pos)));
                let near = all.min_by(|a, b| a.1.dist(pos).total_cmp(&b.1.dist(pos)));
                d.cloud.seeks = near.map(|(i, _)| PlayerId(i as u8));
                d.cloud.vel = near.map_or(V2::ZERO, |(_, p)| (p - pos).unit() * d.def.speed);
                d.turns = at + AIMS;
            } else {
                // The wind of the Pouring is over.
                d.cloud.vel = d.cloud.vel.unit() * d.def.speed;
                d.turns = u32::MAX;
            }
            said.push((Scope::Area, ServerMsg::Cloud(d.cloud.into())));
        }
        self.out.append(&mut said);
        // Fire sets some of them off.
        let lit: Vec<V2> = self
            .foes
            .iter()
            .filter(|f| f.lit.is_some())
            .map(|f| f.pos)
            .collect();
        let burns = |d: &Drift| {
            let p = d.cloud.pos(now);
            let near = |f: &V2| f.dist(p) < d.cloud.radius * 0.8;
            d.def.flash > 0.0
                && (self.fires.hot(&area.stubble, p, at)
                    || lit.iter().any(near)
                    || area.def.flames.iter().any(near)
                    || self.sparks.iter().any(near))
        };
        let off: Vec<u16> = self
            .clouds
            .iter()
            .filter(|d| burns(d))
            .map(|d| d.cloud.id)
            .collect();
        self.sparks.clear();
        for id in off {
            self.flash(c, at, id);
        }
        self.clouds.retain(|d| at < d.cloud.until);
    }

    /// A cloud goes off, and takes those near it along.
    fn flash(&mut self, c: &Content, at: u32, id: u16) {
        let Some(i) = self.clouds.iter().position(|d| d.cloud.id == id) else {
            return;
        };
        let gone = self.clouds.remove(i).cloud;
        let pos = gone.pos(f64::from(at));
        self.out.push((
            Scope::Area,
            ServerMsg::CloudGone {
                at,
                id,
                flash: true,
            },
        ));
        self.sparks.push(pos);
        let hit: Vec<EnemyId> = self
            .foes
            .iter()
            .filter(|f| f.awake && f.pos.dist(pos) < gone.radius)
            .map(|f| f.id)
            .collect();
        for id in hit {
            let push = V2::ZERO;
            // (Much harder for them than for players: that is what it is good for.)
            let blow = crate::run::Blow {
                damage: gone.flash * 3.0,
                stagger: 40.0,
                crit: false,
                push,
                by: None,
            };
            self.blow(c, at, id, blow);
        }
    }

    /// Something has set fire to the air here.
    pub fn spark(&mut self, pos: V2) {
        self.sparks.push(pos);
    }

    /// A bowl is emptied: clouds within `radius` are driven away.
    pub(crate) fn blow_away(&mut self, at: u32, pos: V2, radius: f32) {
        for d in &mut self.clouds {
            let p = d.cloud.pos(f64::from(at));
            if p.dist(pos) > radius + d.cloud.radius {
                continue;
            }
            let off = (p - pos).unit();
            let off = if off == V2::ZERO { v2(1.0, 0.0) } else { off };
            (d.cloud.pos, d.cloud.at, d.cloud.vel) = (p, at, off * BLOWS);
            d.turns = at + BLOWN;
            if d.def.seeks {
                d.cloud.stunned = at + SCATTERED;
                d.cloud.vel = off * 1.5;
                d.turns = d.cloud.stunned;
            }
            self.out
                .push((Scope::Area, ServerMsg::Cloud(d.cloud.into())));
        }
    }

    // ---- Roots ---------------------------------------------------------------------------------

    /// Bits of the passages that roots have shut, as gates.
    pub(crate) fn roots(&mut self, c: &Content, area: &Area, dt: f32, here: &[V2]) {
        let first = area.def.gates.len();
        for (i, r) in area.def.roots.iter().enumerate() {
            let (a, b) = (v2(r.wall[0], r.wall[1]), v2(r.wall[2], r.wall[3]));
            let bit = 1u32 << (first + i);
            let near = |p: &V2| on_segment(*p, a, b).dist(*p) < SPACE + r.wall[4] / 2.0;
            match self.foes.iter().position(|f| f.root == Some(i)) {
                Some(k) => {
                    let grown = self.foes[k].act != Act::Rise;
                    // (Enemies are pushed aside.)
                    let free = !here.iter().any(near);
                    if grown && self.open & bit != 0 && free {
                        self.open &= !bit;
                    }
                }
                None => {
                    self.open |= bit;
                    let seen = here.iter().any(|p| p.dist((a + b) * 0.5) < 45.0);
                    if r.again > 0.0 && seen {
                        self.root_in[i] -= dt;
                        if self.root_in[i] <= 0.0 {
                            self.grow_root(c, area, i);
                        }
                    }
                }
            }
        }
    }

    fn grow_root(&mut self, c: &Content, area: &Area, i: usize) {
        let r = &area.def.roots[i];
        self.root_in[i] = r.again * self.rng.range(0.8, 1.3);
        let Some(def) = c.foe_index(&r.foe) else {
            return;
        };
        let middle = v2(r.wall[0] + r.wall[2], r.wall[1] + r.wall[3]) * 0.5;
        self.add(c, def, NOBODY, middle, (1, false));
        let Some(f) = self.foes.last_mut() else {
            return;
        };
        // (Not beside its own wall.)
        (f.pos, f.root, f.awake) = (middle, Some(i), true);
        f.begin(Act::Rise, GROWS);
    }

    /// All that grow only when they are called.
    pub(crate) fn call_roots(&mut self, c: &Content, area: &Area) {
        for (i, r) in area.def.roots.iter().enumerate() {
            if r.again == 0.0 && !self.foes.iter().any(|f| f.root == Some(i)) {
                self.grow_root(c, area, i);
            }
        }
    }

    // ---- Nets ----------------------------------------------------------------------------------

    pub(crate) fn pair_up(&mut self, c: &Content) {
        let alive = |id: &EnemyId| self.foes.iter().any(|f| f.id == *id);
        self.nets.retain(|(a, b)| alive(a) && alive(b));
        let alone: Vec<(EnemyId, usize, usize, V2)> = self
            .foes
            .iter()
            .filter(|f| c.foes[f.def].net.is_some() && f.act == Act::Move)
            .filter(|f| !self.nets.iter().any(|n| n.0 == f.id || n.1 == f.id))
            .map(|f| (f.id, f.def, f.group, f.pos))
            .collect();
        for (i, a) in alone.iter().enumerate() {
            let fits =
                |b: &&(EnemyId, usize, usize, V2)| (b.1, b.2) == (a.1, a.2) && b.3.dist(a.3) < 9.0;
            if let Some(b) = alone[i + 1..].iter().find(fits) {
                self.nets.push((a.0, b.0));
                self.out
                    .push((Scope::Area, ServerMsg::Net { a: a.0, b: b.0 }));
                // (The next pair another time.)
                return;
            }
        }
    }

    // ---- Those who walk, and what lies around ------------------------------------------------------

    /// Groups on their rounds, all at one pace.
    pub(crate) fn rounds(&mut self, c: &Content, area: &Area, dt: f32) {
        for (g, def) in area.def.groups.iter().enumerate() {
            if def.walks.is_empty() || self.foes.iter().any(|f| f.group == g && f.awake) {
                continue;
            }
            let to = def.walks[self.legs[g] % def.walks.len()];
            let (mut n, mut middle) = (0.0, V2::ZERO);
            for f in self.foes.iter().filter(|f| f.group == g) {
                (n, middle) = (n + 1.0, middle + f.pos);
            }
            if n == 0.0 {
                continue;
            }
            let middle = middle * (1.0 / n);
            if middle.dist(to) < 2.5 {
                self.legs[g] += 1;
                continue;
            }
            let way = (to - middle).unit() * (STROLL * dt);
            for f in self.foes.iter_mut().filter(|f| f.group == g) {
                let r = c.foes[f.def].radius;
                // (Together: whoever is far behind catches up.)
                let back = (middle - f.pos).at_most(1.0) * (0.25 * dt);
                f.pos = area.ground.slide(f.pos, way + back, r, self.open);
                f.face = way.angle();
                if f.act == Act::Idle {
                    f.begin(Act::Move, 0.0);
                }
            }
        }
    }

    /// Whoever comes by finds things.
    pub(crate) fn finds(&mut self, c: &Content, area: &Area, dt: f32, prey: &[Option<Prey>; 8]) {
        for (i, f) in area.def.finds.iter().enumerate() {
            let shut = || !f.after.iter().all(|k| self.cleared(k, c));
            if self.found >> i & 1 == 1 {
                continue;
            }
            let all = prey
                .iter()
                .enumerate()
                .filter_map(|(i, p)| p.map(|p| (i, p)));
            let (reach, secs) = match f.kind {
                FindKind::Chest => (1.6, 0.6),
                FindKind::Pot => (2.1, 0.0),
                FindKind::Gold => (1.0, 0.0),
                FindKind::Shrine => (1.6, 0.3),
                FindKind::Note => (1.6, 0.2),
            };
            let mut there = all.filter(|(_, p)| p.pos.dist(f.at) < reach);
            let who = there.find(|(_, p)| f.kind != FindKind::Pot || p.strikes);
            let Some((seat, _)) = who.filter(|_| !shut()) else {
                self.opening.remove(&i);
                continue;
            };
            let since = self.opening.entry(i).or_default();
            *since += dt;
            if *since > secs {
                self.found |= 1 << i;
                self.gifts.push((i, seat));
            }
        }
    }

    // ---- Death is not always the end ---------------------------------------------------------------

    /// Those who grow with every death near them.
    pub(crate) fn feed(&mut self, c: &Content, pos: V2) {
        for f in self
            .foes
            .iter_mut()
            .filter(|f| f.awake && f.dying.is_none())
        {
            let d = &c.foes[f.def];
            if let Some(arms) = d.arms.filter(|a| f.pos.dist(pos) < a.radius) {
                f.grows(arms.most, 1);
            }
            for m in &d.mind {
                let Mind::Feed { radius, most } = m else {
                    continue;
                };
                if f.pos.dist(pos) >= *radius || f.fed >= *most {
                    continue;
                }
                f.fed += 1;
                f.hp = (f.hp + f.hp_max * 0.25).min(f.hp_max);
                let more = f.hp_max * 0.16;
                f.armour_max += more;
                f.armour += more;
                if f.fed == *most {
                    let burst = d.attacks.iter().position(|a| a.ends);
                    f.order = burst.map(|i| (i, pos));
                }
            }
        }
    }

    /// Stumps and candles that become again what they were.
    pub(crate) fn regrow(&mut self, c: &Content, dt: f32) {
        let players = self.crowd;
        for i in 0..self.foes.len() {
            let Some((def, left, part)) = self.foes[i].becomes else {
                continue;
            };
            if left > dt {
                self.foes[i].becomes = Some((def, left - dt, part));
                continue;
            }
            let d = &c.foes[def];
            let hp = self.hp_times(c, players, d.is_boss());
            let old = &self.foes[i];
            let (id, group, pos, elite) = (old.id, old.group, old.pos, old.elite);
            // (Another number: whoever has seen it die must not take it for dead.)
            let mut new = Foe::new(id, def, d, group, pos, (hp, elite), &mut self.rng);
            new.hp *= part;
            new.armour = 0.0;
            new.spent = true;
            new.awake = true;
            new.begin(Act::Rise, crate::foe::RISE);
            self.foes[i] = new;
        }
    }
}

/// A cloud, and what it is made from.
#[derive(Debug, Clone)]
pub struct Drift {
    pub cloud: Cloud,
    pub def: CloudDef,
    /// When it next goes another way, in ms.
    turns: u32,
}
