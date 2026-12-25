//! Hens in the yard of the Rowan Inn: they walk three steps, peck, look at one, and run when somebody comes too close.
//! Nobody can hurt them and they stop nobody; every player sees their own.

use std::f32::consts::{PI, TAU};

use godot::classes::MeshInstance3D;
use godot::prelude::*;

use super::assets::Assets;
use super::fx::{Rng, snap};

type V3 = Vector3;

pub struct Hen {
    home: V3,
    at: V3,
    goal: V3,
    yaw: f32,
    /// seconds until she thinks of something else
    wait: f32,
    /// from so many steps of mending on she is here
    pub from: u8,
    pub here: bool,
    dice: Rng,
    nodes: [Gd<MeshInstance3D>; 2],
}

impl Hen {
    pub fn new(a: &Assets, root: &mut Gd<Node3D>, i: usize, x: f32, z: f32, from: u8) -> Self {
        let two = if i % 3 == 1 {
            ["hen_w", "hen_w_peck"]
        } else {
            ["hen", "hen_peck"]
        };
        let nodes = two.map(|m| {
            let mut n = a.named(m, 13.0, 170 + i % 20);
            n.set_visible(false);
            root.add_child(&n);
            n
        });
        let home = V3::new(x, 0.0, z);
        Self {
            home,
            at: home,
            goal: home,
            yaw: i as f32 * 1.7,
            wait: 0.3 + i as f32 * 0.37,
            from,
            here: from == 0,
            dice: Rng::new(i as u64 * 911 + 5),
            nodes,
        }
    }
    pub fn tick(&mut self, t: f32, dt: f32, near: &[V3]) {
        if !self.here {
            self.nodes.iter_mut().for_each(|n| n.set_visible(false));
            return;
        }
        let scare = near
            .iter()
            .map(|w| self.at - *w)
            .map(|d| V3::new(d.x, 0.0, d.z))
            .filter(|d| d.length() < 1.5)
            .min_by(|a, b| a.length().total_cmp(&b.length()));
        if let Some(d) = scare {
            // away, but not further than she would like, and then in a bow round whoever it was
            let d = d.normalized_or_zero();
            let back = (self.home - self.at) * 0.25;
            self.goal = self.at + d * 2.2 + V3::new(d.z, 0.0, -d.x) * 0.8 + back;
            self.wait = 1.0;
        } else {
            self.wait -= dt;
            if self.wait < 0.0 {
                self.wait = self.dice.range(1.2, 4.2);
                if self.dice.unit() < 0.6 {
                    let (a, r) = (
                        self.dice.range(0.0, std::f32::consts::TAU),
                        self.dice.range(0.3, 1.5),
                    );
                    self.goal = self.home + V3::new(a.sin() * r, 0.0, a.cos() * r);
                }
            }
        }
        let to = self.goal - self.at;
        let far = to.length();
        let speed = if scare.is_some() || far > 2.0 {
            3.4
        } else {
            0.7
        };
        let walks = far > 0.06;
        if walks {
            self.at += to / far * (speed * dt).min(far);
            let want = to.x.atan2(to.z);
            let turn = (want - self.yaw + PI).rem_euclid(TAU) - PI;
            self.yaw += turn * (dt * 9.0).min(1.0);
        }
        // the head goes down twice, then she has to look round
        let down = !walks
            && (t * 2.6 + self.home.x * 3.1).rem_euclid(5.0) < 2.6
            && (t * 5.2).fract() < 0.6;
        let bob = if walks {
            (t * speed * 9.0).sin().abs() * 0.03
        } else {
            0.0
        };
        let rock = if walks {
            (t * speed * 9.0).sin() * 0.10
        } else {
            0.0
        };
        let b = Basis::from_euler(EulerOrder::YXZ, V3::new(0.0, self.yaw, rock));
        for (i, n) in self.nodes.iter_mut().enumerate() {
            n.set_visible(down == (i == 1));
            n.set_transform(Transform3D::new(b, snap(self.at + V3::UP * bob)));
        }
    }
}
