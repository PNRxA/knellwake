//! Effects of the open country: straw, must, fire in the stubble, furrows, wind, rooks.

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
    a: V3,
    b: V3,
    t: f32,
    dur: f32,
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
    birds: Vec<Bird>,
    burnt: Vec<V3>,
    /// middle, reach, time, duration
    waves: Vec<(V3, f32, f32, f32)>,
    /// direction, time since it was announced, warning, duration
    wind: Option<(V3, f32, f32, f32)>,
}

impl Fx {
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
        self.patch(p, 0.0, (half * 1.5, half * 1.5), 1.0, 1e9, burn)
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
        let k = (self.t * 12.0).floor();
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
    /// Cues of the made things.
    pub(super) fn made_cue(&mut self, c: Cue, f: &Figure) {
        let (p, yaw) = (f.shown.origin, f.pose.yaw);
        let p = V3::new(p.x, 0.0, p.z);
        let fwd = V3::new(yaw.sin(), 0.0, yaw.cos());
        let r = self.a.ramp;
        let hot = f.lit;
        let col = if hot { r.ember } else { r.slashb };
        let up = V3::new(0.0, 1.0, 0.12).normalized();
        match c {
            Cue::Straw(n) => {
                self.straw(f.center(), usize::from(n), 2.0 + 0.6 * f.radius(), V3::ZERO);
                if hot {
                    self.sparks(f.center(), V3::UP, usize::from(n), 5.0, r.ember, 1.4);
                }
            }
            Cue::Juice(n) => self.juice(f.center() + fwd * 0.5, usize::from(n)),
            Cue::Mow(rad, h) => {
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
                    let u = (q.t * 2.5).min(1.0) * ((q.burn - q.t) * 1.5).min(1.0);
                    let s = f32::from((q.id % 97) as u8) * 0.13;
                    self.blaze(q.p, 0.5, 0.80 * u, 3, s);
                    self.blaze(q.p + V3::new(0.1, 0.0, 0.12), 0.5, 0.34 * u, 5, s + 0.4);
                    if q.id % 3 == 0 {
                        self.light(
                            q.p + V3::new(0.0, 0.7, 0.0),
                            2.6,
                            1.1 * u,
                            Hue::Candle,
                            false,
                        );
                    }
                    if self.rng.unit() < dt * 1.4 {
                        let look = Look {
                            drag: 0.4,
                            l0: 1.5,
                            l1: -1.0,
                            flag: 0.0,
                            ..LOOK
                        };
                        let v = V3::new(self.rng.range(0.2, 0.9), 1.5, -0.2);
                        let r = self.a.ramp.char;
                        self.part(q.p + V3::new(0.0, 0.8, 0.0), v, "dust", r, 1.5, look);
                    }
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
                landed.push(l.b);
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
                let n = if on { 16 } else { 4 };
                for _ in 0..n {
                    let r = &mut self.rng;
                    let p = self.centre
                        + V3::new(r.range(-8.0, 8.0), r.range(0.1, 2.2), r.range(-7.0, 7.0));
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
        self.harvest = h;
        for p in landed {
            self.toss("pm_cask", p, 0, 0.0, 0.0);
            self.straw(p, 6, 3.0, V3::ZERO);
            self.dust(p, 7, 0.4, 3.0, true);
            self.trauma = (self.trauma + 0.15).min(1.0);
        }
    }
}
