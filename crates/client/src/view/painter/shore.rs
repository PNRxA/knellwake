//! Ground that the sea comes over: stone that stays dry, sand, and for every place the level at which the water covers it.
//! `ground.gdshader` does the rest with one number: how high the water stands now.

use std::f32::consts::{PI, TAU};

use serde::Deserialize;

use super::*;

/// Half the size of the floor, and one more all round, so that it can be read softly to the edge.
pub const TW: usize = W / 2 + 2;
pub const TH: usize = H / 2 + 2;

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Tones {
    sand: u8,
    shell: u8,
    weed: u8,
    stone: u8,
    wood: u8,
}
/// Ground that falls dry: outline, what is higher in it, the levels from which one wades and swims there.
#[derive(Deserialize, Clone, Debug)]
pub struct Flat {
    shape: Vec<[f32; 2]>,
    without: Vec<Vec<[f32; 2]>>,
    wade: f32,
    deep: f32,
}
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Shore {
    tones: Tones,
    flats: Vec<Flat>,
    #[serde(default)]
    planks: Vec<[f32; 4]>,
    /// what is left of a round of pale tiles
    #[serde(default)]
    mazes: Vec<[f32; 4]>,
    /// round stone islands: middle, radius
    #[serde(default)]
    islands: Vec<[f32; 3]>,
    /// how uneven the haze is
    #[serde(default)]
    patches: f32,
}

/// The levels of the whole map, on the grid of the field.
pub(super) struct Levels {
    w: usize,
    h: usize,
    x0: f32,
    z0: f32,
    /// metres to stone, negative on it
    stone: Vec<f32>,
    wade: Vec<f32>,
    deep: Vec<f32>,
    /// near 1 where the water never goes away
    never: Vec<f32>,
}

/// Mean over a few cells each way, twice: soft enough.
fn soft(m: &[f32], w: usize, h: usize, rx: usize, rz: usize) -> Vec<f32> {
    let mut a = m.to_vec();
    let line = |a: &mut [f32], at: usize, step: usize, n: usize, r: usize| {
        let v: Vec<f32> = (0..n).map(|i| a[at + i * step]).collect();
        let get = |i: i64| v[i.clamp(0, n as i64 - 1) as usize];
        let r = r as i64;
        let mut sum: f32 = (-r..=r).map(get).sum();
        for i in 0..n {
            a[at + i * step] = sum / (2 * r + 1) as f32;
            sum += get(i as i64 + r + 1) - get(i as i64 - r);
        }
    };
    for _ in 0..2 {
        for j in 0..h {
            line(&mut a, j * w, 1, w, rx);
        }
        for i in 0..w {
            line(&mut a, i, w, h, rz);
        }
    }
    a
}

impl Levels {
    pub fn new(s: &Shore, field: &Field, rect: [f32; 4]) -> Self {
        let (w, h) = (field.w, field.h);
        let n = w * h;
        let (mut wade, mut deep) = (vec![9.0f32; n], vec![9.0f32; n]);
        for f in &s.flats {
            let inside = Field::cells(
                std::iter::once((&f.shape, true)).chain(f.without.iter().map(|p| (p, false))),
                rect,
                (w, h),
            );
            for k in (0..n).filter(|k| inside[*k]) {
                wade[k] = wade[k].min(f.wade.max(0.0));
                deep[k] = deep[k].min(f.deep);
            }
        }
        for k in 0..n {
            if field.d[k] <= 0.0 {
                wade[k] = 0.0;
                deep[k] = 0.0;
            }
        }
        let dry: Vec<bool> = wade.iter().map(|w| *w > 1.0).collect();
        let (to, from) = (far(&dry, w, h, true), far(&dry, w, h, false));
        let stone = to
            .iter()
            .zip(&from)
            .map(|(a, b)| (a.sqrt() - b.sqrt()).clamp(-900.0, 900.0) * CELL)
            .collect();
        let never: Vec<f32> = wade.iter().map(|w| f32::from(*w == 0.0)).collect();
        let deep: Vec<f32> = deep
            .iter()
            .zip(&dry)
            .map(|(d, dry)| match (*d > 1.0, *dry) {
                (true, _) => 1.6,
                (_, true) => 0.75,
                _ => *d,
            })
            .collect();
        let wade = wade
            .iter()
            .map(|w| if *w > 1.0 { 0.25 } else { *w })
            .collect();
        Self {
            w,
            h,
            x0: rect[0],
            z0: rect[1],
            stone,
            wade,
            deep: soft(&deep, w, h, 2, 3),
            never: soft(&never, w, h, 3, 5),
        }
    }
    fn of(&self, m: &[f32], x: f32, z: f32) -> f32 {
        let u = ((x - self.x0) / CELL - 0.5).clamp(0.0, self.w as f32 - 1.001);
        let v = ((z - self.z0) / CELL - 0.5).clamp(0.0, self.h as f32 - 1.001);
        let k = v as usize * self.w + u as usize;
        let r = usize::from(u as usize + 1 < self.w);
        let d = self.w * usize::from(v as usize + 1 < self.h);
        let a = m[k] + (m[k + r] - m[k]) * u.fract();
        let b = m[k + d] + (m[k + d + r] - m[k + d]) * u.fract();
        a + (b - a) * v.fract()
    }
    /// Ramp and level in a hurry.
    pub fn plain(&self, s: &Shore, x: f32, z: f32) -> (u8, u8) {
        if self.of(&self.stone, x, z) > 0.0 {
            (s.tones.sand, 112)
        } else {
            (s.tones.stone, 72)
        }
    }
    /// The tide of a square in a hurry.
    pub fn quick(&self, sx: i32, sz: i32) -> Vec<u8> {
        let mut out = Vec::with_capacity(TW * TH * 2);
        for j in 0..TH {
            for i in 0..TW {
                let x = sx as f32 * WIDE + (i as f32 - 1.0) * 2.0 / PX;
                let z = sz as f32 * DEEP + (j as f32 - 1.0) * 2.0 / PZ;
                out.extend(if self.of(&self.stone, x, z) > 0.0 {
                    [self.of(&self.wade, x, z), self.of(&self.deep, x, z)]
                        .map(|v| (v * 250.0).clamp(0.0, 250.0) as u8)
                } else {
                    [255, 255]
                });
            }
        }
        out
    }
}

/// What the tide does on a canvas.
pub(super) struct Wash {
    /// covered from here on: 0..=1, 9 = never
    pub from: Vec<f32>,
    pub deep: Vec<f32>,
    /// a puddle on the stone: nobody wades there
    pub puddle: Vec<bool>,
}

impl Painter {
    /// Floor and tide of a square with its margins, as one canvas: both levels mixed into the wetness.
    #[cfg(test)]
    pub(super) fn at_the_sea(&self, s: &Shore, v: &Levels, sx: i32, sz: i32) -> Canvas<'_> {
        let mut c = self.blank(sx, sz);
        let w = c.flats(s, v, sx, sz);
        for k in 0..BW * BH {
            let [a, b] = w.bytes(k);
            c.wet[k] = c.wet[k].wrapping_mul(7) ^ a.wrapping_mul(3) ^ b;
        }
        c
    }
    pub(super) fn paint_shore(&self, s: &Shore, v: &Levels, sx: i32, sz: i32) -> Painted {
        let mut c = self.blank(sx, sz);
        let w = c.flats(s, v, sx, sz);
        let mut floor = Vec::with_capacity(W * H * 4);
        for j in M..M + H {
            for k in j * BW + M..j * BW + M + W {
                floor.extend(c.pixel(k));
                floor.push(255);
            }
        }
        let mut air = self.air(&c, sx, sz);
        for (n, a) in air.chunks_exact_mut(4).enumerate() {
            let k = (M + n / AW * COARSE + 2) * BW + M + n % AW * COARSE + 2;
            let more = (c.n1[k] - 0.5) * s.patches * 255.0;
            a[3] = (f32::from(a[3]) + more).clamp(0.0, 255.0) as u8;
        }
        let mut tide = Vec::with_capacity(TW * TH * 2);
        for j in 0..TH {
            for i in 0..TW {
                tide.extend(w.bytes((M + j * 2 - 2) * BW + M + i * 2 - 2));
            }
        }
        Painted {
            floor,
            air,
            tide,
            cards: vec![],
        }
    }
}
impl Wash {
    pub fn bytes(&self, k: usize) -> [u8; 2] {
        let of = |v: f32, top: f32| (v * 250.0).clamp(0.0, top) as u8;
        if self.puddle[k] {
            [of(self.from[k], 246.0), 254]
        } else if self.from[k] > 1.0 {
            [255, 255]
        } else {
            let deep = self.deep[k];
            [
                of(self.from[k], 250.0),
                if deep > 1.0 { 255 } else { of(deep, 250.0) },
            ]
        }
    }
}

impl Canvas<'_> {
    pub(super) fn flats(&mut self, s: &Shore, v: &Levels, sx: i32, sz: i32) -> Wash {
        let t = &s.tones;
        let n = BW * BH;
        let seed = self.p.recipe.seed;
        self.n1 = self.more(120.0, 1, 3);
        let (n1, n2, n3) = (self.n1.clone(), self.n2.clone(), self.n3.clone());
        let far = self.wide(|x, z| v.of(&v.stone, x, z));
        let wade = self.wide(|x, z| v.of(&v.wade, x, z));
        let deep = self.wide(|x, z| v.of(&v.deep, x, z));
        let never = self.wide(|x, z| v.of(&v.never, x, z));
        let (hollow, run) = (self.more(210.0, 5, 2), self.more(150.0, 6, 2));
        let mut w = Wash {
            from: vec![9.0; n],
            deep: vec![9.0; n],
            puddle: vec![false; n],
        };
        let mut sand = vec![false; n];
        // ---- how high every spot lies
        for k in 0..n {
            let wob = (n2[k] - 0.5) * 0.55 + (n3[k] - 0.5) * 0.22;
            sand[k] = far[k] + wob * 0.6 > 0.02;
            let always = never[k] > 0.5 + (n2[k] - 0.5) * 0.5;
            // broad hollows, and runnels that wind through them
            let run = (run[k] - 0.5).abs() * 2.0;
            let low = ((hollow[k] - 0.28) / 0.5).clamp(0.0, 1.0) * 0.55
                + (run / 0.16).min(1.0) * 0.30
                + (1.0 - far[k] / 5.0).clamp(0.0, 1.0) * 0.25;
            let pool = hollow[k] < 0.30 + (n3[k] - 0.5) * 0.06
                || (run < 0.030 + (n3[k] - 0.5) * 0.02 && n1[k] < 0.56);
            if sand[k] {
                w.from[k] = if pool || always {
                    0.0
                } else {
                    (wade[k] * (0.10 + 0.86 * low.min(1.0))).max(0.02)
                };
                let d = deep[k] + (n2[k] - 0.5) * 0.10;
                let open = (always && !pool) || self.s[k] < 0.0;
                w.deep[k] = if open { d.min(0.0) } else { d };
            }
            // ---- sand, combed by the water
            let (x, y) = (self.x(k % BW), (self.gy + (k / BW) as i32) as f32);
            let ripple = (y / 3.3 + (x * 1.1 + n1[k] * 9.0).sin() * 1.6 + n2[k] * 5.0).sin();
            let ripple = if n2[k] <= 0.36 || ripple.abs() < 0.72 {
                0.0
            } else {
                0.9 * ripple.signum()
            };
            self.ramp[k] = t.sand;
            // (the finer noises break up the grid that the broad one is made on)
            let land = (n1[k] - 0.5) * 2.4 + (n2[k] - 0.5) * 1.5 + (n3[k] - 0.5) * 0.7;
            self.lev[k] = (4.0 + land + ripple).floor() - f32::from(pool);
        }
        self.cast_up(t, &sand, sx, sz);
        // weed and foam-dried shells in a band along the foot of the stone
        for k in 0..n {
            let band = (far[k] - 0.55 - (n1[k] - 0.5) * 1.1).abs() < 0.10 + (n3[k] - 0.5) * 0.22;
            if sand[k] && band && n2[k] > 0.44 {
                self.ramp[k] = t.weed;
                self.lev[k] = if n3[k] > 0.55 { 3.6 } else { 1.8 };
            }
        }
        // ---- stone: great uneven slabs, black, joints full of water
        for k in (0..n).filter(|k| !sand[*k]) {
            self.ramp[k] = t.stone;
            self.lev[k] = 1.0;
        }
        let mut fill = vec![9.0f32; n];
        let mut all = vec![];
        let (lo, hi) = ((self.x(0), self.z(0)), (self.x(BW - 1), self.z(BH - 1)));
        blocks(seed, lo, hi, (0.55, 0.95), (0.8, 1.9), |b, id| {
            all.push((b, id));
        });
        for (b, id) in all {
            self.slab(b, id, &sand, &mut fill, t.stone);
        }
        for r in &s.planks {
            self.quay(r, &sand, &mut fill, t);
        }
        for r in &s.mazes {
            self.maze(r, &sand, &mut fill, t);
        }
        for r in &s.islands {
            self.island(r, &sand, &mut fill, t);
        }
        // ---- weed on the edge of the stone, and its foot in shade
        for k in 0..n {
            if !sand[k] {
                if -far[k] < 0.16 + (n3[k] - 0.5) * 0.36 && n2[k] > 0.47 {
                    self.ramp[k] = t.weed;
                    self.lev[k] = match n3[k] {
                        v if v > 0.64 => 3.0,
                        v if v > 0.45 => 2.0,
                        _ => 1.0,
                    };
                }
                if fill[k] < 2.0 {
                    w.from[k] = fill[k];
                    w.puddle[k] = true;
                }
            } else if let Some(q) = (1..7).find(|q| k >= q * BW && !sand[k - q * BW]) {
                self.lev[k] = self.lev[k].min(0.6 + q as f32 * 0.35);
                if q < 5 {
                    self.ramp[k] = t.stone;
                }
            }
        }
        w
    }
    /// Shells, worm casts, weed left by the last water.
    fn cast_up(&mut self, t: &Tones, sand: &[bool], sx: i32, sz: i32) {
        let mut set = |i: i32, j: i32, ramp: u8, l: f32| {
            if i >= 0 && j >= 0 && i < BW as i32 && j < BH as i32 {
                let k = j as usize * BW + i as usize;
                if sand[k] {
                    self.ramp[k] = ramp;
                    self.lev[k] = l;
                }
            }
        };
        let seed = self.p.recipe.seed;
        for (a, b) in round(sx, sz) {
            let mut r = Dice::new(seed, a, b, 470);
            for _ in 0..(WIDE * DEEP * 0.55) as usize {
                let i = a * W as i32 + (r.unit() * W as f32) as i32 - self.gx;
                let j = b * H as i32 + (r.unit() * H as f32) as i32 - self.gy;
                let what = r.unit();
                if what < 0.34 {
                    set(i, j, t.shell, 5.0);
                    set(i + 1, j, t.shell, 4.0);
                    set(i, j + 1, t.sand, 1.5);
                    set(i + 1, j + 1, t.sand, 1.5);
                } else if what < 0.62 {
                    for q in 0..3 {
                        set(i + q, j, t.sand, 5.0);
                        set(i + q, j + 1, t.sand, 2.0);
                    }
                    set(i + 1, j + 2, t.sand, 1.5);
                } else {
                    let (mut x, mut y, mut to) = (i as f32, j as f32, r.range(-0.5, 0.5));
                    for _ in 0..6 + (r.unit() * 16.0) as usize {
                        let (px, py) = (x.floor() as i32, y.floor() as i32);
                        set(px, py + 1, t.weed, 1.0);
                        set(px, py, t.weed, r.pick(&[1.5, 3.0, 4.0]));
                        x += to.cos();
                        y += to.sin() * 0.6;
                        to += (r.unit() - 0.5) * 1.6;
                    }
                }
            }
        }
    }
    fn slab(
        &mut self,
        [x, z, w, h]: [f32; 4],
        id: u32,
        sand: &[bool],
        fill: &mut [f32],
        stone: u8,
    ) {
        let mut r = Dice(id | 1);
        let (x0, x1) = (self.i(x) + 1, self.i(x + w) - 1);
        let (y0, y1) = (self.j(z) + 1, self.j(z + h) - 1);
        let gone = r.unit() < 0.055;
        let tone = 2.3 + r.pick(&[-0.8, -0.3, 0.0, 0.4, 0.9]);
        let (ww, hh) = ((x1 - x0) as f32, (y1 - y0) as f32);
        for j in y0.max(0)..y1.min(BH as i32) {
            for i in x0.max(0)..x1.min(BW as i32) {
                let k = j as usize * BW + i as usize;
                if sand[k] {
                    continue;
                }
                if gone {
                    fill[k] = 0.0;
                    self.lev[k] = 0.5;
                    continue;
                }
                let (u, v) = (i - x0, j - y0);
                let form = ((u as f32 + 0.5) / ww * 2.0 - 1.0).abs().powi(7)
                    + ((v as f32 + 0.5) / hh * 2.0 - 1.0).abs().powi(7);
                let (n1, n2, n3) = (self.n1[k], self.n2[k], self.n3[k]);
                if form + (n3 - 0.5) * 0.7 >= 1.0 {
                    continue;
                }
                let mut l = tone;
                if v < 2 {
                    l += 1.6;
                } else if v > y1 - y0 - 3 {
                    l -= 1.0;
                }
                if u < 2 && v <= y1 - y0 - 3 {
                    l += 0.8;
                }
                if n2 > 0.62 && n3 > 0.5 {
                    l -= 0.9;
                }
                self.ramp[k] = stone;
                self.lev[k] = l;
                if n1 + n2 * 0.4 < 0.70 {
                    self.wet[k] = 128;
                }
                if n2 < 0.27 && n1 < 0.52 {
                    fill[k] = 0.02 + ((n2 - 0.10) / 0.17).clamp(0.0, 1.0) * 0.9;
                    self.lev[k] = if v % 7 < 1 { 0.4 } else { 0.9 };
                }
            }
        }
    }
    /// Worn boards on a quay. Where one is missing one looks down on the water.
    fn quay(&mut self, r: &[f32; 4], sand: &[bool], fill: &mut [f32], t: &Tones) {
        const HIGH: f32 = 0.30;
        for row in 0..((r[3] - r[1] + 1.0) / HIGH) as i32 {
            let z = r[1] - 0.5 + row as f32 * HIGH;
            if z > self.z(BH - 1) || z + HIGH < self.z(0) {
                continue;
            }
            let mut d = Dice::new(self.p.recipe.seed, row, (r[0] * 10.0) as i32, 471);
            let mut x = r[0] - d.range(0.0, 2.0);
            while x < r[2] + 0.5 {
                let (w, luck) = (d.range(1.6, 3.2), d.unit());
                let tone = 2.9 + d.pick(&[-0.8, 0.0, 0.0, 0.7]);
                let (x0, x1) = (self.i(x), self.i(x + w));
                let (y0, y1) = (self.j(z), self.j(z + HIGH));
                x += w;
                for j in y0.max(0)..y1.min(BH as i32) {
                    for i in x0.max(0)..x1.min(BW as i32) {
                        let k = j as usize * BW + i as usize;
                        if sand[k] {
                            continue;
                        }
                        if luck < 0.055 {
                            fill[k] = 0.30;
                            self.lev[k] = if j < y0 + 2 { 0.1 } else { 0.7 };
                            self.ramp[k] = t.stone;
                            continue;
                        }
                        let grain = (self.n3[k] * 5.0).floor().rem_euclid(2.0) * 0.6;
                        let nail = (i == x0 + 3 || i == x1 - 4) && j == (y0 + y1) / 2;
                        self.ramp[k] = t.wood;
                        self.lev[k] = if j == y1 - 1 || i == x0 {
                            0.5
                        } else if j == y0 {
                            tone + 1.3
                        } else if nail {
                            0.3
                        } else {
                            tone + grain
                        };
                        self.wet[k] = if self.n2[k] < 0.42 { 128 } else { 0 };
                        fill[k] = 9.0;
                    }
                }
            }
        }
    }
    /// What is left of a tiled floor: a drowned labyrinth of pale stone.
    fn maze(&mut self, r: &[f32; 4], sand: &[bool], fill: &mut [f32], t: &Tones) {
        let (mx, mz) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
        let big = (r[2] - r[0]).min(r[3] - r[1]) * 0.47;
        let Some((xs, ys)) = self.part(mx - big, mz - big, mx + big, mz + big) else {
            return;
        };
        for j in ys {
            for i in xs.clone() {
                let k = j * BW + i;
                let (n1, n2, n3) = (self.n1[k], self.n2[k], self.n3[k]);
                let (dx, dz) = (self.x(i) - mx, self.z(j) - mz);
                let rad = (dx.hypot(dz) + (n2 - 0.5) * 0.12).max(0.0);
                if sand[k] || rad >= big || n1 * 0.5 + n2 * 0.6 + n3 * 0.25 >= 0.70 {
                    continue;
                }
                let an = dz.atan2(dx);
                let ring = (rad / 0.62).floor();
                let inner = (rad / 0.62).fract();
                let gap = ((an / PI * 2.0 + ring * 1.37).rem_euclid(4.0) - 2.0).abs() < 0.18;
                let many = (ring * TAU * 0.62 / 0.75).round().max(3.0);
                let seg = ((an + PI) / TAU * many + ring * 0.37).rem_euclid(1.0);
                fill[k] = 9.0;
                self.wet[k] = 0;
                if inner <= 0.28 || gap {
                    self.ramp[k] = t.stone;
                    self.lev[k] = 1.2;
                    continue;
                }
                let l = if inner < 0.40 {
                    3.4
                } else if inner > 0.88 {
                    1.4
                } else {
                    2.6
                };
                self.ramp[k] = t.shell;
                self.lev[k] = if seg < 0.03 / (rad * TAU / many).max(0.2) {
                    0.6
                } else {
                    l - if n2 > 0.6 { 0.8 } else { 0.0 }
                };
            }
        }
    }
    fn island(&mut self, &[mx, mz, big]: &[f32; 3], sand: &[bool], fill: &mut [f32], t: &Tones) {
        let far = big + 1.0;
        let Some((xs, ys)) = self.part(mx - far, mz - far, mx + far, mz + far) else {
            return;
        };
        for j in ys {
            for i in xs.clone() {
                let k = j * BW + i;
                if sand[k] {
                    continue;
                }
                let (dx, dz) = (self.x(i) - mx, self.z(j) - mz);
                let rad = (dx.hypot(dz) + (self.n2[k] - 0.5) * 0.25).max(0.0);
                let an = dz.atan2(dx);
                let ring = (rad / 0.72).floor();
                let inner = (rad / 0.72).fract();
                let seg = ((an + PI) / TAU * (ring * 5.0).max(1.0) + ring * 0.4).rem_euclid(1.0);
                let mark =
                    (rad - 1.05).abs() < 0.09 || (rad < 0.95 && (an * 4.0).sin().abs() < 0.16);
                fill[k] = 9.0;
                self.wet[k] = 128;
                self.ramp[k] = if mark { t.shell } else { t.stone };
                self.lev[k] = if mark {
                    3.0
                } else if inner < 0.10 || seg < 0.045 / rad.max(0.4) {
                    0.6
                } else {
                    let l = if inner < 0.22 { 3.8 } else { 2.6 };
                    l - if self.n1[k] > 0.55 { 0.6 } else { 0.0 }
                };
            }
        }
    }
}

/// Stones in rows, dealt out in strips of fixed size, so that any place can begin with them: left, top, width, depth and a number.
fn blocks(
    seed: u32,
    lo: (f32, f32),
    hi: (f32, f32),
    high: (f32, f32),
    wide: (f32, f32),
    mut f: impl FnMut([f32; 4], u32),
) {
    const STRIP: f32 = 12.5;
    let deal = |r: &mut Dice, (a, b): (f32, f32)| {
        let (mut v, mut all) = (vec![], 0.0);
        while all < STRIP - a * 0.5 {
            v.push(r.range(a, b));
            all += v[v.len() - 1];
        }
        v.iter_mut().for_each(|q| *q *= STRIP / all);
        v
    };
    let strip = |x: f32| (x / STRIP).floor() as i32;
    for a in strip(lo.1 - 1.0)..=strip(hi.1 + 1.0) {
        let mut z = a as f32 * STRIP;
        for (n, h) in deal(&mut Dice::new(seed, a, 0, 480), high)
            .into_iter()
            .enumerate()
        {
            let (top, row) = (z, a * 64 + n as i32);
            z += h;
            if top > hi.1 || z < lo.1 {
                continue;
            }
            let off = Dice::new(seed, row, 0, 481).range(0.0, 1.9);
            for b in strip(lo.0 - off - 2.0)..=strip(hi.0 - off + 2.0) {
                let mut x = b as f32 * STRIP + off;
                for (i, w) in deal(&mut Dice::new(seed, row, b, 482), wide)
                    .into_iter()
                    .enumerate()
                {
                    let left = x;
                    x += w;
                    if left <= hi.0 && x >= lo.0 {
                        f([left, top, w, h], hash(seed, row, b * 64 + i as i32, 483));
                    }
                }
            }
        }
    }
}
