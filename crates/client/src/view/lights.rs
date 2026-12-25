//! Which lights reach which part of the screen. Engine-free.
//!
//! An area may hold hundreds of lights; a pixel must look at a few. Each frame the lights that touch the picture (at most 64) are written to a small
//! float texture together with the bodies that stand in them (8 each), and the picture is cut in tiles of 16 x 16 pixels with 8 light numbers each.

/// Low-resolution pixels per metre, height stretch, sine and cosine of the camera pitch: as in `common.gdshaderinc`.
pub const PPM: f32 = 46.0;
pub const YS: f32 = 1.2;
pub const SP: f32 = 0.64;
pub const CP: f32 = 0.768_375;

pub const MAX_LIGHTS: usize = 64;
pub const MAX_BODIES: usize = 8;
pub const PER_TILE: usize = 8;
pub const TILE: usize = 16;
pub const ROWS: usize = 2 + MAX_BODIES;

/// Colour of a light; the numbers are those of `resolve.gdshader`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Hue {
    #[default]
    Candle = 1,
    Soul = 2,
    Crimson = 3,
    White = 4,
    Glass = 5,
    /// soft light that follows the local warden
    Warden = 6,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Light {
    pub p: [f32; 3],
    pub r: f32,
    /// strength in shade steps
    pub s: f32,
    pub hue: Hue,
    pub casts: bool,
}

/// Something upright that cuts a wedge out of a pool of light.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub h: f32,
}

/// World position -> pixel of the picture whose upper left corner is the world pixel `org`.
pub fn project(p: [f32; 3], org: [f32; 2]) -> [f32; 2] {
    [
        p[0] * PPM - org[0],
        -(p[1] * YS * CP - p[2] * SP) * PPM - org[1],
    ]
}

#[derive(Default)]
pub struct Tables {
    /// RGBA32F, MAX_LIGHTS x ROWS
    pub lights: Vec<f32>,
    /// RGBA8, (2 * tiles across) x tiles down
    pub tiles: Vec<u8>,
    pub across: usize,
    pub down: usize,
    pub used: usize,
    /// most lights that wanted one tile, for the review overlay and tests
    pub crowding: usize,
}

impl Tables {
    pub fn build(&mut self, size: [usize; 2], org: [f32; 2], all: &[Light], bodies: &[Body]) {
        self.across = size[0].div_ceil(TILE);
        self.down = size[1].div_ceil(TILE);
        self.lights.clear();
        self.lights.resize(MAX_LIGHTS * ROWS * 4, 0.0);
        self.tiles.clear();
        self.tiles.resize(self.across * self.down * PER_TILE, 255);
        self.crowding = 0;
        // height counts 0.8 in the shader's distance: that makes the footprint this much taller than wide
        let tall = ((YS * CP / 0.8).powi(2) + SP * SP).sqrt();
        let mut seen: Vec<(f32, Light, [f32; 2])> = all
            .iter()
            .filter_map(|l| {
                let c = project(l.p, org);
                let (rx, ry) = (l.r * PPM, l.r * PPM * tall);
                let on = c[0] + rx > 0.0
                    && c[0] - rx < size[0] as f32
                    && c[1] + ry > 0.0
                    && c[1] - ry < size[1] as f32
                    && l.s > 0.05;
                on.then_some((l.s * l.r, *l, c))
            })
            .collect();
        seen.sort_by(|a, b| b.0.total_cmp(&a.0));
        seen.truncate(MAX_LIGHTS);
        self.used = seen.len();
        let mut score = vec![0.0f32; self.across * self.down * PER_TILE];
        let mut want = vec![0usize; self.across * self.down];
        for (i, (_, l, c)) in seen.iter().enumerate() {
            let mut near: Vec<(f32, &Body)> = Vec::new();
            if l.casts {
                near.extend(bodies.iter().filter_map(|b| {
                    let d = (b.x - l.p[0]).hypot(b.z - l.p[2]);
                    (d < l.r).then_some((d - b.r, b))
                }));
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
                near.truncate(MAX_BODIES);
            }
            let mut put = |row: usize, v: [f32; 4]| {
                let at = (row * MAX_LIGHTS + i) * 4;
                self.lights[at..at + 4].copy_from_slice(&v);
            };
            put(0, [l.p[0], l.p[1], l.p[2], l.r]);
            put(1, [l.s, f32::from(l.hue as u8), near.len() as f32, 0.0]);
            for (k, (_, b)) in near.iter().enumerate() {
                put(2 + k, [b.x, b.z, b.r, b.h]);
            }
            let (rx, ry) = (l.r * PPM, l.r * PPM * tall);
            let span = |c: f32, r: f32, n: usize| {
                let a = ((c - r) / TILE as f32).floor().max(0.0) as usize;
                let b = ((c + r) / TILE as f32).floor().max(0.0) as usize;
                a..(b + 1).min(n)
            };
            for ty in span(c[1], ry, self.down) {
                for tx in span(c[0], rx, self.across) {
                    let gap = |c: f32, t: usize| {
                        let (a, b) = ((t * TILE) as f32, ((t + 1) * TILE) as f32);
                        (a - c).max(c - b).max(0.0)
                    };
                    let d2 = (gap(c[0], tx) / rx).powi(2) + (gap(c[1], ty) / ry).powi(2);
                    if d2 >= 1.0 {
                        continue;
                    }
                    let t = ty * self.across + tx;
                    want[t] += 1;
                    let s = l.s * (1.0 - d2);
                    let slot = t * PER_TILE..(t + 1) * PER_TILE;
                    let (sc, ids) = (&mut score[slot.clone()], &mut self.tiles[slot]);
                    if let Some(at) = sc.iter().position(|q| s > *q) {
                        sc.copy_within(at..PER_TILE - 1, at + 1);
                        ids.copy_within(at..PER_TILE - 1, at + 1);
                        sc[at] = s;
                        ids[at] = i as u8;
                    }
                }
            }
        }
        self.crowding = want.into_iter().max().unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp(x: f32, z: f32, r: f32) -> Light {
        Light {
            p: [x, 0.5, z],
            r,
            s: 2.5,
            hue: Hue::Candle,
            casts: true,
        }
    }
    const SIZE: [usize; 2] = [648, 368];
    fn org(x: f32, z: f32) -> [f32; 2] {
        [x * PPM - 324.0, z * SP * PPM - 184.0]
    }

    #[test]
    fn far_lights_cost_nothing() {
        let all: Vec<Light> = (0..400).map(|i| lamp(i as f32 * 2.0, 0.0, 1.5)).collect();
        let mut t = Tables::default();
        t.build(SIZE, org(400.0, 0.0), &all, &[]);
        assert!(t.used > 4 && t.used < 12, "{}", t.used);
    }

    #[test]
    fn a_light_is_listed_where_it_shines_and_only_there() {
        let mut t = Tables::default();
        t.build(SIZE, org(0.0, 0.0), &[lamp(0.0, 0.0, 1.0)], &[]);
        let at = |x: usize, y: usize| t.tiles[(y / TILE * t.across + x / TILE) * PER_TILE];
        assert_eq!(at(324, 184), 0);
        assert_eq!(at(324 + 40, 184), 0);
        assert_eq!(at(324 + 90, 184), 255);
        assert_eq!(at(10, 10), 255);
    }

    #[test]
    fn a_crowded_tile_keeps_the_strongest() {
        let mut all: Vec<Light> = (0..20).map(|_| lamp(0.0, 0.0, 2.0)).collect();
        all[13].s = 9.0;
        let mut t = Tables::default();
        t.build(SIZE, org(0.0, 0.0), &all, &[]);
        assert_eq!(t.crowding, 20);
        let tile = (184 / TILE * t.across + 324 / TILE) * PER_TILE;
        let first = t.tiles[tile] as usize;
        assert_eq!(t.lights[(MAX_LIGHTS + first) * 4], 9.0);
        assert!(t.tiles[tile..tile + PER_TILE].iter().all(|i| *i != 255));
    }

    #[test]
    fn the_nearest_bodies_cast_shadows() {
        let bodies: Vec<Body> = (1..30)
            .map(|i| Body {
                x: i as f32 * 0.1,
                z: 0.0,
                r: 0.3,
                h: 1.8,
            })
            .collect();
        let mut t = Tables::default();
        t.build(SIZE, org(0.0, 0.0), &[lamp(0.0, 0.0, 2.0)], &bodies);
        assert_eq!(t.lights[MAX_LIGHTS * 4 + 2], MAX_BODIES as f32);
        assert!((t.lights[MAX_LIGHTS * 2 * 4] - 0.1).abs() < 1e-6);
    }
}
