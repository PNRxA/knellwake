//! What grows by night, between graves and along the lane: grass in islands, seed heads, small pale flowers, ferns at the foot of a wall.
//! The same cards as in the fields (`flora.rs`), planted by what the painter has laid down under them.

use std::f32::consts::TAU;

use serde::Deserialize;

use super::land::{Bed, Cells, gauss, one};
use super::*;

/// What to plant with, and in which colours of the night.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Wild {
    cells: Cells,
    /// dry stalks, fallen leaves, small flowers
    dry: u8,
    leaf: u8,
    pale: u8,
    /// loose pages, where somebody has kept books
    #[serde(default)]
    pages: Vec<u8>,
    /// how eagerly the joints of a pavement are grown over; 1 = here and there
    #[serde(default)]
    joints: f32,
    /// 1 = as much as in the lane
    #[serde(default)]
    much: f32,
}

impl Canvas<'_> {
    pub(super) fn undergrowth(&self, w: &Wild, sx: i32, sz: i32) -> Vec<u8> {
        let c = &w.cells;
        let moss = self.p.ink.moss;
        let earth = self.p.ink.earth;
        let seed = self.p.recipe.seed;
        let mut b = Bed::of(sx, sz);
        // rich and poor ground in broad patches, so that open places stay and one sees where one is
        let lush = self.more(210.0, 61, 3);
        let sort = self.more(150.0, 62, 2);
        let mut d = Dice::new(seed, sx, sz, 480);
        if !w.pages.is_empty() {
            self.pages(w, &mut b, &mut d, &lush);
            // (only where the roof is gone does anything grow among the books)
            if !self.ramp.contains(&moss) {
                return b.done();
            }
        }
        let mut many = |each: f32, f: &mut dyn FnMut(&mut Dice, f32, f32, usize)| {
            for _ in 0..(WIDE * DEEP * each * w.much) as usize {
                let (u, v) = (d.unit(), d.unit());
                let i = M + ((u * W as f32) as usize).min(W - 1);
                let j = M + ((v * H as f32) as usize).min(H - 1);
                let k = j * BW + i;
                if self.s[k] > -1.6 && self.wet[k] == 0 {
                    f(&mut d, self.x(i), self.z(j), k);
                }
            }
        };
        let turf = |k: usize| self.ramp[k] == moss;
        // (light finds the tips: a step above the ground they stand on)
        let on = |k: usize, d: &mut Dice| self.lev[k] - 2.6 + d.range(-0.3, 0.8);
        // short grass that breaks up the even green
        many(5.5, &mut |d, x, z, k| {
            if turf(k) && lush[k] > 0.44 {
                let (cell, lev) = (one(d, &c.grass), on(k, d));
                b.card(d, [x, 0.0, z], cell, moss, lev, (0, 1, 0));
            }
        });
        // long grass where it is rich and along every edge
        many(3.4, &mut |d, x, z, k| {
            if turf(k) && (lush[k] > 0.60 || self.s[k] < 0.7) {
                let (cell, lev) = (one(d, &c.tall), on(k, d));
                let ramp = if sort[k] > 0.60 { w.dry } else { moss };
                b.card(d, [x, 0.0, z], cell, ramp, lev, (0, 2, 0));
            }
        });
        // islands: a dozen stalks out of one root, some of them dry
        many(1.0 / 26.0, &mut |d, x, z, k| {
            if !turf(k) {
                return;
            }
            let fern = sort[k] < 0.42;
            for _ in 0..7 + (d.unit() * 12.0) as usize {
                let of = if fern { &c.fern } else { &c.tall };
                let cell = one(d, of);
                let at = [x + gauss(d, 0.36), 0.0, z + gauss(d, 0.22)];
                let dry = !fern && d.unit() < 0.4;
                let (ramp, lev) = (if dry { w.dry } else { moss }, on(k, d));
                b.card(d, at, cell, ramp, lev, (0, 3, 0));
            }
        });
        // small pale flowers in the open, in drifts; one sees them from afar when the moon is on them
        many(1.0 / 9.0, &mut |d, x, z, k| {
            if turf(k) && lush[k] < 0.52 && sort[k] > 0.50 {
                for _ in 0..3 + (d.unit() * 6.0) as usize {
                    let cell = one(d, &c.flower);
                    let at = [x + gauss(d, 0.45), 0.0, z + gauss(d, 0.28)];
                    let lev = d.range(-0.6, 0.6);
                    b.card(d, at, cell, w.pale, lev, (0, 1, 0));
                }
            }
        });
        // the last leaves of the year, blown together
        many(1.0 / 14.0, &mut |d, x, z, k| {
            if (turf(k) || self.ramp[k] == earth) && lush[k] > 0.40 {
                let (n, long) = (4 + (d.unit() * 9.0) as usize, d.unit() * TAU);
                for _ in 0..n {
                    let (a, q) = (gauss(d, 0.55), gauss(d, 0.16));
                    let at = [
                        x + a * long.cos() - q * long.sin(),
                        0.0,
                        z + (a * long.sin() + q * long.cos()) * 0.7,
                    ];
                    let cell = one(d, &c.leaf);
                    let lev = d.range(-1.6, 0.2);
                    b.card(d, at, cell, w.leaf, lev, (0, 0, 0));
                }
            }
        });
        // something finds a seam everywhere
        many(0.5 * w.joints.max(1.0), &mut |d, x, z, k| {
            if !turf(k) && self.lev[k] < 1.6 && sort[k] > 0.40 {
                let (cell, lev) = (one(d, &c.grass), d.range(-1.0, 0.0));
                b.card(d, [x, 0.0, z], cell, moss, lev, (0, 1, 0));
            }
        });
        b.done()
    }
    /// Pages lie in drifts, thick near the shelves, single ones everywhere; the draught lifts a corner now and then.
    fn pages(&self, w: &Wild, b: &mut Bed, d: &mut Dice, rich: &[f32]) {
        for _ in 0..(WIDE * DEEP / 11.0 * w.much) as usize {
            let (u, v) = (d.unit(), d.unit());
            let i = M + ((u * W as f32) as usize).min(W - 1);
            let j = M + ((v * H as f32) as usize).min(H - 1);
            let k = j * BW + i;
            let n = match d.unit() {
                p if p < 0.45 => 1,
                p if p < 0.85 => 4,
                _ if rich[k] > 0.5 => 14,
                _ => 2,
            };
            let long = d.unit() * TAU;
            for _ in 0..n {
                let (a, q) = (gauss(d, 0.10 * n as f32), gauss(d, 0.05 * n as f32));
                let (a, q) = (a.clamp(-1.8, 1.8), q.clamp(-0.8, 0.8));
                let x = self.x(i) + a * long.cos() - q * long.sin();
                let z = self.z(j) + (a * long.sin() + q * long.cos()) * 0.7;
                if self.s[k] < 0.3 + a.abs() {
                    continue;
                }
                let (cell, lev) = (one(d, &w.pages), d.range(-1.8, 0.0));
                let sway = u8::from(d.unit() < 0.3);
                b.card(d, [x, 0.0, z], cell, w.pale, lev, (0, sway, 0));
            }
        }
    }
}
