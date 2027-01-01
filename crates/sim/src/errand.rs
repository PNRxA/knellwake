//! Things to do that are no fight: events, and the steps of the story. Light, pour, hold, carry,
//! lead, follow, outrun, defend, choose.
//!
//! **None of them can be lost for good**: whatever goes wrong puts it back to its beginning, close
//! by, and a thing or a person is always either where it began, with somebody, or on the ground
//! where it can be got at.

use knell_protocol::{Act, EnemyId, EventState, PlayerId, Pos, ServerMsg};

use crate::content::{Area, Content, EventDef, OutrunDef};
use crate::foe::Prey;
use crate::geom::V2;
use crate::ground::Flow;
use crate::place::NOBODY;
use crate::run::{Run, Scope, Stage};
use crate::tide::Depth;

/// Those who come against event `i` are of group `EVENT + i`.
pub const EVENT: usize = 1000;
/// Things are picked up from so near.
const REACH: f32 = 1.1;
/// Seconds before a thing that was dropped can be picked up again.
const DROPPED: f32 = 0.8;
/// Whoever is led is afraid of enemies as near as this, and gets up again for friends as near.
const AFRAID: f32 = 2.4;
const BESIDE: f32 = 2.2;
/// Whoever is caught by what comes after them is put so many metres ahead of it.
const AHEAD: f32 = 7.0;
/// How often everybody is told how it goes.
const TELL: f32 = 0.25;
/// Whoever is led and frightened by Pourings hears one from so far, and runs so many times as fast.
const HEARS: f32 = 10.0;
const BOLTS: f32 = 1.7;

/// An event of the area, as it stands.
#[derive(Debug, Clone, Default)]
pub struct Going {
    pub state: EventState,
    /// Of each place: how full it is, 0 to 1, and for how many seconds it stays full.
    pub points: Vec<(f32, f32)>,
    waves: usize,
    /// Seconds until everybody is told again.
    tell: f32,
    /// Seconds left, of whatever is counted.
    left: f32,
    /// The thing, or the front of what comes: where it is, and in whose hands.
    pub at: V2,
    pub by: Option<usize>,
    /// Seconds until it can be picked up.
    dropped: f32,
    /// Whoever is led.
    who: Option<EnemyId>,
    /// The way to where it ends, for gates that were open then.
    way: Option<Flow>,
    /// How far what comes after them still has to go; how far whoever is led still runs away, and
    /// which way.
    front: f32,
    away: V2,
}

impl Going {
    pub fn new(e: &EventDef) -> Self {
        let full = if e.defend > 0.0 { 1.0 } else { 0.0 };
        Self {
            points: vec![(full, 0.0); e.points.len()],
            at: e.points.first().copied().unwrap_or_default(),
            ..Self::default()
        }
    }

    pub fn done(e: &EventDef) -> Self {
        Self {
            state: EventState::Done,
            points: vec![(1.0, 0.0); e.points.len()],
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

    pub fn errand(&self, event: usize) -> ServerMsg {
        ServerMsg::Errand {
            event: event as u8,
            by: self.by.map(|i| PlayerId(i as u8)),
            at: Pos::from(self.at),
            left: (self.left.max(0.0) * 10.0).ceil() as u16,
        }
    }
}

type Preys = [Option<Prey>; 8];

fn near(prey: &Preys, p: V2, r: f32) -> usize {
    let all = prey.iter().flatten();
    all.filter(|q| q.pos.dist(p) < r).count()
}

/// Points that are kept for so many seconds are kept however far away everybody is.
const FOR_GOOD: f32 = 3600.0;

impl Run {
    /// Whether an event can begin: everything it comes after is done.
    pub fn ready(&self, area: &Area, e: &EventDef) -> bool {
        e.after.iter().all(|k| {
            let here = area.def.event(k);
            match here {
                Some(i) => self.events[i].state == EventState::Done,
                None => self.known.contains(k) || self.stands_clear(area, k),
            }
        })
    }

    fn stands_clear(&self, area: &Area, group: &str) -> bool {
        let i = area.def.groups.iter().position(|g| g.key == group);
        i.is_some_and(|i| self.stages[i] == Stage::Cleared)
    }

    pub(crate) fn errands(&mut self, c: &Content, area: &Area, (at, dt): (u32, f32), prey: &Preys) {
        for (i, e) in area.def.events.iter().enumerate() {
            if self.events[i].state == EventState::Done || !self.ready(area, e) {
                continue;
            }
            let there = e.points.iter().map(|p| near(prey, *p, 30.0)).max();
            // (Or where they have let fall what they carry.)
            let lies = self.events[i].at;
            let fallen = e.carry.as_ref().map_or(0, |_| near(prey, lies, 30.0));
            let there = there.unwrap_or(0).max(fallen);
            let before = self.events[i].state;
            let mut g = std::mem::take(&mut self.events[i]);
            g.dropped -= dt;
            let done = if let Some(d) = &e.carry {
                self.carry(area, e, &mut g, (d.to, d.secs), dt, prey)
            } else if e.lead.is_some() {
                self.lead(c, area, e, &mut g, dt, prey)
            } else if let Some(d) = &e.outrun {
                self.outrun(area, e, &mut g, d, (at, dt), prey)
            } else if e.defend > 0.0 {
                self.defend(i, e, &mut g, dt, prey)
            } else if e.choose > 0 {
                g.state == EventState::Done
            } else {
                let level = self.level(area, at);
                let high = level > crate::tide::HIGH;
                let dry = |p: V2| match (e.dry, e.high) {
                    (_, true) => high,
                    (true, _) => area.waters.depth(p, level) == Depth::Dry,
                    _ => true,
                };
                Self::fill(e, &mut g, dt, prey, dry)
            };
            // Nobody cares any more.
            // (What was found stays found: `FOR_GOOD`. What is laid stays laid for its time.)
            let kept =
                (e.keep >= FOR_GOOD || e.waves.is_empty()) && g.points.iter().any(|p| p.0 >= 1.0);
            let carried = g.by.is_some() || e.lead.is_some() || e.outrun.is_some() || kept;
            if g.state == EventState::Running && there == 0 && !carried && !done {
                g = Going::new(e);
                if e.defend > 0.0 {
                    self.lost(i);
                }
                self.foes.retain(|f| f.group != EVENT + i);
            }
            if done {
                g.state = EventState::Done;
            }
            g.tell -= dt;
            if g.tell <= 0.0 && g.state == EventState::Running || g.state != before {
                g.tell = TELL;
                self.out.push((Scope::Area, g.msg(i)));
                let counts = (e.hold > 0.0 || e.pour > 0.0) && e.keep < FOR_GOOD;
                if e.carry.is_some()
                    || e.lead.is_some()
                    || e.outrun.is_some()
                    || e.defend > 0.0
                    || counts
                {
                    self.out.push((Scope::Area, g.errand(i)));
                }
            }
            let runs = g.state == EventState::Running;
            self.events[i] = g;
            if done {
                self.won.push(i);
                if let Some(d) = e.carry.as_ref().filter(|_| e.fire > 0.0) {
                    self.ignite(area, at, d.to, e.fire);
                }
                self.foes
                    .retain(|f| f.group != EVENT + i || f.awake && f.act == Act::Riding);
                self.gates(c);
            } else if runs {
                self.against(c, i, e, there.max(1));
            }
        }
    }

    /// Points that are filled by standing there, or by Pourings.
    fn fill(e: &EventDef, g: &mut Going, dt: f32, prey: &Preys, dry: impl Fn(V2) -> bool) -> bool {
        let mut any = false;
        for (p, at) in g.points.iter_mut().zip(&e.points) {
            let n = if !dry(*at) {
                0
            } else {
                near(prey, *at, e.radius)
            };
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
        // (How long the first of them goes on, if that is counted.)
        let full = g.points.iter().filter(|p| p.0 >= 1.0).map(|p| p.1);
        let first = full.fold(f32::MAX, f32::min);
        g.left = if first < FOR_GOOD { first } else { 0.0 };
        if any && g.state == EventState::Waiting {
            g.state = EventState::Running;
        }
        g.points.iter().all(|p| p.0 >= 0.999)
    }

    fn carry(
        &mut self,
        area: &Area,
        e: &EventDef,
        g: &mut Going,
        (to, secs): (V2, f32),
        dt: f32,
        prey: &Preys,
    ) -> bool {
        let from = e.points[0];
        let bearer = g.by.and_then(|i| prey[i]);
        match bearer {
            Some(p) if !p.rolls => g.at = p.pos,
            // (Down, gone, or rolling: it lies where it was last.)
            _ if g.by.is_some() => {
                g.at = area.ground.free(g.at, 0.6, self.open);
                (g.by, g.dropped) = (None, DROPPED);
            }
            _ if g.dropped <= 0.0 => {
                let all = prey.iter().enumerate();
                let all = all.filter_map(|(i, p)| p.map(|p| (i, p.pos.dist(g.at))));
                let who = all.filter(|(_, d)| *d < REACH);
                if let Some((i, _)) = who.min_by(|a, b| a.1.total_cmp(&b.1)) {
                    g.by = Some(i);
                    if g.state == EventState::Waiting {
                        (g.state, g.left) = (EventState::Running, secs * self.patience);
                    }
                }
            }
            _ => {}
        }
        if g.state != EventState::Running {
            return false;
        }
        if g.by.is_some() && g.at.dist(to) < e.radius {
            return true;
        }
        if secs > 0.0 {
            g.left -= dt;
            if g.left <= 0.0 {
                // Once more.
                *g = Going {
                    dropped: DROPPED * 2.0,
                    at: from,
                    ..Going::new(e)
                };
            }
        }
        false
    }

    /// Player `seat` is hurt: whatever they carry falls.
    pub fn hurt(&mut self, seat: usize) {
        for g in &mut self.events {
            // (A thing that falls has no way it runs along.)
            if g.by == Some(seat) && g.front <= 0.0 {
                (g.by, g.dropped) = (None, DROPPED);
            }
        }
    }

    fn lead(
        &mut self,
        c: &Content,
        area: &Area,
        e: &EventDef,
        g: &mut Going,
        dt: f32,
        prey: &Preys,
    ) -> bool {
        let Some(d) = &e.lead else { return false };
        let at = g
            .who
            .and_then(|id| self.foes.iter().position(|f| f.id == id));
        let k = match at {
            Some(k) => k,
            None => {
                let Some(def) = c.foe_index(&d.foe) else {
                    return false;
                };
                self.add(c, def, NOBODY, g.at, (1, false));
                let k = self.foes.len() - 1;
                (self.foes[k].pos, self.foes[k].awake) = (g.at, true);
                g.who = Some(self.foes[k].id);
                k
            }
        };
        let pos = self.foes[k].pos;
        let scared = self.foes.iter().any(|f| {
            let calm = matches!(f.act, Act::Idle | Act::Hidden | Act::Posed);
            f.awake && !calm && f.group != NOBODY && f.pos.dist(pos) < AFRAID
        });
        let close = near(prey, pos, d.near) > 0;
        let f = &mut self.foes[k];
        g.at = pos;
        // (They get through wherever their friends do.)
        let body = c.foes[f.def].radius.min(0.4);
        if g.state == EventState::Waiting {
            if close {
                g.state = EventState::Running;
            }
            return false;
        }
        if scared {
            if f.act != Act::Stagger {
                f.begin(Act::Stagger, 0.0);
            }
            return false;
        }
        if f.act == Act::Stagger && near(prey, pos, BESIDE) == 0 {
            return false;
        }
        if g.front > 0.0 {
            // Frightened by a Pouring: off it goes, and waits there.
            let by = (c.foes[f.def].speed * BOLTS * dt).min(g.front);
            let to = area.ground.slide(pos, g.away * by, body, self.open);
            g.front = if to.dist(pos) < by * 0.3 {
                0.0
            } else {
                g.front - by
            };
            (f.pos, f.face) = (to, g.away.angle());
            if f.act != Act::Move {
                f.begin(Act::Move, 0.0);
            }
            return false;
        }
        let there = pos.dist(d.to) < e.radius;
        // Behind them, not under their feet.
        let nearest = prey.iter().enumerate();
        let nearest = nearest.filter_map(|(i, p)| Some((i, p.as_ref()?.pos)));
        let nearest = nearest.min_by(|a, b| a.1.dist(pos).total_cmp(&b.1.dist(pos)));
        let seat = nearest.map(|n| n.0);
        let nearest = nearest.map(|n| n.1);
        let goes = close
            && (d.ahead || nearest.is_some_and(|p| p.dist(pos) > 1.4 || p.dist(d.to) < e.radius));
        if !goes || there {
            if f.act != Act::Idle {
                f.begin(Act::Idle, 0.0);
            }
            if there {
                let id = f.id;
                self.foes.retain(|f| f.id != id);
            }
            return there;
        }
        if g.way
            .as_ref()
            .is_none_or(|w| w.open.gates != self.open.gates)
        {
            g.way = Some(area.ground.flow(d.to, self.open, 3000.0));
        }
        let step = c.foes[f.def].speed * dt;
        // (Who does not know the way goes after the nearest friend.)
        let goal = if d.ahead { None } else { nearest };
        let way = match goal {
            Some(p) if area.ground.clear(pos, p, body + 0.1, self.open) => (p - pos).unit(),
            // (Round the corner, the same way as the enemies.)
            _ => {
                let after = seat.filter(|_| !d.ahead);
                let after = after.and_then(|i| self.flows[i].as_ref());
                let after = after.and_then(|w| w.next(pos));
                let own = || g.way.as_ref().and_then(|w| w.next(pos));
                after.or_else(own).unwrap_or_default()
            }
        };
        f.pos = area.ground.slide(pos, way * step, body, self.open);
        if way != V2::ZERO {
            f.face = way.angle();
        }
        if f.act != Act::Move {
            f.begin(Act::Move, 0.0);
        }
        false
    }

    fn outrun(
        &mut self,
        area: &Area,
        e: &EventDef,
        g: &mut Going,
        d: &OutrunDef,
        (at, dt): (u32, f32),
        prey: &Preys,
    ) -> bool {
        let to = d.to;
        let from = e.points[0];
        if g.state == EventState::Waiting {
            if near(prey, from, e.radius) == 0 {
                return false;
            }
            let way = area.ground.flow(to, self.open, 3000.0);
            let Some(length) = way.distance(area.ground.free(from, 0.6, self.open)) else {
                return false;
            };
            (g.state, g.left, g.front) =
                (EventState::Running, d.wait * self.patience, length + 3.0);
            g.way = Some(way);
            return false;
        }
        let Some(way) = &g.way else {
            *g = Going::new(e);
            return false;
        };
        if g.left > 0.0 {
            g.left -= dt;
        } else {
            g.front -= d.speed / self.patience * dt;
        }
        let open = self.open;
        // The middle of it, for those who draw it.
        let on = |far: f32| {
            let mut p = area.ground.free(from, 0.6, open);
            for _ in 0..4000 {
                if way.distance(p).is_some_and(|d| d <= far) {
                    break;
                }
                let Some(d) = way.next(p) else { break };
                p = area.ground.slide(p, d * 0.25, 0.35, open);
            }
            p
        };
        g.at = on(g.front);
        let here: Vec<(usize, V2)> = prey
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.map(|p| (i, p.pos)))
            .collect();
        if here.is_empty() {
            *g = Going::new(e);
            return false;
        }
        if d.fire > 0.0 && g.left <= 0.0 {
            // (Behind it. What lies in front of it is still to be run over.)
            self.ignite(area, at, on(g.front + d.fire), d.fire);
        }
        if d.load && g.by.is_none_or(|i| prey[i].is_none()) {
            // Nobody is left behind.
            let nearest = here.iter().min_by(|a, b| {
                let far = |p: &V2| p.dist(g.at);
                far(&a.1).total_cmp(&far(&b.1))
            });
            g.by = nearest.map(|n| n.0);
        }
        let ends = g.front < AHEAD;
        for (i, p) in &here {
            let behind = way.distance(*p).is_none_or(|d| d > g.front);
            // (Those who only stand around somewhere else are left alone.)
            let runs = p.dist(g.at) < 14.0 || ends;
            if behind && runs {
                let ahead = if ends { to } else { on(g.front - AHEAD) };
                self.shoved.push((*i, ahead));
            }
        }
        ends || here.iter().all(|(_, p)| p.dist(to) < e.radius)
    }

    fn defend(&mut self, i: usize, e: &EventDef, g: &mut Going, dt: f32, prey: &Preys) -> bool {
        if g.state == EventState::Waiting {
            if e.points.iter().any(|p| near(prey, *p, e.radius) > 0) {
                (g.state, g.left) = (EventState::Running, e.defend * self.eased(i));
            }
            return false;
        }
        g.left -= dt;
        for (p, at) in g.points.iter_mut().zip(&e.points) {
            let foes = self
                .foes
                .iter()
                .filter(|f| f.group == EVENT + i && f.awake && f.pos.dist(*at) < e.radius + 0.6);
            let n = foes.count() as f32;
            // (Whoever stands there keeps them off.)
            let kept = near(prey, *at, e.radius) as f32;
            let by = if n > kept {
                -(n - kept) * dt / e.keep
            } else {
                dt * 0.02
            };
            p.0 = (p.0 + by / self.patience).clamp(0.0, 1.0);
        }
        if g.points.iter().any(|p| p.0 <= 0.0) {
            *g = Going::new(e);
            self.lost(i);
            self.foes.retain(|f| f.group != EVENT + i);
            return false;
        }
        g.left <= 0.0
    }

    /// Something was not held. It is asked for a little less each time.
    pub(crate) fn lost(&mut self, i: usize) {
        let n = self.failed.entry(i).or_default();
        *n = n.saturating_add(1);
    }

    /// For which part of its time it has to be held now.
    fn eased(&self, i: usize) -> f32 {
        let n = self.failed.get(&i).copied().unwrap_or(0);
        (1.0 - 0.2 * f32::from(n)).max(0.4)
    }

    /// Those who come to stop it.
    fn against(&mut self, c: &Content, i: usize, e: &EventDef, there: usize) {
        if e.waves.is_empty() {
            return;
        }
        let alive = self.foes.iter().filter(|f| f.group == EVENT + i).count();
        let n = self.events[i].waves;
        // (As long as something is held they go on coming.)
        let n = if e.defend > 0.0 { n % e.waves.len() } else { n };
        // (After a second try they come one wave after the other.)
        let tried = self.failed.get(&i).is_some_and(|n| *n >= 2);
        if alive <= if tried { 0 } else { 2 }
            && let Some(wave) = e.waves.get(n)
        {
            // (Nobody grows by failing again and again, or by holding on for ever: each wave is worth
            // something once, and of those who only come to be held off, the first.)
            let round = self.events[i].waves;
            let pays = self.paid.insert((i, n)) && (e.defend <= 0.0 || round == 0);
            self.events[i].waves += 1;
            let from = self.foes.len();
            self.spawn(c, EVENT + i, wave, there, true);
            for f in &mut self.foes[from..] {
                f.spent |= !pays;
            }
        }
    }

    /// A bowl was emptied at `pos`. `feast`: by two at once.
    pub(crate) fn poured(&mut self, area: &Area, pos: V2, feast: bool) {
        for (i, e) in area.def.events.iter().enumerate() {
            let over = self.events[i].state == EventState::Done;
            if let Some(l) = e.lead.as_ref().filter(|l| l.bolts > 0.0) {
                let g = &mut self.events[i];
                let off = g.at - pos;
                if g.state == EventState::Running && off.len() < HEARS {
                    (g.front, g.away) = (l.bolts, off.unit());
                }
            }
            if e.pour <= 0.0 || over || !self.ready(area, e) {
                continue;
            }
            let level = self.level(area, self.now);
            let wet = |p: &V2| e.dry && area.waters.depth(*p, level) > Depth::Dry;
            let keep = e.keep * if e.story { self.patience } else { 1.0 };
            for (p, at) in self.events[i].points.iter_mut().zip(&e.points) {
                if at.dist(pos) < e.radius + 3.0 && !wet(at) {
                    p.0 = (p.0 + if feast { 1.0 } else { e.pour }).min(1.0);
                    p.1 = if p.0 >= 1.0 { keep } else { 0.0 };
                }
            }
        }
    }

    /// Somebody who may do so answers a question. `false`: nobody asked.
    pub(crate) fn choose(&mut self, area: &Area, event: usize, option: u8, from: V2) -> bool {
        let Some(e) = area.def.events.get(event) else {
            return false;
        };
        let asked = option < e.choose
            && self.events[event].state != EventState::Done
            && self.ready(area, e)
            && e.points[0].dist(from) < e.radius + 2.0;
        if asked {
            self.events[event].state = EventState::Done;
            self.events[event].points = vec![(1.0, 0.0); e.points.len()];
            let m = self.events[event].msg(event);
            self.out.push((Scope::Area, m));
            self.chosen.push((event, option));
        }
        asked
    }

    /// Everybody was down, or it is given up: it begins anew.
    pub(crate) fn errands_anew(&mut self, area: &Area) {
        for (i, e) in area.def.events.iter().enumerate() {
            if e.defend > 0.0 && self.events[i].state == EventState::Running {
                self.lost(i);
            }
        }
        for (i, (g, e)) in self.events.iter_mut().zip(&area.def.events).enumerate() {
            if !matches!(g.state, EventState::Done | EventState::Waiting) {
                // (Whoever was led hides where they are.)
                let at = e.lead.as_ref().map(|_| g.at);
                *g = Going::new(e);
                g.at = at.unwrap_or(g.at);
                self.out.push((Scope::Area, g.msg(i)));
                self.out.push((Scope::Area, g.errand(i)));
            }
        }
    }
}
