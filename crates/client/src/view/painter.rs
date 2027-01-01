//! Paints the ground, one square at a time, from a short recipe. Nothing of it is stored: every stone, crack, puddle and tuft follows from its place and
//! the seed of the map, so a square looks the same whenever and from whichever side it is painted, and neighbours fit without a seam.
//! Engine-free, and safe to use from several threads. The rules are those of `tools/artgen/area.py`.

use std::ops::Range;

use serde::Deserialize;

mod land;
use land::off_rect;
mod shore;
mod wild;
pub use land::{Land, OVER};
use shore::Levels;
pub use shore::{Shore, TH, TW};
use wild::Wild;

/// size of a square in pixels of the low resolution: 6 m by 6.25 m
pub const W: usize = 276;
pub const H: usize = 184;
pub const WIDE: f32 = 6.0;
pub const DEEP: f32 = 6.25;
const PX: f32 = 46.0;
const PZ: f32 = 29.44;
/// painted round the square and thrown away: filters and strokes need their neighbours
/// (blades of 16 pixels, that stand where filters of 9 have settled)
const M: usize = 34;
const BW: usize = W + 2 * M;
const BH: usize = H + 2 * M;
/// metres of a cell of the distance field
const CELL: f32 = 0.1;

#[derive(Deserialize, Clone, Debug)]
pub struct Court {
    rect: [f32; 4],
    #[serde(default)]
    floor: String,
}
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Features {
    /// middle, radius
    #[serde(default)]
    roses: Vec<[f32; 3]>,
    /// middle, radius: a round of worn stones, laid like a table for seven
    #[serde(default)]
    plates: Vec<[f32; 3]>,
    /// middle, and size if it is another than usual
    #[serde(default)]
    ledgers: Vec<Vec<f32>>,
    /// middle, half sizes
    #[serde(default)]
    puddles: Vec<[f32; 4]>,
}
/// Light that falls through a row of lancets: middle of the row, upper edge, how many, width and height of one, metres on the floor.
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Window {
    x: f32,
    z: f32,
    n: u32,
    w: f32,
    h: f32,
    #[serde(default)]
    kind: Gap,
}
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
enum Gap {
    /// a lancet with its stonework
    #[default]
    Window,
    /// long rents in the clouds
    Cloud,
    /// spots under a bare crown
    Leaves,
}
/// Where the fog begins and where it is thickest, metres from the edge of the ground.
#[derive(Deserialize, Clone, Copy, Debug)]
pub struct Fog {
    inner: f32,
    outer: f32,
    amount: f32,
}
impl Default for Fog {
    fn default() -> Self {
        Self {
            inner: 3.2,
            outer: 0.2,
            amount: 1.0,
        }
    }
}
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Poly(Vec<[f32; 2]>),
    /// middle, radius
    Circle([f32; 3]),
    /// from, to, thickness
    Wall([f32; 5]),
}
#[derive(Deserialize, Clone, Debug)]
pub struct Patch {
    kind: String,
    shape: Shape,
}
/// A trodden way.
#[derive(Deserialize, Clone, Debug)]
pub struct Path {
    kind: String,
    points: Vec<[f32; 2]>,
    width: f32,
}

/// Where feet go: there the floor is pale and smooth, and nothing grows. Everywhere on such a map the joints wander, and here and there something has
/// sunk in or cracked.
#[derive(Deserialize, Clone, Debug)]
pub struct Worn {
    /// middle line and breadth
    #[serde(default)]
    lines: Vec<(Vec<[f32; 2]>, f32)>,
    /// where one stands: middle, radius
    #[serde(default)]
    spots: Vec<[f32; 3]>,
}
impl Worn {
    /// Only what can be seen in this rectangle: a large map has many ways.
    fn near(&self, lo: [f32; 2], hi: [f32; 2]) -> Self {
        let touches = |p: &[f32; 2], r: f32| {
            p[0] + r > lo[0] && p[0] - r < hi[0] && p[1] + r > lo[1] && p[1] - r < hi[1]
        };
        let mut lines = vec![];
        for (l, wide) in &self.lines {
            // (in pieces: of a long way only some are near)
            for p in l.windows(2) {
                let (a, b) = (p[0], p[1]);
                let middle = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                let half = (a[0] - b[0]).hypot(a[1] - b[1]) * 0.5;
                if touches(&middle, half + wide * 0.5) {
                    lines.push((p.to_vec(), *wide));
                }
            }
        }
        let spots = self.spots.iter().filter(|s| touches(&[s[0], s[1]], s[2]));
        Self {
            lines,
            spots: spots.copied().collect(),
        }
    }
    /// 0 never trodden .. 1 in the middle of the way
    fn at(&self, x: f32, z: f32) -> f32 {
        let to = |a: [f32; 2], b: [f32; 2]| {
            let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
            let l = (ex * ex + ez * ez).max(1e-9);
            let t = (((x - a[0]) * ex + (z - a[1]) * ez) / l).clamp(0.0, 1.0);
            (a[0] + ex * t - x).hypot(a[1] + ez * t - z)
        };
        let lines = self.lines.iter().map(|(l, wide)| {
            let d = l
                .windows(2)
                .map(|p| to(p[0], p[1]))
                .fold(f32::MAX, f32::min);
            1.0 - d / (wide * 0.5)
        });
        let spots = self.spots.iter();
        let spots = spots.map(|[a, b, r]| 1.0 - (x - a).hypot(z - b) / r);
        lines.chain(spots).fold(0.0, f32::max)
    }
}

/// What `area.json` says about the ground.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Recipe {
    seed: u32,
    #[serde(default)]
    courts: Vec<Court>,
    #[serde(default)]
    features: Features,
    /// puddles for each square metre
    #[serde(default)]
    wetness: f32,
    #[serde(default)]
    windows: Vec<Window>,
    #[serde(default)]
    fog: Fog,
    /// open country: kinds of ground, later ones over earlier ones, the first lies everywhere
    #[serde(default)]
    ground: Vec<Patch>,
    #[serde(default)]
    paths: Vec<Path>,
    /// a floor that people have walked on for a few hundred years; maps without it are painted as ever
    #[serde(default)]
    worn: Option<Worn>,
    /// so many steps lighter than elsewhere is what is laid and strewn here: slabs, cobbles, gravel
    #[serde(default)]
    pale: f32,
    /// what is solid in the middle of the ground
    #[serde(default)]
    holes: Vec<Vec<[f32; 2]>>,
    /// under the open sky: how much of the ground the moon finds between the clouds, 0..1
    #[serde(default)]
    open: f32,
    /// graves that are part of the ground: head end, length, turn in degrees, what lies on them
    /// (0 grass, 1 bare earth, 2 sunk in, 3 dug today, 4 ivy in a kerb)
    #[serde(default)]
    mounds: Vec<(f32, f32, f32, f32, u8)>,
    /// under a roof: nothing grows
    #[serde(default)]
    indoors: bool,
    /// a room in a house: behind its walls are the joists of other rooms, not the land
    #[serde(default)]
    shut: bool,
    /// how much of the floor stands under water, 0..1
    #[serde(default)]
    flood: f32,
    /// fields by daylight
    #[serde(default)]
    land: Option<Land>,
    /// what grows under the night sky
    #[serde(default)]
    wild: Option<Wild>,
    /// ground that the sea comes over
    #[serde(default)]
    shore: Option<Shore>,
}

#[cfg(test)]
impl Recipe {
    /// Whether water is painted that fills this rectangle to its edges.
    pub fn is_water(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> bool {
        self.ground.iter().filter(|p| p.kind == "water").any(|p| {
            let l = Layer::new(&p.kind, p.shape.line(), None);
            let near = |a: f32, b: f32| (a - b).abs() < 0.1;
            near(l.lo[0], x0) && near(l.lo[1], z0) && near(l.hi[0], x1) && near(l.hi[1], z1)
        })
    }
}
#[cfg(test)]
impl Shape {
    fn line(&self) -> Vec<[f32; 2]> {
        match self {
            Self::Poly(l) => l.clone(),
            _ => vec![[f32::MAX; 2]],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Grass,
    Earth,
    Gravel,
    Mud,
    Water,
    Slab,
    Cobble,
    Stubble,
    /// a runner of red wool, trodden pale in the middle
    Carpet,
    Plank,
    /// small, square, red
    Tile,
    /// what a fire has left of a floor
    Ash,
}
impl Kind {
    fn named(s: &str) -> Self {
        match s {
            "earth" => Self::Earth,
            "gravel" => Self::Gravel,
            "mud" => Self::Mud,
            "water" => Self::Water,
            "flagstone" => Self::Slab,
            "cobble" => Self::Cobble,
            "stubble" => Self::Stubble,
            "carpet" => Self::Carpet,
            "plank" => Self::Plank,
            "tile" => Self::Tile,
            "ash" => Self::Ash,
            _ => Self::Grass,
        }
    }
}
/// One kind of ground and where it lies.
struct Layer {
    kind: Kind,
    /// outline, or the middle line if there is a thickness
    line: Vec<[f32; 2]>,
    thick: Option<f32>,
    /// the pieces of a line that matter here, if not all of them do
    near: Option<Vec<[[f32; 2]; 2]>>,
    lo: [f32; 2],
    hi: [f32; 2],
}
impl Layer {
    fn new(kind: &str, line: Vec<[f32; 2]>, thick: Option<f32>) -> Self {
        let r = thick.unwrap_or(0.0) * 0.5;
        let far = |i: usize, s: f32| line.iter().map(|p| p[i] * s).fold(f32::MIN, f32::max) * s;
        Self {
            kind: Kind::named(kind),
            lo: [far(0, -1.0) - r, far(1, -1.0) - r],
            hi: [far(0, 1.0) + r, far(1, 1.0) + r],
            line,
            thick,
            near: None,
        }
    }
    /// From now on `off` is only asked for places in this rectangle, and whatever is more than `reach` is as good as far away.
    fn keep_near(&mut self, lo: [f32; 2], hi: [f32; 2], reach: f32) {
        let Some(w) = self.thick.filter(|_| self.line.len() > 1) else {
            return;
        };
        let far = reach + w * 0.5;
        let near = |i: usize, a: &[f32; 2], b: &[f32; 2]| {
            a[i].min(b[i]) - far <= hi[i] && a[i].max(b[i]) + far >= lo[i]
        };
        let all = self.line.windows(2).map(|p| [p[0], p[1]]);
        let some = all.filter(|[a, b]| near(0, a, b) && near(1, a, b));
        self.near = Some(some.collect());
    }
    /// Metres to its edge, negative inside.
    fn off(&self, x: f32, z: f32) -> f32 {
        let to = |a: [f32; 2], b: [f32; 2]| {
            let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
            let l = (ex * ex + ez * ez).max(1e-9);
            let t = (((x - a[0]) * ex + (z - a[1]) * ez) / l).clamp(0.0, 1.0);
            (a[0] + ex * t - x).hypot(a[1] + ez * t - z)
        };
        if let (Some(near), Some(w)) = (&self.near, self.thick) {
            return near.iter().fold(f32::MAX, |d, p| d.min(to(p[0], p[1]))) - w * 0.5;
        }
        let n = self.line.len();
        let (mut d, mut inside) = (f32::MAX, false);
        for i in 0..n {
            let (a, b) = (self.line[i], self.line[(i + 1) % n]);
            if self.thick.is_some() && i + 1 == n && n > 1 {
                break;
            }
            let (ex, ez) = (b[0] - a[0], b[1] - a[1]);
            d = d.min(to(a, b));
            if (a[1] > z) != (b[1] > z) && x < ex * (z - a[1]) / ez + a[0] {
                inside = !inside;
            }
        }
        match self.thick {
            Some(w) => d - w * 0.5,
            None if inside => -d,
            None => d,
        }
    }
}

/// Numbers of the ramps used here.
#[derive(Clone, Copy, Debug)]
pub struct Inks {
    pub stone: u8,
    pub moss: u8,
    pub earth: u8,
    pub water: u8,
    pub leaf: u8,
    pub pale: u8,
    pub dry: u8,
    pub wood: u8,
    pub red: u8,
    pub gold: u8,
}

/// The tone of what feet have polished: about `to`, paler than it was, and all of it alike.
fn trod(l: f32, way: f32, to: f32) -> f32 {
    let pale = to + (l - 2.6) * 0.45;
    let way = (way * 3.0).ceil() / 3.0;
    l + (pale - l) * way
}
fn hash(a: u32, b: i32, c: i32, d: u32) -> u32 {
    let mut h = a ^ 0x9E37_79B9;
    for x in [b as u32, c as u32, d] {
        h = (h ^ x).wrapping_mul(0x85EB_CA6B);
        h ^= h >> 15;
        h = h.wrapping_mul(0xC2B2_AE35);
        h ^= h >> 13;
    }
    h ^ (h >> 16)
}
/// A row of numbers in 0..1 that begins at a place.
struct Dice(u32);
impl Dice {
    fn new(seed: u32, a: i32, b: i32, c: u32) -> Self {
        Self(hash(seed, a, b, c) | 1)
    }
    fn unit(&mut self) -> f32 {
        // xorshift, spread once more: neighbouring seeds must not look alike
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0.wrapping_mul(0x9E37_79B9) >> 8) as f32 / 16_777_216.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    fn pick(&mut self, of: &[f32]) -> f32 {
        of[((self.unit() * of.len() as f32) as usize).min(of.len() - 1)]
    }
}

/// Distance to the edge of the ground one can walk on, positive inside.
struct Field {
    x0: f32,
    z0: f32,
    w: usize,
    h: usize,
    d: Vec<f32>,
}

impl Field {
    fn new(walk: &[Vec<[f32; 2]>], holes: &[Vec<[f32; 2]>], rect: [f32; 4]) -> Self {
        let (w, h) = ((rect[2] / CELL) as usize + 1, (rect[3] / CELL) as usize + 1);
        let all = walk
            .iter()
            .map(|p| (p, true))
            .chain(holes.iter().map(|p| (p, false)));
        let inside = Self::cells(all, rect, (w, h));
        let (a, b) = (far(&inside, w, h, false), far(&inside, w, h, true));
        Self {
            x0: rect[0],
            z0: rect[1],
            w,
            h,
            d: a.iter()
                .zip(&b)
                .map(|(a, b)| (a.sqrt() - b.sqrt()) * CELL)
                .collect(),
        }
    }
    /// Which cells lie inside of these outlines, the later ones over the earlier ones.
    fn cells<'a>(
        all: impl Iterator<Item = (&'a Vec<[f32; 2]>, bool)>,
        rect: [f32; 4],
        (w, h): (usize, usize),
    ) -> Vec<bool> {
        let mut inside = vec![false; w * h];
        for (p, open) in all {
            for j in 0..h {
                let z = rect[1] + (j as f32 + 0.5) * CELL;
                // where the row crosses the outline
                let mut cuts: Vec<f32> = (0..p.len())
                    .filter_map(|i| {
                        let (a, b) = (p[i], p[(i + 1) % p.len()]);
                        ((a[1] > z) != (b[1] > z))
                            .then(|| (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) + a[0])
                    })
                    .collect();
                cuts.sort_by(f32::total_cmp);
                for c in cuts.chunks_exact(2) {
                    let cell = |x: f32| ((x - rect[0]) / CELL - 0.5).ceil().max(0.0) as usize;
                    for i in cell(c[0])..cell(c[1]).min(w) {
                        inside[j * w + i] = open;
                    }
                }
            }
        }
        inside
    }
    fn at(&self, x: f32, z: f32) -> f32 {
        let i = ((x - self.x0) / CELL).clamp(0.0, self.w as f32 - 1.0) as usize;
        let j = ((z - self.z0) / CELL).clamp(0.0, self.h as f32 - 1.0) as usize;
        self.d[j * self.w + i]
    }
    fn smooth(&self, x: f32, z: f32) -> f32 {
        let u = ((x - self.x0) / CELL - 0.5).clamp(0.0, self.w as f32 - 1.001);
        let v = ((z - self.z0) / CELL - 0.5).clamp(0.0, self.h as f32 - 1.001);
        let (i, j) = (u as usize, v as usize);
        let (fu, fv) = (u.fract(), v.fract());
        let k = j * self.w + i;
        let (r, d) = (
            usize::from(i + 1 < self.w),
            self.w * usize::from(j + 1 < self.h),
        );
        let a = self.d[k] + (self.d[k + r] - self.d[k]) * fu;
        let b = self.d[k + d] + (self.d[k + d + r] - self.d[k + d]) * fu;
        a + (b - a) * fv
    }
}

/// Squared distance in cells to the nearest cell that is `of`; exact, in two passes over parabolas.
fn far(inside: &[bool], w: usize, h: usize, of: bool) -> Vec<f32> {
    const NONE: f32 = 1e12;
    let mut d: Vec<f32> = inside
        .iter()
        .map(|x| if *x == of { 0.0 } else { NONE })
        .collect();
    let n = w.max(h);
    let (mut f, mut at, mut from) = (vec![0.0f32; n], vec![0usize; n], vec![0.0f32; n + 1]);
    let mut line = |d: &mut [f32], start: usize, step: usize, len: usize| {
        for q in 0..len {
            f[q] = d[start + q * step];
        }
        let mut k = 0;
        at[0] = 0;
        from[0] = f32::MIN;
        from[1] = f32::MAX;
        let sq = |x: usize| (x * x) as f32;
        for q in 1..len {
            if f[q] >= NONE {
                continue;
            }
            loop {
                let p = at[k];
                let s = if f[p] >= NONE {
                    f32::MIN
                } else {
                    ((f[q] + sq(q)) - (f[p] + sq(p))) / (2.0 * (q - p) as f32)
                };
                if s <= from[k] && k > 0 {
                    k -= 1;
                    continue;
                }
                if s > from[k] {
                    k += 1;
                }
                at[k] = q;
                from[k] = if k == 0 { f32::MIN } else { s };
                from[k + 1] = f32::MAX;
                break;
            }
        }
        k = 0;
        for q in 0..len {
            while from[k + 1] < q as f32 {
                k += 1;
            }
            let p = at[k];
            let g = q as f32 - p as f32;
            d[start + q * step] = (g * g + f[p]).min(NONE);
        }
    };
    for i in 0..w {
        line(&mut d, i, w, h);
    }
    for j in 0..h {
        line(&mut d, j * w, 1, w);
    }
    d
}

/// One painted square.
#[derive(Default, Clone)]
pub struct Painted {
    /// W x H: ramp, shade level * 32, wetness, 255 where the moon reaches the floor
    pub floor: Vec<u8>,
    /// AW x AH: light in the air above 0, 1.2 and 2.4 m, fog
    pub air: Vec<u8>,
    /// plants, twelve bytes each
    pub cards: Vec<u8>,
    /// TW x TH: the levels from which a place is under water and from which it is deep; only where there is a tide
    pub tide: Vec<u8>,
}
/// pixels of the air: a quarter as many each way, it is soft
const COARSE: usize = 4;
pub const AW: usize = W / COARSE;
pub const AH: usize = H / COARSE;

pub struct Painter {
    /// towards the moon
    moon: [f32; 3],
    recipe: Recipe,
    field: Field,
    levels: Option<Levels>,
    layers: Vec<Layer>,
    ink: Inks,
}

fn layers(r: &Recipe) -> Vec<Layer> {
    let mut all: Vec<Layer> = r
        .ground
        .iter()
        .map(|p| match &p.shape {
            Shape::Poly(l) => Layer::new(&p.kind, l.clone(), None),
            Shape::Circle([x, z, r]) => Layer::new(&p.kind, vec![[*x, *z]], Some(r * 2.0)),
            Shape::Wall([a, b, c, d, t]) => Layer::new(&p.kind, vec![[*a, *b], [*c, *d]], Some(*t)),
        })
        .collect();
    // trodden ways lie on the meadow, but under what somebody has laid
    let ways = r
        .paths
        .iter()
        .map(|p| Layer::new(&p.kind, p.points.clone(), Some(p.width)));
    let at = all.len().min(1);
    all.splice(at..at, ways);
    all
}

/// Which pixels of the canvas something covers.
struct Mask {
    x: Range<usize>,
    y: Range<usize>,
    m: Vec<bool>,
}
impl Mask {
    fn has(&self, x: i32, y: i32) -> bool {
        let (w, x0, y0) = (
            self.x.len() as i32,
            self.x.start as i32,
            self.y.start as i32,
        );
        x >= x0
            && y >= y0
            && x < self.x.end as i32
            && y < self.y.end as i32
            && self.m[((y - y0) * w + x - x0) as usize]
    }
}

struct Canvas<'a> {
    p: &'a Painter,
    /// world pixel in the upper left corner
    gx: i32,
    gy: i32,
    ramp: Vec<u8>,
    lev: Vec<f32>,
    wet: Vec<u8>,
    n1: Vec<f32>,
    n2: Vec<f32>,
    n3: Vec<f32>,
    moss: Vec<f32>,
    /// distance to the edge of the walkable ground
    s: Vec<f32>,
    /// kinds of ground that touch the canvas
    near: Vec<&'a Layer>,
    /// where the land is rich and where it is calm, 0..1 (open country)
    rich: Vec<f32>,
    /// the ramp that grass has here by day
    tone_grass: u8,
    /// how trodden a pixel is, 0..1, and how far the joints have wandered there, in pixels across and down (nothing on a map that is not `worn`)
    worn: Vec<(f32, f32, f32)>,
    /// carpets lie on top of whatever floor there is: pixel, ramp, step
    cloth: Vec<(usize, u8, f32)>,
}

/// Soft noise of several octaves, mean one half; `sc` = pixels of the coarsest.
fn noise(gx: i32, gy: i32, sc: f32, seed: u32, octaves: u32) -> Vec<f32> {
    let mut o = vec![0.0f32; BW * BH];
    let (mut amp, mut all) = (1.0f32, 0.0f32);
    let soft = |t: f32| t * t * (3.0 - 2.0 * t);
    for k in 0..octaves {
        let s = sc / (1 << k) as f32;
        let (sx, sy) = (s, s / 1.5);
        // (far from zero whatever the place, so that flooring is even)
        let u0 = (gx as f32 / sx).floor() as i32;
        let cols: Vec<(usize, f32)> = (0..BW)
            .map(|i| {
                let u = (gx + i as i32) as f32 / sx;
                let c = u.floor();
                ((c as i32 - u0) as usize, soft(u - c))
            })
            .collect();
        let many = cols[BW - 1].0 + 2;
        let row = |v: i32| -> Vec<f32> {
            (0..many)
                .map(|i| hash(seed + k, u0 + i as i32, v, 77) as f32 / u32::MAX as f32)
                .collect()
        };
        let (mut at, mut a, mut b) = (i32::MIN, vec![], vec![]);
        for j in 0..BH {
            let v = (gy + j as i32) as f32 / sy;
            let c = v.floor();
            if c as i32 != at {
                at = c as i32;
                a = row(at);
                b = row(at + 1);
            }
            let fv = soft(v - c);
            for (q, (i, fu)) in o[j * BW..(j + 1) * BW].iter_mut().zip(&cols) {
                let top = a[*i] + (a[*i + 1] - a[*i]) * fu;
                let low = b[*i] + (b[*i + 1] - b[*i]) * fu;
                *q += amp * (top + (low - top) * fv);
            }
        }
        all += amp;
        amp *= 0.5;
    }
    o.iter_mut().for_each(|q| *q /= all);
    o
}

/// Rubs out specks: every pixel does as most of the k x k around it do, `times` times.
fn clean(m: &mut [bool], k: usize, times: usize) {
    let r = k / 2;
    let need = (k * k / 2) as i16;
    let mut sum = vec![0i16; BW * BH];
    let mut all = vec![0i16; BW];
    for _ in 0..times {
        // running sums: along the rows, then down the columns
        for (line, out) in m.chunks_exact(BW).zip(sum.chunks_exact_mut(BW)) {
            let mut n: i16 = line[..r].iter().map(|x| i16::from(*x)).sum();
            for i in 0..BW {
                if i + r < BW {
                    n += i16::from(line[i + r]);
                }
                if i > r {
                    n -= i16::from(line[i - r - 1]);
                }
                out[i] = n;
            }
        }
        all.fill(0);
        let add = |all: &mut [i16], j: usize, s: i16| {
            for (a, b) in all.iter_mut().zip(&sum[j * BW..(j + 1) * BW]) {
                *a += b * s;
            }
        };
        for j in 0..r {
            add(&mut all, j, 1);
        }
        for j in 0..BH {
            if j + r < BH {
                add(&mut all, j + r, 1);
            }
            if j > r {
                add(&mut all, j - r - 1, -1);
            }
            for (q, a) in m[j * BW..(j + 1) * BW].iter_mut().zip(&all) {
                *q = *a > need;
            }
        }
    }
}

/// So many pixels at most a joint strays from its line on a worn floor.
const WANDER: f32 = 11.0;
const KINDS: [&str; 6] = ["slab", "cobble", "garden", "ledger", "plank", "tile"];
const PLANK: usize = 4;
const TILE: usize = 5;

impl Painter {
    pub fn new(
        recipe: Recipe,
        walk: &[Vec<[f32; 2]>],
        rect: [f32; 4],
        moon: [f32; 3],
        ink: Inks,
    ) -> Self {
        let field = Field::new(walk, &recipe.holes, rect);
        let levels = recipe.shore.as_ref();
        Self {
            moon,
            levels: levels.map(|s| Levels::new(s, &field, rect)),
            field,
            layers: layers(&recipe),
            recipe,
            ink,
        }
    }
    /// Which square a place lies in.
    pub fn square(x: f32, z: f32) -> (i32, i32) {
        ((x / WIDE).floor() as i32, (z / DEEP).floor() as i32)
    }
    fn court(&self, x: f32, z: f32) -> Option<&Court> {
        self.recipe.courts.iter().find(|c| {
            let r = c.rect;
            r[0] - 0.6 <= x && x <= r[2] + 0.6 && r[1] - 0.6 <= z && z <= r[3] + 0.6
        })
    }
    /// `luck` 0..1: laid ground frays at its edges.
    fn style(&self, x: f32, z: f32, luck: f32) -> &str {
        if !self.layers.is_empty() {
            let top = self.layers.iter().rev().find(|l| {
                l.kind != Kind::Carpet
                    && x > l.lo[0] - 0.5
                    && z > l.lo[1] - 0.5
                    && x < l.hi[0] + 0.5
                    && z < l.hi[1] + 0.5
                    && l.off(x, z) < 0.35 - luck * luck * 1.3
            });
            return match top.map(|l| l.kind) {
                Some(Kind::Slab) => "slab",
                Some(Kind::Cobble) => "cobble",
                Some(Kind::Plank) => "plank",
                Some(Kind::Tile) => "tile",
                _ => "",
            };
        }
        let (x, z) = if self.recipe.worn.is_some() {
            // (one floor does not end at the other as if cut with a knife)
            (
                x + (luck - 0.5) * 1.1,
                z + ((luck * 7.3).fract() - 0.5) * 0.8,
            )
        } else {
            (x, z)
        };
        self.court(x, z).map_or(
            "slab",
            |c| if c.floor.is_empty() { "slab" } else { &c.floor },
        )
    }
    /// The picture of one square.
    pub fn paint(&self, sx: i32, sz: i32) -> Painted {
        if let Some(l) = &self.recipe.land {
            return self.paint_land(l, sx, sz);
        }
        if let Some((s, l)) = self.recipe.shore.as_ref().zip(self.levels.as_ref()) {
            return self.paint_shore(s, l, sx, sz);
        }
        let c = self.canvas(sx, sz);
        let lit = c.moonlight();
        let mut floor = Vec::with_capacity(W * H * 4);
        for j in M..M + H {
            for i in M..M + W {
                let k = j * BW + i;
                floor.extend(c.pixel(k));
                floor.push(lit[k]);
            }
        }
        let wild = self.recipe.wild.as_ref();
        Painted {
            floor,
            air: self.air(&c, sx, sz),
            cards: wild.map_or_else(Vec::new, |w| c.undergrowth(w, sx, sz)),
            ..Painted::default()
        }
    }
    /// A square in a hurry: the kinds of ground in flat tones, no stones, no light.
    pub fn plain(&self, sx: i32, sz: i32) -> Painted {
        const STEP: usize = 8;
        let ink = self.ink;
        let mut floor = vec![0; W * H * 4];
        for j in (0..H).step_by(STEP) {
            for i in (0..W).step_by(STEP) {
                let x = sx as f32 * WIDE + (i as f32 + 4.0) / PX;
                let z = sz as f32 * DEEP + (j as f32 + 4.0) / PZ;
                let mut on = if self.layers.is_empty() {
                    Kind::Slab
                } else {
                    Kind::Grass
                };
                for l in &self.layers {
                    let near = x > l.lo[0] && z > l.lo[1] && x < l.hi[0] && z < l.hi[1];
                    if near && l.off(x, z) < 0.0 {
                        on = l.kind;
                    }
                }
                let shore = self.recipe.shore.as_ref().zip(self.levels.as_ref());
                let land = self.recipe.land.as_ref().map(|l| l.plain(x, z));
                let by_day = land.or_else(|| shore.map(|(s, l)| l.plain(s, x, z)));
                let (ramp, l) = match on {
                    _ if by_day.is_some() => by_day.unwrap_or_default(),
                    _ if self.field.at(x, z) < -0.4 => (ink.earth, 24),
                    Kind::Grass => (ink.moss, 64),
                    Kind::Earth | Kind::Mud | Kind::Stubble | Kind::Ash => (ink.earth, 72),
                    Kind::Carpet => (ink.red, 90),
                    Kind::Plank => (ink.wood, 84),
                    Kind::Tile => (ink.leaf, 84),
                    Kind::Water => (ink.water, 51),
                    Kind::Slab | Kind::Cobble | Kind::Gravel => (ink.stone, 76),
                };
                for q in j..(j + STEP).min(H) {
                    for p in i..(i + STEP).min(W) {
                        let k = (q * W + p) * 4;
                        floor[k..k + 2].copy_from_slice(&[ramp, l]);
                        floor[k + 3] = if by_day.is_some() { 255 } else { 0 };
                    }
                }
            }
        }
        Painted {
            floor,
            air: vec![0; AW * AH * 4],
            cards: vec![],
            tide: self.levels.as_ref().map_or(vec![], |l| l.quick(sx, sz)),
        }
    }
    /// Where the light of the windows, the clouds and the bare crowns falls on a grid of spots; nothing if none of it does.
    /// Goes from light to light and looks only at the spots it can reach. `whole`: the shafts in the air have no flakes.
    fn cast(
        &self,
        (nx, nz): (usize, usize),
        x: impl Fn(usize) -> f32,
        z: impl Fn(usize) -> f32,
        whole: bool,
    ) -> Option<Vec<bool>> {
        let lean = self.moon[0] / self.moon[2];
        let (px, pz) = (1.0 / (x(1) - x(0)), 1.0 / (z(1) - z(0)));
        let (left, right, up, down) = (x(0), x(nx - 1), z(0), z(nz - 1));
        // the spots between two places, with one to spare on either side
        let span = |a: f32, b: f32, from: f32, by: f32, n: usize| {
            let f = |v: f32, more: f32| ((v - from) * by + more).clamp(0.0, n as f32) as usize;
            f(a, -1.0)..f(b, 2.0)
        };
        let mut m = Vec::new();
        for w in &self.recipe.windows {
            let far = w.w * w.n as f32 * 0.75 + 0.8;
            let side = w.h * 1.1 * lean;
            if w.z >= down
                || w.z + w.h * 1.1 <= up
                || w.x + far + side.max(0.0) <= left
                || w.x - far + side.min(0.0) >= right
            {
                continue;
            }
            if m.is_empty() {
                m = vec![false; nx * nz];
            }
            for i in 0..w.n {
                let mid = i as f32 - (w.n as f32 - 1.0) * 0.5;
                let id = |k: u32| {
                    hash(w.x.to_bits(), i as i32, w.z.to_bits() as i32, k) as f32 / u32::MAX as f32
                };
                // beginning, length, width and middle of this pane, and how it leans
                let (z0, h, wide, x0, lean) = match w.kind {
                    Gap::Window => {
                        let tall = i == w.n / 2 && w.n % 2 == 1;
                        let h = w.h * if tall { 1.1 } else { 0.92 };
                        (w.z, h, w.w, w.x + mid * w.w * 1.19, lean)
                    }
                    Gap::Cloud => {
                        let h = w.h * (0.62 + 0.38 * id(1));
                        let late = (w.h - h) * id(2);
                        let x0 = w.x + mid * w.w * 1.45 + late * lean;
                        (w.z + late, h, w.w * (0.45 + 0.55 * id(3)), x0, lean)
                    }
                    Gap::Leaves => (w.z, w.h, w.w, w.x, 0.0),
                };
                for b in span(z0, z0 + h, up, pz, nz) {
                    let z = z(b);
                    let v = (z - z0) / h;
                    if v <= 0.0 || v >= 1.0 {
                        continue;
                    }
                    let c = x0 + (z - z0) * lean;
                    for a in span(c - wide * 0.5, c + wide * 0.5, left, px, nx) {
                        let x = x(a);
                        let u = (x - c) / (wide * 0.5);
                        if u.abs() < 1.0 && !m[b * nx + a] {
                            m[b * nx + a] = match w.kind {
                                Gap::Window => Self::lancet(u, v, w.w, h),
                                Gap::Cloud => {
                                    // whole in the middle, in flakes at the rim
                                    let top = (v * 5.0).min(1.0).sqrt() * (1.0 - v.powi(4)).sqrt();
                                    let rim = 1.0 - u.abs() / top.max(0.01);
                                    let big = 0.10 + 0.52 * rim.min(0.8);
                                    rim > 0.0
                                        && if whole {
                                            rim > 0.25
                                        } else {
                                            self.flakes(x, z, big, 73 + i)
                                        }
                                }
                                Gap::Leaves => {
                                    let d = u.hypot(v * 2.0 - 1.0);
                                    d < 1.0 && self.flakes(x, z, 0.46 - 0.16 * d, 71)
                                }
                            };
                        }
                    }
                }
            }
        }
        (!m.is_empty()).then_some(m)
    }
    /// Flakes of light, two sizes over each other; `big` 0.. about 0.6 covers everything.
    fn flakes(&self, x: f32, z: f32, big: f32, seed: u32) -> bool {
        let lean = self.moon[0] / self.moon[2];
        let blot = |sx: f32, sz: f32, s: u32| {
            let (a, b) = ((x + z * lean * 0.4) / sx, z / sz);
            let (p, q) = (a.floor(), b.floor());
            let h = |k: u32| hash(s, p as i32, q as i32, k) as f32 / u32::MAX as f32;
            let (dx, dz) = (a - p - 0.3 - 0.4 * h(1), b - q - 0.3 - 0.4 * h(2));
            h(4) > 0.28 && dx.hypot(dz) < big - 0.24 + 0.30 * h(3)
        };
        blot(1.45, 0.86, seed) || blot(0.90, 0.56, seed + 100)
    }
    /// A light of a church window: `u` -1..1 across, `v` 0..1 from its foot to its point.
    fn lancet(u: f32, v: f32, wide: f32, h: f32) -> bool {
        const SPRING: f32 = 0.58;
        let a = u.abs();
        let top = if v < SPRING {
            1.0
        } else {
            (1.0 - ((v - SPRING) / (1.0 - SPRING)).powf(1.55))
                .max(0.0)
                .sqrt()
        };
        if a >= top {
            return false;
        }
        // the stonework of the window: a mullion that forks, a ring, iron bars
        let mullion = a < 0.11 / wide && v < 0.60;
        let ring = (u.hypot((v - 0.70) / (0.5 * wide / h)) - 0.42).abs() < 0.07;
        let bars = ((v * 5.5).fract() - 0.5).abs() > 0.465 && v < 0.58;
        let fork = ((v - 0.45) / 0.16).clamp(0.0, 1.0) * 0.5;
        let fork = (a - fork).abs() < 0.05 && v > 0.48 && v < 0.62;
        !(mullion || ring || bars || fork)
    }
    /// Light and fog in the air, summed along the line of sight.
    fn air(&self, c: &Canvas, sx: i32, sz: i32) -> Vec<u8> {
        const STEP: f32 = 0.16;
        const STEPS: usize = 16;
        let m = self.moon;
        // how far the spot on the floor moves for each metre higher in the air
        let (dx, dz) = (-m[0] / m[1], 0.768_375 * 1.2 / 0.64 - m[2] / m[1]);
        let (px, pz) = (PX / COARSE as f32, PZ / COARSE as f32);
        let far = 2.4 + STEP * STEPS as f32;
        let (ex, ez) = (
            (far * dx.abs() * px) as usize + 2,
            (far * dz * pz) as usize + 2,
        );
        let (x0, z0) = (sx as f32 * WIDE, sz as f32 * DEEP);
        let (gw, gh) = (AW + 2 * ex, AH + ez);
        let lit = self.cast(
            (gw, gh),
            |a| x0 + (a as f32 - ex as f32 + 0.5) / px,
            |b| z0 + (b as f32 + 0.5) / pz,
            true,
        );
        // three heights; each step up the line of sight is the same grid, shifted
        let mut sum = [0; 3].map(|_| vec![0.0f32; AW * AH]);
        if let Some(lit) = &lit {
            // out of doors it is only a gap in the clouds, not a window
            let strong = if self.layers.is_empty() { 1.0 } else { 0.55 };
            for (low, sum) in [0.0f32, 1.2, 2.4].iter().zip(&mut sum) {
                for n in 1..=STEPS {
                    let y = low + n as f32 * STEP;
                    let a = (ex as f32 + y * dx * px).round() as usize;
                    let b = (y * dz * pz).round() as usize;
                    let w = ((5.2 - y) / 4.6).clamp(0.0, 1.0);
                    let w = w * w * (3.0 - 2.0 * w) * strong;
                    for (j, row) in sum.chunks_exact_mut(AW).enumerate() {
                        let from = (j + b).min(gh - 1) * gw + a;
                        for (q, l) in row.iter_mut().zip(&lit[from..from + AW]) {
                            *q += if *l { w } else { 0.0 };
                        }
                    }
                }
            }
        }
        let f = self.recipe.fog;
        let mut out = Vec::with_capacity(AW * AH * 4);
        for j in 0..AH {
            for i in 0..AW {
                for sum in &sum {
                    out.push((sum[j * AW + i] / STEPS as f32 * 255.0) as u8);
                }
                let s = c.s[(M + j * COARSE + 2) * BW + M + i * COARSE + 2];
                let u = ((f.inner - s) / (f.inner - f.outer)).clamp(0.0, 1.0);
                let u = u * u * (3.0 - 2.0 * u) * f.amount;
                out.push((u.clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
        out
    }
    /// Nothing on it yet, but the noises and the edge of the ground are known.
    fn blank(&self, sx: i32, sz: i32) -> Canvas<'_> {
        let (gx, gy) = (sx * W as i32 - M as i32, sz * H as i32 - M as i32);
        let seed = self.recipe.seed;
        let mut c = Canvas {
            p: self,
            gx,
            gy,
            ramp: vec![self.ink.earth; BW * BH],
            lev: vec![0.6; BW * BH],
            wet: vec![0; BW * BH],
            n1: noise(gx, gy, 80.0, seed ^ 0x1100, 3),
            n2: noise(gx, gy, 26.0, seed ^ 0x2200, 2),
            n3: noise(gx, gy, 11.0, seed ^ 0x3300, 2),
            moss: noise(gx, gy, 46.0, seed ^ 0x9900, 2),
            s: Vec::with_capacity(BW * BH),
            near: vec![],
            rich: vec![],
            tone_grass: 0,
            worn: vec![],
            cloth: vec![],
        };
        for j in 0..BH {
            for i in 0..BW {
                c.s.push(self.field.smooth(c.x(i), c.z(j)));
            }
        }
        if let Some(w) = &self.recipe.worn {
            let drift = noise(gx, gy, 130.0, seed ^ 0xA100, 2);
            let sway = noise(gx, gy, 170.0, seed ^ 0xB200, 2);
            let w = w.near([c.x(0), c.z(0)], [c.x(BW - 1), c.z(BH - 1)]);
            c.worn = (0..BW * BH)
                .map(|k| {
                    let much = w.at(c.x(k % BW), c.z(k / BW));
                    // (its edge frays)
                    let fray = (c.n2[k] - 0.5) * 0.5 + (c.n1[k] - 0.5) * 0.5;
                    let much = ((much + fray) * 2.0).clamp(0.0, 1.0) * f32::from(much > 0.0);
                    (
                        much,
                        (sway[k] - 0.5) * 2.0 * WANDER,
                        (drift[k] - 0.5) * 2.0 * WANDER * 0.64,
                    )
                })
                .collect();
        }
        c
    }
    fn canvas(&self, sx: i32, sz: i32) -> Canvas<'_> {
        let (gx, gy) = (sx * W as i32 - M as i32, sz * H as i32 - M as i32);
        let seed = self.recipe.seed;
        let mut c = self.blank(sx, sz);
        c.beyond();
        if !self.layers.is_empty() {
            let (x0, z0, x1, z1) = (c.x(0), c.z(0), c.x(BW - 1), c.z(BH - 1));
            let touch = |l: &&Layer| {
                l.lo[0] - 1.5 < x1 && l.lo[1] - 1.5 < z1 && l.hi[0] + 1.5 > x0 && l.hi[1] + 1.5 > z0
            };
            c.near = self.layers.iter().filter(touch).collect();
            c.rich = noise(gx, gy, 640.0, seed ^ 0x7700, 2);
            c.country();
        }
        for k in 0..KINDS.len() {
            c.stones(k);
        }
        c.carpets();
        for (i, l) in self.recipe.features.ledgers.iter().enumerate() {
            let (w, h) = if l.len() > 3 {
                (l[2], l[3])
            } else {
                (1.05, 1.9)
            };
            c.ledger(l[0], l[1], w, h, 900 + i as u32);
        }
        for r in &self.recipe.features.roses {
            c.rose(r[0], r[1], r[2]);
        }
        for r in &self.recipe.features.plates {
            c.plate(r[0], r[1], r[2]);
        }
        if !self.recipe.indoors {
            c.growth();
            c.mounds();
            c.tufts(sx, sz);
        }
        if !self.layers.is_empty() && !self.recipe.indoors {
            c.wild(sx, sz);
        }
        c.puddles(sx, sz);
        c
    }
}

impl Canvas<'_> {
    /// Where the moon reaches the floor, with worn edges.
    /// 255 in the light, 100 in the half light round it (only out of doors: a window draws a hard edge).
    fn moonlight(&self) -> Vec<u8> {
        let mut m = self
            .p
            .cast((BW, BH), |i| self.x(i), |j| self.z(j), false)
            .unwrap_or_else(|| vec![false; BW * BH]);
        for (m, n) in m.iter_mut().zip(&self.n3) {
            *m &= *n <= 0.80;
        }
        let open = self.p.recipe.open;
        if open > 0.0 {
            let clouds = noise(self.gx, self.gy, 700.0, self.p.recipe.seed ^ 0x4400, 3);
            let from = 0.5 + (0.5 - open) * 0.42;
            for (m, (c, n)) in m.iter_mut().zip(clouds.iter().zip(&self.n3)) {
                *m |= c + (n - 0.5) * 0.035 > from;
            }
        }
        if m.iter().any(|x| *x) {
            clean(&mut m, 3, 1);
        }
        const HALF: usize = 3;
        let mut out: Vec<u8> = m.iter().map(|l| if *l { 255 } else { 0 }).collect();
        if !self.p.layers.is_empty() && m.iter().any(|x| *x) {
            for j in HALF..BH - HALF {
                for i in HALF..BW - HALF {
                    let k = j * BW + i;
                    let near = || {
                        let at = |d: usize| m[k - d] || m[k + d] || m[k - d * BW] || m[k + d * BW];
                        at(1) || at(2) || m[k - HALF] || m[k + HALF]
                    };
                    if !m[k] && near() {
                        out[k] = 100;
                    }
                }
            }
        }
        out
    }
    fn pixel(&self, k: usize) -> [u8; 3] {
        let l = (self.lev[k].clamp(0.0, 6.9) * 32.0) as u8;
        [self.ramp[k], l, self.wet[k]]
    }
    fn x(&self, i: usize) -> f32 {
        ((self.gx + i as i32) as f32 + 0.5) / PX
    }
    fn z(&self, j: usize) -> f32 {
        ((self.gy + j as i32) as f32 + 0.5) / PZ
    }
    /// Pixel of the canvas, also outside of it.
    fn i(&self, x: f32) -> i32 {
        (x * PX).floor() as i32 - self.gx
    }
    fn j(&self, z: f32) -> i32 {
        (z * PZ).floor() as i32 - self.gy
    }
    /// The part of a rectangle that lies on the canvas.
    fn part(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Option<(Range<usize>, Range<usize>)> {
        let cut = |a: i32, b: i32, n: usize| {
            let r = a.clamp(0, n as i32) as usize..(b + 1).clamp(0, n as i32) as usize;
            (!r.is_empty()).then_some(r)
        };
        Some((
            cut(self.i(x0), self.i(x1), BW)?,
            cut(self.j(z0), self.j(z1), BH)?,
        ))
    }
    fn mask(
        &self,
        r: (Range<usize>, Range<usize>),
        mut f: impl FnMut(usize, usize) -> bool,
    ) -> Mask {
        let mut m = Vec::with_capacity(r.0.len() * r.1.len());
        for j in r.1.clone() {
            for i in r.0.clone() {
                m.push(f(i, j));
            }
        }
        Mask { x: r.0, y: r.1, m }
    }

    /// Ground beyond the walls: earth and rough grass that sink into the dark.
    fn beyond(&mut self) {
        if self.p.recipe.shut {
            return self.attic();
        }
        let mut g: Vec<bool> = (0..BW * BH)
            .map(|k| self.n1[k] * 0.6 + self.n2[k] * 0.4 > 0.5)
            .collect();
        clean(&mut g, 3, 2);
        for k in 0..BW * BH {
            self.lev[k] += self.n3[k] * 1.2;
            if g[k] {
                self.ramp[k] = self.p.ink.moss;
                let under = k >= BW && g[k - BW];
                self.lev[k] = if under { 1.0 } else { 2.2 } + (self.n3[k] - 0.5) * 1.2;
            }
            self.lev[k] -= ((-self.s[k] - 2.5) / 3.5).clamp(0.0, 1.0) * 2.0;
        }
    }

    /// Behind the walls of a house: joists in the dark, soon lost in it.
    fn attic(&mut self) {
        for j in 0..BH {
            let y = self.gy + j as i32;
            for i in 0..BW {
                let k = j * BW + i;
                // (none quite level, and some are missing)
                let sway = (self.n1[k] - 0.5) * 16.0;
                let row = (y as f32 + sway).rem_euclid(34.0);
                let near = 1.0 - ((-self.s[k] - 0.3) / 3.2).clamp(0.0, 1.0);
                let there = self.n1[k] * 0.5 + self.n2[k] * 0.5 > 0.42;
                self.ramp[k] = self.p.ink.wood;
                self.lev[k] = match row {
                    r if r < 1.5 && there => 2.3 + 1.6 * near,
                    r if r < 6.0 && there => 1.7 + 1.5 * near,
                    _ => 0.7 + 0.4 * near,
                } * near.max(0.45);
            }
        }
    }

    /// Open country: meadow, trodden earth, gravel, mud.
    fn country(&mut self) {
        // distances on a coarse grid that is the same for every square: they are straight in between
        const STEP: usize = 8;
        let (nw, nh) = (BW / STEP + 3, BH / STEP + 3);
        let start = |g: i32| g.rem_euclid(STEP as i32) as usize;
        let (sx, sy) = (start(self.gx), start(self.gy));
        let off: Vec<Vec<f32>> = self
            .near
            .iter()
            .map(|l| {
                (0..nw * nh)
                    .map(|k| {
                        let i = self.gx + ((k % nw) * STEP) as i32 - sx as i32;
                        let j = self.gy + ((k / nw) * STEP) as i32 - sy as i32;
                        l.off((i as f32 + 0.5) / PX, (j as f32 + 0.5) / PZ)
                    })
                    .collect()
            })
            .collect();
        let ink = self.p.ink;
        let pale = self.p.recipe.pale;
        let seed = self.p.recipe.seed;
        let mut lush: Vec<bool> = (0..BW * BH)
            .map(|k| self.n2[k] + 0.35 * self.n3[k] + (self.rich[k] - 0.5) * 0.9 > 0.70)
            .collect();
        clean(&mut lush, 3, 2);
        for j in 0..BH {
            for i in 0..BW {
                let k = j * BW + i;
                if self.s[k] < -0.35 + (self.n3[k] - 0.5) * 0.5 {
                    continue;
                }
                let (a, b) = ((i + sx) / STEP, (j + sy) / STEP);
                let (fu, fv) = (
                    ((i + sx) % STEP) as f32 / STEP as f32,
                    ((j + sy) % STEP) as f32 / STEP as f32,
                );
                let ragged = (self.n2[k] - 0.5) * 1.1 + (self.n3[k] - 0.5) * 0.4;
                let mut on = (Kind::Grass, -9.0f32);
                let mut d_true = -9.0f32;
                // metres to the nearest trodden way, and to the middle of the one we are on
                let (mut way, mut middle) = (9.0f32, None);
                for (l, o) in self.near.iter().zip(&off) {
                    let p = b * nw + a;
                    let top = o[p] + (o[p + 1] - o[p]) * fu;
                    let low = o[p + nw] + (o[p + nw + 1] - o[p + nw]) * fu;
                    let straight = top + (low - top) * fv;
                    let woven = l.kind == Kind::Carpet;
                    let d = if woven { straight } else { straight + ragged };
                    // (a round place is a point with a thickness, not a way)
                    let thick = l.thick.filter(|_| l.line.len() > 1);
                    if thick.is_some() && l.kind == Kind::Earth {
                        way = way.min(d);
                    }
                    if d < 0.0 {
                        on = (l.kind, d);
                        middle = thick.map(|t| straight + t * 0.5);
                        d_true = straight;
                    }
                }
                let (gx, gy) = (self.gx + i as i32, self.gy + j as i32);
                let grain = |w: i32, h: i32, s: u32| {
                    hash(seed, gx.div_euclid(w), gy.div_euclid(h), s) as f32 / u32::MAX as f32
                };
                let (ramp, l, wet) = match on {
                    (Kind::Grass, _) => self.meadow(k, (gx, gy), way, &lush, &grain),
                    (Kind::Gravel, d) => {
                        // pebbles, each a little out of its place
                        let cy = gy.div_euclid(4);
                        let gx = gx + (hash(seed, cy, 0, 37) % 97) as i32;
                        let cx = gx.div_euclid(6);
                        let h = |q: u32| hash(seed, cx, cy, q) as f32 / u32::MAX as f32;
                        let dx = gx.rem_euclid(6) as f32 - 0.8 - 3.6 * h(33);
                        let dy = gy.rem_euclid(4) as f32 - 0.6 - 2.0 * h(34);
                        let big = 0.5 + 2.3 * h(35) - if d > -0.3 { 0.8 } else { 0.0 };
                        if dx.hypot(dy * 1.5) < big {
                            let lit = if dy < -0.4 { 0.9 } else { 0.0 };
                            (ink.stone, 2.1 + 1.2 * h(36) + lit + pale, 0)
                        } else {
                            let deep = if self.n2[k] > 0.5 { 2.5 } else { 2.0 };
                            (ink.earth, deep + pale * 0.6, 0)
                        }
                    }
                    (Kind::Water, _) => (ink.water, 1.6, 255),
                    (Kind::Carpet, _) if !self.worn.is_empty() => {
                        // three hundred years of feet: brown where it was red, the boards to be seen where everybody went, its border in tatters
                        let way = self.trodden(k);
                        let weft = [0.0, 0.5, 0.15][gy.rem_euclid(3) as usize];
                        let holes = self.n2[k] * 0.6 + self.n3[k] * 0.4 + grain(5, 1, 53) * 0.10;
                        let edge = d_true + (self.n1[k] - 0.5) * 0.7;
                        let rim = edge + (self.n3[k] - 0.5) * 0.30;
                        let gone = holes > 0.72 - 0.20 * way || rim > 0.0;
                        let border = (-0.34..-0.22).contains(&edge)
                            && self.n2[k] * 0.5 + self.n3[k] * 0.5 > 0.50;
                        let (ramp, l) = match border {
                            true => (ink.gold, 0.9 + weft),
                            false => {
                                let blot = (self.n1[k] - 0.5) * 2.2;
                                (ink.leaf, 2.3 + weft + blot + 0.7 * way)
                            }
                        };
                        if !gone {
                            self.cloth.push((k, ramp, l));
                        }
                        (ramp, l, 0)
                    }
                    (Kind::Carpet, _) => {
                        // (its edge is straight whatever the ground does)
                        let e = d_true;
                        let worn = middle.map_or(0.0, |m| (0.55 - (m + 0.05).abs()).max(0.0));
                        let weave = if (gx + gy).rem_euclid(2) == 0 {
                            0.0
                        } else {
                            -0.35
                        };
                        let hole = self.n2[k] * 0.5 + self.n3[k] * 0.5 > 0.735;
                        let (ramp, l) = if hole {
                            (ink.earth, 0.8)
                        } else if e > -0.07 {
                            (ink.gold, if gx.rem_euclid(3) == 0 { 0.6 } else { 2.4 })
                        } else if (-0.26..-0.20).contains(&e) || (-0.36..-0.33).contains(&e) {
                            (ink.gold, 2.6 + weave)
                        } else {
                            let figure = ((gx + gy).rem_euclid(26) < 2
                                || (gx - gy).rem_euclid(26) < 2)
                                && e < -0.42;
                            let l = 3.2 + weave + worn * 2.6 + (self.n2[k] - 0.5) * 1.6;
                            (ink.red, if figure { l + 1.0 } else { l })
                        };
                        if !hole {
                            self.cloth.push((k, ramp, l));
                        }
                        (ramp, l, 0)
                    }
                    (Kind::Ash, d) => {
                        let g = grain(4, 3, 49);
                        let l = 1.2 + self.n2[k] * 2.2 + self.n3[k] * 1.4;
                        if g < 0.012 && d < -0.2 {
                            (ink.pale, 1.4 + g * 60.0, 0)
                        } else if g > 0.985 {
                            (ink.leaf, 0.8, 0)
                        } else {
                            (ink.earth, l, 0)
                        }
                    }
                    (Kind::Stubble, d) => {
                        // cut corn. The rows follow the lie of the land, none is as far from the next as the last one was.
                        let sway = ((self.n1[k] - 0.5) * 46.0 + gx as f32 * 0.035).floor() as i32;
                        let y = gy + sway;
                        let block = y.div_euclid(29);
                        let (mut up, mut row, mut wide) = (y.rem_euclid(29), block * 3, 9);
                        for h in [8, 11, 10] {
                            wide = h;
                            if up < h {
                                break;
                            }
                            up -= h;
                            row += 1;
                        }
                        let land = 3.2 + (self.n1[k] - 0.5) * 2.6 + (self.n3[k] - 0.5) * 1.3;
                        // a hollow where the water stands, and the tracks of the last cart straight across
                        let wet = self.n1[k] * 0.7 + self.n2[k] * 0.3;
                        let cart = (gx as f32 * 0.46 - gy as f32 + (self.n1[k] - 0.5) * 60.0)
                            .rem_euclid(330.0);
                        let track = cart < 5.0 || (24.0..29.0).contains(&cart);
                        let stalk = hash(seed, (gx + row * 5).div_euclid(4), row, 45) as f32
                            / u32::MAX as f32;
                        // where it stood thin, where it was trodden, where it stands well
                        let thick = (self.n2[k] * 1.3 + self.n3[k] * 0.5 - 0.42).clamp(0.0, 0.92);
                        let tall = 2 + (stalk * 17.0) as i32 % 4;
                        let col = (gx + row * 5).rem_euclid(4);
                        if wet < 0.40 {
                            let deep = wet < 0.36;
                            (ink.earth, if deep { 1.6 } else { land - 0.9 }, 128)
                        } else if track {
                            let edge = (4.0..5.0).contains(&cart) || cart > 28.0;
                            (ink.earth, if edge { land + 1.2 } else { land - 1.5 }, 0)
                        } else if d < -0.25 && stalk < thick && col < 2 && up < tall {
                            let tip = if up == 0 { 1.4 } else { 0.0 };
                            (ink.pale, 2.3 + tip - f32::from(col == 1) * 0.9, 0)
                        } else if up == wide - 1 || up == wide - 2 {
                            // the ridge between two rows
                            (ink.earth, land + 0.7, 0)
                        } else if grain(6, 2, 46) < 0.07 {
                            (ink.pale, 2.0, 0)
                        } else if self.rich[k] + self.n3[k] * 0.3 > 0.74 {
                            self.meadow(k, (gx, gy), way, &lush, &grain)
                        } else {
                            (ink.earth, land, 0)
                        }
                    }
                    (Kind::Mud, d) => {
                        let l = 3.75 + (self.n3[k] - 0.5) * 2.6 + (self.n2[k] - 0.5) * 2.2;
                        (ink.earth, if d > -0.2 { l + 1.0 } else { l.max(3.05) }, 128)
                    }
                    // trodden: pale and bare in the middle, darker towards the grass; under laid stones it is dark
                    (kind, d) => {
                        let laid =
                            matches!(kind, Kind::Slab | Kind::Cobble | Kind::Plank | Kind::Tile);
                        let mid = (-d / 0.9).clamp(0.0, 1.0);
                        let blot = if self.n2[k] > 0.55 { 0.5 } else { 0.0 };
                        let mut overgrown = false;
                        let mut l = if laid {
                            1.0
                        } else {
                            2.5 + 1.2 * mid + blot + (self.n3[k] - 0.5) * 0.9
                        };
                        // an open place, not a way: hollows and backs in soft steps, clods, grass that comes in from the rim
                        if !laid && middle.is_none() {
                            let land = self.n1[k] * 0.55 + self.n2[k] * 0.30 + self.n3[k] * 0.22;
                            l = 3.05 + ((land - 0.36) * 7.0).clamp(0.0, 2.8);
                            let g = grain(5, 3, 48);
                            if g < 0.07 {
                                l += if gy.rem_euclid(3) == 0 { 1.5 } else { -0.8 };
                            }
                            // (grass in large quiet pieces that grow together towards the rim; bare only where feet go)
                            let green = self.n1[k] * 0.62 + self.n2[k] * 0.20 + self.rich[k] * 0.35;
                            if green + 0.16 - (-d * 0.030).min(0.17) > 0.545 {
                                overgrown = true;
                            }
                        }
                        // wheels have gone here for a hundred years
                        if let Some(m) = middle.filter(|_| !laid && self.n1[k] > 0.40) {
                            let rut = (m - 0.46 + (self.n3[k] - 0.5) * 0.14).abs();
                            if rut < 0.085 {
                                l = l.min(2.2);
                            } else if rut < 0.15 {
                                l += 0.7;
                            }
                        }
                        let g = grain(6, 4, 32);
                        if !laid && g < 0.055 {
                            let up = gy.rem_euclid(4) < 2;
                            if (1..5).contains(&gx.rem_euclid(6)) && gy.rem_euclid(4) < 3 {
                                l = if up { 4.2 } else { 1.0 };
                            }
                        }
                        if overgrown {
                            self.meadow(k, (gx, gy), way, &lush, &grain)
                        } else {
                            (ink.earth, l, 0)
                        }
                    }
                };
                self.ramp[k] = ramp;
                self.lev[k] = l;
                self.wet[k] = wet;
            }
        }
    }

    /// Grass: soft steps between the tones, small strokes in each of them, long where nobody walks, wet where it lies low.
    fn meadow(
        &self,
        k: usize,
        (gx, gy): (i32, i32),
        way: f32,
        lush: &[bool],
        grain: &impl Fn(i32, i32, u32) -> f32,
    ) -> (u8, f32, u8) {
        let ink = self.p.ink;
        // the lie of the land in four or five steps, their borders broken by the finer noise
        let land = self.n1[k] * 0.62 + self.n2[k] * 0.26 + self.n3[k] * 0.24;
        let mut l = 1.35 + ((land - 0.30) * 6.2).clamp(0.0, 3.0);
        let mut ramp = ink.moss;
        // long grass away from the ways: blades in small shocks, light at their tips
        if self.rich[k] > 0.47 && way > 1.1 + self.n2[k] * 1.6 {
            let shock = gx.div_euclid(5);
            let off = (hash(77, shock, 0, 1) % 11) as i32;
            let tall = 7 + (hash(77, shock, (gy + off).div_euclid(9), 2) % 3) as i32;
            let up = (gy + off).rem_euclid(9);
            let bent = (gx + up / 3).rem_euclid(5);
            l += match (bent, up) {
                (2, u) if u < 3 => 1.7,
                (1 | 3, u) if (1..5).contains(&u) => 1.0,
                (_, u) if u >= tall => -0.9,
                _ => 0.0,
            };
            if self.n3[k] > 0.60 && bent == 2 {
                ramp = ink.dry;
            }
        } else {
            // short grass: a stroke here and there, clover in the lush places
            let g = grain(4, 3, 40);
            if g < 0.11 && gx.rem_euclid(4) == 1 && gy.rem_euclid(3) < 2 {
                l += 1.1;
            } else if g > 0.92 && gx.rem_euclid(4) < 2 && gy.rem_euclid(3) == 1 {
                l -= 1.0;
            }
            if lush[k] {
                l += if k < BW || lush[k - BW] { 0.4 } else { 1.2 };
            }
        }
        // near a way the grass is worn and dry
        if way < 0.7 && grain(3, 2, 41) < 0.30 {
            return (ink.earth, 2.2, 0);
        }
        if way < 1.3 && grain(5, 3, 42) < 0.22 {
            ramp = ink.dry;
        }
        if self.n1[k] < 0.335 {
            return (ramp, l - 0.5, 0);
        }
        (ramp, l, 0)
    }

    /// How far a joint has wandered here, in pixels, and how trodden it is (0 on every floor that is not worn).
    fn strays(&self, k: usize) -> (f32, f32) {
        self.worn.get(k).map_or((0.0, 0.0), |w| (w.1, w.2))
    }
    fn trodden(&self, k: usize) -> f32 {
        self.worn.get(k).map_or(0.0, |w| w.0)
    }
    /// A stone with worn corners.
    fn block(&self, a: [f32; 4], round: f32, ragged: f32) -> Option<Mask> {
        let more = if self.worn.is_empty() { 0.0 } else { WANDER };
        let (mx, mz) = (more / PX, more * 0.64 / PZ);
        let r = self.part(a[0] - mx, a[1] - mz, a[2] + mx, a[3] + mz)?;
        let to = |x: f32, z: f32| (x * PX - self.gx as f32, z * PZ - self.gy as f32);
        let ((x0, y0), (x1, y1)) = (to(a[0], a[1]), to(a[2], a[3]));
        let (mx, my) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let c = round * PX;
        Some(self.mask(r, |i, j| {
            let (dx, dy) = self.strays(j * BW + i);
            let qx = (i as f32 + 0.5 + dx - mx).abs() - (x1 - x0) * 0.5 + c;
            let qy = (j as f32 + 0.5 + dy - my).abs() - (y1 - y0) * 0.5 + c * 0.64;
            qx.max(0.0).hypot(qy.max(0.0) / 0.64) <= c + (self.n3[j * BW + i] - 0.5) * ragged * PX
        }))
    }
    fn lay(&mut self, m: &Mask, l0: f32, seed: u32, moss: f32, rim: f32) {
        let ink = self.p.ink;
        let has = |x: usize, y: usize, dx: i32, dy: i32| m.has(x as i32 + dx, y as i32 + dy);
        // blotches of its own: a coarse grid for each stone
        let blot = |i: usize, j: usize| {
            let (u, v) = (
                (self.gx + i as i32) as f32 / 9.0,
                (self.gy + j as i32) as f32 / 4.5,
            );
            let (a, b) = (u.floor(), v.floor());
            let h =
                |p: i32, q: i32| hash(seed, a as i32 + p, b as i32 + q, 5) as f32 / u32::MAX as f32;
            let s = |t: f32| t * t * (3.0 - 2.0 * t);
            let (fu, fv) = (s(u - a), s(v - b));
            let top = h(0, 0) + (h(1, 0) - h(0, 0)) * fu;
            let low = h(0, 1) + (h(1, 1) - h(0, 1)) * fu;
            top + (low - top) * fv
        };
        let mut was = vec![false; m.x.len()];
        for j in m.y.clone() {
            for i in m.x.clone() {
                let col = i - m.x.start;
                if !m.has(i as i32, j as i32) {
                    was[col] = false;
                    continue;
                }
                let k = j * BW + i;
                let way = self.trodden(k);
                let l0 = if way > 0.0 { trod(l0, way, 4.1) } else { l0 };
                let (moss, rim) = (moss * (1.0 - way), rim * (1.0 - 0.45 * way));
                let mut l = l0;
                let g = blot(i, j);
                if g > 0.74 {
                    l += 0.8 * (1.0 - 0.6 * way);
                } else if g < 0.26 {
                    l -= 0.8 * (1.0 - 0.6 * way);
                }
                if !(has(i, j, 0, -1) && has(i, j, -1, 0)) {
                    l = l0 + 1.35 * rim;
                }
                if !(has(i, j, 0, 1) && has(i, j, 1, 0)) {
                    l = l0 - 1.2 * rim;
                }
                self.ramp[k] = ink.stone;
                self.wet[k] = 128;
                if moss > 0.0 {
                    let edge = !(has(i, j, 3, 0)
                        && has(i, j, -3, 0)
                        && has(i, j, 0, 3)
                        && has(i, j, 0, -3));
                    if self.moss[k] + if edge { 0.15 } else { 0.0 } > 0.78 - moss * 0.3 {
                        l = if was[col] { l0 } else { l0 + 0.9 };
                        self.ramp[k] = ink.moss;
                        self.wet[k] = 0;
                        was[col] = true;
                    } else {
                        was[col] = false;
                    }
                }
                self.lev[k] = l;
            }
        }
    }
    /// A board: long grain, a knot, two nails at each end, dry.
    fn board(&mut self, m: &Mask, l0: f32, seed: u32, [x, w]: [f32; 2]) {
        let mut r = Dice(seed | 1);
        let (knot, high) = (x + w * r.range(0.2, 0.8), r.range(0.25, 0.75));
        let knotty = r.unit() < 0.45;
        // (on a worn floor the mask is taller than the board, which lies aslant in it)
        let first = if self.worn.is_empty() {
            0.0
        } else {
            (WANDER * 0.64).floor()
        };
        let tall = (m.y.end - m.y.start).max(1) as f32 - 2.0 * first;
        for j in m.y.clone() {
            for i in m.x.clone() {
                if !m.has(i as i32, j as i32) {
                    continue;
                }
                let k = j * BW + i;
                let at = self.x(i);
                let row = (j - m.y.start) as f32 + self.strays(k).1.round() - first;
                let way = self.trodden(k);
                let l0 = if way > 0.0 { trod(l0, way, 3.5) } else { l0 };
                // each line of grain goes on for a hand or two and bends round the knot
                let (dx, dy) = ((at - knot) * 9.0, row - tall * high);
                let bend = if knotty {
                    1.6 * (-dx * dx * 0.25).exp() * dy.signum()
                } else {
                    0.0
                };
                let line = (row + bend).floor() as i32;
                let piece = (at * 2.6 + line as f32 * 0.37).floor() as i32;
                let g = hash(seed, line, piece, 9) as f32 / u32::MAX as f32;
                let mut l = l0
                    + (1.0 - 0.5 * way)
                        * if g > 0.80 {
                            0.7
                        } else if g < 0.24 {
                            -0.7
                        } else {
                            0.0
                        };
                if knotty && dx.hypot(dy * 0.8) < 1.3 {
                    l = l0 - 1.3;
                }
                let above = m.has(i as i32, j as i32 - 1);
                let below = m.has(i as i32, j as i32 + 1);
                if !above {
                    l += 0.8;
                } else if !below {
                    l -= 0.9;
                }
                let end = (at - x).min(x + w - at);
                if (0.05..0.09).contains(&end) && (row == 2.0 || row == tall - 3.0) {
                    l = 0.8;
                }
                self.ramp[k] = self.p.ink.wood;
                self.wet[k] = 0;
                self.lev[k] = l;
            }
        }
    }
    /// What has sunk in lies in the shade of its neighbours: dark along its upper edge, `n` pixels deep, and its lower edge catches the light.
    fn sink(&mut self, m: &Mask, n: i32) {
        for j in m.y.clone() {
            for i in m.x.clone() {
                let (x, y) = (i as i32, j as i32);
                if !m.has(x, y) {
                    continue;
                }
                let k = j * BW + i;
                let under = (1..=n).find(|d| !m.has(x, y - d) || !m.has(x - d, y));
                self.lev[k] = match under {
                    Some(d) => self.lev[k].min(0.3 + 0.35 * d as f32),
                    None if !m.has(x, y + 1) => self.lev[k] + 1.3,
                    None => self.lev[k] - 0.5,
                };
            }
        }
    }
    /// A board that has split along its grain and lost a piece: one looks down between the joists.
    fn split(&mut self, m: &Mask, seed: u32, at: f32) {
        let mut r = Dice::new(seed, 5, 5, 92);
        let half = r.range(0.10, 0.38);
        let thick = r.range(1.0, 3.6);
        for j in m.y.clone() {
            for i in m.x.clone() {
                let k = j * BW + i;
                let u = (self.x(i) - at) / half;
                let y = j as f32 - (m.y.start + m.y.end) as f32 * 0.5 + self.strays(k).1;
                // (wide in the middle, splinters towards both ends)
                let wide = thick * (1.0 - u.abs()) + 2.5 * (self.n3[k] - 0.5);
                if u.abs() < 1.0 && y.abs() < wide && m.has(i as i32, j as i32) {
                    self.lev[k] = 0.1;
                } else if u.abs() < 1.0 && y > 0.0 && y < wide + 1.2 && m.has(i as i32, j as i32) {
                    self.lev[k] = (self.lev[k] + 1.1).min(5.0);
                }
            }
        }
    }
    /// A crack runs down from (x, y) in a stone, `n` pixels at most.
    fn crack(&mut self, m: &Mask, mut x: i32, mut y: i32, lean: f32, n: i32, seed: u32) {
        let mut r = Dice::new(seed, 3, 1, 8);
        for _ in 0..n {
            let (dx, turn, side) = (r.unit(), r.unit(), r.unit());
            let on = m.has(x, y);
            let known = x >= 0 && y >= 0 && x < BW as i32 && y < BH as i32;
            if known && !on {
                break;
            }
            if on {
                let k = y as usize * BW + x as usize;
                self.lev[k] = 0.2;
                if m.has(x + 1, y) {
                    self.lev[k + 1] = (self.lev[k + 1] + 0.9).min(5.0);
                }
            }
            y += 1;
            if dx < lean.abs() {
                x += lean.signum() as i32;
            }
            if turn < 0.35 {
                x += (side * 3.0) as i32 - 1;
            }
        }
    }
    /// The carpets back on top of the floor, with a shadow at the edges that lie above it.
    fn carpets(&mut self) {
        let mut on = vec![false; BW * BH];
        for (k, ..) in &self.cloth {
            on[*k] = true;
        }
        for (k, ramp, l) in std::mem::take(&mut self.cloth) {
            self.ramp[k] = ramp;
            self.lev[k] = l;
            self.wet[k] = 0;
            for q in [k + BW, k + 1] {
                if q < on.len() && !on[q] {
                    on[q] = true;
                    self.lev[q] -= 1.4;
                }
            }
        }
    }
    /// All stones of one kind that touch the canvas.
    fn stones(&mut self, kind: usize) {
        let small = kind == 1;
        let seed = self.p.recipe.seed.wrapping_add(kind as u32 * 7919);
        let (z0, z1) = (self.z(0), self.z(BH - 1));
        let (x0, x1) = (self.x(0), self.x(BW - 1));
        // no court of this kind near: nothing to do (slabs lie wherever nobody says otherwise)
        let near = |c: &Court| {
            let r = c.rect;
            c.floor == KINDS[kind]
                && r[0] - 4.0 < x1
                && r[2] + 4.0 > x0
                && r[1] - 4.0 < z1
                && r[3] + 4.0 > z0
        };
        if self.p.layers.is_empty() {
            if kind > 0 && !self.p.recipe.courts.iter().any(near) {
                return;
            }
        } else if !self.near.iter().any(|l| {
            matches!(
                (l.kind, kind),
                (Kind::Slab, 0) | (Kind::Cobble, 1) | (Kind::Plank, PLANK) | (Kind::Tile, TILE)
            )
        }) {
            return;
        }
        // rows and stones are dealt out in strips of fixed size, so that any place can begin with them
        const STRIP: f32 = 12.5;
        let deal = |r: &mut Dice, of: &[f32]| {
            let (mut v, mut all) = (vec![], 0.0);
            while all < STRIP {
                let q = r.pick(of);
                v.push(q);
                all += q;
            }
            if all - STRIP > of[0] * 0.5 && v.len() > 1 {
                all -= v.pop().unwrap_or(0.0);
            }
            v.iter_mut().for_each(|q| *q *= STRIP / all);
            v
        };
        let worn = self.p.recipe.worn.is_some();
        let (rows, wide): (&[f32], &[f32]) = if kind == PLANK && worn {
            (&[0.23, 0.29, 0.36, 0.44], &[0.9, 1.6, 2.3, 3.4])
        } else if kind == PLANK {
            (&[0.26, 0.30, 0.34], &[1.5, 2.1, 2.8, 3.4])
        } else if kind == TILE {
            (&[0.36], &[0.36])
        } else if small {
            (&[0.30, 0.36], &[0.34, 0.42, 0.55])
        } else {
            (&[0.66, 0.78, 0.92], &[0.72, 0.95, 1.2, 1.5])
        };
        let strip = |x: f32| (x / STRIP).floor() as i32;
        // (a stone whose joints wander may reach in from outside)
        let more = if worn { WANDER / PX } else { 0.0 };
        for a in strip(z0 - 1.0)..=strip(z1 + 1.0) {
            let mut z = a as f32 * STRIP;
            for (n, h) in deal(&mut Dice::new(seed, a, 0, 1), rows)
                .into_iter()
                .enumerate()
            {
                let top = z;
                z += h;
                if top > z1 + more || z < z0 - more {
                    continue;
                }
                let row = a * 64 + n as i32;
                let off = Dice::new(seed, row, 0, 2).range(0.0, 1.2);
                for b in strip(x0 - off - 1.6)..=strip(x1 - off + 1.6) {
                    let mut x = b as f32 * STRIP + off;
                    let line = deal(&mut Dice::new(seed, row, b, 3), wide);
                    for (i, w) in line.into_iter().enumerate() {
                        let left = x;
                        x += w;
                        if left > x1 + more || x < x0 - more {
                            continue;
                        }
                        let id = hash(seed, row, b * 64 + i as i32, 4);
                        self.stone(kind, [left, top, w, h], id);
                    }
                }
            }
        }
    }
    fn stone(&mut self, kind: usize, [x, z, w, h]: [f32; 4], id: u32) {
        let mut r = Dice(id | 1);
        let (mx, mz) = (x + w * 0.5, z + h * 0.5);
        let p = self.p;
        let d = p.field.at(mx, mz);
        let north = p.field.at(mx, mz + 2.2) > 0.0;
        if d <= if north { -2.9 } else { -0.75 } - 0.4 * r.unit()
            || p.style(mx, mz, r.unit()) != KINDS[kind]
        {
            return;
        }
        let gap = r.unit();
        let mossy = r.unit();
        let worn = p.recipe.worn.is_some();
        // On a worn floor one in nine has sunk in, and one in seven is broken. (Dice of its own: the others lie as they ever did.)
        let fate = if worn {
            Dice::new(id, 7, 7, 91).unit()
        } else {
            1.0
        };
        let (sunk, broken) = (fate < 0.11, (0.11..0.25).contains(&fate));
        match kind {
            TILE => {
                if gap > 0.05
                    && let Some(m) = self.block(
                        [x + 0.012, z + 0.014, x + w - 0.012, z + h - 0.014],
                        0.02,
                        0.02,
                    )
                {
                    let l = r.pick(&[2.4, 2.8, 2.8, 3.3, 3.9]);
                    self.lay(&m, l, id, 0.0, 0.8);
                    for j in m.y.clone() {
                        for i in m.x.clone() {
                            if m.has(i as i32, j as i32) {
                                self.ramp[j * BW + i] = p.ink.leaf;
                            }
                        }
                    }
                }
            }
            PLANK => {
                // (a floor ends at its walls)
                let inside = |x: f32| (north && d <= 0.0) || p.field.at(x, mz) > -0.25;
                let (mut x, mut x1) = (x, x + w);
                while x < x1 && !inside(x) {
                    x += 0.1;
                }
                while x < x1 && !inside(x1) {
                    x1 -= 0.1;
                }
                let w = x1 - x;
                if w < 0.3 {
                    return;
                }
                let to = [x + 0.012, z + 0.012, x + w - 0.012, z + h - 0.012];
                if let Some(m) = self.block(to, 0.015, 0.008) {
                    let l = r.pick(&[2.2, 2.6, 2.6, 3.0, 3.4]);
                    self.board(&m, if sunk { l - 0.9 } else { l }, id, [x, w]);
                    if sunk {
                        self.sink(&m, 3);
                    }
                    if broken {
                        self.split(&m, id, x + w * r.range(0.25, 0.75));
                    }
                }
            }
            1 => {
                if gap > 0.10
                    && let Some(m) = self.block(
                        [x + 0.015, z + 0.02, x + w - 0.015, z + h - 0.02],
                        0.11,
                        0.03,
                    )
                {
                    let l = r.pick(&[1.7, 2.1, 2.5, 3.0]) + p.recipe.pale;
                    self.lay(&m, l, id, if mossy < 0.5 { 0.35 } else { 0.0 }, 0.9);
                    if sunk {
                        self.sink(&m, 2);
                    }
                }
            }
            2 => {
                let Some(c) = p.court(mx, mz) else { return };
                let (ax, az) = ((c.rect[0] + c.rect[2]) * 0.5, (c.rect[1] + c.rect[3]) * 0.5);
                let path = (mx - ax).abs() < 1.35
                    || (mz - az).abs() < 1.1
                    || (mx - ax).hypot(mz - az) < 2.9
                    || d < 1.7;
                if path
                    && gap > 0.05
                    && let Some(m) =
                        self.block([x + 0.03, z + 0.03, x + w - 0.03, z + h - 0.03], 0.07, 0.05)
                {
                    let l = r.pick(&[2.3, 2.7, 3.1]);
                    self.lay(&m, l, id, if mossy < 0.4 { 0.45 } else { 0.1 }, 1.0);
                }
            }
            _ => {
                if gap > 0.035
                    && let Some(m) = self.block(
                        [x + 0.025, z + 0.03, x + w - 0.02, z + h - 0.03],
                        0.07,
                        0.05,
                    )
                {
                    let l = r.pick(&[2.1, 2.5, 2.5, 2.9, 3.3]) + p.recipe.pale;
                    self.lay(&m, l, id, if mossy < 0.4 { 0.5 } else { 0.12 }, 1.0);
                    if sunk {
                        self.sink(&m, 4);
                    }
                    if r.unit() < 0.24 || broken {
                        let at = self.i(x + w * r.range(0.25, 0.75));
                        let lean = r.range(-0.7, 0.7);
                        self.crack(&m, at, self.j(z + 0.05), lean, 60, id);
                    }
                }
            }
        }
    }

    /// Cut lines into a stone: dark, with a lit lower edge.
    fn cut(&mut self, m: &Mask, l: f32, f: impl Fn(f32, f32) -> bool) {
        let mut was = vec![false; m.x.len()];
        for j in m.y.clone() {
            for i in m.x.clone() {
                let on = m.has(i as i32, j as i32);
                let q = on && f(self.x(i), self.z(j));
                let k = j * BW + i;
                if q {
                    self.lev[k] = l;
                } else if on && was[i - m.x.start] {
                    self.lev[k] = self.lev[k].max(4.5);
                }
                was[i - m.x.start] = q;
            }
        }
    }
    /// A grave slab with a sign on it.
    fn ledger(&mut self, cx: f32, cz: f32, w: f32, h: f32, seed: u32) {
        let edge = [cx - w * 0.5, cz - h * 0.5, cx + w * 0.5, cz + h * 0.5];
        let Some(m) = self.block(edge, 0.05, 0.03) else {
            return;
        };
        self.lay(&m, 3.3, seed, 0.1, 1.0);
        self.cut(&m, 0.8, |x, z| {
            let d = ((x - cx).abs() - w * 0.5).max((z - cz).abs() - h * 0.5);
            (d + 0.10).abs() < 0.012
        });
        self.cut(&m, 0.8, |x, z| {
            let (a, q) = ((x - cx).abs(), z - cz);
            match seed % 3 {
                0 => {
                    (a < 0.035 && q.abs() < h * 0.33)
                        || ((q + h * 0.12).abs() < 0.045 && a < w * 0.24)
                        || (a.hypot(q + h * 0.12) - 0.17).abs() < 0.022
                }
                1 => {
                    ((a / 0.8).hypot(q + h * 0.18) - 0.20).abs() < 0.022
                        || (a < 0.10 && (q - h * 0.12).abs() < 0.02)
                        || (a < 0.16 && (q - h * 0.20).abs() < 0.02)
                        || ((a - 0.075).abs() < 0.03 && (q + h * 0.19).abs() < 0.035)
                }
                _ => {
                    (a < 0.03 && q > -h * 0.36 && q < h * 0.30)
                        || (a.hypot(q - h * 0.30 + 0.12) - 0.12).abs() < 0.022
                        || ((q + h * 0.22).abs() < 0.03 && a < 0.14)
                }
            }
        });
        let (x, y) = (self.i(cx - w * 0.2), self.j(cz - h * 0.5 + 0.05));
        self.crack(&m, x, y, 0.45, 90, seed);
    }
    /// A round of stone like the window above it.
    fn rose(&mut self, cx: f32, cz: f32, big: f32) {
        use std::f32::consts::{PI, TAU};
        let Some(part) = self.part(cx - big, cz - big, cx + big, cz + big) else {
            return;
        };
        let k = 2.15 / big;
        let to = |x: f32, z: f32| ((x - cx) * k, (z - cz) * k);
        let disc = self.mask(part, |i, j| {
            let (x, z) = to(self.x(i), self.z(j));
            x.hypot(z) < 2.15
        });
        self.lay(&disc, 3.1, 950, 0.0, 1.0);
        let t = 0.62 / PX * k;
        let n = if big < 3.0 { 8.0 } else { 12.0 };
        let f = 8.0 / n;
        // one petal, turned to the right
        let petal = move |a: f32, r: f32| {
            let b = (a + PI / n).rem_euclid(TAU / n) - PI / n;
            let (x, z) = (r * b.cos(), r * b.sin());
            let half = if x < 1.15 {
                0.10 + 0.26 * f * (x - 0.52) / 0.63
            } else {
                (0.10 + 0.26 * f) * ((1.66 - x) / 0.51).clamp(0.0, 1.0).sqrt()
            };
            (x, z, half)
        };
        self.cut(&disc, 0.7, |x, z| {
            let (x, z) = to(x, z);
            let (r, a) = (x.hypot(z), z.atan2(x));
            let joint = (a * n / TAU).rem_euclid(1.0) - 0.5;
            let (px, pz, half) = petal(a, r);
            let b = a.rem_euclid(TAU / n) - PI / n;
            ((joint * TAU / n * r).abs() < t * 1.3 && r > 1.92)
                || [1.92, 1.80, 0.52, 0.44]
                    .iter()
                    .any(|q| (r - q).abs() < t * 1.15)
                || ((pz.abs() - half).abs() < t * 1.5 && px > 0.56 && px < 1.66)
                || ((px - 1.12).hypot(pz) - 0.17 * f).abs() < t * 1.2
                || ((r * b.cos() - 1.55).hypot(r * b.sin()) - 0.13 * f).abs() < t * 1.2
        });
        for j in disc.y.clone() {
            for i in disc.x.clone() {
                let (x, z) = to(self.x(i), self.z(j));
                let (px, pz, half) = petal(z.atan2(x), x.hypot(z));
                let within = pz.abs() < half - 0.05 && px > 0.6 && px < 1.6;
                if within && (px - 1.12).hypot(pz) > 0.20 * f && disc.has(i as i32, j as i32) {
                    let l = &mut self.lev[j * BW + i];
                    *l = l.min(2.2);
                }
            }
        }
        for (x, z, lean, n, seed) in [
            (cx - big * 0.42, cz - big * 0.79, 0.6, 45.0, 77),
            (cx + big * 0.5, cz - big * 0.3, -0.3, 35.0, 78),
        ] {
            let (x, y) = (self.i(x), self.j(z));
            self.crack(&disc, x, y, lean, (n * big) as i32, seed);
        }
    }

    /// A floor laid like a table, by hand and long ago: rings of stones round a middle, and in one of them a hollow for each of seven
    /// bowls. No joint runs true, some stones have sunk, some have gone, and then one sees what lies there otherwise.
    fn plate(&mut self, cx: f32, cz: f32, big: f32) {
        use std::f32::consts::TAU;
        /// where a ring ends (shares of the radius), and how many stones it has
        const RINGS: [(f32, f32); 5] = [
            (0.15, 1.0),
            (0.39, 9.0),
            (0.62, 17.0),
            (0.89, 21.0),
            (1.0, 31.0),
        ];
        const SEATS: f32 = 7.0;
        let Some(part) = self.part(cx - big, cz - big, cx + big, cz + big) else {
            return;
        };
        let seed = hash(self.p.recipe.seed, cx as i32, cz as i32, 130);
        let line = 1.25 / PX;
        let disc = self.mask(part, |i, j| {
            let k = j * BW + i;
            let (x, z) = (self.x(i) - cx, self.z(j) - cz);
            x.hypot(z) < big * (1.0 - 0.05 * self.n2[k])
        });
        for j in disc.y.clone() {
            for i in disc.x.clone() {
                if !disc.has(i as i32, j as i32) {
                    continue;
                }
                let k = j * BW + i;
                let (sx, sz) = self.strays(k);
                let (x, z) = (self.x(i) - cx + sx / PX, self.z(j) - cz + sz / PZ);
                let (r, a) = (x.hypot(z), z.atan2(x));
                let q = (r / big).min(0.999);
                let n = RINGS.iter().position(|e| q < e.0).unwrap_or(4);
                let (from, to) = (if n == 0 { 0.0 } else { RINGS[n - 1].0 }, RINGS[n].0);
                // (the stones of a ring are not equally long)
                let many = RINGS[n].1;
                let u = (a / TAU + 0.37 * n as f32).rem_euclid(1.0) * many;
                let u = u + 0.16 * (u * TAU * 2.0 / many * 3.0).sin();
                let of = u.rem_euclid(many).floor();
                let mut dice = Dice::new(seed, n as i32, of as i32, 131);
                let (fate, tone) = (dice.unit(), dice.pick(&[-0.55, -0.2, 0.0, 0.25, 0.5]));
                // a stone that has gone: the edge before all, hardly any in the middle
                if fate < [0.0, 0.03, 0.05, 0.05, 0.20][n] {
                    continue;
                }
                // how far to the next joint, and on which side it lies
                let (near, far) = ((q - from) * big, (to - q) * big);
                let (left, right) = (u - u.floor(), 1.0 - (u - u.floor()));
                let arc = r * TAU / many;
                let (c, s) = (a.cos(), a.sin());
                let mut edge = (far, c, s);
                if n > 0 {
                    for e in [(near, -c, -s), (left * arc, s, -c), (right * arc, -s, c)] {
                        if e.0 < edge.0 {
                            edge = e;
                        }
                    }
                }
                let way = self.trodden(k);
                let sunk = fate > 0.92;
                let blot = (self.n1[k] - 0.5) * 2.2 + (self.n3[k] - 0.5) * 1.1;
                let mut l = 2.75 + self.p.recipe.pale * 0.7 + tone - 0.7 * f32::from(sunk);
                l = if way > 0.0 { trod(l, way, 3.9) } else { l } + blot * (0.55 - 0.25 * way);
                let lit = -0.45 * edge.1 - 0.90 * edge.2;
                let mut ramp = self.p.ink.stone;
                if edge.0 < line {
                    l = 0.6;
                    if self.n3[k] > 0.56 && way < 0.5 {
                        ramp = self.p.ink.moss;
                        l = 1.7;
                    }
                } else if edge.0 < line * if sunk { 3.4 } else { 2.1 } {
                    l += if sunk { -1.3 * lit } else { lit } * (1.0 - 0.4 * way);
                }
                if n == 3 {
                    // the hollows: dark where the rim throws its shade, pale opposite
                    let b = (a / TAU * SEATS + 0.25).rem_euclid(1.0) - 0.5;
                    let seat = (a / TAU * SEATS + 0.25).floor() as i32;
                    let b = b * TAU / SEATS;
                    let (dx, dz) = (q * b.cos() - 0.755, q * b.sin());
                    let d = dx.hypot(dz);
                    let lost = hash(seed, seat, 0, 132).is_multiple_of(5) && self.n2[k] > 0.47;
                    if d < 0.098 && !lost {
                        // (back to the directions of the picture: where in the hollow are we)
                        let (ox, oz) = (c * dx - s * dz, s * dx + c * dz);
                        let to_light = (-0.45 * ox - 0.90 * oz) / 0.098;
                        ramp = self.p.ink.stone;
                        l = if d > 0.098 - line * 1.3 / big {
                            0.7 + 2.9 * f32::from(to_light < -0.3)
                        } else {
                            1.75 - 1.15 * to_light + blot * 0.3
                        };
                    }
                }
                if n == 0 && (q - 0.105).abs() < line * 0.6 / big {
                    l = 0.9;
                }
                self.ramp[k] = ramp;
                self.lev[k] = l.clamp(0.2, 5.6);
                self.wet[k] = 128;
            }
        }
        for (x, z, lean, long) in [
            (-0.46, -0.70, 0.55, 0.95),
            (0.38, -0.52, -0.35, 0.80),
            (0.05, 0.10, 0.8, 0.60),
        ] {
            let (x, y) = (self.i(cx + x * big), self.j(cz + z * big));
            self.crack(&disc, x, y, lean, (long * big * PZ) as i32, seed);
        }
    }

    /// Edges go under earth, moss sits in the joints, gardens are turf between their paths.
    fn growth(&mut self) {
        let ink = self.p.ink;
        let courts = &self.p.recipe.courts;
        let rooms: Vec<[f32; 4]> = courts
            .iter()
            .filter(|c| c.floor == "plank")
            .map(|c| c.rect)
            .collect();
        let near = |s: f32, a: f32, b: f32| ((a - s) / b).clamp(0.0, 1.0);
        let mut e: Vec<bool> = (0..BW * BH)
            .map(|k| self.n2[k] * 0.6 + self.n3[k] * 0.4 + near(self.s[k], 1.3, 3.6) * 0.42 > 0.90)
            .collect();
        clean(&mut e, 5, 2);
        let mut g: Vec<bool> = (0..BW * BH)
            .map(|k| {
                self.moss[k] * 0.55 + self.n3[k] * 0.45 + near(self.s[k], 2.0, 3.5) * 0.26 > 0.80
            })
            .collect();
        clean(&mut g, 3, 2);
        for k in 0..BW * BH {
            let boards = |r: &[f32; 4]| off_rect(r, self.x(k % BW), self.z(k / BW)) < 0.6;
            let bare = self.trodden(k) > 0.3;
            if bare || self.s[k] <= -3.2 || self.ramp[k] == ink.wood || rooms.iter().any(boards) {
                continue;
            }
            if e[k] {
                self.ramp[k] = ink.earth;
                self.lev[k] = if self.n2[k] > 0.55 { 2.2 } else { 1.4 };
                self.wet[k] = 0;
            }
            if g[k] {
                self.ramp[k] = ink.moss;
                self.lev[k] = if k >= BW && g[k - BW] { 1.8 } else { 3.0 };
                self.wet[k] = 0;
            }
        }
        let gardens: Vec<[f32; 4]> = self
            .p
            .recipe
            .courts
            .iter()
            .filter(|c| c.floor == "garden")
            .map(|c| c.rect)
            .collect();
        for a in gardens {
            let Some((xs, ys)) = self.part(a[0] - 1.0, a[1] - 1.0, a[2] + 1.0, a[3] + 1.0) else {
                continue;
            };
            let mut t: Vec<bool> = (0..BW * BH)
                .map(|k| self.n2[k] + 0.35 * self.n3[k] > 0.64)
                .collect();
            clean(&mut t, 3, 2);
            for j in ys {
                for i in xs.clone() {
                    let k = j * BW + i;
                    let bare = self.wet[k] == 0;
                    let soft = self.ramp[k] == ink.earth || (self.ramp[k] == ink.moss && bare);
                    if soft && self.s[k] > -0.5 - 1.5 * self.n2[k] {
                        self.ramp[k] = ink.moss;
                        self.lev[k] = match (t[k], k >= BW && t[k - BW]) {
                            (true, false) => 4.1,
                            (true, true) => 3.0,
                            _ => 2.2,
                        } + if self.n3[k] > 0.72 { 0.8 } else { 0.0 };
                    }
                }
            }
        }
    }
    /// Blades of grass in the joints and on the turf.
    fn tufts(&mut self, sx: i32, sz: i32) {
        let ink = self.p.ink;
        // (Where one may grow is asked of the bare ground: what the neighbours have drawn must not decide it, they differ from square to square.)
        let bare: Vec<bool> = (0..BW * BH)
            .map(|k| {
                (self.ramp[k] == ink.moss || (self.lev[k] < 1.0 && self.ramp[k] != ink.wood))
                    && self.trodden(k) < 0.3
            })
            .collect();
        for (a, b) in round(sx, sz) {
            let mut r = Dice::new(self.p.recipe.seed, a, b, 50);
            for n in 0..135 {
                let x = (r.unit() * W as f32) as i32 + a * W as i32 - self.gx;
                let y = (r.unit() * H as f32) as i32 + b * H as i32 - self.gy;
                let tall = [0, 1, 2].map(|_| 2 + (r.unit() * 4.0) as i32);
                if x < 2 || y < 6 || x >= BW as i32 - 6 || y >= BH as i32 - 2 {
                    continue;
                }
                let k = y as usize * BW + x as usize;
                if self.s[k] <= -3.5 || !bare[k] {
                    continue;
                }
                // open country: tufts stand together, and leave the calm places alone
                if self
                    .rich
                    .get(k)
                    .is_some_and(|r| (r - 0.38) * 5.0 < n as f32 / 135.0)
                {
                    continue;
                }
                for (i, h) in tall.into_iter().enumerate() {
                    for s in 0..h {
                        let q = (y - s) as usize * BW + x as usize + i * 2 + usize::from(s > 2);
                        self.lev[q] = 1.6 + s as f32 * 0.7;
                        self.ramp[q] = ink.moss;
                        self.wet[q] = 0;
                    }
                }
            }
        }
    }
    /// What stands and lies in a meadow: tussocks that fan out, small pale flowers, leaves the wind has left.
    fn wild(&mut self, sx: i32, sz: i32) {
        let ink = self.p.ink;
        let mut all = Vec::new();
        for (a, b) in round(sx, sz) {
            let mut r = Dice::new(self.p.recipe.seed, a, b, 52);
            for n in 0..64 {
                let x = (r.unit() * W as f32) as i32 + a * W as i32;
                let y = (r.unit() * H as f32) as i32 + b * H as i32;
                all.push((y, x, n, hash(self.p.recipe.seed, x, y, 53)));
            }
        }
        let bare: Vec<bool> = (0..BW * BH)
            .map(|k| self.ramp[k] == ink.moss && self.wet[k] == 0 && self.s[k] >= -0.2)
            .collect();
        // from far to near, whoever paints it
        all.sort_unstable();
        for (y, x, n, id) in all {
            let (x, y) = (x - self.gx, y - self.gy);
            // (Whoever stands beside the canvas cannot reach the square: at most 14 pixels.)
            if x < 0 || y < 0 || x >= BW as i32 || y >= BH as i32 {
                continue;
            }
            let k = y as usize * BW + x as usize;
            if !bare[k] {
                continue;
            }
            let rich = self.rich[k];
            let mut r = Dice(id | 1);
            let dot = |c: &mut Self, x: i32, y: i32, ramp: u8, l: f32| {
                if x < 0 || y < 0 || x >= BW as i32 || y >= BH as i32 {
                    return;
                }
                let k = y as usize * BW + x as usize;
                c.ramp[k] = ramp;
                c.lev[k] = l;
                c.wet[k] = 0;
            };
            if n % 4 == 0 {
                // leaves lie everywhere, a few together
                for _ in 0..1 + (r.unit() * 4.0) as i32 {
                    let (u, v) = (
                        x + (r.unit() * 24.0) as i32 - 12,
                        y + (r.unit() * 6.0) as i32 - 3,
                    );
                    let l = r.range(2.0, 4.6);
                    dot(self, u, v, ink.leaf, l);
                    dot(self, u + 1, v, ink.leaf, l - 0.8);
                    if r.unit() < 0.5 {
                        dot(self, u + 1, v + 1, ink.leaf, 1.2);
                    }
                }
                continue;
            }
            if r.unit() > (rich - 0.40) * 5.0 {
                continue;
            }
            let big = r.range(0.6, 1.0);
            // its shade
            for u in -7..8i32 {
                for v in -1..3i32 {
                    if (u as f32 / 7.5).hypot(v as f32 / 2.2) < big {
                        dot(self, x + u, y + v, ink.moss, 1.0);
                    }
                }
            }
            let blades = 8 + (r.unit() * 8.0) as i32;
            let flowers = r.unit() < 0.10;
            for q in 0..blades {
                let lean = (q as f32 + 0.5) / blades as f32 * 2.0 - 1.0 + r.range(-0.15, 0.15);
                let tall = (r.range(8.0, 16.0) * big * (1.0 - 0.35 * lean.abs())) as i32;
                let base = lean * 3.0 * big;
                for h in 0..tall {
                    let t = h as f32 / tall as f32;
                    let u = x + (base + lean * 9.0 * big * t * t).round() as i32;
                    dot(
                        self,
                        u,
                        y - h,
                        ink.moss,
                        1.3 + 2.9 * t + if q % 3 == 0 { 0.6 } else { 0.0 },
                    );
                }
                if flowers && q % 2 == 0 {
                    let u = x + (base + lean * 9.0 * big).round() as i32;
                    dot(self, u, y - tall, ink.pale, 5.0);
                    dot(self, u + 1, y - tall, ink.pale, 3.6);
                }
            }
        }
    }
    /// Standing water lies in the hollows.
    /// Graves in the grass: low backs of earth, lit from the upper left, or a hollow where one has fallen in.
    fn mounds(&mut self) {
        let p = self.p;
        for &(hx, hz, long, turn, kind) in &p.recipe.mounds {
            let Some((xs, ys)) = self.part(hx - 1.2, hz - 0.6, hx + 1.2, hz + long + 0.6) else {
                continue;
            };
            let (sn, cs) = turn.to_radians().sin_cos();
            let wide = if kind == 3 { 0.50 } else { 0.40 };
            let id = hash(p.recipe.seed, (hx * 50.0) as i32, (hz * 50.0) as i32, 80);
            for j in ys {
                for i in xs.clone() {
                    let k = j * BW + i;
                    let (dx, dz) = (self.x(i) - hx, self.z(j) - hz);
                    let (u, v) = (
                        (dx * cs - dz * sn) / wide,
                        (dx * sn + dz * cs) / long * 2.0 - 1.0,
                    );
                    let ragged = (self.n3[k] - 0.5) * 0.45 + (self.n2[k] - 0.5) * 0.25;
                    let d = (u.abs().powi(3) + v.abs().powi(5)).powf(0.3) + ragged;
                    if d > 1.18 {
                        continue;
                    }
                    let clod = hash(
                        id,
                        (self.x(i) * 9.0).floor() as i32,
                        (self.z(j) * 12.0).floor() as i32,
                        0,
                    );
                    let clod = clod as f32 / u32::MAX as f32;
                    if d > 1.0 {
                        // its shadow on the grass, on the side away from the moon
                        if kind != 2 && u * 0.6 + v > 0.25 {
                            self.lev[k] = (self.lev[k] - 1.3).max(0.6);
                        }
                        continue;
                    }
                    // the slope towards the light
                    let slope = -(u * 0.55 + v * v.abs() * 0.9) * d * d;
                    let (ramp, l) = match kind {
                        2 if d < 0.80 => (p.ink.earth, if v > 0.3 { 1.5 } else { 0.4 }),
                        2 => (p.ink.earth, 3.6 - slope * 1.6),
                        4 => (
                            p.ink.moss,
                            1.4 + slope + if clod > 0.55 { 1.5 } else { 0.0 },
                        ),
                        3 => (
                            p.ink.earth,
                            4.4 + slope * 2.2
                                + if clod > 0.7 {
                                    0.9
                                } else if clod < 0.2 {
                                    -1.0
                                } else {
                                    0.0
                                },
                        ),
                        1 => (
                            p.ink.earth,
                            3.9 + slope * 1.9 + if clod > 0.8 { 0.8 } else { 0.0 },
                        ),
                        _ => (
                            p.ink.moss,
                            3.3 + slope * 3.2
                                + if clod > 0.82 {
                                    0.9
                                } else if clod < 0.12 {
                                    -0.8
                                } else {
                                    0.0
                                },
                        ),
                    };
                    self.ramp[k] = if kind == 1 && clod < 0.14 {
                        p.ink.moss
                    } else {
                        ramp
                    };
                    self.lev[k] = l.clamp(0.3, 6.0);
                    self.wet[k] = 0;
                }
            }
        }
    }

    fn puddles(&mut self, sx: i32, sz: i32) {
        let p = self.p;
        let mut all = p.recipe.features.puddles.clone();
        for (a, b) in round(sx, sz) {
            let mut r = Dice::new(p.recipe.seed, a, b, 60);
            let many = WIDE * DEEP * p.recipe.wetness;
            let many = many as usize + usize::from(r.unit() < many.fract());
            for _ in 0..many {
                let x = (a as f32 + r.unit()) * WIDE;
                let z = (b as f32 + r.unit()) * DEEP;
                let (rx, rz) = (r.range(0.7, 1.7), r.range(0.35, 0.65));
                let inside = || p.recipe.worn.is_some() && p.style(x, z, 0.5) == "plank";
                if p.field.at(x, z) > 0.0 && !inside() {
                    all.push([x, z, rx, rz]);
                }
            }
        }
        let mut wd = vec![-9.0f32; BW * BH];
        for [a, b, rx, rz] in &all {
            let (w, h) = (rx * 2.2, rz * 2.2);
            let Some((xs, ys)) = self.part(a - w, b - h, a + w, b + h) else {
                continue;
            };
            for j in ys {
                for i in xs.clone() {
                    let v = 1.0 - ((self.x(i) - a) / rx).hypot((self.z(j) - b) / rz);
                    let q = &mut wd[j * BW + i];
                    *q = q.max(v);
                }
            }
        }
        let deep = p.recipe.flood;
        if deep <= 0.0 && wd.iter().all(|q| *q < -8.0) {
            return;
        }
        let mut wa: Vec<bool> = (0..BW * BH)
            .map(|k| wd[k] + (self.n2[k] - 0.5) * 1.1 + (self.n3[k] - 0.5) * 0.35 > 0.18)
            .collect();
        if deep > 0.0 {
            // water that has come up through the floor and stands in wide sheets
            let sheet = noise(self.gx, self.gy, 420.0, p.recipe.seed ^ 0x5500, 2);
            for (k, w) in wa.iter_mut().enumerate() {
                *w |= sheet[k] + (self.n2[k] - 0.5) * 0.10 + (self.n3[k] - 0.5) * 0.04 < deep;
            }
        }
        clean(&mut wa, 5, 3);
        for (w, s) in wa.iter_mut().zip(&self.s) {
            *w &= *s > -0.3;
        }
        for (w, r) in wa.iter_mut().zip(&self.ramp) {
            // (boards stay dry)
            *w &= *r != p.ink.wood;
        }
        // (what stands under water already has no edge of its own)
        let old: Vec<bool> = self.ramp.iter().map(|r| *r == p.ink.water).collect();
        for k in 0..BW * BH {
            if !wa[k] || old[k] {
                continue;
            }
            self.ramp[k] = p.ink.water;
            self.wet[k] = 255;
            let there = |o: Option<usize>| o.is_none_or(|q| wa.get(q).is_none_or(|x| *x) || old[q]);
            self.lev[k] = if !there(k.checked_sub(BW)) {
                0.4
            } else if !there(k.checked_add(BW)) {
                4.8
            } else if !there(k.checked_add(2 * BW)) {
                2.8
            } else {
                1.6
            };
        }
        // a ring here and there where a drop has fallen
        for [a, b, rx, rz] in &all {
            let mut r = Dice::new((a * 100.0) as i32 as u32, (b * 100.0) as i32, 1, 61);
            let x = self.i(a + rx * r.range(-0.5, 0.5));
            let y = self.j(b + rz * r.range(-0.5, 0.5));
            let big = r.range(3.0, 9.0);
            for j in y - 7..=y + 7 {
                for i in x - 10..=x + 10 {
                    if i < 0 || j < 0 || i >= BW as i32 || j >= BH as i32 {
                        continue;
                    }
                    let k = j as usize * BW + i as usize;
                    let d = ((i - x) as f32).hypot((j - y) as f32 / 0.64);
                    if wa[k] && (d - big).abs() < 0.6 {
                        self.lev[k] = 3.4;
                    }
                }
            }
        }
    }
}

/// A square and the eight round it.
fn round(x: i32, z: i32) -> impl Iterator<Item = (i32, i32)> {
    (-1..=1).flat_map(move |b| (-1..=1).map(move |a| (x + a, z + b)))
}

#[cfg(test)]
impl Painter {
    /// An area as it is built.
    pub fn of_area(name: &str) -> Self {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/area");
        let b = std::fs::read(format!("{dir}/{name}/area.json")).unwrap();
        let mut v: serde_json::Value = serde_json::from_slice(&b).unwrap();
        let ink = Inks {
            stone: 1,
            moss: 2,
            earth: 3,
            water: 4,
            leaf: 5,
            pale: 6,
            dry: 7,
            wood: 8,
            red: 9,
            gold: 10,
        };
        let walk: Vec<Vec<[f32; 2]>> = serde_json::from_value(v["walk"].take()).unwrap();
        Self::new(
            serde_json::from_value(v["ground"].take()).unwrap(),
            &walk,
            serde_json::from_value(v["rect"].take()).unwrap(),
            serde_json::from_value(v["moon"].take()).unwrap(),
            ink,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: &str = r#"{"seed": 9, "wetness": 0.06, "open": 0.5,
        "ground": [{"kind": "grass", "shape": {"poly": [[-16, -16], [16, -16], [16, 20], [-16, 20]]}}, {"kind": "cobble", "shape": {"circle": [1, 1, 4]}},
            {"kind": "gravel", "shape": {"wall": [-9, 6, 9, 6, 3]}}, {"kind": "mud", "shape": {"circle": [-6, -4, 3]}}, {"kind": "flagstone", "shape": {"poly": [[2, -9], [9, -9], [9, -3], [2, -3]]}}],
        "paths": [{"kind": "earth", "points": [[-9, -9], [0, 1], [8, 13]], "width": 2}], "holes": [[[-4, 8], [2, 8], [2, 12], [-4, 12]]]}"#;

    fn painter() -> Painter {
        of(
            r#"{"seed": 7, "wetness": 0.08, "courts": [{"rect": [-9, -9, 9, 0], "floor": "cobble"}, {"rect": [-9, 0, 9, 14], "floor": "garden"}],
                "features": {"roses": [[0.3, 6.1, 2.3]], "ledgers": [[-5.9, -0.2]], "puddles": [[5.8, 0.2, 1.8, 0.6]]}}"#,
        )
    }
    fn of(recipe: &str) -> Painter {
        let recipe = serde_json::from_str(recipe).unwrap();
        let walk = vec![vec![[-9.0, -9.0], [9.0, -9.0], [9.0, 14.0], [-9.0, 14.0]]];
        let ink = Inks {
            stone: 1,
            moss: 2,
            earth: 3,
            water: 4,
            leaf: 5,
            pale: 6,
            dry: 7,
            wood: 8,
            red: 9,
            gold: 10,
        };
        Painter::new(
            recipe,
            &walk,
            [-16.0, -16.0, 32.0, 36.0],
            [-0.42, 0.78, -0.46],
            ink,
        )
    }

    #[test]
    fn distance_is_exact() {
        let p = painter();
        for (x, z, d) in [
            (0.0, 0.0, 9.0),
            (-8.0, 3.0, 1.0),
            (-12.0, 3.0, -3.0),
            (12.0, 18.0, -5.0),
        ] {
            let is = p.field.at(x, z);
            assert!((is - d).abs() < 0.15, "{x} {z}: {is}");
        }
    }

    /// What two neighbours paint on both sides of their common edge has to be the same picture.
    #[test]
    fn a_line_cut_to_its_surroundings_is_as_far_as_before() {
        let line: Vec<_> = (0..200)
            .map(|i| i as f32 * 0.7)
            .map(|x| [x, 20.0 + 9.0 * (x * 0.2).sin()])
            .collect();
        let all = Layer::new("earth", line.clone(), Some(3.0));
        let mut cut = Layer::new("earth", line, Some(3.0));
        cut.keep_near([40.0, 10.0], [46.0, 16.0], 9.0);
        assert!(cut.near.as_ref().unwrap().len() < 80);
        let mut close = 0;
        for i in 0..=60 {
            for j in 0..=60 {
                let (x, z) = (40.0 + i as f32 * 0.1, 10.0 + j as f32 * 0.1);
                assert_eq!(all.off(x, z).min(9.0), cut.off(x, z).min(9.0));
                close += u32::from(all.off(x, z) < 9.0);
            }
        }
        assert!(close > 1000, "{close}");
        // Far from everything: as far as one likes, and no crash.
        cut.keep_near([0.0, 500.0], [6.0, 506.0], 9.0);
        assert!(cut.off(3.0, 503.0) > 9.0);
    }

    /// Feet make a floor pale and smooth where they go, and a map that says nothing of them is painted as if nobody had thought of it.
    #[test]
    fn where_people_walk_the_floor_is_pale() {
        const ROOM: &str =
            r#"{"seed": 7, "courts": [{"rect": [-9, -9, 9, 14], "floor": "KIND"}] WORN}"#;
        for kind in ["slab", "cobble", "plank"] {
            let on = |worn: &str| of(&ROOM.replace("KIND", kind).replace("WORN", worn));
            let (old, nobody) = (on(""), on(r#", "worn": null"#));
            assert_eq!(old.paint(0, 0).floor, nobody.paint(0, 0).floor);
            let new =
                on(r#", "worn": {"lines": [[[[-9, 2], [9, 2]], 2.0]], "spots": [[2, 4.6, 0.8]]}"#);
            let c = new.canvas(0, 0);
            let mean = |z: f32| {
                let (a, b) = (c.j(z - 0.3) as usize, c.j(z + 0.3) as usize);
                let l = &c.lev[a * BW..b * BW];
                l.iter().sum::<f32>() / l.len() as f32
            };
            let (way, beside) = (mean(2.0), mean(0.3));
            assert!(way > beside + 0.4, "{kind}: {way:.2} and {beside:.2}");
        }
    }

    #[test]
    fn squares_meet_without_a_seam() {
        const NEAR: i32 = 6;
        let fields = Painter::of_area("rowanfall");
        let sea = Painter::of_area("saltmere");
        let worn = Painter::of_area("gatehouse");
        assert!(worn.recipe.worn.is_some());
        let books = Painter::of_area("scriptorium");
        let hall = Painter::of_area("high_table");
        assert!(!hall.recipe.features.plates.is_empty());
        for p in [painter(), worn, of(OPEN), books, hall, fields, sea] {
            let canvas = |x, z| match (&p.recipe.land, &p.recipe.shore, &p.levels) {
                (Some(l), ..) => p.by_day(l, x, z),
                (_, Some(s), Some(l)) => p.at_the_sea(s, l, x, z),
                _ => p.canvas(x, z),
            };
            // (in the fields a corner with the brook, ways, trees and stubble)
            let (ox, oz) = if p.recipe.land.is_some() {
                (6, -1)
            } else if p.recipe.shut {
                // (carpets, boards and the joists behind a wall)
                (12, 17)
            } else if !p.recipe.features.plates.is_empty() {
                // (the round at the foot of the hall)
                (16, 24)
            } else {
                (0, 0)
            };
            for (sx, sz) in (-3..3).flat_map(|x| (-3..3).map(move |z| (x + ox, z + oz))) {
                let a = canvas(sx, sz);
                for (dx, dz) in [(1, 0), (0, 1)] {
                    let b = canvas(sx + dx, sz + dz);
                    let edge = ((sx + dx) * W as i32, (sz + dz) * H as i32);
                    let mut bad = 0;
                    for y in a.gy + M as i32 - NEAR..a.gy + (M + H) as i32 + NEAR {
                        for x in a.gx + M as i32 - NEAR..a.gx + (M + W) as i32 + NEAR {
                            let off = if dx > 0 { x - edge.0 } else { y - edge.1 };
                            if off.abs() < NEAR {
                                let at = |c: &Canvas| {
                                    c.pixel((y - c.gy) as usize * BW + (x - c.gx) as usize)
                                };
                                bad += u32::from(at(&a) != at(&b));
                            }
                        }
                    }
                    assert_eq!(bad, 0, "{sx} {sz} and {dx} {dz} beyond");
                }
            }
            assert_eq!(p.paint(0, 0).floor, p.paint(0, 0).floor);
        }
    }

    /// `cargo test --release -- --ignored --nocapture how_long`
    #[test]
    #[ignore = "only prints a number for each map: the same before and after a change, if no pixel is another"]
    fn what_is_painted() {
        use std::hash::{DefaultHasher, Hash, Hasher};
        for name in [
            "rowanfall",
            "drove_road",
            "orchards",
            "mill_brook",
            "threshing_hill",
            "rookery",
            "cloister",
            "graveyard",
            "scriptorium",
            "undercroft",
            "high_table",
            "almonry",
            "lych_lane",
            "rowan_inn",
            "root_cellar",
            "hollow_elm",
            "tithe_barn",
            "saltmere",
        ] {
            let p = Painter::of_area(name);
            let mut h = DefaultHasher::new();
            for z in -3..22 {
                for x in -3..24 {
                    let b = p.paint(x, z);
                    (b.floor, b.air, b.cards).hash(&mut h);
                }
            }
            println!("{name}: {:016x}", h.finish());
        }
    }

    #[test]
    #[ignore = "only prints times"]
    fn how_long_it_takes() {
        // time this thread has really worked, whatever else the machine does (Linux)
        let cpu = || -> f64 {
            let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
            s.split(' ')
                .next()
                .and_then(|x| x.parse().ok())
                .unwrap_or(0.0)
                / 1e6
        };
        for name in [
            "cloister",
            "graveyard",
            "rowanfall",
            "orchards",
            "mill_brook",
            "saltmere",
        ] {
            let t = cpu();
            let p = Painter::of_area(name);
            println!("{name}: to begin with {:.1} ms", cpu() - t);
            let mut each: Vec<f64> = vec![];
            for z in -2..14 {
                for x in 0..12 {
                    let t = cpu();
                    std::hint::black_box(p.paint(x, z));
                    each.push(cpu() - t);
                }
            }
            each.sort_by(f64::total_cmp);
            let t = cpu();
            (0..20).for_each(|x| drop(std::hint::black_box(p.plain(x, 5))));
            println!(
                "{} squares: median {:.1} ms, slowest {:.1} ms; plain {:.2} ms",
                each.len(),
                each[each.len() / 2],
                each[each.len() - 1],
                (cpu() - t) / 20.0
            );
        }
    }
}
