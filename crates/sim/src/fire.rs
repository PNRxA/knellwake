//! Stubble, and how it burns: in pieces of one square metre, from each to its neighbours, faster
//! with the wind. What has burnt grows again after a while.

use std::collections::BTreeMap;

use crate::content::{AreaDef, PatchKind};
use crate::geom::{Rng, Shape, V2, v2};

/// A piece burns for so many seconds.
pub const BURNS: f32 = 3.0;
/// It hurts whoever stands on it from so many seconds after it caught fire (one sees it coming).
pub const CATCHES: f32 = 0.35;
/// Health it costs a player every half second, at level 1.
pub const FIRE_HURTS: f32 = 5.0;
/// Chance a second to go on to one neighbour.
const SPREADS: f32 = 0.42;
/// Bare for so long afterwards.
pub const BARE: f32 = 40.0;

/// Where stubble grows. The same on both sides, from the data.
#[derive(Debug, Default)]
pub struct Stubble {
    origin: V2,
    w: usize,
    cells: Vec<bool>,
}

impl Stubble {
    pub fn new(def: &AreaDef) -> Self {
        let mine = |p: &&crate::content::PatchDef| p.kind == PatchKind::Stubble;
        let shapes: Vec<&Shape> = def.patches.iter().filter(mine).map(|p| &p.shape).collect();
        let bounds = shapes.iter().map(|s| s.bounds()).reduce(|a, b| {
            let lo = v2(a.0.x.min(b.0.x), a.0.z.min(b.0.z));
            (lo, v2(a.1.x.max(b.1.x), a.1.z.max(b.1.z)))
        });
        let Some((lo, hi)) = bounds else {
            return Self::default();
        };
        let (w, h) = ((hi.x - lo.x).ceil() as usize, (hi.z - lo.z).ceil() as usize);
        let mut s = Self {
            origin: lo,
            w,
            cells: vec![false; w * h],
        };
        for c in 0..w * h {
            let p = s.at(c as u16);
            s.cells[c] = shapes.iter().any(|s| s.contains(p));
        }
        s
    }

    /// The middle of a piece.
    pub fn at(&self, cell: u16) -> V2 {
        let (c, w) = (usize::from(cell), self.w.max(1));
        self.origin + v2((c % w) as f32 + 0.5, (c / w) as f32 + 0.5)
    }

    /// The piece at `p`, if there is stubble.
    pub fn cell(&self, p: V2) -> Option<u16> {
        let d = p - self.origin;
        if d.x < 0.0 || d.z < 0.0 || d.x >= self.w as f32 {
            return None;
        }
        let i = d.z as usize * self.w + d.x as usize;
        self.cells
            .get(i)
            .copied()
            .unwrap_or(false)
            .then_some(i as u16)
    }

    /// Fits into the numbers of the wire.
    pub fn fits(&self) -> bool {
        self.cells.len() <= usize::from(u16::MAX)
    }
}

/// What burns in one area.
#[derive(Debug, Default)]
pub struct Fires {
    /// Since when, in ms.
    pub burning: BTreeMap<u16, u32>,
    bare: BTreeMap<u16, u32>,
}

impl Fires {
    /// Sets fire to a piece. `false`: it burns already, or there is nothing left to burn.
    pub fn light(&mut self, cell: u16, at: u32) -> bool {
        if self.burning.contains_key(&cell) || self.bare.contains_key(&cell) {
            return false;
        }
        self.burning.insert(cell, at);
        true
    }

    pub fn hot(&self, s: &Stubble, p: V2, at: u32) -> bool {
        let since = s.cell(p).and_then(|c| self.burning.get(&c));
        since.is_some_and(|t| at.saturating_sub(*t) as f32 > CATCHES * 1000.0)
    }

    /// Spreads and goes out. Returns what has caught fire.
    pub fn step(&mut self, s: &Stubble, at: u32, dt: f32, wind: V2, rng: &mut Rng) -> Vec<u16> {
        self.bare.retain(|_, until| at < *until);
        let mut new = Vec::new();
        for (c, since) in &self.burning {
            // (A moment, before it goes on.)
            if at.saturating_sub(*since) < 500 {
                continue;
            }
            let p = s.at(*c);
            for d in [v2(1.0, 0.0), v2(-1.0, 0.0), v2(0.0, 1.0), v2(0.0, -1.0)] {
                let with = 1.0 + 3.0 * d.dot(wind).max(0.0);
                if rng.unit() < SPREADS * with * dt {
                    new.extend(s.cell(p + d));
                }
            }
        }
        let over: Vec<u16> = self
            .burning
            .iter()
            .filter(|(_, t)| at.saturating_sub(**t) as f32 >= BURNS * 1000.0)
            .map(|(c, _)| *c)
            .collect();
        for c in over {
            self.burning.remove(&c);
            self.bare.insert(c, at + (BARE * 1000.0) as u32);
        }
        new.retain(|c| self.light(*c, at));
        new
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}
