//! Which way it goes: the place of the present step, the exit that leads there, what opens a way that is
//! shut, and where at the edge of the picture an arrow towards it belongs. No engine; the map, the small
//! map and the arrow all ask here, so they can't disagree.

use std::collections::VecDeque;

use knell_protocol::EventState;
use knell_sim::Flow;
use knell_sim::{Area, Content, Mirror, V2, geom, v2};

use super::atlas::{self, Next, Seen};

/// What somebody follows. Everybody for themselves; forgotten when the game is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Follow {
    #[default]
    Story,
    /// Area by id, event by index.
    Errand(u8, u8),
}

/// What is at a place one is sent to, by index in its area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Event(usize),
    Group(usize),
    Exit(usize),
}

/// A place one is sent to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub what: What,
    /// Where one goes.
    pub at: V2,
    /// Over what the mark hangs, and how high (metres).
    pub over: V2,
    pub high: f32,
    /// From so near it is found: arrow and mark go.
    pub near: f32,
    /// It is somewhere within so many metres, and one has to look for it: no mark.
    pub search: Option<f32>,
}

impl Place {
    fn new(what: What, at: V2, high: f32, near: f32) -> Self {
        Self {
            what,
            at,
            over: at,
            high,
            near,
            search: None,
        }
    }

    fn exit(a: &Area, i: usize) -> Self {
        let e = &a.def.exits[i];
        let at = v2(e.at[0], e.at[1]);
        let over = e
            .door
            .map_or(at, |d| v2((d[0] + d[2]) / 2.0, (d[1] + d[3]) / 2.0));
        Self {
            over,
            ..Self::new(What::Exit(i), at, 2.9, 2.2)
        }
    }
}

/// So large is the part of a map in which one is to search.
const SEARCH: f32 = 13.0;
/// One is sent on from what is shut to what opens it, at most so often.
const DEEP: u8 = 5;
/// Farther than any way on any map.
const FAR: f32 = 9000.0;

/// Ways over the ground of a map that were asked for lately: measuring one takes a few milliseconds.
#[derive(Default)]
pub struct Ways(VecDeque<(u8, V2, Flow)>);

impl Ways {
    /// Whether one can walk from `me` to `at` with these gates open.
    fn there(&mut self, a: &Area, me: V2, at: V2, open: u32) -> bool {
        let same = |w: &(u8, V2, Flow)| w.0 == a.def.id && w.1 == at && w.2.open.gates == open;
        if !self.0.iter().any(same) {
            if self.0.len() > 7 {
                self.0.pop_front();
            }
            let f = a.ground.flow(at, open, FAR);
            self.0.push_back((a.def.id, at, f));
        }
        let f = self.0.iter().find(|w| same(w));
        f.is_some_and(|w| w.2.distance(a.ground.free(me, 0.4, open)).is_some())
    }
}

/// Everything that is asked again and again.
pub struct Look<'a> {
    pub c: &'a Content,
    pub m: &'a Mirror,
    pub me: V2,
    /// Whether an area is in this game.
    pub open: &'a dyn Fn(&str) -> bool,
}

/// Whether an event sends one searching, by its own words.
pub fn is_search(c: &Content, e: &knell_sim::EventDef) -> bool {
    c.words(&e.text).starts_with("Find ")
}

impl Look<'_> {
    fn undone(&self, k: &String) -> bool {
        !self.m.all_done(self.c, std::slice::from_ref(k))
    }

    /// The same in another area, as far as it is known here.
    fn undone_in(&self, a: &Area, k: &str) -> bool {
        if a.def.id == self.m.area.area {
            return self.undone(&k.to_owned());
        }
        match a.def.groups.iter().position(|g| g.key == k) {
            Some(i) => {
                let there = self.m.realm.iter().find(|s| s.area == a.def.id);
                there.is_none_or(|s| s.cleared >> i & 1 == 0)
            }
            None if k.contains('/') => self.undone(&k.to_owned()),
            None => !self.m.has_done(self.c, &format!("{}/{k}", a.def.key)),
        }
    }

    /// Where event `i` of this area is now: the nearest of its places that is not done yet.
    pub(super) fn event(&self, a: &Area, i: usize) -> Option<Place> {
        let e = &a.def.events[i];
        let place = |at, high, near| Place::new(What::Event(i), at, high, near);
        let (state, full) = match self.m.events.get(i) {
            Some((s, p)) => (*s, &p[..]),
            None => (EventState::Waiting, &[][..]),
        };
        let runs = state == EventState::Running;
        let told = self.m.errands.get(&(i as u8));
        let lies = told.map_or(*e.points.first()?, |t| t.at);
        if let Some(d) = &e.carry {
            let held = runs && told.is_some_and(|t| t.by.is_some());
            return Some(if held {
                self.whose(place(d.to, 2.4, 1.0))
            } else {
                place(lies, 1.5, 1.4)
            });
        }
        if let Some(d) = &e.lead {
            // (Whoever goes ahead is followed; whoever comes behind is fetched if they were lost.)
            let lost = self.me.dist(lies) > d.near * 1.5;
            return Some(if runs && !d.ahead && !lost {
                self.whose(place(d.to, 2.4, 2.0))
            } else {
                place(lies, 2.4, 2.5)
            });
        }
        if let Some(d) = e.outrun.as_ref().filter(|_| runs) {
            return Some(place(d.to, 2.4, 2.0));
        }
        let left = e.points.iter().enumerate();
        let left = left.filter(|(n, _)| full.get(*n).is_none_or(|p| *p < 0.99));
        let near = left.min_by(|x, y| x.1.dist(self.me).total_cmp(&y.1.dist(self.me)));
        let at = near.map_or(e.points[0], |(_, p)| *p);
        if is_search(self.c, e) {
            // (Which part of the map that is, `aside` says.)
            let mut p = place(at, 0.0, SEARCH);
            p.search = Some(SEARCH + 1.0);
            return Some(p);
        }
        Some(place(at, 2.4, (e.radius * 0.6).clamp(1.2, 3.0)))
    }

    /// If somebody waits there for what is brought, the mark is over them.
    fn whose(&self, p: Place) -> Place {
        let people = self.m.people(self.c, p.at);
        let who = people.first().filter(|x| x.0.at.dist(p.at) < 3.5);
        let over = who.map_or(p.at, |x| x.0.at);
        Place { over, ..p }
    }

    /// What is to be searched for lies somewhere round the place one is sent to: always to the same side of it, so that
    /// the middle is no answer, and where one can walk.
    fn aside(&self, w: &mut Ways, a: &Area, p: Place) -> Place {
        if p.search.is_none() {
            return p;
        }
        let open = self.m.area.open;
        let first = p.at.x * 1.7 + p.at.z * 2.3;
        let mut round = (0..9).map(|k| {
            let (s, c) = (first + k as f32 * 0.7).sin_cos();
            a.ground.free(p.at + v2(c, s) * (SEARCH * 0.5), 0.6, open)
        });
        let good = |q: &V2| (3.0..SEARCH - 2.0).contains(&q.dist(p.at));
        let at = round.find(|q| good(q) && w.there(a, *q, p.at, open));
        let at = at.unwrap_or(p.at);
        Place { at, over: at, ..p }
    }

    /// Where a group of enemies is waited for.
    pub fn group(a: &Area, i: usize) -> Place {
        let z = a.def.groups[i].zone;
        let at = a.ground.free(v2(z[0], z[1]), 0.5, u32::MAX);
        Place::new(What::Group(i), at, 2.6, z[2])
    }

    /// The first thing to be done for all of `keys` to be done, or whatever has to come before that.
    fn opens(&self, w: &mut Ways, a: &Area, keys: &[String], deep: u8) -> Option<Place> {
        for k in keys.iter().filter(|k| self.undone(k)) {
            if let Some(i) = a.def.event(k) {
                if self.m.ready(self.c, i) {
                    let p = self.event(a, i)?;
                    let p = self.aside(w, a, p);
                    return Some(self.reach(w, a, p, deep));
                }
                if deep > 0 {
                    return self.opens(w, a, &a.def.events[i].after, deep - 1);
                }
            } else if let Some(i) = a.def.groups.iter().position(|g| g.key == *k) {
                return Some(self.reach(w, a, Self::group(a, i), deep));
            } else if let Some((area, _)) = k.split_once('/')
                && let Some(to) = self.c.area_by_key(area)
                && deep > 0
            {
                return self.towards(w, a, to.def.id, deep - 1);
            }
        }
        None
    }

    /// The place itself, or what opens the gate that is in the way.
    pub fn reach(&self, w: &mut Ways, a: &Area, to: Place, deep: u8) -> Place {
        let open = self.m.area.open;
        let gates = a.def.gates.iter().enumerate();
        let shut = gates.filter(|(i, g)| open >> i & 1 == 0 && !g.after.is_empty());
        let shut: Vec<_> = shut.collect();
        if deep == 0 || shut.is_empty() || w.there(a, self.me, to.at, open) {
            return to;
        }
        // The gate that would do it alone; or, if there are several, the nearest.
        let alone = shut
            .iter()
            .find(|(i, _)| w.there(a, self.me, to.at, open | 1 << i));
        let far = |g: &knell_sim::GateDef| {
            let [x0, z0, x1, z1, _] = g.wall;
            geom::on_segment(self.me, v2(x0, z0), v2(x1, z1)).dist(self.me)
        };
        let near = || {
            shut.iter()
                .min_by(|x, y| far(x.1).total_cmp(&far(y.1)))
                .copied()
        };
        let gate = alone.copied().or_else(near);
        gate.and_then(|(_, g)| self.opens(w, a, &g.after, deep - 1))
            .unwrap_or(to)
    }

    /// The first door of the shortest way to another area; shut ones only if there is no other way.
    pub fn door(&self, a: &Area, to: u8) -> Option<usize> {
        let search = |shut_too: bool| {
            let mut been = vec![a.def.id];
            let mut line: VecDeque<(&Area, Option<usize>)> = VecDeque::from([(a, None)]);
            while let Some((x, first)) = line.pop_front() {
                if x.def.id == to {
                    return first;
                }
                for (i, e) in x.def.exits.iter().enumerate() {
                    let free = shut_too || !e.after.iter().any(|k| self.undone_in(x, k));
                    if let Some(b) = self.c.leads(&e.to)
                        && free
                        && (self.open)(&e.to)
                        && !been.contains(&b.def.id)
                    {
                        been.push(b.def.id);
                        line.push_back((b, first.or(Some(i))));
                    }
                }
            }
            None
        };
        search(false).or_else(|| search(true))
    }

    /// Where one goes here to get to another area.
    fn towards(&self, w: &mut Ways, a: &Area, to: u8, deep: u8) -> Option<Place> {
        let i = self.door(a, to)?;
        let e = &a.def.exits[i];
        if deep > 0
            && let Some(first) = self.opens(w, a, &e.after, deep - 1)
        {
            return Some(first);
        }
        Some(self.reach(w, a, Place::exit(a, i), deep))
    }

    /// Where one goes on through exit `i`, or what is to be done first.
    pub fn exit(&self, w: &mut Ways, a: &Area, i: usize) -> Place {
        let e = &a.def.exits[i];
        self.opens(w, a, &e.after, DEEP)
            .unwrap_or_else(|| self.reach(w, a, Place::exit(a, i), DEEP))
    }

    /// An event of this area, as something to go to.
    pub fn step(&self, w: &mut Ways, a: &Area, i: usize) -> Option<Place> {
        let p = self.aside(w, a, self.event(a, i)?);
        Some(self.reach(w, a, p, DEEP))
    }

    /// The errand that is followed. `None`: it is done, or there is no way.
    pub fn errand(&self, w: &mut Ways, area: u8, event: u8) -> Option<Next> {
        let (a, b) = (self.c.area(self.m.area.area)?, self.c.area(area)?);
        let e = b.def.events.get(usize::from(event))?;
        if !self.waits(b, usize::from(event)) {
            return None;
        }
        let place = if a.def.id == area {
            self.step(w, a, usize::from(event))?
        } else {
            self.towards(w, a, area, DEEP)?
        };
        let name = self.c.words(&e.name);
        let words = if a.def.id == area {
            format!("{name}: {}", self.c.words(&e.text))
        } else {
            format!("{name}: in {}", b.def.name)
        };
        Some(Next {
            words,
            at: Some(place.at),
            place: Some(place),
        })
    }

    /// Whether this is still to be done, and can be begun.
    fn waits(&self, b: &Area, i: usize) -> bool {
        let e = &b.def.events[i];
        if b.def.id == self.m.area.area {
            return self.m.ready(self.c, i);
        }
        // (What is not of the story is known only where one is.)
        e.story && self.undone_in(b, &e.key) && !e.after.iter().any(|k| self.undone_in(b, k))
    }

    /// Every errand one can follow: what no way asks for, and has been seen. Those of this area first.
    pub fn errands(&self, w: &mut Ways, seen: &Seen) -> Vec<Follow> {
        let here = self.m.area.area;
        let mut all: Vec<&Area> = self.c.areas.iter().collect();
        all.sort_by_key(|a| a.def.id != here);
        let mut out = Vec::new();
        for a in all {
            let asked = |k: &String| {
                a.def.exits.iter().any(|e| e.after.contains(k))
                    || a.def.gates.iter().any(|g| g.after.contains(k))
            };
            for (i, e) in a.def.events.iter().enumerate() {
                let known = || e.points.iter().any(|p| atlas::has_seen(seen, a, *p));
                if (e.side || !asked(&e.key))
                    && known()
                    && self.errand(w, a.def.id, i as u8).is_some()
                {
                    out.push(Follow::Errand(a.def.id, i as u8));
                }
            }
        }
        out
    }
}

/// What comes next, for the map, the small map and the arrow. An errand that is over gives way to the story.
pub fn next(l: &Look, w: &mut Ways, follow: &mut Follow) -> Option<Next> {
    if let Follow::Errand(area, event) = *follow {
        if let Some(n) = l.errand(w, area, event) {
            return Some(n);
        }
        *follow = Follow::Story;
    }
    atlas::next(l, w)
}

/// The one after this one, and after the last the story again.
pub fn turn(now: Follow, all: &[Follow]) -> Follow {
    let at = all.iter().position(|f| *f == now);
    let next = at.map_or(0, |i| i + 1);
    all.get(next).copied().unwrap_or_default()
}

/// Where an arrow stands, in the pixels of the interface, and where it points to (a unit vector).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sign {
    Arrow { at: (f32, f32), way: (f32, f32) },
    Mark { at: (f32, f32) },
}

/// Left, top, right, bottom of the part of the picture that belongs to the world.
pub type Frame = (f32, f32, f32, f32);

/// `p`: where the thing is in the picture. `boxes`: what else stands there; nothing is drawn over it.
/// An arrow slides along the edge to the next free place, and still points to the thing.
pub fn sign(p: (f32, f32), me: (f32, f32), f: Frame, boxes: &[Frame]) -> Sign {
    let (l, t, r, b) = f;
    let taken = |x: f32, y: f32| {
        let over =
            |q: &&Frame| x > q.0 - HALF && x < q.2 + HALF && y > q.1 - HALF && y < q.3 + HALF;
        boxes.iter().find(over).copied()
    };
    let within = p.0 >= l && p.0 <= r && p.1 >= t && p.1 <= b;
    if within && taken(p.0, p.1).is_none() {
        return Sign::Mark { at: p };
    }
    // From the warden outwards, as far as the frame lets it.
    let me = (me.0.clamp(l + 1.0, r - 1.0), me.1.clamp(t + 1.0, b - 1.0));
    let (dx, dy) = (p.0 - me.0, p.1 - me.1);
    let far = dx.hypot(dy);
    let (dx, dy) = if far < 0.5 {
        (0.0, -1.0)
    } else {
        (dx / far, dy / far)
    };
    let room = |d: f32, less: f32, more: f32| {
        if d > 1e-4 {
            more / d
        } else if d < -1e-4 {
            less / -d
        } else {
            f32::MAX
        }
    };
    let edge = room(dx, me.0 - l, r - me.0).min(room(dy, me.1 - t, b - me.1));
    let k = edge.min(if within { far } else { f32::MAX });
    let at = (me.0 + dx * k, me.1 + dy * k);
    let way = (dx, dy);
    if taken(at.0, at.1).is_none() {
        return Sign::Arrow { at, way };
    }
    // Along the edge to the next free place, on whichever side that is nearer; it still points to the thing.
    let from = along(f, at);
    let round = 2.0 * (r - l + b - t);
    let steps = (0..(round / 4.0) as i32).flat_map(|i| [i as f32 * 2.0, i as f32 * -2.0]);
    let mut places = steps.map(|d| on_edge(f, (from + d).rem_euclid(round)));
    let free = places.find(|q| taken(q.0, q.1).is_none());
    let at = free.unwrap_or(at);
    let (dx, dy) = (p.0 - at.0, p.1 - at.1);
    let far = dx.hypot(dy).max(0.01);
    Sign::Arrow {
        at,
        way: (dx / far, dy / far),
    }
}

/// How far round the frame the place on it is that is nearest to `p`: from the upper left corner, clockwise.
fn along((l, t, r, b): Frame, p: (f32, f32)) -> f32 {
    let (w, h) = (r - l, b - t);
    let (x, y) = ((p.0 - l).clamp(0.0, w), (p.1 - t).clamp(0.0, h));
    let sides = [
        (y, x),
        (w - x, w + y),
        (h - y, w + h + (w - x)),
        (x, 2.0 * w + h + (h - y)),
    ];
    let near = sides.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
    near.map_or(0.0, |s| s.1)
}

fn on_edge((l, t, r, b): Frame, s: f32) -> (f32, f32) {
    let (w, h) = (r - l, b - t);
    match s {
        s if s < w => (l + s, t),
        s if s < w + h => (r, t + s - w),
        s if s < 2.0 * w + h => (r - (s - w - h), b),
        s => (l, b - (s - 2.0 * w - h)),
    }
}

/// Half of what an arrow needs, with a little air.
pub const HALF: f32 = 24.0;

/// Whether anything is shown at all. (A boss is seen without an arrow.)
pub fn shown(on: bool, talks: bool, boss: bool, busy: bool) -> bool {
    on && !talks && !busy && !boss
}

/// How much of it is there: comes and goes softly, never at once. `off`: metres to the place.
pub fn fade(now: f32, want: bool, off: f32, near: f32, dt: f32) -> f32 {
    let want = want && off > near;
    let step = dt / if want { 0.5 } else { 0.35 };
    (now + if want { step } else { -step }).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use knell_sim::Errand;

    fn all_open(_: &str) -> bool {
        true
    }

    /// Somebody who goes only where they are sent, and does there what there is to do.
    struct Walker {
        c: std::sync::Arc<Content>,
        m: Mirror,
        me: V2,
        follow: Follow,
        ways: Ways,
        cleared: std::collections::BTreeMap<u8, u32>,
        been: Vec<String>,
        done: BTreeSet<String>,
    }

    impl Walker {
        fn new(area: &str) -> Self {
            let c = Content::game().unwrap();
            let mut w = Self {
                m: Mirror::default(),
                me: V2::ZERO,
                follow: Follow::Story,
                ways: Ways::default(),
                cleared: Default::default(),
                been: vec![],
                done: BTreeSet::new(),
                c,
            };
            let at = w.c.area_by_key(area).unwrap().def.start;
            w.enter(area, at);
            w
        }

        fn enter(&mut self, key: &str, at: V2) {
            let c = self.c.clone();
            let a = c.area_by_key(key).unwrap();
            self.m.area.area = a.def.id;
            self.m.area.cleared = self.cleared.get(&a.def.id).copied().unwrap_or(0);
            self.m.errands.clear();
            let known = |i: usize| self.m.story.contains_key(&(a.def.id, i as u8));
            let state = |(i, e): (usize, &knell_sim::EventDef)| {
                let s = if known(i) {
                    EventState::Done
                } else {
                    EventState::Waiting
                };
                (s, vec![0.0; e.points.len()])
            };
            self.m.events = a.def.events.iter().enumerate().map(state).collect();
            self.me = at;
            self.been.push(key.to_owned());
            self.gates(a);
        }

        fn gates(&mut self, a: &Area) {
            let open = a.def.gates.iter().enumerate();
            let open = open.filter(|(_, g)| self.m.all_done(&self.c, &g.after));
            self.m.area.open = open.fold(0, |b, (i, _)| b | 1 << i);
        }

        fn next(&mut self) -> Option<Next> {
            let open = &all_open;
            let l = Look {
                c: &self.c,
                m: &self.m,
                me: self.me,
                open,
            };
            next(&l, &mut self.ways, &mut self.follow)
        }

        /// Goes where the arrow points, and does it. `false`: there is nothing more.
        fn go(&mut self) -> bool {
            let c = self.c.clone();
            let a = c.area(self.m.area.area).unwrap();
            let Some(n) = self.next() else { return false };
            let Some(p) = n.place else { return false };
            assert_eq!(n.at, Some(p.at), "map and arrow agree");
            let name = format!("{}: {}: {:?}", a.def.key, n.words, p.what);
            // One can walk there now, through the gates that are open now.
            let way = a.ground.flow(p.at, self.m.area.open, FAR);
            assert!(way.distance(self.me).is_some(), "no way to {name}");
            assert!(p.over.dist(p.at) < 5.5, "the mark hangs elsewhere: {name}");
            self.me = a.ground.free(p.at, 0.4, self.m.area.open);
            match p.what {
                What::Exit(i) => {
                    let e = &a.def.exits[i];
                    assert!(self.m.all_done(&c, &e.after), "shut: {name}");
                    assert!(e.near(self.me, 1.2), "not before the door: {name}");
                    self.cleared.insert(a.def.id, self.m.area.cleared);
                    let known = &mut self.m.realm;
                    known.retain(|s| s.area != a.def.id);
                    known.push(self.m.area);
                    self.enter(&e.to, e.arrive);
                }
                What::Group(i) => {
                    assert!(self.m.area.cleared >> i & 1 == 0, "sent back: {name}");
                    self.m.area.cleared |= 1 << i;
                    self.gates(a);
                }
                What::Event(i) => {
                    assert!(self.m.ready(&c, i), "not to be done yet: {name}");
                    self.act(a, i, &p, &name);
                }
            }
            true
        }

        fn act(&mut self, a: &Area, i: usize, p: &Place, name: &str) {
            let e = &a.def.events[i];
            let runs = self.m.events[i].0 == EventState::Running;
            self.m.events[i].0 = EventState::Running;
            let over;
            let held = |by, at| Errand { by, at, left: 9.0 };
            if let Some(to) = e.carry.map(|d| d.to) {
                let by = self.m.errands.get(&(i as u8)).and_then(|t| t.by);
                over = by.is_some();
                assert!(
                    self.me.dist(if over { to } else { e.points[0] }) < 2.0,
                    "{name}"
                );
                self.m
                    .errands
                    .insert(i as u8, held(Some(self.m.me), self.me));
            } else if let Some(d) = &e.lead {
                over = runs;
                // (Whoever leads us is ahead of us; whoever we lead is with us.)
                let at = if d.ahead { d.to } else { self.me };
                assert!(
                    self.me.dist(if over { d.to } else { e.points[0] }) < 2.5,
                    "{name}"
                );
                self.m.errands.insert(i as u8, held(None, at));
            } else {
                let left = |full: &[f32]| full.iter().filter(|f| **f < 1.0).count();
                let near = |q: &V2| q.dist(self.me);
                let all = e.points.iter().enumerate();
                let all = all.filter(|(n, _)| self.m.events[i].1[*n] < 1.0);
                let (n, d) = all
                    .map(|(n, q)| (n, near(q)))
                    .min_by(|x, y| x.1.total_cmp(&y.1))
                    .unwrap();
                if let Some(r) = p.search {
                    // It is within the ring, and the ring does not say where.
                    assert!(d < r && d > 1.6, "{name}: {d}");
                } else {
                    assert!(d < e.radius, "{name}: {d}");
                }
                self.m.events[i].1[n] = 1.0;
                over = left(&self.m.events[i].1) == 0;
            }
            if over {
                self.m.events[i].0 = EventState::Done;
                self.m.errands.remove(&(i as u8));
                self.m.story.insert((a.def.id, i as u8), 1);
                self.done.insert(format!("{}/{}", a.def.key, e.key));
                self.gates(a);
            }
        }
    }

    const ACT: [&str; 8] = [
        "lych_lane",
        "gatehouse",
        "almonry",
        "graveyard",
        "cloister",
        "scriptorium",
        "undercroft",
        "belfry_court",
    ];

    /// The whole of act 1, by somebody who knows nothing but the arrow.
    #[test]
    fn the_arrow_alone_leads_through_act_one() {
        let mut w = Walker::new("lych_lane");
        for _ in 0..90 {
            if w.been.last().unwrap() == "drove_road" {
                break;
            }
            assert!(w.go(), "nothing to do in {:?}", w.been);
        }
        let mut way: Vec<&str> = ACT.to_vec();
        way.push("drove_road");
        assert_eq!(w.been, way, "each once, and none left out");
        // Everything a door or a gate of act 1 asks for.
        let c = w.c.clone();
        for a in c.areas.iter().filter(|a| a.def.act == 1) {
            let on = a.def.exits.iter().map(|e| &e.after);
            for k in on.flatten().filter(|k| *k != "rope") {
                if a.def.event(k).is_some() {
                    assert!(w.done.contains(&format!("{}/{k}", a.def.key)), "{k}");
                }
            }
        }
        assert!(w.done.contains("belfry_court/frames"), "{:?}", w.done);
    }

    /// Every errand of act 1, chosen where it is and from the first map and the last.
    #[test]
    fn the_arrow_leads_to_every_errand_of_act_one() {
        let c = Content::game().unwrap();
        let mut n = 0;
        for from in ["", "gatehouse", "belfry_court"] {
            for key in ACT {
                let a = c.area_by_key(key).unwrap();
                for (i, e) in a.def.events.iter().enumerate() {
                    let start = if from.is_empty() { key } else { from };
                    let mut w = Walker::new(start);
                    // (Here one is on the way through the story; in the other areas it is all done.)
                    for b in c.areas.iter().filter(|b| b.def.act == 1) {
                        let all = (1u32 << b.def.groups.len()) - 1;
                        let state = knell_protocol::AreaState {
                            area: b.def.id,
                            cleared: all,
                            ..Default::default()
                        };
                        w.cleared
                            .insert(b.def.id, if b.def.key == key { 0 } else { all });
                        w.m.realm.push(state);
                        for (j, f) in b.def.events.iter().enumerate() {
                            if f.story && !f.side && b.def.key != key {
                                w.m.story.insert((b.def.id, j as u8), 1);
                            }
                        }
                    }
                    w.enter(start, w.c.area_by_key(start).unwrap().def.start);
                    let me = Follow::Errand(a.def.id, i as u8);
                    w.follow = me;
                    if !e.story && start != key {
                        // (Whether it is done is known only there.)
                        w.next();
                        assert_eq!(w.follow, Follow::Story, "{key}/{}", e.key);
                        continue;
                    }
                    let goal = format!("{key}/{}", e.key);
                    for _ in 0..60 {
                        if w.done.contains(&goal) {
                            break;
                        }
                        assert!(w.go() && w.follow == me, "{goal} from {start}: lost");
                    }
                    assert!(w.done.contains(&goal), "{goal} from {start}: {:?}", w.been);
                    // Over: the story is shown again.
                    w.next();
                    assert_eq!(w.follow, Follow::Story, "{goal}");
                    n += 1;
                }
            }
        }
        assert!(n >= 40, "{n}");
    }

    #[test]
    fn what_is_to_be_searched_for_is_not_given_away() {
        let c = Content::game().unwrap();
        let act1 = c.areas.iter().filter(|a| a.def.act == 1);
        let all = act1.flat_map(|a| &a.def.events);
        let all: Vec<&str> = all
            .filter(|e| is_search(&c, e))
            .map(|e| e.key.as_str())
            .collect();
        assert_eq!(all, ["spoons", "rope"]);
    }

    #[test]
    fn only_errands_one_has_seen_can_be_chosen_and_the_story_comes_round_again() {
        let mut w = Walker::new("cloister");
        let c = w.c.clone();
        let a = c.area_by_key("cloister").unwrap();
        let mut seen = Seen::new();
        let list = |w: &mut Walker, seen: &Seen| {
            let l = Look {
                c: &c,
                m: &w.m,
                me: w.me,
                open: &all_open,
            };
            l.errands(&mut w.ways, seen)
        };
        assert!(list(&mut w, &seen).is_empty());
        for i in 0..a.def.events.len() {
            atlas::look_around(&mut seen, a, a.def.events[i].points[0]);
        }
        let all = list(&mut w, &seen);
        assert_eq!(all.len(), 3, "{all:?}");
        let mut at = Follow::Story;
        let mut round = vec![];
        for _ in 0..4 {
            at = turn(at, &all);
            round.push(at);
        }
        assert_eq!(round[..3], all[..]);
        assert_eq!(round[3], Follow::Story);
    }

    /// Acts after the first use the same rule: each step has a place one can walk to in that moment.
    #[test]
    fn every_step_of_act_two_has_a_place() {
        let c = Content::everything().unwrap();
        let mut none = BTreeSet::new();
        for a in c.areas.iter().filter(|a| a.def.act == 2) {
            let mut w = Walker::new("lych_lane");
            w.c = c.clone();
            w.enter(&a.def.key, a.def.start);
            let mut left = 60;
            loop {
                left -= 1;
                if left == 0 {
                    none.insert(format!("{}: sent round and round", a.def.key));
                    break;
                }
                let Some(n) = w.next() else {
                    none.insert(format!("{}: nothing", a.def.key));
                    break;
                };
                let Some(p) = n.place else {
                    none.insert(format!("{}: {}", a.def.key, n.words));
                    break;
                };
                let way = a.ground.flow(p.at, w.m.area.open, FAR);
                if way
                    .distance(a.ground.free(w.me, 0.4, w.m.area.open))
                    .is_none()
                {
                    none.insert(format!("{}: {}: no way", a.def.key, n.words));
                }
                w.me = p.at;
                match p.what {
                    What::Exit(_) => break,
                    What::Group(i) => w.m.area.cleared |= 1 << i,
                    What::Event(i) => {
                        w.m.events[i].0 = EventState::Done;
                        w.m.story.insert((a.def.id, i as u8), 1);
                    }
                }
                w.gates(a);
            }
        }
        assert!(none.is_empty(), "{none:#?}");
    }

    const FRAME: Frame = (18.0, 18.0, 622.0, 306.0);

    #[test]
    fn a_mark_in_view_and_an_arrow_at_the_edge() {
        let me = (320.0, 180.0);
        assert_eq!(
            sign((400.0, 90.0), me, FRAME, &[]),
            Sign::Mark { at: (400.0, 90.0) }
        );
        // All round, for every size of the interface: on the frame, pointing outwards at the thing.
        for (w, h) in [
            (640.0f32, 360.0f32),
            (960.0, 540.0),
            (1280.0, 720.0),
            (840.0, 360.0),
        ] {
            let f = (18.0, 18.0, w - 18.0, h - 54.0);
            let me = (w / 2.0, h / 2.0);
            for i in 0..64 {
                let (s, c) = (i as f32 * 0.0982).sin_cos();
                let p = (me.0 + c * 3000.0, me.1 + s * 3000.0);
                let Sign::Arrow { at, way } = sign(p, me, f, &[]) else {
                    panic!("{p:?} is not in the picture")
                };
                let on = |v: f32, e: f32| (v - e).abs() < 0.1;
                assert!(at.0 >= f.0 - 0.1 && at.0 <= f.2 + 0.1);
                assert!(at.1 >= f.1 - 0.1 && at.1 <= f.3 + 0.1);
                assert!(on(at.0, f.0) || on(at.0, f.2) || on(at.1, f.1) || on(at.1, f.3));
                assert!((way.0 - c).abs() < 0.01 && (way.1 - s).abs() < 0.01);
            }
        }
    }

    #[test]
    fn nothing_is_drawn_over_what_stands_there() {
        let (me, map) = ((320.0, 180.0), (522.0, 0.0, 640.0, 90.0));
        let skills = (230.0, 318.0, 420.0, 360.0);
        let told = (200.0, 0.0, 440.0, 46.0);
        let all = [map, skills, told];
        for i in 0..360 {
            let (s, c) = (i as f32).to_radians().sin_cos();
            for far in [150.0f32, 260.0, 900.0] {
                let p = (me.0 + c * far, me.1 + s * far);
                let (Sign::Arrow { at, .. } | Sign::Mark { at }) = sign(p, me, FRAME, &all);
                // (At the edge, or where the thing is.)
                let edge = [at.0 - 18.0, 622.0 - at.0, at.1 - 18.0, 306.0 - at.1];
                let near = edge.into_iter().fold(f32::MAX, f32::min);
                assert!(near < 1.0 || (at.0 - p.0).hypot(at.1 - p.1) < 1.0, "{at:?}");
                for b in all {
                    let over = at.0 > b.0 - 9.0 && at.0 < b.2 + 9.0;
                    assert!(
                        !(over && at.1 > b.1 - 9.0 && at.1 < b.3 + 9.0),
                        "{p:?} {at:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn it_comes_and_goes_softly_and_not_where_it_says_nothing() {
        assert!(shown(true, false, false, false));
        assert!(!shown(false, false, false, false), "switched off");
        assert!(!shown(true, true, false, false), "somebody talks");
        assert!(!shown(true, false, true, false), "a boss");
        assert!(
            !shown(true, false, false, true),
            "a menu, or the dark between maps"
        );
        let (mut a, mut most) = (0.0f32, 0.0f32);
        for i in 0..120 {
            // (There after a second.)
            let off = if i < 60 { 30.0 } else { 1.0 };
            let b = fade(a, true, off, 2.0, 1.0 / 60.0);
            most = most.max((b - a).abs());
            a = b;
            assert!(i != 59 || a == 1.0);
        }
        assert!(a == 0.0 && most < 0.06, "{a} {most}");
    }
}
