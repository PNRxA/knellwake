//! What breaks: things that stand there anyway become breakable, and where one fights a few more are put, in small heaps
//! at walls and beside the way. Comes last, with random numbers of its own: nothing else of a map moves because of it.
//!
//! Never breakable is what stands beside somebody who talks, a waystone, a door, a place of an errand or a find: the test
//! `nothing_that_is_needed_breaks` asks for the same.

use knell_sim::geom::Rng;
use knell_sim::{AreaDef, Ground, V2, v2};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::Fault;
use crate::stones::ROOM;
use crate::write::{at, short};

/// How it is asked for in a recipe.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breaks {
    /// The heaps of [`SETS`] that fit this place; one of them may stand there more often than others.
    pub sets: Vec<String>,
    /// So many things to break at each fight, least and most, with those that stood there already.
    pub each: [usize; 2],
}

/// Most of them in one area. (The game can count 256.)
const MOST: usize = 250;
/// Things belong to a fight that are as near to its middle.
pub const FIGHT: f32 = 9.0;

/// What stands in the maps anyway, and what it is when it breaks. Stone and iron hold; stones with a crack do not.
const OLD: [(&str, &str); 14] = [
    ("barrel", "barrel"),
    ("cask_stack", "stack"),
    ("cart", "cart"),
    ("trestle_table", "table"),
    ("writing_desk", "table"),
    ("pallet", "bed"),
    ("haycock", "hay"),
    ("book_pile", "books"),
    ("candle_stand", "candles"),
    ("grave_cross", "cross"),
    ("coffin", "coffin"),
    ("coffin_open", "coffin"),
    ("eel_rack", "fence"),
    ("beehive", "jar"),
];
const CRACKED: [&str; 4] = ["grave_s0", "grave_s1", "grave_s2", "grave_s3"];
/// So many of the small stones at a fight have a crack.
const STONES: usize = 2;

/// mesh, kind, where in the heap, radius, half its length
type One = (&'static str, &'static str, [f32; 2], f32, f32);
/// Heaps: what touches in them leaves nobody a chink to get stuck in.
const SETS: [(&str, &[One]); 16] = [
    (
        "crates",
        &[
            ("br_crate", "crate", [0.0, 0.0], 0.34, 0.0),
            ("br_crate_b", "crate", [0.68, 0.06], 0.34, 0.0),
            ("br_jar", "jar", [0.36, 0.5], 0.24, 0.0),
        ],
    ),
    (
        "crate",
        &[
            ("br_crate", "crate", [0.0, 0.0], 0.34, 0.0),
            ("br_sack", "sack", [0.6, 0.1], 0.28, 0.0),
        ],
    ),
    (
        "jars",
        &[
            ("br_jar", "jar", [0.0, 0.0], 0.24, 0.0),
            ("br_jar_b", "jar", [0.47, 0.08], 0.24, 0.0),
            ("br_jar", "jar", [0.2, 0.44], 0.24, 0.0),
        ],
    ),
    (
        "sacks",
        &[
            ("br_sack", "sack", [0.0, 0.0], 0.28, 0.0),
            ("br_sack_b", "sack", [0.55, 0.05], 0.28, 0.0),
        ],
    ),
    (
        "barrels",
        &[
            ("br_barrel", "barrel", [0.0, 0.0], 0.36, 0.0),
            ("br_crate_b", "crate", [0.69, 0.05], 0.34, 0.0),
        ],
    ),
    (
        "table",
        &[
            ("br_table", "table", [0.0, 0.0], 0.42, 0.6),
            ("br_stool", "stool", [-0.4, 0.62], 0.2, 0.0),
            ("br_stool", "stool", [0.5, 0.61], 0.2, 0.0),
        ],
    ),
    (
        "oil",
        &[
            ("br_oil", "oil", [0.0, 0.0], 0.24, 0.0),
            ("br_crate", "crate", [0.57, 0.05], 0.34, 0.0),
        ],
    ),
    (
        "oil_barrel",
        &[
            ("br_oil", "oil", [0.0, 0.0], 0.24, 0.0),
            ("br_barrel", "barrel", [0.59, 0.05], 0.36, 0.0),
        ],
    ),
    ("stack", &[("br_stack", "stack", [0.0, 0.0], 0.62, 0.0)]),
    ("shelf", &[("br_shelf", "shelf", [0.0, 0.0], 0.26, 0.5)]),
    (
        "fence",
        &[
            ("br_fence", "fence", [0.0, 0.0], 0.16, 0.6),
            ("br_fence_b", "fence", [1.5, 0.0], 0.16, 0.6),
        ],
    ),
    (
        "shrubs",
        &[
            ("br_shrub", "shrub", [0.0, 0.0], 0.38, 0.0),
            ("br_shrub_b", "shrub", [0.74, 0.1], 0.38, 0.0),
        ],
    ),
    (
        "candles",
        &[
            ("br_candles", "candles", [0.0, 0.0], 0.2, 0.0),
            ("br_jar", "jar", [0.43, 0.05], 0.24, 0.0),
        ],
    ),
    (
        "books",
        &[
            ("br_books", "books", [0.0, 0.0], 0.3, 0.0),
            ("br_crate", "crate", [0.63, 0.05], 0.34, 0.0),
        ],
    ),
    ("hay", &[("br_hay", "hay", [0.0, 0.0], 0.62, 0.0)]),
    ("cart", &[("br_cart", "cart", [0.0, 0.0], 0.55, 0.7)]),
];

pub fn known(set: &str) -> bool {
    SETS.iter().any(|s| s.0 == set)
}

/// Where nothing that breaks may stand: spots, and how far off. Said by the area itself.
pub fn needed(def: &AreaDef) -> Vec<(V2, f32)> {
    let mut all: Vec<(V2, f32)> = vec![(def.start, 2.5)];
    all.extend(def.waypoints.iter().map(|w| (w.at, 2.5)));
    all.extend(def.people.iter().map(|p| (p.at, 1.6)));
    all.extend(def.finds.iter().map(|f| (f.at, 1.0)));
    all.extend(def.exits.iter().map(|e| (v2(e.at[0], e.at[1]), 3.0)));
    for e in &def.events {
        all.extend(e.points.iter().map(|p| (*p, 2.2)));
        all.extend(e.carry.iter().map(|c| (c.to, 2.2)));
        all.extend(e.lead.iter().map(|l| (l.to, 2.2)));
    }
    let gates = def
        .gates
        .iter()
        .map(|g| g.wall)
        .chain(def.exits.iter().filter_map(|e| e.door));
    for w in gates {
        let (a, b) = (v2(w[0], w[1]), v2(w[2], w[3]));
        let n = a.dist(b).ceil().max(1.0) as usize;
        all.extend((0..=n).map(|k| (a + (b - a) * (k as f32 / n as f32), 2.0)));
    }
    all
}

struct Yard<'a> {
    ground: Ground,
    /// Heaps put down in this pass: middle and size.
    heaps: Vec<(V2, f32)>,
    clear: Vec<(V2, f32)>,
    way: &'a [V2],
}

impl Yard<'_> {
    /// Whether something round can stand here: with room to pass on all sides, or right at a wall with room before it.
    fn fits(&self, p: V2, r: f32) -> bool {
        let gap = self.ground.clearance(p, u32::MAX) - r;
        let apart = |(q, s): &(V2, f32)| p.dist(*q) - s - r >= ROOM;
        let clear = self.clear.iter().all(|(q, s)| q.dist(p) > s + r);
        let off = self.way.iter().all(|q| q.dist(p) > 1.5 + r);
        if !clear || !off || !self.heaps.iter().all(apart) {
            return false;
        }
        if gap >= ROOM {
            return true;
        }
        if !(-0.25..=0.1).contains(&gap) {
            return false;
        }
        let out = self.ground.away(p, u32::MAX);
        [-0.9f32, 0.0, 0.9].iter().all(|a| {
            let to = V2::from_angle(out.angle() + a);
            self.ground.clearance(p + to * (r + 0.75), u32::MAX) > 0.6
        })
    }
}

/// `out`: the area as far as it is made, with everything in it.
pub fn furnish(
    out: &mut Map<String, Value>,
    b: &Breaks,
    way: &[V2],
    seed: u64,
) -> Result<(), Fault> {
    if let Some(s) = b.sets.iter().find(|s| !known(s)) {
        return Err(format!("breaks: what is {s}?"));
    }
    let def: AreaDef = serde_json::from_value(Value::Object(out.clone()))
        .map_err(|e| format!("before things break: {e}"))?;
    let mut rng = Rng::new(seed ^ 0x6272_6b73);
    let needed = needed(&def);
    let free = |p: V2, r: f32| needed.iter().all(|(q, s)| q.dist(p) > s + r);
    let fights: Vec<V2> = def
        .groups
        .iter()
        .map(|g| v2(g.zone[0], g.zone[1]))
        .collect();

    // What stands there already.
    let mut old: Vec<(usize, &str)> = vec![];
    for (i, p) in def.props.iter().enumerate() {
        let kind = OLD.iter().find(|o| o.0 == p.mesh);
        let reach = p.r + p.to.len();
        if let Some(k) = kind.filter(|_| free(p.at, reach)) {
            old.push((i, k.1));
        }
    }
    // Some of the small stones at a fight have a crack.
    for middle in &fights {
        let near = def.props.iter().enumerate();
        let mut near: Vec<(usize, f32)> = near
            .filter(|(i, p)| CRACKED.contains(&&*p.mesh) && !old.iter().any(|o| o.0 == *i))
            .filter(|(_, p)| free(p.at, p.r))
            .map(|(i, p)| (i, p.at.dist(*middle)))
            .filter(|(_, d)| *d < FIGHT)
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        old.extend(near.iter().take(STONES).map(|n| (n.0, "stone")));
    }
    let mut new: Vec<Value> = vec![];
    let mut clear: Vec<(V2, f32)> = needed.iter().map(|(p, r)| (*p, r + 0.6)).collect();
    clear.extend(def.waypoints.iter().map(|w| (w.at, 4.0)));
    clear.extend(
        def.topples
            .iter()
            .map(|t| (t.middle(), 2.3 * f32::from(t.many) / 2.0 + 3.4)),
    );
    for g in &def.groups {
        clear.push((g.rest, 1.4));
        clear.extend(g.waves.iter().flatten().map(|s| (s.at, 1.0)));
        for (a, b) in g.walks.iter().zip(g.walks.iter().cycle().skip(1)) {
            let n = a.dist(*b).ceil().max(1.0);
            clear.extend((0..=n as usize).map(|k| (*a + (*b - *a) * (k as f32 / n), 1.1)));
        }
    }
    let mut yard = Yard {
        ground: Ground::new(&def),
        heaps: vec![],
        clear,
        way,
    };
    let sets: Vec<&(&str, &[One])> = b
        .sets
        .iter()
        .filter_map(|s| SETS.iter().find(|x| x.0 == s))
        .collect();
    let mut next = rng.below(sets.len());
    for (i, middle) in fights.iter().enumerate() {
        let there = |p: &V2| p.dist(*middle) < FIGHT;
        let mut n = old.iter().filter(|(i, _)| there(&def.props[*i].at)).count();
        let want = b.each[0] + rng.below(b.each[1] - b.each[0] + 1);
        let mut tries = 0;
        while n < want && tries < 6 {
            tries += 1;
            let set = sets[next % sets.len()];
            next += 1;
            // (A big fight in a small place gets fewer.)
            let Some(heap) = place(&mut yard, set.1, *middle, &mut rng) else {
                continue;
            };
            n += heap.len();
            new.extend(heap);
        }
        if n < 3 {
            eprintln!("  only {n} things to break at {}", def.groups[i].key);
        }
    }
    if old.len() + new.len() > MOST {
        return Err(format!("{} things that break", old.len() + new.len()));
    }
    let Some(Value::Array(props)) = out.get_mut("props") else {
        return Ok(());
    };
    for (i, kind) in old {
        props[i]["breaks"] = json!(kind);
    }
    props.extend(new);
    Ok(())
}

/// One heap somewhere at a fight, rather at its edge and at a wall.
fn place(yard: &mut Yard, set: &[One], middle: V2, rng: &mut Rng) -> Option<Vec<Value>> {
    let mut best: (f32, Option<(V2, f32)>) = (0.0, None);
    for k in 0..220 {
        let dir = V2::from_angle(rng.range(0.0, std::f32::consts::TAU));
        let mut p = middle + dir * rng.range(2.6, FIGHT - 1.2);
        let r = set[0].3;
        // (Some of them right at the wall.)
        let mut yaw = rng.range(-35.0, 35.0);
        if k % 3 > 0 {
            for _ in 0..5 {
                let gap = yard.ground.clearance(p, u32::MAX) - r - 0.02;
                p = p - yard.ground.away(p, u32::MAX) * gap;
            }
            let out = yard.ground.away(p, u32::MAX);
            // (Its long side along the wall. Not north of one: that hides it.)
            if out.z < -0.3 {
                continue;
            }
            yaw = -(out.side().angle().to_degrees()) + rng.range(-6.0, 6.0);
        }
        // (Its front to whoever looks: shelves have a back.)
        if turned(v2(0.0, 1.0), yaw).z < 0.0 {
            yaw += 180.0;
        }
        if p.dist(middle) > FIGHT - 0.6 {
            continue;
        }
        let spots = spots(set, p, yaw);
        if !spots.iter().all(|(q, r)| yard.fits(*q, *r)) {
            continue;
        }
        let wall = yard.ground.clearance(p, u32::MAX);
        let worth = 6.0 - wall + rng.range(0.0, 3.5) + (p.dist(middle) - 3.0).min(2.5) * 0.4;
        if worth > best.0 {
            best = (worth, Some((p, yaw)));
        }
    }
    let (p, yaw) = best.1?;
    yard.heaps.extend(spots(set, p, yaw));
    let one = |(mesh, kind, off, r, half): &One| {
        let q = p + turned(v2(off[0], off[1]), yaw);
        // (What is round looks another way each time.)
        let turn = if *half > 0.0 {
            yaw
        } else {
            yaw + rng.range(-25.0, 25.0)
        };
        let turn = json!((turn.rem_euclid(360.0)).round() as i64);
        let mut m =
            json!({ "mesh": mesh, "at": at(q), "r": short(*r), "yaw": turn, "breaks": kind });
        if *half > 0.0 {
            m["to"] = json!([short(*half), 0]);
            m["mid"] = json!(true);
        }
        m
    };
    Some(set.iter().map(one).collect())
}

/// Turned as the view turns things.
fn turned(p: V2, yaw: f32) -> V2 {
    let (s, c) = yaw.to_radians().sin_cos();
    v2(p.x * c + p.z * s, p.z * c - p.x * s)
}

/// Circles that cover the heap.
fn spots(set: &[One], p: V2, yaw: f32) -> Vec<(V2, f32)> {
    let mut all = vec![];
    for (_, _, off, r, half) in set {
        for k in if *half > 0.0 {
            &[-1.0f32, 0.0, 1.0][..]
        } else {
            &[0.0][..]
        } {
            all.push((p + turned(v2(off[0] + half * k, off[1]), yaw), *r));
        }
    }
    all
}
