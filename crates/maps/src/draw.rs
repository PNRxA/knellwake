//! A plain picture of a map, for whoever has to look at it before it is kept.

use std::fmt::Write;

use knell_sim::{Area, Depth, FindKind, V2, v2};

/// Pixels a metre.
const SCALE: f32 = 5.0;

/// As a PPM, which every picture program can read.
pub fn ppm(a: &Area) -> Vec<u8> {
    let all: Vec<(V2, V2)> = a.def.walk.iter().map(|s| s.bounds()).collect();
    let lo = all.iter().fold(v2(f32::MAX, f32::MAX), |m, b| {
        v2(m.x.min(b.0.x), m.z.min(b.0.z))
    }) - v2(2.0, 2.0);
    let hi = all.iter().fold(v2(f32::MIN, f32::MIN), |m, b| {
        v2(m.x.max(b.1.x), m.z.max(b.1.z))
    }) + v2(2.0, 2.0);
    let (w, h) = (
        ((hi.x - lo.x) * SCALE) as usize,
        ((hi.z - lo.z) * SCALE) as usize,
    );
    let mut head = String::new();
    let _ = write!(head, "P6\n{w} {h}\n255\n");
    let mut out = head.into_bytes();
    let d = &a.def;
    for y in 0..h {
        for x in 0..w {
            let p = lo + v2(x as f32, y as f32) * (1.0 / SCALE);
            out.extend(colour(a, d, p));
        }
    }
    out
}

fn colour(a: &Area, d: &knell_sim::AreaDef, p: V2) -> [u8; 3] {
    let near = |q: V2, r: f32| p.dist(q) < r;
    if near(d.start, 0.8) {
        return [255, 255, 255];
    }
    if d.waypoints.iter().any(|w| near(w.at, 0.6)) {
        return [255, 170, 40];
    }
    if d.exits.iter().any(|e| near(v2(e.at[0], e.at[1]), e.at[2])) {
        return [120, 255, 120];
    }
    if d.events
        .iter()
        .flat_map(|e| &e.points)
        .any(|q| near(*q, 0.8))
    {
        return [255, 120, 255];
    }
    for f in &d.finds {
        let (r, colour) = match f.kind {
            FindKind::Chest => (0.8, [255, 200, 60]),
            FindKind::Shrine => (1.0, [120, 230, 255]),
            FindKind::Note => (0.5, [240, 240, 240]),
            FindKind::Gold => (0.4, [230, 200, 90]),
            FindKind::Pot => (0.4, [170, 120, 80]),
        };
        if near(f.at, r) {
            return colour;
        }
    }
    for g in &d.groups {
        for w in g.walks.windows(2) {
            if knell_sim::geom::on_segment(p, w[0], w[1]).dist(p) < 0.12 {
                return [255, 140, 140];
            }
        }
        for s in g.waves.iter().flatten() {
            if near(s.at, 0.35) {
                return [255, 60, 60];
            }
        }
        let off = (p.dist(v2(g.zone[0], g.zone[1])) - g.zone[2]).abs();
        if off < 0.1 {
            return if g.side {
                [200, 160, 60]
            } else {
                [220, 80, 80]
            };
        }
    }
    if a.ground.clearance(p, u32::MAX) <= 0.0 {
        return if a.ground.air(p, u32::MAX) > 0.0 {
            [40, 50, 90]
        } else {
            [14, 14, 20]
        };
    }
    if a.ground.clearance(p, 0) <= 0.0 {
        return [240, 220, 90];
    }
    match a.waters.depth(p, 1.0) {
        Depth::Dry => [96, 92, 104],
        Depth::Wade => [84, 100, 130],
        Depth::Deep => [50, 80, 140],
    }
}
