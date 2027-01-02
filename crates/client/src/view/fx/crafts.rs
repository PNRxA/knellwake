//! What is to be seen of the skills one chooses: the lid, the shroud, candles, salt, the ribbon, earth that heaves.
//! Everything of the wardens' is soul green, bone or gold, thin, and gone soon: whatever an enemy announces lies under it and is
//! still to be seen.

use super::*;

/// Things of the skills in the picture, and strokes that last for a moment.
#[derive(Default)]
pub(super) struct Crafts {
    props: Vec<(u32, Gd<MeshInstance3D>, bool)>,
    brief: Vec<Brief>,
}

enum What {
    /// A flame that leaps from here to there.
    Leaps { to: V3 },
    /// A cloth thrown out along a lane, half as wide as this, that comes back.
    Sheet { to: V3, half: f32 },
    /// A cloth that falls and is gathered to its middle.
    Folds { r: f32 },
    /// A ring that runs outwards.
    Ring { r: f32 },
    /// An arc before somebody, from the left to the right.
    Arc { yaw: f32, half: f32, r: f32 },
    /// Handfuls of something small that fly outwards, so many streaks of it.
    Spray {
        yaw: f32,
        half: f32,
        r: f32,
        n: usize,
    },
}

struct Brief {
    p: V3,
    what: What,
    ramp: u8,
    t: f32,
    dur: f32,
    seed: f32,
}

fn round(p: V3, r: f32, a: f32) -> V3 {
    p + V3::new(a.sin() * r, 0.0, a.cos() * r)
}

fn eased(u: f32) -> f32 {
    1.0 - (1.0 - u.clamp(0.0, 1.0)).powi(3)
}

impl Fx {
    fn brief(&mut self, p: V3, what: What, ramp: u8, dur: f32) {
        let seed = self.rng.range(0.0, 9.0);
        // (Enough is enough: a crowd of them would hide the fight.)
        if self.crafts.brief.len() > 24 {
            self.crafts.brief.remove(0);
        }
        self.crafts.brief.push(Brief {
            p,
            what,
            ramp,
            t: 0.0,
            dur,
            seed,
        });
    }

    /// A thing that stands or is held there. Call it every frame; without a call it is gone.
    fn holds(&mut self, id: u32, mesh: &str, x: Transform3D) {
        if let Some(p) = self.crafts.props.iter_mut().find(|p| p.0 == id) {
            p.1.set_global_transform(x);
            p.2 = true;
            return;
        }
        let mut m = self.a.named(mesh, 13.0, 60 + (id % 20) as usize);
        self.root.add_child(&m);
        m.set_global_transform(x);
        self.crafts.props.push((id, m, true));
    }

    /// A candle in the ground. `left`: how much of it there still is, 1..0; `sleeps`: it has no flame, only a spark.
    pub fn grave_candle(&mut self, id: u32, p: V3, left: f32, small: bool, sleeps: bool) {
        let ramp = self.a.ramp;
        let wide = if small { 1.7 } else { 2.3 };
        let high = wide * (0.45 + 0.55 * left.clamp(0.0, 1.0));
        let at = snap(p);
        let b = Basis::from_scale(V3::new(wide, high, wide));
        self.holds(id, "candle2", Transform3D::new(b, at));
        self.mark(p, 0.32, 0.26, 1.2);
        let top = p + V3::new(0.0, 0.41 * high, 0.0);
        let seed = (id % 13) as f32 * 0.7;
        if sleeps {
            // A wick that glows, and smoke that says that something waits here.
            self.dot(top, true, ramp.ember, 1.5, 0.02);
            self.plume(
                id,
                top - V3::new(0.0, 0.4, 0.0),
                3,
                (V3::new(0.25, 0.0, 0.0), 1.0, 0.1),
                (ramp.dust, 0.4, false),
            );
            return;
        }
        let tick = if self.soft {
            0.0
        } else {
            (self.t * 12.0).floor()
        };
        let h = if small { 9.0 } else { 13.0 } + 2.0 * (tick * 0.9 + seed).sin();
        self.flame(top, h, 3.6, seed, ramp.fire, 0.6);
        self.steady
            .push((top + V3::new(0.0, 0.2, 0.0), 2.6, 1.1, Hue::Candle));
    }

    /// Fire that hangs between two candles like a string of lights. Every frame. In gold: what burns on the floor in red is theirs.
    pub fn fire_between(&mut self, a: V3, b: V3) {
        let gold = self.a.ramp.gold;
        let n = ((b - a).length() / 0.55).ceil().max(2.0) as usize;
        let at = |i: usize| {
            let u = i as f32 / n as f32;
            a.lerp(b, u) + V3::UP * (0.78 - 0.9 * u * (1.0 - u))
        };
        for i in 0..n {
            self.stroke(at(i), at(i + 1), 2.0, gold, 3.6);
            if i > 0 {
                // (Each at its own pace, never all at once: nothing of it flickers as a whole.)
                self.flame(at(i), 8.0, 3.0, i as f32 * 0.83, gold, 0.4);
            }
        }
        self.mark(a.lerp(b, 0.5), 0.3, 0.3, 0.4);
    }

    /// Its flame leaps over to somebody.
    pub fn flame_leaps(&mut self, a: V3, b: V3) {
        let fire = self.a.ramp.fire;
        self.brief(a, What::Leaps { to: b }, fire, 0.22);
        self.sparks(b, (b - a).normalized_or_zero(), 5, 3.5, fire, 0.8);
    }

    /// A coffin lid, held up before somebody who looks this way.
    pub fn coffin_lid(&mut self, id: u32, p: V3, yaw: f32) {
        let ahead = V3::new(yaw.sin(), 0.0, yaw.cos());
        let at = p + ahead * 0.62 + V3::new(0.0, 0.92, 0.0);
        let b = Basis::from_axis_angle(V3::UP, yaw) * Basis::from_scale(V3::splat(1.12));
        let x = Transform3D::new(b, at);
        self.holds(id, "lid", x);
        // Its edge and its cross in bone: dark wood alone is not seen in a crowd at night.
        let bone = self.a.ramp.bone;
        let rim = [
            (0.0, 0.80),
            (0.20, 0.80),
            (0.35, 0.42),
            (0.18, -0.79),
            (0.0, -0.79),
        ];
        let at = |u: f32, v: f32, z: f32| x * V3::new(u, v, z);
        for z in [0.09, -0.06] {
            for s in [-1.0f32, 1.0] {
                for k in rim.windows(2) {
                    let (a, b) = (k[0], k[1]);
                    self.stroke(at(a.0 * s, a.1, z), at(b.0 * s, b.1, z), 2.0, bone, 4.4);
                }
            }
            self.stroke(at(0.0, 0.55, z), at(0.0, -0.4, z), 2.0, bone, 3.4);
            self.stroke(at(-0.17, 0.25, z), at(0.17, 0.25, z), 2.0, bone, 3.4);
        }
    }

    /// A blow on wood.
    pub fn knocks(&mut self, p: V3, dir: V3) {
        let r = self.a.ramp;
        self.sparks(p, dir, 12, 6.0, r.wood, 0.9);
        self.rays(p, 7, 0.2, 1.0, 1.8, r.bone, 0.12);
        self.dust(p, 4, 0.3, 2.0, false);
        self.trauma = (self.trauma + 0.12).min(1.0);
    }

    /// A shroud, thrown out along a lane and drawn back.
    pub fn sheet(&mut self, a: V3, b: V3, half: f32) {
        let ramp = self.a.ramp.bone;
        self.brief(a, What::Sheet { to: b, half }, ramp, 0.5);
        self.dust(a.lerp(b, 0.7), 8, half, 2.0, false);
    }

    /// The same, let fall over a place and gathered to its middle.
    pub fn folds(&mut self, p: V3, r: f32) {
        let ramp = self.a.ramp.bone;
        self.brief(p, What::Folds { r }, ramp, 0.5);
        self.dust(p, 8, r * 0.7, 2.0, false);
    }

    /// Something bursts all around: a ring that runs to the edge of what is hit, and dust.
    pub fn runs_out(&mut self, p: V3, r: f32, ramp: u8) {
        self.brief(p, What::Ring { r }, ramp, 0.3);
        self.dust(p, 10, r * 0.4, 2.2 * r, false);
        let up = p + V3::new(0.0, 0.6, 0.0);
        self.sparks(up, V3::UP, 12, 2.6 * r, ramp, 1.5);
        self.rays(up, 9, 0.3, r * 0.8, 2.0, ramp, 0.16);
        self.trauma = (self.trauma + 0.15).min(1.0);
    }

    /// Earth that heaves: clods, cracks, a ring.
    pub fn heaves(&mut self, p: V3, r: f32) {
        let ramp = self.a.ramp;
        self.brief(p, What::Ring { r }, ramp.soul, 0.34);
        self.dust(p, 14, r * 0.5, 2.4 * r, true);
        self.toss("rock", p + V3::new(0.0, 0.2, 0.0), 9, 1.2 * r, 5.5);
        self.floor_cracks(p, 9, r, 0.35, ramp.soul);
        let up = p + V3::new(0.0, 0.5, 0.0);
        self.sparks(up, V3::UP, 14, 2.4 * r, ramp.soul, 1.2);
        self.glow(up, r + 0.6, 1.6, Hue::Soul, 0.3);
        self.trauma = (self.trauma + 0.3).min(1.0);
    }

    /// It stirs: earth that is about to heave. `part`: how far it is, 0..1. Every frame.
    pub fn stirs(&mut self, id: u32, p: V3, r: f32, part: f32) {
        let soul = self.a.ramp.soul;
        self.wave(id, p, r * (0.25 + 0.75 * part), 0.10, soul);
        if self.rng.unit() < 0.25 {
            let a = self.rng.range(0.0, TAU);
            let at = round(p, r * 0.8 * self.rng.unit(), a);
            self.dust(at, 1, 0.1, 1.0, false);
            self.toss("rock", at, 1, 0.3, 2.0);
        }
    }

    /// One wide stroke before somebody.
    pub fn wide_stroke(&mut self, p: V3, yaw: f32, half: f32, r: f32) {
        let ramp = self.a.ramp.slash;
        self.brief(p, What::Arc { yaw, half, r }, ramp, 0.26);
        let ahead = V3::new(yaw.sin(), 0.0, yaw.cos());
        let up = V3::new(0.0, 1.0, 0.2).normalized();
        let at = p + V3::UP * 0.95;
        self.slash(at, ahead, up, r, 1.0, half * 2.0, 0.24, ramp, true);
        self.glow(
            p + ahead * (r * 0.6) + V3::UP * 0.8,
            r * 0.7,
            1.6,
            Hue::Candle,
            0.24,
        );
    }

    /// A handful of salt, to both sides of where one looks by `half` (or all around), so far.
    pub fn salt(&mut self, p: V3, yaw: f32, half: f32, r: f32, much: f32) {
        let ramp = self.a.ramp.white;
        let n = (22.0 * much) as usize;
        let streaks = if half < PI { 9.0 } else { 20.0 } * much.min(1.6);
        let n_of = streaks as usize;
        self.brief(
            p,
            What::Spray {
                yaw,
                half,
                r,
                n: n_of,
            },
            ramp,
            0.24,
        );
        for i in 0..n {
            let a = yaw + self.rng.range(-half, half);
            let far = r * self.rng.range(0.45, 1.0);
            let dir = V3::new(a.sin(), 0.0, a.cos());
            // Thrown so that it is down again just where it ends.
            let life = 0.30 + 0.05 * far;
            let v = dir * (far / life) + V3::new(0.0, 4.9 * life - 1.0 / life, 0.0);
            let o = Look {
                g: 9.8,
                l0: if self.soft { 0.0 } else { 1.0 },
                l1: -1.5,
                tail: 0.05,
                ..LOOK
            };
            let f = if i % 3 == 0 { "dot3" } else { "dot2" };
            self.part(p + V3::new(0.0, 1.0, 0.0) + dir * 0.4, v, f, ramp, life, o);
        }
        let ahead = if half < PI { r * 0.6 } else { 0.0 };
        let at = p + V3::new(yaw.sin(), 0.0, yaw.cos()) * ahead;
        self.dust(at, (7.0 * much) as usize, r * 0.35, 1.2, false);
    }

    /// The ribbon round somebody: two turns of it, a knot over the head, its ends in the wind. `full`: how much it has kept,
    /// 0..1. Every frame.
    pub fn ribbon(&mut self, p: V3, high: f32, wide: f32, full: f32) {
        let ramp = self.a.ramp;
        let t = (self.t * 12.0).floor() / 12.0;
        let (dark, edge) = (ramp.ink, ramp.bone);
        const PARTS: usize = 18;
        let at = |i: usize| {
            let u = i as f32 / PARTS as f32;
            let a = u * TAU * 2.0 + t * 0.6;
            round(p, wide * (1.0 - 0.15 * u), a) + V3::UP * (high * (0.3 + 0.45 * u))
        };
        for i in 0..PARTS {
            let (a, b) = (at(i), at(i + 1));
            self.stroke(a, b, 5.0, edge, 3.4 + 2.2 * full);
            self.stroke(a, b, 3.0, dark, 0.0);
        }
        // The knot, by which one finds them in a crowd.
        let top = p + V3::UP * (high + 0.55 + 0.03 * (t * 3.0).sin());
        for s in [-1.0f32, 1.0] {
            let out = top + V3::new(0.38 * s, 0.19, 0.0);
            let under = top + V3::new(0.38 * s, -0.13, 0.0);
            let end = top + V3::new(0.22 * s + 0.06 * (t * 5.0 + s).sin(), -0.46, 0.0);
            for (w, c, l) in [(6.0, edge, 5.0), (3.0, dark, 0.0)] {
                self.stroke(top, out, w, c, l);
                self.stroke(out, under, w, c, l);
                self.stroke(under, top, w, c, l);
                self.stroke(top, end, w, c, l);
            }
        }
        // (Red is the wardens': one sees whose it is.)
        let half = V3::new(0.05, 0.0, 0.0);
        self.stroke(top - half, top + half, 5.0, ramp.red, 4.5);
    }

    /// A thread between two who are tied together. Every frame.
    pub fn thread(&mut self, a: V3, b: V3) {
        const PARTS: usize = 10;
        let ramp = self.a.ramp;
        let sag = 0.10 * (b - a).length();
        let at = |i: usize| {
            let u = i as f32 / PARTS as f32;
            a.lerp(b, u) - V3::UP * (sag * 4.0 * u * (1.0 - u))
        };
        for i in 0..PARTS {
            self.stroke(at(i), at(i + 1), 3.0, ramp.ink, 0.0);
            self.stroke(at(i), at(i + 1), 1.0, ramp.bone, 4.0);
        }
    }

    pub(super) fn tick_crafts(&mut self, dt: f32) {
        self.crafts.props.retain_mut(|p| {
            if !p.2 {
                p.1.queue_free();
            }
            std::mem::take(&mut p.2)
        });
        // (With reduced flash nothing of it is brighter than bone in the shade.)
        let bright = if self.soft { 0.6 } else { 1.0 };
        for mut b in std::mem::take(&mut self.crafts.brief) {
            b.t += dt;
            if b.t < b.dur {
                self.draw_brief(&b, bright);
                self.crafts.brief.push(b);
            }
        }
    }

    fn draw_brief(&mut self, b: &Brief, bright: f32) {
        // Drawn like everything else, so many times a second.
        let t = (b.t * 24.0).floor() / 24.0;
        let u = (t / b.dur).clamp(0.0, 1.0);
        let level = (5.6 - 3.0 * u) * bright;
        match b.what {
            What::Leaps { to } => {
                const PARTS: usize = 9;
                let long = (to - b.p).length();
                let at = |i: usize| {
                    let k = i as f32 / PARTS as f32;
                    let bow = (0.3 + 0.10 * long) * 4.0 * k * (1.0 - k);
                    let jag = 0.10 * ((i as f32) * 2.4 + b.seed + t * 30.0).sin();
                    b.p.lerp(to, k) + V3::UP * (bow + jag)
                };
                // (The front is there after a third of the time; then it goes from behind.)
                let front = (u * 3.0).min(1.0);
                let back = ((u - 0.4) / 0.6).max(0.0);
                for i in 0..PARTS {
                    let k = i as f32 / PARTS as f32;
                    if k < front && k >= back {
                        self.stroke(at(i), at(i + 1), 3.0, b.ramp, level - 1.6);
                        self.stroke(at(i), at(i + 1), 1.0, b.ramp, level);
                    }
                }
            }
            What::Sheet { to, half } => {
                // Out at once, and back more slowly.
                let far = if u < 0.3 {
                    eased(u / 0.3)
                } else {
                    1.0 - 0.8 * eased((u - 0.3) / 0.7)
                };
                let way = to - b.p;
                let side = V3::new(-way.z, 0.0, way.x).normalized_or_zero();
                let end = b.p + way * far;
                // The cloth itself, in bands that sway,
                for j in 1..=16 {
                    let v = j as f32 / 16.0;
                    let wide = half * (0.25 + 0.75 * far) * (0.35 + 0.65 * v);
                    let sway = 0.16 * (v * 9.0 - t * 24.0).sin();
                    let mid = b.p.lerp(end, v) + V3::UP * (1.0 - 0.7 * v + sway);
                    let l = (3.0 + 1.1 * (v * 9.0 - t * 24.0).cos() - u) * bright;
                    self.stroke(mid - side * wide, mid + side * wide, 8.0, b.ramp, l);
                }
                // folds along it, and a hem that flutters.
                for k in -3..=3 {
                    let s = k as f32 / 3.0;
                    let spread = half * (0.25 + 0.75 * far);
                    let from = b.p + side * (0.2 * s) + V3::UP * 1.0;
                    let mid = b.p.lerp(end, 0.55) + side * (spread * 0.8 * s);
                    let mid = mid + V3::UP * (0.8 + 0.18 * (s * 5.0 + t * 26.0).sin());
                    let tip = end + side * (spread * s);
                    let tip = tip + V3::UP * (0.25 + 0.12 * (s * 4.0 - t * 30.0).sin());
                    let l = level - 1.4 * s.abs();
                    let w = if k == 0 { 2.0 } else { 1.0 };
                    self.stroke(from, mid, w, b.ramp, l - 0.8);
                    self.stroke(mid, tip, w, b.ramp, l);
                    if k < 3 {
                        let s2 = (k + 1) as f32 / 3.0;
                        let next = end + side * (spread * s2);
                        let next = next + V3::UP * (0.25 + 0.12 * (s2 * 4.0 - t * 30.0).sin());
                        self.stroke(tip, next, 2.0, b.ramp, l);
                    }
                }
            }
            What::Folds { r } => {
                const PARTS: usize = 22;
                let r = r * (1.0 - 0.85 * eased(((u - 0.25) / 0.75).max(0.0)));
                let high = 0.15 + 0.5 * (1.0 - u);
                for i in 0..PARTS {
                    let a = |k: usize| k as f32 * TAU / PARTS as f32 + 0.8 * u;
                    let hem = |k: usize| {
                        let wave = 0.10 * (k as f32 * 1.9 + t * 20.0).sin();
                        round(b.p, r * (1.0 + 0.05 * (k as f32 * 2.7).sin()), a(k))
                            + V3::UP * (0.15 + wave)
                    };
                    self.stroke(hem(i), hem(i + 1), 2.0, b.ramp, level);
                    // (The cloth within, darker, and higher towards the middle.)
                    for (k, w, l) in [(0.8f32, 6.0, 2.6), (0.6, 6.0, 3.5), (0.4, 6.0, 2.9)] {
                        let q =
                            |n: usize| round(b.p, r * k, a(n)) + V3::UP * (0.15 + high * (1.0 - k));
                        if !(i + (k * 10.0) as usize).is_multiple_of(4) {
                            self.stroke(q(i), q(i + 1), w, b.ramp, (l - u) * bright);
                        }
                    }
                    if i % 3 == 0 {
                        let top = round(b.p, r * 0.25, a(i)) + V3::UP * high;
                        self.stroke(hem(i), top, 1.0, b.ramp, level - 1.0);
                    }
                }
            }
            What::Ring { r } => {
                const PARTS: usize = 28;
                let r = r * eased(u);
                for i in 0..PARTS {
                    let a = |k: usize| round(b.p, r, k as f32 * TAU / PARTS as f32) + V3::UP * 0.08;
                    let w = if u < 0.5 { 3.0 } else { 2.0 };
                    self.stroke(a(i), a(i + 1), w, b.ramp, level);
                }
            }
            What::Spray { yaw, half, r, n } => {
                for i in 0..n {
                    let k = (i as f32 + 0.5) / n as f32;
                    let lot = (i as f32 * 7.13 + b.seed).sin();
                    let a = yaw + half * (2.0 * k - 1.0) + 0.06 * lot;
                    let far = r * (0.86 + 0.14 * lot);
                    let at = |v: f32| {
                        round(b.p, 0.4 + far * v, a) + V3::UP * (1.0 + 0.7 * v - 1.55 * v * v)
                    };
                    let front = eased(u * 1.2);
                    let back = (front - 0.30).max(0.0);
                    let w = if i % 2 == 0 { 3.0 } else { 2.0 };
                    self.stroke(at(back), at(front), w, b.ramp, level);
                }
            }
            What::Arc { yaw, half, r } => {
                const PARTS: usize = 18;
                // (It sweeps across in the first half, and fades from where it began.)
                let front = (u * 2.2).min(1.0);
                let back = ((u - 0.35) / 0.65).max(0.0);
                for i in 0..PARTS {
                    let k = i as f32 / PARTS as f32;
                    if k >= front || k < back {
                        continue;
                    }
                    let a = |k: f32| yaw + half * (1.0 - 2.0 * k);
                    let next = (i + 1) as f32 / PARTS as f32;
                    // Thick in the middle of its way.
                    let thick = (k * PI).sin();
                    for (in_, w, l) in [(0.0, 2.0, 0.0), (0.16, 2.0, -0.9), (0.34, 1.0, -2.0)] {
                        if in_ > 0.1 && thick < 0.45 {
                            continue;
                        }
                        let q = |k: f32| round(b.p, r - in_ * r * 0.4, a(k)) + V3::UP * 0.9;
                        self.stroke(q(k), q(next), w, b.ramp, level + l);
                    }
                }
            }
        }
    }
}
