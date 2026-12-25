//! A small cape: position-based cloth in world space, pinned along the shoulders, pushed out of the body and the floor. Engine-free.

#![allow(clippy::needless_range_loop)]

use godot::builtin::{Basis, Vector3};

use super::clips::{Bone, Library};
use super::pose::Pose;

type V3 = Vector3;
pub const COLS: usize = 11;
pub const ROWS: usize = 13;
/// render subdivision
const SUB: usize = 2;
pub const MESH_COLS: usize = (COLS - 1) * SUB + 1;
pub const MESH_ROWS: usize = (ROWS - 1) * SUB + 1;
const STEP: f32 = 1.0 / 120.0;

const LENGTH: f32 = 1.36;
/// width at the shoulders and at the hem, for the two bodies
const WIDTHS: [(f32, f32); 2] = [(0.60, 1.9), (0.46, 1.36)];
const BACK: f32 = 0.17;
const DROP: f32 = 0.03;
const BODY: f32 = 1.25;
const STIFF: f32 = 0.6;
const DAMP: f32 = 0.25;
const GRAVITY: f32 = 24.0;

struct Link {
    a: usize,
    b: usize,
    len: f32,
    k: f32,
    bend: bool,
}

pub struct Cloth {
    pts: Vec<V3>,
    vel: Vec<V3>,
    links: Vec<Link>,
    s: f32,
    top: f32,
    bottom: f32,
    chest_rest: Basis,
    last: V3,
    t: f32,
    rest: f32,
    pub wind: V3,
}

/// Cheap smooth noise in -1..1.
/// The air when nothing blows.
pub const CALM: V3 = V3::new(-0.8, 0.0, 0.3);

fn gust(p: V3, t: f32) -> f32 {
    let a = (p.x * 1.7 + t * 2.3).sin() + (p.z * 2.1 - t * 1.7 + 1.3).sin();
    let b = (p.x * 3.9 - t * 5.1 + p.z * 2.7).sin() * 0.6;
    (a + b) / 2.6
}

impl Cloth {
    pub fn new(lib: &Library, pose: &Pose, body: u8) -> Self {
        let s = pose.scale;
        let (top, bottom) = WIDTHS[usize::from(body.min(1))];
        let width = |v: f32| (top + (bottom - top) * v.powf(0.8)) * s;
        let rest = |i: usize, j: usize| {
            let v = j as f32 / (ROWS - 1) as f32;
            [
                (i as f32 / (COLS - 1) as f32 - 0.5) * width(v),
                v * LENGTH * s,
            ]
        };
        let mut links = Vec::new();
        let mut link = |a: (usize, usize), b: (usize, usize), k: f32| {
            if b.0 < COLS && b.1 < ROWS {
                let (p, q) = (rest(a.0, a.1), rest(b.0, b.1));
                links.push(Link {
                    a: a.1 * COLS + a.0,
                    b: b.1 * COLS + b.0,
                    len: (p[0] - q[0]).hypot(p[1] - q[1]),
                    k,
                    bend: b.0.abs_diff(a.0) == 2 || b.1 - a.1 == 2,
                });
            }
        };
        for j in 0..ROWS {
            for i in 0..COLS {
                if j > 0 {
                    link((i, j), (i + 1, j), 1.0);
                    link((i, j), (i + 2, j), STIFF * 0.5);
                }
                link((i, j), (i, j + 1), 1.0);
                link((i, j), (i + 1, j + 1), 0.5);
                if i + 1 < COLS {
                    link((i + 1, j), (i, j + 1), 0.5);
                }
                link((i, j), (i, j + 2), STIFF * 0.5);
            }
        }
        let mut c = Self {
            pts: vec![V3::ZERO; COLS * ROWS],
            vel: vec![V3::ZERO; COLS * ROWS],
            links,
            s,
            top,
            bottom,
            chest_rest: lib.rest_g[Bone::Chest as usize]
                .basis
                .orthonormalized()
                .inverse(),
            last: V3::ZERO,
            t: 0.0,
            rest: 0.0,
            wind: CALM,
        };
        c.reset(pose);
        c
    }

    /// shoulder centre, right -> left, up, back
    fn frame(&self, p: &Pose) -> [V3; 4] {
        let (l, r) = (p.bone(Bone::UpperL).origin, p.bone(Bone::UpperR).origin);
        let b = p.bone(Bone::Chest).basis.orthonormalized() * self.chest_rest;
        [
            (l + r) * 0.5,
            (l - r).normalized(),
            b * V3::UP,
            b * V3::new(0.0, 0.0, -1.0),
        ]
    }
    fn pin(&self, f: &[V3; 4], i: usize) -> V3 {
        let u = i as f32 / (COLS - 1) as f32 * 2.0 - 1.0;
        let c = 0.05 * (1.0 - u * u);
        f[0] - f[1] * (u * self.top * 0.5 * self.s)
            + f[2] * ((DROP + c) * self.s)
            + f[3] * ((BACK + c) * self.s)
    }
    fn reset(&mut self, p: &Pose) {
        let f = self.frame(p);
        for j in 0..ROWS {
            for i in 0..COLS {
                let v = j as f32 / (ROWS - 1) as f32;
                let u = i as f32 / (COLS - 1) as f32 - 0.5;
                let w = (self.bottom - self.top) * v.powf(0.8) * self.s;
                let mut q = self.pin(&f, i) + f[3] * (v * 0.12 * self.s) - f[1] * (u * w)
                    + V3::DOWN * (v * LENGTH * self.s);
                q.y = q.y.max(0.02);
                self.pts[j * COLS + i] = q;
                self.vel[j * COLS + i] = V3::ZERO;
            }
        }
        self.last = f[0];
    }

    /// Advance; the pose must have been evaluated for the present time.
    pub fn sim(&mut self, pose: &Pose, dt: f32) {
        self.rest += dt;
        let n = ((self.rest / STEP) as usize).min(8);
        self.rest = (self.rest - n as f32 * STEP).clamp(0.0, STEP);
        let to = self.frame(pose);
        if to[0].distance_to(self.last) > 1.5 {
            self.reset(pose);
            return;
        }
        if n == 0 {
            return;
        }
        // collision bodies; the shoulders travel in even steps between two poses, so that a jump of the pose does not whip the cloth
        let b = BODY * self.s;
        let o = |x: Bone| pose.bone(x).origin;
        let mut caps = [
            (Bone::Hips, Bone::Chest, 0.155),
            (Bone::Chest, Bone::Head, 0.12),
            (Bone::ThighL, Bone::CalfL, 0.105),
            (Bone::ThighR, Bone::CalfR, 0.105),
            (Bone::CalfL, Bone::FootL, 0.07),
            (Bone::CalfR, Bone::FootR, 0.07),
            (Bone::UpperL, Bone::LowerL, 0.065),
            (Bone::UpperR, Bone::LowerR, 0.065),
        ]
        .map(|(p, q, r)| (o(p), o(q) - o(p), r * b))
        .to_vec();
        caps.push((o(Bone::Head), to[2] * (0.17 * self.s), 0.15 * b));
        let from = self.last;
        for k in 1..=n {
            let mut f = to;
            f[0] = from.lerp(to[0], k as f32 / n as f32);
            let shift = f[0] - to[0];
            self.step(&f, shift, &caps);
        }
        self.last = to[0];
    }

    fn step(&mut self, f: &[V3; 4], shift: V3, caps: &[(V3, V3, f32)]) {
        let dt = STEP;
        self.t += dt;
        let old = self.pts.clone();
        let keep = DAMP.powf(dt);
        let drag = 1.0 - (-2.2 * dt).exp();
        let n = self.pts.len();
        for i in COLS..n {
            let w = self.wind * (1.0 + 1.1 * gust(self.pts[i], self.t));
            let v = (self.vel[i] * keep + V3::new(0.0, -GRAVITY * dt, 0.0)).lerp(w, drag);
            self.vel[i] = v.limit_length(Some(14.0));
            self.pts[i] += self.vel[i] * dt;
        }
        for i in 0..COLS {
            self.pts[i] = self.pin(f, i);
        }
        let row = LENGTH * self.s / (ROWS - 1) as f32;
        for it in 0..6 {
            for l in &self.links {
                let dv = self.pts[l.b] - self.pts[l.a];
                let d = dv.length();
                if d < 1e-5 || (l.bend && d > l.len) {
                    continue;
                }
                let e = dv * ((d - l.len) / d * l.k);
                if l.a < COLS {
                    if l.b >= COLS {
                        self.pts[l.b] -= e;
                    }
                } else {
                    self.pts[l.a] += e * 0.5;
                    self.pts[l.b] -= e * 0.5;
                }
            }
            self.tether(row, 1.06);
            if it % 2 == 0 {
                for i in COLS..n {
                    let mut p = self.pts[i];
                    for (a, ab, r) in caps {
                        let w = p - (*a + shift);
                        let u = (w.dot(*ab) / ab.length_squared().max(1e-5)).clamp(0.0, 1.0);
                        let e = w - *ab * u;
                        let d = e.length();
                        if d < *r {
                            p += if d > 1e-4 { e / d } else { f[3] } * (*r - d);
                        }
                    }
                    // stays behind the shoulders and never rises over the hood
                    let rel = p - f[0];
                    let (hh, bk) = (rel.dot(f[2]), rel.dot(f[3]));
                    if hh > -0.10 * self.s && bk < 0.13 * self.s {
                        p += f[3] * ((0.13 * self.s - bk) * 0.6);
                    } else if hh > -0.45 * self.s && bk < 0.0 {
                        p -= f[3] * (bk * 0.5);
                    }
                    let over = p.y - f[0].y + 0.05 * self.s;
                    if over > 0.0 {
                        p.y -= over * 0.6;
                    }
                    p.y = p.y.max(0.015);
                    self.pts[i] = p;
                }
            }
        }
        self.tether(row, 1.10);
        for i in COLS..n {
            let mut v = (self.pts[i] - old[i]) / dt;
            if self.pts[i].y < 0.02 {
                v.x *= 0.85;
                v.z *= 0.85;
            }
            self.vel[i] = v.limit_length(Some(14.0));
        }
    }

    /// Nothing may be further from the collar than the cloth is long.
    fn tether(&mut self, row: f32, slack: f32) {
        for i in COLS..self.pts.len() {
            let a = self.pts[i % COLS];
            let dv = self.pts[i] - a;
            let mx = (i / COLS) as f32 * row * slack + 0.02;
            let d = dv.length();
            if d > mx {
                self.pts[i] = a + dv * (mx / d);
            }
        }
    }

    /// Smoothed grid and normals for drawing.
    pub fn mesh(&self) -> (Vec<V3>, Vec<V3>) {
        let cubic = |p0: V3, p1: V3, p2: V3, p3: V3, t: f32| {
            (p1 * 2.0
                + (p2 - p0) * t
                + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * (t * t)
                + (p1 * 3.0 - p0 - p2 * 3.0 + p3) * (t * t * t))
                * 0.5
        };
        let line = |n: usize, get: &dyn Fn(usize) -> V3, i: usize| {
            let (k, u) = (i / SUB, (i % SUB) as f32 / SUB as f32);
            if u == 0.0 {
                get(k)
            } else {
                cubic(
                    get(k.saturating_sub(1)),
                    get(k),
                    get(k + 1),
                    get((k + 2).min(n - 1)),
                    u,
                )
            }
        };
        let mut tmp = vec![V3::ZERO; MESH_COLS * ROWS];
        for j in 0..ROWS {
            for i in 0..MESH_COLS {
                tmp[j * MESH_COLS + i] = line(COLS, &|k| self.pts[j * COLS + k], i);
            }
        }
        let mut v = vec![V3::ZERO; MESH_COLS * MESH_ROWS];
        for j in 0..MESH_ROWS {
            for i in 0..MESH_COLS {
                v[j * MESH_COLS + i] = line(ROWS, &|k| tmp[k * MESH_COLS + i], j);
            }
        }
        let mut n = Vec::with_capacity(v.len());
        for j in 0..MESH_ROWS {
            for i in 0..MESH_COLS {
                let at = |i: usize, j: usize| v[j * MESH_COLS + i];
                let dx = at((i + 1).min(MESH_COLS - 1), j) - at(i.saturating_sub(1), j);
                let dy = at(i, (j + 1).min(MESH_ROWS - 1)) - at(i, j.saturating_sub(1));
                n.push(dy.cross(dx).try_normalized().unwrap_or(V3::UP));
            }
        }
        (v, n)
    }

    #[cfg(test)]
    fn stretch(&self) -> f32 {
        self.links
            .iter()
            .filter(|l| l.k == 1.0)
            .map(|l| self.pts[l.a].distance_to(self.pts[l.b]) / l.len)
            .fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::clips::tests::library;

    #[test]
    fn it_survives_running_turning_and_a_dash() {
        let lib = library();
        let mut p = Pose::new(&lib, "Jog_Fwd", 1.06);
        let mut c = Cloth::new(&lib, &p, 0);
        let mut worst: f32 = 0.0;
        for i in 0..360 {
            let v = if i % 90 < 12 { 11.0 } else { 5.0 };
            p.yaw = (i as f32 / 40.0).sin() * 3.0;
            p.pos += V3::new(p.yaw.sin(), 0.0, p.yaw.cos()) * (v / 60.0);
            p.sim(1.0 / 60.0);
            p.evaluate(&lib, 1.0 / 60.0);
            c.sim(&p, 1.0 / 60.0);
            worst = worst.max(c.stretch());
            assert!(c.pts.iter().all(|q| q.is_finite() && q.y > -0.05));
        }
        assert!(worst < 1.9, "stretched {worst} times");
    }
}
