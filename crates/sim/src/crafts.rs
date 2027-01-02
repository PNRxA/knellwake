//! What skills do besides their blow: what comes down later, what stands there and acts by itself, the lid that catches
//! blows, the ribbon. (`hero.rs` plays the blow itself; what each skill has of this is `Own` in `skills.rs`.)
//!
//! Like all of the own warden it is decided here at once. The world hears of the wounds, friends of a [`Cast`] for the
//! picture.

use knell_protocol::{Cast, ClientMsg, EnemyId};

use crate::breaks::Open;
use crate::content::{AttackDef, On, Strike};
use crate::geom::{V2, turn};
use crate::ground::Ground;
use crate::hero::{Burning, Flying, Hero, Out, Source};
use crate::mirror::{FoeView, Mirror};
use crate::powers::Boost;
use crate::skills::{Burst, RibbonDef, Stands};

/// A thing that waits for somebody does so from this moment on.
const SET: f32 = 0.5;
/// How fast nails fly that go to all sides, and how far.
const NAILS: (f32, f32) = (17.0, 7.0);
/// Fire from one candle to the other: how often it wounds, how wide it is to each side, and over how many metres it goes.
pub const LINK: (f32, f32, f32) = (0.5, 0.45, 10.0);
/// Added to `many` of a [`Cast`]: these go together with those that were set before.
pub const LINKED: u8 = 128;
/// A ribbon that has just been tied is not pulled open by a button pressed twice.
const TIED: f32 = 0.5;
/// So near to the place one points at somebody is meant.
const MEANT: f32 = 3.5;

/// Something of ours that stands there.
#[derive(Debug, Clone)]
pub struct Stood {
    pub slot: usize,
    pub pos: V2,
    pub left: f32,
    pub since: f32,
    pub def: Stands,
    /// Those that were set at once have the same number.
    pub set: u32,
    next: f32,
    by: Source,
}

/// What is tied to an enemy.
#[derive(Debug, Clone)]
pub struct Ribbon {
    pub slot: usize,
    pub enemy: EnemyId,
    /// Where they were last.
    pub pos: V2,
    pub left: f32,
    /// Those who are tied to them.
    pub others: Vec<EnemyId>,
    pub def: RibbonDef,
    /// What it has kept, as damage.
    kept: f32,
    trips_in: f32,
    by: Source,
}

impl Ribbon {
    /// How much it has kept of the most it can, 0..1.
    pub fn full(&self, power: f32) -> f32 {
        (self.kept / power.max(1.0) / self.def.most).clamp(0.0, 1.0)
    }
}

/// A blow that comes down later than the hand.
#[derive(Debug, Clone)]
pub(crate) struct Due {
    pub left: f32,
    pub slot: usize,
    pub marks: Vec<V2>,
    pub def: AttackDef,
}

fn awake(f: &&FoeView) -> bool {
    f.can_be_hit() && !f.is_calm()
}

impl Hero {
    pub(crate) fn source(&self, slot: usize) -> Source {
        let d = &self.kit.skills[slot];
        Source {
            key: d.key.clone(),
            number: slot as u8 + 1,
            times: d.own.counts,
        }
    }

    /// Nothing of ours flies, burns, stands or is tied any more.
    pub(crate) fn lets_go_of_all(&mut self) {
        self.flying.clear();
        self.burning.clear();
        self.standing.clear();
        self.dues.clear();
        self.ribbon = None;
        self.owed.clear();
    }

    /// Whether this can be used now, as far as it needs somebody.
    pub(crate) fn finds_somebody(&self, slot: usize, m: &Mirror) -> bool {
        let d = &self.kit.skills[slot];
        d.own.ribbon.is_none() || self.meant(d.range[1], m).is_some()
    }

    /// Whom one means: whoever is nearest to where one points, else the nearest.
    fn meant(&self, reach: f32, m: &Mirror) -> Option<(EnemyId, V2)> {
        let near = |to: V2, far: f32| {
            let all = m.foes.iter().filter(|(_, f)| f.can_be_hit());
            let all = all.filter(|(_, f)| f.pos.dist(self.pos) < reach && f.pos.dist(to) < far);
            let one = all.min_by(|a, b| a.1.pos.dist(to).total_cmp(&b.1.pos.dist(to)));
            one.map(|(id, f)| (*id, f.pos))
        };
        near(self.aim, MEANT).or_else(|| near(self.pos, reach))
    }

    /// Tells the others what is to be seen of a skill. (Nobody there: nobody to tell.)
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn shows(
        &self,
        slot: usize,
        then: bool,
        (pos, aim): (V2, V2),
        size: f32,
        on: Option<EnemyId>,
        m: &Mirror,
        out: &mut Vec<Out>,
    ) {
        let Some((skill, way)) = self.skill_in(slot).filter(|_| !m.friends.is_empty()) else {
            return;
        };
        let d = &self.kit.skills[slot];
        let own = &d.own;
        let secs = [
            own.stands.map(|s| s.secs),
            own.ribbon.map(|r| r.secs),
            d.leaves.map(|l| l.secs),
        ];
        let secs = secs.into_iter().flatten().next().unwrap_or(d.active);
        let many = match d.strike {
            Strike::Shots { count, .. } => count,
            _ => own
                .stands
                .map_or(own.row, |s| s.many | if s.links > 0.0 { LINKED } else { 0 }),
        };
        out.push(Out::Send(ClientMsg::Cast(Cast {
            skill,
            way,
            then,
            size: (size * 16.0).clamp(0.0, 255.0) as u8,
            secs: (secs * 10.0).clamp(0.0, 255.0) as u8,
            many,
            on,
            pos: pos.into(),
            aim: aim.into(),
        })));
    }

    /// Everybody around `at` is hit.
    pub(crate) fn burst(&mut self, by: &Source, at: V2, b: &Burst, m: &Mirror, out: &mut Vec<Out>) {
        let (slot, radius) = (usize::from(by.number.max(1)) - 1, b.radius);
        out.push(Out::Bursts { slot, at, radius });
        self.hits_around(by, (at, radius), (b.damage, b.stagger, b.push), m, out);
    }

    fn hits_around(
        &mut self,
        by: &Source,
        (at, radius): (V2, f32),
        (damage, stagger, push): (f32, f32, f32),
        m: &Mirror,
        out: &mut Vec<Out>,
    ) {
        let c = self.content.clone();
        let near = |p: V2, r: f32| p.dist(at) < radius + r * 0.5;
        self.bursts(m, stagger, false, at, near, out);
        for (id, f) in m.foes.iter().filter(|f| f.1.can_be_hit()) {
            let r = c.foe(f.snap.kind).map_or(0.4, |d| d.radius);
            let off = f.pos - at;
            if off.len() < radius + r * 0.5 {
                let push = pushed(off, push);
                self.wound(Some(by), damage, stagger, push, *id, f.pos, out);
            }
        }
    }

    /// It falls: whatever else begins with that. `at`: where it comes down.
    pub(crate) fn sets_off(
        &mut self,
        slot: usize,
        (at, dir): (V2, V2),
        marks: &[V2],
        m: &Mirror,
        (ground, open): (&Ground, Open),
        out: &mut Vec<Out>,
    ) {
        let kit = self.kit.clone();
        let def = &kit.skills[slot];
        let own = &def.own;
        let by = self.source(slot);
        if let &Strike::Shots {
            count,
            degrees,
            reach,
            speed,
            size,
        } = &def.strike
        {
            let n = f32::from(count);
            for i in 0..count {
                let off = (f32::from(i) - (n - 1.0) / 2.0) * degrees / (n - 1.0).max(1.0);
                self.throws(Flying {
                    id: 0,
                    pos: self.pos,
                    dir: V2::from_angle(dir.angle() + off.to_radians()),
                    left: reach,
                    speed,
                    size,
                    damage: def.damage,
                    stagger: def.stagger,
                    push: def.push,
                    stops: own.stops,
                    returns: own.returns.then_some(reach),
                    home: false,
                    by: Some(by.clone()),
                    hit: Vec::new(),
                });
            }
        }
        if own.later > 0.0 {
            self.dues.push(Due {
                left: own.later,
                slot,
                marks: marks.to_vec(),
                def: def.clone(),
            });
        } else if own.trail.is_none() {
            self.leaves(slot, def, marks);
        }
        if let Some(b) = &own.starts {
            self.burst(&by, self.pos, b, m, out);
        }
        if let Some(s) = own.stands {
            // (Only one of them at a time, or that one and the last.)
            let last = self.standing.iter().map(|x| x.set).max().unwrap_or(0);
            self.standing
                .retain(|x| x.slot != slot || s.links > 0.0 && x.set == last);
            for i in 0..s.many {
                let a = dir.angle() + f32::from(i) * std::f32::consts::TAU / f32::from(s.many);
                let to = at + V2::from_angle(a) * s.apart;
                self.standing.push(Stood {
                    slot,
                    pos: ground.free(to, 0.3, open),
                    left: s.secs,
                    since: 0.0,
                    // (Not all in the same moment.)
                    next: 0.35 + s.every * f32::from(i) / f32::from(s.many),
                    def: s,
                    set: last + 1,
                    by: by.clone(),
                });
            }
        }
        if let Some(r) = own.ribbon
            && let Some((enemy, pos)) = self.meant(def.range[1] + 1.0, m)
        {
            // (There is only one: what the last one has kept is not lost.)
            if let Some(old) = self.ribbon.take() {
                self.ribbon_bursts(&old, m, out);
            }
            self.ribbon = Some(Ribbon {
                slot,
                enemy,
                pos,
                left: r.secs,
                others: self.ties(&r, enemy, pos, m),
                def: r,
                kept: 0.0,
                trips_in: r.trips.map_or(0.0, |t| t.every * 0.5),
                by: by.clone(),
            });
            self.shows(slot, false, (self.pos, pos), r.radius, Some(enemy), m, out);
        }
    }

    pub(crate) fn leaves(&mut self, slot: usize, def: &AttackDef, marks: &[V2]) {
        let Some(l) = def.leaves else { return };
        for at in marks {
            self.grow(Burning {
                pos: *at,
                left: l.secs,
                radius: l.radius,
                damage: l.damage,
                next: 0.5,
                number: slot as u8 + 1,
                follows: def.own.follows,
            });
        }
    }

    fn ties(&self, r: &RibbonDef, to: EnemyId, at: V2, m: &Mirror) -> Vec<EnemyId> {
        let Some(t) = r.ties else {
            return Vec::new();
        };
        let near = m.foes.iter().filter(|(id, f)| **id != to && awake(f));
        let mut near: Vec<_> = near
            .map(|(id, f)| (f.pos.dist(at), *id))
            .filter(|x| x.0 < t.within)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.into_iter()
            .take(usize::from(t.many))
            .map(|x| x.1)
            .collect()
    }

    /// We have wounded somebody for this much: the ribbon remembers.
    pub(crate) fn remembers(&mut self, enemy: EnemyId, damage: f32) {
        let Some(r) = self.ribbon.as_mut().filter(|r| r.enemy == enemy) else {
            return;
        };
        r.kept += damage * r.def.keeps;
        if let Some(t) = r.def.ties {
            let all = r.others.iter().map(|o| (*o, damage * t.part));
            self.owed.extend(all);
        }
    }

    /// Where the earth is about to heave: the place, how wide, and how far it is, 0..1.
    pub fn stirring(&self) -> impl Iterator<Item = (V2, f32, f32)> + '_ {
        self.dues.iter().flat_map(|d| {
            let part = 1.0 - d.left / d.def.own.later.max(0.01);
            d.marks.iter().map(move |p| (*p, d.def.wide(), part))
        })
    }

    /// The lid is up.
    pub fn guards(&self) -> bool {
        self.blow.as_ref().is_some_and(|b| {
            let d = self.def(&self.kit, b).def;
            d.own.guards.is_some() && b.over.is_none() && b.goes_on(d)
        })
    }

    /// So many blows were caught by the lid at once.
    pub(crate) fn catches(&mut self, many: u32, m: &Mirror, out: &mut Vec<Out>) {
        let Some((slot, dir)) = self.blow.as_ref().and_then(|b| Some((b.skill?, b.dir))) else {
            return;
        };
        let kit = self.kit.clone();
        let own = &kit.skills[slot].own;
        let Some(g) = own.guards else { return };
        out.push(Out::Caught { at: self.pos });
        if g.heals > 0.0 {
            let more = self.stats.hp * g.heals * many as f32;
            self.hp = (self.hp + more).min(self.stats.hp);
            let [power, left] = g.lends;
            self.boosts.retain(|b| b.power != power || b.guard > 0.0);
            self.boosts.push(Boost {
                left,
                power,
                speed: 0.0,
                guard: 0.0,
            });
            if let Some(b) = &mut self.blow {
                b.caught = true;
            }
            self.happens(On::Catches, &kit.skills[slot].key, self.pos, None, out);
            return self.shows(slot, true, (self.pos, self.aim), 1.0, None, m, out);
        }
        let by = self.source(slot);
        if let Some(b) = &g.answers {
            self.burst(&by, self.pos, b, m, out);
        }
        let first = dir.angle();
        for i in 0..g.nails {
            let a = first + f32::from(i) * std::f32::consts::TAU / f32::from(g.nails);
            self.throws(Flying {
                id: 0,
                pos: self.pos,
                dir: V2::from_angle(a),
                left: NAILS.1,
                speed: NAILS.0,
                size: 0.3,
                damage: g.nail_damage,
                stagger: 12.0,
                push: 0.6,
                stops: false,
                returns: None,
                home: false,
                by: Some(by.clone()),
                hit: Vec::new(),
            });
        }
        let size = g.answers.map_or(1.0, |b| b.radius);
        // (After the answer: what it lends is for what one does then.)
        self.happens(On::Catches, &kit.skills[slot].key, self.pos, None, out);
        self.shows(slot, true, (self.pos, self.aim), size, None, m, out);
        if let Some(b) = &mut self.blow {
            (b.caught, b.over) = (true, Some(b.since));
        }
    }

    /// One frame of all that goes on by itself.
    pub(crate) fn crafts_step(
        &mut self,
        dt: f32,
        m: &Mirror,
        (ground, open): (&Ground, Open),
        out: &mut Vec<Out>,
    ) {
        for (enemy, damage) in std::mem::take(&mut self.owed) {
            if let Some(f) = m.foes.get(&enemy).filter(|f| f.can_be_hit()) {
                self.deal(None, damage, false, 4.0, V2::ZERO, enemy, f.pos, out);
            }
        }
        self.comes_down(dt, m, out);
        self.stands(dt, m, (ground, open), out);
        self.ribbon_step(dt, m, out);
    }

    fn comes_down(&mut self, dt: f32, m: &Mirror, out: &mut Vec<Out>) {
        for d in &mut self.dues {
            d.left -= dt;
        }
        let (now, later): (Vec<_>, Vec<_>) = self.dues.drain(..).partition(|d| d.left <= 0.0);
        self.dues = later;
        for d in now {
            let by = self.source(d.slot);
            let radius = d.def.wide();
            for at in &d.marks {
                let (slot, at) = (d.slot, *at);
                out.push(Out::Bursts { slot, at, radius });
                let hard = (d.def.damage, d.def.stagger, d.def.push);
                self.hits_around(&by, (at, radius), hard, m, out);
            }
            self.leaves(d.slot, &d.def, &d.marks);
        }
    }

    fn stands(&mut self, dt: f32, m: &Mirror, (ground, open): (&Ground, Open), out: &mut Vec<Out>) {
        let mut heals: f32 = 0.0;
        let mut all = std::mem::take(&mut self.standing);
        all.retain_mut(|s| {
            s.left -= dt;
            s.since += dt;
            s.next -= dt;
            if s.def.heals > 0.0 && s.pos.dist(self.pos) < s.def.near {
                heals = heals.max(s.def.heals);
            }
            let near = |far: f32| {
                let all = m.foes.iter().filter(|(_, f)| awake(f));
                let all = all.map(|(id, f)| (f.pos.dist(s.pos), *id, f.pos));
                let all =
                    all.filter(|x| x.0 < far && ground.clear(s.pos, x.2, 0.05, open) || x.0 < 1.0);
                all.min_by(|a, b| a.0.total_cmp(&b.0))
            };
            if s.def.every > 0.0 && s.next <= 0.0 {
                if let Some((_, id, to)) = near(s.def.reach) {
                    s.next = s.def.every;
                    out.push(Out::Flame { from: s.pos, to });
                    let push = (to - s.pos).unit() * 0.1;
                    self.wound(Some(&s.by), s.def.damage, s.def.stagger, push, id, to, out);
                } else {
                    s.next = 0.1;
                }
            }
            let comes = s.def.waits > 0.0 && s.since > SET && near(s.def.waits).is_some();
            let over = s.left <= 0.0 || comes;
            if let Some(b) = s.def.bursts.as_ref().filter(|_| over) {
                self.burst(&s.by, s.pos, b, m, out);
                self.shows(s.slot, true, (s.pos, s.pos), b.radius, None, m, out);
            }
            !over
        });
        self.standing = all;
        self.links_step(dt, m, out);
        if heals > 0.0 && !self.downed {
            self.hp = (self.hp + self.stats.hp * heals * dt).min(self.stats.hp);
        }
    }

    /// The two between which there is fire, if candles of two sets stand at once.
    pub fn linked(&self) -> Option<(V2, V2)> {
        linked(
            self.standing
                .iter()
                .filter(|s| s.def.links > 0.0)
                .map(|s| (s.set, s.pos)),
        )
    }

    /// Whoever is between two candles burns.
    fn links_step(&mut self, dt: f32, m: &Mirror, out: &mut Vec<Out>) {
        let Some((a, b)) = self.linked() else {
            self.link_in = 0.0;
            return;
        };
        self.link_in -= dt;
        if self.link_in > 0.0 {
            return;
        }
        self.link_in += LINK.0;
        let Some((by, part)) = self.standing.last().map(|s| (s.by.clone(), s.def.links)) else {
            return;
        };
        let c = self.content.clone();
        for (id, f) in m.foes.iter().filter(|(_, f)| awake(f)) {
            let r = c.foe(f.snap.kind).map_or(0.4, |d| d.radius);
            let along = (b - a).unit();
            let part_of = (f.pos - a).dot(along).clamp(0.0, (b - a).len());
            if f.pos.dist(a + along * part_of) < LINK.1 + r {
                self.wound(Some(&by), part, 3.0, V2::ZERO, *id, f.pos, out);
            }
        }
    }

    /// The button of this skill pulls a ribbon open just now.
    pub fn unties(&self, slot: usize) -> bool {
        let r = self.ribbon.as_ref().filter(|_| self.is_tied(slot));
        r.is_some_and(|r| r.left < r.def.secs - TIED)
    }

    /// A ribbon is tied that this button pulls open, now or in a moment.
    pub(crate) fn is_tied(&self, slot: usize) -> bool {
        let r = self.ribbon.as_ref();
        r.is_some_and(|r| r.slot == slot && r.def.unties > 0.0)
    }

    /// It bursts now, and some of the time it had left comes off the wait.
    pub(crate) fn pulls_open(&mut self, m: &Mirror, out: &mut Vec<Out>) {
        let Some(r) = self.ribbon.take() else { return };
        let c = &mut self.cooldowns[r.slot];
        *c = (*c - r.left * r.def.unties).max(0.0);
        self.ribbon_bursts(&r, m, out);
    }

    fn ribbon_step(&mut self, dt: f32, m: &Mirror, out: &mut Vec<Out>) {
        let Some(mut r) = self.ribbon.take() else {
            return;
        };
        r.left -= dt;
        let there = m.foes.get(&r.enemy);
        if let Some(f) = there {
            r.pos = f.pos;
            if let Some(t) = r.def.trips {
                r.trips_in -= dt;
                if r.trips_in <= 0.0 && f.can_be_hit() {
                    r.trips_in = t.every;
                    let by = r.by.clone();
                    self.wound(
                        Some(&by),
                        t.damage,
                        t.stagger,
                        V2::ZERO,
                        r.enemy,
                        f.pos,
                        out,
                    );
                }
            }
            if r.left > 0.0 {
                self.ribbon = Some(r);
                return;
            }
        }
        // (Dead before the time was over.)
        if there.is_none() && r.def.passes > 0.0 {
            let near = m.foes.iter().filter(|(_, f)| awake(f));
            let near = near.map(|(id, f)| (f.pos.dist(r.pos), *id, f.pos));
            let near = near.filter(|x| x.0 < r.def.passes);
            if let Some((_, id, at)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) {
                self.shows(r.slot, false, (r.pos, at), r.def.radius, Some(id), m, out);
                out.push(Out::Passes {
                    from: r.pos,
                    to: at,
                });
                (r.enemy, r.pos, r.left) = (id, at, r.def.secs);
                self.ribbon = Some(r);
                return;
            }
        }
        self.ribbon_bursts(&r, m, out);
    }

    fn ribbon_bursts(&mut self, r: &Ribbon, m: &Mirror, out: &mut Vec<Out>) {
        let power = self.power().max(1.0);
        let damage = (r.kept / power).clamp(r.def.least, r.def.most);
        let b = Burst {
            radius: r.def.radius,
            damage,
            stagger: r.def.stagger,
            push: 0.4,
            ahead: 0.0,
        };
        self.burst(&r.by, r.pos, &b, m, out);
        self.shows(r.slot, true, (r.pos, r.pos), b.radius, None, m, out);
    }

    /// While it goes on: it falls anew, its aim follows, and it leaves its ground.
    pub(crate) fn keeps_on(&mut self, slot: usize, b: &mut crate::hero::Blow, out: &mut Vec<Out>) {
        let kit = self.kit.clone();
        let def = &kit.skills[slot];
        let own = &def.own;
        let to = self.aim - self.pos;
        if to.len() > 0.05 {
            (b.aim, b.dir) = (self.aim, to.unit());
            self.face += turn(self.face, b.dir.angle()) * 0.35;
        }
        let since = b.since - def.windup;
        // (Not while it recovers: nothing of it strikes any more.)
        let goes_on = since > 0.0 && since < def.active;
        if own.again > 0.0 && goes_on {
            let tick = (since / own.again) as u32;
            if tick > b.tick {
                b.tick = tick;
                b.hit.clear();
                self.winds_up();
                let (at, dir) = (self.pos, b.dir);
                out.push(Out::Again { slot, at, dir });
            }
        }
        if let Some([every, ahead]) = own.trail.filter(|_| goes_on) {
            let n = (since / every) as u32 + 1;
            if n > b.left_behind {
                b.left_behind = n;
                let at = self.pos + b.dir * ahead;
                self.leaves(slot, def, &[at]);
            }
        }
    }

    /// Whom a blow of ours that draws draws to the farthest of those it touches.
    pub(crate) fn hauls(&self, def: &AttackDef, dir: V2, m: &Mirror) -> Option<(V2, f32)> {
        let touched = m.foes.values().filter(|f| {
            let r = self.content.foe(f.snap.kind).map_or(0.4, |d| d.radius);
            f.can_be_hit() && def.touches(self.pos, dir, &[self.pos], 0.0, f.pos, r)
        });
        let far = touched.max_by(|a, b| a.pos.dist(self.pos).total_cmp(&b.pos.dist(self.pos)))?;
        let off = far.pos - self.pos;
        let r = self.content.foe(far.snap.kind).map_or(0.4, |d| d.radius);
        Some((off.unit(), (off.len() - r - 0.9).max(0.0)))
    }

    /// Rules hear of a blow of ours that falls.
    pub(crate) fn falls(&mut self, key: &str, at: V2, out: &mut Vec<Out>) {
        self.happens(On::Falls, key, at, None, out);
    }
}

/// Of things that stand, each with the number of its set: one of the last set and one of that before, as far from each other as
/// the fire reaches.
pub fn linked(all: impl Iterator<Item = (u32, V2)> + Clone) -> Option<(V2, V2)> {
    let last = all.clone().map(|s| s.0).max()?;
    let of = |new: bool| all.clone().filter(move |s| (s.0 == last) == new);
    let pairs = of(false).flat_map(|a| of(true).map(move |b| (a.1, b.1)));
    let pairs = pairs.filter(|p| p.0.dist(p.1) < LINK.2);
    pairs.max_by(|x, y| x.0.dist(x.1).total_cmp(&y.0.dist(y.1)))
}

/// Outwards; or together (negative), but not past each other.
pub(crate) fn pushed(off: V2, push: f32) -> V2 {
    off.unit() * push.max(-(off.len() - 1.0).max(0.0))
}
