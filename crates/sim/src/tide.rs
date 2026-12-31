//! The tide: everybody in an area sees the same water at the same time, because it follows the
//! clock of the world and nothing else (but for a boss who calls it).

use serde::Deserialize;

use crate::breaks::Open;
use crate::content::AreaDef;
use crate::geom::{Shape, V2, v2};
use crate::ground::Ground;

/// Seconds of each part, beginning at the lowest water.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TideDef {
    pub low: f32,
    pub rise: f32,
    pub high: f32,
    pub fall: f32,
}

/// Ground that the water comes over.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlatDef {
    pub shape: Shape,
    /// Stone that stands out of it.
    #[serde(default)]
    pub without: Vec<Shape>,
    /// One wades from this level on (0: lowest, 1: highest water). Below 0: always.
    pub wade: f32,
    /// Deep from this level on. Above 1: never.
    pub deep: f32,
}

impl FlatDef {
    fn contains(&self, p: V2) -> bool {
        self.shape.contains(p) && !self.without.iter().any(|s| s.contains(p))
    }
}

/// Swims from this level on, and carries.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RaftDef {
    pub shape: Shape,
    pub floats: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Depth {
    Dry,
    /// Slows.
    Wade,
    /// Slows more, and carries everybody to the nearest shore ([`Waters::shore`]). Never shuts.
    Deep,
}

/// Above this the water is high, for those to whom it matters.
pub const HIGH: f32 = 0.5;
/// With more shapes than this the wet ground is laid out once, instead of asked each time.
const MANY: usize = 24;
/// So far around is looked for dry ground.
const ASHORE: f32 = 60.0;
/// How fast one walks there.
pub const WADE: f32 = 0.66;
pub const SWIM: f32 = 0.4;
/// Metres a second, towards the shore: more than anybody walks there.
pub const CURRENT: f32 = 4.6;
/// The turn of the water shows so many seconds before.
pub const FOAM: f32 = 6.0;

impl TideDef {
    fn whole(&self) -> f32 {
        self.low + self.rise + self.high + self.fall
    }

    /// The level at this time (seconds), 0 to 1.
    pub fn level(&self, secs: f64) -> f32 {
        let t = secs.rem_euclid(f64::from(self.whole())) as f32;
        let smooth = |k: f32| k * k * (3.0 - 2.0 * k);
        let t = t - self.low;
        if t < 0.0 {
            0.0
        } else if t < self.rise {
            smooth(t / self.rise)
        } else if t < self.rise + self.high {
            1.0
        } else {
            1.0 - smooth((t - self.rise - self.high) / self.fall)
        }
    }

    /// Whether it rises (`Some(true)`) or falls within the next seconds: what the foam shows.
    pub fn turns(&self, secs: f64) -> Option<bool> {
        let (now, soon) = (self.level(secs), self.level(secs + f64::from(FOAM)));
        if now <= 0.0 && soon > 0.0 {
            Some(true)
        } else {
            (now >= 1.0 && soon < 1.0).then_some(false)
        }
    }

    /// Which way the water turns next, and in how many seconds it begins to.
    pub fn next(&self, secs: f64) -> (bool, f32) {
        let t = secs.rem_euclid(f64::from(self.whole())) as f32;
        let falls = self.low + self.rise + self.high;
        if t < self.low {
            (true, self.low - t)
        } else if t < falls {
            (false, falls - t)
        } else {
            (true, self.whole() - t + self.low)
        }
    }

    /// Seconds to add to the clock so that the water begins to rise (or fall) right now.
    pub fn call(&self, secs: f64, high: bool) -> f32 {
        let whole = f64::from(self.whole());
        let begins = if high {
            self.low
        } else {
            self.low + self.rise + self.high
        };
        (f64::from(begins) - secs).rem_euclid(whole) as f32
    }
}

/// The water of one area.
#[derive(Debug, Default)]
pub struct Waters {
    tide: Option<TideDef>,
    flats: Vec<FlatDef>,
    rafts: Vec<RaftDef>,
    origin: V2,
    w: usize,
    /// For each square metre the way to ground that is never deep.
    shore: Vec<V2>,
    /// Where there are many flats and mounds: for each piece of a quarter of a square metre from which
    /// level on one wades and swims there.
    sheet: Vec<(f32, f32)>,
    /// What fills while a gate is shut (its bit in `open`).
    pools: Vec<(usize, Shape)>,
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

impl Waters {
    pub fn new(def: &AreaDef, ground: &Ground) -> Self {
        let pools = def.gates.iter().enumerate();
        let pools = pools.filter_map(|(i, g)| Some((i, g.pool.clone()?)));
        let pools: Vec<(usize, Shape)> = pools.collect();
        let Some(tide) = def.tide else {
            return Self {
                pools,
                ..Self::default()
            };
        };
        let bounds = def.walk.iter().map(Shape::bounds).reduce(|a, b| {
            let lo = v2(a.0.x.min(b.0.x), a.0.z.min(b.0.z));
            (lo, v2(a.1.x.max(b.1.x), a.1.z.max(b.1.z)))
        });
        let (lo, hi) = bounds.unwrap_or_default();
        let (w, h) = (
            (hi.x - lo.x).ceil() as usize + 1,
            (hi.z - lo.z).ceil() as usize + 1,
        );
        // From every dry place outwards, over ground one can walk on.
        let at = |c: usize| lo + v2((c % w) as f32 + 0.5, (c / w) as f32 + 0.5);
        // (Dry as a whole, or the middle of it could be wet for `depth`.)
        let deep = |p: V2| {
            let near = [
                v2(0.0, 0.0),
                v2(0.25, 0.25),
                v2(-0.25, 0.25),
                v2(0.25, -0.25),
                v2(-0.25, -0.25),
            ];
            let under = |p: V2| def.flats.iter().any(|f| f.deep <= 1.0 && f.contains(p));
            near.iter().any(|d| under(p + *d))
        };
        let walks: Vec<bool> = (0..w * h)
            .map(|c| ground.clearance(at(c), u32::MAX) > 0.42)
            .collect();
        let mut near: Vec<bool> = (0..w * h).map(|c| walks[c] && !deep(at(c))).collect();
        let mut shore = vec![V2::ZERO; w * h];
        // (Never across a corner, where one would hang on it, but for what lies only behind one.)
        for around in [false, true] {
            let mut edge: std::collections::VecDeque<usize> =
                (0..w * h).filter(|c| near[*c]).collect();
            while let Some(c) = edge.pop_front() {
                for (dx, dz) in AROUND {
                    let (x, z) = ((c % w) as i32 + dx, (c / w) as i32 + dz);
                    if x < 0 || z < 0 || x >= w as i32 || z >= h as i32 {
                        continue;
                    }
                    let n = z as usize * w + x as usize;
                    let free = walks[z as usize * w + c % w] && walks[(c / w) * w + x as usize];
                    // (A thin post stands just where four of these meet.)
                    let between = (at(c) + at(n)) * 0.5;
                    let free = free && (walks[n] && ground.clearance(between, u32::MAX) > 0.42);
                    if walks[n] && !near[n] && (free || around) {
                        // Always one step back the way we came: round every corner.
                        near[n] = true;
                        shore[n] = (at(c) - at(n)).unit();
                        edge.push_back(n);
                    }
                }
            }
        }
        // Close to a wall: first away from it, to a place that knows.
        for c in (0..w * h).filter(|c| !near[*c]) {
            let known = AROUND.iter().find_map(|(dx, dz)| {
                let (x, z) = ((c % w) as i32 + dx, (c / w) as i32 + dz);
                let inside = x >= 0 && z >= 0 && x < w as i32 && z < h as i32;
                let n = (z * w as i32 + x).max(0) as usize;
                (inside && near[n]).then_some(n)
            });
            shore[c] = known.map_or(V2::ZERO, |n| (at(n) - at(c)).unit());
        }
        let shapes: usize = def.flats.iter().map(|f| 1 + f.without.len()).sum();
        let wet = |p: V2| {
            let here = def.flats.iter().filter(|f| f.contains(p));
            here.fold((f32::MAX, f32::MAX), |a, f| {
                let deep = f.deep.max(f.wade);
                (a.0.min(f.wade), a.1.min(deep))
            })
        };
        let sheet = if shapes > MANY {
            let n = w * 2;
            let middle = |c: usize| v2((c % n) as f32 + 0.5, (c / n) as f32 + 0.5) * 0.5;
            (0..w * h * 4).map(|c| wet(lo + middle(c))).collect()
        } else {
            vec![]
        };
        Self {
            sheet,
            tide: Some(tide),
            flats: def.flats.clone(),
            rafts: def.rafts.clone(),
            origin: lo,
            w,
            shore,
            pools,
        }
    }

    pub fn has_tide(&self) -> bool {
        self.tide.is_some()
    }

    /// The level at this time of the world, `shift` (seconds) being what was added to its clock.
    pub fn level(&self, ms: f64, shift: f32) -> f32 {
        self.tide
            .map_or(0.0, |t| t.level(ms / 1000.0 + f64::from(shift)))
    }

    pub fn turns(&self, ms: f64, shift: f32) -> Option<bool> {
        self.tide
            .and_then(|t| t.turns(ms / 1000.0 + f64::from(shift)))
    }

    pub fn next(&self, ms: f64, shift: f32) -> Option<(bool, f32)> {
        self.tide.map(|t| t.next(ms / 1000.0 + f64::from(shift)))
    }

    /// The shift that makes the water rise or fall from now on.
    pub fn call(&self, ms: f64, shift: f32, high: bool) -> f32 {
        let Some(t) = self.tide else { return 0.0 };
        let more = t.call(ms / 1000.0 + f64::from(shift), high);
        (shift + more).rem_euclid(t.whole())
    }

    pub fn depth(&self, p: V2, level: f32) -> Depth {
        if !self.sheet.is_empty() {
            let d = p - self.origin;
            let (x, z) = ((d.x * 2.0) as usize, (d.z * 2.0) as usize);
            let inside = d.x >= 0.0 && d.z >= 0.0 && x < self.w * 2;
            let (wade, deep) = self
                .sheet
                .get(z * self.w * 2 + x)
                .filter(|_| inside)
                .copied()
                .unwrap_or((f32::MAX, f32::MAX));
            let wet = level >= wade;
            return match wet && !self.floats(p, level) {
                true if level >= deep => Depth::Deep,
                true => Depth::Wade,
                false => Depth::Dry,
            };
        }
        let mut d = Depth::Dry;
        for f in self
            .flats
            .iter()
            .filter(|f| level >= f.wade && f.contains(p))
        {
            d = d.max(if level >= f.deep {
                Depth::Deep
            } else {
                Depth::Wade
            });
        }
        if d > Depth::Dry && self.floats(p, level) {
            Depth::Dry
        } else {
            d
        }
    }

    fn floats(&self, p: V2, level: f32) -> bool {
        let rafts = &mut self.rafts.iter();
        rafts.any(|r| level >= r.floats && r.shape.contains(p))
    }

    /// Whether this lies in a pool that is full just now.
    pub fn pool(&self, p: V2, open: impl Into<Open>) -> bool {
        let open = open.into().gates;
        let full = |i: usize| open >> i & 1 == 0;
        self.pools.iter().any(|(i, s)| full(*i) && s.contains(p))
    }

    /// The gate of the pool at `p`, or of the nearest one.
    pub fn sluice(&self, p: V2) -> Option<usize> {
        let far = |s: &Shape| {
            let (lo, hi) = s.bounds();
            if s.contains(p) {
                0.0
            } else {
                ((lo + hi) * 0.5).dist(p)
            }
        };
        let near = self.pools.iter();
        let near = near.min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)));
        near.map(|(i, _)| *i)
    }

    pub fn wet(&self, p: V2, level: f32, open: impl Into<Open>) -> bool {
        self.pool(p, open) || self.depth(p, level) > Depth::Dry
    }

    /// Whether this is sand (bare now or under water), and no stone.
    pub fn sand(&self, p: V2) -> bool {
        self.flats.iter().any(|f| f.contains(p))
    }

    /// Whether nothing deep lies between two places.
    pub fn dry(&self, a: V2, b: V2, level: f32) -> bool {
        let n = a.dist(b).ceil().max(1.0) as usize;
        let at = |i: usize| a + (b - a) * (i as f32 / n as f32);
        self.tide.is_none() || (0..=n).all(|i| self.depth(at(i), level) < Depth::Deep)
    }

    /// Which way leads out of deep water.
    pub fn shore(&self, p: V2) -> V2 {
        let d = p - self.origin;
        if d.x < 0.0 || d.z < 0.0 || d.x >= self.w as f32 {
            return V2::ZERO;
        }
        match self.shore.get(d.z as usize * self.w + d.x as usize) {
            // The middle of this square is dry already.
            Some(s) if *s == V2::ZERO => (v2(d.x.floor() + 0.5, d.z.floor() + 0.5) - d).unit(),
            s => s.copied().unwrap_or_default(),
        }
    }

    /// The nearest place to stand that stays dry at the highest water, if `p` does not. Never one that
    /// cannot be walked to from there.
    pub fn ashore(&self, ground: &Ground, p: V2, open: impl Into<Open>) -> V2 {
        let open = open.into();
        let dry = |p: V2| self.depth(p, 1.0) == Depth::Dry;
        if self.tide.is_none() || dry(p) {
            return p;
        }
        let ways = ground.flow(p, open, ASHORE * 1.6);
        let rings = (2..=(ASHORE * 2.0) as usize).map(|r| r as f32 * 0.5);
        let all = rings.flat_map(|r| {
            (0..24).map(move |k| p + V2::from_angle(k as f32 * std::f32::consts::TAU / 24.0) * r)
        });
        let mut all = all.filter(|q| dry(*q) && ground.clearance(*q, open) > 0.6);
        all.find(|q| ways.distance(*q).is_some()).unwrap_or(p)
    }

    /// What the water does to somebody at `p`: how fast they walk, and where it carries them.
    pub fn takes(&self, p: V2, level: f32, open: impl Into<Open>) -> (f32, V2) {
        match self.depth(p, level) {
            Depth::Dry if self.pool(p, open) => (WADE, V2::ZERO),
            Depth::Dry => (1.0, V2::ZERO),
            Depth::Wade => (WADE, V2::ZERO),
            Depth::Deep => (SWIM, self.shore(p) * CURRENT),
        }
    }
}
