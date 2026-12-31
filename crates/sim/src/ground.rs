//! Where one can walk, and the way around obstacles.
//!
//! Made once for each area: a grid with the distance to the nearest wall at every node. Gates are
//! looked at separately, since they open.

use crate::content::AreaDef;
use crate::geom::{Shape, V2, mix, on_segment, v2};

/// Distance between the nodes, in metres.
const NODE: f32 = 0.25;
/// Distances to walls are known up to here.
const FAR: f32 = 3.0;
/// Path finding works on cells of so many nodes.
const CELL: usize = 2;
/// Cells nearer to a wall than this are not walked through.
const TIGHT: f32 = 0.4;

#[derive(Debug)]
pub struct Ground {
    origin: V2,
    w: usize,
    h: usize,
    /// Distance to the nearest wall; negative inside of it.
    dist: Vec<f32>,
    /// The same without water, for shots and eyes. Empty: there is no water.
    air: Vec<f32>,
    gates: Vec<[f32; 5]>,
    /// The distance in the middle of each cell of the path finding, without gates.
    rooms: Vec<f32>,
}

/// Shapes by squares of the ground, so that one need not ask each of them.
struct Near<'a> {
    origin: V2,
    squares: std::collections::HashMap<(i32, i32), Vec<&'a Shape>>,
}

impl<'a> Near<'a> {
    const SQUARE: f32 = 4.0;

    fn at(origin: V2, p: V2) -> (i32, i32) {
        let q = (p - origin) * (1.0 / Self::SQUARE);
        (q.x.floor() as i32, q.z.floor() as i32)
    }

    fn new(shapes: &'a [Shape], origin: V2) -> Self {
        let mut squares = std::collections::HashMap::<_, Vec<_>>::new();
        for s in shapes {
            let (lo, hi) = s.bounds();
            let e = v2(0.1, 0.1);
            let (a, b) = (Self::at(origin, lo - e), Self::at(origin, hi + e));
            for z in a.1..=b.1 {
                for x in a.0..=b.0 {
                    squares.entry((x, z)).or_default().push(s);
                }
            }
        }
        Self { origin, squares }
    }

    fn any(&self, p: V2) -> bool {
        let all = self.squares.get(&Self::at(self.origin, p));
        all.is_some_and(|all| all.iter().any(|s| s.contains(p)))
    }
}

/// How thick a post is that one can sit on: its radius.
const POST: f32 = 0.2;

impl Ground {
    pub fn new(def: &AreaDef) -> Self {
        let mut solid = def.block.clone();
        solid.extend(def.props.iter().map(crate::content::PropDef::body));
        solid.extend(def.topples.iter().map(crate::content::ToppleDef::foot));
        solid.extend(def.exits.iter().filter_map(|e| e.door).map(Shape::Wall));
        let mut g = Self::measure(def, &solid);
        if !def.water.is_empty() || !def.rails.is_empty() || !def.perches.is_empty() {
            let air = std::mem::take(&mut g.dist);
            let post = |p: &V2| Shape::Circle([p.x, p.z, POST]);
            solid.extend(def.perches.iter().map(post));
            solid.extend(def.water.iter().chain(&def.rails).cloned());
            g = Self::measure(def, &solid);
            g.air = air;
        }
        let (w, h) = (g.w / CELL, g.h / CELL);
        let room = |c| g.clearance(g.origin + centre(c, w), u32::MAX);
        g.rooms = (0..w * h).map(room).collect();
        g
    }

    fn measure(def: &AreaDef, block: &[Shape]) -> Self {
        let bounds = def.walk.iter().map(Shape::bounds).reduce(|a, b| {
            let lo = v2(a.0.x.min(b.0.x), a.0.z.min(b.0.z));
            (lo, v2(a.1.x.max(b.1.x), a.1.z.max(b.1.z)))
        });
        let (lo, hi) = bounds.unwrap_or_default();
        let origin = lo - v2(1.0, 1.0);
        let size = hi - origin + v2(1.0, 1.0);
        let (w, h) = ((size.x / NODE) as usize + 2, (size.z / NODE) as usize + 2);

        let (walk, solid) = (Near::new(&def.walk, origin), Near::new(block, origin));
        let open = |p: V2| walk.any(p) && !solid.any(p);
        let mut dist = vec![FAR; w * h];
        let reach = (FAR / NODE) as i32;
        // Every piece of an edge with ground on one side and none on the other is a wall.
        let mut wall = |p: V2, out: V2| {
            if open(p + out * 0.02) == open(p - out * 0.02) {
                return;
            }
            let at = (p - origin) * (1.0 / NODE);
            let (cx, cz) = (at.x as i32, at.z as i32);
            for z in (cz - reach).max(0)..=(cz + reach).min(h as i32 - 1) {
                for x in (cx - reach).max(0)..=(cx + reach).min(w as i32 - 1) {
                    let d = (at - v2(x as f32, z as f32)).len() * NODE;
                    let n = &mut dist[z as usize * w + x as usize];
                    *n = n.min(d);
                }
            }
        };
        for s in def.walk.iter().chain(block) {
            s.edge(0.1, &mut wall);
        }
        // (With no wall between two nodes both are the same: only beside one has to look.)
        let mut before = (0.0, false);
        for (i, d) in dist.iter_mut().enumerate() {
            let alone = i % w == 0 || *d <= NODE || before.0 <= NODE;
            let is = if alone {
                open(origin + v2((i % w) as f32, (i / w) as f32) * NODE)
            } else {
                before.1
            };
            before = (*d, is);
            if !is {
                *d = -*d;
            }
        }
        // (A sluice stops nobody.)
        const NOWHERE: [f32; 5] = [f32::MIN / 4.0, 0.0, f32::MIN / 4.0, 0.0, 0.0];
        let wall = |g: &crate::content::GateDef| if g.pool.is_some() { NOWHERE } else { g.wall };
        let gates = def.gates.iter().map(wall);
        let gates = gates.chain(def.roots.iter().map(|r| r.wall));
        let gates = gates
            .chain(def.topples.iter().map(crate::content::ToppleDef::lies))
            .collect();
        Self {
            origin,
            w,
            h,
            dist,
            air: Vec::new(),
            gates,
            rooms: Vec::new(),
        }
    }

    /// Distance from `p` to the nearest wall (at most 3 m); negative inside of it. `open`: a bit
    /// for each gate that does not count.
    pub fn clearance(&self, p: V2, open: u32) -> f32 {
        self.measured(&self.dist, p, open)
    }

    /// The same for what flies: water is no wall.
    pub fn air(&self, p: V2, open: u32) -> f32 {
        let d = if self.air.is_empty() {
            &self.dist
        } else {
            &self.air
        };
        self.measured(d, p, open)
    }

    fn measured(&self, dist: &[f32], p: V2, open: u32) -> f32 {
        let at = (p - self.origin) * (1.0 / NODE);
        let max = v2(self.w as f32 - 1.001, self.h as f32 - 1.001);
        if !(at.x >= 0.0 && at.z >= 0.0 && at.x < max.x && at.z < max.z) {
            return -FAR;
        }
        let (x, z) = (at.x as usize, at.z as usize);
        let (fx, fz) = (at.x.fract(), at.z.fract());
        let i = z * self.w + x;
        let row = |i: usize| dist[i] * (1.0 - fx) + dist[i + 1] * fx;
        let mut d = row(i) * (1.0 - fz) + row(i + self.w) * fz;
        for g in self.shut(open) {
            d = d.min(p.dist(on_segment(p, v2(g[0], g[1]), v2(g[2], g[3]))) - g[4] / 2.0);
        }
        d
    }

    fn shut(&self, open: u32) -> impl Iterator<Item = &[f32; 5]> {
        let gates = self.gates.iter().enumerate();
        gates
            .filter(move |(i, _)| open >> i & 1 == 0)
            .map(|(_, g)| g)
    }

    /// Where the walls push to at `p`.
    pub fn away(&self, p: V2, open: u32) -> V2 {
        Self::uphill(p, &|p| self.clearance(p, open))
    }

    fn uphill(p: V2, clearance: &impl Fn(V2) -> f32) -> V2 {
        let e = NODE * 0.6;
        let c = |x, z| clearance(p + v2(x, z));
        v2(c(e, 0.0) - c(-e, 0.0), c(0.0, e) - c(0.0, -e)).unit()
    }

    /// Goes from `from` by `by` as far as the walls let a body of radius `r`, sliding along them.
    pub fn slide(&self, from: V2, by: V2, r: f32, open: u32) -> V2 {
        self.go(from, by, r, open, false)
    }

    /// The same; `leaps`: over water and railings.
    pub fn go(&self, from: V2, by: V2, r: f32, open: u32, leaps: bool) -> V2 {
        let clearance = |p| {
            if leaps {
                self.air(p, open)
            } else {
                self.clearance(p, open)
            }
        };
        let steps = (by.len() / 0.2).ceil().clamp(1.0, 40.0);
        let mut p = from;
        for _ in 0..steps as usize {
            let to = p + by * (1.0 / steps);
            let next = Self::beside(to, r, clearance);
            // (Never through a wall, whatever it is made of.)
            if clearance(next) < r - 0.12 && clearance(p) > r - 0.12 {
                break;
            }
            p = next;
        }
        p
    }

    /// The nearest place to `p` with room for `r`, if it is not far.
    pub fn free(&self, p: V2, r: f32, open: u32) -> V2 {
        let at = Self::beside(p, r, |p| self.clearance(p, open));
        if self.clearance(at, open) >= r {
            return at;
        }
        // In the middle of something there is no uphill: look around, then.
        let around = (1..=16).flat_map(|k| (0..16).map(move |i| (k as f32 * 0.25, i as f32)));
        around
            .map(|(off, i)| p + V2::from_angle(i * std::f32::consts::TAU / 16.0) * off)
            .find(|q| self.clearance(*q, open) >= r)
            .unwrap_or(at)
    }

    fn beside(mut p: V2, r: f32, clearance: impl Fn(V2) -> f32) -> V2 {
        for _ in 0..6 {
            let c = clearance(p);
            if c >= r {
                break;
            }
            p += Self::uphill(p, &clearance) * (r - c + 0.005);
        }
        p
    }

    /// Whether a body of radius `r` can go straight from `a` to `b`.
    pub fn clear(&self, a: V2, b: V2, r: f32, open: u32) -> bool {
        Self::free_way(a, b, r, |p| self.clearance(p, open))
    }

    /// Whether one sees `b` from `a`, and can shoot there.
    pub fn sees(&self, a: V2, b: V2, open: u32) -> bool {
        Self::free_way(a, b, 0.05, |p| self.air(p, open))
    }

    fn free_way(a: V2, b: V2, r: f32, clearance: impl Fn(V2) -> f32) -> bool {
        let (d, len) = ((b - a).unit(), a.dist(b));
        let mut t = 0.0;
        while t < len {
            let c = clearance(a + d * t);
            if c < r {
                return false;
            }
            t += (c - r).max(0.15);
        }
        true
    }

    /// The way to `goal` from everywhere within `reach` metres of walking.
    pub fn flow(&self, goal: V2, open: u32, reach: f32) -> Flow {
        self.flow_where(goal, open, reach, |_| true)
    }

    /// The same, only over ground of which `ok` says so.
    pub fn flow_where(&self, goal: V2, open: u32, reach: f32, ok: impl Fn(V2) -> bool) -> Flow {
        let (w, h) = (self.w / CELL, self.h / CELL);
        let mut flow = Flow {
            origin: self.origin,
            w,
            h,
            steps: vec![u16::MAX; w * h],
            open,
        };
        let Some(start) = flow.cell(self.free(goal, TIGHT + 0.1, open)) else {
            return flow;
        };
        let shut: Vec<[f32; 5]> = self.shut(open).copied().collect();
        let passable = |c: usize| {
            let mut room = self.rooms[c];
            for g in &shut {
                let p = self.origin + centre(c, w);
                let off = p.dist(on_segment(p, v2(g[0], g[1]), v2(g[2], g[3])));
                room = room.min(off - g[4] / 2.0);
            }
            room
        };
        // (Cost in tenths of a cell.)
        let max = (reach / (NODE * CELL as f32) * 10.0) as u16;
        // (No step costs more than 20: a ring of lists, one for each cost, needs no sorting.)
        let mut ring: [Vec<usize>; 32] = Default::default();
        let (mut now, mut left) = (0u16, 1);
        let mut steps = std::mem::take(&mut flow.steps);
        steps[start] = 0;
        ring[0].push(start);
        while left > 0 {
            let Some(c) = ring[usize::from(now % 32)].pop() else {
                now += 1;
                continue;
            };
            left -= 1;
            let d = now;
            if d > steps[c] {
                continue;
            }
            for (dx, dz) in AROUND {
                let (x, z) = ((c % w) as i32 + dx, (c / w) as i32 + dz);
                if x < 0 || z < 0 || x >= w as i32 || z >= h as i32 {
                    continue;
                }
                let n = z as usize * w + x as usize;
                let straight = if dx == 0 || dz == 0 { 10 } else { 14 };
                if d + straight >= steps[n] || d + straight > max {
                    continue;
                }
                let room = passable(n);
                if room < TIGHT || !ok(flow.origin + centre(n, w)) {
                    continue;
                }
                // Along the middle rather than along the wall.
                let cost = d + straight + if room < 0.9 { 6 } else { 0 };
                if cost < steps[n] {
                    steps[n] = cost;
                    ring[usize::from(cost % 32)].push(n);
                    left += 1;
                }
            }
        }
        flow.steps = steps;
        flow
    }

    /// For tests of determinism.
    pub fn fingerprint(&self) -> u64 {
        self.dist
            .iter()
            .fold(0, |h, d| mix(&[h, u64::from(d.to_bits())]))
    }
}

const AROUND: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];

fn centre(c: usize, w: usize) -> V2 {
    v2((c % w) as f32 + 0.5, (c / w) as f32 + 0.5) * (NODE * CELL as f32)
}

/// For every place the next step towards one goal.
#[derive(Debug, Clone)]
pub struct Flow {
    origin: V2,
    w: usize,
    h: usize,
    steps: Vec<u16>,
    pub open: u32,
}

impl Flow {
    fn cell(&self, p: V2) -> Option<usize> {
        let at = (p - self.origin) * (1.0 / (NODE * CELL as f32));
        let ok = at.x >= 0.0 && at.z >= 0.0 && at.x < self.w as f32 && at.z < self.h as f32;
        ok.then(|| at.z as usize * self.w + at.x as usize)
    }

    /// Metres to walk from `p`, about. `None`: no way, or too far.
    pub fn distance(&self, p: V2) -> Option<f32> {
        let s = self.steps[self.cell(p)?];
        (s != u16::MAX).then(|| f32::from(s) / 10.0 * NODE * CELL as f32)
    }

    /// Which way to go from `p`.
    pub fn next(&self, p: V2) -> Option<V2> {
        let mut at = self.cell(p)?;
        let mut found = false;
        if self.steps[at] == u16::MAX {
            // Squeezed in a corner: back to where there is a way, rather further along it than
            // back (or one would go to and fro). Not so far that a wall could be in between.
            let (x, z) = ((at % self.w) as i32, (at / self.w) as i32);
            let known = |far: i32| {
                let around = (-far..=far).flat_map(|dz| (-far..=far).map(move |dx| (dx, dz)));
                around
                    .map(|(dx, dz)| (dx.abs().max(dz.abs()), x + dx, z + dz))
                    .filter(|(_, x, z)| {
                        (0..self.w as i32).contains(x) && (0..self.h as i32).contains(z)
                    })
                    .map(|(off, x, z)| (off, z as usize * self.w + x as usize))
                    .filter(|(_, n)| self.steps[*n] < u16::MAX)
                    .min_by_key(|(off, n)| (i32::from(self.steps[*n]) + off * 10, *n))
            };
            at = known(1).or_else(|| known(2)).or_else(|| known(3))?.1;
            found = true;
        }
        // Up to four steps ahead, which makes the way smooth; but not across a corner, or one would
        // press against it and stay there.
        let to = |at: usize| self.origin + centre(at, self.w);
        let sees = |at: usize| {
            let by = to(at) - p;
            (1..=6).all(|i| {
                let c = self.cell(p + by * (i as f32 / 6.0));
                c.is_some_and(|c| self.steps[c] < u16::MAX)
            })
        };
        let mut goes = at;
        for i in 0..if found { 0 } else { 4 } {
            let mut best = (self.steps[at], at);
            for (dx, dz) in AROUND {
                let (x, z) = ((at % self.w) as i32 + dx, (at / self.w) as i32 + dz);
                if x >= 0 && z >= 0 && x < self.w as i32 && z < self.h as i32 {
                    let n = z as usize * self.w + x as usize;
                    best = best.min((self.steps[n], n));
                }
            }
            if best.1 == at || i > 0 && !sees(best.1) {
                break;
            }
            found = true;
            at = best.1;
            goes = at;
        }
        let d = (to(goes) - p).unit();
        (found && d != V2::ZERO).then_some(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two rooms, a doorway between them with a gate, and a pillar.
    fn ground() -> Ground {
        let def: AreaDef = serde_json::from_str(
            r#"{ "id": 9, "key": "t", "name": "T", "line": "-", "level": 1, "start": [2, 2],
              "walk": [ {"poly": [[0,0],[10,0],[10,10],[0,10]]}, {"poly": [[9.5,6],[12.5,6],[12.5,9],[9.5,9]]},
                        {"poly": [[12,0],[22,0],[22,10],[12,10]]} ],
              "block": [ {"circle": [5,5,1]} ],
              "gates": [ {"wall": [11,5.5,11,9.5,0.5], "after": []} ], "groups": [] }"#,
        )
        .unwrap();
        Ground::new(&def)
    }

    #[test]
    fn one_gets_out_of_the_middle_of_something() {
        let g = ground();
        let p = g.free(v2(5.0, 5.0), 0.5, 0);
        assert!(g.clearance(p, 0) >= 0.5, "{p:?}");
        // And there is a way to it.
        let f = g.flow(v2(5.0, 5.0), 0, 60.0);
        assert!(f.next(v2(1.0, 1.0)).is_some());
    }

    #[test]
    fn distances_to_walls_are_right() {
        let g = ground();
        for (p, d) in [
            (v2(2.0, 5.0), 2.0),
            (v2(5.0, 7.0), 1.0),
            (v2(1.0, 8.5), 1.0),
            (v2(-0.5, 5.0), -0.5),
            (v2(14.0, 3.0), 2.0),
        ] {
            assert!(
                (g.clearance(p, 1) - d).abs() < 0.08,
                "{p:?}: {}",
                g.clearance(p, 1)
            );
        }
        // Where the rooms overlap there is no wall.
        assert!(g.clearance(v2(9.8, 7.5), 1) > 1.2);
        assert!(g.clearance(v2(11.0, 7.5), 0) < 0.0, "the gate is shut");
        assert_eq!(g.clearance(v2(f32::NAN, 0.0), 0), -FAR);
    }

    #[test]
    fn nobody_goes_through_walls() {
        let g = ground();
        let mut rng = crate::geom::Rng::new(1);
        for _ in 0..2000 {
            let from = g.free(v2(rng.range(0.5, 9.5), rng.range(0.5, 9.5)), 0.4, 0);
            let to = g.slide(from, rng.around(V2::ZERO, 8.0), 0.4, 0);
            assert!(g.clearance(to, 0) > 0.25, "{from:?} {to:?}");
            assert!(to.x < 10.9, "through the gate: {from:?} {to:?}");
        }
        // Along the wall it goes on.
        let p = g.slide(v2(3.0, 0.5), v2(2.0, -2.0), 0.4, 0);
        assert!(p.x > 4.5, "{p:?}");
    }

    #[test]
    fn a_way_is_found_around_things_and_through_open_gates() {
        let g = ground();
        let goal = v2(20.0, 2.0);
        assert!(
            g.flow(goal, 0, 60.0).distance(v2(2.0, 2.0)).is_none(),
            "shut"
        );
        let f = g.flow(goal, 1, 60.0);
        let mut p = v2(2.0, 5.0);
        let mut walked = 0.0;
        while p.dist(goal) > 1.0 {
            let n = g.slide(p, f.next(p).expect("a way") * 0.15, 0.4, 1);
            walked += n.dist(p);
            p = n;
            assert!(walked < 28.0, "stuck at {p:?}");
        }
        assert!(!g.clear(v2(2.0, 5.0), v2(8.0, 5.0), 0.3, 0), "the pillar");
        assert!(g.clear(v2(2.0, 2.0), v2(8.0, 2.0), 0.3, 0));
    }
}
