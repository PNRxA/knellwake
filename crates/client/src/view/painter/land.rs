//! Open country by day: meadows, ways, stubble, a brook, the shade of crowns and hedges, and every plant that stands there.
//! Plants are drawn cards of twelve bytes (see `flora.rs`); they come with the square they are rooted in.

use std::f32::consts::{PI, TAU};

use serde::Deserialize;

use super::*;

/// Numbers of the drawn cells of `sprites.json`.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Cells {
    rowan: Vec<u8>,
    birch: Vec<u8>,
    bush: Vec<u8>,
    berry: Vec<u8>,
    pub(super) grass: Vec<u8>,
    pub(super) tall: Vec<u8>,
    reed: Vec<u8>,
    pub(super) fern: Vec<u8>,
    heather: Vec<u8>,
    thistle: Vec<u8>,
    pub(super) flower: Vec<u8>,
    pub(super) leaf: Vec<u8>,
    stub: Vec<u8>,
    apple: Vec<u8>,
}
/// Ramps that only grow by day.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Tones {
    grass: u8,
    earth: u8,
    stubble: u8,
    straw: u8,
    leafred: u8,
    leafgold: u8,
    red: u8,
    char: u8,
    stone: u8,
    water: u8,
    #[serde(default)]
    wood: u8,
    #[serde(default)]
    furrow: u8,
    #[serde(default)]
    chalk: u8,
}
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Land {
    cells: Cells,
    tones: Tones,
    /// middle line and width
    #[serde(default)]
    ways: Vec<(Vec<[f32; 2]>, f32)>,
    /// ploughed fields; hill tops where the chalk comes through
    #[serde(default)]
    furrows: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    chalk: Vec<Vec<[f32; 2]>>,
    /// straw that lies on boards: outline, or a line and its width
    #[serde(default)]
    chaff: Vec<(Vec<[f32; 2]>, f32)>,
    /// short grass full of fallen apples
    #[serde(default)]
    orchards: Vec<Vec<[f32; 2]>>,
    /// under a roof: x0 z0 x1 z1, 0 = boards, 1 = trodden straw; 2 = a bridge, planks laid across
    #[serde(default)]
    floors: Vec<(f32, f32, f32, f32, u8)>,
    /// where herds have gone: middle line and width of a band of short dry grass
    #[serde(default)]
    droves: Vec<(Vec<[f32; 2]>, f32)>,
    /// narrow paths on them: cattle go one behind the other
    #[serde(default)]
    tracks: Vec<(Vec<[f32; 2]>, f32)>,
    #[serde(default)]
    yards: Vec<[f32; 4]>,
    #[serde(default)]
    stubble: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    water: Vec<Vec<[f32; 2]>>,
    /// where one can wade
    #[serde(default)]
    shallows: Vec<[f32; 4]>,
    /// rows of flat stones: middle, length
    #[serde(default)]
    fords: Vec<[f32; 3]>,
    /// a beaten floor with a sun of straw: middle, radius
    #[serde(default)]
    threshing: Vec<[f32; 3]>,
    /// shade of clouds: where, and how much of it is in the sun
    #[serde(default)]
    suns: Vec<[f32; 5]>,
    /// foot, size, 1 = rowan (red), 0 = birch (gold), 2 = apple (green, full of fruit)
    #[serde(default)]
    trees: Vec<(f32, f32, f32, u8)>,
    /// a few last leaves on these
    #[serde(default)]
    bare: Vec<[f32; 2]>,
    /// from, to, height
    #[serde(default)]
    hedges: Vec<[f32; 5]>,
    #[serde(default)]
    walls: Vec<[f32; 5]>,
    /// things that throw shade: foot, radius, height
    #[serde(default)]
    heaps: Vec<[f32; 4]>,
    /// grass that grows round the foot of things: middle, radius
    #[serde(default)]
    feet: Vec<[f32; 3]>,
    /// where the wind sweeps leaves together
    #[serde(default)]
    swept: Vec<[f32; 2]>,
    /// long grass: middle, blades, spread, 1 = dry
    #[serde(default)]
    tufts: Vec<(f32, f32, u16, f32, u8)>,
}

impl Land {
    /// Ramp and level in a hurry.
    pub fn plain(&self, x: f32, z: f32) -> (u8, u8) {
        let on = |p: &Vec<[f32; 2]>| Layer::new("", p.clone(), None).off(x, z) < 0.0;
        if self.water.iter().any(on) {
            (self.tones.water, 76)
        } else if self.stubble.iter().any(on) {
            (self.tones.stubble, 96)
        } else {
            (self.tones.grass, 96)
        }
    }
}

/// Roughly normal, mean 0.
pub(super) fn gauss(r: &mut Dice, sd: f32) -> f32 {
    (r.unit() + r.unit() + r.unit() + r.unit() - 2.0) * 1.732 * sd
}
pub(super) fn one(r: &mut Dice, of: &[u8]) -> u8 {
    let i = (r.unit() * of.len() as f32) as usize;
    of.get(i.min(of.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0)
}
fn seeded(seed: u32, x: f32, z: f32, k: u32) -> Dice {
    Dice::new(seed, (x * 100.0) as i32, (z * 100.0) as i32, k)
}
/// Metres to the edge of a rectangle, negative inside.
pub(super) fn off_rect(r: &[f32; 4], x: f32, z: f32) -> f32 {
    let (dx, dz) = ((r[0] - x).max(x - r[2]), (r[1] - z).max(z - r[3]));
    if dx > 0.0 && dz > 0.0 {
        dx.hypot(dz)
    } else {
        dx.max(dz)
    }
}

struct Lobe {
    p: [f32; 3],
    r: f32,
    ramp: u8,
    lift: f32,
}
/// How high the lowest branches of a tree are, for a tree of size 1.
const STEM: f32 = 1.95;

/// The balls of leaves of a crown. The shade under it follows from the same ones.
fn crown(l: &Land, seed: u32, &(x, z, size, red): &(f32, f32, f32, u8)) -> Vec<Lobe> {
    let mut d = seeded(seed, x, z, 401);
    let row = red == 1;
    let fruit = red == 2;
    let r = if row {
        2.0
    } else if fruit {
        1.55
    } else {
        1.85
    } * size
        * d.range(0.94, 1.06);
    let ramp = if row {
        l.tones.leafred
    } else if fruit {
        l.tones.grass
    } else {
        l.tones.leafgold
    };
    let (h, n) = (
        if fruit { 1.55 } else { STEM } * size,
        if row { 15 } else { 13 },
    );
    let cy = h + r * 0.45;
    (0..n)
        .map(|k| {
            let a = k as f32 * 2.399 + d.range(-0.35, 0.35);
            let w = r * if row { 0.95 } else { 0.84 } * ((k as f32 + 0.35) / n as f32).sqrt();
            let up = (1.0 - (w / r).powi(2)) * r * if row { 0.70 } else { 0.90 };
            let y = cy + up - r * 0.18 + d.range(-0.13, 0.13) * r;
            let (px, pz) = (x + w * a.cos(), z + w * a.sin() * 0.85);
            Lobe {
                p: [px, y, pz],
                r: r * if row {
                    d.range(0.27, 0.38)
                } else {
                    d.range(0.30, 0.40)
                },
                ramp: match d.unit() {
                    u if u < 0.72 => ramp,
                    _ if fruit => l.tones.leafgold,
                    u if u < 0.86 => ramp,
                    _ => l.tones.grass,
                },
                lift: (y - cy) / r * 1.1 - (px - x) / r * 0.8 + d.range(-0.35, 0.35),
            }
        })
        .collect()
}

/// Cards of one square, packed: x z y u16, cell, ramp, level i8/16, class*8 + sway, phase, sub*2 + mirror.
pub(super) struct Bed {
    out: Vec<u8>,
    x0: f32,
    z0: f32,
}
/// Cards may lie this far outside of the square they belong to.
pub const OVER: f32 = 3.5;
impl Bed {
    pub(super) fn of(sx: i32, sz: i32) -> Self {
        Self {
            out: vec![],
            x0: sx as f32 * WIDE,
            z0: sz as f32 * DEEP,
        }
    }
    pub(super) fn done(self) -> Vec<u8> {
        self.out
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn card(
        &mut self,
        r: &mut Dice,
        [x, y, z]: [f32; 3],
        cell: u8,
        ramp: u8,
        lev: f32,
        (cls, sway, sub): (u8, u8, u8),
    ) {
        let u = |v: f32, wide: f32| (v / wide * 65535.0).round().clamp(0.0, 65535.0) as u16;
        for v in [
            u(x - self.x0 + OVER, WIDE + 2.0 * OVER),
            u(z - self.z0 + OVER, DEEP + 2.0 * OVER),
            u(y, 8.0),
        ] {
            self.out.extend(v.to_le_bytes());
        }
        let l = (lev * 16.0).round().clamp(-127.0, 127.0) as i8;
        self.out.extend([
            cell,
            ramp,
            l as u8,
            cls * 8 + sway,
            (r.unit() * 255.0) as u8,
            sub * 2 + u8::from(r.unit() < 0.5),
        ]);
    }
    /// A ball of leaves, light from the upper left, nothing on the side one never sees.
    fn lobe(&mut self, d: &mut Dice, l: &Lobe, cells: &[u8], sub: u8, (flat, gap): (f32, f32)) {
        const LIGHT: [f32; 3] = [-0.621, 0.661, 0.421];
        const EYE: [f32; 3] = [0.0, 0.64, 0.768];
        const YS: f32 = 1.2;
        let n = ((4.0 * PI * l.r * l.r / (gap * gap)) as usize).max(12);
        for i in 0..n {
            let i = i as f32 + 0.5;
            let ph = (1.0 - 2.0 * i / n as f32).acos();
            let th = PI * 3.236_068 * i;
            let v = [th.cos() * ph.sin(), ph.cos(), th.sin() * ph.sin()];
            let dot = |a: [f32; 3]| v[0] * a[0] + v[1] * a[1] + v[2] * a[2];
            if dot(EYE) < -0.05 {
                continue;
            }
            let at = |k: f32, up: f32| {
                [
                    l.p[0] + v[0] * l.r * k,
                    l.p[1] + v[1] * l.r * k * flat / YS * up,
                    l.p[2] + v[2] * l.r * k,
                ]
            };
            if d.unit() < 0.8 {
                let c = one(d, cells);
                self.card(
                    d,
                    at(0.70, 1.0),
                    c,
                    l.ramp,
                    -2.4 + l.lift * 0.3,
                    (2, 0, sub),
                );
            }
            let p = at(1.0 + gauss(d, 0.05), 1.05);
            let lev = -1.0 + 3.0 * dot(LIGHT) + l.lift * 0.8 + gauss(d, 0.15);
            let sway = u8::from(d.unit() < 0.6);
            let c = one(d, cells);
            self.card(d, p, c, l.ramp, lev, (2, sway, sub));
        }
    }
}

impl Painter {
    /// Ground and sun of a square with its margins, as one canvas: the sun in the last bit of the wetness.
    #[cfg(test)]
    pub(super) fn by_day(&self, l: &Land, sx: i32, sz: i32) -> Canvas<'_> {
        let mut c = self.blank(sx, sz);
        c.fields(l, sx, sz);
        for (w, s) in c.sunlight(l).iter().enumerate() {
            c.wet[w] = c.wet[w] & 254 | u8::from(*s);
        }
        c
    }
    /// Meadows and what grows on them.
    pub(super) fn paint_land(&self, l: &Land, sx: i32, sz: i32) -> Painted {
        let mut c = self.blank(sx, sz);
        let wd = c.fields(l, sx, sz);
        let sun = c.sunlight(l);
        let cards = c.plants(l, sx, sz, &wd);
        let mut floor = Vec::with_capacity(W * H * 4);
        for j in M..M + H {
            for (k, sun) in sun.iter().enumerate().skip(j * BW + M).take(W) {
                floor.extend(c.pixel(k));
                floor.push(if *sun { 255 } else { 0 });
            }
        }
        Painted {
            floor,
            air: self.air(&c, sx, sz),
            cards,
            tide: vec![],
        }
    }
}

const LEAF: [&[&[u8]]; 6] = [
    &[b"55", b"4 "],
    &[b"5 ", b"44"],
    &[b"555", b" 4 "],
    &[b"5", b"4"],
    &[b"54"],
    &[b" 5", b"54"],
];
const TUFT: [&[&[u8]]; 7] = [
    &[b"3 3", b" 2 "],
    &[b"3  3", b"23 2", b" 21 "],
    &[b" 3 ", b"32 ", b" 21"],
    &[b"3   3", b"23 32", b" 212 "],
    &[b"3", b"2", b"1"],
    &[b"33"],
    &[b"3 3", b"121"],
];

impl Canvas<'_> {
    /// Metres from something, worked out on a coarse grid and drawn soft over the canvas.
    pub(super) fn wide(&self, f: impl Fn(f32, f32) -> f32) -> Vec<f32> {
        // (it divides a square both ways, or neighbours would work with other points)
        const STEP: usize = 4;
        let (nw, nh) = (BW / STEP + 2, BH / STEP + 2);
        let grid: Vec<f32> = (0..nw * nh)
            .map(|q| f(self.x(q % nw * STEP), self.z(q / nw * STEP)))
            .collect();
        let mut out = Vec::with_capacity(BW * BH);
        for j in 0..BH {
            let (b, v) = (j / STEP, (j % STEP) as f32 / STEP as f32);
            let row: Vec<f32> = (0..nw)
                .map(|a| {
                    let (p, q) = (grid[b * nw + a], grid[(b + 1) * nw + a]);
                    p + (q - p) * v
                })
                .collect();
            out.extend((0..BW).map(|i| {
                let (a, u) = (i / STEP, (i % STEP) as f32 / STEP as f32);
                row[a] + (row[a + 1] - row[a]) * u
            }));
        }
        out
    }
    /// Of a line with a thickness only what lies within `reach` metres of its edge from anywhere on this canvas: a lane goes
    /// through the whole map in a hundred short pieces, and each place asks all of them.
    fn nearby(&self, mut line: Layer, reach: f32) -> Layer {
        // (`wide` works a few pixels beyond the edge)
        let to = [self.x(BW - 1) + 0.5, self.z(BH - 1) + 0.5];
        line.keep_near([self.x(0), self.z(0)], to, reach);
        line
    }
    pub(super) fn more(&self, sc: f32, k: u32, octaves: u32) -> Vec<f32> {
        noise(
            self.gx,
            self.gy,
            sc,
            self.p.recipe.seed ^ (k * 0x1357),
            octaves,
        )
    }
    fn here(&self, x: f32, z: f32, more: f32) -> bool {
        x > self.x(0) - more
            && x < self.x(BW - 1) + more
            && z > self.z(0) - more
            && z < self.z(BH - 1) + more
    }
    fn stamp(
        &mut self,
        x: i32,
        y: i32,
        rows: &[&[u8]],
        ramp: Option<u8>,
        f: impl Fn(f32, f32) -> f32,
    ) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, c) in row.iter().enumerate() {
                let (i, j) = (x + dx as i32, y + dy as i32);
                if *c == b' ' || i < 0 || j < 0 || i >= BW as i32 || j >= BH as i32 {
                    continue;
                }
                let k = j as usize * BW + i as usize;
                // (nothing lies on the water, and grass grows only on grass)
                if self.wet[k] == 255 || (ramp.is_none() && self.ramp[k] != self.tone_grass) {
                    continue;
                }
                self.lev[k] = f(self.lev[k], f32::from(c - b'0'));
                if let Some(r) = ramp {
                    self.ramp[k] = r;
                    self.wet[k] = 0;
                }
            }
        }
    }
    fn leaf(&mut self, d: &mut Dice, x: f32, z: f32, ramp: u8, more: f32) {
        let form = LEAF[(d.unit() * 6.0) as usize % 6];
        self.stamp(self.i(x), self.j(z), form, Some(ramp), |_, c| {
            c - 1.0 + more
        });
    }
    /// A heap of leaves, dense in the middle.
    fn drift(&mut self, d: &mut Dice, [x, z, rx, rz]: [f32; 4], ramp: u8, straw: u8, n: usize) {
        for _ in 0..n {
            let a = d.unit() * TAU;
            let w = d.unit().sqrt() * d.range(0.55, 1.15);
            let r = if d.unit() < 0.8 { ramp } else { straw };
            let more = ((d.unit() * 4.0).floor() - 2.0) * 0.8;
            self.leaf(d, x + rx * w * a.cos(), z + rz * w * a.sin(), r, more);
        }
    }

    /// The floor; gives back how far each place is from the bank, positive in the water.
    fn fields(&mut self, l: &Land, sx: i32, sz: i32) -> Vec<f32> {
        let t = &l.tones;
        let seed = self.p.recipe.seed;
        self.tone_grass = t.grass;
        let n = BW * BH;
        let (x0, z0, x1, z1) = (self.x(0), self.z(0), self.x(BW - 1), self.z(BH - 1));
        let touches = |line: &[[f32; 2]], more: f32| {
            let of = |i: usize, s: f32| line.iter().map(|p| p[i] * s).fold(f32::MIN, f32::max) * s;
            of(0, -1.0) - more < x1
                && of(0, 1.0) + more > x0
                && of(1, -1.0) - more < z1
                && of(1, 1.0) + more > z0
        };
        for k in 0..n {
            self.ramp[k] = t.grass;
            let g = 2.9 + (self.n1[k] - 0.5) * 4.6 + (self.n2[k] - 0.5) * 2.0;
            self.lev[k] = (g + 0.5).floor().clamp(1.6, 4.6);
        }
        let herd = self.herds(l);
        for (k, d) in herd.iter().enumerate() {
            // cropped, paler towards the middle, with bare patches worn into it
            let on = -d + (self.n2[k] - 0.5) * 1.4 + (self.n3[k] - 0.5) * 0.4;
            if on > 0.0 {
                let up = (on * 0.6).min(0.9);
                self.lev[k] = (self.lev[k] * 0.45 + 1.7 + up).round().clamp(2.0, 4.0);
                if self.n3[k] > 0.72 && on > 0.35 {
                    self.ramp[k] = t.stubble;
                    self.lev[k] -= 0.6;
                }
            }
        }
        // ways that somebody has trodden, and yards
        let ways: Vec<Layer> = l
            .ways
            .iter()
            .filter(|w| touches(&w.0, w.1 * 0.5 + 2.0))
            .map(|w| self.nearby(Layer::new("earth", w.0.clone(), Some(w.1)), 9.0))
            .collect();
        // metres from the middle of the next lane that carts have used
        let half: Vec<(&Layer, f32)> = l
            .ways
            .iter()
            .filter(|w| touches(&w.0, w.1 * 0.5 + 2.0))
            .zip(&ways)
            .filter(|(w, _)| w.0.len() > 1 && w.1 < 7.0)
            .map(|(w, of)| (of, w.1 * 0.5))
            .collect();
        let lane = self.wide(|x, z| {
            half.iter()
                .map(|(w, h)| w.off(x, z) + h)
                .fold(9.0, f32::min)
        });
        // where a second lane comes in, or this one ends, all wheels go their own way
        let meet = self.wide(|x, z| {
            let (mut one, mut two) = (9.0f32, 9.0f32);
            for (w, h) in &half {
                let d = w.off(x, z) + h;
                let end = |p: &[f32; 2]| (p[0] - x).hypot(p[1] - z) - 0.9;
                let ends = [w.line.first(), w.line.last()];
                two = ends.into_iter().flatten().map(end).fold(two, f32::min);
                if d < one {
                    two = two.min(one);
                    one = d;
                } else {
                    two = two.min(d);
                }
            }
            two
        });
        let way = self.wide(|x, z| ways.iter().map(|w| w.off(x, z)).fold(9.0, f32::min));
        let mut earth: Vec<bool> = (0..n)
            .map(|k| way[k] < (self.n2[k] - 0.5) * 1.3 + (self.n3[k] - 0.5) * 0.5)
            .collect();
        let paths: Vec<Layer> = l
            .tracks
            .iter()
            .filter(|w| touches(&w.0, 2.0))
            .map(|w| self.nearby(Layer::new("earth", w.0.clone(), Some(w.1)), 9.0))
            .collect();
        // a drove is one broad band: worn bare in the middle, thin grass towards its sides
        let bands: Vec<(Layer, f32)> = l
            .droves
            .iter()
            .filter(|w| touches(&w.0, w.1 * 0.5 + 2.0))
            .map(|w| {
                // (nothing asks for more than the half of its width)
                let all = Layer::new("drove", w.0.clone(), Some(w.1));
                (self.nearby(all, w.1 * 0.5 + 1.0), w.1 * 0.5)
            })
            .collect();
        if !bands.is_empty() {
            let q = self.wide(|x, z| {
                let of = bands.iter().map(|(w, h)| (w.off(x, z) + h) / h);
                of.fold(9.0, f32::min)
            });
            let slow = self.more(190.0, 25, 2);
            for (k, e) in earth.iter_mut().enumerate() {
                *e |= q[k] < 0.60 + (slow[k] - 0.5) * 0.7 + (self.n3[k] - 0.5) * 0.07;
            }
        }
        // metres from the next rut that goes along with it
        let rut = if paths.is_empty() {
            vec![9.0; n]
        } else {
            self.wide(|x, z| paths.iter().map(|w| w.off(x, z)).fold(9.0, f32::min))
        };
        for r in &l.yards {
            for j in 0..BH {
                for i in 0..BW {
                    let k = j * BW + i;
                    let edge = 0.4 + (self.n2[k] - 0.5) * 2.4 + (self.n3[k] - 0.5) * 0.4;
                    earth[k] |= off_rect(r, self.x(i), self.z(j)) < edge
                        && self.s[k] > 0.25 + (self.n2[k] - 0.5) * 1.6;
                }
            }
        }
        // between the wheels the grass has been left alone, here and there
        let crown = self.more(170.0, 27, 2);
        clean(&mut earth, 13, 5);
        // trodden earth: two broad tones, calm enough to fight on; what tells of its use are the ruts
        let grain = self.more(7.0, 23, 1);
        for k in 0..n {
            if earth[k] {
                self.ramp[k] = t.earth;
                let broad = self.n1[k] + (self.n2[k] - 0.5) * 0.35;
                let mut lev: f32 = match broad {
                    b if b > 0.64 => 4.0,
                    b if b < 0.33 => 2.6,
                    _ => 3.3,
                };
                let off = if meet[k] < 1.9 {
                    9.0
                } else {
                    lane[k] - 0.74 + (self.n2[k] - 0.5) * 0.22
                };
                let deep = rut[k] + (self.n2[k] - 0.5) * 0.16;
                let kept = self.n2[k] + crown[k] * 0.5 > 0.50;
                if kept && (off.abs() < 0.085 || deep < 0.0) {
                    lev -= 1.1;
                } else if kept && ((off > 0.0 && off < 0.15) || deep < 0.035) {
                    lev += 0.8;
                }
                if grain[k] > 0.80 {
                    lev -= 1.0;
                }
                self.lev[k] = lev.clamp(1.4, 5.0);
            }
        }
        // stubble: drills that follow the plough, bands of cut straw
        let field: Vec<Layer> = l
            .stubble
            .iter()
            .filter(|p| touches(p, 1.0))
            .map(|p| Layer::new("stubble", p.clone(), None))
            .collect();
        if !field.is_empty() {
            let weeds = self.more(64.0, 29, 3);
            let d = self.wide(|x, z| field.iter().map(|w| w.off(x, z)).fold(9.0, f32::min));
            for j in 0..BH {
                let z = self.z(j);
                for i in 0..BW {
                    let k = j * BW + i;
                    if earth[k] || d[k] > (self.n2[k] - 0.5) * 0.9 + (self.n3[k] - 0.5) * 0.5 {
                        continue;
                    }
                    let x = self.x(i);
                    let row = Row::at(x, z);
                    let along = ((x * row.dir.1 - z * row.dir.0) * 2.2).floor() as i32;
                    let turn = row.px.floor() as i32 + along;
                    // up the field and down again: every other swathe lies the other way
                    let swathe = 0.35 - 0.7 * f32::from(turn.div_euclid(98) % 2 != 0);
                    let l0 = match turn.rem_euclid(7) {
                        0 => 2.4,
                        1 | 2 => 3.4,
                        3 | 4 => 3.9,
                        _ => 3.0,
                    };
                    let bright = if self.n3[k] > 0.62 { 0.4 } else { 0.0 };
                    let soil = self.n3[k] < 0.26 || (row.edge < 0.10 + self.n3[k] * 0.35);
                    if weeds[k] + (self.n3[k] - 0.5) * 0.12 > 0.67 {
                        // the grass comes back first
                        continue;
                    }
                    self.ramp[k] = if soil { t.earth } else { t.stubble };
                    self.lev[k] = if soil {
                        2.6
                    } else {
                        (l0 + (self.n1[k] - 0.5) * 1.4 + bright + swathe).clamp(1.0, 5.6)
                    };
                }
            }
        }
        self.turf(&earth, t.grass);
        // between the wheels it is left alone, in long strips that no edge sets off; and the ruts go on
        // where the band is green
        for k in 0..n {
            let strip = lane[k] < 0.33 + (self.n3[k] - 0.5) * 0.34 - (1.9 - meet[k]).max(0.0);
            if earth[k] && strip && crown[k] + (self.n3[k] - 0.5) * 0.2 > 0.52 {
                self.ramp[k] = t.grass;
                self.lev[k] = 2.7 + (self.n2[k] - 0.5) * 1.8;
            } else if !earth[k] && self.ramp[k] == t.grass && rut[k] < 0.0 {
                self.lev[k] = (self.lev[k] - 1.1).max(1.4);
            }
        }
        self.ploughed(l, &earth);
        // tufts drawn into the meadow
        let dens = self.more(40.0, 7, 2);
        for (a, b) in round(sx, sz) {
            let mut r = Dice::new(seed, a, b, 410);
            for _ in 0..W * H / 70 {
                let (x, z) = ((a as f32 + r.unit()) * WIDE, (b as f32 + r.unit()) * DEEP);
                let (form, low) = (TUFT[(r.unit() * 7.0) as usize % 7], r.unit() > 0.8);
                let (i, j) = (self.i(x), self.j(z));
                if i < 0 || j < 0 || i >= BW as i32 || j >= BH as i32 {
                    continue;
                }
                let k = j as usize * BW + i as usize;
                if self.ramp[k] == t.grass && dens[k] > 0.42 {
                    let base = self.lev[k] - if low { 1.0 } else { 0.0 };
                    self.stamp(i, j, form, None, |_, c| (base + c - 2.0).clamp(0.6, 5.8));
                }
            }
            // pebbles
            for _ in 0..W * H / 900 {
                let (x, z) = ((a as f32 + r.unit()) * WIDE, (b as f32 + r.unit()) * DEEP);
                let w = 2 + (r.unit() * 3.0) as i32;
                let (i, j) = (self.i(x), self.j(z));
                if i < 0 || j < 0 || i + w >= BW as i32 || j + 2 >= BH as i32 {
                    continue;
                }
                let k = j as usize * BW + i as usize;
                if earth[k] && self.ramp[k] == t.earth && earth[k + BW + w as usize] {
                    let l = self.lev[k];
                    for q in 0..w as usize {
                        self.lev[k + q] = (l + 1.3).min(6.0);
                        self.lev[k + BW + q] = (l - 2.0).max(0.3);
                    }
                }
            }
        }
        // stones the wheels have thrown aside, mostly along the edge
        for (a, b) in round(sx, sz) {
            let mut r = Dice::new(seed, a, b, 433);
            for _ in 0..(WIDE * DEEP * 1.1) as usize {
                let (x, z) = ((a as f32 + r.unit()) * WIDE, (b as f32 + r.unit()) * DEEP);
                let (w, u) = (r.range(0.035, 0.10), r.unit());
                let (i, j) = (self.i(x), self.j(z));
                if i < 0 || j < 0 || i >= BW as i32 || j >= BH as i32 {
                    continue;
                }
                let k = j as usize * BW + i as usize;
                let rut = (lane[k] - 0.74).abs() < 0.2;
                if earth[k] && !rut && (way[k] > -0.55 || u < 0.16) {
                    self.pebble([x, z, w, w * 0.75], 2.2, t.stone, [5.2, 4.0, 1.8]);
                }
            }
        }
        for r in &l.yards {
            self.worn(r, &earth, t.stone);
        }
        for r in &l.threshing {
            self.sun_of_straw(r, t);
        }
        let wd = self.brook(l, sx, sz);
        self.fallen(l, sx, sz);
        for f in &l.floors {
            self.indoors(f, t);
        }
        self.chaff(l);
        wd
    }
    /// Ridge and furrow, turned over last week and never harrowed; and chalk that shows through thin grass.
    fn ploughed(&mut self, l: &Land, earth: &[bool]) {
        let t = &l.tones;
        let off = |all: &[Vec<[f32; 2]>], s: &Self| -> Option<Vec<f32>> {
            let near = |p: &&Vec<[f32; 2]>| {
                let x = p.iter().map(|q| q[0]);
                let z = p.iter().map(|q| q[1]);
                x.clone().fold(f32::MAX, f32::min) - 1.5 < s.x(BW - 1)
                    && x.fold(f32::MIN, f32::max) + 1.5 > s.x(0)
                    && z.clone().fold(f32::MAX, f32::min) - 1.5 < s.z(BH - 1)
                    && z.fold(f32::MIN, f32::max) + 1.5 > s.z(0)
            };
            let of: Vec<Layer> = all
                .iter()
                .filter(near)
                .map(|p| Layer::new("field", p.clone(), None))
                .collect();
            (!of.is_empty())
                .then(|| s.wide(|x, z| of.iter().map(|w| w.off(x, z)).fold(9.0, f32::min)))
        };
        if let Some(d) = off(&l.furrows, self) {
            let weeds = self.more(58.0, 31, 3);
            for j in 0..BH {
                let (gy, z) = (self.gy + j as i32, self.z(j));
                for i in 0..BW {
                    let k = j * BW + i;
                    let rag = (self.n2[k] - 0.5) * 1.4 + (self.n3[k] - 0.5) * 0.5;
                    if earth[k] || d[k] > rag - 0.4 {
                        continue;
                    }
                    // the plough went along the slope, and round every stone
                    let x = self.x(i);
                    let gy = gy + bow(x, z);
                    if weeds[k] + (self.n3[k] - 0.5) * 0.10 > 0.69 {
                        continue;
                    }
                    let own = gy.div_euclid(12) as f32 * 1.7;
                    // a water furrow between two lands
                    let land = gy.div_euclid(12).rem_euclid(9);
                    let bow = 1.3 * (x * 0.23 + own * 0.1).sin() + 0.8 * (x * 0.9 + own).sin();
                    let row = (gy + bow.round() as i32).rem_euclid(12);
                    let lump = self.n3[k] > 0.60;
                    self.ramp[k] = t.furrow;
                    let up = if land < 4 { 0.35 } else { -0.25 };
                    self.lev[k] = up
                        + match row {
                            _ if land == 0 && row > 6 => 0.5,
                            0 => 0.7,
                            1 | 2 => 1.5,
                            3 | 4 if lump => 5.0,
                            3 | 4 => 4.2,
                            5..=7 if lump => 4.3,
                            5..=7 => 3.4,
                            _ if lump => 3.2,
                            _ => 2.5,
                        };
                    // stubble that was not turned under
                    if self.n3[k] > 0.80 && row > 4 {
                        self.ramp[k] = t.stubble;
                    }
                }
            }
        }
        if let Some(d) = off(&l.chalk, self) {
            let thin = self.more(86.0, 91, 3);
            for k in 0..BW * BH {
                let more = (-d[k] / 9.0).clamp(0.0, 1.0);
                let bare = thin[k] + (self.n3[k] - 0.5) * 0.16 > 0.79 - 0.15 * more;
                if d[k] < 0.0 && bare && self.ramp[k] != t.stubble {
                    self.ramp[k] = t.chalk;
                    self.lev[k] = (3.4 + (self.n1[k] - 0.5) * 2.4 - f32::from(self.n3[k] < 0.24))
                        .clamp(1.2, 5.2);
                }
            }
        }
    }
    /// Loose straw over boards, thin at its edges; it burns like stubble.
    fn chaff(&mut self, l: &Land) {
        let t = &l.tones;
        let of: Vec<Layer> = l
            .chaff
            .iter()
            .map(|(p, w)| Layer::new("chaff", p.clone(), (*w > 0.0).then_some(*w)))
            .filter(|w| {
                w.lo[0] - 2.0 < self.x(BW - 1)
                    && w.lo[1] - 2.0 < self.z(BH - 1)
                    && w.hi[0] + 2.0 > self.x(0)
                    && w.hi[1] + 2.0 > self.z(0)
            })
            .collect();
        if of.is_empty() {
            return;
        }
        let d = self.wide(|x, z| of.iter().map(|w| w.off(x, z)).fold(9.0, f32::min));
        let seed = self.p.recipe.seed;
        let heaps = self.more(30.0, 95, 2);
        for j in 0..BH {
            let gy = self.gy + j as i32;
            for i in 0..BW {
                let k = j * BW + i;
                let edge = d[k] + (self.n2[k] - 0.5) * 2.2;
                let stalk = Dice::new(seed, (self.gx + i as i32).div_euclid(8), gy, 477).unit();
                if edge > 0.9 || (edge > -0.5 && stalk < 0.45 + 0.4 * (edge + 0.5)) {
                    continue;
                }
                let up = (heaps[k] - 0.5) * 3.2;
                self.ramp[k] = if stalk > 0.80 || heaps[k] > 0.66 {
                    t.straw
                } else {
                    t.stubble
                };
                self.lev[k] = (3.3 + up + (stalk - 0.5) * 2.2 + (self.n1[k] - 0.5)).clamp(1.2, 5.4);
            }
        }
    }
    /// Boards that feet have worn pale, or straw on beaten earth.
    fn indoors(&mut self, &(x0, z0, x1, z1, kind): &(f32, f32, f32, f32, u8), t: &Tones) {
        const BOARD: i32 = 9;
        let Some((xs, ys)) = self.part(x0, z0, x1, z1) else {
            return;
        };
        let seed = self.p.recipe.seed;
        for j in ys {
            let gy = self.gy + j as i32;
            let (row, down) = (gy.div_euclid(BOARD), gy.rem_euclid(BOARD));
            let shift = (Dice::new(seed, row, 0, 470).unit() * 120.0) as i32;
            for i in xs.clone() {
                let k = j * BW + i;
                let gx = self.gx + i as i32 + shift;
                if kind == 1 {
                    let straw = self.n3[k] * 0.6 + self.n2[k] * 0.7 > 0.68;
                    let stalk = Dice::new(seed, gx.div_euclid(9), gy, 473).unit();
                    self.ramp[k] = match straw {
                        true if stalk > 0.82 => t.straw,
                        true => t.stubble,
                        _ => t.earth,
                    };
                    let lines = stalk * 2.0 - 1.0;
                    self.lev[k] = if straw {
                        (2.6 + lines + (self.n1[k] - 0.5) * 2.0).clamp(1.4, 4.4)
                    } else {
                        (2.6 + (self.n1[k] - 0.5) * 2.4).clamp(1.6, 3.8)
                    };
                    continue;
                }
                if kind == 2 {
                    // planks across, worn in the middle, grey at the ends; a beam along either side
                    const WIDE_: i32 = 15;
                    let gx = self.gx + i as i32;
                    let (n, over) = (gx.div_euclid(WIDE_), gx.rem_euclid(WIDE_));
                    let mut d = Dice::new(seed, n, 7, 474);
                    let tone = d.unit() * 1.5;
                    let z = self.z(j);
                    let rim = (z - z0).min(z1 - z);
                    let short = d.range(0.0, 0.10);
                    if rim < short {
                        continue;
                    }
                    let grain = Dice::new(seed, gx, gy.div_euclid(9), 475).unit();
                    self.ramp[k] = t.wood;
                    self.wet[k] = 0;
                    self.lev[k] = if over == 0 {
                        0.6
                    } else if (0.22..0.30).contains(&rim) && (over == 4 || over == 11) {
                        1.0
                    } else if (0.34..0.38).contains(&rim) {
                        1.4
                    } else {
                        let up = if over == 1 { 0.7 } else { 0.0 };
                        let dark = if grain > 0.86 { 0.9 } else { 0.0 };
                        let worn = if rim > 1.0 { 0.6 } else { 0.0 };
                        (2.7 + tone + up + worn - dark + (self.n1[k] - 0.5) * 1.4).clamp(1.6, 5.6)
                    };
                    continue;
                }
                let (one, along) = (gx.div_euclid(120), gx.rem_euclid(120));
                let mut d = Dice::new(seed, one, row, 471);
                let tone = d.unit() * 1.3;
                let grain = Dice::new(seed, gx.div_euclid(11), gy, 472).unit();
                let nail = (along == 3 || along == 116) && (down == 3 || down == 6);
                self.ramp[k] = t.wood;
                self.lev[k] = if down == 0 || along == 0 {
                    0.8
                } else if nail {
                    1.4
                } else {
                    let up = if down == 1 { 0.7 } else { 0.0 };
                    let dark = if grain > 0.86 { 0.9 } else { 0.0 };
                    (2.9 + tone + up - dark + (self.n1[k] - 0.5) * 1.4).clamp(1.8, 5.4)
                };
            }
        }
    }

    /// Metres to the nearest drove, negative on it.
    fn herds(&self, l: &Land) -> Vec<f32> {
        let near: Vec<Layer> = l
            .droves
            .iter()
            .filter(|w| {
                let of =
                    |i: usize, s: f32| w.0.iter().map(|p| p[i] * s).fold(f32::MIN, f32::max) * s;
                let more = w.1 * 0.5 + 2.0;
                of(0, -1.0) - more < self.x(BW - 1)
                    && of(0, 1.0) + more > self.x(0)
                    && of(1, -1.0) - more < self.z(BH - 1)
                    && of(1, 1.0) + more > self.z(0)
            })
            .map(|w| self.nearby(Layer::new("drove", w.0.clone(), Some(w.1)), 9.0))
            .collect();
        if near.is_empty() {
            return vec![9.0; BW * BH];
        }
        self.wide(|x, z| near.iter().map(|w| w.off(x, z)).fold(9.0, f32::min))
    }

    /// The turf hangs over the edge of the way, and throws a line of shade on it.
    fn turf(&mut self, earth: &[bool], grass: u8) {
        let seed = self.p.recipe.seed;
        let mut bare = earth.to_vec();
        for j in 2..BH - 6 {
            for i in 1..BW - 2 {
                let k = j * BW + i;
                let edge =
                    earth[k] && !(earth[k - 1] && earth[k + 1] && earth[k - BW] && earth[k + BW]);
                let h = hash(seed, self.gx + i as i32, self.gy + j as i32, 411);
                if !edge || !h.is_multiple_of(3) {
                    continue;
                }
                let north = !earth[k - 2 * BW];
                let long = if north { 2 + (h >> 8) as usize % 3 } else { 1 };
                for q in 0..long {
                    for a in [k + q * BW, k + q * BW + 1] {
                        bare[a] = false;
                        self.ramp[a] = grass;
                        self.lev[a] = 2.4;
                    }
                }
            }
        }
        for k in 3 * BW..BW * BH {
            if bare[k] && (1..4).any(|q| !bare[k - q * BW]) {
                self.lev[k] = (self.lev[k] - 1.5).max(0.6);
            }
        }
    }
    /// Cobbles that show through the mud of a yard.
    fn worn(&mut self, r: &[f32; 4], earth: &[bool], stone: u8) {
        let mut row = 0;
        loop {
            let z = r[1] + row as f32 * 0.41;
            row += 1;
            if z > r[3] || z > self.z(BH - 1) {
                return;
            }
            if z < self.z(0) - 0.6 {
                continue;
            }
            let mut d = Dice::new(self.p.recipe.seed, row, (r[0] * 10.0) as i32, 412);
            let mut x = r[0] + d.range(0.0, 0.3);
            while x < r[2] {
                let (w, dz, h) = (
                    d.range(0.30, 0.66),
                    d.range(-0.05, 0.05),
                    d.range(0.30, 0.38),
                );
                let l = d.pick(&[2.2, 3.0, 3.0, 3.7]);
                let left = x;
                x += w;
                let Some((xs, ys)) = self.part(left, z + dz, left + w - 0.04, z + dz + h) else {
                    continue;
                };
                let (mx, mz) = (left + w * 0.5, z + dz + h * 0.5);
                // (asked in its middle: its near end may lie beyond this canvas, and the neighbour has to say the same)
                let ci = self.i(mx).clamp(0, BW as i32 - 1) as usize;
                let cj = self.j(mz).clamp(0, BH as i32 - 1) as usize;
                let k = cj * BW + ci;
                if !earth[k] || self.n1[k] + 0.4 * (self.n2[k] - 0.5) <= 0.50 {
                    continue;
                }
                for j in ys {
                    for i in xs.clone() {
                        let (u, v) = (
                            ((self.x(i) - mx) / (w * 0.5 - 0.02)).abs(),
                            (self.z(j) - mz) / (h * 0.5),
                        );
                        if u.powf(3.2) + v.abs().powf(3.2) < 1.0 {
                            let k = j * BW + i;
                            let edge = if v < -0.62 {
                                1.3
                            } else if v > 0.55 {
                                -1.4
                            } else {
                                0.0
                            };
                            self.ramp[k] = stone;
                            self.lev[k] = l + edge;
                        }
                    }
                }
            }
        }
    }
    /// A beaten floor inside a plait of straw, a sun laid in the middle, tracks of old fires.
    fn sun_of_straw(&mut self, &[mx, mz, big]: &[f32; 3], t: &Tones) {
        let far = big + 1.0;
        let Some((xs, ys)) = self.part(mx - far, mz - far, mx + far, mz + far) else {
            return;
        };
        for j in ys {
            for i in xs.clone() {
                let k = j * BW + i;
                let (n1, n2, n3) = (self.n1[k], self.n2[k], self.n3[k]);
                let (dx, dz) = (self.x(i) - mx, self.z(j) - mz);
                let rad = dx.hypot(dz) + (n2 - 0.5) * 0.22;
                let an = dz.atan2(dx);
                if rad > big + 0.5 {
                    continue;
                }
                let crack = (rad * 0.8 + (n1 - 0.5) * 0.9).rem_euclid(1.0) < 0.12 && n2 > 0.52;
                let mut ramp = t.earth;
                let mut l = 3.6 + (n1 - 0.5) * 2.4 - if crack { 0.9 } else { 0.0 };
                // scorched furrows run in from the rim
                for a in [0.35f32, 1.75, 2.9, 4.4, 5.3] {
                    let u = dx * a.cos() + dz * a.sin();
                    let w = -dx * a.sin() + dz * a.cos() + 0.5 * (u * 0.5 + a).sin();
                    let cut = ((w * 2.6).rem_euclid(1.0) - 0.5).abs() * 2.0;
                    if u > 3.6 + a
                        && u < big * 0.93
                        && w.abs() < 0.72 + (n2 - 0.5) * 0.7
                        && (cut < 0.55 || n3 > 0.6)
                    {
                        ramp = t.char;
                        l = if cut < 0.3 {
                            1.0
                        } else if n3 > 0.55 {
                            3.4
                        } else {
                            2.3
                        };
                    }
                }
                if (n3 > 0.62 && rad > big * 0.70) || n3 > 0.80 {
                    ramp = t.straw;
                    l = 2.4 + (n2 - 0.5) * 3.0;
                }
                let mut plait = |r0: f32, w: f32, n: f32| {
                    let v = ((rad - r0) / w).abs();
                    if v < 1.0 && n3 < 0.86 {
                        let seg = ((an + PI) / TAU * n + v * 0.5).rem_euclid(1.0);
                        let tone = match seg {
                            s if s < 0.16 => 0.8,
                            s if s < 0.45 => 4.9,
                            s if s < 0.75 => 3.8,
                            _ => 2.7,
                        };
                        ramp = t.straw;
                        l = tone - if v > 0.55 { 1.2 } else { 0.0 };
                    } else if (1.0..1.16).contains(&v) {
                        l = l.min(1.0);
                    }
                };
                plait(big - 0.3, 0.34, 150.0);
                plait(big * 0.52, 0.20, 90.0);
                // long and short sheaves in turn
                for q in 0..16 {
                    let a = TAU * q as f32 / 16.0;
                    let long = if q % 2 == 0 { 5.2 } else { 3.6 };
                    let u = dx * a.cos() + dz * a.sin();
                    if u <= 1.75 || u >= long {
                        continue;
                    }
                    let w = -dx * a.sin() + dz * a.cos();
                    let wide =
                        0.40 * (((u - 1.75) / (long - 1.75)) * PI).sin().max(0.0).powf(0.7) + 0.03;
                    if w.abs() < wide && n3 < 0.80 {
                        ramp = if q % 2 == 0 { t.straw } else { t.leafgold };
                        l = [2.0, 4.8, 3.6, 3.0]
                            [((w * 13.0 + (n2 - 0.5) * 3.0).floor() as i32).rem_euclid(4) as usize];
                    } else if w.abs() < wide + 0.05 {
                        l = l.min(1.2);
                    }
                }
                let mut plait = |r0: f32, w: f32, n: f32| {
                    let v = ((rad - r0) / w).abs();
                    if v < 1.0 {
                        let seg = ((an + PI) / TAU * n + v * 0.5).rem_euclid(1.0);
                        let tone = if seg < 0.16 {
                            0.8
                        } else if seg < 0.45 {
                            4.9
                        } else if seg < 0.75 {
                            3.8
                        } else {
                            2.7
                        };
                        ramp = t.straw;
                        l = tone - if v > 0.55 { 1.2 } else { 0.0 };
                    }
                };
                plait(1.45, 0.22, 40.0);
                if rad < 1.0 && n3 < 0.8 {
                    ramp = t.red;
                    l = if (an * 3.0 + rad * 4.0).rem_euclid(1.0) < 0.3 {
                        2.0
                    } else if rad < 0.45 {
                        4.6
                    } else {
                        3.4
                    };
                }
                self.ramp[k] = ramp;
                self.lev[k] = l;
            }
        }
    }
    /// A stony bed with clear water over it.
    fn brook(&mut self, l: &Land, sx: i32, sz: i32) -> Vec<f32> {
        let t = &l.tones;
        let seed = self.p.recipe.seed;
        let water: Vec<Layer> = l
            .water
            .iter()
            .map(|p| Layer::new("water", p.clone(), None))
            .collect();
        let shallow = |x: f32, z: f32| {
            l.shallows
                .iter()
                .map(|r| off_rect(r, x, z))
                .fold(9.0, f32::min)
        };
        let near = |w: &Layer| {
            w.lo[0] - 3.0 < self.x(BW - 1)
                && w.lo[1] - 3.0 < self.z(BH - 1)
                && w.hi[0] + 3.0 > self.x(0)
                && w.hi[1] + 3.0 > self.z(0)
        };
        let ford = l.shallows.iter().any(|r| {
            r[0] - 3.0 < self.x(BW - 1)
                && r[1] - 3.0 < self.z(BH - 1)
                && r[2] + 3.0 > self.x(0)
                && r[3] + 3.0 > self.z(0)
        });
        if !ford && !water.iter().any(near) {
            return vec![-9.0; BW * BH];
        }
        let mut wd = self.wide(|x, z| {
            -water
                .iter()
                .map(|w| w.off(x, z))
                .fold(shallow(x, z), f32::min)
        });
        let sh = self.wide(|x, z| (0.5 - shallow(x, z) / 1.8).clamp(0.0, 1.0));
        let cloud = self.more(34.0, 51, 2);
        for (k, d) in wd.iter_mut().enumerate() {
            *d += (self.n2[k] - 0.5) * 0.9 + (self.n3[k] - 0.5) * 0.22;
        }
        let step = |v: f32, at: [f32; 3], l: [f32; 4]| {
            at.iter().position(|a| v > *a).map_or(l[3], |i| l[i])
        };
        for k in 0..BW * BH {
            if wd[k] > 0.0 {
                let fl = wd[k] + (cloud[k] - 0.5) * 2.4;
                self.ramp[k] = t.water;
                self.wet[k] = 255;
                self.lev[k] = if sh[k] + (self.n2[k] - 0.5) * 0.5 > 0.5 {
                    step(fl, [1.6, 0.6, 9e9], [3.6, 4.2, 4.8, 4.8]).min(4.8)
                } else {
                    step(fl, [1.9, 1.0, 0.35], [1.7, 2.4, 3.1, 3.8])
                };
                if fl <= 0.6 && sh[k] > 0.5 {
                    self.lev[k] = 4.8;
                }
                if wd[k] < 0.10 {
                    self.lev[k] = 5.0;
                }
                let dry = |q: Option<usize>| q.is_some_and(|q| wd[q] <= 0.0);
                if dry(k.checked_sub(BW)) {
                    self.lev[k] = 0.4;
                } else if dry(k.checked_sub(2 * BW)) {
                    self.lev[k] = 0.6;
                }
            } else if wd[k] > -0.75 {
                self.ramp[k] = t.earth;
                self.lev[k] = if self.n3[k] > 0.55 { 2.6 } else { 1.6 };
            }
        }
        for (a, b) in round(sx, sz) {
            let mut r = Dice::new(seed, a, b, 420);
            for _ in 0..W * H / 520 {
                let (x, z) = ((a as f32 + r.unit()) * WIDE, (b as f32 + r.unit()) * DEEP);
                let (w, h, luck) = (r.range(0.11, 0.33), r.range(0.14, 0.27), r.unit());
                let (i, j) = (self.i(x), self.j(z));
                if i < 0 || j < 0 || i >= BW as i32 || j >= BH as i32 {
                    continue;
                }
                let k = j as usize * BW + i as usize;
                let edge = (-0.6..0.45).contains(&wd[k]);
                if edge || (wd[k] > 0.0 && sh[k] > 0.45 && luck < 0.28) {
                    self.pebble([x, z, w, h], 2.0, t.stone, [5.0, 3.4, 1.6]);
                }
            }
        }
        // where one steps across: flat stones
        for f in &l.fords {
            for q in 0..(f[2] / 0.52) as i32 {
                let mut r = seeded(seed, f[0], f[1], 430 + q as u32);
                let x = f[0] + (q as f32 + 0.5) * 0.52 - f[2] * 0.5;
                let z = f[1] + if q % 2 == 1 { 0.30 } else { -0.30 } + r.range(-0.08, 0.08);
                let (w, h) = (r.range(0.31, 0.41), r.range(0.25, 0.31));
                self.pebble([x, z + 0.13, w, h], 2.6, t.stone, [1.0, 1.0, 1.0]);
                self.pebble([x, z, w, h], 2.6, t.stone, [5.6, 3.9, 3.9]);
            }
        }
        wd
    }
    /// A stone: middle and half sizes, how square it is, its upper edge, face and lower edge.
    fn pebble(&mut self, [x, z, w, h]: [f32; 4], square: f32, ramp: u8, l: [f32; 3]) {
        let Some((xs, ys)) = self.part(x - w, z - h, x + w, z + h) else {
            return;
        };
        for j in ys {
            for i in xs.clone() {
                let (u, v) = ((self.x(i) - x) / w, (self.z(j) - z) / h);
                if u.abs().powf(square) + v.abs().powf(square) >= 1.0 {
                    continue;
                }
                let k = j * BW + i;
                self.ramp[k] = ramp;
                self.wet[k] = 0;
                let row = v * h * PZ;
                self.lev[k] = if row < -h * PZ + 2.0 {
                    l[0]
                } else if row > h * PZ - 2.5 {
                    l[2]
                } else {
                    l[1]
                };
            }
        }
    }
    /// Fallen leaves: thick under the crowns, swept against the walls, a few everywhere.
    fn fallen(&mut self, l: &Land, sx: i32, sz: i32) {
        let t = &l.tones;
        let seed = self.p.recipe.seed;
        for (x, z, _, red) in &l.trees {
            if !self.here(*x, *z, 4.5) {
                continue;
            }
            let ramp = if *red == 1 { t.leafred } else { t.leafgold };
            let mut d = seeded(seed, *x, *z, 440);
            for _ in 0..if *red == 2 { 260 } else { 1000 } {
                let (a, w) = (d.unit() * TAU, gauss(&mut d, 1.05).abs() * 2.0);
                let more = (d.unit() * 3.0).floor() - 1.5;
                if w > 3.5 {
                    // (farther than the 4.5 m within which a canvas asks for this tree)
                    d.unit();
                    continue;
                }
                self.leaf(
                    &mut d,
                    x + w * a.cos() * 1.2,
                    z + 0.3 + w * a.sin(),
                    ramp,
                    more,
                );
            }
            for _ in 0..if *red == 2 { 1 } else { 4 } {
                let (a, w) = (d.unit() * TAU, d.range(0.7, 2.3));
                let at = [
                    x + w * a.cos(),
                    z + 0.2 + w * 0.7 * a.sin(),
                    d.range(0.5, 1.1),
                    d.range(0.25, 0.5),
                ];
                let n = d.range(90.0, 240.0) as usize;
                self.drift(&mut d, at, ramp, t.straw, n);
            }
        }
        for p in &l.swept {
            let mut d = seeded(seed, p[0], p[1], 441);
            let at = [
                p[0] + d.range(-0.7, 0.7),
                p[1],
                d.range(0.4, 1.0),
                d.range(0.12, 0.24),
            ];
            if self.here(p[0], p[1], 2.0) {
                let ramp = if d.unit() < 0.5 {
                    t.leafred
                } else {
                    t.leafgold
                };
                let n = d.range(60.0, 150.0) as usize;
                self.drift(&mut d, at, ramp, t.straw, n);
            }
        }
        let lies = self.more(46.0, 31, 2);
        for (a, b) in round(sx, sz) {
            let mut d = Dice::new(seed, a, b, 442);
            for _ in 0..(WIDE * DEEP * 1.6) as usize {
                let (x, z) = ((a as f32 + d.unit()) * WIDE, (b as f32 + d.unit()) * DEEP);
                let ramp = one(&mut d, &[t.leafred, t.leafgold, t.leafgold, t.straw]);
                let more = (d.unit() * 2.0).floor() - 1.0;
                let (i, j) = (self.i(x), self.j(z));
                let on = i >= 0 && j >= 0 && i < BW as i32 && j < BH as i32;
                if on && lies[j as usize * BW + i as usize] > 0.56 {
                    self.leaf(&mut d, x, z, ramp, more);
                } else {
                    d.unit();
                }
            }
        }
    }

    /// Where the sun reaches the ground.
    fn sunlight(&self, l: &Land) -> Vec<bool> {
        let m = self.p.moon;
        let (sx, sz) = (-m[0] / m[1], -m[2] / m[1]);
        let mut dark = vec![-9.0f32; BW * BH];
        let mut spot = |x: f32, z: f32, rx: f32, rz: f32| {
            let Some((xs, ys)) = self.part(x - rx * 1.3, z - rz * 1.3, x + rx * 1.3, z + rz * 1.3)
            else {
                return;
            };
            for j in ys {
                let v = (self.z(j) - z) / rz;
                for i in xs.clone() {
                    let q = &mut dark[j * BW + i];
                    *q = q.max(1.0 - ((self.x(i) - x) / rx).hypot(v));
                }
            }
        };
        for t in &l.trees {
            if !self.here(t.0, t.1, 9.0) {
                continue;
            }
            for b in crown(l, self.p.recipe.seed, t) {
                let [x, y, z] = b.p;
                spot(x + sx * y, z + sz * y, b.r * 1.25, b.r * 1.05);
            }
            for u in 1..10 {
                let h = STEM * t.2 * u as f32 / 9.0;
                spot(t.0 + sx * h, t.1 + sz * h, 0.30, 0.26);
            }
        }
        let mut along = |w: &[f32; 5], gap: f32, of: &[[f32; 3]]| {
            let n = ((w[2] - w[0]).hypot(w[3] - w[1]) / gap).max(1.0) as usize;
            for i in 0..=n {
                let u = i as f32 / n as f32;
                let (x, z) = (w[0] + (w[2] - w[0]) * u, w[1] + (w[3] - w[1]) * u);
                // (the shade of a house reaches much further than that of a wall)
                if !self.here(x, z, 2.0 + w[4] * sx.abs().max(sz.abs())) {
                    continue;
                }
                for [f, rx, rz] in of {
                    spot(x + sx * w[4] * f, z + sz * w[4] * f, *rx, *rz);
                }
            }
        };
        for h in &l.hedges {
            let k = h[4];
            let of = [
                [0.5, 0.5 + k * 0.3, 0.35 + k * 0.25],
                [0.9, 0.40 + k * 0.2, 0.30 + k * 0.15],
            ];
            along(h, 0.62, &of);
        }
        for w in &l.walls {
            along(w, 0.3, &[0.25, 0.6, 0.95].map(|f| [f, 0.24, 0.22]));
        }
        for w in &l.walls {
            let much = if w[4] > 2.0 { 1.0 } else { 0.4 };
            // the eaves have no edge like a ruler: moss, tiles that slipped, grass that takes the light above the ground. So the
            // painted shade reaches a little further than the cast one, now more, now less
            let n = ((w[2] - w[0]).hypot(w[3] - w[1]) / 0.42).max(1.0) as usize;
            let mut d = seeded(self.p.recipe.seed, w[0] + w[2], w[1] + w[3], 460);
            for i in 0..=n {
                let u = i as f32 / n as f32;
                let (x, z) = (w[0] + (w[2] - w[0]) * u, w[1] + (w[3] - w[1]) * u);
                let h = w[4] + d.range(0.80, 1.60) * much;
                let r = d.range(0.26, 0.52);
                if self.here(x, z, 3.0 + h) {
                    spot(x + sx * h, z + sz * h, r, 0.30);
                    spot(
                        x + sx * (w[4] + 0.6 * much),
                        z + sz * (w[4] + 0.6 * much),
                        0.30,
                        0.30,
                    );
                }
            }
        }
        for h in &l.heaps {
            for q in 1..=4 {
                let y = h[3] * q as f32 / 4.0 * 0.9;
                let r = h[2] * (1.0 - 0.3 * y / h[3].max(1.0));
                spot(h[0] + sx * y, h[1] + sz * y, r, r * 0.8);
            }
        }
        // clouds
        let under: Vec<&[f32; 5]> = l
            .suns
            .iter()
            .filter(|r| {
                r[0] - 1.0 < self.x(BW - 1)
                    && r[1] - 1.0 < self.z(BH - 1)
                    && r[2] + 1.0 > self.x(0)
                    && r[3] + 1.0 > self.z(0)
            })
            .collect();
        if !under.is_empty() {
            let (big, mid) = (self.more(150.0, 81, 2), self.more(64.0, 82, 2));
            for r in under {
                let rect = [r[0], r[1], r[2], r[3]];
                for j in 0..BH {
                    for i in 0..BW {
                        let k = j * BW + i;
                        let edge = off_rect(&rect, self.x(i), self.z(j)) - 1.0;
                        if edge < 0.0 {
                            let v = (big[k] * 0.55 + mid[k] * 0.45 - r[4]) * 7.0;
                            dark[k] = dark[k].max(v.min(-edge * 2.0));
                        }
                    }
                }
            }
        }
        let spots = self.more(9.0, 71, 1);
        let mut shade: Vec<bool> = (0..BW * BH)
            .map(|k| {
                let fleck = if dark[k] < 0.75 {
                    (spots[k] - 0.5).max(0.0) * 1.98
                } else {
                    0.0
                };
                dark[k] + (self.n3[k] - 0.5) * 0.55 - fleck > 0.03
            })
            .collect();
        clean(&mut shade, 3, 1);
        shade.iter().map(|s| !s).collect()
    }

    /// Everything that stands in this square.
    fn plants(&self, l: &Land, sx: i32, sz: i32, wd: &[f32]) -> Vec<u8> {
        let (t, c) = (&l.tones, &l.cells);
        let seed = self.p.recipe.seed;
        let mut b = Bed::of(sx, sz);
        let home = |x: f32, z: f32| Painter::square(x, z) == (sx, sz);
        for (n, tree) in l.trees.iter().enumerate().filter(|t| home(t.1.0, t.1.1)) {
            let &(x, z, _, red) = tree;
            let mut d = seeded(seed, x, z, 450);
            let sub = 20 + (n % 60) as u8;
            let fruit = red == 2;
            let red = red == 1;
            let (cells, ramp) = if fruit {
                (&c.bush, t.grass)
            } else if red {
                (&c.rowan, t.leafred)
            } else {
                (&c.birch, t.leafgold)
            };
            for q in crown(l, seed, tree) {
                b.lobe(
                    &mut d,
                    &q,
                    cells,
                    sub,
                    (if red { 0.62 } else { 0.85 }, 0.19),
                );
                let [px, y, pz] = q.p;
                if fruit {
                    // the fruit hangs outside, where one sees it
                    for _ in 0..5 {
                        let (a, up) = (d.range(-1.3, 1.3), d.range(-0.5, 0.6));
                        let w = q.r * (1.0 - up * up).sqrt() * 1.12;
                        let at = [
                            px + w * a.sin(),
                            y + q.r * up * 0.8,
                            pz + w * a.cos() + 0.06,
                        ];
                        let of = if d.unit() < 0.5 { &c.berry } else { &c.apple };
                        let cell = one(&mut d, of);
                        let lev = d.range(-0.4, 1.2);
                        b.card(&mut d, at, cell, t.red, lev, (2, 0, sub));
                    }
                }
                for _ in 0..2 {
                    let a = d.range(-1.2, 1.2);
                    let at = [
                        px + q.r * a.sin() * 0.9,
                        y - q.r * d.range(0.2, 0.6),
                        pz + q.r * a.cos() * 1.05,
                    ];
                    let cell = one(&mut d, if red { &c.berry } else { &c.apple });
                    b.card(&mut d, at, cell, t.red, 0.0, (2, 0, sub));
                }
                for _ in 0..5 {
                    let a = d.unit() * TAU;
                    let at = [
                        px + a.cos() * q.r * 1.12,
                        y - q.r * 0.25,
                        pz + a.sin() * q.r,
                    ];
                    let (cell, lev) = (one(&mut d, &c.bush), q.lift - 0.6 + d.range(-0.6, 0.5));
                    b.card(&mut d, at, cell, ramp, lev, (2, 1, sub));
                }
            }
            for _ in 0..if fruit { 34 } else { 20 } {
                let (a, w) = (d.unit() * TAU, d.range(0.5, 2.9));
                let at = [x + w * a.cos(), 0.0, z + 0.2 + w * a.sin() * 0.75];
                let cell = one(&mut d, &c.apple);
                let lev = d.range(-0.6, 0.6);
                b.card(&mut d, at, cell, t.red, lev, (0, 0, 0));
            }
        }
        for p in l.bare.iter().filter(|p| home(p[0], p[1])) {
            let mut d = seeded(seed, p[0], p[1], 451);
            for _ in 0..26 {
                let at = [
                    p[0] + gauss(&mut d, 0.7),
                    1.9 + d.range(-0.3, 0.8),
                    p[1] + gauss(&mut d, 0.5),
                ];
                let cell = one(&mut d, &c.leaf);
                b.card(&mut d, at, cell, t.leafred, 0.5, (2, 1, 15));
            }
        }
        for (e, h) in l.hedges.iter().enumerate() {
            self.hedge(l, &mut b, e, h, &home);
        }
        for f in l.feet.iter().filter(|f| home(f[0], f[1])) {
            let mut d = seeded(seed, f[0], f[1], 453);
            let w = f[2].max(0.35) * 1.05;
            for _ in 0..(9.0 * f[2].max(0.4)) as usize {
                let a = d.range(-0.5, PI + 0.5);
                let at = [f[0] + w * a.cos() * 1.05, 0.0, f[1] + w * 0.8 * a.sin()];
                let (cell, lev) = (one(&mut d, &c.grass), d.range(-1.3, 0.2));
                b.card(&mut d, at, cell, t.grass, lev, (0, 1, 0));
            }
        }
        for (x, z, n, wide, dry) in l.tufts.iter().filter(|f| home(f.0, f.1)) {
            let mut d = seeded(seed, *x, *z, 454);
            for _ in 0..*n {
                let off = gauss(&mut d, *wide).clamp(-3.0, 3.0);
                let at = [x + off, 0.0, z + gauss(&mut d, wide.min(0.35) * 0.5)];
                let (cell, lev) = (one(&mut d, &c.tall), d.range(-0.6, 0.6));
                let ramp = if *dry == 1 { t.stubble } else { t.grass };
                b.card(&mut d, at, cell, ramp, lev, (0, 2, 0));
            }
        }
        self.sown(l, &mut b, (sx, sz), wd);
        b.out
    }
    fn hedge(
        &self,
        l: &Land,
        b: &mut Bed,
        e: usize,
        h: &[f32; 5],
        home: &impl Fn(f32, f32) -> bool,
    ) {
        let (t, c) = (&l.tones, &l.cells);
        let high = h[4];
        let n = ((h[2] - h[0]).hypot(h[3] - h[1]) / 0.62).max(1.0) as usize;
        let sub = 90 + (e % 30) as u8;
        for i in 0..n {
            let u = (i as f32 + 0.5) / n as f32;
            let (x, z) = (h[0] + (h[2] - h[0]) * u, h[1] + (h[3] - h[1]) * u);
            if !home(x, z) {
                continue;
            }
            let mut d = seeded(self.p.recipe.seed, x, z, 452);
            let (cells, ramp) = match (d.unit() * 4.0) as u8 {
                0 => (&c.bush, t.leafred),
                1 => (&c.rowan, t.leafgold),
                _ => (&c.bush, t.grass),
            };
            for j in 0..if high > 1.0 { 2 } else { 1 } {
                let j = j as f32;
                let q = Lobe {
                    p: [
                        x + d.range(-0.15, 0.15),
                        high * (0.35 + 0.42 * j) + d.range(-0.08, 0.08),
                        z + d.range(-0.12, 0.12),
                    ],
                    r: high
                        * if high > 1.0 {
                            d.range(0.34, 0.46)
                        } else {
                            0.55
                        },
                    ramp,
                    lift: d.range(-0.3, 0.3) + j * 0.5,
                };
                b.lobe(&mut d, &q, cells, sub + (i % 3) as u8, (0.8, 0.21));
            }
            if d.unit() < 0.5 {
                let at = [x + d.range(-0.4, 0.4), high * 0.6, z + high * 0.42];
                let cell = one(&mut d, &c.berry);
                b.card(&mut d, at, cell, t.red, 0.0, (2, 0, sub));
            }
        }
    }
    /// Standing grass, stubble, flowers, reeds: what grows where follows from the ground under it.
    fn sown(&self, l: &Land, b: &mut Bed, (sx, sz): Square, wd: &[f32]) {
        let (t, c) = (&l.tones, &l.cells);
        let lush = self.more(60.0, 5, 2);
        let mut d = Dice::new(self.p.recipe.seed, sx, sz, 460);
        let area = WIDE * DEEP;
        let mut many = |each: f32, f: &mut dyn FnMut(&mut Dice, f32, f32, usize)| {
            for _ in 0..(area * each) as usize {
                let (u, v) = (d.unit(), d.unit());
                let i = M + ((u * W as f32) as usize).min(W - 1);
                let j = M + ((v * H as f32) as usize).min(H - 1);
                let k = j * BW + i;
                if self.s[k] > -5.0 {
                    f(&mut d, self.x(i), self.z(j), k);
                }
            }
        };
        let mut herd = self.herds(l);
        let groves: Vec<Layer> = l
            .orchards
            .iter()
            .map(|p| Layer::new("orchard", p.clone(), None))
            .collect();
        let near = |w: &&Layer| {
            w.lo[0] - 1.0 < self.x(BW - 1)
                && w.lo[1] - 1.0 < self.z(BH - 1)
                && w.hi[0] + 1.0 > self.x(0)
                && w.hi[1] + 1.0 > self.z(0)
        };
        let groves: Vec<&Layer> = groves.iter().filter(near).collect();
        let grove = if groves.is_empty() {
            vec![]
        } else {
            self.wide(|x, z| groves.iter().map(|w| w.off(x, z)).fold(9.0, f32::min))
        };
        // (cropped by whoever comes for the apples)
        for (h, g) in herd.iter_mut().zip(&grove) {
            if *g < -0.5 {
                *h = h.min(*g);
            }
        }
        let meadow = |k: usize| self.ramp[k] == t.grass && herd[k] > -0.2;
        // an island of grass in a field: it stands high there
        let field = |k: usize| self.ramp[k] == t.stubble || self.ramp[k] == t.furrow;
        let weed = |k: usize| {
            [k - 26, k + 26, k - 13 * BW, k + 13 * BW]
                .into_iter()
                .any(field)
        };
        many(7.0, &mut |d, x, z, k| {
            if meadow(k) && (lush[k] > 0.47 || weed(k)) {
                let (cell, lev) = (one(d, &c.grass), self.lev[k] - 2.7 + d.range(-0.3, 0.8));
                b.card(d, [x, 0.0, z], cell, t.grass, lev, (0, 1, 0));
            }
        });
        if !grove.is_empty() {
            // short grass under the trees, and what flowers late in it
            many(5.0, &mut |d, x, z, k| {
                if self.ramp[k] == t.grass && grove[k] < -0.2 && lush[k] > 0.36 {
                    let of = match d.unit() {
                        u if u < 0.90 => &c.grass,
                        u if u < 0.97 => &c.flower,
                        _ => &c.fern,
                    };
                    let (cell, lev) = (one(d, of), self.lev[k] - 2.9 + d.range(-0.3, 0.8));
                    b.card(d, [x, 0.0, z], cell, t.grass, lev, (0, 1, 0));
                }
            });
        }
        many(2.2, &mut |d, x, z, k| {
            if meadow(k) && (lush[k] > 0.62 || self.s[k] < 0.6 || weed(k)) {
                let (cell, lev) = (one(d, &c.tall), self.lev[k] - 2.4 + d.range(-0.4, 0.8));
                b.card(d, [x, 0.0, z], cell, t.grass, lev, (0, 2, 0));
            }
        });
        many(9.0, &mut |d, x, z, k| {
            if self.ramp[k] == t.stubble {
                let (cell, lev) = (one(d, &c.stub), d.range(-1.0, 0.7));
                let row = Row::at(x, z);
                let to = ((row.px / 10.5).round() * 10.5 - row.px) / PZ;
                let (x, z) = (x + row.dir.0 * to, z + row.dir.1 * to);
                b.card(d, [x, 0.0, z], cell, t.stubble, lev, (0, 0, 0));
            }
        });
        many(0.7, &mut |d, x, z, k| {
            if meadow(k) && lush[k] < 0.42 {
                for _ in 0..3 {
                    let of = match d.unit() {
                        u if u < 0.6 => &c.flower,
                        u if u < 0.9 => &c.heather,
                        _ => &c.thistle,
                    };
                    let cell = one(d, of);
                    let at = [x + gauss(d, 0.3), 0.0, z + gauss(d, 0.2)];
                    b.card(d, at, cell, t.grass, 0.0, (0, 1, 0));
                }
            }
        });
        many(5.0, &mut |d, x, z, k| {
            if wd[k] > -0.7 && wd[k] < 0.02 && self.ramp[k] != t.wood {
                let of = if d.unit() < 0.6 { &c.reed } else { &c.fern };
                let cell = one(d, of);
                let lev = d.range(-0.8, 0.6);
                b.card(d, [x, 0.0, z], cell, t.grass, lev, (0, 2, 0));
            }
        });
        if !grove.is_empty() {
            many(2.6, &mut |d, x, z, k| {
                if grove[k] < 0.0 && self.ramp[k] != t.water {
                    let (cell, lev) = (one(d, &c.apple), d.range(-1.4, 0.6));
                    let ramp = if d.unit() < 0.8 { t.red } else { t.leafgold };
                    b.card(d, [x, 0.0, z], cell, ramp, lev, (0, 0, 0));
                }
            });
        }
        // what grows again on the trodden band, thicker towards its sides
        let of_old = self.herds(l);
        many(3.4, &mut |d, x, z, k| {
            if self.ramp[k] == t.earth && of_old[k] < 0.0 && d.unit() < 0.75 + of_old[k] * 0.22 {
                let (cell, lev) = (one(d, &c.grass), d.range(-0.8, 0.6));
                b.card(d, [x, 0.0, z], cell, t.grass, lev, (0, 1, 0));
            }
        });
        // islands of long grass
        many(1.0 / 46.0, &mut |d, x, z, k| {
            if meadow(k) && self.s[k] > -4.0 {
                for _ in 0..8 + (d.unit() * 18.0) as usize {
                    let of = if d.unit() < 0.8 { &c.tall } else { &c.thistle };
                    let cell = one(d, of);
                    let at = [x + gauss(d, 0.42), 0.0, z + gauss(d, 0.26)];
                    let ramp = if d.unit() < 0.35 { t.stubble } else { t.grass };
                    let lev = d.range(-0.6, 1.0);
                    b.card(d, at, cell, ramp, lev, (0, 3, 0));
                }
            }
        });
    }
}
type Square = (i32, i32);
/// How far the plough has strayed from a straight line, in pixels: no field is ruled with a ruler.
fn bow(x: f32, z: f32) -> i32 {
    (13.0 * (x * 0.085 + z * 0.021).sin() + 6.0 * (x * 0.23 - z * 0.05).sin()).round() as i32
}
/// Where a place lies in a stubble field: it was cut in strips, each in a direction of its own.
struct Row {
    /// across the rows, in pixels
    px: f32,
    /// that way, as x and z
    dir: (f32, f32),
    /// metres to the next strip
    edge: f32,
}
impl Row {
    fn at(x: f32, z: f32) -> Self {
        let u = x * 0.93 + z * 0.37 + 0.6 * (z * 0.21).sin();
        let turn: f32 = match (u / 12.0).floor().rem_euclid(3.0) as i32 {
            0 => 0.16,
            1 => 1.02,
            _ => -0.52,
        };
        let dir = turn.sin_cos();
        let own = u.rem_euclid(12.0);
        Self {
            px: (x * dir.0 + z * dir.1) * PZ + bow(x, z) as f32 * 0.6,
            dir,
            edge: own.min(12.0 - own),
        }
    }
}
