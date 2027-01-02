//! The doors that lead from map to map: what they are made of, and how they swing.

use std::rc::Rc;

use godot::classes::{MeshInstance3D, Node3D};
use godot::prelude::*;

use super::assets::Assets;
use super::fx::{Fx, snap};

/// How a door stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    /// Something is still to be done first: a beam lies across.
    Barred,
    /// A press opens it.
    Shut,
    Open,
}

/// One part of a door. Turned by `yaw` (radians), as long as `long` times its model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub mesh: &'static str,
    pub at: [f32; 2],
    pub yaw: f32,
    pub long: f32,
    /// How far it turns when the door opens; 0: stands fast.
    pub swing: f32,
    /// Only there while it is barred.
    pub bars: bool,
}

/// What a door is made of. `wall` as in the data, `from`: where one stands before it, `arch`: there is a gateway
/// in the picture already, and it needs leaves only; they hang so far from its middle.
pub fn parts(wall: [f32; 5], from: [f32; 2], arch: Option<f32>) -> Vec<Part> {
    let mid = [(wall[0] + wall[2]) / 2.0, (wall[1] + wall[3]) / 2.0];
    let (dx, dz) = (wall[2] - wall[0], wall[3] - wall[1]);
    let half = dx.hypot(dz) / 2.0;
    // The front: along the wall's normal, to the side one comes from.
    let (nx, nz) = (-dz / (2.0 * half), dx / (2.0 * half));
    let side = ((from[0] - mid[0]) * nx + (from[1] - mid[1]) * nz).signum();
    let yaw = (nx * side).atan2(nz * side);
    let (ax, az) = (yaw.cos(), -yaw.sin());
    // (Seen from behind, or from its end, a tall one would hide who stands before it.)
    let low = nz * side < 0.5;
    let post = half - 0.40;
    let hinge = arch.unwrap_or(post - 0.34);
    let along = |d: f32| [mid[0] + ax * d, mid[1] + az * d];
    let part = |mesh, d: f32, yaw, long, swing| Part {
        mesh,
        at: along(d),
        yaw,
        long,
        swing,
        bars: false,
    };
    let leaf = if low { "way_leaf_low" } else { "way_leaf" };
    let turn = 1.35;
    let mut all = vec![
        part(leaf, -hinge, yaw, hinge / 2.0, turn),
        part(leaf, hinge, yaw + std::f32::consts::PI, hinge / 2.0, -turn),
        Part {
            bars: true,
            ..part("way_beam", 0.0, yaw, hinge / 2.0, 0.0)
        },
    ];
    if arch.is_none() {
        // (Whoever looks from the south sees the piers of the one behind them only from above.)
        let pier = if nz * side < -0.5 {
            "way_pier_low"
        } else {
            "way_pier"
        };
        all.push(part(pier, -post, yaw, 1.0, 0.0));
        all.push(part(pier, post, yaw, 1.0, 0.0));
        if pier == "way_pier" {
            all.push(part("way_lintel", 0.0, yaw, post + 0.3, 0.0));
        }
    }
    all
}

/// One door in the picture.
pub struct Way {
    nodes: Vec<(Part, Gd<MeshInstance3D>)>,
    pub door: Door,
    /// 0 shut .. 1 open
    at: f32,
}

/// Seconds a door needs to open. (Then one is led on.)
pub const SWING: f32 = 0.28;

impl Way {
    pub fn new(a: &Rc<Assets>, root: &mut Gd<Node3D>, parts: Vec<Part>, door: Door) -> Self {
        let nodes = parts.into_iter().enumerate().map(|(i, p)| {
            let n = a.named(p.mesh, 13.0, 70 + i);
            root.add_child(&n);
            (p, n)
        });
        let nodes = nodes.collect();
        let at = f32::from(u8::from(door == Door::Open));
        let mut w = Self { nodes, door, at };
        w.put();
        w
    }

    fn put(&mut self) {
        for (p, n) in &mut self.nodes {
            // (In key drawings, like everything.)
            let k = (self.at * 6.0).round() / 6.0;
            let yaw = p.yaw + p.swing * k * (2.0 - k);
            let b = Basis::from_axis_angle(Vector3::UP, yaw)
                * Basis::from_scale(Vector3::new(p.long, 1.0, 1.0));
            n.set_transform(Transform3D::new(
                b,
                snap(Vector3::new(p.at[0], 0.0, p.at[1])),
            ));
            n.set_visible(!p.bars || self.door == Door::Barred);
        }
    }

    pub fn set(&mut self, door: Door) {
        if self.door != door {
            self.door = door;
            self.put();
        }
    }

    pub fn tick(&mut self, fx: &mut Fx, dt: f32) {
        let to = f32::from(u8::from(self.door == Door::Open));
        if self.at != to {
            if self.at == 0.0
                && let Some((p, _)) = self.nodes.first()
            {
                fx.dust(Vector3::new(p.at[0], 0.0, p.at[1]), 6, 0.4, 1.8, false);
            }
            self.at += (to - self.at).clamp(-dt / SWING, dt / SWING);
            self.put();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::Content;

    /// Every door, gate and way out of act 1 has a picture, shut and open, and there is a model for each part of it.
    #[test]
    fn every_way_of_act_one_can_be_seen() {
        let c = Content::game().unwrap();
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/");
        let there = |m: &str| std::path::Path::new(&format!("{root}mesh/{m}.kmsh")).exists();
        let mut n = 0;
        for a in c.areas.iter().filter(|a| a.def.act == 1) {
            for e in &a.def.exits {
                let name = format!("{} to {}", a.def.key, e.to);
                let Some(wall) = e.door else {
                    // (The lift: it hangs there, and one steps on it.)
                    let lift = |p: &knell_sim::PropDef| {
                        p.mesh == "rope_lift" && p.at.dist(knell_sim::v2(e.at[0], e.at[1])) < 4.0
                    };
                    assert!(a.def.props.iter().any(lift) && there("rope_lift"), "{name}");
                    n += 1;
                    continue;
                };
                for arch in [None, Some(1.92)] {
                    let all = parts(wall, [e.at[0], e.at[1]], arch);
                    assert!(all.iter().all(|p| there(p.mesh)), "{name}");
                    // Shut there is something from one end to the other, and open it looks different.
                    let leaves = all.iter().filter(|p| p.swing != 0.0);
                    assert_eq!(leaves.count(), 2, "{name}");
                    let wide = (wall[2] - wall[0]).hypot(wall[3] - wall[1]);
                    for p in &all {
                        let mid = [(wall[0] + wall[2]) / 2.0, (wall[1] + wall[3]) / 2.0];
                        let off = (p.at[0] - mid[0]).hypot(p.at[1] - mid[1]);
                        assert!(off < wide / 2.0, "{name}: {p:?}");
                    }
                }
                n += 1;
            }
            for g in &a.def.gates {
                // (`Area` builds those of bars: iron, or a hurdle by day.)
                assert!(
                    g.pool.is_some() || there("railing") && there("hurdle"),
                    "{}",
                    g.key
                );
                n += 1;
            }
        }
        assert!(n >= 18, "{n}");
    }
}
