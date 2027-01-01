//! The Rookery: Mother Rook, and the roots that hold up her tree (meshes: `tools/artgen/rookfolk.py`).

use super::*;

/// How high she circles while her tree stands.
const HIGH: f32 = 2.9;
/// Her body above her feet.
const STANDS: f32 = 0.98;

impl Beast {
    pub(super) fn nest_parts(kind: Kind) -> Option<Vec<&'static str>> {
        Some(match kind {
            Kind::MotherRook => vec![
                "mr_body", "mr_neck", "mr_head", "mr_jaw", "mr_tail", "mr_wing", "mr_tip",
                "mr_wing", "mr_tip", "mr_leg", "mr_foot", "mr_leg", "mr_foot",
            ],
            Kind::NestRoot => vec!["nr_root", "nr_half_l", "nr_half_r"],
            Kind::RookwifeOld => return Self::new(Kind::Rookwife, 0.0).map(|b| b.parts),
            _ => return None,
        })
    }

    // --- Mother Rook: in the air a queen, on the ground a heap of feathers that is furious about it -----------------------------------------------------
    pub(super) fn mother_rook(&mut self, n: &Now) {
        let up = sm(n.lift);
        let low = 1.0 - up;
        let g = n.gait * low;
        let ph = self.dist;
        // she falls: no beat has any hold any more
        let falls = 4.0 * n.lift * (1.0 - n.lift) * f32::from(n.falls);
        let beat = n.t * 1.05 + self.seed * 3.0;
        let glide = sm(((n.t * 0.45 + self.seed * 9.0).sin() - 0.35) * 4.0) * up;
        let mut flap = 34.0 * (beat * TAU).cos() * (1.0 - 0.85 * glide);
        let waddle = (ph * TAU).sin();
        let mut y = STANDS + HIGH * up - 0.16 * (beat * TAU).sin() * up
            + 0.07 * g * (ph * TAU * 2.0).cos().abs();
        let mut b = v(
            -6.0 * low + 5.0 * up,
            7.0 * g * waddle,
            9.0 * g * waddle + 11.0 * up * (n.t * 0.6 + self.seed).sin(),
        );
        let mut fwd = 0.0;
        // wings: how far folded, how high
        let mut fold = 0.92 * low;
        let mut raise = 14.0 * up - 16.0 * low + 5.0 * g * waddle;
        let look = 26.0 * self.whim(n.t, 5.0, 1.7, 0.0) * low;
        // the neck goes forward in jerks, like that of any rook
        let jerk = sm((ph * 2.0).fract() * 4.0) - (ph * 2.0).fract();
        let mut neck = v(8.0 + 10.0 * g * jerk, look, 0.0);
        let mut head = v(16.0, 0.6 * look, 7.0 * (n.t * 0.9).sin() * low);
        let mut jaw = 3.0;
        let mut reach = 0.10 * g * jerk;
        match n.act {
            Some(Act::RootCall | Act::SendBrood) => {
                let k = tr(
                    n.u,
                    &[(0.0, 0.0), (0.45, 0.8), (1.0, 1.0), (1.4, 1.0), (1.8, 0.0)],
                );
                neck.x -= 40.0 * k;
                head.x -= 30.0 * k;
                jaw += 30.0 * k + 6.0 * k * (n.u * 44.0).sin();
                fold *= 1.0 - k;
                raise = raise * (1.0 - k) + 46.0 * k;
                flap *= 1.0 - 0.7 * k;
                b.x -= 16.0 * k;
            }
            Some(Act::Branches) => {
                // she tears at the crown above her until it comes down
                let k = tr(n.u, &[(0.0, 0.0), (0.3, 1.0), (1.1, 1.0), (1.7, 0.0)]);
                let tug = (n.u * 24.0).sin();
                neck = neck.lerp(v(-44.0 + 12.0 * tug, 14.0 * tug, 0.0), k);
                head.x = head.x * (1.0 - k) - 24.0 * k;
                jaw += 9.0 * k * tug.max(0.0);
                flap = flap * (1.0 - k) + 46.0 * k * (n.u * TAU * 2.6).cos();
                fold *= 1.0 - k;
                y += 0.35 * k * up;
            }
            Some(Act::WingBlast) => {
                let back = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (0.92, 1.06), (1.0, 0.0)]);
                let clap = tr(n.u, &[(0.92, 0.0), (1.02, 1.0), (1.3, 1.0), (1.9, 0.0)]);
                fold = fold * (1.0 - back - clap).max(0.0) - 1.05 * clap;
                raise = raise * (1.0 - (back + clap).min(1.0)) + 62.0 * back + 6.0 * clap;
                flap *= 1.0 - (back + clap).min(1.0);
                b.x += -30.0 * back - 12.0 * clap;
                fwd = -0.35 * back + 0.30 * clap;
                y -= 1.4 * up * back.max(clap);
                jaw += 22.0 * clap;
            }
            Some(Act::BigPeck) => {
                let back = tr(n.u, &[(0.0, 0.0), (0.45, 1.0), (0.60, 1.05), (0.70, 0.0)]);
                let out = tr(n.u, &[(0.60, 0.0), (0.70, 1.0), (0.92, 1.0), (1.35, 0.0)]);
                neck.x += -62.0 * back + 30.0 * out;
                neck.y *= 1.0 - (back + out).min(1.0);
                head.x += 34.0 * back + 8.0 * out;
                jaw += 20.0 * back * (1.0 - out);
                b.x += -14.0 * back + 26.0 * out;
                fwd = -0.30 * back + 0.85 * out;
                reach += 0.30 * out;
                raise += 20.0 * back + 14.0 * out;
                fold *= 1.0 - 0.45 * back.max(out);
            }
            Some(Act::BigFlap) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (1.12, 1.05), (1.20, 0.0)]);
                let down = tr(n.u, &[(1.12, 0.0), (1.21, 1.0), (1.5, 1.0), (2.0, 0.0)]);
                fold *= 1.0 - k.max(down);
                raise = raise * (1.0 - (k + down).min(1.0)) + 72.0 * k - 24.0 * down;
                y += 0.25 * k - 0.24 * down;
                b.x += -20.0 * k + 8.0 * down;
                neck.x -= 22.0 * k;
                jaw += 24.0 * k;
            }
            Some(Act::Hit) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                neck.x -= 18.0 * k;
                raise += 16.0 * k;
                jaw += 14.0 * k;
            }
            Some(Act::Stagger) => {
                // she lies there, all wings
                let k = tr(n.u, &[(0.0, 0.0), (0.3, 1.0), (4.2, 1.0), (5.0, 0.0)]) * low;
                y -= 0.52 * k;
                b.z += 17.0 * k;
                fold *= 1.0 - 0.8 * k;
                raise = raise * (1.0 - k) + (-14.0 + 9.0 * (n.u * 7.0).sin()) * k;
                neck = neck.lerp(v(44.0, 24.0 * (n.u * 2.0).sin(), 0.0), k);
                jaw += 16.0 * k;
            }
            _ => {}
        }
        if falls > 0.0 {
            b.x += 34.0 * falls;
            b.z += 40.0 * falls * (n.t * 7.0).sin();
            raise += 50.0 * falls;
            flap = flap * (1.0 - falls) + 26.0 * falls * (n.t * 31.0).sin();
            jaw += 26.0 * falls;
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        let bend = e(neck.x, neck.y, neck.z);
        let throat = root * at(v(0.0, 0.26, 0.62 + reach), bend);
        self.at[1] = Some(throat);
        let skull = throat * at(v(0.0, 0.30, 0.26), e(head.x - 0.5 * neck.x, head.y, head.z));
        self.at[2] = Some(skull);
        self.at[3] = Some(skull * at(v(0.0, -0.07, 0.36), e(jaw, 0.0, 0.0)));
        let steer = 9.0 * (n.t * 1.3).sin() * up;
        self.at[4] = Some(root * at(v(0.0, 0.06, -0.80), e(-4.0 + 12.0 * low, 0.0, steer)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let m = Basis::from_scale(v(s, 1.0, 1.0));
            let lift = raise + flap * up.max(f32::from(n.act == Some(Act::Branches)));
            // (raised, it turns about its own length: the feathers hang from the arm like a
            // cloak, instead of pointing away from whoever stands in front of her)
            let turn = -58.0 * sm(((raise - 12.0) / 34.0).clamp(0.0, 1.0));
            let arm = m * e(0.0, 74.0 * fold, lift) * e(turn, 0.0, 0.0);
            let wing = X::new(arm, v(s * 0.36, 0.26, 0.22));
            self.at[5 + i * 2] = Some(root * wing);
            // the hand of the wing answers late
            let late = 26.0 * ((beat - 0.15) * TAU).cos() * (1.0 - 0.85 * glide) * up;
            let tip = X::new(
                e(0.0, 14.0 * fold, late - 0.42 * raise - 0.2 * flap),
                v(1.12, 0.0, 0.03),
            );
            self.at[6 + i * 2] = Some(root * wing * tip);
            // legs: under her, or drawn up behind
            let (f, h) = tread(ph + 0.5 * i as f32, 0.58, self.stride(n.speed), 0.20);
            let hip = root * v(s * 0.26, -0.28, -0.02);
            let on = v(s * 0.32, 0.03 + h * g, 0.10) + n.dir * (f * g);
            let tucked = root * v(s * 0.24, -0.52, -0.62);
            let foot = on.lerp(tucked, up);
            // (falling, the ground is still too far away for them)
            let d = (foot - hip).limit_length(Some(0.84));
            let foot = hip + d;
            let mut leg = along(hip, d, root.basis * v(0.0, 0.0, 1.0));
            let long = (d.length() / 0.70).clamp(0.35, 1.2);
            leg.basis = leg.basis * Basis::from_scale(v(1.0, long, 1.0));
            self.at[9 + i * 2] = Some(leg);
            let claw = e(62.0 * up + 24.0 * g * (h * 5.0).min(1.0), s * 10.0, 0.0);
            self.at[10 + i * 2] = Some(at(foot, claw));
        }
        self.hips = root * v(0.0, -0.1, -0.4);
        self.chest = root * v(0.0, 0.1, 0.3);
        self.head = skull * v(0.0, 0.05, 0.3);
        self.hand = skull * v(0.0, -0.08, 0.95);
        self.shocked(n, y, 0.25);
    }

    // --- a nest root: a knee of wood that beats like a heart; cut through it falls apart and sinks ------------------------------------------------------
    pub(super) fn nest_root(&mut self, n: &Now) {
        let comes = tr(n.t, &[(0.0, 0.0), (0.45, 1.12), (0.65, 0.97), (0.8, 1.0)]);
        // two beats, and a pause
        let u = (n.t * 0.9 + self.seed * 4.0).fract();
        let thump = (-(u * 9.0)).exp() + 0.7 * f32::from(u > 0.22) * (-((u - 0.22) * 9.0)).exp();
        let mut wide = 1.0 + 0.055 * thump;
        let mut tall = 1.0 + 0.030 * thump;
        let mut y = -1.45 * (1.0 - comes);
        let mut lean = v(0.0, 0.0, 0.0);
        let mut split = None;
        match n.act {
            Some(Act::Heave) => {
                let down = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (1.02, 1.0), (1.10, 0.0)]);
                let out = tr(n.u, &[(1.02, 0.0), (1.10, 1.0), (1.3, 0.8), (1.9, 0.0)]);
                tall += -0.26 * down + 0.30 * out;
                wide += 0.16 * down + 0.10 * out;
                lean.z = 2.5 * down * (n.u * 50.0).sin();
            }
            Some(Act::Split) => split = Some(n.u),
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.15, 1.0), (0.7, 0.0)]);
                lean.x = -9.0 * k;
                lean.z = 5.0 * k * (n.u * 30.0).sin();
                wide += 0.07 * k;
            }
            _ => {}
        }
        if let Some(u) = split {
            let apart = tr(u, &[(0.0, 0.0), (0.22, 0.8), (0.5, 1.0)]);
            y = -1.25 * sm((u - 0.55) / 0.95);
            self.at[0] = None;
            for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
                let p = v(s * 0.22 * apart, y, 0.0);
                self.at[1 + i] = Some(at(p, e(0.0, 0.0, -s * 24.0 * apart)));
            }
        } else {
            let b = e(lean.x, 0.0, lean.z) * Basis::from_scale(v(wide, tall, wide));
            self.at[0] = Some(at(v(0.0, y, 0.0), b));
            (self.at[1], self.at[2]) = (None, None);
        }
        self.hips = v(0.0, 0.3, 0.0);
        self.chest = v(0.0, 0.8 + y.min(0.0) * 0.5, 0.1);
        self.head = v(0.0, 1.2 + y.min(0.0) * 0.6, 0.1);
        self.hand = self.head;
    }

    /// She sits in the Hollow Elm and has only two left.
    pub(super) fn rookwife_old(&mut self, n: &Now) {
        let mut m = *n;
        m.flock = 2;
        m.gait = 0.0;
        self.rookwife(&m);
        // (nobody sees her knees under all the feathers)
        self.whole(at(v(0.0, -0.46, 0.0), Basis::IDENTITY));
        // she looks up more than at one
        if let Some(h) = self.at[2] {
            let k = 22.0 * sm(self.whim(n.t, 8.0, 3.5, 0.0));
            self.at[2] = Some(h * at(V3::ZERO, e(-k, 0.0, 0.0)));
        }
    }
}
