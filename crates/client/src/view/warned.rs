//! Which warnings' rims reach which part of the picture, so that effects can leave them free (`warned.gdshaderinc`). Engine-free.
//!
//! The picture is cut in the tiles of `lights.rs`, 16 x 16 pixels, with at most eight rims each. Most tiles have none: there an effect pays one look
//! into a small texture and nothing else, however many warnings are on.

use super::lights::{PPM, SP, TILE, project};

pub const PER_TILE: usize = 8;
/// So many warnings at once, the nearest ones.
pub const MOST: usize = 24;
/// How far a rim may lie from the middle of a tile that has to know it: half a tile on the floor, and the breadth of the rim.
const REACH: f32 = 0.47;

/// As the shaders have it. shape: number (0 circle, 1 cone, 2 lane, 3 ring), half width, half length, half angle or inner radius;
/// at: middle x z, sine and cosine of its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rim {
    pub shape: [f32; 4],
    pub at: [f32; 4],
}

impl Rim {
    /// Metres inside of the rim, negative outside; the same as `warn_in` in the shader.
    pub fn inside(&self, x: f32, z: f32) -> f32 {
        let ([k, w, l, arg], [cx, cz, sin, cos]) = (self.shape, self.at);
        let (ex, ez) = (x - cx, z - cz);
        let (qx, qz) = (ex * cos - ez * sin, ex * sin + ez * cos);
        let r = qx.hypot(qz);
        match k as u8 {
            0 => w - 0.04 - r,
            1 => {
                let a = (arg - qx.atan2(qz).abs()).clamp(-1.5, 1.5);
                (w - 0.04 - r).min(r * a.sin())
            }
            2 => (w - 0.04 - qx.abs()).min(l - 0.04 - qz.abs()),
            _ => (w - 0.04 - r).min(r - arg),
        }
    }
    /// How far it reaches from its middle at most.
    fn wide(&self) -> f32 {
        if self.shape[0] as u8 == 2 {
            self.shape[1].hypot(self.shape[2])
        } else {
            self.shape[1]
        }
    }
}

#[derive(Default)]
pub struct Tiles {
    /// RGBA8, (2 * tiles across) x tiles down; 255 = none
    pub ids: Vec<u8>,
    pub across: usize,
    pub down: usize,
    /// rims listed in all tiles together
    pub listed: usize,
}

impl Tiles {
    pub fn build(&mut self, size: [usize; 2], org: [f32; 2], rims: &[Rim]) {
        (self.across, self.down) = (size[0].div_ceil(TILE), size[1].div_ceil(TILE));
        self.ids.clear();
        self.ids.resize(self.across * self.down * PER_TILE, 255);
        self.listed = 0;
        let mut far = vec![f32::MAX; if rims.is_empty() { 0 } else { self.ids.len() }];
        for (i, rim) in rims.iter().take(MOST).enumerate() {
            let c = project([rim.at[0], 0.0, rim.at[1]], org);
            let r = (rim.wide() + REACH) * PPM;
            let span = |c: f32, r: f32, n: usize| {
                let t = |v: f32| (v / TILE as f32).floor().clamp(0.0, n as f32) as usize;
                t(c - r)..(t(c + r) + 1).min(n)
            };
            for ty in span(c[1], r * SP, self.down) {
                for tx in span(c[0], r, self.across) {
                    let mid = |t: usize| (t * TILE + TILE / 2) as f32;
                    let x = (org[0] + mid(tx)) / PPM;
                    let z = (org[1] + mid(ty)) / (PPM * SP);
                    let d = rim.inside(x, z).abs();
                    if d > REACH {
                        continue;
                    }
                    let slot = (ty * self.across + tx) * PER_TILE;
                    let slot = slot..slot + PER_TILE;
                    let (far, ids) = (&mut far[slot.clone()], &mut self.ids[slot]);
                    if let Some(at) = far.iter().position(|q| d < *q) {
                        self.listed += usize::from(ids[PER_TILE - 1] == 255);
                        far.copy_within(at..PER_TILE - 1, at + 1);
                        ids.copy_within(at..PER_TILE - 1, at + 1);
                        (far[at], ids[at]) = (d, i as u8);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: [usize; 2] = [648, 368];
    const ORG: [f32; 2] = [-324.0, -184.0];

    fn rim(k: f32, w: f32, l: f32, arg: f32, x: f32, z: f32, turn: f32) -> Rim {
        Rim {
            shape: [k, w, l, arg],
            at: [x, z, turn.sin(), turn.cos()],
        }
    }

    /// Wherever the line of a rim is drawn, its tile knows it.
    #[test]
    fn no_pixel_of_a_rim_is_forgotten() {
        let all = [
            rim(0.0, 1.6, 1.6, 0.0, -4.0, 0.7, 0.0),
            rim(1.0, 3.4, 3.4, 1.2, 1.0, -1.0, 0.7),
            rim(2.0, 0.7, 4.0, 0.0, 2.0, 2.0, 2.1),
            rim(3.0, 4.6, 4.6, 2.2, 0.0, 0.0, 0.0),
        ];
        let mut t = Tiles::default();
        t.build(SIZE, ORG, &all);
        let mut seen = 0;
        for y in 0..SIZE[1] {
            for x in 0..SIZE[0] {
                let wx = (ORG[0] + x as f32 + 0.5) / PPM;
                let wz = (ORG[1] + y as f32 + 0.5) / (PPM * SP);
                let slot = (y / TILE * t.across + x / TILE) * PER_TILE;
                for (i, r) in all.iter().enumerate() {
                    if (-0.02..0.13).contains(&r.inside(wx, wz)) {
                        seen += 1;
                        assert!(
                            t.ids[slot..slot + PER_TILE].contains(&(i as u8)),
                            "{i} at {x}, {y}"
                        );
                    }
                }
            }
        }
        assert!(seen > 5000, "{seen}");
    }

    /// The price does not grow with the number of warnings: this is what an effect pays for each of its pixels, on average over the picture.
    #[test]
    fn most_of_the_picture_pays_nothing() {
        // twelve lanes from one point, and as many circles and cones round it: far more than any fight has
        let mut all: Vec<Rim> = (0..12)
            .map(|i| i as f32 * std::f32::consts::TAU / 12.0)
            .map(|a| rim(2.0, 0.35, 2.4, 0.0, a.sin() * 2.4, a.cos() * 2.4, a))
            .collect();
        let star = |all: &[Rim]| {
            let mut t = Tiles::default();
            t.build(SIZE, ORG, all);
            let used = t.ids.chunks(PER_TILE).filter(|c| c[0] != 255).count();
            let tiles = (t.across * t.down) as f32;
            (t.listed as f32 / tiles, used as f32 / tiles)
        };
        let twelve = star(&all);
        for i in 0..12 {
            let (x, z) = ((i % 4) as f32 * 3.0 - 4.5, (i / 4) as f32 * 3.4 - 3.4);
            all.push(rim((i % 2) as f32, 1.5, 1.5, 0.9, x, z, i as f32));
        }
        let twenty_four = star(&all);
        println!("rims to look at for each pixel, tiles with any: {twelve:?}, {twenty_four:?}");
        assert!(twelve.0 < 1.2 && twenty_four.0 < 3.0);
        assert_eq!(star(&[]), (0.0, 0.0));
    }

    #[test]
    fn a_crowded_tile_keeps_the_nearest() {
        let all: Vec<Rim> = (0..20)
            .map(|i| rim(0.0, 1.0 + 0.02 * i as f32, 0.0, 0.0, 0.0, 0.0, 0.0))
            .collect();
        let mut t = Tiles::default();
        t.build(SIZE, ORG, &all);
        assert!(t.ids.chunks(PER_TILE).any(|c| c.iter().all(|i| *i != 255)));
    }
}
