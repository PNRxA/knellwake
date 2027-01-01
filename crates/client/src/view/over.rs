//! Things that lie in the way and stop nobody: a fallen tree, sacks, a low board. Whoever goes there steps on them, instead of wading through.

use godot::prelude::*;

use super::assets::Assets;

/// All that is low enough for one stride and firm enough to fight on; not tables, carts, baskets
const LOW: [&str; 18] = [
    "fallen_tree",
    "fallen_cross",
    "wall_stub",
    "ox_bones",
    "flour_sacks",
    "pumpkins",
    "jug_heap",
    "pilgrim_pack",
    "habit_heap",
    "book_drift",
    "angel_down",
    "crock_broken",
    "skull_heap",
    "sc_drift",
    "sc_flat",
    "sc_sleeper",
    "sc_ceiling",
    "sc_ceiling_b",
];
/// metres of a cell
const CELL: f32 = 0.12;
/// Nobody steps higher: what stands up further is a twig or a handle.
const MOST: f32 = 0.62;

/// How high a thing is, seen from above.
struct Top {
    at: Transform3D,
    lo: (f32, f32),
    wide: usize,
    top: Vec<f32>,
    /// how far from its middle it still counts, squared
    far: f32,
}
#[derive(Default)]
pub struct Over(Vec<Top>);
impl Over {
    pub fn add(&mut self, a: &Assets, mesh: &str, at: Transform3D) {
        if !LOW.contains(&mesh) {
            return;
        }
        let raw = a.raw(mesh);
        let v: Vec<Vector3> = raw.v.iter().map(|p| at.basis * *p).collect();
        self.0.push(Top::of(&v, &raw.i, at.origin));
    }
    /// How high a foot stands at this place, 0 on the bare ground.
    pub fn at(&self, p: Vector3) -> f32 {
        let near = |t: &&Top| (p.x - t.at.origin.x).powi(2) + (p.z - t.at.origin.z).powi(2) < t.far;
        self.0
            .iter()
            .filter(near)
            .map(|t| t.under(p.x - t.at.origin.x, p.z - t.at.origin.z))
            .fold(0.0, f32::max)
    }
}
impl Top {
    /// From triangles that are turned and stretched already, round their own origin.
    fn of(v: &[Vector3], index: &[i32], origin: Vector3) -> Self {
        let least = |f: fn(&Vector3) -> f32| v.iter().map(f).fold(f32::MAX, f32::min);
        let most = |f: fn(&Vector3) -> f32| v.iter().map(f).fold(f32::MIN, f32::max);
        let lo = (least(|p| p.x), least(|p| p.z));
        let size = (most(|p| p.x) - lo.0, most(|p| p.z) - lo.1);
        let wide = (size.0 / CELL) as usize + 1;
        let deep = (size.1 / CELL) as usize + 1;
        let mut top = vec![0.0f32; wide * deep];
        for t in index.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| v[i as usize]);
            let n = ((b - a).length().max((c - a).length()) / (CELL * 0.6))
                .ceil()
                .max(1.0);
            for i in 0..=n as i32 {
                for j in 0..=n as i32 - i {
                    let p = a + (b - a) * (i as f32 / n) + (c - a) * (j as f32 / n);
                    let k = ((p.z - lo.1) / CELL) as usize * wide + ((p.x - lo.0) / CELL) as usize;
                    if p.y <= MOST && k < top.len() {
                        top[k] = top[k].max(p.y);
                    }
                }
            }
        }
        let reach = |p: &Vector3| p.x * p.x + p.z * p.z;
        Self {
            at: Transform3D::new(Basis::IDENTITY, origin),
            lo,
            wide,
            top,
            far: v.iter().map(reach).fold(0.0, f32::max),
        }
    }
    /// A foot has some width: the middle of what lies under it, not the highest twig.
    fn under(&self, x: f32, z: f32) -> f32 {
        let deep = self.top.len() / self.wide;
        let cell = |dx: f32, dz: f32| {
            let (i, j) = ((x + dx - self.lo.0) / CELL, (z + dz - self.lo.1) / CELL);
            if i < 0.0 || j < 0.0 || i as usize >= self.wide || j as usize >= deep {
                return 0.0;
            }
            self.top[j as usize * self.wide + i as usize]
        };
        let r = 0.16;
        let mut all = [
            cell(0.0, 0.0),
            cell(-r, 0.0),
            cell(r, 0.0),
            cell(0.0, -r),
            cell(0.0, r),
        ];
        all.sort_by(f32::total_cmp);
        all[3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_stands_on_a_log_and_beside_it_on_the_ground() {
        // a lid of 4 x 0.6 m, 0.4 m up, and a twig that stands far above it
        let y = 0.4;
        let v = [
            Vector3::new(-2.0, y, -0.3),
            Vector3::new(2.0, y, -0.3),
            Vector3::new(2.0, y, 0.3),
            Vector3::new(-2.0, y, 0.3),
            Vector3::new(1.0, 1.5, 0.0),
        ];
        let t = Top::of(&v, &[0, 1, 2, 0, 2, 3, 0, 1, 4], Vector3::ZERO);
        assert!(
            (t.under(0.0, 0.0) - 0.4).abs() < 0.2,
            "{}",
            t.under(0.0, 0.0)
        );
        assert!((t.under(-1.5, 0.1) - 0.4).abs() < 0.01);
        assert_eq!(t.under(0.0, 0.9), 0.0);
        assert_eq!(t.under(3.0, 0.0), 0.0);
    }
}
