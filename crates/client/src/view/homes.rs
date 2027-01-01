//! Houses made of parts (`tools/artgen/oldhouses.py`): walls, a roof, and a few boxes that throw the shadow. Walls and roof give way each on its own, and
//! only where they really cover somebody: it is known for every spot of a part how near to the camera it is.

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::{MeshInstance3D, Node3D};
use godot::prelude::*;

use super::assets::{Assets, param};
use super::fx::{Fx, snap};

type V3 = Vector3;

/// name, x, z, yaw in degrees, side (-1: mirrored)
pub type Home = (String, f32, f32, f32, f32);
/// A metre of height covers so many metres of floor behind it.
const COVERS: f32 = 1.44;
/// Metres of a square of a veil.
const GRAIN: f32 = 0.25;
/// How tall somebody is, for being hidden.
const TALL: f32 = 1.7;
/// The shadow falls so far beyond the house.
const SHADE: f32 = 4.0;

/// What a part covers, laid onto the floor along the look of the camera: for each square how far south the covering spot is.
#[derive(Default)]
struct Veil {
    x: f32,
    z: f32,
    wide: usize,
    south: Vec<f32>,
}
impl Veil {
    /// From the corners of its triangles, in metres of the map.
    fn new(corners: &[V3]) -> Self {
        let on = |p: V3| (p.x, p.z - COVERS * p.y);
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for p in corners {
            let q = on(*p);
            lo = (lo.0.min(q.0), lo.1.min(q.1));
            hi = (hi.0.max(q.0), hi.1.max(q.1));
        }
        if corners.is_empty() {
            return Self::default();
        }
        let many = |a: f32, b: f32| ((b - a) / GRAIN) as usize + 1;
        let (wide, deep) = (many(lo.0, hi.0), many(lo.1, hi.1));
        let mut v = Self {
            x: lo.0,
            z: lo.1,
            wide,
            south: vec![f32::MIN; wide * deep],
        };
        for t in corners.as_chunks::<3>().0 {
            let [a, b, c] = *t;
            let long = (b - a).length().max((c - a).length()).max((c - b).length());
            let n = (long / (GRAIN * 0.8)).ceil().max(1.0) as usize;
            for i in 0..=n {
                for j in 0..=n - i {
                    let (s, t) = (i as f32 / n as f32, j as f32 / n as f32);
                    let p = a + (b - a) * s + (c - a) * t;
                    let q = on(p);
                    if let Some(i) = v.square(q.0, q.1) {
                        v.south[i] = v.south[i].max(p.z);
                    }
                }
            }
        }
        v
    }
    fn square(&self, x: f32, z: f32) -> Option<usize> {
        let (i, j) = ((x - self.x) / GRAIN, (z - self.z) / GRAIN);
        let k = j as usize * self.wide + i as usize;
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.wide && k < self.south.len()).then_some(k)
    }
    /// Whether any of it lies over somebody who stands there, or over a spot on the floor.
    fn touches(&self, p: V3) -> bool {
        [-0.35, 0.0, 0.35].iter().any(|x| {
            (0..10).any(|k| {
                let up = COVERS * TALL * (k as f32 - 0.5) / 8.0;
                let over = self.square(p.x + x, p.z - up);
                over.is_some_and(|i| self.south[i] > p.z + 0.25)
            })
        })
    }
    /// Whether it covers a good part of somebody who stands there.
    fn hides(&self, p: V3) -> bool {
        let mut n = 0;
        for x in [-0.3, 0.0, 0.3] {
            for k in 0..6 {
                let up = COVERS * TALL * (k as f32 + 0.5) / 6.0;
                let over = self.square(p.x + x, p.z - up);
                n += usize::from(over.is_some_and(|i| self.south[i] > p.z + 0.25));
            }
        }
        n >= 5
    }
}

/// One part that is seen.
struct Part {
    mesh: String,
    sub: usize,
    veil: Veil,
    node: Option<Gd<MeshInstance3D>>,
    /// 0 whole .. 1 only a grid of it
    faded: f32,
}
struct House {
    at: Transform3D,
    /// what the picture has to touch for it to stand: x0 z0 x1 z1, laid onto the floor
    reach: [f32; 4],
    parts: [Part; 2],
    shade: (String, Option<Gd<MeshInstance3D>>),
}
#[derive(Default)]
pub struct Homes(Vec<House>);

fn corners(a: &Assets, mesh: &str, at: &Transform3D) -> Vec<V3> {
    let raw = a.raw(mesh);
    raw.i.iter().map(|i| *at * raw.v[*i as usize]).collect()
}

impl Homes {
    pub fn new(a: &Assets, all: &[Home]) -> Self {
        let one = |(i, (name, x, z, yaw, side)): (usize, &Home)| {
            let turn = Basis::from_axis_angle(V3::UP, yaw.to_radians());
            let turn = turn * Basis::from_scale(V3::new(*side, 1.0, 1.0));
            let at = Transform3D::new(turn, snap(V3::new(*x, 0.0, *z)));
            let mut reach = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            let parts = ["w", "r"].map(|k| {
                let mesh = format!("{name}_{k}");
                // (Asking for it now also makes it: later, on the way, there is no time for that.)
                a.mesh(&mesh);
                let all = corners(a, &mesh, &at);
                for p in &all {
                    let z = p.z - COVERS * p.y;
                    reach[0] = reach[0].min(p.x);
                    reach[1] = reach[1].min(z);
                    reach[2] = reach[2].max(p.x);
                    reach[3] = reach[3].max(p.z);
                }
                Part {
                    mesh,
                    sub: 30 + (i * 2 + usize::from(k == "r")) % 90,
                    veil: Veil::new(&all),
                    node: None,
                    faded: 0.0,
                }
            });
            let shade = format!("{name}_s");
            a.mesh(&shade);
            House {
                at,
                reach,
                parts,
                shade: (shade, None),
            }
        };
        Self(all.iter().enumerate().map(one).collect())
    }

    /// Those that the picture round `c`, or their shadow in it, can show are there; the others are not.
    pub fn near(&mut self, a: &Assets, root: &mut Gd<Node3D>, c: V3, half: (f32, f32)) {
        for h in &mut self.0 {
            let [x0, z0, x1, z1] = h.reach;
            let within = |more: f32| {
                x1 + SHADE + more > c.x - half.0
                    && x0 - more < c.x + half.0
                    && z1 + SHADE + more > c.z - half.1
                    && z0 - more < c.z + half.1
            };
            let there = h.shade.1.is_some();
            if !there && within(2.0) {
                for p in &mut h.parts {
                    let mut n = a.named(&p.mesh, 13.0, p.sub);
                    n.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                    n.set_transform(h.at);
                    root.add_child(&n);
                    (p.node, p.faded) = (Some(n), 0.0);
                }
                let mut n = a.named(&h.shade.0, 13.0, 0);
                n.set_cast_shadows_setting(ShadowCastingSetting::SHADOWS_ONLY);
                n.set_transform(h.at);
                root.add_child(&n);
                h.shade.1 = Some(n);
            } else if there && !within(6.0) {
                let parts = h.parts.iter_mut().filter_map(|p| p.node.take());
                for mut n in parts.chain(h.shade.1.take()) {
                    n.queue_free();
                }
            }
        }
    }

    /// Whatever covers one of these turns to a grid, as other things do, but only that part.
    pub fn part(&mut self, seen: &[V3], dt: f32) {
        for h in &mut self.0 {
            for p in &mut h.parts {
                let Some(n) = p.node.as_mut() else { continue };
                // (A beam is thin: it never covers a good part of anybody, but what it lies across is cut in two.)
                let beam = p.mesh.starts_with("beam_");
                let over = |w: &V3| {
                    if beam {
                        p.veil.touches(*w)
                    } else {
                        p.veil.hides(*w)
                    }
                };
                let hide = seen.iter().any(over);
                let to = if hide { 1.0 } else { 0.0 };
                if to != p.faded {
                    p.faded += (to - p.faded).clamp(-dt / 0.25, dt / 0.25);
                    let grid = 1.51 + 0.49 * p.faded;
                    param(n, "fade", if p.faded > 0.0 { grid } else { 0.0 });
                }
            }
        }
    }
}

/// Where somebody lives there is smoke.
pub fn smoke(fx: &mut Fx, all: &[[f32; 3]], near: impl Fn(f32, f32, f32) -> bool) {
    for (i, [x, y, z]) in all.iter().enumerate() {
        // (High up: it is seen far north of where it is.)
        if near(*x, z - COVERS * y, 4.0) {
            let lean = V3::new(1.3, 0.0, 0.0);
            let look = (fx.ramp_rain(), -1.2, true);
            fx.plume(
                900 + i as u32,
                V3::new(*x, y - 0.6, *z),
                16,
                (lean, 2.4, 0.22),
                look,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_hides_whoever_is_behind_it_and_nobody_before_it() {
        // Four metres broad, two high, on the line z = 0.
        let (a, b) = (V3::new(-2.0, 0.0, 0.0), V3::new(2.0, 0.0, 0.0));
        let (c, d) = (V3::new(2.0, 2.0, 0.0), V3::new(-2.0, 2.0, 0.0));
        let v = Veil::new(&[a, b, c, a, c, d]);
        assert!(v.hides(V3::new(0.0, 0.0, -0.6)));
        assert!(v.hides(V3::new(1.0, 0.0, -1.8)));
        assert!(!v.hides(V3::new(0.0, 0.0, -3.2)), "only the feet");
        assert!(!v.hides(V3::new(0.0, 0.0, 0.5)), "in front of it");
        assert!(!v.hides(V3::new(3.0, 0.0, -1.0)), "beside it");
        // The same as a roof on top of a wall: it leaves whoever stands close behind the wall alone, and hides those further off.
        let up = V3::new(0.0, 3.0, 0.0);
        let r = Veil::new(&[a + up, b + up, c + up, a + up, c + up, d + up]);
        assert!(!r.hides(V3::new(0.0, 0.0, -1.0)) && r.hides(V3::new(0.0, 0.0, -5.0)));
        assert!(!Veil::new(&[]).hides(V3::ZERO));
        // A beam across a room, a hand high, two and a half metres up.
        let (low, high) = (V3::new(0.0, 2.5, 0.0), V3::new(0.0, 2.7, 0.0));
        let b = Veil::new(&[a + low, b + low, b + high, a + low, b + high, a + high]);
        let over = |z: f32| b.touches(V3::new(0.5, 0.0, z));
        assert!(!over(0.0) && !over(-0.6), "one walks under it");
        assert!(
            over(-1.6) && over(-2.6) && over(-3.6),
            "over the head, the belt, the feet"
        );
        assert!(!over(-4.6) && !b.hides(V3::new(0.5, 0.0, -2.6)));
    }
}
