//! What holds the choir's own upright: a thread of song from a singer to each of them.

use super::*;

impl Fx {
    /// A thin green thread that swings between two heads, notes that run along it to the one it holds, and a ring over that one.
    /// `t`: the clock of the view; `seed` tells threads apart.
    pub fn song(&mut self, from: V3, to: V3, t: f32, seed: f32) {
        const PARTS: usize = 14;
        let ramp = self.a.ramp.soul;
        let long = (to - from).length();
        if !(0.05..40.0).contains(&long) {
            return;
        }
        let side = V3::new(from.z - to.z, 0.0, to.x - from.x).normalized_or_zero();
        let high = 0.25 + 0.07 * long;
        let at = |u: f32| {
            let quiver = (u * PI).sin() * (u * long * 2.6 - t * 7.0 + seed).sin();
            from.lerp(to, u) + V3::UP * (high * 4.0 * u * (1.0 - u)) + side * (0.09 * quiver)
        };
        for i in 0..PARTS {
            let (a, b) = (i as f32 / PARTS as f32, (i + 1) as f32 / PARTS as f32);
            // brighter where a note is passing
            let near = ((a - t * 0.9 + seed).rem_euclid(0.5) - 0.25).abs();
            self.stroke(at(a), at(b), 1.0, ramp, if near > 0.20 { 5.4 } else { 3.6 });
        }
        for k in 0..2 {
            let u = (t * 0.9 - seed + k as f32 * 0.5).rem_euclid(1.0);
            let p = at(u);
            // a note: a head and a stem
            self.stroke(
                p - V3::new(0.05, 0.0, 0.0),
                p + V3::new(0.05, 0.0, 0.0),
                3.0,
                ramp,
                6.0,
            );
            self.stroke(
                p + V3::new(0.06, 0.0, 0.0),
                p + V3::new(0.06, 0.20, 0.0),
                1.0,
                ramp,
                6.0,
            );
        }
        self.halo(to, 0.17, ramp);
    }
    fn halo(&mut self, p: V3, r: f32, ramp: u8) {
        const PARTS: usize = 10;
        let at = |i: usize| {
            let a = TAU * i as f32 / PARTS as f32;
            p + V3::new(a.sin() * r, 0.0, a.cos() * r)
        };
        for i in 0..PARTS {
            self.stroke(at(i), at(i + 1), 1.0, ramp, 5.0);
        }
    }
    /// The Heap throws one of its arms: it turns over in the air and goes to pieces where it lands.
    pub fn arm(&mut self, a: V3, b: V3, dur: f32) {
        self.lob("hp_fist", a, b, dur);
    }
}
