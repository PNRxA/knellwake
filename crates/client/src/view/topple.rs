//! A wall of books that comes down on whoever stands in front of it.

use super::assets::Assets;
use super::fx::{Fx, snap};
use godot::prelude::*;
use std::f32::consts::PI;

type V3 = Vector3;

/// Width and height of one part, and how long a part takes to come down.
const WIDE: f32 = 2.25;
const HIGH: f32 = 3.4;
const DOWN: f32 = 0.55;

pub struct Topple {
    parts: Vec<(Gd<godot::classes::MeshInstance3D>, f32, bool)>,
    yaw: f32,
    wait: f32,
    t: f32,
}

/// How far a part leans, 0..=1 = flat on the floor, `t` seconds from the start.
fn lean(t: f32, wait: f32) -> f32 {
    if t < wait {
        // it gives in three jerks, each a little more, and rocks back
        let u = (t / wait).max(0.0) * 3.0;
        let (n, f) = (u.floor(), u.fract());
        return (n + (f * PI * 0.8).sin() * 1.15) * 0.014;
    }
    let u = (t - wait) / DOWN;
    if u < 1.0 {
        0.045 + 0.955 * u * u * u
    } else {
        1.0 - (-(u - 1.0) * 5.0).exp() * ((u - 1.0) * 9.0).sin().abs() * 0.05
    }
}

impl Topple {
    /// `at`: the middle of its foot; it falls towards `turn` (degrees, 0 = to the south) after `wait` seconds and covers 3.4 m.
    pub fn new(
        a: &Assets,
        root: &mut Gd<Node3D>,
        at: V3,
        turn: f32,
        many: usize,
        wait: f32,
    ) -> Self {
        let yaw = turn.to_radians();
        let side = Basis::from_axis_angle(V3::UP, yaw) * V3::RIGHT;
        let parts = (0..many.max(1))
            .map(|i| {
                let off = (i as f32 - (many.max(1) - 1) as f32 * 0.5) * WIDE;
                let mut n = a.named(["shelf_fall", "shelf_fall_b"][i % 2], 13.0, 30);
                n.set_position(snap(at + side * off));
                root.add_child(&n);
                (n, i as f32 * 0.07, false)
            })
            .collect();
        let mut new = Self {
            parts,
            yaw,
            wait: wait.max(0.05),
            t: 0.0,
        };
        new.put();
        new
    }
    fn put(&mut self) {
        for (n, late, _) in &mut self.parts {
            let k = lean(self.t - *late, self.wait);
            // (in twelve or so drawn steps, like everything else that moves here)
            let k = if self.t < self.wait {
                k
            } else {
                (k * 24.0).round() / 24.0
            };
            let turn = Basis::from_axis_angle(V3::UP, self.yaw)
                * Basis::from_axis_angle(V3::RIGHT, k * 0.485 * PI);
            n.set_basis(turn);
        }
    }
    pub fn tick(&mut self, fx: &mut Fx, dt: f32) {
        // (it lies where it lies)
        if self.t > self.wait + DOWN + 2.5 {
            return;
        }
        let before = self.t;
        self.t += dt;
        self.put();
        let yaw = Basis::from_axis_angle(V3::UP, self.yaw);
        let wait = self.wait;
        for (n, late, down) in &mut self.parts {
            let foot = n.get_position();
            let (was, now) = (before - *late, self.t - *late);
            // at each jerk dust and a book or two come off the top
            let jerk = |t: f32| (t / wait * 3.0).floor();
            if now < wait && jerk(now) > jerk(was) {
                let top = foot + V3::UP * (HIGH - 0.2) + yaw * V3::new(0.0, 0.0, 0.4);
                fx.dust(top, 3, 0.7, 0.5, false);
                fx.toss("loose_book", top, 1, 0.8, 0.4);
                fx.toss("loose_book_b", top, 1, 0.8, 0.4);
            }
            if now >= wait + DOWN && !*down {
                *down = true;
                for (z, k) in [(0.8, 3), (1.9, 4), (3.1, 6)] {
                    let p = foot + yaw * V3::new(0.0, 0.1, z);
                    fx.dust(p, k + 2, 1.2, 2.2, true);
                    fx.toss("loose_book", p, k / 2, 3.2, 4.2);
                    fx.toss("loose_book_b", p, k - k / 2, 3.2, 4.2);
                }
                fx.trauma = (fx.trauma + 0.28).min(1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_warns_before_it_falls_and_ends_flat() {
        let most = (0..100).map(|i| lean(i as f32 * 0.012, 1.2));
        assert!(most.fold(0.0, f32::max) < 0.06);
        assert!(lean(1.2 + DOWN * 0.5, 1.2) < 0.3);
        assert!((lean(9.0, 1.2) - 1.0).abs() < 0.01);
    }
}
