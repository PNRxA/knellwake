//! Effects of the tidal flats: water, sand, shells, the net between two women.

use super::super::figure::Kind;
use super::*;

/// knots along and down the net
const ALONG: usize = 15;
const DOWN: usize = 6;
/// metres it hangs down
const DEEP: f32 = 1.15;

/// A net that two hands hold up by its corners. When nobody holds it any more it sinks down and is gone.
pub(super) struct Net {
    who: (u32, u32),
    p: Vec<V3>,
    was: Vec<V3>,
    ends: Option<(V3, V3)>,
    loose: f32,
}

impl Net {
    fn new(who: (u32, u32), a: V3, b: V3) -> Self {
        let p: Vec<V3> = (0..ALONG * DOWN)
            .map(|i| {
                let (x, y) = (i % ALONG, i / ALONG);
                let q = a.lerp(b, x as f32 / (ALONG - 1) as f32);
                V3::new(
                    q.x,
                    (q.y - DEEP * y as f32 / (DOWN - 1) as f32).max(0.03),
                    q.z,
                )
            })
            .collect();
        Self {
            who,
            was: p.clone(),
            p,
            ends: Some((a, b)),
            loose: 0.0,
        }
    }
    fn step(&mut self, dt: f32, wind: V3) {
        let h = dt.min(0.05);
        let keep = (-1.6 * h).exp();
        for i in 0..self.p.len() {
            let v = (self.p[i] - self.was[i]) * keep;
            self.was[i] = self.p[i];
            self.p[i] += v + (V3::new(0.0, -7.0, 0.0) + wind) * (h * h);
        }
        // the upper rope is a little longer than the way between them: it gives as they part
        let span = self.ends.map_or(4.0, |(a, b)| (b - a).length()).max(1.0);
        let (dx, dy) = (span * 1.05 / (ALONG - 1) as f32, DEEP / (DOWN - 1) as f32);
        for _ in 0..7 {
            for i in 0..self.p.len() {
                if i % ALONG + 1 < ALONG {
                    self.tie(i, i + 1, dx);
                }
                if i + ALONG < self.p.len() {
                    self.tie(i, i + ALONG, dy);
                }
            }
            if let Some((a, b)) = self.ends {
                self.p[0] = a;
                self.p[ALONG - 1] = b;
                // a line from the belt keeps the lower corners apart: it is a wall, not a hammock
                for (i, q) in [(ALONG * (DOWN - 1), a), (ALONG * DOWN - 1, b)] {
                    self.p[i] = self.p[i].lerp(V3::new(q.x, 0.22, q.z), 0.5);
                }
            }
            for (p, was) in self.p.iter_mut().zip(&mut self.was) {
                if p.y < 0.03 {
                    // it drags over the ground
                    p.y = 0.03;
                    *was = was.lerp(*p, 0.5);
                }
            }
        }
    }
    fn tie(&mut self, i: usize, j: usize, l: f32) {
        let d = self.p[j] - self.p[i];
        let n = d.length().max(1e-4);
        let m = d * ((n - l) / n * 0.5);
        self.p[i] += m;
        self.p[j] -= m;
    }
}

/// A column of water that shoots up and falls down again.
pub(super) struct Spout {
    node: Gd<MeshInstance3D>,
    p: V3,
    r: f32,
    t: f32,
}
/// seconds it stands
const STANDS: f32 = 0.95;
/// pieces of breaker that can be seen at once
const PIECES: usize = 90;

/// Where a piece of a mesh stands: middle, the way it looks, its stretch.
fn stand(p: V3, yaw: f32, size: V3) -> Transform3D {
    Transform3D::new(
        Basis::from_axis_angle(V3::UP, yaw) * Basis::from_scale(size),
        p,
    )
}

impl Fx {
    /// The sea shoots up here, where the Tidewife has struck: radius of what it hits.
    pub fn spout(&mut self, p: V3, r: f32) {
        let mut node = self.a.named("sea_spout_a", 11.0, 0);
        param(&mut node, "flag", 2.0);
        // (reduced flash: no brighter than the sea around it)
        param(&mut node, "lift", if self.soft { -2.2 } else { 0.0 });
        node.set_visible(false);
        self.root.add_child(&node);
        self.spouts.push(Spout { node, p, r, t: 0.0 });
        self.splash(p, 20, r * 0.8, 5.0);
        self.trauma = (self.trauma + 0.12).min(0.6);
    }
    pub(super) fn tick_spouts(&mut self, dt: f32) {
        for s in &mut self.spouts {
            s.t += dt;
            // drawn like everything else, twelve times a second
            let t = (s.t * 12.0).floor() / 12.0 + 0.04;
            let u = t / STANDS;
            // three drawings: it swells, stands, and tears off and falls
            let (name, h, wide) = if u < 0.24 {
                ("sea_spout_a", 3.4 * (u / 0.17).min(1.0), 0.95)
            } else if u < 0.62 {
                (
                    "sea_spout_b",
                    3.7 - 1.2 * (u - 0.24),
                    1.05 + 0.3 * (u - 0.24),
                )
            } else {
                let fall = (u - 0.62) / 0.38;
                (
                    "sea_spout_c",
                    3.0 * (1.0 - fall * fall * 0.93),
                    1.1 + 0.4 * fall,
                )
            };
            let wide = s.r * wide;
            s.node.set_mesh(&self.a.mesh(name));
            s.node.set_visible(s.t < STANDS);
            let turn = s.p.x * 3.0 + s.p.z;
            s.node
                .set_global_transform(stand(s.p, turn, V3::new(wide, h.max(0.05), wide)));
        }
        self.spouts.retain_mut(|s| {
            let on = s.t < STANDS;
            if !on {
                s.node.queue_free();
            }
            on
        });
        // pieces of breaker nobody asked for this time
        for n in self.breaker.iter_mut().skip(self.breaking) {
            n.set_visible(false);
        }
        self.breaking = 0;
    }
    /// The front of a breaker: a wall that curls over the way it runs.
    pub(super) fn wall_of_water(&mut self, p: V3, r: f32, width: f32) {
        let mid = r - width * 0.5;
        let n = ((mid * std::f32::consts::TAU / 0.86).ceil() as usize).max(6);
        let long = mid * std::f32::consts::TAU / n as f32 / 0.88;
        let beat = (self.t * 12.0).floor();
        // it grows out of the sea
        let h = if self.soft { 0.42 } else { 1.05 } * (r / 3.0).min(1.0);
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let d = V3::new(a.sin(), 0.0, a.cos());
            let at = p + d * mid;
            let off = at - self.centre;
            if off.x.abs() > self.half.0 + 1.6
                || off.z.abs() > self.half.1 + 2.9
                || self.breaking >= PIECES
            {
                continue;
            }
            if self.breaker.len() <= self.breaking {
                let node = self.a.named("sea_wave", 11.0, 0);
                self.root.add_child(&node);
                self.breaker.push(node);
            }
            let tall = h * (0.92 + 0.08 * (a * 9.0 + beat * 0.6).sin());
            let node = &mut self.breaker[self.breaking];
            node.set_visible(true);
            param(node, "flag", 2.0);
            if self.soft {
                param(node, "over", f32::from(self.a.ramp.sky));
            }
            param(node, "lift", if self.soft { -2.9 } else { 0.0 });
            node.set_global_transform(stand(at, a, V3::new(long, tall, width.max(0.9))));
            self.breaking += 1;
        }
        if self.rng.unit() < 0.6 {
            let a = self.rng.range(0.0, std::f32::consts::TAU);
            let at = p + V3::new(a.sin(), 0.0, a.cos()) * (mid - width * 0.8);
            if (at - self.centre).length() < self.half.0 + 2.0 {
                self.splash(at, 4, 0.4, 1.6);
            }
        }
    }
    /// This frame a net hangs between these two hands. Call it every frame; without that it falls.
    pub fn net(&mut self, who: (u32, u32), a: V3, b: V3) {
        if let Some(n) = self
            .nets
            .iter_mut()
            .find(|n| n.who == who && n.loose == 0.0)
        {
            n.ends = Some((a, b));
        } else {
            self.nets.push(Net::new(who, a, b));
        }
    }
    pub(super) fn tick_nets(&mut self, dt: f32) {
        let mut nets = std::mem::take(&mut self.nets);
        let (d, k) = self.wind();
        let r = self.a.ramp;
        for n in &mut nets {
            n.step(dt, d * (k * 5.0 + 0.4 * (self.t * 1.7).sin()));
            if n.ends.is_none() {
                n.loose += dt;
            }
            let fade = (n.loose / 2.6).min(1.0);
            for i in 0..n.p.len() {
                let (x, y) = (i % ALONG, i / ALONG);
                if ((i * 7) % 10) as f32 / 10.0 < fade {
                    continue;
                }
                let edge = y == 0 || y == DOWN - 1;
                // the ropes above and below are thick, the meshes one line
                if x + 1 < ALONG && edge {
                    self.stroke(n.p[i], n.p[i + 1], 2.0, r.wicker, 3.4);
                }
                if y + 1 < DOWN {
                    let q = |k: usize| n.p[k];
                    if x + 1 < ALONG {
                        self.stroke(q(i), q(i + ALONG + 1), 1.0, r.bone, 2.4);
                        self.stroke(q(i + 1), q(i + ALONG), 1.0, r.bone, 3.0);
                    }
                }
                if y == 0 && x % 2 == 1 {
                    self.dot(n.p[i], true, r.leafred, 0.6, 0.10);
                }
                if y == DOWN - 1 && x % 3 == 1 {
                    // it drips
                    self.dot(n.p[i], false, r.white, 0.0, 0.05);
                }
            }
            n.ends = None;
        }
        nets.retain(|n| n.loose < 2.6);
        self.nets = nets;
    }

    /// Water slops over, high above any water: only its drops.
    fn slops(&mut self, p: V3, n: usize, r: f32, up: f32) {
        let (rain, white) = (self.a.ramp.rain, self.a.ramp.white);
        for i in 0..n {
            let b = self.rng.ball();
            let o = V3::new(b.x, 0.0, b.z);
            let v = o * (1.2 + r * 1.6) + V3::new(0.0, up * self.rng.range(0.45, 1.1), 0.0);
            let life = self.rng.range(0.45, 0.85);
            let f = if i % 4 == 0 { "dot2" } else { "dot1" };
            let ramp = if i % 3 == 0 { white } else { rain };
            let look = Look {
                g: 11.0,
                drag: 0.6,
                l0: 1.0,
                l1: -0.6,
                tail: 0.05,
                delay: self.rng.range(0.0, 0.08),
                ..LOOK
            };
            self.part(
                p + o * (r * 0.5) + V3::new(0.0, 0.06, 0.0),
                v,
                f,
                ramp,
                life,
                look,
            );
        }
    }
    /// Drops and foam fly up: how many, how far out, how high.
    pub fn splash(&mut self, p: V3, n: usize, r: f32, up: f32) {
        self.slops(p, n, r, up);
        let (rain, white) = (self.a.ramp.rain, self.a.ramp.white);
        for _ in 0..2 + n / 6 {
            let b = self.rng.ball();
            let at = p + V3::new(b.x, 0.0, b.z) * r + V3::new(0.0, 0.05, 0.0);
            let (d1, d2) = (self.rng.range(0.0, 0.2), self.rng.range(0.0, 0.1));
            let (l1, l2) = (
                Look {
                    flag: 0.0,
                    l1: -2.0,
                    delay: d1,
                    ..LOOK
                },
                Look { delay: d2, ..LOOK },
            );
            self.part(at, V3::ZERO, "ripple", rain, 0.5, l1);
            self.part(at, V3::new(0.0, 0.8, 0.0), "splash", white, 0.32, l2);
        }
    }
    /// Wet sand is thrown up in lumps.
    pub fn sand(&mut self, p: V3, n: usize, up: f32) {
        let ramp = self.a.ramp.sand;
        for i in 0..n {
            let b = self.rng.ball();
            let v = V3::new(b.x * 2.2, up * self.rng.range(0.4, 1.0), b.z * 2.2);
            let life = self.rng.range(0.4, 0.8);
            let f = if i % 3 == 0 { "dot3" } else { "dot2" };
            let look = Look {
                g: 11.0,
                drag: 0.8,
                l0: -0.4,
                l1: -1.2,
                flag: 0.0,
                ..LOOK
            };
            self.part(p + V3::new(b.x, 0.1, b.z) * 0.3, v, f, ramp, life, look);
        }
    }
    /// Cues of the folk of Saltmere. False: not one of theirs.
    pub(super) fn salt_cue(&mut self, c: Cue, f: &Figure) -> bool {
        let p = V3::new(f.shown.origin.x, 0.0, f.shown.origin.z);
        let yaw = f.pose.yaw;
        let fwd = V3::new(yaw.sin(), 0.0, yaw.cos());
        let r = self.a.ramp;
        match c {
            Cue::Sand(n) => self.sand(p, usize::from(n), 4.2),
            Cue::Splash(n) => {
                let n = usize::from(n);
                self.splash(p, n, f.radius() * 1.4, 2.6 + 0.07 * n as f32);
                if n >= 30 {
                    self.trauma = (self.trauma + 0.25).min(1.0);
                }
            }
            Cue::Spill(n) => self.shells(f.center() + V3::UP * 0.3, usize::from(n)),
            Cue::Pierce(l) => {
                let h = V3::new(0.0, 0.55, 0.0);
                let col = r.slashb;
                self.strokes.push(Stroke {
                    a: p + h + fwd * 0.6,
                    o: (fwd * (l - 0.6) - h * 0.4).normalized(),
                    len: l - 0.6,
                    w: 2.4,
                    ramp: col,
                    life: 0.18,
                    t: 0.0,
                });
                self.sparks(p + h * 0.4 + fwd * l, fwd, 5, 3.0, r.white, 0.6);
            }
            Cue::Anchor => {
                let g = p + fwd * 11.8;
                self.quake(g, 0.6, false);
                self.sand(g, 24, 5.0);
                self.splash(g, 16, 0.8, 4.0);
            }
            Cue::Furrow(l) => {
                self.furrow(p + fwd * (l - 0.4), p + fwd * 2.0, 0.55, 0.32, 0.0);
                self.sand(p + fwd * (l * 0.6), 14, 3.4);
            }
            Cue::Call => {
                let h = f.bone(super::super::clips::Bone::Head).origin;
                self.slops(h, 26, 0.9, 3.4);
            }
            _ => return false,
        }
        true
    }
    /// What a reflection does stays in the floor: the cut runs through the water.
    pub(super) fn cue_below(&mut self, c: Cue, f: &Figure) {
        let s = match c {
            Cue::Slash(s) | Cue::Swipe(s) => s,
            Cue::Chop(_) | Cue::Mow(_) => 1.0,
            _ => return,
        };
        let p = V3::new(f.shown.origin.x, 0.05, f.shown.origin.z);
        let yaw = f.pose.yaw;
        let fwd = V3::new(yaw.sin(), 0.0, yaw.cos());
        let r = 2.0 * f.sweep();
        self.slash(p, fwd, V3::UP, r, s, 3.4, 0.30, self.a.ramp.ice, false);
        self.splash(p + fwd * (r * 0.8), 14, 0.5, 2.8);
    }
    fn shells(&mut self, p: V3, n: usize) {
        for i in 0..n {
            let b = self.rng.ball();
            let v = V3::new(b.x, 0.0, b.z).normalized_or_zero() * self.rng.range(2.2, 4.4)
                + V3::new(0.0, self.rng.range(1.0, 3.0), 0.0);
            let ramp = if i % 3 == 0 {
                self.a.ramp.white
            } else {
                self.a.ramp.shell
            };
            let life = self.rng.range(0.5, 1.0);
            let look = Look {
                g: 10.0,
                bounce: 0.35,
                l0: 0.6,
                l1: -0.4,
                flag: 0.0,
                ..LOOK
            };
            self.part(p, v, "dot2", ramp, life, look);
        }
    }
    /// What flies about when one of them falls to pieces.
    pub(super) fn salt_wreck(&mut self, kind: Kind, c: V3, r: f32) {
        let floor = V3::new(c.x, 0.0, c.z);
        let n = (12.0 + 26.0 * r) as usize;
        self.splash(floor, n, r + 0.4, 4.0);
        match kind {
            Kind::Cockler => self.shells(c, 30),
            Kind::GreyAngler => self.dust(c, 10, 0.4, 3.0, true),
            Kind::Tidewife => {
                self.splash(floor, 60, 2.4, 8.0);
                self.sand(floor, 40, 6.0);
                self.trauma = 1.0;
            }
            _ => {}
        }
    }
    /// The figure in the water breaks: rings and splinters of glass, nothing above the floor but drops.
    pub(super) fn shatter(&mut self, p: V3) {
        let ice = self.a.ramp.ice;
        self.splash(p, 26, 0.7, 3.4);
        for i in 0..16 {
            let a = std::f32::consts::TAU * i as f32 / 16.0;
            let d = V3::new(a.cos(), 0.0, a.sin());
            let life = self.rng.range(0.4, 0.8);
            let v = d * self.rng.range(1.5, 3.8);
            let look = Look {
                drag: 3.0,
                l0: 0.8,
                l1: -1.5,
                ..LOOK
            };
            self.part(
                p + d * 0.2 + V3::new(0.0, 0.05, 0.0),
                v,
                "shard",
                ice,
                life,
                look,
            );
        }
        self.twinkle(p + V3::new(0.0, 0.1, 0.0), 8, 0.7, ice);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Held it hangs between the hands and never comes apart, let go it lies on the ground.
    #[test]
    fn a_net_hangs_and_falls() {
        let (a, b) = (V3::new(0.0, 1.4, 0.0), V3::new(5.4, 1.4, 0.0));
        let mut n = Net::new((1, 2), a, b);
        for i in 0..240 {
            let to = b + V3::new((i as f32 * 0.05).sin() * 3.0, 0.0, 1.0);
            n.ends = Some((a, to));
            n.step(1.0 / 60.0, V3::ZERO);
            assert!((n.p[ALONG - 1] - to).length() < 0.01);
            assert!(
                n.p.iter()
                    .all(|p| p.is_finite() && p.y >= 0.02 && p.y < 2.2)
            );
        }
        n.ends = None;
        for _ in 0..180 {
            n.step(1.0 / 60.0, V3::ZERO);
        }
        assert!(n.p.iter().all(|p| p.y < 0.4));
    }
}
