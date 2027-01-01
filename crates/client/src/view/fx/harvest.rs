//! Effects of the open country: straw, must, fire in the stubble, furrows, wind, rooks.

use std::collections::HashSet;

use super::*;

pub(super) struct Patch {
    id: u32,
    node: Gd<MeshInstance3D>,
    p: V3,
    kind: f32,
    r: f32,
    t: f32,
    life: f32,
    /// seconds it burns
    burn: f32,
    grow: f32,
}
struct Lob {
    node: Gd<MeshInstance3D>,
    /// goes to pieces, does not burst
    bone: bool,
    a: V3,
    b: V3,
    t: f32,
    dur: f32,
}
/// A beam that comes down from a burning roof.
struct Beam {
    node: Gd<MeshInstance3D>,
    p: V3,
    yaw: f32,
    t: f32,
    /// seconds until it lies there
    fall: f32,
}
struct Bird {
    p: V3,
    v: V3,
    t: f32,
    /// where it is going, while it comes home
    home: Option<V3>,
    seed: f32,
}
#[derive(Default)]
pub(super) struct Harvest {
    mat: Option<Gd<ShaderMaterial>>,
    patches: Vec<Patch>,
    lobs: Vec<Lob>,
    beams: Vec<Beam>,
    birds: Vec<Bird>,
    burnt: Vec<V3>,
    grown: Vec<V3>,
    /// middle, reach, time, duration
    waves: Vec<(V3, f32, f32, f32)>,
    /// direction, time since it was announced, warning, duration
    wind: Option<(V3, f32, f32, f32)>,
}

impl Fx {
    /// Open country by day: clods instead of stones, warnings with a dark edge.
    pub fn daylight(&mut self, on: bool) {
        self.soil = on;
        let r = self.a.ramp;
        for (k, v) in [
            ("day", if on { 1.0 } else { 0.0 }),
            ("deep", f32::from(r.red)),
            ("ink", f32::from(r.ink)),
        ] {
            self.warn_mat.set_shader_parameter(k, &v.to_variant());
        }
    }
    /// Bits of straw.
    pub fn straw(&mut self, p: V3, n: usize, v: f32, dir: V3) {
        for i in 0..n {
            let u = self.rng.ball() * v * 0.8 + dir * v + V3::new(0.0, v * 0.6, 0.0);
            let ramp = if i % 4 == 0 {
                self.a.ramp.stubble
            } else {
                self.a.ramp.straw
            };
            let at = p + self.rng.ball() * 0.18;
            let life = self.rng.range(0.6, 1.4);
            let look = Look {
                g: 5.5,
                drag: 2.6,
                l0: 1.2,
                l1: 0.2,
                flag: 0.0,
                ..LOOK
            };
            self.part(at, u, "straw", ramp, life, look);
        }
    }
    pub fn juice(&mut self, p: V3, n: usize) {
        let ramp = self.a.ramp.must;
        for _ in 0..n {
            let u = self.rng.ball() * 2.6 + V3::new(0.0, self.rng.range(1.5, 4.5), 0.0);
            let look = Look {
                g: 13.0,
                drag: 0.6,
                l0: 4.6,
                l1: 3.0,
                flag: 0.0,
                ..LOOK
            };
            let (kind, life) = (
                if self.rng.unit() < 0.4 {
                    "dot2"
                } else {
                    "dot1"
                },
                self.rng.range(0.35, 0.8),
            );
            self.part(p, u, kind, ramp, life, look);
        }
    }
    /// Rooks fly up from `p` (out) or come back to it.
    pub fn rooks(&mut self, p: V3, n: usize, out: bool) {
        for i in 0..n {
            let a = TAU * (i as f32 + self.rng.unit()) / n as f32;
            let d = V3::new(a.cos(), 0.0, a.sin() * 0.7);
            let up = self.rng.range(1.6, 3.6);
            let seed = self.rng.unit();
            let b = if out {
                let v = d * self.rng.range(3.0, 5.5) + V3::new(0.0, up, 0.0);
                Bird {
                    p: p + d * 0.3,
                    v,
                    t: 0.0,
                    home: None,
                    seed,
                }
            } else {
                let from = p + d * self.rng.range(4.0, 6.0) + V3::new(0.0, up, 0.0);
                Bird {
                    p: from,
                    v: V3::ZERO,
                    t: 0.0,
                    home: Some(p),
                    seed,
                }
            };
            self.harvest.birds.push(b);
        }
    }
    /// Something is thrown in a high arc and bursts where it lands (the game says when: `dur`).
    pub fn lob(&mut self, mesh: &str, a: V3, b: V3, dur: f32) {
        let node = self.a.named(mesh, 12.0, 60 + self.harvest.lobs.len());
        self.root.add_child(&node);
        self.harvest.lobs.push(Lob {
            node,
            bone: mesh == "hp_fist",
            a,
            b,
            t: 0.0,
            dur: dur.max(0.05),
        });
    }
    fn patch(&mut self, p: V3, yaw: f32, size: (f32, f32), kind: f32, life: f32, burn: f32) -> u32 {
        let r = self.a.ramp;
        let mat = self
            .harvest
            .mat
            .get_or_insert_with(|| {
                let f = |x: u8| f32::from(x).to_variant();
                material(
                    "patch",
                    &[
                        ("must_ramp", f(r.must)),
                        ("char_ramp", f(r.char)),
                        ("earth_ramp", f(r.earth)),
                        ("ember_ramp", f(r.ember)),
                    ],
                )
            })
            .clone();
        let id = self.next;
        self.next += 1;
        let mut node = self.floor_disc(&mat, V3::new(p.x, 0.0, p.z));
        node.set_rotation(V3::new(0.0, yaw, 0.0));
        node.set_instance_shader_parameter("size", &Vector2::new(size.0, size.1).to_variant());
        for (k, x) in [
            ("kind", kind),
            ("seed", self.rng.range(0.0, 50.0)),
            ("grow", 0.0),
        ] {
            param(&mut node, k, x);
        }
        self.harvest.patches.push(Patch {
            id,
            node,
            p,
            kind,
            r: size.0,
            t: 0.0,
            life,
            burn,
            grow: 0.0,
        });
        id
    }
    /// Spilt must: slippery for `life` seconds.
    pub fn slick(&mut self, p: V3, r: f32, life: f32) -> u32 {
        self.juice(p + V3::new(0.0, 0.2, 0.0), 26);
        self.patch(p, 0.0, (r * 1.12, r * 1.12), 0.0, life, 0.0)
    }
    /// A square of stubble catches fire, burns for `burn` seconds and stays black.
    pub fn burn(&mut self, p: V3, half: f32, burn: f32) -> u32 {
        self.harvest.burnt.push(p);
        self.patch(p, 0.0, (half * 1.9, half * 1.9), 1.0, 1e9, burn)
    }
    /// The stubble on a burnt square has grown again.
    pub fn regrow(&mut self, id: u32) {
        let p = self
            .harvest
            .patches
            .iter()
            .find(|q| q.id == id)
            .map(|q| q.p);
        self.harvest.grown.extend(p);
        self.mend(id);
    }
    /// Where plants came back since the last call.
    pub fn take_grown(&mut self) -> Vec<V3> {
        std::mem::take(&mut self.harvest.grown)
    }
    /// Where plants were burnt since the last call.
    pub fn take_burnt(&mut self) -> Vec<V3> {
        std::mem::take(&mut self.harvest.burnt)
    }
    /// The ground is torn open from a to b as fast as `dur`; `hot` seconds it glows. Remove with `mend`.
    pub fn furrow(&mut self, a: V3, b: V3, half: f32, dur: f32, hot: f32) -> u32 {
        let d = b - a;
        let id = self.patch(
            (a + b) * 0.5,
            d.x.atan2(d.z),
            (half, d.length() * 0.5),
            2.0,
            1e9,
            hot,
        );
        if let Some(q) = self.harvest.patches.last_mut() {
            q.r = dur.max(0.05);
        }
        id
    }
    /// Take away what lies on the ground.
    pub fn mend(&mut self, id: u32) {
        for q in self.harvest.patches.iter_mut().filter(|q| q.id == id) {
            q.life = q.life.min(q.t + 1.5);
        }
    }
    /// Wind from one side: announced for `warn` seconds, blows for `dur`.
    pub fn gust(&mut self, dir: V3, warn: f32, dur: f32) {
        self.harvest.wind = Some((dir.normalized_or_zero(), 0.0, warn, dur));
    }
    /// Direction and strength 0..1 of the wind now, for trees, grass and cloaks.
    pub fn wind(&self) -> (V3, f32) {
        self.harvest.wind.map_or((V3::ZERO, 0.0), |(d, t, w, l)| {
            let up = ((t - w * 0.45) / (w * 0.55)).clamp(0.0, 1.0);
            let down = ((w + l + 0.7 - t) / 0.7).clamp(0.0, 1.0);
            (d, (0.35 * up + if t > w { 0.65 } else { 0.0 }) * down)
        })
    }
    /// The ground heaves in a ring that runs outwards.
    pub fn tremor(&mut self, p: V3, r: f32, dur: f32) {
        self.harvest.waves.push((p, r, 0.0, dur.max(0.1)));
    }
    /// Flames that lick over something: `h` metres high, `r` metres wide.
    pub fn blaze(&mut self, p: V3, r: f32, h: f32, n: usize, seed: f32) {
        let fire = self.a.ramp.fire;
        let k = self.beat();
        for i in 0..n {
            let f = i as f32;
            let a = f * 2.4 + seed * 7.0;
            let q = p + V3::new(a.cos(), 0.0, a.sin() * 0.7)
                * (r * (0.3 + 0.7 * ((f * 0.37 + seed).fract())));
            let tall = h * PPM_F * (0.55 + 0.45 * (k * 0.9 + f * 1.9 + seed * 5.0).sin().abs());
            self.flame(q, tall, 4.0 + 3.0 * r, f * 0.23 + seed, fire, 0.4);
        }
        if self.rng.unit() < 0.10 * n as f32 {
            let ember = self.a.ramp.ember;
            let at = p + self.rng.ball() * r + V3::new(0.0, h * 0.6, 0.0);
            let v = V3::new(self.rng.range(-0.4, 0.4), self.rng.range(1.0, 2.6), 0.0);
            self.part(
                at,
                v,
                "dot1",
                ember,
                0.9,
                Look {
                    l0: 5.0,
                    l1: 2.0,
                    drag: 0.5,
                    ..LOOK
                },
            );
        }
    }
    /// How fast fire changes its shape. With reduced flash it only sways.
    fn beat(&self) -> f32 {
        if self.soft {
            0.0
        } else {
            (self.t * 12.0).floor()
        }
    }
    /// A wall of fire across a way, `half` metres to each side, that goes towards `dir`; what is behind it burns as squares.
    /// Call it every frame.
    pub fn fire_front(&mut self, p: V3, dir: V3, half: f32, dt: f32) {
        let r = self.a.ramp;
        let on = V3::new(dir.x, 0.0, dir.z).normalized_or_zero();
        let side = V3::new(on.z, 0.0, -on.x);
        let k = self.beat();
        let n = (half / 0.30) as i32;
        for row in 0..3 {
            let back = row as f32;
            for i in -n..=n {
                let a = i as f32 * 0.30 + back * 0.11;
                let e = a / half;
                // (every tongue has its own height and keeps it; the middle runs ahead)
                let d = ((i * 37 + row * 91).rem_euclid(101)) as f32 / 101.0;
                let sway = 0.5 + 0.5 * (self.t * 0.8 + d * 9.0 + a).sin();
                let leap = if self.soft {
                    sway
                } else {
                    (k * (0.4 + 0.4 * d) + d * 40.0).sin().abs()
                };
                let tall =
                    (1.5 - 0.7 * e * e) * (0.45 + 0.75 * d * d + 0.22 * leap) * (1.0 - 0.18 * back);
                let q = p + side * a - on * (back * 0.42 + 1.3 * e * e + 0.35 * d);
                let level = if self.soft { -1.7 } else { -0.9 } - 0.5 * back;
                self.flame(q, tall * PPM_F, 6.0 + 6.0 * d, d * 3.0, r.fire, level);
            }
        }
        for a in [-0.6, 0.0, 0.6] {
            let q = p + side * (a * half) + on * 0.6 + V3::UP * 1.1;
            let much = if self.soft {
                2.6
            } else {
                3.0 + 0.3 * (k * 0.9 + a * 5.0).sin()
            };
            self.light(q, 5.5, much, Hue::Candle, a == 0.0);
        }
        // smoke rolls over it and forwards; sparks and burning straw fly ahead
        for i in 0..6u8 {
            let a = (f32::from(i) - 2.5) / 2.9 * half;
            let e = a / half;
            let q = p + side * a + on * (-0.7 - 1.3 * e * e) + V3::UP * (1.0 - 0.4 * e * e);
            let lean = on * (0.9 + 0.5 * f32::from(i % 3));
            self.plume(
                700 + u32::from(i),
                q,
                12,
                (lean, 2.9, 0.6),
                (r.char, 1.9, true),
            );
        }
        if self.rng.unit() < dt * 2.0 {
            let q =
                p + side * (self.rng.range(-1.0, 1.0) * half) + V3::UP * self.rng.range(1.2, 1.9);
            let v = on * self.rng.range(0.2, 1.5) + V3::UP * self.rng.range(1.0, 1.8);
            let look = Look {
                drag: 0.35,
                l0: 2.6,
                l1: 0.8,
                flag: 0.0,
                ..LOOK
            };
            self.part(q, v, "smoke", r.char, 2.2, look);
        }
        if self.rng.unit() < dt * if self.soft { 9.0 } else { 26.0 } {
            let q =
                p + side * (self.rng.range(-1.0, 1.0) * half) + V3::UP * self.rng.range(0.3, 1.6);
            let v = on * self.rng.range(1.0, 4.0) + V3::UP * self.rng.range(0.8, 2.8);
            let look = Look {
                drag: 0.4,
                l0: if self.soft { 3.4 } else { 5.0 },
                l1: 1.5,
                ..LOOK
            };
            let shape = if self.rng.unit() < 0.3 {
                "dot2"
            } else {
                "dot1"
            };
            self.part(q, v, shape, r.ember, 1.4, look);
        }
    }
    /// A burning beam is about to come down here, in `fall` seconds; it lies and burns, and is gone after a while.
    pub fn beam(&mut self, p: V3, fall: f32) {
        let mut node = self
            .a
            .named("beam_fallen", 12.0, 90 + self.harvest.beams.len());
        node.set_visible(false);
        self.root.add_child(&node);
        let yaw = self.rng.range(-0.7, 0.7);
        self.harvest.beams.push(Beam {
            node,
            p: V3::new(p.x, 0.0, p.z),
            yaw,
            t: 0.0,
            fall: fall.max(0.3),
        });
    }
    /// Embers and chaff trickle from where it will break; it falls in less than half a second; dust, sparks, a low fire along it.
    fn tick_beams(&mut self, h: &mut Harvest, dt: f32) {
        const DROP: f32 = 0.42;
        const LIES: f32 = 5.5;
        let r = self.a.ramp;
        for b in &mut h.beams {
            let was = b.t;
            b.t += dt;
            let left = b.fall - b.t;
            if left > 0.0 {
                if self.rng.unit() < dt * 22.0 {
                    let q = b.p + self.rng.ball() * 0.9;
                    let q = V3::new(q.x, 3.6, q.z);
                    let look = Look {
                        g: 6.0,
                        l0: 3.2,
                        l1: 1.6,
                        ..LOOK
                    };
                    let ramp = if self.rng.unit() < 0.5 {
                        r.ember
                    } else {
                        r.straw
                    };
                    self.part(q, V3::ZERO, "dot2", ramp, 1.0, look);
                }
                if left < DROP {
                    let u = 1.0 - left / DROP;
                    let turn = V3::new(0.0, b.yaw, 0.5 * (1.0 - u));
                    let up = 5.2 * (1.0 - u * u);
                    b.node.set_visible(true);
                    b.node.set_global_transform(Transform3D::new(
                        Basis::from_euler(EulerOrder::YXZ, turn),
                        snap(b.p + V3::UP * up),
                    ));
                }
                continue;
            }
            if was < b.fall {
                b.node.set_visible(true);
                self.dust(b.p, 16, 0.8, 3.0, true);
                self.straw(b.p + V3::UP * 0.3, 14, 3.0, V3::ZERO);
                let n = if self.soft { 6 } else { 20 };
                self.sparks(b.p + V3::UP * 0.3, V3::UP, n, 5.5, r.ember, 1.3);
                self.trauma = self.trauma.max(if self.soft { 0.15 } else { 0.4 });
            }
            let lies = b.t - b.fall;
            let sink = ((lies - LIES) / 1.2).clamp(0.0, 1.0);
            let hop = 0.10 * (lies * 14.0).sin().max(0.0) * (1.0 - lies * 4.0).max(0.0);
            let turn = Basis::from_axis_angle(V3::UP, b.yaw);
            let at = snap(b.p + V3::UP * (hop - 0.42 * sink));
            b.node.set_global_transform(Transform3D::new(turn, at));
            let hot = 1.0 - sink;
            let along = turn * V3::RIGHT;
            // (most of it in the break and at one end; between them bare, glowing wood)
            for i in 0..11u8 {
                let k = f32::from(i);
                let d = (k * 0.618 + b.yaw * 5.3).fract();
                let own = (k * 0.377 + b.yaw * 2.1).rem_euclid(1.0);
                let heart = if i < 5 { 0.05 } else { 1.15 * b.yaw.signum() };
                let x = if i < 9 {
                    heart + (own - 0.5) * 0.9 * (0.4 + d)
                } else {
                    (own - 0.5) * 2.8
                };
                let lick = if self.soft {
                    0.7
                } else {
                    (self.beat() * (0.35 + 0.6 * d) + d * 30.0).sin().abs()
                };
                let big = if i % 4 == 0 {
                    1.0
                } else {
                    0.12 + 0.5 * own * own
                };
                let tall = big * (0.42 + 0.50 * d + 0.22 * lick) * hot * (lies * 4.0).min(1.0);
                let q = b.p + along * x + V3::new(0.0, 0.16 + 0.12 * own, 0.10 * (d - 0.5));
                self.flame(
                    q,
                    tall * PPM_F,
                    2.5 + 5.5 * big,
                    d * 3.0,
                    r.fire,
                    -0.5 - 0.7 * own,
                );
            }
            self.light(b.p + V3::UP * 0.8, 2.8, 1.0 * hot, Hue::Candle, false);
        }
        h.beams.retain_mut(|b| {
            let on = b.t < b.fall + LIES + 1.2;
            if !on {
                b.node.queue_free();
            }
            on
        });
    }
    /// Whether the ground burns here.
    pub fn on_fire(&self, p: V3) -> bool {
        let here = |q: &Patch| (q.p.x - p.x).abs() < 0.7 && (q.p.z - p.z).abs() < 0.7;
        self.harvest.patches.iter().any(|q| q.t < q.burn && here(q))
    }
    /// One burning square: a ragged wall of flame towards whatever is still whole, low fire with gaps behind it.
    fn burning_square(&mut self, q: &Patch, squares: &HashSet<(i32, i32)>, dt: f32) {
        let u = (q.t * 2.5).min(1.0) * ((q.burn - q.t) * 1.2).min(1.0);
        let k = self.beat();
        let fire = self.a.ramp.fire;
        let (cx, cz) = (q.p.x.floor() as i32, q.p.z.floor() as i32);
        let dice = |i: i32| {
            let n = cx.wrapping_mul(73_856_093)
                ^ cz.wrapping_mul(19_349_663)
                ^ i.wrapping_mul(83_492_791);
            (n.rem_euclid(997)) as f32 / 997.0
        };
        let mut front = false;
        // Where somebody fights the fire is thinner: they are to be seen.
        let thin = self
            .fighters
            .iter()
            .any(|f| f.distance_squared_to(q.p) < 7.0);
        for (d, (x, z)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
            if squares.contains(&(cx + x, cz + z)) {
                continue;
            }
            front = true;
            let n = V3::new(x as f32, 0.0, z as f32);
            let along = V3::new(n.z, 0.0, n.x);
            // The edge wanders inwards, never out over ground that does not burn: here it stands high and close, there it has
            // nearly gone out. Neighbours ask the same slow waves, so it is one line and not a row of squares.
            let wave = |w: V3| {
                let a = (w.x * 0.83 + w.z * 1.31).sin() + (w.x * 1.9 - w.z * 0.7 + 2.0).sin();
                0.5 + 0.25 * a
            };
            for i in 0..if thin { 2 } else { 5 } {
                let r = dice(d as i32 * 7 + i);
                let s = dice(d as i32 * 7 + i + 90);
                let side = (i as f32 + 0.5 + 1.3 * (s - 0.5)) * 0.2 - 0.5;
                let at = q.p + along * side;
                let w = wave(at);
                if r < 0.34 - 0.5 * w {
                    continue;
                }
                let place = n * (0.46 - 0.62 * (1.0 - w) * (0.4 + 0.6 * s) - 0.16 * r);
                // tongues of very different height; each leaps up in its own time
                let leap = if self.soft {
                    0.6
                } else {
                    (k * (0.35 + 0.65 * r) + r * 40.0).sin().abs()
                };
                let tall = (0.16 + (0.95 * r * r + 0.35 * leap) * (0.25 + 1.1 * w)) * u;
                self.flame(
                    at + place,
                    tall * PPM_F,
                    3.0 + 5.0 * r * w,
                    r * 3.0 + s,
                    fire,
                    -0.5 - 0.6 * s,
                );
            }
        }
        let low = u * (1.0 - 0.45 * (q.t / q.burn));
        for i in 0..if thin { 2 } else { 5 } {
            let r = dice(40 + i);
            if r < 0.34 {
                continue;
            }
            let place = V3::new(dice(50 + i) - 0.5, 0.0, dice(60 + i) - 0.5);
            let lick = (k * 0.7 + r * 30.0).sin().abs();
            self.flame(
                q.p + place,
                (0.10 + 0.20 * r * lick) * low * PPM_F,
                3.0 + 2.5 * r,
                r,
                fire,
                -0.8,
            );
        }
        if front && q.id.is_multiple_of(2) {
            self.light(
                q.p + V3::new(0.0, 0.7, 0.0),
                2.6,
                1.1 * u,
                Hue::Candle,
                false,
            );
        }
        let r = self.a.ramp;
        if self.rng.unit()
            < dt * if thin {
                0.2
            } else if front {
                0.7
            } else {
                0.08
            }
        {
            let look = Look {
                drag: 0.35,
                l0: 2.0,
                l1: 0.6,
                flag: 0.0,
                ..LOOK
            };
            let v = V3::new(self.rng.range(0.3, 1.1), self.rng.range(1.1, 1.9), -0.2);
            self.part(q.p + V3::new(0.0, 0.7, 0.0), v, "smoke", r.char, 1.9, look);
        }
        if self.rng.unit() < dt * if front { 5.0 } else { 1.5 } {
            let look = Look {
                drag: 0.3,
                l0: 5.0,
                l1: 1.5,
                ..LOOK
            };
            let v = V3::new(self.rng.range(0.0, 1.2), self.rng.range(1.2, 3.0), 0.0);
            let at = q.p + V3::new(self.rng.range(-0.5, 0.5), 0.3, self.rng.range(-0.5, 0.5));
            self.part(at, v, "dot1", r.ember, 1.3, look);
        }
    }
    /// Cues of the made things.
    pub(super) fn made_cue(&mut self, c: Cue, f: &Figure) {
        let (p, yaw) = (f.shown.origin, f.pose.yaw);
        let p = V3::new(p.x, 0.0, p.z);
        let fwd = V3::new(yaw.sin(), 0.0, yaw.cos());
        let r = self.a.ramp;
        let hot = f.lit;
        let col = match (hot, f.kind.of_the_sea()) {
            (true, _) => r.ember,
            // (reduced flash: an arc as dull as the sea)
            (_, true) if self.soft => r.drown,
            (_, true) => r.rain,
            _ => r.slashb,
        };
        let up = V3::new(0.0, 1.0, 0.12).normalized();
        match c {
            Cue::Straw(n) => {
                self.straw(f.center(), usize::from(n), 2.0 + 0.6 * f.radius(), V3::ZERO);
                if hot {
                    self.sparks(f.center(), V3::UP, usize::from(n), 5.0, r.ember, 1.4);
                }
            }
            Cue::Juice(n) => self.juice(f.center() + fwd * 0.5, usize::from(n)),
            Cue::Cut(rad, h) => {
                self.slash(
                    p + V3::new(0.0, h, 0.0),
                    fwd,
                    up,
                    rad,
                    1.0,
                    4.1,
                    0.30,
                    col,
                    hot,
                );
                self.slash(
                    p + V3::new(0.0, h - 0.14, 0.0),
                    fwd,
                    up,
                    rad * 0.8,
                    1.0,
                    3.4,
                    0.2,
                    col,
                    false,
                );
                self.dust(p + fwd * (rad * 0.7), 8, 0.8, 2.4, true);
            }
            Cue::Round(rad, h) => {
                self.slash(
                    p + V3::new(0.0, h, 0.0),
                    fwd,
                    up,
                    rad,
                    1.0,
                    6.0,
                    0.22,
                    col,
                    hot,
                );
                self.slash(
                    p + V3::new(0.0, h, 0.0),
                    -fwd,
                    up,
                    rad,
                    1.0,
                    5.2,
                    0.16,
                    col,
                    false,
                );
            }
            Cue::Lane(l) => {
                let e = p + fwd * l;
                self.dust(e, 8, 0.4, 2.2, true);
                self.straw(e, 10, 2.6, V3::UP * 0.4);
                self.trauma = (self.trauma + 0.2).min(1.0);
            }
            Cue::Stamp(k) => {
                // clods and dust; only the burning horse strikes fire
                let g = p + fwd * (0.4 + 0.9 * k);
                self.dust(g, 9 + (9.0 * k) as usize, 0.5 * k, 3.0 + 4.0 * k, true);
                self.toss(
                    "clod",
                    g,
                    3 + (7.0 * k) as usize,
                    3.0 + 2.0 * k,
                    3.0 + 2.5 * k,
                );
                self.straw(g, 8 + (14.0 * k) as usize, 2.0 + 2.0 * k, V3::UP * 0.3);
                if hot {
                    self.floor_cracks(g, 9, 2.6 * k, 0.9, r.ember);
                    self.sparks(g, V3::UP, 26, 7.0, r.ember, 1.3);
                    self.glow(g, 4.5, 2.4, Hue::Candle, 0.5);
                }
                self.trauma = (self.trauma + 0.25 + 0.35 * k).min(1.0);
            }
            Cue::Rooks(out) => self.rooks(f.center(), 9, out),
            Cue::Blast => {
                let c = f.center();
                self.sparks(c, V3::UP, 26, 7.5, r.ember, 1.5);
                self.rays(c, 9, 0.3, 1.7, 2.5, r.fire, 0.2);
                self.glow(c, 3.4, 2.6, Hue::Candle, 0.5);
                self.straw(c, 14, 4.5, V3::ZERO);
                self.dust(p, 9, 0.4, 4.0, true);
                self.trauma = (self.trauma + 0.2).min(1.0);
            }
            Cue::Kindle => {
                let c = f.center();
                self.sparks(c, V3::UP, 60, 9.0, r.ember, 1.6);
                self.straw(c, 40, 6.0, V3::ZERO);
                self.rays(c, 14, 0.9, 3.4, 3.0, r.fire, 0.24);
                self.glow(c, 7.5, 3.4, Hue::Candle, 1.4);
                self.floor_cracks(p, 9, 3.6, 1.0, r.ember);
                self.trauma = (self.trauma + 0.6).min(1.0);
            }
            _ => {}
        }
    }
    /// A made thing falls to pieces where it stands.
    pub fn break_up(&mut self, f: &Figure, dir: V3, power: f32) {
        let c = f.center();
        for (name, x) in f.made_of() {
            let small = matches!(name, "oh_link" | "rk_tip" | "st_leg");
            if small && self.rng.unit() < 0.5 {
                continue;
            }
            let q = self.a.whole(name);
            let x = x * Transform3D::new(Basis::IDENTITY, q.at);
            let mut out = x.origin - c;
            out.y *= 0.4;
            let v = out.normalized_or_zero() * self.rng.range(0.8, 2.4)
                + dir * (power * self.rng.range(0.6, 1.2))
                + V3::new(0.0, self.rng.range(1.6, 4.2), 0.0);
            let spin = self.rng.ball() * self.rng.range(2.0, 7.0);
            let life = self.rng.range(1.6, 3.0);
            self.chunk(&q.mesh, x, v, spin, life, false);
        }
        if f.kind.of_the_sea() {
            return self.salt_wreck(f.kind, c, f.radius());
        }
        let n = (10.0 + 26.0 * f.radius()) as usize;
        self.straw(c, n, 3.2, dir * 0.5);
        self.dust(V3::new(c.x, 0.0, c.z), 6, 0.3, 2.6, true);
        if f.kind == super::super::figure::Kind::Rookwife {
            self.rooks(c, 14, true);
        }
        if f.kind == super::super::figure::Kind::Pressman {
            self.juice(c, 34);
        }
    }

    pub(super) fn tick_harvest(&mut self, dt: f32) {
        let mut h = std::mem::take(&mut self.harvest);
        let t = self.t;
        if let Some(m) = &mut h.mat {
            m.set_shader_parameter("tick", &(t * 12.0).floor().to_variant());
        }
        // every square that is alight or black: where one ends, the fire has its front
        let squares: HashSet<(i32, i32)> = h
            .patches
            .iter()
            .filter(|q| q.kind as i32 == 1)
            .map(|q| (q.p.x.floor() as i32, q.p.z.floor() as i32))
            .collect();
        for q in &mut h.patches {
            q.t += dt;
            let grow = match q.kind as i32 {
                0 => 1.0 - (-q.t * 7.0).exp(),
                1 => (q.t * 1.6).min(1.0),
                _ => (q.t / q.r).min(1.0),
            };
            // held at 12 drawings a second like everything
            let k = (grow * 24.0).ceil() / 24.0;
            if k != q.grow {
                q.grow = k;
                param(&mut q.node, "grow", k);
            }
            let left = q.life - q.t;
            if left < 1.5 {
                param(
                    &mut q.node,
                    "gone",
                    ((1.5 - left) / 1.5 * 12.0).floor() / 12.0,
                );
            }
            if q.burn > 0.0 {
                let hot = (1.0 - (q.t / (q.burn + 1.5)).min(1.0)).powf(0.7);
                param(&mut q.node, "hot", (hot * 12.0).floor() / 12.0);
                if q.kind as i32 == 1 && q.t < q.burn {
                    self.burning_square(q, &squares, dt);
                }
            }
        }
        h.patches.retain_mut(|q| {
            let on = q.t < q.life;
            if !on {
                q.node.queue_free();
            }
            on
        });
        let step = (t * 12.0).floor() / 12.0;
        self.tick_beams(&mut h, dt);
        let mut landed = vec![];
        for l in &mut h.lobs {
            l.t += dt;
            let u = (l.t / l.dur).min(1.0);
            let high = 1.4 + 0.22 * (l.b - l.a).length();
            let p = l.a.lerp(l.b, u) + V3::new(0.0, 4.0 * high * u * (1.0 - u), 0.0);
            let b = Basis::from_euler(EulerOrder::YXZ, V3::new(step * 9.0, 0.4, 1.4));
            l.node.set_global_transform(Transform3D::new(b, snap(p)));
            self.mark(V3::new(p.x, 0.0, p.z), 0.3, 0.2, 1.5);
            if u >= 1.0 {
                landed.push((l.b, l.bone));
            }
        }
        h.lobs.retain_mut(|l| {
            let on = l.t < l.dur;
            if !on {
                l.node.queue_free();
            }
            on
        });
        let earth = self.a.ramp.earth;
        for w in &mut h.waves {
            let was = w.1 * (w.2 / w.3);
            w.2 += dt;
            let r = w.1 * (w.2 / w.3).min(1.0);
            let n = ((r * 7.0) as usize).max(6);
            for i in 0..n {
                if self.rng.unit() > 14.0 * dt {
                    continue;
                }
                let a = TAU * (i as f32 + self.rng.unit()) / n as f32;
                let p = w.0 + V3::new(a.cos(), 0.0, a.sin()) * self.rng.range(was, r);
                let u = V3::new(0.0, self.rng.range(2.0, 4.4), 0.0);
                let look = Look {
                    g: 14.0,
                    l0: 2.6,
                    l1: 1.0,
                    flag: 0.0,
                    ..LOOK
                };
                self.part(
                    p,
                    u,
                    if i % 3 == 0 { "dot3" } else { "dot2" },
                    earth,
                    0.55,
                    look,
                );
                if i % 2 == 0 {
                    self.dust(p, 1, 0.1, 0.8, true);
                }
            }
        }
        h.waves.retain(|w| w.2 < w.3);
        let rook = self.a.sheet.rook.clone();
        for b in &mut h.birds {
            b.t += dt;
            match b.home {
                None => {
                    b.v += V3::new(
                        b.v.x * 0.5,
                        1.6 + (b.t * 5.0 + b.seed * 9.0).sin(),
                        b.v.z * 0.5,
                    ) * dt
                }
                Some(to) => b.v = (to - b.p) * (2.0 + 9.0 * b.t),
            }
            b.p += b.v * dt;
            let k = ((step * 12.0 + b.seed * 4.0) as usize) % rook.len();
            self.sprite(
                b.p,
                rook[k],
                self.a.ramp.rook,
                0.0,
                12.0,
                0.0,
                b.v.x < 0.0,
                0.1,
            );
        }
        h.birds.retain(|b| match b.home {
            None => b.t < 2.4,
            Some(to) => b.t < 1.0 && b.p.distance_to(to) > 0.25,
        });
        if let Some((d, w, warn, dur)) = &mut h.wind {
            *w += dt;
            let on = *w > *warn && *w < *warn + *dur;
            let (d, over) = (*d, *w > *warn + *dur + 0.8);
            if on || *w > *warn * 0.55 {
                // long pale strokes and torn leaves race along the ground
                let (w, h) = (self.half.0 + 1.0, self.half.1 + 0.9);
                let n = (if on { 16.0 } else { 4.0 } * w * h / 56.0) as usize;
                for _ in 0..n {
                    let r = &mut self.rng;
                    let p =
                        self.centre + V3::new(r.range(-w, w), r.range(0.1, 2.2), r.range(-h, h));
                    let l = r.range(0.6, 1.9);
                    let lv = r.range(2.0, 4.2);
                    let ramp = self.a.ramp.dust;
                    if self.rng.unit() < 0.6 {
                        self.stroke(p, p + d * l, 1.0, ramp, lv);
                    }
                    let leaf = if self.rng.unit() < 0.5 {
                        self.a.ramp.leafred
                    } else {
                        self.a.ramp.leafgold
                    };
                    if self.rng.unit() < 0.35 {
                        let look = Look {
                            drag: 0.2,
                            l0: 1.0,
                            l1: 0.0,
                            flag: 0.0,
                            ..LOOK
                        };
                        let v = d * self.rng.range(8.0, 13.0)
                            + V3::new(0.0, self.rng.range(-0.4, 1.2), 0.0);
                        self.part(p - d * 4.0, v, "leaf", leaf, 0.9, look);
                    }
                }
            }
            if over {
                h.wind = None;
            }
        }
        // what was started while this ran must not be lost
        h.patches.append(&mut self.harvest.patches);
        h.waves.append(&mut self.harvest.waves);
        h.burnt.append(&mut self.harvest.burnt);
        h.grown.append(&mut self.harvest.grown);
        self.harvest = h;
        for (p, bone) in landed {
            if bone {
                self.toss("bone", p + V3::UP * 0.2, 7, 4.2, 3.4);
                self.toss("skull", p + V3::UP * 0.2, 1, 2.6, 3.8);
                self.dust(p, 9, 0.5, 3.4, true);
                self.trauma = (self.trauma + 0.22).min(1.0);
                continue;
            }
            self.toss("pm_cask", p, 0, 0.0, 0.0);
            self.straw(p, 6, 3.0, V3::ZERO);
            self.dust(p, 7, 0.4, 3.0, true);
            self.trauma = (self.trauma + 0.15).min(1.0);
        }
    }
}
