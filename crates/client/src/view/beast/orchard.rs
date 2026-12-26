//! The orchards and the brook: windfalls that roll after one, and the Topers (meshes: `tools/artgen/orchardfolk.py`).

use super::*;

/// How high the middle of a windfall is above the floor.
const HALF: f32 = 0.33;

impl Beast {
    pub(super) fn orchard_parts(kind: Kind) -> Option<Vec<&'static str>> {
        Some(match kind {
            Kind::Windfall => vec!["wf_apple", "wf_core"],
            Kind::Toper => vec![
                "tp_body", "tp_head", "tp_jug", "tp_leg", "tp_leg", "tp_arm_u", "tp_arm_l",
                "tp_arm_u", "tp_arm_l",
            ],
            Kind::ToperHome => vec![
                "tp_body_h",
                "tp_head_h",
                "tp_jug",
                "tp_leg",
                "tp_leg",
                "tp_arm_u",
                "tp_arm_l",
                "tp_arm_u",
                "tp_arm_l",
            ],
            _ => return None,
        })
    }

    // --- Windfall: rolls, and never quite round: it is soft on one side. When it stands, the wormhole looks at one ----------------------------------
    pub(super) fn windfall(&mut self, n: &Now) {
        let ph = self.dist.rem_euclid(1.0);
        // comes to rest with its face up front
        let roll = 360.0 * if ph > 0.5 { ph - 1.0 } else { ph };
        let g = n.gait;
        let lump = 0.045 * g * (ph * TAU * 2.0).sin().abs();
        let idle = (1.0 - g) * 5.0 * (n.t * 1.3 + self.seed * 9.0).sin();
        let mut y = HALF - 0.02 + lump;
        let mut fwd = 0.0;
        let mut pitch = roll * g + idle - 8.0 * (1.0 - g);
        let mut wide = 1.0;
        let mut tall = 1.0;
        let mut whole = true;
        match n.act {
            Some(Act::Bump) => {
                // it draws itself together, rolls back a little, and comes
                let k = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (1.0, 0.0)]);
                let out = tr(n.u, &[(0.75, 0.0), (1.0, 1.0), (1.8, 0.0)]);
                (tall, wide) = (1.0 - 0.18 * k, 1.0 + 0.12 * k);
                y -= 0.05 * k;
                fwd = -0.16 * k + 0.42 * out;
                pitch = -34.0 * k + 60.0 * out;
            }
            Some(Act::Burst) => {
                let k = n.u.min(1.0);
                wide = 1.0 + 0.45 * k * k;
                tall = 1.0 + 0.20 * k;
                y += 0.02 * (n.t * 90.0).sin();
                whole = n.u < 1.0;
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                (tall, wide) = (1.0 - 0.22 * k, 1.0 + 0.16 * k);
            }
            _ => {}
        }
        let b = e(pitch, 0.0, 6.0 * (ph * TAU).sin() * g);
        let squash = Basis::from_scale(v(wide, tall, wide));
        let x = X::new(squash * b, v(0.0, y * tall, fwd));
        self.at[0] = whole.then_some(x);
        // what is left of it
        self.at[1] = (!whole).then(|| at(v(0.0, 0.16, 0.0), e(74.0, 20.0, 0.0)));
        self.hips = v(0.0, y, fwd);
        self.chest = self.hips;
        self.head = x * v(0.05, 0.04, 0.36);
        self.hand = self.head;
        self.shocked(n, HALF, 0.5);
    }

    // --- Toper: his feet go where his weight goes, a little late; the jug goes last of all ---------------------------------------------------------
    pub(super) fn toper(&mut self, n: &Now, home: bool) {
        let g = n.gait;
        let ph = self.dist;
        let t = n.t + self.seed * 7.0;
        // he is always about to fall, to one side or the other
        let reel = (t * 1.15).sin() * 0.7 + (t * 0.63 + 1.0).sin() * 0.5;
        let nod = (t * 0.87 + 2.0).sin();
        let much = if home { 0.7 } else { 1.0 };
        let mut b = v(
            3.0 + 5.0 * nod * much + 4.0 * g,
            7.0 * reel,
            9.0 * reel * much,
        );
        let mut slide = v(-0.10 * reel * much, 0.0, 0.05 * nod);
        let mut y = 0.72 + 0.03 * g * (ph * TAU * 2.0).cos().abs();
        // the arm with the jug, the arm he balances with
        let mut jug = v(-0.62, 0.22 + 0.08 * reel, 0.18 + 0.10 * nod);
        let mut free = v(0.66, 0.42 - 0.16 * reel, 0.06 + 0.12 * nod);
        let mut head = v(-6.0 - 6.0 * nod, 10.0 * reel, -8.0 * reel);
        let mut lift = 0.0;
        let mut lies = 0.0;
        // now and then he drinks
        let sip = sm(self.whim(n.t, 11.0, 2.6, 0.0)) * (1.0 - g) * f32::from(n.act.is_none());
        if sip > 0.0 {
            jug = jug.lerp(v(-0.12, 0.92, 0.42), sip);
            head.x -= 26.0 * sip;
            lift = 1.5 * sip;
        }
        match n.act {
            Some(Act::JugSwipe) => {
                // far round behind him, all his weight on the wrong leg, and then everything at once
                let back = tr(n.u, &[(0.0, 0.0), (0.72, 1.0), (0.93, 1.06), (1.0, 0.0)]);
                let out = tr(n.u, &[(0.93, 0.0), (1.05, 1.0), (1.25, 1.0), (1.85, 0.0)]);
                b.y = b.y * (1.0 - back) - 74.0 * back + 78.0 * out;
                b.z += -12.0 * back + 14.0 * out;
                b.x += -8.0 * back + 14.0 * out;
                jug = jug
                    .lerp(v(-0.66, 0.66, -0.20), back.min(1.0))
                    .lerp(v(-0.34, 0.34, 0.70), out);
                free = free.lerp(v(0.52, 0.50, 0.50), back.min(1.0));
                slide.z += -0.10 * back + 0.22 * out;
                lift = 0.9 * back.min(1.0).max(out);
            }
            Some(Act::Totter) => {
                // goes up on his toes, stands there far too long, arms like wings
                let up = tr(n.u, &[(0.0, 0.0), (0.55, 1.0), (0.84, 1.0), (1.0, 0.4)]);
                let down = tr(n.u, &[(0.82, 0.0), (1.0, 1.0), (2.4, 1.0), (3.0, 0.0)]);
                let wave = (n.t * 17.0).sin() * up * (1.0 - down);
                b = b * (1.0 - up.max(down))
                    + v(-13.0 * up * (1.0 - down) + 86.0 * down, 0.0, 5.0 * wave);
                y += 0.10 * up * (1.0 - down) - 0.36 * down;
                slide = slide * (1.0 - down) + v(0.0, 0.0, -0.10 * up + 0.72 * down);
                jug = jug.lerp(v(-0.70, 0.80 + 0.22 * wave, 0.10), up);
                free = free.lerp(v(0.70, 0.80 - 0.22 * wave, 0.10), up);
                head.x = head.x * (1.0 - down) - 40.0 * down;
                lies = down;
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 16.0 * k;
                b.z += 10.0 * k;
                free.y += 0.3 * k;
            }
            _ => {}
        }
        let root = at(v(slide.x, y, slide.z), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        self.at[1] = Some(root * at(v(0.0, 0.82, 0.06), e(head.x - 0.4 * b.x, head.y, head.z)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (f, h) = tread(ph + 0.5 * i as f32, 0.60, self.stride(n.speed), 0.12);
            let hip = root * v(s * 0.20, 0.0, 0.0);
            // the foot is set where he would otherwise fall
            let step = v(-0.16 * reel * (1.0 - g), 0.0, 0.10 * nod * s * (1.0 - g));
            let foot =
                v(s * 0.24, 0.06 + h * g + 0.14 * lies, -0.55 * lies) + step + n.dir * (f * g);
            let toe = v(s * 0.35, 0.0, 1.0);
            let d = foot - hip;
            let mut leg = along(hip, d, toe);
            let long = (d.length() / 0.64).clamp(0.75, 1.15);
            leg.basis = leg.basis * Basis::from_scale(v(1.0, long, 1.0));
            self.at[3 + i] = Some(leg);
            let hand = root * if i == 0 { free } else { jug };
            let bend = root.basis * v(s * 0.9, -0.5, -0.3);
            let (a, k) = limb(root * v(s * 0.44, 0.62, 0.04), hand, (0.32, 0.36), bend);
            self.at[5 + i * 2] = Some(a);
            self.at[6 + i * 2] = Some(k);
            if i == 1 {
                // it hangs down, swings after him, and only stands out when he throws it about
                let hang = e(10.0 * nod, 0.0, -14.0 * reel);
                let out = root.basis
                    * e(
                        -78.0 * lift.min(1.0) - 30.0 * (lift - 1.0).max(0.0),
                        0.0,
                        0.0,
                    );
                let q = lift.min(1.0);
                let mix = Basis::from_cols(
                    hang.col_a().lerp(out.col_a(), q),
                    hang.col_b().lerp(out.col_b(), q),
                    hang.col_c().lerp(out.col_c(), q),
                )
                .orthonormalized();
                self.at[2] = Some(X::new(mix, hand));
            }
        }
        self.hips = root * v(0.0, 0.1, 0.0);
        self.chest = root * v(0.0, 0.45, 0.1);
        self.head = root * v(0.0, 1.05, 0.16);
        self.hand = self.at[2].map_or(self.chest, |j| j * v(0.0, -0.4, 0.16));
        self.shocked(n, 0.0, 0.4);
    }
}
