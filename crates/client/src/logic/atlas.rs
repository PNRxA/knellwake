//! What one has seen of each area, for its map; and what comes next, in one sentence.

use std::collections::BTreeMap;

use knell_sim::{Area, V2};

use super::signpost::{Look, Place, Ways, What};

/// Side of a cell in metres.
const CELL: f32 = 6.0;
/// How far one looks around.
const SIGHT: f32 = 13.0;

/// By key of the area: a bit for each cell that has been seen.
pub type Seen = BTreeMap<String, Vec<u32>>;

/// The place of an area that has ground: least x and z, and the size.
pub fn bounds(a: &Area) -> (V2, V2) {
    let mut all = a.def.walk.iter().map(knell_sim::geom::Shape::bounds);
    let first = all.next().unwrap_or_default();
    let (lo, hi) = all.fold(first, |(lo, hi), (a, b)| {
        (
            knell_sim::v2(lo.x.min(a.x), lo.z.min(a.z)),
            knell_sim::v2(hi.x.max(b.x), hi.z.max(b.z)),
        )
    });
    (lo, hi - lo)
}

fn columns(size: V2) -> usize {
    (size.x / CELL).ceil().max(1.0) as usize
}

/// Remembers what is around `at`. Whether there was something new.
pub fn look_around(seen: &mut Seen, a: &Area, at: V2) -> bool {
    let (lo, size) = bounds(a);
    let wide = columns(size);
    let tall = (size.z / CELL).ceil().max(1.0) as usize;
    let bits = match seen.get_mut(&a.def.key) {
        Some(b) => b,
        None => seen.entry(a.def.key.clone()).or_default(),
    };
    // (Also when the map has grown since.)
    bits.resize(bits.len().max((wide * tall).div_ceil(32)), 0);
    let mut new = false;
    for i in 0..wide * tall {
        let mid = knell_sim::v2(
            lo.x + (i % wide) as f32 * CELL + CELL / 2.0,
            lo.z + (i / wide) as f32 * CELL + CELL / 2.0,
        );
        if mid.dist(at) < SIGHT && bits[i / 32] >> (i % 32) & 1 == 0 {
            bits[i / 32] |= 1 << (i % 32);
            new = true;
        }
    }
    new
}

pub fn has_seen(seen: &Seen, a: &Area, p: V2) -> bool {
    let bits = seen.get(&a.def.key);
    let i = cell(bounds(a), p);
    i.zip(bits).is_some_and(|(i, b)| is_on(b, i))
}

/// The number of the cell in which a place lies, in an area with these [`bounds`].
pub fn cell((lo, size): (V2, V2), p: V2) -> Option<usize> {
    let (x, z) = ((p.x - lo.x) / CELL, (p.z - lo.z) / CELL);
    let within = x >= 0.0 && z >= 0.0 && (x as usize) < columns(size);
    within.then(|| z as usize * columns(size) + x as usize)
}

pub fn is_on(bits: &[u32], cell: usize) -> bool {
    bits.get(cell / 32)
        .is_some_and(|w| w >> (cell % 32) & 1 == 1)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Next {
    pub words: String,
    /// Where that is.
    pub at: Option<V2>,
    /// The same, with what the arrow and the mark need.
    pub place: Option<Place>,
}

impl Next {
    fn new(words: String, place: Option<Place>) -> Self {
        let at = place.map(|p| p.at);
        Self { words, at, place }
    }
}

/// What is said where nothing further is open.
pub const END: &str = "You have come to the end of the road, for now";

/// What brings the story on.
pub fn next(l: &Look, ways: &mut Ways) -> Option<Next> {
    let (c, m) = (l.c, l.m);
    let a = c.area(m.area.area)?;
    let undone = |k: &&String| !m.all_done(c, std::slice::from_ref(*k));
    // (They are in the order of the campaign; the level says nothing, several have the same.)
    let place = |key: &str| c.areas.iter().position(|x| x.def.key == key);
    let later = |to: &str| c.leads(to).is_some() && place(to) > place(&a.def.key);
    let on = a.def.exits.iter();
    let on = on
        .enumerate()
        .find(|(_, e)| (l.open)(&e.to) && later(&e.to));
    // (Where the release ends the story of the area is still told to its end.)
    let shut = a
        .def
        .exits
        .iter()
        .find(|e| place(&e.to) > place(&a.def.key) && c.leads(&e.to).is_none());
    let needed = on.iter().flat_map(|(_, e)| &e.after);
    let told = a
        .def
        .events
        .iter()
        .filter(|e| shut.is_some() && on.is_none() && e.story && !e.side);
    let needed: Vec<&String> = needed.chain(told.map(|e| &e.key)).filter(undone).collect();
    let step = |i: usize, p: Option<Place>| {
        let e = &a.def.events[i];
        let words = format!("{}: {}", c.words(&e.name), c.words(&e.text));
        Some(Next::new(words, p))
    };
    // Something to do that the way depends on; the nearest first.
    let events = needed.iter().filter_map(|k| a.def.event(k));
    let events = events.filter(|i| m.ready(c, *i));
    let far = |i: &usize| l.event(a, *i).map_or(f32::MAX, |p| p.at.dist(l.me));
    if let Some(i) = events.min_by(|a, b| far(a).total_cmp(&far(b))) {
        let p = l.step(ways, a, i)?;
        let first = if let What::Event(k) = p.what { k } else { i };
        return step(first, Some(p));
    }
    if let Some((i, e)) = on {
        let p = l.exit(ways, a, i);
        // (Behind a gate that something else opens: that is told.)
        if let What::Event(i) = p.what {
            return step(i, Some(p));
        }
        let name = c.leads(&e.to).map_or("", |b| b.def.name.as_str());
        let words = if needed.is_empty() {
            format!("Go on to {name}")
        } else {
            format!("Fight your way through to {name}")
        };
        return Some(Next::new(words, Some(p)));
    }
    // The end of the way: whoever holds the bell here.
    for (i, g) in a.def.groups.iter().enumerate() {
        let foes = g.waves.iter().flatten().map(|s| &s.foe);
        let mut foes = foes.filter_map(|k| c.foes.iter().find(|f| f.key == *k));
        if m.area.cleared >> i & 1 == 0
            && let Some(f) = foes.find(|f| f.is_boss())
        {
            let p = l.reach(ways, a, Look::group(a, i), 3);
            if let What::Event(i) = p.what {
                return step(i, Some(p));
            }
            return Some(Next::new(format!("Find and defeat {}", f.name), Some(p)));
        }
    }
    // What comes after it is shut: this is as far as it goes in this release.
    shut.map(|_| Next::new(END.into(), None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::{Content, Mirror};

    fn next(c: &Content, m: &Mirror, me: V2) -> Option<Next> {
        let open = &|_: &str| true;
        super::next(&Look { c, m, me, open }, &mut Ways::default())
    }

    #[test]
    fn a_map_fills_as_one_walks_and_stays_filled() {
        let c = Content::everything().unwrap();
        for a in &c.areas {
            let mut seen = Seen::new();
            let at = a.def.start;
            assert!(!has_seen(&seen, a, at));
            assert!(look_around(&mut seen, a, at), "{}", a.def.key);
            assert!(!look_around(&mut seen, a, at), "nothing new here");
            assert!(has_seen(&seen, a, at));
            assert!(!has_seen(&seen, a, at + knell_sim::v2(-999.0, 0.0)));
            // It stays small in the file of a warden.
            assert!(serde_json::to_string(&seen).unwrap().len() < 2500);
            // An older, smaller one is no trouble.
            seen.insert(a.def.key.clone(), vec![1]);
            look_around(&mut seen, a, at);
            assert!(has_seen(&seen, a, at));
        }
    }

    #[test]
    fn there_is_always_a_next_step_at_the_beginning_of_an_area() {
        let c = Content::everything().unwrap();
        for a in &c.areas {
            let mut m = Mirror::default();
            m.area.area = a.def.id;
            let n = next(&c, &m, a.def.start);
            let n = n.unwrap_or_else(|| panic!("{}: nothing to do", a.def.key));
            println!("{}: {}", a.def.key, n.words);
            // Nobody is sent back.
            let here = c.areas.iter().position(|x| x.def.key == a.def.key);
            for b in c.areas.iter().take(here.unwrap()) {
                let back = [
                    format!("Go on to {}", b.def.name),
                    format!("Fight your way through to {}", b.def.name),
                ];
                assert!(!back.contains(&n.words), "{}: {}", a.def.key, n.words);
            }
            assert!(
                !n.words.contains("act1/") && !n.words.ends_with(' '),
                "{n:?}"
            );
        }
    }

    #[test]
    fn where_the_release_ends_the_story_is_told_to_its_end_first() {
        use knell_protocol::EventState;
        let c = Content::game().unwrap();
        let last = |a: &&knell_sim::Area| {
            let later = |e: &knell_sim::ExitDef| {
                let place = |k: &str| c.areas.iter().position(|x| x.def.key == k);
                c.leads(&e.to).is_none() && place(&e.to) > place(&a.def.key)
            };
            c.is_open(c.areas.iter().position(|x| x.def.id == a.def.id).unwrap())
                && a.def.exits.iter().any(later)
        };
        let a = c.areas.iter().find(last).expect("something is shut");
        let mut m = Mirror::default();
        (m.area.area, m.area.cleared) = (a.def.id, !0);
        let words = |m: &Mirror| next(&c, m, a.def.start).map(|n| n.words);
        let events = a.def.events.iter();
        m.events = events
            .map(|e| {
                (
                    if e.side {
                        EventState::Waiting
                    } else {
                        EventState::Done
                    },
                    vec![],
                )
            })
            .collect();
        assert_eq!(words(&m).as_deref(), Some(END));
        // Everybody is beaten, but the last step waits.
        let i = a
            .def
            .events
            .iter()
            .rposition(|e| e.story && !e.side)
            .unwrap();
        m.events[i].0 = EventState::Waiting;
        assert!(
            words(&m)
                .unwrap()
                .starts_with(c.words(&a.def.events[i].name))
        );
    }
}
