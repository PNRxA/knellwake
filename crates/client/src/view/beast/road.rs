//! The drove road: the Drover, his cattle of straw, the weathercock (meshes: `tools/artgen/roadfolk.py`).

use super::*;

/// How high the post is that a weathercock sits on.
const POST: f32 = 1.2;

impl Beast {
    pub(super) fn road_parts(kind: Kind) -> Option<Vec<&'static str>> {
        Some(match kind {
            Kind::Drover => vec![
                "dv_body", "dv_cape", "dv_head", "dv_goad", "dv_leg", "dv_leg", "dv_arm_u",
                "dv_arm_l", "dv_arm_u", "dv_arm_l",
            ],
            // theirs are black with tar and rain, ours are gold
            Kind::StrawBeast => vec![
                "sb_body", "sb_head", "sb_tail", "sb_leg", "sb_leg", "sb_leg", "sb_leg",
            ],
            Kind::RibbonCow => vec![
                "rc_body",
                "rc_head",
                "rc_tail",
                "rc_leg",
                "rc_leg",
                "rc_leg",
                "rc_leg",
                "rc_ribbon",
            ],
            Kind::Weathercock => {
                let mut p = vec!["wc_body", "wc_head", "wc_tail", "wc_wing", "wc_wing"];
                p.extend(["wc_feather"; 5]);
                p
            }
            Kind::Scarecrow => vec!["scarecrow", "hat"],
            Kind::NineRooks => {
                let mut p = vec!["rook_one"; 9];
                p.push("rook_wall");
                p
            }
            _ => return None,
        })
    }

    // --- Drover: unhurried, everything he does the long goad does --------------------------------------------------------------------------------
    pub(super) fn drover(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let sway = (ph * TAU).sin();
        let breath = 0.008 * (n.t * 1.5 + self.seed * 5.0).sin() * (1.0 - g);
        let y = 0.93 + breath + g * 0.03 * (ph * TAU * 2.0).cos().abs();
        let mut b = v(4.0 + 3.0 * g, 0.0, 3.5 * g * sway);
        let mut fwd = 0.0;
        // he holds his head high: what is under the hat wants to be seen
        let mut look = (
            -12.0,
            30.0 * (n.t * 0.55 + self.seed * 8.0).sin().powi(3) * (1.0 - g),
        );
        // the goad is his staff: butt on the ground, the point far above him; it is set down with every second step
        let tap = g * 0.10 * (ph * TAU).cos();
        let mut hold = v(-0.44, 0.36 + tap.max(0.0), 0.24);
        let mut to = v(-0.03 - 0.10 * tap, 1.0, 0.10 + 1.2 * tap);
        let mut slide = 0.0;
        let mut left = v(0.36, -0.10, 0.10 - 0.16 * g * sway);
        match n.act {
            Some(Act::Whistle) => {
                // two fingers at the mouth; the goad comes down slowly and points where they will run
                let mouth = tr(n.u, &[(0.0, 0.0), (0.32, 1.0), (1.12, 1.0), (1.5, 0.0)]);
                let point = tr(n.u, &[(0.25, 0.0), (0.80, 1.0), (1.35, 1.0), (1.9, 0.0)]);
                let jab = tr(n.u, &[(0.92, 0.0), (1.0, 1.0), (1.2, 0.0)]);
                left = left.lerp(v(0.06, 0.74, 0.27), mouth);
                hold = hold.lerp(v(-0.34, 0.36, 0.34 + 0.16 * jab), point);
                to = to.lerp(v(0.05, 0.02, 1.0), point);
                slide = -0.35 * point + 0.30 * jab;
                look = (-12.0 - 6.0 * mouth, look.1 * (1.0 - mouth));
                b.x -= 9.0 * mouth * (1.0 - jab);
                b.y = 8.0 * point;
            }
            Some(Act::GoadThrust) => {
                let level = tr(n.u, &[(0.0, 0.0), (0.45, 1.0), (1.35, 1.0), (2.0, 0.0)]);
                let back = tr(n.u, &[(0.1, 0.0), (0.78, 1.0), (0.93, 1.05), (1.0, 0.0)]);
                let out = tr(n.u, &[(0.93, 0.0), (1.0, 1.0), (1.22, 1.0), (1.75, 0.0)]);
                to = to.lerp(v(0.05, -0.10, 1.0), level);
                hold = hold
                    .lerp(v(-0.34, 0.24, -0.06), back.clamp(0.0, 1.0))
                    .lerp(v(-0.16, 0.26, 0.62), out);
                left = left.lerp(v(0.02, 0.18, 0.52 - 0.30 * back + 0.16 * out), level);
                slide = -0.55 * back + 0.62 * out;
                b.x += -8.0 * back + 16.0 * out;
                b.y = -30.0 * back + 16.0 * out;
                fwd = -0.16 * back + 0.34 * out;
                look = (-14.0 + 8.0 * out, 20.0 * back);
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 15.0 * k;
                look.0 -= 12.0 * k;
            }
            Some(Act::Collapse) => b.x += 30.0 * n.u.min(1.0),
            _ => {}
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        // the straw over his shoulders comes after
        let late = -4.0 * g * ((ph - 0.14) * TAU).sin();
        let lag = e(-0.35 * b.x + 3.0, -0.22 * b.y, late);
        self.at[1] = Some(root * at(v(0.0, 0.0, 0.0), lag));
        self.at[2] = Some(root * at(v(0.0, 0.62, 0.02), e(look.0 - b.x * 0.7, look.1, -b.z)));
        // when he points or thrusts, it is the goad that keeps the line, however he turns in the hips
        let to = if matches!(n.act, Some(Act::Whistle | Act::GoadThrust)) {
            root.basis.transposed() * to
        } else {
            to
        };
        let to = to.normalized_or_zero();
        let goad = root * along(hold + to * slide, to, v(0.0, 0.0, 1.0));
        self.at[3] = Some(goad);
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (f, h) = tread(ph + 0.5 * i as f32, 0.62, self.stride(n.speed), 0.13);
            let wide = if n.act == Some(Act::GoadThrust) {
                0.26 * s
            } else {
                0.0
            };
            let hip = v(s * 0.11, y - 0.02, fwd * 0.4);
            let foot = v(s * 0.13, h * g, wide) + n.dir * (f * g);
            self.at[4 + i] = Some(along(hip, foot - hip, v(s * 0.2, 0.0, 1.0)));
            let hand = root * if i == 0 { left } else { hold };
            let (a, k) = limb(
                root * v(s * 0.23, 0.50, -0.02),
                hand,
                (0.35, 0.36),
                root.basis * v(s * 0.8, -0.6, -0.4),
            );
            self.at[6 + i * 2] = Some(a);
            self.at[7 + i * 2] = Some(k);
        }
        self.hips = v(0.0, y - 0.1, fwd);
        self.chest = root * v(0.0, 0.35, 0.0);
        self.head = root * v(0.0, 0.80, 0.05);
        self.hand = goad * v(0.0, -2.4, 0.0);
        self.shocked(n, 0.0, 0.5);
    }

    // --- Straw cattle: stand and chew; when they are startled one sees it a good while before they run ---------------------------------------------
    pub(super) fn strawbeast(&mut self, n: &Now, ours: bool) {
        let g = n.gait;
        let started = n.act == Some(Act::Startle);
        let run = if started && n.u >= 1.0 {
            1.0
        } else {
            sm((n.speed - 2.6) / 1.6)
        };
        let ph = self.dist;
        let breath = 0.010 * (n.t * 1.2 + self.seed * 5.0).sin() * (1.0 - g);
        // it chews: three slow rounds, then it thinks about it
        let chew = (n.t * 5.0 + self.seed * 9.0).sin()
            * f32::from((n.t * 0.31 + self.seed).fract() < 0.62)
            * (1.0 - g);
        let graze = sm(self.whim(n.t, 15.0, 6.0, 0.0)) * (1.0 - g);
        let look = 24.0 * self.whim(n.t, 9.0, 3.2, 1.0) * (1.0 - g);
        let mut neck = v(
            16.0 + 40.0 * graze + 5.0 * g * (ph * TAU * 2.0).sin() + 1.5 * chew,
            look * if self.seed > 0.5 { 1.0 } else { -1.0 },
            2.5 * chew,
        );
        let mut pitch = 1.2 * g * (ph * TAU * 2.0).sin() + run * 9.0 * (ph * TAU).sin();
        let mut y = breath
            + 0.02 * g * (ph * TAU * 2.0).cos().abs()
            + run * 0.16 * (ph * TAU + 1.0).sin().max(0.0);
        let mut back = 0.0;
        let mut roll = 2.4 * g * (ph * TAU).sin() * (1.0 - run);
        let mut brace = 0.0;
        if started && n.u < 1.0 {
            // head up, all four feet apart, it shivers so that straws fall out
            let k = tr(n.u, &[(0.0, 0.0), (0.22, 1.0), (1.0, 1.0)]);
            let sink = tr(n.u, &[(0.45, 0.0), (0.95, 1.0)]);
            neck = v(-34.0 * k + 26.0 * sink, 0.0, 5.0 * k * (n.t * 60.0).sin());
            pitch = -5.0 * k + 8.0 * sink;
            y -= 0.12 * sink;
            back = -0.20 * sink;
            roll = 2.2 * k * (n.t * 52.0).sin();
            brace = k;
        } else if run > 0.0 {
            neck.x = neck.x * (1.0 - run) + run * (20.0 + 14.0 * (ph * TAU + 0.6).sin());
            neck.y *= 1.0 - run;
        }
        if matches!(n.act, Some(Act::Hit | Act::Stagger)) {
            let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
            neck.x -= 30.0 * k;
            roll += 7.0 * k;
        }
        let b = e(pitch, 0.0, roll);
        let mid = v(0.0, 0.9, 0.0);
        let body = at(mid - b * mid + v(0.0, y, back), b);
        self.at[0] = Some(body);
        let head = body * at(v(0.0, 1.16, 0.96), e(neck.x - pitch, neck.y, neck.z - roll));
        self.at[1] = Some(head);
        let swish = 26.0 * self.whim(n.t, 4.1, 0.9, 0.4) * (n.t * 11.0).sin();
        let lift = -62.0 * run - 40.0 * brace;
        self.at[2] = Some(body * at(v(0.0, 1.16, -0.86), e(lift, 0.0, swish)));
        // four beats when it walks, two bounds when it runs
        let hips = [(0.23, 0.56), (-0.23, 0.56), (0.24, -0.60), (-0.24, -0.60)];
        for (i, (x, z)) in hips.into_iter().enumerate() {
            let walk = [0.25, 0.75, 0.0, 0.5][i];
            let bound = [0.0, 0.10, 0.52, 0.62][i];
            let (f, h) = if run > 0.5 {
                tread(ph + bound, 0.34, 2.9, 0.30)
            } else {
                tread(ph + walk, 0.64, 1.35, 0.13)
            };
            let hip = body * v(x, 0.84, z);
            let apart = v(x.signum() * 0.10, 0.0, z.signum() * 0.10) * brace;
            let foot = v(x, h * g.max(run), z + back * 0.2) + n.dir * (f * g.max(run)) + apart;
            let d = foot - hip;
            // (one stiff piece: it lifts what it cannot bend)
            let long = d.length().clamp(0.70, 0.98) / 0.84;
            let mut leg = along(hip, d, v(0.0, 0.0, 1.0));
            leg.basis = leg.basis * Basis::from_scale(v(1.0, long, 1.0));
            self.at[3 + i] = Some(leg);
        }
        if ours {
            self.at[7] = Some(head);
        }
        self.hips = body * v(0.0, 0.9, -0.5);
        self.chest = body * v(0.0, 0.95, 0.4);
        self.head = head * v(0.0, 0.05, 0.45);
        self.hand = self.head;
        self.shocked(n, 0.0, 0.25);
    }

    // --- a scarecrow: moves as much as the wind wants, or a little more, so that one is not sure ---------------------------------------------------
    pub(super) fn waits(&mut self, n: &Now) {
        let wind = 1.6 * (n.t * 0.9 + self.seed * 9.0).sin() + 0.7 * (n.t * 2.3).sin();
        let nod = 5.0 * self.whim(n.t, 9.0, 1.4, 0.0) * f32::from(u8::from(n.posed));
        let root = at(v(0.0, 0.0, 0.0), e(nod, 3.0 * wind, wind));
        self.at[0] = Some(root);
        self.at[1] = n
            .posed
            .then(|| root * at(v(0.03, 1.87, 0.03), e(-10.0, 24.0, -7.0)));
        self.hips = root * v(0.0, 0.9, 0.0);
        self.chest = root * v(0.0, 1.2, 0.0);
        self.head = root * v(0.0, 1.7, 0.1);
        self.hand = self.chest;
        self.shocked(n, 0.0, 0.4);
    }

    // --- Nine rooks on a wall: each busy with something of its own, until all nine look the other way at once ---------------------------------------
    pub(super) fn nine(&mut self, n: &Now) {
        let away = self.whim(n.t, 11.0, 3.0, 0.0);
        for i in 0..9u8 {
            let k = f32::from(i);
            let t = n.t + k * 1.7;
            // (one after the other, but quickly)
            let turned = 180.0 * sm(away * 2.4 - k * 0.12);
            let own = 26.0 * ((t * 0.7).sin() * 1.6).round() / 1.6 * (1.0 - turned / 180.0);
            let u = (t * 0.31).fract() * 9.0;
            let hop = if u < 1.0 { 0.07 * (u * PI).sin() } else { 0.0 };
            let peck = 34.0 * f32::from(u8::from((t * 0.23).fract() < 0.05));
            let p = v(-1.76 + 0.44 * k, 0.66 + hop, 0.02 * f32::from(i % 2));
            self.at[usize::from(i)] = Some(at(p, e(peck - 36.0, turned + own + 52.0, 0.0)));
        }
        self.at[9] = Some(at(v(0.0, 0.0, 0.0), e(0.0, 0.0, 0.0)));
        self.hips = v(0.0, 0.8, 0.0);
        self.chest = v(0.0, 0.9, 0.0);
        self.head = v(0.0, 1.0, 0.0);
        self.hand = self.chest;
        self.shocked(n, 0.0, 0.2);
    }

    // --- Weathercock: turns on his pin, never smoothly; what he does he does with the wind -----------------------------------------------------------
    pub(super) fn weathercock(&mut self, n: &Now) {
        // in the air from one post to the next
        let fly = sm((n.speed - 0.6) / 1.5);
        // it creaks round by a little, stands, creaks back
        let slow = (n.t * 0.6 + self.seed * 11.0).sin() * 1.6;
        let mut yaw = 13.0 * (slow * 2.0).round() / 2.0 * (1.0 - fly);
        let mut y = POST + 0.75 * fly;
        let mut tilt = 16.0 * fly;
        let mut spread = 0.10 + 0.9 * fly;
        let mut neck = (0.0, 0.0);
        let mut fan = None;
        let flap = fly * 34.0 * (n.t * 21.0).sin();
        match n.act {
            Some(Act::Feathers) => {
                // he stretches, five feathers stand up before him, and they are gone
                let k = tr(n.u, &[(0.0, 0.0), (0.35, 1.0), (1.0, 1.0), (1.5, 0.0)]);
                spread = 0.10 + 0.95 * k;
                yaw *= 1.0 - k;
                y += 0.10 * k;
                tilt = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.8, -22.0),
                        (0.93, -26.0),
                        (1.02, 26.0),
                        (1.6, 0.0),
                    ],
                );
                neck.0 = -0.6 * tilt;
                fan = (n.u > 0.18 && n.u < 1.0).then(|| sm((n.u - 0.18) / 0.5));
            }
            Some(Act::Crow) => {
                let k = tr(
                    n.u,
                    &[(0.0, 0.0), (0.5, 0.35), (0.9, 1.0), (1.35, 1.0), (1.8, 0.0)],
                );
                let up = tr(n.u, &[(0.0, 0.0), (0.45, -0.10), (0.95, 0.22), (1.7, 0.0)]);
                neck.0 = -58.0 * k + 26.0 * tr(n.u, &[(0.0, 0.0), (0.45, 1.0), (0.8, 0.0)]);
                neck.1 = 4.0 * k * (n.t * 48.0).sin();
                spread = 0.10 + 0.75 * k;
                tilt = -18.0 * k;
                y += up;
                // and the wind goes round
                yaw = yaw * (1.0 - k) + 450.0 * sm((n.u - 1.0) / 0.9);
                if n.u > 1.9 {
                    yaw = 0.0;
                }
            }
            Some(Act::Hit | Act::Stagger) => {
                yaw += 720.0 * sm(n.u);
                spread = 0.6 * (1.0 - n.u.min(1.0)) + 0.1;
            }
            _ => {}
        }
        let root = at(v(0.0, y, 0.0), e(0.0, yaw, 0.0)) * at(V3::ZERO, e(tilt, 0.0, 0.0));
        self.at[0] = Some(root);
        self.at[1] = Some(root * at(v(0.0, 1.10, 0.30), e(neck.0, neck.1, 0.0)));
        self.at[2] = Some(root * at(v(0.0, 0.92, -0.26), e(-10.0 * spread, 0.0, 0.0)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            // folded they lie along the body, open they stand out
            let fold = 78.0 * (1.0 - spread);
            let b = e(0.0, s * fold, s * (14.0 * spread + flap));
            let b = if s > 0.0 { b } else { b * e(0.0, 180.0, 0.0) };
            self.at[3 + i] = Some(root * at(v(s * 0.11, 1.02, 0.08), b));
        }
        for i in 0..5 {
            let a = (i as f32 - 2.0) * 24.0;
            self.at[5 + i] = fan.map(|k| {
                let d = e(0.0, a, 0.0) * v(0.0, 0.0, 1.0);
                let p = v(0.0, 1.05, 0.10) + d * (0.35 + 0.45 * k);
                root * at(
                    p,
                    e(-14.0 * (1.0 - k), a, 0.0) * Basis::from_scale(V3::splat(0.5 + 0.5 * k)),
                )
            });
        }
        self.hips = root * v(0.0, 0.6, 0.0);
        self.chest = root * v(0.0, 0.95, 0.0);
        self.head = root * v(0.0, 1.40, 0.36);
        self.hand = root * v(0.0, 1.05, 0.8);
        self.shocked(n, POST, 0.8);
    }
}
