//! What a place does by itself: water, clouds, roots, nets, events. (Fire and wind: `run.rs`.)

use knell_protocol::{Act, EnemyId, EventState, PlayerId, ServerMsg};

use crate::cloud::{Cloud, CloudDef};
use crate::content::{Area, Content, EventDef, Mind};
use crate::foe::{Foe, Prey};
use crate::geom::{V2, on_segment, v2};
use crate::run::{Run, Scope};
use crate::tide::Depth;

/// A group for all who belong to none: nobody has to kill them to get on.
pub const NOBODY: usize = usize::MAX;
/// Those who come against event `i` are of group `EVENT + i`.
pub const EVENT: usize = 1000;
/// So long a root takes to grow. The way is still open then.
pub const GROWS: f32 = 1.7;
/// Roots do not close on anybody nearer than this.
const SPACE: f32 = 1.1;
/// Clouds that seek look where to go so often.
const AIMS: u32 = 500;
/// A Toll drives a cloud away for so long, and so fast.
const BLOWN: u32 = 1700;
const BLOWS: f32 = 4.5;
/// Those who seek are scattered for so long.
const SCATTERED: u32 = 5000;
const CLOUDS: usize = 24;

/// An event of the area, as it stands.
#[derive(Debug, Clone, Default)]
pub struct Going {
    pub state: EventState,
    /// Of each place: how full it is, 0 to 1, and for how many seconds it stays full.
    pub points: Vec<(f32, f32)>,
    waves: usize,
    /// Seconds until everybody is told again.
    tell: f32,
}

impl Going {
    pub fn new(points: usize) -> Self {
        Self {
            points: vec![(0.0, 0.0); points],
            ..Self::default()
        }
    }
    pub fn msg(&self, event: usize) -> ServerMsg {
        ServerMsg::Event {
            event: event as u8,
            state: self.state,
            points: self.points.iter().map(|p| (p.0 * 255.0) as u8).collect(),
        }
    }
}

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
                // The wind of the bell is over.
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

    /// A bell is rung: clouds within `radius` are driven away.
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

    // ---- Events --------------------------------------------------------------------------------

    pub(crate) fn events(
        &mut self,
        c: &Content,
        area: &Area,
        (at, dt): (u32, f32),
        prey: &[Option<Prey>; 8],
    ) {
        let level = self.level(area, at);
        for (i, e) in area.def.events.iter().enumerate() {
            if self.events[i].state == EventState::Done {
                continue;
            }
            let near =
                |p: &V2, r: f32| prey.iter().flatten().filter(|q| q.pos.dist(*p) < r).count();
            let mut any = false;
            for (p, at) in self.events[i].points.iter_mut().zip(&e.points) {
                let wet = e.dry && area.waters.depth(*at, level) > Depth::Dry;
                let n = if wet { 0 } else { near(at, e.radius) };
                if e.hold > 0.0 && n > 0 {
                    p.0 = (p.0 + n as f32 * dt / e.hold).min(1.0);
                    p.1 = if p.0 >= 1.0 { e.keep } else { 0.0 };
                } else if p.1 > 0.0 {
                    p.1 -= dt;
                    p.0 = if p.1 > 0.0 { 1.0 } else { 0.0 };
                } else {
                    p.0 = (p.0 - dt / e.keep).max(0.0);
                }
                any |= p.0 > 0.0;
            }
            let there: usize = e.points.iter().map(|p| near(p, 30.0)).max().unwrap_or(0);
            let ev = &mut self.events[i];
            ev.tell -= dt;
            if ev.state == EventState::Waiting && any {
                (ev.state, ev.waves, ev.tell) = (EventState::Running, 0, 0.0);
            } else if ev.state == EventState::Running && there == 0 {
                // Nobody cares any more.
                ev.state = EventState::Waiting;
                ev.points.iter_mut().for_each(|p| *p = (0.0, 0.0));
                self.out.push((Scope::Area, ev.msg(i)));
                self.foes.retain(|f| f.group != EVENT + i);
                continue;
            }
            if ev.state != EventState::Running {
                continue;
            }
            let full = ev.points.iter().all(|p| p.0 >= 0.999);
            if full {
                ev.state = EventState::Done;
            }
            if ev.tell <= 0.0 || full {
                ev.tell = 0.3;
                let m = ev.msg(i);
                self.out.push((Scope::Area, m));
            }
            if full {
                self.won.push(i);
                self.foes
                    .retain(|f| f.group != EVENT + i || f.awake && f.act == Act::Riding);
                continue;
            }
            self.against(c, i, e, there);
        }
    }

    /// Those who come to stop it.
    fn against(&mut self, c: &Content, i: usize, e: &EventDef, there: usize) {
        let alive = self.foes.iter().filter(|f| f.group == EVENT + i).count();
        let n = self.events[i].waves;
        if alive <= 2
            && let Some(wave) = e.waves.get(n)
        {
            self.events[i].waves += 1;
            self.spawn(c, EVENT + i, wave, there, true);
        }
    }

    /// A bell was rung at `pos`. `peal`: by two at once.
    pub(crate) fn rung(&mut self, area: &Area, pos: V2, peal: bool) {
        for (e, ev) in area.def.events.iter().zip(&mut self.events) {
            if e.toll <= 0.0 || ev.state == EventState::Done {
                continue;
            }
            for (p, at) in ev.points.iter_mut().zip(&e.points) {
                if at.dist(pos) < e.radius + 3.0 {
                    p.0 = (p.0 + if peal { 1.0 } else { e.toll }).min(1.0);
                    p.1 = if p.0 >= 1.0 { e.keep } else { 0.0 };
                }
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
