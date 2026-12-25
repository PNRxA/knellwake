//! One area while somebody is in it: its enemies, groups, gates and dangers.

use knell_protocol::{Act, AreaState, BossInfo, EnemyId, HitKind, ServerMsg, Zone, ZoneKind};

use crate::content::{Area, Content, Spawn, Strike};
use crate::foe::{Around, Deed, Foe, Mate, Prey, RISE, Turns};
use crate::geom::{Rng, V2, v2};
use crate::ground::Flow;

/// Groups appear so far outside of their zone: out of sight.
const APPEAR: f32 = 15.0;
/// Nobody nearer than this for so many seconds: the group gives up and is as before.
const LOST: (f32, f32) = (34.0, 8.0);
/// Most enemies on their feet at once.
const CROWD: usize = 60;
/// How often ways are looked for again.
const FLOW_SECS: f32 = 0.25;
/// Enemies follow over ways of this length.
const FLOW_REACH: f32 = 45.0;

/// Whom an event concerns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scope {
    Near(V2),
    Area,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    Waiting,
    /// So many waves have come.
    Fighting(usize),
    Cleared,
}

/// Somebody has died.
#[derive(Debug)]
pub struct Death {
    pub foe: Foe,
    pub by: Option<usize>,
}

/// A blow, as the world gets it.
#[derive(Debug, Clone, Copy)]
pub struct Blow {
    pub damage: f32,
    pub stagger: f32,
    pub crit: bool,
    /// Direction and metres.
    pub push: V2,
    pub by: Option<usize>,
}

pub struct Run {
    /// Index into `Content::areas`.
    pub area: usize,
    pub foes: Vec<Foe>,
    pub open: u32,
    stages: Vec<Stage>,
    /// Seconds each group has been without anybody near.
    alone: Vec<f32>,
    pub rest: V2,
    pub zones: Vec<Zone>,
    hazards: Vec<f32>,
    /// Places where something comes down on enemies too: when, where, radius, damage.
    falling: Vec<(f32, V2, f32, f32)>,
    flows: [Option<Flow>; 8],
    flow_age: [f32; 8],
    gaps: [f32; 8],
    pub rng: Rng,
    pub out: Vec<(Scope, ServerMsg)>,
    pub dead: Vec<Death>,
    /// The state everybody has been told.
    told: AreaState,
}

impl Run {
    pub fn new(c: &Content, area: usize, seed: u64) -> Self {
        let def = &c.areas[area].def;
        let mut rng = Rng::new(seed);
        let mut run = Self {
            area,
            foes: Vec::new(),
            open: 0,
            stages: vec![Stage::Waiting; def.groups.len()],
            alone: vec![0.0; def.groups.len()],
            rest: def.start,
            zones: Vec::new(),
            hazards: def
                .hazards
                .iter()
                .map(|h| rng.range(h.every[0], h.every[1]))
                .collect(),
            falling: Vec::new(),
            flows: Default::default(),
            flow_age: [9.0; 8],
            gaps: [0.0; 8],
            rng,
            out: Vec::new(),
            dead: Vec::new(),
            told: AreaState::default(),
        };
        run.gates(c);
        run.told = run.state(c);
        run
    }

    /// Goes on where another world has stopped (`World::go_on`).
    pub fn restore(&mut self, c: &Content, state: AreaState, foes: Vec<Foe>) {
        for (i, s) in self.stages.iter_mut().enumerate() {
            if state.cleared >> i & 1 == 1 {
                *s = Stage::Cleared;
            } else if foes.iter().any(|f| f.group == i) {
                // (Nobody told us which wave it was: these are the last.)
                *s = Stage::Fighting(c.areas[self.area].def.groups[i].waves.len());
            }
        }
        self.foes = foes;
        self.gates(c);
        self.told = self.state(c);
    }

    pub fn cleared(&self, key: &str, c: &Content) -> bool {
        let groups = &c.areas[self.area].def.groups;
        let i = groups.iter().position(|g| g.key == key);
        i.is_some_and(|i| self.stages[i] == Stage::Cleared)
    }

    pub fn state(&self, c: &Content) -> AreaState {
        let cleared = self.stages.iter().enumerate();
        let cleared = cleared
            .filter(|(_, s)| **s == Stage::Cleared)
            .fold(0, |b, (i, _)| b | 1 << i);
        let boss = self
            .foes
            .iter()
            .find(|f| f.awake && c.foes[f.def].is_boss());
        AreaState {
            area: c.areas[self.area].def.id,
            cleared,
            open: self.open,
            boss: boss.map(|f| BossInfo {
                enemy: f.id,
                kind: c.foes[f.def].id,
                phase: f.phase as u8,
            }),
        }
    }

    fn gates(&mut self, c: &Content) {
        let open = |g: &crate::content::GateDef| g.after.iter().all(|k| self.cleared(k, c));
        let gates = c.areas[self.area].def.gates.iter().enumerate();
        self.open = gates
            .filter(|(_, g)| open(g))
            .fold(0, |b, (i, _)| b | 1 << i);
    }

    /// Everybody was down: what is not cleared begins anew.
    pub fn reset(&mut self) {
        self.foes.clear();
        self.zones.clear();
        self.falling.clear();
        for s in &mut self.stages {
            if *s != Stage::Cleared {
                *s = Stage::Waiting;
            }
        }
    }

    /// `here`: everybody in this area, also the downed. `prey`: whom enemies go after.
    pub fn step(
        &mut self,
        c: &Content,
        at: u32,
        dt: f32,
        here: &[V2],
        prey: &[Option<Prey>; 8],
        ids: &mut u16,
    ) {
        let area = &c.areas[self.area];
        self.zones
            .retain(|z| at < z.at + u32::from(z.windup) + u32::from(z.life));
        self.groups(c, dt, here, ids);
        self.come_down(c, at, dt);
        self.hazards(area, at, dt, prey);
        self.find_ways(area, dt, prey);
        self.act(c, area, at, dt, prey, ids);
        let state = self.state(c);
        if state != self.told {
            self.told = state;
            self.out.push((Scope::Area, ServerMsg::Area(state)));
        }
    }

    // ---- Groups ----------------------------------------------------------------------------

    fn groups(&mut self, c: &Content, dt: f32, here: &[V2], ids: &mut u16) {
        let def = &c.areas[self.area].def;
        for (i, g) in def.groups.iter().enumerate() {
            let zone = v2(g.zone[0], g.zone[1]);
            let near = here.iter().map(|p| p.dist(zone)).fold(f32::MAX, f32::min);
            match self.stages[i] {
                Stage::Cleared => {}
                Stage::Waiting => {
                    if near < g.zone[2] + APPEAR {
                        self.stages[i] = Stage::Fighting(1);
                        self.alone[i] = 0.0;
                        self.spawn(c, i, &g.waves[0], here.len(), false, ids);
                    }
                }
                Stage::Fighting(waves) => {
                    let alive = self.foes.iter().filter(|f| f.group == i).count();
                    if alive == 0 && waves >= g.waves.len() {
                        self.stages[i] = Stage::Cleared;
                        self.rest = g.rest;
                        self.gates(c);
                        continue;
                    }
                    let awake = self.foes.iter().any(|f| f.group == i && f.awake);
                    let more = waves < g.waves.len() && alive <= g.left && (awake || alive == 0);
                    if more && self.foes.len() < CROWD {
                        self.stages[i] = Stage::Fighting(waves + 1);
                        self.spawn(c, i, &g.waves[waves], here.len(), true, ids);
                    }
                    if !awake && near < g.zone[2] {
                        self.wake(i);
                    }
                    let far = |f: &Foe| here.iter().all(|p| p.dist(f.pos) > LOST.0);
                    let lost = self.foes.iter().filter(|f| f.group == i).all(far);
                    self.alone[i] = if lost { self.alone[i] + dt } else { 0.0 };
                    if self.alone[i] > LOST.1 {
                        self.foes.retain(|f| f.group != i);
                        self.stages[i] = Stage::Waiting;
                    }
                }
            }
        }
    }

    fn wake(&mut self, group: usize) {
        for f in self.foes.iter_mut().filter(|f| f.group == group) {
            f.wake(&mut self.rng);
        }
    }

    fn spawn(
        &mut self,
        c: &Content,
        group: usize,
        wave: &[Spawn],
        players: usize,
        awake: bool,
        ids: &mut u16,
    ) {
        for s in wave {
            let Some(def) = c.foe_index(&s.foe) else {
                continue;
            };
            let more = if s.more {
                1.0 + 0.3 * players.saturating_sub(1) as f32
            } else {
                1.0
            };
            for _ in 0..(s.n as f32 * more).round() as u32 {
                let at = self.rng.around(s.at, s.within);
                self.add(c, def, group, at, (players, s.elite), ids);
                let f = self.foes.last_mut().expect("just added");
                if awake {
                    f.awake = true;
                    f.begin(Act::Rise, RISE);
                } else if s.buried {
                    f.begin(Act::Hidden, 0.0);
                }
            }
        }
    }

    /// One more enemy, at `at` or beside it.
    pub fn add(
        &mut self,
        c: &Content,
        def: usize,
        group: usize,
        at: V2,
        (players, elite): (usize, bool),
        ids: &mut u16,
    ) {
        let (area, d) = (&c.areas[self.area], &c.foes[def]);
        let pos = area.ground.free(at, d.radius + 0.1, self.open);
        *ids = ids.wrapping_add(1);
        let hp = hp_times(area.def.level, players, d.is_boss());
        let id = EnemyId(*ids);
        self.foes
            .push(Foe::new(id, def, d, group, pos, (hp, elite), &mut self.rng));
    }

    /// The number of players here has changed: enemies keep the part of their health they have.
    pub fn rescale(&mut self, c: &Content, players: usize) {
        let level = c.areas[self.area].def.level;
        for f in &mut self.foes {
            let d = &c.foes[f.def];
            let size = if f.elite { 1.8 } else { 1.0 };
            let max = d.hp * size * hp_times(level, players, d.is_boss());
            f.hp *= max / f.hp_max;
            f.hp_max = max;
        }
    }

    // ---- Dangers of the place ----------------------------------------------------------------

    fn hazards(&mut self, area: &Area, at: u32, dt: f32, prey: &[Option<Prey>; 8]) {
        for (i, h) in area.def.hazards.iter().enumerate() {
            let inside: Vec<V2> = prey
                .iter()
                .flatten()
                .map(|p| p.pos)
                .filter(|p| h.zone.contains(*p))
                .collect();
            if inside.is_empty() {
                continue;
            }
            // (More players, more stones.)
            self.hazards[i] -= dt * inside.len() as f32;
            if self.hazards[i] > 0.0 {
                continue;
            }
            self.hazards[i] = self.rng.range(h.every[0], h.every[1]);
            let near = inside[self.rng.below(inside.len())];
            let pos = area
                .ground
                .free(self.rng.around(near, h.near), 0.3, self.open);
            let damage = h.damage * crate::content::level_times(area.def.level);
            self.falling.push((h.windup, pos, h.radius, damage));
            self.danger(Zone {
                at,
                kind: ZoneKind::Hazard(i as u8),
                pos: pos.into(),
                radius: (h.radius * 16.0) as u8,
                windup: (h.windup * 1000.0) as u16,
                life: 0,
                damage: damage as u16,
            });
        }
    }

    fn danger(&mut self, z: Zone) {
        self.zones.push(z);
        self.out
            .push((Scope::Near(z.pos.into()), ServerMsg::Zone(z)));
    }

    fn come_down(&mut self, c: &Content, at: u32, dt: f32) {
        for f in &mut self.falling {
            f.0 -= dt;
        }
        while let Some(i) = self.falling.iter().position(|f| f.0 <= 0.0) {
            let (_, pos, radius, damage) = self.falling.swap_remove(i);
            let hit = self
                .foes
                .iter()
                .filter(|f| f.awake && f.pos.dist(pos) < radius);
            let hit: Vec<(EnemyId, V2)> = hit.map(|f| (f.id, (f.pos - pos).unit())).collect();
            for (id, push) in hit {
                let blow = Blow {
                    damage,
                    stagger: 30.0,
                    crit: false,
                    push,
                    by: None,
                };
                self.blow(c, at, id, blow);
            }
        }
    }

    // ---- Enemies -------------------------------------------------------------------------------

    fn find_ways(&mut self, area: &Area, dt: f32, prey: &[Option<Prey>; 8]) {
        // One a step at most, so that no step is much longer than others.
        let mut due = None;
        for (i, p) in prey.iter().enumerate() {
            self.flow_age[i] += dt;
            let Some(p) = p else {
                self.flows[i] = None;
                self.flow_age[i] = 9.0;
                continue;
            };
            let stale = self.flow_age[i] > FLOW_SECS;
            if stale && due.is_none_or(|(j, _): (usize, V2)| self.flow_age[i] > self.flow_age[j]) {
                due = Some((i, p.pos));
            }
        }
        if let Some((i, pos)) = due
            && self.foes.iter().any(|f| f.awake)
        {
            // (Still there: the way is, too.)
            let same = self.flows[i].as_ref().filter(|f| f.open == self.open);
            if same.and_then(|f| f.distance(pos)).is_none_or(|d| d > 0.4) {
                self.flows[i] = Some(area.ground.flow(pos, self.open, FLOW_REACH));
            }
            self.flow_age[i] = 0.0;
        }
    }

    fn act(
        &mut self,
        c: &Content,
        area: &Area,
        at: u32,
        dt: f32,
        prey: &[Option<Prey>; 8],
        ids: &mut u16,
    ) {
        let mate = |f: &Foe| Mate {
            pos: f.pos,
            def: f.def,
            radius: c.foes[f.def].radius,
            weight: c.foes[f.def].weight,
            awake: f.awake,
            buried: f.act == Act::Hidden,
            hurt: f.hp < f.hp_max * 0.75,
        };
        let mates: Vec<Mate> = self.foes.iter().map(mate).collect();
        let mut turns = Turns::default();
        for (i, g) in self.gaps.iter_mut().enumerate() {
            *g -= dt;
            turns.gap[i] = *g;
        }
        for f in &self.foes {
            f.count(&c.foes[f.def], &mut turns);
        }
        let around = Around {
            ground: &area.ground,
            open: self.open,
            prey,
            flows: &self.flows,
            mates: &mates,
            at,
            dt,
        };
        let mut order: Vec<usize> = (0..self.foes.len()).collect();
        order.sort_by(|a, b| self.foes[*b].waited.total_cmp(&self.foes[*a].waited));
        let (mut landed, mut seen) = (Vec::new(), Vec::new());
        for i in order {
            let f = &mut self.foes[i];
            let d = &c.foes[f.def];
            if !f.awake && f.act == Act::Idle {
                let sees = |p: &Prey| {
                    let r = p.pos.dist(f.pos);
                    r < d.sight && area.ground.clear(f.pos, p.pos, 0.2, self.open)
                };
                if prey.iter().flatten().any(sees) {
                    seen.push(f.group);
                }
            }
            let (id, pos) = (f.id, f.pos);
            f.step(d, &around, &mut turns, &mut self.rng, |deed| match deed {
                Deed::Say(m) => self.out.push((Scope::Near(pos), m)),
                Deed::Lands => landed.push(id),
            });
        }
        self.gaps = turns.gap;
        self.apart(c, area);
        for g in seen {
            self.wake(g);
        }
        for id in landed {
            self.lands(c, area, at, id, ids);
        }
    }

    /// Nobody stands inside of somebody else, whatever they do.
    fn apart(&mut self, c: &Content, area: &Area) {
        let foes = &mut self.foes;
        for i in 1..foes.len() {
            let (before, rest) = foes.split_at_mut(i);
            let a = &mut rest[0];
            for b in before {
                let (da, db) = (&c.foes[a.def], &c.foes[b.def]);
                let gap = (da.radius + db.radius) * 0.9;
                let off = a.pos - b.pos;
                if off.dot(off) >= gap * gap || a.act == Act::Hidden || b.act == Act::Hidden {
                    continue;
                }
                let to = if off == V2::ZERO {
                    v2(1.0, 0.0)
                } else {
                    off.unit()
                };
                let by = to * ((gap - off.len()) * 0.5);
                let share = db.weight / (da.weight + db.weight);
                a.shift(da, &area.ground, self.open, by * share);
                b.shift(db, &area.ground, self.open, -by * (1.0 - share));
            }
        }
    }

    /// The announced attack happens. Players see to it themselves whether it hits them.
    fn lands(&mut self, c: &Content, area: &Area, at: u32, id: EnemyId, ids: &mut u16) {
        let Some(f) = self.foes.iter().find(|f| f.id == id) else {
            return;
        };
        let (d, i) = (&c.foes[f.def], f.attack);
        let (def, from, dir, group) = (d.attack(i), f.from, f.dir, f.group);
        let marks = if f.marks.is_empty() {
            vec![from]
        } else {
            f.marks.clone()
        };
        let level = crate::content::level_times(area.def.level);
        match def.strike {
            Strike::Shots { count, degrees, .. } => {
                let n = f32::from(count);
                // (All around: the last is not on top of the first.)
                let gap = if degrees >= 360.0 {
                    degrees / n
                } else {
                    degrees / (n - 1.0).max(1.0)
                };
                let first = dir.angle() - (gap * (n - 1.0) / 2.0).to_radians();
                let dirs = (0..count).map(|k| first + (gap * f32::from(k)).to_radians());
                let shots = ServerMsg::Shots {
                    at,
                    enemy: id,
                    kind: d.id,
                    attack: i as u8,
                    from: from.into(),
                    dirs: dirs.map(knell_protocol::Angle::new).collect(),
                };
                self.out.push((Scope::Near(from), shots));
            }
            Strike::Aura {
                radius,
                heal,
                haste,
            } => {
                for m in self.foes.iter_mut().filter(|m| m.awake && m.id != id) {
                    if m.pos.dist(from) < radius && !c.foes[m.def].is_boss() {
                        m.hp = (m.hp + m.hp_max * heal).min(m.hp_max);
                        m.haste = haste;
                    }
                }
            }
            Strike::Call { foe, count, radius } => {
                let Some(kind) = c.foes.iter().position(|f| f.id == foe.0) else {
                    return;
                };
                for _ in 0..count {
                    let place = self.rng.around(from, radius);
                    self.add(c, kind, group, place, (1, false), ids);
                    let new = self.foes.last_mut().expect("just added");
                    new.awake = true;
                    new.begin(Act::Rise, RISE);
                }
            }
            _ => {}
        }
        if let Some(l) = def.leaves {
            for m in marks {
                self.danger(Zone {
                    at,
                    kind: ZoneKind::Attack {
                        kind: d.id,
                        attack: i as u8,
                    },
                    pos: m.into(),
                    radius: (l.radius * 16.0) as u8,
                    windup: 0,
                    life: (l.secs * 1000.0) as u16,
                    damage: (l.damage * level).round() as u16,
                });
            }
        }
    }

    // ---- What players do to them ---------------------------------------------------------------

    /// A blow lands. Nothing happens if the enemy is gone or can't be hit.
    pub fn blow(&mut self, c: &Content, at: u32, id: EnemyId, b: Blow) {
        let Some(i) = self.foes.iter().position(|f| f.id == id) else {
            return;
        };
        let ground = &c.areas[self.area].ground;
        let f = &mut self.foes[i];
        let d = &c.foes[f.def];
        if f.untouchable() {
            return;
        }
        let guard = f.guarded(d, b.push).filter(|_| b.by.is_some());
        let mut damage = b.damage * guard.unwrap_or(1.0);
        let armoured = f.armour > 0.0;
        let mut burst = false;
        if armoured {
            f.armour -= damage;
            burst = f.armour <= 0.0;
            damage *= 0.4;
        }
        let damage = damage.round().max(1.0);
        f.hp -= damage;
        if let Some(by) = b.by {
            f.anger[by] += damage;
            let kind = HitKind {
                crit: b.crit,
                blocked: guard.is_some(),
                armoured,
            };
            let said = damage.min(60_000.0) as u16;
            let hit = ServerMsg::Hit {
                at,
                enemy: id,
                by: knell_protocol::PlayerId(by as u8),
                damage: said,
                kind,
            };
            self.out.push((Scope::Near(f.pos), hit));
        }
        if guard.is_none() {
            f.push(d, ground, self.open, b.push);
        }
        let (pos, group) = (f.pos, f.group);
        if f.hp <= 0.0 {
            return self.die(c, i, b.by);
        }
        if f.next_phase(d) {
            let phase = f.phase as u8;
            self.out
                .push((Scope::Near(pos), ServerMsg::Cancel { at, enemy: id }));
            let phase = ServerMsg::Phase {
                at,
                enemy: id,
                kind: d.id,
                phase,
            };
            self.out.push((Scope::Area, phase));
        } else if burst {
            self.crack(c, at, i);
        } else if guard.is_none() && !(armoured && b.stagger < 25.0) {
            // (Armour holds against light blows.)
            let firm = f.act == Act::Windup && d.attack(f.attack).firm;
            if f.shake(d, b.stagger) && !firm {
                self.unbalance(at, i, if d.is_boss() { 1.8 } else { 0.8 });
            }
        }
        self.wake(group);
    }

    fn unbalance(&mut self, at: u32, i: usize, secs: f32) {
        let f = &mut self.foes[i];
        if f.act == Act::Windup {
            let cancel = ServerMsg::Cancel { at, enemy: f.id };
            self.out.push((Scope::Near(f.pos), cancel));
        }
        f.stagger(secs);
    }

    /// Its armour is gone: a good moment for everybody.
    fn crack(&mut self, c: &Content, at: u32, i: usize) {
        let f = &mut self.foes[i];
        f.armour = 0.0;
        self.out
            .push((Scope::Near(f.pos), ServerMsg::Cracked { at, enemy: f.id }));
        let secs = if c.foes[f.def].is_boss() { 3.0 } else { 1.5 };
        self.unbalance(at, i, secs);
    }

    fn die(&mut self, c: &Content, i: usize, by: Option<usize>) {
        let foe = self.foes.remove(i);
        let boss = c.foes[foe.def].is_boss();
        let group = foe.group;
        self.dead.push(Death { foe, by });
        self.wake(group);
        if boss {
            // Those it has called fall with it.
            while let Some(j) = self.foes.iter().position(|f| f.group == group) {
                self.die(c, j, None);
            }
        }
    }

    /// Rings a bell at `pos`: whoever is near is thrown off balance and loses armour.
    pub fn ring(&mut self, c: &Content, at: u32, pos: V2, (radius, times): (f32, f32), by: Blow) {
        let toll = &c.hero.toll;
        let near = self
            .foes
            .iter()
            .filter(|f| f.pos.dist(pos) < radius + c.foes[f.def].radius);
        let ids: Vec<EnemyId> = near.map(|f| f.id).collect();
        for id in ids {
            let Some(i) = self.foes.iter().position(|f| f.id == id) else {
                continue;
            };
            let f = &mut self.foes[i];
            if f.act == Act::Hidden && f.awake {
                // Sound goes under the ground, too.
                f.begin(Act::Rise, RISE);
            }
            if f.untouchable() {
                continue;
            }
            let boss = c.foes[f.def].is_boss();
            let had = f.armour > 0.0;
            f.armour -= toll.crack * times;
            if had && f.armour <= 0.0 {
                self.crack(c, at, i);
            } else if !boss && !had {
                self.unbalance(at, i, 1.3 * times.min(1.6));
            }
            let pos = (self.foes[i].pos - pos).unit() * (1.2 * times);
            let blow = Blow {
                damage: by.damage * times,
                stagger: 0.0,
                push: pos,
                ..by
            };
            self.blow(c, at, id, blow);
        }
    }
}

/// What the health of an enemy is multiplied with.
fn hp_times(level: u8, players: usize, boss: bool) -> f32 {
    let more = players.saturating_sub(1) as f32;
    crate::content::level_times(level) * (1.0 + more * if boss { 0.85 } else { 0.35 })
}
