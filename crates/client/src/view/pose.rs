//! Computes the pose of one figure: time-warped clips, inertial blends, authored overlays, a recoil spring, planted feet and hands on grips.
//! Engine-free. Forward is +z, the figure's left is +x, feet at y = 0; lengths are for a body of 1.8 m and are scaled afterwards.

// bones are walked by number through several arrays at once
#![allow(clippy::needless_range_loop)]

use std::borrow::Cow;
use std::f32::consts::PI;

use godot::builtin::{Basis, EulerOrder, Quaternion, Transform3D, Vector3};

use super::clips::{BONES, Bone, Library};

type V3 = Vector3;
pub const DEG: f32 = PI / 180.0;

/// Easing towards a key.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum E {
    /// slow - fast - slow
    Io,
    /// falls into the key (a blow)
    In,
    /// shoots away from the last key and settles
    Out,
    Lin,
}

/// What an overlay track moves. Angles in degrees about the axes of the figure (x: pitch forward, y: turn left, z: roll).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ch {
    Rot(Bone),
    /// hips, metres; knees bend to keep the feet where they are
    Hips,
    /// feet off the floor, metres (y)
    Air,
    /// whole body about the hips, degrees
    Tilt,
    /// ankle offsets, metres
    StepL,
    StepR,
    /// the boss's wheel: centre (metres), angles, and x: 0 on the back .. 1 where the keys say, -1 gone
    WheelPos,
    WheelRot,
    WheelHold,
    /// where the hands hold the wheel, metres from its centre; `Grip`: x left, y right, 0..1
    HandL,
    HandR,
    Grip,
}

/// (seconds, clip time)
pub type WarpKeys = Cow<'static, [(f32, f32)]>;
pub type Key = (f32, [f32; 3], E);
pub type Track = (Ch, &'static [Key]);
/// Overlay tracks: authored ones are static, falls are made up on the spot.
#[derive(Clone)]
pub enum Tracks {
    Fixed(&'static [Track]),
    Made(Vec<(Ch, Vec<Key>)>),
}
impl Tracks {
    fn each(&self, mut f: impl FnMut(Ch, &[Key])) {
        match self {
            Tracks::Fixed(t) => t.iter().for_each(|(c, k)| f(*c, k)),
            Tracks::Made(t) => t.iter().for_each(|(c, k)| f(*c, k)),
        }
    }
}

fn v3(a: [f32; 3]) -> V3 {
    V3::new(a[0], a[1], a[2])
}

/// Value of a track at time t.
pub fn track_at(k: &[Key], t: f32) -> V3 {
    if t <= k[0].0 {
        return v3(k[0].1);
    }
    for w in k.windows(2) {
        if t < w[1].0 {
            let u = (t - w[0].0) / (w[1].0 - w[0].0);
            let u = match w[1].2 {
                E::Io => u * u * (3.0 - 2.0 * u),
                E::In => u * u * u,
                E::Out => 1.0 - (1.0 - u).powi(3),
                E::Lin => u,
            };
            return v3(w[0].1).lerp(v3(w[1].1), u);
        }
    }
    v3(k[k.len() - 1].1)
}

/// Monotone cubic through (seconds, clip time): no overshoot, so a hold stays a hold.
pub fn warp_at(k: &[(f32, f32)], t: f32) -> f32 {
    let n = k.len();
    if n < 2 || t <= k[0].0 {
        return k[0].1;
    }
    let slope = |i: usize| (k[i + 1].1 - k[i].1) / (k[i + 1].0 - k[i].0).max(1e-5);
    let tangent = |i: usize| {
        if i == 0 {
            slope(0)
        } else if i == n - 1 {
            if n > 2 { 0.0 } else { slope(0) }
        } else {
            let (a, b) = (slope(i - 1), slope(i));
            if a * b <= 0.0 {
                0.0
            } else {
                2.0 * a * b / (a + b)
            }
        }
    };
    for i in 1..n {
        if t <= k[i].0 {
            let h = k[i].0 - k[i - 1].0;
            let u = (t - k[i - 1].0) / h.max(1e-5);
            let (u2, u3) = (u * u, u * u * u);
            return k[i - 1].1 * (2.0 * u3 - 3.0 * u2 + 1.0)
                + tangent(i - 1) * h * (u3 - 2.0 * u2 + u)
                + k[i].1 * (3.0 * u2 - 2.0 * u3)
                + tangent(i) * h * (u3 - u2);
        }
    }
    k[n - 1].1
}

#[derive(Clone, Copy, Default)]
struct Leg {
    lock: bool,
    pos: V3,
    off: V3,
    down: bool,
}

/// How the wheel is carried right now.
#[derive(Clone, Copy, Debug, Default)]
pub struct WheelPose {
    /// 0 on the back, 1 keyed, below 0 = not with the body
    pub hold: f32,
    pub pos: V3,
    pub rot: V3,
}

#[derive(Clone)]
struct Overlay {
    tracks: Tracks,
    t: f32,
    rate: f32,
    /// fades out when it is replaced
    out: f32,
}

pub struct Pose {
    pub scale: f32,
    pub yaw: f32,
    pub pos: V3,
    /// standing posture: extra angles in radians that are always there
    pub offsets: Vec<(Bone, V3)>,
    pub hips_offset: V3,
    /// height of thrown bodies, metres
    pub air: f32,
    pub tilt: V3,
    pub lift: f32,
    /// feet are planted / legs are solved
    pub foot_lock: f32,
    pub foot_ik: bool,
    /// left hand on the grip of a two-handed weapon, in the space of the right hand bone; None = one-handed
    pub grip: Option<V3>,
    pub grip_axis: V3,
    pub grip_want: f32,
    pub look: Option<V3>,
    pub wheel: Option<WheelPose>,
    /// current global transforms in model space
    pub g: [Transform3D; BONES],
    /// footfalls since the last call of `take_steps`: world position, left?
    steps: Vec<(V3, bool)>,
    clip: usize,
    time: f32,
    speed: f32,
    /// keys, seconds, rate
    warp: Option<(WarpKeys, f32, f32)>,
    blend: f32,
    blend_t: f32,
    want_offsets: bool,
    q: [Quaternion; BONES],
    hip: V3,
    oq: [Quaternion; BONES],
    ohip: V3,
    over: Vec<Overlay>,
    s: V3,
    sv: V3,
    lean: V3,
    last_pos: V3,
    last_vel: V3,
    look_now: (f32, f32),
    grip_w: f32,
    air_ov: f32,
    tilt_ov: V3,
    legs: [Leg; 2],
    fresh: bool,
}

impl Pose {
    pub fn new(lib: &Library, clip: &str, scale: f32) -> Self {
        let mut p = Self {
            scale,
            yaw: 0.0,
            pos: V3::ZERO,
            offsets: Vec::new(),
            hips_offset: V3::ZERO,
            air: 0.0,
            tilt: V3::ZERO,
            lift: 0.0,
            foot_lock: 1.0,
            foot_ik: true,
            grip: None,
            grip_axis: V3::new(0.0, 0.0, 1.0),
            grip_want: 1.0,
            look: None,
            wheel: None,
            g: lib.rest_g,
            steps: Vec::new(),
            clip: lib.find(clip),
            time: 0.0,
            speed: 1.0,
            warp: None,
            blend: 0.0,
            blend_t: 1.0,
            want_offsets: false,
            q: lib.rest_q,
            hip: lib.rest_p[Bone::Hips as usize],
            oq: [Quaternion::default(); BONES],
            ohip: V3::ZERO,
            over: Vec::new(),
            s: V3::ZERO,
            sv: V3::ZERO,
            lean: V3::ZERO,
            last_pos: V3::ZERO,
            last_vel: V3::ZERO,
            look_now: (0.0, 0.0),
            grip_w: 0.0,
            air_ov: 0.0,
            tilt_ov: V3::ZERO,
            legs: [Leg::default(); 2],
            fresh: true,
        };
        p.evaluate(lib, 0.0);
        p
    }

    pub fn play(&mut self, clip: usize, blend: f32, speed: f32, from: f32) {
        self.clip = clip;
        self.warp = None;
        self.time = from;
        self.speed = speed;
        self.begin(blend);
    }
    /// Play a clip along keys (seconds, clip time); rate 2 = twice as fast.
    pub fn play_keys(
        &mut self,
        clip: usize,
        keys: impl Into<Cow<'static, [(f32, f32)]>>,
        blend: f32,
        rate: f32,
    ) {
        let keys = keys.into();
        self.clip = clip;
        self.time = keys[0].1;
        self.warp = Some((keys, 0.0, rate));
        self.begin(blend);
    }
    fn begin(&mut self, blend: f32) {
        self.blend = blend;
        self.blend_t = 0.0;
        self.want_offsets = blend > 0.0;
    }
    /// New rate for the running keys and what is laid over them.
    pub fn pace(&mut self, rate: f32) {
        if let Some((_, _, r)) = &mut self.warp {
            *r = rate;
        }
        for o in self.over.iter_mut().filter(|o| o.out >= 1.0) {
            o.rate = rate;
        }
    }
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }
    pub fn clip(&self) -> usize {
        self.clip
    }
    /// Phase 0..1 of the running clip.
    pub fn phase(&self, lib: &Library) -> f32 {
        (self.time / lib.clips[self.clip].length).rem_euclid(1.0)
    }
    /// Start an overlay; the running one fades over a tenth of a second instead of snapping.
    pub fn overlay(&mut self, tracks: Tracks, rate: f32) {
        self.clear_overlay();
        self.over.push(Overlay {
            tracks,
            t: 0.0,
            rate,
            out: 1.0,
        });
    }
    pub fn clear_overlay(&mut self) {
        for o in &mut self.over {
            o.out = o.out.min(0.999);
        }
    }
    pub fn recoil(&mut self, dir: V3, power: f32) {
        let l = (Basis::from_axis_angle(V3::UP, -self.yaw) * dir).try_normalized();
        if let Some(l) = l {
            self.sv += V3::new(l.z, 0.0, -l.x) * 9.0 * power;
        }
    }
    /// What the last blow still does to the body: pitch, -, roll in radians.
    pub fn shock(&self) -> V3 {
        self.s
    }
    pub fn take_steps(&mut self) -> Vec<(V3, bool)> {
        std::mem::take(&mut self.steps)
    }

    /// Advance the clocks and springs.
    pub fn sim(&mut self, dt: f32) {
        if let Some((k, t, rate)) = &mut self.warp {
            *t += dt * *rate;
            self.time = warp_at(k, *t);
        } else {
            self.time += dt * self.speed;
        }
        self.blend_t += dt;
        for o in &mut self.over {
            o.t += dt * o.rate;
            if o.out < 1.0 {
                o.out -= dt * 9.0;
            }
        }
        self.over.retain(|o| o.out > 0.0);
        // slightly under-damped: overshoots once
        // (In small steps: at ten frames a second one large step would make it swing ever wider.)
        let n = (dt / 0.012).ceil().max(1.0);
        for _ in 0..n as usize {
            self.sv += (-self.s * 210.0 - self.sv * 15.0) * (dt / n);
            self.s += self.sv * (dt / n);
        }
        if self.fresh {
            self.last_pos = self.pos;
            self.fresh = false;
        }
        if dt > 0.0 {
            let mut v = (self.pos - self.last_pos) / dt;
            v.y = 0.0;
            if v.length() > 40.0 {
                v = V3::ZERO;
            }
            let sm = self.last_vel.lerp(v, 1.0 - (-20.0 * dt).exp());
            let a = ((sm - self.last_vel) / dt).limit_length(Some(40.0));
            let l = Basis::from_axis_angle(V3::UP, -self.yaw) * a;
            self.lean = self
                .lean
                .lerp(V3::new(l.z, 0.0, -l.x) * 0.010, 1.0 - (-9.0 * dt).exp());
            self.last_vel = sm;
        }
        self.last_pos = self.pos;
    }
    pub fn speed_now(&self) -> f32 {
        self.last_vel.length()
    }
    pub fn velocity(&self) -> V3 {
        self.last_vel
    }

    /// Model space -> world.
    pub fn root(&self) -> Transform3D {
        let tl = self.tilt + self.tilt_ov;
        let b = Basis::from_euler(EulerOrder::YXZ, tl);
        let pv = if tl == V3::ZERO {
            V3::ZERO
        } else {
            self.g[Bone::Hips as usize].origin * self.scale
        };
        let up = V3::new(0.0, self.air + (self.air_ov + self.lift) * self.scale, 0.0);
        let m = Transform3D::new(
            b * Basis::from_scale(V3::splat(self.scale)),
            pv + up - b * pv,
        );
        Transform3D::new(Basis::from_axis_angle(V3::UP, self.yaw), self.pos) * m
    }
    /// World transform of a bone.
    pub fn bone(&self, b: Bone) -> Transform3D {
        self.root() * self.g[b as usize]
    }

    fn ov(&self, want: Ch) -> V3 {
        let mut v = V3::ZERO;
        for o in &self.over {
            o.tracks.each(|c, k| {
                if c == want {
                    v += track_at(k, o.t) * ease(o.out);
                }
            });
        }
        v
    }

    /// Compute `g`. dt = time since the last evaluation.
    pub fn evaluate(&mut self, lib: &Library, dt: f32) {
        const HIP: usize = Bone::Hips as usize;
        if self.want_offsets {
            // inertial blend: how far the last pose is from the start of the new clip; that difference decays
            let (lq, lh) = (self.q, self.hip);
            lib.sample(self.clip, self.time, &mut self.q, &mut self.hip);
            for i in 0..BONES {
                let mut o = (lq[i] * self.q[i].inverse()).normalized();
                if o.w < 0.0 {
                    o = Quaternion::new(-o.x, -o.y, -o.z, -o.w);
                }
                self.oq[i] = o;
            }
            self.ohip = lh - self.hip;
            self.want_offsets = false;
        } else {
            lib.sample(self.clip, self.time, &mut self.q, &mut self.hip);
        }
        if self.blend > 0.0 && self.blend_t < self.blend {
            let u = self.blend_t / self.blend;
            let w = 1.0 - u * u * u * (u * (u * 6.0 - 15.0) + 10.0);
            for i in 0..BONES {
                self.q[i] = Quaternion::default().slerp(self.oq[i], w) * self.q[i];
            }
            self.hip += self.ohip * w;
        }
        // extra angles
        let mut rot = [V3::ZERO; BONES];
        for (b, v) in &self.offsets {
            rot[*b as usize] += *v;
        }
        for o in &self.over {
            o.tracks.each(|c, k| {
                if let Ch::Rot(b) = c {
                    rot[b as usize] += track_at(k, o.t) * DEG * ease(o.out);
                }
            });
        }
        let hips = self.hips_offset + self.ov(Ch::Hips);
        self.air_ov = self.ov(Ch::Air).y;
        self.tilt_ov = self.ov(Ch::Tilt) * DEG;
        let sp = self.s + self.lean;
        rot[HIP] += sp * 0.35;
        rot[Bone::Chest as usize] += sp * 0.75;
        rot[Bone::Head as usize] += self.s * 0.5;
        // the head turns to what it watches
        let mut want = (0.0, 0.0);
        if let Some(p) = self.look {
            let d = Basis::from_axis_angle(V3::UP, -self.yaw) * (p - self.pos);
            if d.z > -0.5 && d.length() > 0.3 {
                want = (d.x.atan2(d.z).clamp(-1.0, 1.0) * 0.6, 0.0);
            }
        }
        let k = 1.0 - (-8.0 * dt).exp();
        self.look_now.0 += (want.0 - self.look_now.0) * k;
        let lk = V3::new(0.0, self.look_now.0 * 0.5, 0.0);
        rot[Bone::Head as usize] += lk;
        rot[Bone::Neck as usize] += lk;

        let local = |q: &[Quaternion; BONES], hip: V3, i: usize| {
            Transform3D::new(
                Basis::from_quaternion(q[i]),
                if i == HIP { hip } else { lib.rest_p[i] },
            )
        };
        // ankles as the clip has them, whatever the hips do
        let mut ankle = [Transform3D::IDENTITY; 2];
        let hg = local(&self.q, self.hip, 0) * local(&self.q, self.hip, HIP);
        for (a, l) in ankle
            .iter_mut()
            .zip([Bone::ThighL as usize, Bone::ThighR as usize])
        {
            *a = hg
                * local(&self.q, self.hip, l)
                * local(&self.q, self.hip, l + 1)
                * local(&self.q, self.hip, l + 2);
        }
        ankle[0].origin += self.ov(Ch::StepL);
        ankle[1].origin += self.ov(Ch::StepR);
        for i in 0..BONES {
            let l = local(&self.q, self.hip, i);
            let mut g = if i == 0 { l } else { self.g[lib.parent[i]] * l };
            if i == HIP {
                g.origin += hips;
            }
            if rot[i] != V3::ZERO {
                g.basis = Basis::from_euler(EulerOrder::YXZ, rot[i]) * g.basis;
            }
            self.g[i] = g;
        }
        self.solve_feet(lib, dt, ankle);
        if let Some(grip) = self.grip {
            let palm = self.g[Bone::HandR as usize] * grip;
            let axis = (self.g[Bone::HandR as usize].basis * self.grip_axis).normalized();
            let reach = self.g[Bone::UpperL as usize].origin.distance_to(palm) / 0.545;
            let want = self.grip_want * (1.0 - smooth(0.98, 1.12, reach));
            self.grip_w += if dt > 0.0 {
                (want - self.grip_w) * (1.0 - (-14.0 * dt).exp())
            } else {
                want - self.grip_w
            };
            let w = self.grip_w;
            self.arm_to(lib, true, palm, w, 0.085, Some(axis));
        }
        if self.wheel.is_some() {
            let hold = self.ov(Ch::WheelHold).x;
            let w = WheelPose {
                hold,
                pos: self.ov(Ch::WheelPos),
                rot: self.ov(Ch::WheelRot),
            };
            self.wheel = Some(w);
            let grip = self.ov(Ch::Grip);
            if grip.x > 0.01 {
                self.arm_to(lib, true, w.pos + self.ov(Ch::HandL), grip.x, 0.06, None);
            }
            if grip.y > 0.01 {
                self.arm_to(lib, false, w.pos + self.ov(Ch::HandR), grip.y, 0.06, None);
            }
        }
    }

    /// Two-bone arm so that the palm (half a hand beyond the wrist) reaches `tgt`, in model space.
    fn arm_to(&mut self, lib: &Library, left: bool, tgt: V3, w: f32, palm: f32, axis: Option<V3>) {
        if w < 0.01 {
            return;
        }
        let ia = if left { Bone::UpperL } else { Bone::UpperR } as usize;
        let (ie, ih) = (ia + 1, ia + 2);
        let (a, e, h) = (self.g[ia].origin, self.g[ie].origin, self.g[ih].origin);
        let (l1, l2) = (a.distance_to(e), e.distance_to(h));
        let tgt = h.lerp(tgt - (tgt - a).normalized() * palm, w);
        let dv = tgt - a;
        let dist = dv
            .length()
            .clamp((l1 - l2).abs() + 0.02 * l1, (l1 + l2) * 0.999);
        let dn = dv.normalized();
        let side = if left { 1.0 } else { -1.0 };
        let mut pole = (e - a) - dn * (e - a).dot(dn);
        pole += V3::new(0.35 * side, -1.0, -0.2).normalized() * 0.12 * l1;
        pole = (pole - dn * pole.dot(dn)).normalized();
        let ca = (l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist);
        let e2 = a + dn * (l1 * ca) + pole * (l1 * (1.0 - ca * ca).max(0.0).sqrt());
        let h2 = a + dn * dist;
        let q2 = arc(h - e, h2 - e2);
        let mut hb = (q2 * self.g[ih].basis).orthonormalized();
        self.g[ia].basis = arc(e - a, e2 - a) * self.g[ia].basis;
        self.g[ie] = Transform3D::new(q2 * self.g[ie].basis, e2);
        if let Some(blade) = axis {
            // fingers close round the grip: the stick direction of the left hand lines up with the blade
            let ax = (hb * V3::new(0.0055, 0.168, 0.986)).normalized();
            let bl = if ax.dot(blade) > -0.2 { blade } else { -blade };
            let q = Quaternion::default().slerp(Quaternion::from_rotation_arc(ax, bl), w);
            hb = Basis::from_quaternion(q) * hb;
        }
        self.g[ih] = Transform3D::new(hb, h2);
        let _ = lib;
    }

    fn solve_feet(&mut self, lib: &Library, dt: f32, ankle: [Transform3D; 2]) {
        if !self.foot_ik {
            self.legs = [Leg::default(); 2];
            return;
        }
        let root = self.root();
        let inv = root.affine_inverse();
        for (k, want) in ankle.into_iter().enumerate() {
            let th = if k == 0 { Bone::ThighL } else { Bone::ThighR } as usize;
            let rest_y = lib.rest_g[th + 2].origin.y;
            let w = root * want.origin;
            let low = want.origin.y < rest_y + 0.05 && self.air + self.air_ov < 0.02;
            let mut leg = self.legs[k];
            if low && !leg.down && dt > 0.0 {
                self.steps.push((V3::new(w.x, 0.0, w.z), k == 0));
            }
            leg.down = low;
            if self.foot_lock > 0.0 && low {
                if !leg.lock {
                    leg.lock = true;
                    leg.pos = w + leg.off;
                }
                let mut df = leg.pos - w;
                df.y = 0.0;
                let mx = 0.38 * self.scale;
                // (put somewhere else, not walked there: the old place has no hold on the foot)
                if df.length() > mx * 3.0 {
                    leg.pos = w;
                    df = V3::ZERO;
                }
                if df.length() > mx {
                    leg.pos -= df.normalized() * (df.length() - mx);
                    df = df.normalized() * mx;
                }
                leg.off = df * self.foot_lock;
            } else {
                leg.lock = false;
                leg.off *= (-16.0 * dt).exp();
            }
            let tgt = inv * (w + leg.off);
            self.legs[k] = leg;
            self.leg_to(lib, th, tgt, want.basis);
        }
    }

    fn leg_to(&mut self, lib: &Library, th: usize, tgt: V3, foot: Basis) {
        let (ca, fo) = (th + 1, th + 2);
        let (a, k, f) = (self.g[th].origin, self.g[ca].origin, self.g[fo].origin);
        if f.distance_squared_to(tgt) > 1e-8 {
            let (l1, l2) = (a.distance_to(k), k.distance_to(f));
            let dv = tgt - a;
            let dist = dv
                .length()
                .clamp((l1 - l2).abs() + 0.01 * l1, (l1 + l2) * 0.9995);
            let dn = dv.normalized();
            let mut pole = (k - a) - dn * (k - a).dot(dn);
            pole += V3::new(0.0, 0.0, 0.02 * l1);
            pole = (pole - dn * pole.dot(dn)).normalized();
            let c = (l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist);
            let k2 = a + dn * (l1 * c) + pole * (l1 * (1.0 - c * c).max(0.0).sqrt());
            let f2 = a + dn * dist;
            self.g[th].basis = arc(k - a, k2 - a) * self.g[th].basis;
            self.g[ca] = Transform3D::new(arc(f - k, f2 - k2) * self.g[ca].basis, k2);
            self.g[fo].origin = f2;
        }
        self.g[fo].basis = foot.orthonormalized();
        let toe = Transform3D::new(Basis::from_quaternion(self.q[fo + 1]), lib.rest_p[fo + 1]);
        self.g[fo + 1] = self.g[fo] * toe;
    }
}

fn ease(out: f32) -> f32 {
    let u = out.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
/// Rotation that takes one direction to another; nothing for degenerate input.
fn arc(from: V3, to: V3) -> Basis {
    match (from.try_normalized(), to.try_normalized()) {
        (Some(a), Some(b)) => Basis::from_quaternion(Quaternion::from_rotation_arc(a, b)),
        _ => Basis::IDENTITY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::clips::tests::library;

    #[test]
    fn warps_hold_and_never_overshoot() {
        let k = [(0.0, 0.0), (0.2, 0.3), (0.5, 0.3), (0.6, 0.9), (1.0, 1.0)];
        assert!((warp_at(&k, 0.35) - 0.3).abs() < 1e-5);
        let mut last = -1.0;
        for i in 0..=120 {
            let v = warp_at(&k, i as f32 / 100.0);
            assert!(v >= last - 1e-6 && v <= 1.0 + 1e-6);
            last = v;
        }
    }

    #[test]
    fn planted_feet_stay_when_the_hips_move() {
        let lib = library();
        let mut p = Pose::new(&lib, "Sword_Idle", 1.0);
        for _ in 0..10 {
            p.sim(1.0 / 60.0);
            p.evaluate(&lib, 1.0 / 60.0);
        }
        let a = p.bone(Bone::FootL).origin;
        p.hips_offset = V3::new(0.05, -0.15, 0.08);
        p.evaluate(&lib, 1.0 / 60.0);
        assert!(p.bone(Bone::FootL).origin.distance_to(a) < 0.02);
        assert!(p.bone(Bone::Hips).origin.y < 0.9);
    }

    #[test]
    fn running_makes_footfalls_on_both_sides() {
        let lib = library();
        let mut p = Pose::new(&lib, "Jog_Fwd", 1.0);
        let mut steps = Vec::new();
        for _ in 0..120 {
            p.pos.z += 5.2 / 60.0;
            p.sim(1.0 / 60.0);
            p.evaluate(&lib, 1.0 / 60.0);
            steps.extend(p.take_steps());
        }
        assert!(steps.iter().filter(|s| s.1).count() >= 2, "{}", steps.len());
        assert!(steps.iter().filter(|s| !s.1).count() >= 2);
    }

    #[test]
    fn a_slow_computer_does_not_tear_bodies_apart() {
        let lib = library();
        let mut p = Pose::new(&lib, "Idle", 1.0);
        for i in 0..200 {
            if i % 4 == 0 {
                p.recoil(V3::new(1.0, 0.0, 0.3), 3.0);
            }
            p.sim(0.1);
            p.evaluate(&lib, 0.1);
            assert!(p.s.length() < 3.0, "{:?}", p.s);
        }
    }
    #[test]
    fn a_hand_reaches_the_wheel() {
        const T: &[Track] = &[
            (Ch::WheelPos, &[(0.0, [0.0, 1.3, 0.45], E::Io)]),
            (Ch::HandL, &[(0.0, [0.15, 0.0, 0.0], E::Io)]),
            (Ch::Grip, &[(0.0, [1.0, 1.0, 0.0], E::Io)]),
        ];
        let lib = library();
        let mut p = Pose::new(&lib, "Idle", 1.0);
        p.wheel = Some(WheelPose::default());
        p.overlay(Tracks::Fixed(T), 1.0);
        p.sim(0.01);
        p.evaluate(&lib, 0.01);
        let h = p.g[Bone::HandL as usize].origin;
        assert!(h.distance_to(V3::new(0.15, 1.3, 0.45)) < 0.10, "{h}");
    }
}
