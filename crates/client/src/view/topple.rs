//! A wall of books that comes down on whoever stands in front of it.

use super::assets::Assets;
use super::fx::{Fx, snap};
use godot::prelude::*;
use std::f32::consts::PI;

type V3 = Vector3;

/// Width and height of one part, how long a part takes to come down, how much later the next one follows, how long they creak.
/// (`crates/sim/src/topple.rs` counts with the same numbers.)
const WIDE: f32 = 2.25;
const HIGH: f32 = 3.4;
const DOWN: f32 = 0.55;
const NEXT: f32 = 0.07;
const CREAKS: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Stands,
    /// seconds until the first part is down
    Falls {
        left: f32,
    },
    Lies,
}
/// A wall as the game knows it: the middle of its foot, the way it falls (degrees, 0 = to the south), its parts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wall {
    pub at: V3,
    pub turn: f32,
    pub many: usize,
    pub state: State,
}

pub struct Topple {
    pub wall: Wall,
    parts: Vec<(Gd<godot::classes::MeshInstance3D>, f32, bool)>,
    yaw: f32,
    /// seconds since it began to creak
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
    pub fn free(mut self) {
        for (n, ..) in &mut self.parts {
            n.queue_free();
        }
    }
    pub fn new(a: &Assets, root: &mut Gd<Node3D>, wall: Wall) -> Self {
        let Wall { at, turn, many, .. } = wall;
        let yaw = turn.to_radians();
        let side = Basis::from_axis_angle(V3::UP, yaw) * V3::RIGHT;
        let parts = (0..many.max(1))
            .map(|i| {
                let off = (i as f32 - (many.max(1) - 1) as f32 * 0.5) * WIDE;
                let mut n = a.named(["shelf_fall", "shelf_fall_b"][i % 2], 13.0, 30);
                n.set_position(snap(at + side * off));
                root.add_child(&n);
                (n, i as f32 * NEXT, wall.state == State::Lies)
            })
            .collect();
        let mut new = Self {
            wall,
            parts,
            yaw,
            // (whoever comes later finds it lying)
            t: if wall.state == State::Lies { 99.0 } else { 0.0 },
        };
        new.put();
        new
    }
    fn put(&mut self) {
        for (n, late, _) in &mut self.parts {
            let k = lean(self.t - *late, CREAKS);
            // (in twelve or so drawn steps, like everything else that moves here)
            let k = if self.t < CREAKS {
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
        let before = self.t;
        self.t = match self.wall.state {
            State::Stands => 0.0,
            // (never back, if the news comes unevenly)
            State::Falls { left } => (CREAKS + DOWN - left).max(before),
            State::Lies => before + dt,
        };
        if self.t == before || before > CREAKS + DOWN + 3.0 {
            return;
        }
        self.put();
        let yaw = Basis::from_axis_angle(V3::UP, self.yaw);
        let wait = CREAKS;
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
