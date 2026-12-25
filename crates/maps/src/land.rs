//! A map as one landscape: ground first, places in it that run into each other, and solid masses
//! between them. No rooms, no corridors.
//!
//! On squares of 2 m: each place takes the ground nearest to it (with ragged borders); along the
//! borders masses grow, more or less thick; and in the borders between those who are to be joined
//! there are wide gaps, or no border at all.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use knell_sim::geom::{Rng, on_segment};
use knell_sim::{V2, v2};

use crate::Fault;
use crate::piece::{Piece, Put};

/// Metres of a square.
pub const CELL: f32 = 2.0;
/// Places are not nearer to each other than this.
const APART: f32 = 34.0;

/// What a place wants of the landscape.
pub struct Site<'a> {
    pub piece: &'a Piece,
    /// Where about in the map, 0 to 1 each way.
    pub near: Option<V2>,
    /// Has one way in, and that is shut.
    pub shut: bool,
}

impl Site<'_> {
    fn radius(&self) -> f32 {
        self.piece.land.unwrap_or(10.0)
    }
}

/// A way into a place that is shut.
#[derive(Debug, Clone, Copy)]
pub struct Door {
    pub place: usize,
    pub wall: [f32; 5],
    /// Before it.
    pub outside: V2,
}

/// Two places, the smaller number first.
type Pair = (usize, usize);

pub struct Land {
    pub w: usize,
    pub h: usize,
    /// Of each square: solid, and what it is made of (index into the kinds asked for; one more: the
    /// rim of the map).
    pub solid: Vec<Option<u8>>,
    pub places: Vec<Put>,
    pub doors: Vec<Door>,
    /// Places that are joined.
    pub joined: BTreeSet<Pair>,
    rim: u8,
}

fn noise(seed: u64, p: V2, size: f32) -> f32 {
    let at = |x: i32, z: i32| {
        let n = knell_sim::mix(&[seed, x as u64, z as u64]);
        (n >> 40) as f32 / (1u64 << 24) as f32
    };
    let (x, z) = (p.x / size, p.z / size);
    let (i, j) = (x.floor(), z.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(x - i), s(z - j));
    let (i, j) = (i as i32, j as i32);
    let top = at(i, j) * (1.0 - u) + at(i + 1, j) * u;
    let low = at(i, j + 1) * (1.0 - u) + at(i + 1, j + 1) * u;
    (top * (1.0 - v) + low * v) * 2.0 - 1.0
}

/// How far from the edge of the map.
fn rim(size: V2, p: V2) -> f32 {
    p.x.min(p.z).min(size.x - p.x).min(size.z - p.z)
}

impl Land {
    pub fn at(&self, i: usize) -> V2 {
        v2((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5) * CELL
    }

    fn around(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (w, h) = (self.w as i32, self.h as i32);
        let (x, z) = (i as i32 % w, i as i32 / w);
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(move |(a, b)| (x + a, z + b))
            .filter(move |(x, z)| *x >= 0 && *z >= 0 && *x < w && *z < h)
            .map(move |(x, z)| (z * w + x) as usize)
    }
}

/// `size`: metres each way. `kinds`: how much of each kind of mass there is.
pub fn lay(sites: &[Site], size: V2, kinds: &[f32], seed: u64) -> Result<Land, Fault> {
    let mut rng = Rng::new(seed);
    let (w, h) = ((size.x / CELL) as usize, (size.z / CELL) as usize);
    let at = place(sites, size, &mut rng).ok_or("the places have no room")?;
    let mut places = vec![];
    for (p, s) in at.iter().zip(sites) {
        places.push(Put {
            by: *p,
            mirrored: s.piece.mirror && rng.unit() < 0.5,
        });
    }
    let mut land = Land {
        w,
        h,
        solid: vec![None; w * h],
        places,
        doors: vec![],
        joined: BTreeSet::new(),
        rim: kinds.len() as u8,
    };
    // Whose each square is, who is next, and how far it is from the border between them.
    let mut whose = vec![(0usize, 0usize, 0.0f32); w * h];
    for (i, cell) in whose.iter_mut().enumerate() {
        let p = land.at(i);
        let far = |k: usize| {
            let ragged = noise(seed ^ k as u64, p, 15.0) * 7.0 + noise(seed ^ 99, p, 6.0) * 2.0;
            p.dist(at[k]) - sites[k].radius() * 0.6 + ragged
        };
        let mut all: Vec<(f32, usize)> = (0..at.len()).map(|k| (far(k), k)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        *cell = (all[0].1, all[1].1, (all[1].0 - all[0].0) / 2.0);
    }
    // Who is beside whom, and along which squares.
    let mut beside: BTreeMap<Pair, Vec<usize>> = BTreeMap::new();
    for i in 0..w * h {
        for n in land.around(i) {
            let (a, b) = (whose[i].0, whose[n].0);
            if a != b && rim(size, land.at(i)) > 8.0 {
                beside.entry((a.min(b), a.max(b))).or_default().push(i);
            }
        }
    }
    beside.retain(|_, v| v.len() >= 12);
    let joined = join(sites, &at, &beside, &mut rng)?;

    // Masses along the borders.
    let mut thick: BTreeMap<Pair, (f32, u8)> = BTreeMap::new();
    for k in beside.keys() {
        let kind = rng.pick(kinds.iter().copied()).unwrap_or(0) as u8;
        let t = if sites[k.0].shut || sites[k.1].shut {
            4.0
        } else if joined.contains(k) && rng.unit() < 0.25 {
            // They run into each other.
            0.0
        } else {
            rng.range(3.0, 7.5)
        };
        thick.insert(*k, (t, kind));
    }
    for (i, (a, b, off)) in whose.iter().copied().enumerate() {
        let p = land.at(i);
        let (t, kind) = thick
            .get(&(a.min(b), a.max(b)))
            .copied()
            .unwrap_or((3.0, 0));
        land.solid[i] = if rim(size, p) < 8.0 + noise(seed ^ 7, p, 17.0) * 6.0 {
            Some(land.rim)
        } else if off < t + noise(seed ^ 31, p, 9.0) * 1.6 * t.min(1.0) {
            Some(kind)
        } else {
            None
        };
    }
    // Gaps in them, wide ones.
    let mut kept = vec![false; w * h];
    for (a, b) in &joined {
        let Some(cells) = beside.get(&(*a, *b)) else {
            continue;
        };
        let line = |i: &usize| {
            let p = land.at(*i);
            on_segment(p, at[*a], at[*b]).dist(p)
        };
        // (Not always the shortest way.)
        let mut near: Vec<usize> = cells.clone();
        near.sort_by(|x, y| line(x).total_cmp(&line(y)));
        let m = land.at(near[rng.below((near.len() / 3).max(1))]);
        if sites[*a].shut || sites[*b].shut {
            continue;
        }
        let half = rng.range(4.0, 8.5);
        let along = (at[*b] - at[*a]).unit();
        for (i, kept) in kept.iter_mut().enumerate() {
            let p = land.at(i);
            let off = on_segment(p, m - along * 9.0, m + along * 9.0).dist(p);
            if off < half + noise(seed ^ 5, p, 5.0) * 1.5 && rim(size, p) > 4.0 {
                land.solid[i] = None;
                *kept |= off < half * 0.7;
            }
        }
    }
    // Places keep their own ground.
    for i in 0..w * h {
        let own = whose[i].0;
        if land.at(i).dist(at[own]) < sites[own].radius() {
            (land.solid[i], kept[i]) = (None, true);
        }
    }
    // (Doors lead to ground that hangs together with the first place, not into some pocket.)
    let start = (at[0].z / CELL) as usize * w + (at[0].x / CELL) as usize;
    let mut main = vec![false; w * h];
    for i in land.patch(start) {
        main[i] = true;
    }
    for (a, b) in &joined {
        if sites[*a].shut || sites[*b].shut {
            let (place, other) = if sites[*a].shut { (*a, *b) } else { (*b, *a) };
            door(
                &mut land,
                &mut kept,
                &main,
                sites[place].radius(),
                (place, at[place]),
                at[other],
            );
        }
    }
    smooth(&mut land, &kept);
    only_one(&mut land, at[0]);
    one_kind_each(&mut land);
    land.joined = joined;
    Ok(land)
}

/// Places far enough from each other, some of them where they are wanted.
fn place(sites: &[Site], size: V2, rng: &mut Rng) -> Option<Vec<V2>> {
    let mut order: Vec<usize> = (0..sites.len()).collect();
    order.sort_by_key(|i| sites[*i].near.is_none());
    'again: for _ in 0..300 {
        let mut at = vec![V2::ZERO; sites.len()];
        for (n, i) in order.iter().enumerate() {
            let s = &sites[*i];
            // (A shut one needs a thick wall all around.)
            let m = s.radius() + if s.shut { 14.0 } else { 9.0 };
            let mut best = (0.0, None);
            for _ in 0..40 {
                let p = match s.near {
                    Some(n) => {
                        let by = v2(rng.range(-12.0, 12.0), rng.range(-9.0, 9.0));
                        v2(n.x * size.x, n.z * size.z) + by
                    }
                    None => v2(rng.range(m, size.x - m), rng.range(m, size.z - m)),
                };
                let p = v2(p.x.clamp(m, size.x - m), p.z.clamp(m, size.z - m));
                let others = || order[..n].iter();
                let room = others().map(|k| at[*k].dist(p)).fold(f32::MAX, f32::min);
                let fits = room > APART
                    && others().all(|k| {
                        let wall = if s.shut || sites[*k].shut { 14.0 } else { 5.0 };
                        at[*k].dist(p) > sites[*k].radius() + s.radius() + wall
                    });
                // (Rather in the middle of what is free, but not always.)
                let worth = room.min(60.0) * rng.range(0.6, 1.0);
                if fits && worth > best.0 {
                    best = (worth, Some(p));
                }
            }
            let Some(p) = best.1 else { continue 'again };
            at[*i] = v2((p.x / CELL).round() * CELL, (p.z / CELL).round() * CELL);
        }
        return Some(at);
    }
    None
}

fn root(set: &[usize], mut i: usize) -> usize {
    while set[i] != i {
        i = set[i];
    }
    i
}

/// Which neighbours are joined: all hang together, most have two ways in or more, those that are
/// shut have one.
fn join(
    sites: &[Site],
    at: &[V2],
    beside: &BTreeMap<Pair, Vec<usize>>,
    rng: &mut Rng,
) -> Result<BTreeSet<Pair>, Fault> {
    let shut = |k: &Pair| sites[k.0].shut || sites[k.1].shut;
    let both = |k: &Pair| sites[k.0].shut && sites[k.1].shut;
    let mut all = vec![];
    for k in beside.keys().filter(|k| !both(k)) {
        all.push((at[k.0].dist(at[k.1]) * rng.range(0.6, 1.4), *k));
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut set: Vec<usize> = (0..sites.len()).collect();
    let mut joined = BTreeSet::new();
    // (The open ones first, or a way would lead through a shut one.)
    for doors in [false, true] {
        for (_, k) in all.iter().filter(|(_, k)| shut(k) == doors) {
            let (a, b) = (root(&set, k.0), root(&set, k.1));
            if a != b {
                set[a] = b;
                joined.insert(*k);
            }
        }
    }
    if (0..sites.len()).any(|i| root(&set, i) != root(&set, 0)) {
        return Err("some place is cut off".into());
    }
    let ways =
        |joined: &BTreeSet<Pair>, i: usize| joined.iter().filter(|k| k.0 == i || k.1 == i).count();
    for (_, k) in all.iter().filter(|(_, k)| !shut(k)) {
        let few = ways(&joined, k.0) < 2 || ways(&joined, k.1) < 2;
        if few || rng.unit() < 0.45 {
            joined.insert(*k);
        }
    }
    let open = (0..sites.len()).filter(|i| !sites[*i].shut);
    let blind = open.clone().filter(|i| ways(&joined, *i) < 2).count();
    if blind * 4 > open.count() {
        return Err("too many places with one way in".into());
    }
    Ok(joined)
}

/// A straight way of 6 m through the masses around a place, along one axis, with a wall across it.
fn door(
    land: &mut Land,
    kept: &mut [bool],
    main: &[bool],
    r: f32,
    (place, at): (usize, V2),
    other: V2,
) {
    let to = at - other;
    let dir = if to.x.abs() > to.z.abs() {
        v2(to.x.signum(), 0.0)
    } else {
        v2(0.0, to.z.signum())
    };
    let side = dir.side();
    let m = at - dir * (r + 5.0);
    // (As far as the next free ground.)
    let free = |far: f32| {
        [-2.0, 0.0, 2.0].iter().all(|s| {
            let p = m - dir * far + side * *s;
            let (x, z) = ((p.x / CELL) as usize, (p.z / CELL) as usize);
            x < land.w && z < land.h && main[z * land.w + x]
        })
    };
    let long = (6..30).map(|k| k as f32 * 2.0 - 7.0).find(|f| free(*f));
    let long = long.unwrap_or(13.0) + 2.0;
    for (i, kept) in kept.iter_mut().enumerate() {
        let p = land.at(i);
        // A ring of masses all around, and the way through it.
        let far = p.dist(at);
        if far >= r && far < r + 8.0 {
            (land.solid[i], *kept) = (Some(0), true);
        }
        let q = p - m;
        if (-long..=8.0).contains(&q.dot(dir)) && q.dot(side).abs() < 3.0 {
            (land.solid[i], *kept) = (None, true);
        }
    }
    let (x, z) = (m - side * 3.4, m + side * 3.4);
    land.doors.push(Door {
        place,
        wall: [x.x.min(z.x), x.z.min(z.z), x.x.max(z.x), x.z.max(z.z), 0.8],
        outside: m - dir * 4.0,
    });
}

/// Takes away single squares, and grinds down edges.
fn smooth(land: &mut Land, kept: &[bool]) {
    let (w, h) = (land.w as i32, land.h as i32);
    let ring = [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];
    for _ in 0..3 {
        let old = land.solid.clone();
        for i in (0..old.len()).filter(|i| !kept[*i]) {
            let (x, z) = (i as i32 % w, i as i32 / w);
            let near = ring.map(|(a, b)| {
                let (x, z) = (x + a, z + b);
                if x < 0 || z < 0 || x >= w || z >= h {
                    Some(land.rim)
                } else {
                    old[(z * w + x) as usize]
                }
            });
            let full = near.iter().flatten().count();
            land.solid[i] = match old[i] {
                Some(k) if full >= 4 => Some(k),
                None if full >= 6 => near.iter().flatten().next().copied(),
                _ => None,
            };
        }
    }
}

impl Land {
    /// All squares that hang together with this one, being `free` or solid like it.
    fn patch(&self, from: usize) -> Vec<usize> {
        let free = self.solid[from].is_none();
        let mut seen = BTreeSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(i) = queue.pop_front() {
            for n in self.around(i) {
                if self.solid[n].is_none() == free && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        seen.into_iter().collect()
    }
}

/// Ground that hangs together with the first place; the rest is filled up.
fn only_one(land: &mut Land, from: V2) {
    let start = (from.z / CELL) as usize * land.w + (from.x / CELL) as usize;
    let mut keep = vec![false; land.solid.len()];
    for i in land.patch(start) {
        keep[i] = true;
    }
    for (s, keep) in land.solid.iter_mut().zip(keep) {
        if !keep && s.is_none() {
            *s = Some(land.rim);
        }
    }
}

/// Each mass is of one kind, that of most of its squares.
fn one_kind_each(land: &mut Land) {
    let mut seen = vec![false; land.solid.len()];
    for i in 0..land.solid.len() {
        if seen[i] || land.solid[i].is_none() {
            continue;
        }
        let patch = land.patch(i);
        let mut n: BTreeMap<u8, usize> = BTreeMap::new();
        for k in patch.iter().filter_map(|i| land.solid[*i]) {
            *n.entry(k).or_default() += 1;
        }
        let edge = n.contains_key(&land.rim);
        let kind = if edge {
            land.rim
        } else {
            n.iter().max_by_key(|(_, n)| **n).map_or(0, |(k, _)| *k)
        };
        for i in patch {
            (land.solid[i], seen[i]) = (Some(kind), true);
        }
    }
}

/// Outlines of the ground, and the holes in it with their kinds.
pub type Outlines = (Vec<Vec<V2>>, Vec<(u8, Vec<V2>)>);

impl Land {
    pub fn outlines(&self) -> Outlines {
        let (w, h) = (self.w as i32, self.h as i32);
        let inside = |x: i32, z: i32| x >= 0 && z >= 0 && x < w && z < h;
        let free = |x: i32, z: i32| inside(x, z) && self.solid[(z * w + x) as usize].is_none();
        // Edges with the ground on their right hand.
        let mut next: BTreeMap<(i32, i32), Vec<(i32, i32)>> = BTreeMap::new();
        for (x, z) in (0..h).flat_map(|z| (0..w).map(move |x| (x, z))) {
            if !free(x, z) {
                continue;
            }
            let sides = [
                ((x, z), (x + 1, z), free(x, z - 1)),
                ((x + 1, z), (x + 1, z + 1), free(x + 1, z)),
                ((x + 1, z + 1), (x, z + 1), free(x, z + 1)),
                ((x, z + 1), (x, z), free(x - 1, z)),
            ];
            for (a, b, _) in sides.into_iter().filter(|s| !s.2) {
                next.entry(a).or_default().push(b);
            }
        }
        let (mut walk, mut holes) = (vec![], vec![]);
        while let Some(first) = next.iter().find(|n| !n.1.is_empty()).map(|n| *n.0) {
            let line = round(&mut next, first);
            let turns = |i: usize| {
                let n = line.len();
                let (a, b, c) = (line[(i + n - 1) % n], line[i], line[(i + 1) % n]);
                (b.0 - a.0, b.1 - a.1) != (c.0 - b.0, c.1 - b.1)
            };
            let corners = (0..line.len()).filter(|i| turns(*i));
            let poly: Vec<V2> = corners
                .map(|i| v2(line[i].0 as f32, line[i].1 as f32) * CELL)
                .collect();
            let n = poly.len();
            let area: f32 = (0..n).map(|i| poly[i].cross(poly[(i + 1) % n])).sum();
            if area > 0.0 {
                walk.push(poly);
            } else {
                // (What lies on the left hand of its first edge.)
                let ((ax, az), (bx, bz)) = (line[0], line[1]);
                let (x, z) = match (bx - ax, bz - az) {
                    (1, 0) => (ax, az - 1),
                    (0, 1) => (ax, az),
                    (-1, 0) => (bx, az),
                    _ => (ax - 1, bz),
                };
                let kind = if inside(x, z) {
                    self.solid[(z * w + x) as usize]
                } else {
                    None
                };
                holes.push((kind.unwrap_or(self.rim), poly));
            }
        }
        (walk, holes)
    }
}

/// Follows edges until it is back, and uses them up.
fn round(next: &mut BTreeMap<(i32, i32), Vec<(i32, i32)>>, first: (i32, i32)) -> Vec<(i32, i32)> {
    let mut line = vec![first];
    let (mut from, mut at) = (None::<(i32, i32)>, first);
    while let Some(all) = next.get_mut(&at).filter(|v| !v.is_empty()) {
        // (Where two squares touch at a corner: turn right, so that lines never cross.)
        let right = from.map(|f| (at.0 - (at.1 - f.1), at.1 + (at.0 - f.0)));
        let k = all.iter().position(|n| Some(*n) == right).unwrap_or(0);
        let to = all.swap_remove(k);
        (from, at) = (Some(at), to);
        if at == first {
            break;
        }
        line.push(at);
    }
    line
}
