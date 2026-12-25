//! Points, shapes and random numbers. The ground is flat: x to the right, z down the screen.

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

use knell_protocol::{Angle, Pos};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(from = "[f32; 2]")]
pub struct V2 {
    pub x: f32,
    pub z: f32,
}

pub const fn v2(x: f32, z: f32) -> V2 {
    V2 { x, z }
}

impl V2 {
    pub const ZERO: V2 = v2(0.0, 0.0);

    pub fn dot(self, o: V2) -> f32 {
        self.x * o.x + self.z * o.z
    }
    pub fn cross(self, o: V2) -> f32 {
        self.x * o.z - self.z * o.x
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn dist(self, o: V2) -> f32 {
        (self - o).len()
    }
    /// Length 1, or zero for (nearly) nothing.
    pub fn unit(self) -> V2 {
        let l = self.len();
        if l < 1e-5 { V2::ZERO } else { self * (1.0 / l) }
    }
    pub fn at_most(self, max: f32) -> V2 {
        let l = self.len();
        if l > max { self * (max / l) } else { self }
    }
    /// A quarter turn.
    pub fn side(self) -> V2 {
        v2(-self.z, self.x)
    }
    /// 0 along +x, a quarter turn along +z.
    pub fn angle(self) -> f32 {
        self.z.atan2(self.x)
    }
    pub fn from_angle(a: f32) -> V2 {
        v2(a.cos(), a.sin())
    }
}

impl From<[f32; 2]> for V2 {
    fn from([x, z]: [f32; 2]) -> Self {
        v2(x, z)
    }
}
impl From<Pos> for V2 {
    fn from(p: Pos) -> Self {
        v2(p.x(), p.z())
    }
}
impl From<V2> for Pos {
    fn from(p: V2) -> Self {
        Pos::new(p.x, p.z)
    }
}
impl From<Angle> for V2 {
    fn from(a: Angle) -> Self {
        V2::from_angle(a.radians())
    }
}
impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        v2(self.x + o.x, self.z + o.z)
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        *self = *self + o;
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        v2(self.x - o.x, self.z - o.z)
    }
}
impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        v2(self.x * k, self.z * k)
    }
}
impl Neg for V2 {
    type Output = V2;
    fn neg(self) -> V2 {
        v2(-self.x, -self.z)
    }
}

/// The smallest turn from `a` to `b`, -pi to pi.
pub fn turn(a: f32, b: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (b - a + PI).rem_euclid(TAU) - PI
}

/// The point of the segment `a`-`b` nearest to `p`.
pub fn on_segment(p: V2, a: V2, b: V2) -> V2 {
    let d = b - a;
    let l = d.dot(d);
    let t = if l < 1e-9 { 0.0 } else { (p - a).dot(d) / l };
    a + d * t.clamp(0.0, 1.0)
}

/// A shape on the ground, as in the data files: `{"poly": [[x, z], ...]}`, `{"circle": [x, z, r]}`
/// or `{"wall": [x1, z1, x2, z2, thickness]}`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Poly(Vec<V2>),
    Circle([f32; 3]),
    Wall([f32; 5]),
}

impl Shape {
    pub fn contains(&self, p: V2) -> bool {
        match self {
            Shape::Poly(c) => {
                let mut inside = false;
                let mut j = c.len().wrapping_sub(1);
                for i in 0..c.len() {
                    let (a, b) = (c[i], c[j]);
                    if (a.z > p.z) != (b.z > p.z)
                        && p.x < (b.x - a.x) * (p.z - a.z) / (b.z - a.z) + a.x
                    {
                        inside = !inside;
                    }
                    j = i;
                }
                inside
            }
            Shape::Circle([x, z, r]) => p.dist(v2(*x, *z)) < *r,
            Shape::Wall([x1, z1, x2, z2, w]) => {
                p.dist(on_segment(p, v2(*x1, *z1), v2(*x2, *z2))) < w / 2.0
            }
        }
    }

    /// Points along its edge, `step` apart, each with the way out of the shape.
    pub fn edge(&self, step: f32, mut each: impl FnMut(V2, V2)) {
        let mut line = |a: V2, b: V2, out: V2| {
            let n = ((b - a).len() / step).ceil().max(1.0) as usize;
            for i in 0..n {
                each(a + (b - a) * (i as f32 / n as f32), out);
            }
        };
        match self {
            Shape::Poly(c) => {
                for (i, a) in c.iter().enumerate() {
                    let b = c[(i + 1) % c.len()];
                    let mut out = (b - *a).unit().side();
                    let mid = (*a + b) * 0.5;
                    if self.contains(mid + out * 0.01) {
                        out = -out;
                    }
                    line(*a, b, out);
                }
            }
            Shape::Circle([x, z, r]) => arc(v2(*x, *z), *r, 0.0, std::f32::consts::TAU, step, each),
            Shape::Wall([x1, z1, x2, z2, w]) => {
                let (a, b, r) = (v2(*x1, *z1), v2(*x2, *z2), w / 2.0);
                let s = (b - a).unit().side();
                line(a + s * r, b + s * r, s);
                line(a - s * r, b - s * r, -s);
                let half = std::f32::consts::PI;
                arc(b, r, (-s).angle(), half, step, &mut each);
                arc(a, r, s.angle(), half, step, &mut each);
            }
        }
    }

    /// Smallest box around it: least and greatest corner.
    pub fn bounds(&self) -> (V2, V2) {
        let around = |c: &[V2], r: f32| {
            let mut b = (c[0], c[0]);
            for p in c {
                b.0 = v2(b.0.x.min(p.x), b.0.z.min(p.z));
                b.1 = v2(b.1.x.max(p.x), b.1.z.max(p.z));
            }
            (b.0 - v2(r, r), b.1 + v2(r, r))
        };
        match self {
            Shape::Poly(c) => around(c, 0.0),
            Shape::Circle([x, z, r]) => around(&[v2(*x, *z)], *r),
            Shape::Wall([x1, z1, x2, z2, w]) => around(&[v2(*x1, *z1), v2(*x2, *z2)], w / 2.0),
        }
    }
}

fn arc(c: V2, r: f32, from: f32, by: f32, step: f32, mut each: impl FnMut(V2, V2)) {
    let n = (by * r / step).ceil().max(6.0) as usize;
    for i in 0..n {
        let d = V2::from_angle(from + by * i as f32 / n as f32);
        each(c + d * r, d);
    }
}

/// Mixes numbers into a seed.
pub fn mix(parts: &[u64]) -> u64 {
    parts.iter().fold(0x51_7c_c1_b7_27_22_0a_95, |h, p| {
        let mut z = (h ^ p).wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    })
}

/// Random numbers that are the same for the same seed on every computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(1);
        mix(&[self.0])
    }
    /// 0 to below 1.
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.bits() % n.max(1) as u64) as usize
    }
    /// Index of one of the weights. `None` if all are zero.
    pub fn pick(&mut self, weights: impl Iterator<Item = f32> + Clone) -> Option<usize> {
        let sum: f32 = weights.clone().sum();
        if sum <= 0.0 {
            return None;
        }
        let mut at = self.unit() * sum;
        let mut last = None;
        for (i, w) in weights.enumerate().filter(|(_, w)| *w > 0.0) {
            last = Some(i);
            at -= w;
            if at < 0.0 {
                break;
            }
        }
        last
    }
    /// Somewhere in a circle.
    pub fn around(&mut self, c: V2, r: f32) -> V2 {
        let a = self.range(0.0, std::f32::consts::TAU);
        c + V2::from_angle(a) * (r * self.unit().sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_know_their_inside_and_the_way_out() {
        let l = [
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 2.0],
            [2.0, 2.0],
            [2.0, 4.0],
            [0.0, 4.0],
        ];
        let shapes = [
            Shape::Poly(l.map(V2::from).to_vec()),
            Shape::Circle([1.0, 1.0, 2.0]),
            Shape::Wall([0.0, 0.0, 3.0, 1.0, 0.8]),
        ];
        assert!(shapes[0].contains(v2(1.0, 3.0)) && !shapes[0].contains(v2(3.0, 3.0)));
        for s in shapes {
            let (lo, hi) = s.bounds();
            let mut n = 0;
            s.edge(0.1, |p, out| {
                n += 1;
                assert!(p.x > lo.x - 0.01 && p.x < hi.x + 0.01, "{s:?} {p:?}");
                assert!((out.len() - 1.0).abs() < 1e-3);
                // (Corners aside.)
                if s.contains(p - out * 0.02) == s.contains(p + out * 0.02) {
                    n -= 1;
                }
            });
            assert!(n > 60, "{s:?}: {n}");
        }
    }

    #[test]
    fn turns_are_short() {
        assert!((turn(3.0, -3.0) - 0.283).abs() < 0.01);
        assert!((turn(-3.0, 3.0) + 0.283).abs() < 0.01);
    }

    #[test]
    fn weights_count() {
        let (mut r, mut n) = (Rng::new(4), [0; 3]);
        for _ in 0..4000 {
            n[r.pick([3.0, 0.0, 1.0].into_iter()).unwrap()] += 1;
        }
        assert!(n[1] == 0 && (2850..3150).contains(&n[0]), "{n:?}");
        assert_eq!(r.pick([0.0; 3].into_iter()), None);
    }
}
