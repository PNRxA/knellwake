//! The map of an area, drawn as if by hand: ground, ways, water, hedges, walls, roofs, trees and graves from the same data the
//! picture of the world is made of. Engine-free and slow enough for a thread of its own.

use std::f32::consts::FRAC_PI_2;

use knell_sim::geom::{Rng, Shape};
use knell_sim::{Area, V2, v2};
use serde::Deserialize;

use super::atlas::{self, Seen};

/// Pixels for a metre.
pub const K: f32 = 2.0;
/// Paper around the ground, in metres.
const RIM: f32 = 6.0;

type Rgb = [u8; 3];
const PAPER: Rgb = [0xc2, 0xab, 0x7c];
/// Where nobody has been.
const BLANK: Rgb = [0x5d, 0x52, 0x40];
const FAINT: Rgb = [0x7a, 0x6c, 0x52];
const INK: Rgb = [0x35, 0x27, 0x26];
const WALL: Rgb = [0x4e, 0x40, 0x3c];
const HEDGE: Rgb = [0x4c, 0x63, 0x39];
const TREE: Rgb = [0x5d, 0x75, 0x41];
const ROOF: Rgb = [0x91, 0x4c, 0x36];
const WATER: Rgb = [0x5f, 0x87, 0x94];
const SAND: Rgb = [0xcf, 0xbd, 0x91];

/// What `area.json` of the view says, as far as it is of use here.
#[derive(Deserialize, Default)]
struct Plan {
    #[serde(default)]
    ground: Floor,
    #[serde(default)]
    place: Vec<Thing>,
    #[serde(default)]
    roofs: Vec<(String, [f32; 3], [f32; 3], f32)>,
}
/// mesh, x, z, degrees, stretch, height
type Thing = (String, f32, f32, f32, f32, f32, f32, f32);
#[derive(Deserialize, Default)]
struct Floor {
    #[serde(default)]
    ground: Vec<Patch>,
    #[serde(default)]
    paths: Vec<Path>,
    #[serde(default)]
    courts: Vec<Court>,
}
/// A floor in a building: x0 z0 x1 z1.
#[derive(Deserialize)]
struct Court {
    rect: [f32; 4],
    #[serde(default)]
    floor: String,
}
#[derive(Deserialize)]
struct Patch {
    kind: String,
    shape: Shape,
}
#[derive(Deserialize)]
struct Path {
    kind: String,
    points: Vec<[f32; 2]>,
    width: f32,
}

fn floor(kind: &str) -> Rgb {
    match kind {
        "grass" => [0xa3, 0xa3, 0x68],
        "mud" => [0xae, 0x8a, 0x5c],
        "earth" | "ash" => [0xb5, 0x97, 0x6b],
        "gravel" => [0xcb, 0xb8, 0x8e],
        "stubble" => [0xd2, 0xb0, 0x5c],
        "water" => WATER,
        "plank" => [0xa9, 0x7e, 0x55],
        // (Laid by somebody.)
        _ => [0xbb, 0xad, 0x95],
    }
}

/// The whole map, as if everything had been seen; with the bare outline beside it.
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    /// The place of the first pixel.
    lo: V2,
    all: Vec<Rgb>,
    bare: Vec<Rgb>,
    /// On which cell of what one has seen each pixel depends; beyond all of them: `u32::MAX`. (Found once: the paper is shown anew
    /// with every few steps, and in the middle of a fight.)
    cells: Vec<u32>,
}

struct Pen<'a> {
    s: &'a mut Sheet,
}

impl Pen<'_> {
    fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.s.w && (y as usize) < self.s.h {
            self.s.all[y as usize * self.s.w + x as usize] = c;
        }
    }

    /// Every pixel inside of a shape.
    fn inside(&self, shape: &Shape, mut each: impl FnMut(usize)) {
        let (lo, hi) = shape.bounds();
        let (w, h) = (self.s.w as i32, self.s.h as i32);
        let (a, b) = (self.s.pixel(lo), self.s.pixel(hi));
        for y in (a.1 as i32 - 1).max(0)..(b.1 as i32 + 2).min(h) {
            let z = self.s.place(0, y).z;
            if let Shape::Poly(c) = shape {
                // Row by row: from one edge to the next.
                let mut cuts: Vec<f32> = (0..c.len())
                    .filter_map(|i| {
                        let (p, q) = (c[i], c[(i + 1) % c.len()]);
                        let over = (p.z > z) != (q.z > z);
                        over.then(|| (q.x - p.x) * (z - p.z) / (q.z - p.z) + p.x)
                    })
                    .collect();
                cuts.sort_by(f32::total_cmp);
                for ab in cuts.chunks_exact(2) {
                    let from = ((ab[0] - self.s.lo.x) * K - 0.5).ceil().max(0.0) as i32;
                    let to = ((ab[1] - self.s.lo.x) * K - 0.5)
                        .floor()
                        .min(w as f32 - 1.0) as i32;
                    (from..=to).for_each(|x| each((y * w + x) as usize));
                }
            } else {
                for x in (a.0 as i32 - 1).max(0)..(b.0 as i32 + 2).min(w) {
                    if shape.contains(self.s.place(x, y)) {
                        each((y * w + x) as usize);
                    }
                }
            }
        }
    }

    fn line(&mut self, a: V2, b: V2, c: Rgb) {
        let (p, q) = (self.s.pixel(a), self.s.pixel(b));
        let n = (p.0 - q.0).abs().max((p.1 - q.1).abs()).ceil().max(1.0);
        for i in 0..=n as i32 {
            let u = i as f32 / n;
            let (x, y) = (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u);
            self.put(x as i32, y as i32, c);
        }
    }

    /// A thing that is as long as a bay of a wall.
    fn bay(&mut self, t: &Thing, c: Rgb) {
        // (Side walls are made lying along the other way.)
        let turn = t.3.to_radians() + if t.0.contains("side") { FRAC_PI_2 } else { 0.0 };
        let half = v2(turn.cos(), -turn.sin()) * (1.125 * t.4.abs().max(0.4));
        let at = v2(t.1, t.2);
        self.line(at - half, at + half, c);
    }
}

impl Sheet {
    /// `plan`: the text of the view's `area.json`. Without one there is the ground alone.
    pub fn draw(a: &Area, plan: &str) -> Self {
        let plan: Plan = serde_json::from_str(plan).unwrap_or_default();
        let (lo, size) = atlas::bounds(a);
        let lo = lo - v2(RIM, RIM);
        let (w, h) = (
            ((size.x + 2.0 * RIM) * K) as usize,
            ((size.z + 2.0 * RIM) * K) as usize,
        );
        let mut s = Self {
            w,
            h,
            lo,
            all: vec![PAPER; w * h],
            bare: vec![BLANK; w * h],
            cells: Vec::new(),
        };
        // Ground one can walk on.
        let mut ground = vec![false; w * h];
        let mut pen = Pen { s: &mut s };
        for x in &a.def.walk {
            pen.inside(x, |i| ground[i] = true);
        }
        for x in &a.def.block {
            pen.inside(x, |i| ground[i] = false);
        }
        let mut color = vec![PAPER; w * h];
        let first = plan.ground.ground.first();
        color.fill(first.map_or(SAND, |p| floor(&p.kind)));
        for p in &plan.ground.ground {
            let c = floor(&p.kind);
            pen.inside(&p.shape, |i| color[i] = c);
        }
        for p in &plan.ground.courts {
            let c = floor(&p.floor);
            let [x0, z0, x1, z1] = p.rect;
            let all = Shape::Poly(vec![v2(x0, z0), v2(x1, z0), v2(x1, z1), v2(x0, z1)]);
            pen.inside(&all, |i| color[i] = c);
        }
        for p in &plan.ground.paths {
            let c = floor(&p.kind);
            for ab in p.points.windows(2) {
                let wide = p.width.max(1.5);
                let part = Shape::Wall([ab[0][0], ab[0][1], ab[1][0], ab[1][1], wide]);
                pen.inside(&part, |i| color[i] = c);
            }
        }
        for x in &a.def.water {
            pen.inside(x, |i| color[i] = WATER);
        }
        let mut rng = Rng::new(u64::from(a.def.id) + 5);
        let grass = floor("grass");
        for i in 0..w * h {
            if !ground[i] {
                continue;
            }
            let mut c = color[i];
            let some = rng.below(100);
            if c == WATER && (i / w).is_multiple_of(4) && !(i % w / 5).is_multiple_of(3) {
                c = c.map(|v| v.saturating_add(26));
            } else if c == grass && some < 5 || c != WATER && some < 2 {
                c = c.map(|v| v.saturating_sub(24));
            }
            pen.s.all[i] = c;
        }
        // The edge of it in ink, and faintly for whoever has not been there.
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                let edge = !ground[i] && [i - 1, i + 1, i - w, i + w].iter().any(|j| ground[*j]);
                if edge {
                    pen.s.all[i] = INK;
                    pen.s.bare[i] = FAINT;
                }
            }
        }
        for t in &plan.place {
            let n = t.0.as_str();
            let any = |names: &[&str]| names.iter().any(|x| n.starts_with(x));
            let p = pen.s.pixel(v2(t.1, t.2));
            let (x, y) = (p.0 as i32, p.1 as i32);
            if any(&["hedge", "hurdle", "dry_", "groyne"]) || n == "dry" {
                pen.bay(t, if n.starts_with("hedge") { HEDGE } else { WALL });
            } else if any(&[
                "ruin",
                "sidewall",
                "parapet",
                "vault_wall",
                "vault_side",
                "vault_low",
                "crypt_w",
                "bay",
                "house",
                "hut_",
                "inn_",
                "barn",
                "quay_edge",
                "gable",
                "gatehouse",
            ]) {
                pen.bay(t, WALL);
            } else if any(&["tree", "oak", "rowan", "cypress", "yew"]) {
                for (dx, dy) in [(0, -2), (-1, -1), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0)] {
                    pen.put(x + dx, y + dy, if dy == 0 { HEDGE } else { TREE });
                }
                pen.put(x, y + 1, INK);
            } else if any(&["thorn"]) {
                pen.put(x, y, HEDGE);
                pen.put(x + 1, y, TREE);
            } else if any(&["grave", "tomb"]) && !n.starts_with("gravelight") {
                for (dx, dy) in [(0, -2), (-1, -1), (0, -1), (1, -1), (0, 0)] {
                    pen.put(x + dx, y + dy, WALL);
                }
            }
        }
        for (_, at, stretch, _) in &plan.roofs {
            let half = v2(
                1.125 * stretch[0].abs(),
                0.7 * stretch[2].abs().clamp(0.5, 2.5),
            );
            let at = v2(at[0], at[2]);
            let (a, b) = (pen.s.pixel(at - half), pen.s.pixel(at + half));
            for y in a.1 as i32..=b.1 as i32 {
                for x in a.0 as i32..=b.0 as i32 {
                    let c = if y % 3 == 0 { WALL } else { ROOF };
                    pen.put(x, y, c);
                }
            }
        }
        s.tear(a);
        s
    }

    pub fn pixel(&self, p: V2) -> (f32, f32) {
        ((p.x - self.lo.x) * K, (p.z - self.lo.z) * K)
    }

    pub fn place(&self, x: i32, y: i32) -> V2 {
        v2(
            self.lo.x + (x as f32 + 0.5) / K,
            self.lo.z + (y as f32 + 0.5) / K,
        )
    }

    /// The picture for somebody who has seen so much: three bytes for each pixel. The edge of it is uneven, as if one had
    /// drawn as one went.
    pub fn show(&self, a: &Area, seen: &Seen) -> Vec<u8> {
        let bits = seen.get(&a.def.key).map_or(&[][..], Vec::as_slice);
        let mut out = vec![0; self.cells.len() * 3];
        let both = self.all.iter().zip(&self.bare).zip(&self.cells);
        for (to, ((all, bare), cell)) in out.chunks_exact_mut(3).zip(both) {
            let on = atlas::is_on(bits, *cell as usize);
            to.copy_from_slice(if on { all } else { bare });
        }
        out
    }

    /// The edge of what one has seen is torn, always the same way.
    fn tear(&mut self, a: &Area) {
        let bounds = atlas::bounds(a);
        let mut rng = Rng::new(3);
        let mut cells = Vec::with_capacity(self.w * self.h);
        for y in 0..self.h {
            // (One throw for a few pixels: shreds, not dust.)
            let mut off = V2::ZERO;
            for x in 0..self.w {
                if x % 3 == 0 {
                    off = v2(rng.range(-1.6, 1.6), rng.range(-1.6, 1.6));
                }
                let p = self.place(x as i32, y as i32) + off;
                cells.push(atlas::cell(bounds, p).map_or(u32::MAX, |c| c as u32));
            }
        }
        self.cells = cells;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::Content;

    fn plan(key: &str) -> String {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/area");
        std::fs::read_to_string(format!("{dir}/{key}/area.json")).unwrap()
    }

    #[test]
    fn every_area_has_a_map_with_more_than_its_outline() {
        let c = Content::game().unwrap();
        for a in c.areas.iter().filter(|a| c.released(a.def.act)) {
            let key = &a.def.key;
            let s = Sheet::draw(a, &plan(key));
            let count = |c: Rgb| s.all.iter().filter(|x| **x == c).count();
            println!(
                "{key}: {} x {}, walls {}, hedges {}, roofs {}, water {}",
                s.w,
                s.h,
                count(WALL),
                count(HEDGE),
                count(ROOF),
                count(WATER)
            );
            // (Walls that stand on the edge cover its line.)
            let around = s.w + s.h;
            let lines = count(INK) + count(WALL);
            assert!(lines * 2 > around, "{key}: {lines} for {around}");
            assert!(s.w * s.h < 700_000, "{key}: too large to draw anew often");
            // Where one stands is drawn, where nobody was is blank.
            let mut seen = Seen::new();
            atlas::look_around(&mut seen, a, a.def.start);
            let from = std::time::Instant::now();
            let shown = s.show(a, &seen);
            println!("  shown in {:.1} ms", from.elapsed().as_secs_f32() * 1000.0);
            assert_eq!(shown.len(), s.w * s.h * 3);
            let new = shown
                .chunks(3)
                .filter(|p| **p != BLANK && **p != FAINT)
                .count();
            let least = 400.min(s.w * s.h / 12);
            assert!(new > least && new < s.w * s.h * 3 / 4, "{key}: {new}");
            if let Ok(dir) = std::env::var("CHARTS") {
                for i in 0..999 {
                    atlas::look_around(
                        &mut seen,
                        a,
                        a.def.start
                            + v2((i % 40) as f32 * 8.0 - 160.0, (i / 40) as f32 * 9.0 - 200.0),
                    );
                }
                let mut ppm = format!("P6 {} {} 255\n", s.w, s.h).into_bytes();
                ppm.extend(s.show(a, &seen));
                std::fs::write(format!("{dir}/{key}.ppm"), ppm).unwrap();
            }
        }
    }
}
