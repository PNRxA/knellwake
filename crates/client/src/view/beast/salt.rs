//! The folk of Saltmere (meshes: `tools/artgen/saltfolk.py`). How deep somebody stands decides much here: see `Now::wet`.

use super::*;

/// Links of the Tidewife's chain.
pub(super) const CHAIN: usize = 11;
/// Waist of the Tidewife above the floor.
const WAIST: f32 = 2.5;

/// A part that is modelled along -z, laid along `d` with its back up.
fn lie(p: V3, d: V3) -> X {
    let z = -d.normalized_or_zero();
    let x = V3::UP.cross(z);
    let x = if x.length() < 1e-3 {
        V3::RIGHT
    } else {
        x.normalized()
    };
    X::new(Basis::from_cols(x, z.cross(x), z), p)
}

impl Beast {
    pub(super) fn salt_parts(kind: Kind) -> Option<Vec<&'static str>> {
        Some(match kind {
            Kind::Cockler => vec![
                "ck_body", "ck_head", "ck_arm", "ck_rake", "ck_leg", "ck_leg", "ck_mound",
            ],
            Kind::Creelman => vec![
                "cm_body", "cm_head", "cm_traps", "cm_gaff", "cm_leg", "cm_leg", "cm_arm_u",
                "cm_arm_l", "cm_arm_u", "cm_arm_l",
            ],
            Kind::Creel => vec!["cr_base", "cr_jaw", "cr_jaw"],
            Kind::Netmender => vec![
                "nm_body",
                "nm_head",
                "nm_arm_u",
                "nm_arm_l",
                "nm_arm_u",
                "nm_arm_l",
                "nm_needle",
            ],
            Kind::GreyAngler => vec![
                "ga_body", "ga_neck", "ga_neck", "ga_neck", "ga_head", "ga_wing", "ga_wing",
                "ga_leg_u", "ga_leg_l", "ga_leg_u", "ga_leg_l",
            ],
            Kind::Strandling => vec![
                "sl_chest", "sl_head", "sl_seg", "sl_seg", "sl_seg", "sl_tail", "sl_arm_u",
                "sl_arm_l", "sl_arm_u", "sl_arm_l",
            ],
            Kind::Tidewife => {
                let mut p = vec![
                    "tw_skirt",
                    "tw_torso",
                    "tw_copper",
                    "tw_arm_u",
                    "tw_arm_l",
                    "tw_arm_u",
                    "tw_arm_l",
                    "sea_anchor",
                ];
                p.extend(["sea_link"; CHAIN]);
                p
            }
            _ => return None,
        })
    }

    // --- bent double under a basket: short quick steps, everything rattles; in the sand only a ripple ---------------------------------------
    pub(super) fn cockler(&mut self, n: &Now) {
        let up = match n.act {
            // out of the sand with a jerk, shells flying
            Some(Act::Emerge) => tr(
                n.u,
                &[
                    (0.0, 0.0),
                    (0.35, 0.15),
                    (0.6, 1.12),
                    (0.85, 0.96),
                    (1.0, 1.0),
                ],
            ),
            _ if n.posed => 0.0,
            _ => 1.0,
        };
        let wave = (n.t * 9.0 + self.seed * 7.0).sin();
        self.at[6] = (up < 0.6).then(|| {
            let s = 1.0 + 0.10 * wave;
            at(
                v(0.0, 0.0, 0.05 * wave),
                Basis::from_scale(v(s, 1.0 - 0.25 * wave, 2.0 - s)),
            )
        });
        if up <= 0.01 {
            for a in self.at.iter_mut().take(6) {
                *a = None;
            }
            for p in [
                &mut self.hips,
                &mut self.chest,
                &mut self.head,
                &mut self.hand,
            ] {
                *p = v(0.0, 0.1, 0.0);
            }
            return;
        }
        let g = n.gait;
        let ph = self.dist;
        let bob = (ph * TAU * 2.0).cos();
        let y = 0.52 * up - 0.75 * (1.0 - up) + g * 0.03 * bob;
        let mut b = v(
            4.0 + 3.0 * g * bob,
            0.0,
            g * 7.0 * (ph * TAU).sin() + (1.0 - g) * 2.0 * (n.t * 1.8 + self.seed).sin(),
        );
        let mut fwd = 0.0;
        let mut spin = 0.0;
        let mut nod = (
            10.0,
            26.0 * (n.t * 1.1 + self.seed * 8.0).sin().powi(3) * (1.0 - g),
        );
        // the rake: how far up, how far across
        let mut rake = v(-0.10, -0.62 + 0.06 * bob * g, 0.42);
        let mut hand = v(0.12, -0.5, 0.40 + 0.12 * g * (ph * TAU).sin());
        match n.act {
            Some(Act::Rake) => {
                let up_ = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (0.92, 1.0), (1.02, 0.0)]);
                let across = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.8, -1.0),
                        (0.95, -1.0),
                        (1.08, 1.0),
                        (1.35, 0.8),
                        (1.7, 0.0),
                    ],
                );
                rake =
                    rake.lerp(v(0.0, 0.55, -0.10), up_) + v(0.75 * across, 0.0, 0.20 * (1.0 - up_));
                b.x = tr(n.u, &[(0.0, 4.0), (0.8, -20.0), (1.03, 26.0), (1.5, 4.0)]);
                b.y = 26.0 * across;
                fwd = tr(n.u, &[(0.0, 0.0), (0.9, -0.08), (1.03, 0.20), (1.6, 0.0)]);
            }
            Some(Act::Shells) => {
                // winds up, whirls the basket round
                spin = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.85, -55.0),
                        (0.95, -50.0),
                        (1.35, 385.0),
                        (1.6, 360.0),
                    ],
                );
                b.x = tr(n.u, &[(0.0, 4.0), (0.8, 22.0), (1.0, -8.0), (1.5, 4.0)]);
                hand = v(0.6, -0.1, 0.1);
                rake = v(-0.7, 0.0, 0.1);
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 24.0 * k;
                nod.0 -= 20.0 * k;
            }
            _ => {}
        }
        let root = at(
            v(0.0, y, fwd),
            e(b.x, b.y + spin, b.z + 14.0 * (1.0 - up) * wave),
        );
        self.at[0] = Some(root);
        self.at[1] = Some(root * at(v(0.0, 0.30, 0.40), e(nod.0 - b.x * 0.6, nod.1, 0.0)));
        self.at[2] = Some(root * along(v(0.19, 0.27, 0.26), hand, v(0.0, 0.2, 1.0)));
        self.at[3] = Some(root * along(v(-0.19, 0.27, 0.26), rake, v(0.0, 0.3, 1.0)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (f, h) = tread(ph + 0.5 * i as f32, 0.55, self.stride(n.speed), 0.12);
            let hip = root * v(s * 0.11, 0.0, -0.06);
            let foot = v(s * 0.15, 0.05 + h * g - 0.8 * (1.0 - up), -0.02) + n.dir * (f * g);
            self.at[4 + i] = Some(along(hip, foot - hip, v(0.0, 0.0, 1.0)));
        }
        self.hips = v(0.0, y, fwd);
        self.chest = root * v(0.0, 0.3, 0.1);
        self.head = root * v(0.0, 0.75, 0.0);
        self.hand = root * (v(-0.19, 0.27, 0.26) + rake.normalized_or_zero() * 0.75);
        self.shocked(n, 0.0, 0.6);
    }

    // --- a wall of traps on two boots; backs away, the load sways after ------------------------------------------------------------------------
    pub(super) fn creelman(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let sway = (ph * TAU).sin();
        let y =
            0.86 + g * 0.03 * (ph * TAU * 2.0).cos().abs() + (1.0 - g) * 0.008 * (n.t * 1.6).sin();
        let mut b = v(9.0 + 3.0 * g, 0.0, g * 5.0 * sway);
        let mut fwd = 0.0;
        let mut look = (
            -6.0,
            24.0 * (n.t * 0.8 + self.seed * 7.0).sin().powi(3) * (1.0 - g),
        );
        // right hand on the gaff, left hand on the strap
        let mut hold = v(-0.46, 0.18, 0.26);
        let mut to = v(0.10, -0.98, 0.16);
        let mut slide = -0.25;
        let mut long = 1.0;
        let mut left = v(0.26, 0.30, 0.30);
        match n.act {
            Some(Act::SetCreel) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.75, 1.0), (1.05, 1.0), (1.5, 0.0)]);
                b.x += 44.0 * k;
                left = left.lerp(v(0.20, -0.22, 0.72), k);
                fwd = -0.10 * k;
                look.1 = 0.0;
            }
            Some(Act::Gaff) => {
                let back = tr(n.u, &[(0.0, 0.0), (0.75, 1.0), (0.92, 1.0), (1.0, 0.0)]);
                let out = tr(n.u, &[(0.92, 0.0), (1.0, 1.0), (1.2, 1.0), (1.7, 0.0)]);
                let level = tr(n.u, &[(0.0, 0.0), (0.6, 1.0), (1.25, 1.0), (1.8, 0.0)]);
                to = to.lerp(v(0.12, -0.18, 1.0), level);
                hold = hold
                    .lerp(v(-0.30, 0.26, 0.05), back)
                    .lerp(v(-0.16, 0.24, 0.62), out);
                left = left.lerp(v(-0.05, 0.12, 0.55 - 0.25 * back), level);
                slide = -0.25 - 0.5 * back + 1.15 * out;
                long = 1.0 + 0.45 * out;
                b.x += -10.0 * back + 20.0 * out;
                b.y = -26.0 * back + 14.0 * out;
                fwd = -0.12 * back + 0.35 * out;
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 16.0 * k;
                b.z += 9.0 * k;
                look.0 -= 14.0 * k;
            }
            _ => {}
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        self.at[1] = Some(root * at(v(0.0, 0.62, 0.10), e(look.0 - b.x * 0.6, look.1, -b.z)));
        // the stack leans the other way and a little late
        let lag = -7.0 * g * ((ph - 0.12) * TAU).sin() - 0.12 * b.y;
        self.at[2] = Some(root * at(v(0.0, 0.42, -0.10), e(-6.0 - b.x * 0.25, 0.0, lag)));
        let to = to.normalized_or_zero();
        let mut gaff = along(hold + to * slide, to, v(0.0, 0.0, 1.0));
        gaff.basis = gaff.basis * Basis::from_scale(v(1.0, long, 1.0));
        let gaff = root * gaff;
        self.at[3] = Some(gaff);
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (f, h) = tread(ph + 0.5 * i as f32, 0.6, self.stride(n.speed), 0.14);
            let hip = v(s * 0.15, y - 0.02, fwd * 0.3);
            let foot = v(s * 0.19, h * g, 0.0) + n.dir * (f * g);
            self.at[4 + i] = Some(along(hip, foot - hip, v(s * 0.25, 0.0, 1.0)));
            let hand = root * if i == 0 { left } else { hold };
            let (a, k) = limb(
                root * v(s * 0.36, 0.42, 0.02),
                hand,
                (0.34, 0.40),
                root.basis * v(s * 0.9, -0.5, -0.3),
            );
            self.at[6 + i * 2] = Some(a);
            self.at[7 + i * 2] = Some(k);
        }
        self.hips = v(0.0, y - 0.2, fwd);
        self.chest = root * v(0.0, 0.35, 0.0);
        self.head = root * v(0.0, 1.1, 0.0);
        self.hand = gaff * v(0.0, -1.8, 0.0);
        self.shocked(n, 0.0, 0.35);
    }

    // --- waits with its mouth open -------------------------------------------------------------------------------------------------------------
    pub(super) fn creel(&mut self, n: &Now) {
        let breath = 3.0 * (n.t * 1.7 + self.seed * 9.0).sin();
        let (mut open, mut shake) = (58.0 + breath, 0.0);
        if n.act == Some(Act::Snap) {
            open = tr(
                n.u,
                &[
                    (0.0, 58.0),
                    (0.6, 82.0),
                    (0.93, 88.0),
                    (1.0, -8.0),
                    (1.08, 6.0),
                    (1.2, 0.0),
                ],
            );
            shake = if n.u < 1.0 {
                5.0 * n.u * (n.t * 45.0).sin()
            } else {
                0.0
            };
        }
        let root = at(v(0.0, 0.0, 0.0), e(shake, self.seed * 360.0, shake * 0.6));
        self.at[0] = Some(root);
        for (i, turned) in [0.0f32, 180.0].into_iter().enumerate() {
            let hinge = e(0.0, turned, 0.0) * v(0.0, 0.27, -0.34);
            self.at[1 + i] = Some(root * at(hinge, e(0.0, turned, 0.0) * e(-open, 0.0, 0.0)));
        }
        for (p, y) in [
            (&mut self.hips, 0.1),
            (&mut self.chest, 0.2),
            (&mut self.head, 0.4),
            (&mut self.hand, 0.3),
        ] {
            *p = v(0.0, y, 0.0);
        }
        self.shocked(n, 0.0, 0.4);
    }

    // --- a mast in a wet dress; one arm always belongs to the net -------------------------------------------------------------------------------
    pub(super) fn netmender(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let y =
            1.0 + 0.012 * (n.t * 1.3 + self.seed * 4.0).sin() + g * 0.025 * (ph * TAU * 2.0).cos();
        let mut b = v(
            5.0 + 5.0 * g,
            0.0,
            3.0 * g * (ph * TAU).sin() + 1.5 * (n.t * 0.9 + self.seed).sin(),
        );
        let alone = n.pull.is_none();
        let to = n.pull.unwrap_or(v(1.0, 0.0, 0.0));
        // the hand that holds: towards her sister, leaning away from the weight
        let left = to.x >= 0.0;
        let s = if left { 1.0 } else { -1.0 };
        let mut net = v(0.0, 0.42, 0.0) + v(to.x, 0.0, to.z).normalized_or_zero() * 0.74;
        if alone {
            // she stands there and turns the rest of it in her hands
            net = v(0.10 * s, 0.12 + 0.04 * (n.t * 5.0).sin(), 0.34);
            b.x += 9.0;
        } else {
            b.z += s * 7.0;
        }
        let mut other = v(-s * 0.24, -0.02, 0.30);
        let mut nod = (
            4.0 + if alone { 18.0 } else { 0.0 },
            if alone {
                0.0
            } else {
                s * 22.0 * (n.t * 0.7).sin().max(0.0)
            },
        );
        if n.act == Some(Act::Needle) {
            let back = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (0.92, 1.0), (1.0, 0.0)]);
            let out = tr(n.u, &[(0.92, 0.0), (1.0, 1.0), (1.25, 1.0), (1.7, 0.0)]);
            other = other
                .lerp(v(-s * 0.34, 0.62, -0.20), back)
                .lerp(v(-s * 0.04, 0.34, 0.86), out);
            b.x += -12.0 * back + 24.0 * out;
            b.y = s * (22.0 * back - 26.0 * out);
            nod.1 = 0.0;
        }
        if matches!(n.act, Some(Act::Hit | Act::Stagger)) {
            let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
            b.x -= 18.0 * k;
            nod.0 -= 22.0 * k;
        }
        let root = at(v(0.0, y, 0.0), e(b.x * 0.5, b.y, b.z));
        self.at[0] = Some(root);
        self.at[1] = Some(
            root * at(
                v(0.0, 0.68, 0.03 + b.x * 0.002),
                e(nod.0 + b.x * 0.3, nod.1, -b.z * 1.4),
            ),
        );
        for (i, q) in [1.0f32, -1.0].into_iter().enumerate() {
            let hand = if (q > 0.0) == left { net } else { other };
            let (a, k) = limb(
                root * v(q * 0.15, 0.46, 0.0),
                root * hand,
                (0.40, 0.46),
                root.basis * v(q * 0.5, -0.8, -0.4),
            );
            self.at[2 + i * 2] = Some(a);
            self.at[3 + i * 2] = Some(k);
            if (q > 0.0) != left {
                self.at[6] = Some(k * at(v(0.0, -0.50, 0.02), e(-14.0, 0.0, 0.0)));
            }
        }
        self.hips = v(0.0, y - 0.1, 0.0);
        self.chest = root * v(0.0, 0.35, 0.0);
        self.head = root * v(0.0, 0.85, 0.0);
        self.hand = root * net;
        self.shocked(n, 0.0, 0.4);
    }

    // --- a heron in a stole: nothing moves, then one long step; the neck is a spring -----------------------------------------------------------
    pub(super) fn angler(&mut self, n: &Now) {
        const LEG: (f32, f32) = (0.60, 0.68);
        let g = n.gait;
        let ph = self.dist;
        let still = 1.0 - g;
        let mut y = 1.24 + g * 0.05 * (ph * TAU * 2.0).cos();
        let mut b = v(-14.0 + 5.0 * g, 0.0, 2.5 * g * (ph * TAU).sin());
        let mut fwd = 0.0;
        // angles of the three joints of the neck from straight up, forwards; then the head
        let hush = 2.5 * (n.t * 0.8 + self.seed * 5.0).sin();
        let mut neck = [58.0, -42.0 + hush, 4.0 - hush];
        let mut head = (12.0, 0.0);
        if g > 0.1 {
            // the head stays where it was while the body goes on, then darts after it
            let u = (ph * 2.0).fract();
            neck[1] += 26.0 * g * (sm(u * 3.0) - u);
        } else {
            head.1 = 38.0
                * (n.t * 0.33 + self.seed * 11.0).sin().signum()
                * sm(((n.t * 0.33 + self.seed * 11.0).sin().abs() - 0.55) * 12.0);
        }
        let (mut stretch, mut bill) = (1.0, 1.0);
        let mut wings = 4.0;
        match n.act {
            Some(Act::Stab) => {
                // draws back into an S, everything stops, and then it has already happened
                let back = tr(n.u, &[(0.0, 0.0), (0.5, 1.0), (0.96, 1.08), (1.0, 0.0)]);
                let out = tr(n.u, &[(0.955, 0.0), (1.0, 1.0), (1.16, 1.0), (1.55, 0.0)]);
                neck = [
                    58.0 - 74.0 * back + 40.0 * out,
                    -42.0 + 104.0 * back + 140.0 * out,
                    4.0 + 62.0 * back + 96.0 * out,
                ];
                head = (12.0 + 24.0 * back + 6.0 * out, 0.0);
                stretch = 1.0 + 1.8 * out;
                bill = 1.0 + 0.8 * out;
                fwd = -0.24 * back + 1.7 * out;
                b.x = -14.0 - 10.0 * back + 40.0 * out;
                y += -0.10 * back - 0.30 * out;
                wings = 4.0 + 42.0 * out;
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                wings = 60.0 * k;
                neck[0] -= 30.0 * k;
                b.x -= 16.0 * k;
            }
            _ => {}
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        let mut p = root * v(0.0, 0.10, 0.32);
        for (i, a) in neck.into_iter().enumerate() {
            let a = a * DEG;
            let d = v(0.0, a.cos(), a.sin());
            let mut x = along(p, d, v(0.0, 0.0, 1.0));
            // the pale stripe is on the throat side
            x.basis = x.basis * Basis::from_scale(v(1.0, stretch, 1.0));
            self.at[1 + i] = Some(x);
            p += d * (0.36 * stretch);
        }
        self.at[4] = Some(at(
            p,
            e(head.0, head.1, 0.0) * Basis::from_scale(v(1.0, 1.0, bill)),
        ));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let open = e(0.0, s * wings * 0.4, s * wings);
            self.at[5 + i] = Some(
                root * at(
                    v(s * 0.20, 0.10, 0.16),
                    open * Basis::from_scale(v(s, 1.0, 1.0)),
                ),
            );
            let (f, h) = tread(ph + 0.5 * i as f32, 0.60, self.stride(n.speed), 0.44);
            let mut foot = v(s * 0.10, h * g, 0.0) + n.dir * (f * g);
            if i == 1 {
                // stands on one leg, the other drawn up into the feathers
                let lift = still * if n.act.is_some() { 0.15 } else { 1.0 };
                foot = foot.lerp(v(-0.10, 0.52, 0.16), lift);
            }
            let hip = v(s * 0.10, y - 0.08, fwd * 0.55 - 0.02);
            let (a, c) = limb(
                hip,
                foot + v(0.0, 0.03, fwd * (0.75 - 0.75 * i as f32)),
                LEG,
                v(0.0, 0.1, if i == 1 && g < 0.5 { 1.0 } else { -1.0 }),
            );
            self.at[7 + i * 2] = Some(a);
            self.at[8 + i * 2] = Some(c);
        }
        self.hips = root.origin;
        self.chest = root * v(0.0, 0.0, 0.1);
        self.head = p;
        self.hand = p + v(0.0, 0.0, 0.7 * bill);
        self.shocked(n, 0.0, 0.35);
    }

    // --- a long drowned swimmer: a wave runs through it. On dry ground it lies there and gasps ----------------------------------------------------
    pub(super) fn strandling(&mut self, n: &Now) {
        let dry = 1.0 - sm(n.wet / 0.05);
        let g = n.gait;
        let ph = self.dist * TAU + n.t * 1.6 * (1.0 - dry);
        let gasp = (n.t * 5.0 + self.seed * 9.0).sin();
        // a weak heave now and then
        let heave = dry * sm(((n.t * 2.1 + self.seed * 7.0).sin() - 0.35) * 3.0);
        let mut y = -0.04 * (1.0 - dry) + 0.13 * dry + 0.03 * (n.t * 2.0).sin() * (1.0 - dry);
        let wide = (0.10 + 0.13 * g) * (1.0 - dry) + 0.05 * dry;
        let mut rise = 0.0;
        let mut spin = 0.0;
        let mut fwd = 0.35;
        let mut reach = [0.0f32; 2];
        let mut arm = [0.0f32; 2];
        for (i, a) in arm.iter_mut().enumerate() {
            // arm over arm
            *a = (ph + PI * i as f32) * if dry > 0.5 { 0.0 } else { 1.0 };
        }
        match n.act {
            Some(Act::DragIn) => {
                rise = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (0.92, 1.05), (1.02, 0.0)]);
                let k = tr(
                    n.u,
                    &[(0.6, 0.0), (0.92, 0.3), (1.0, 1.0), (1.15, 1.0), (1.6, 0.0)],
                );
                reach = [k, k];
                fwd = 0.35 - 0.3 * rise + 0.9 * k;
            }
            Some(Act::Thrash) => {
                spin = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.85, -60.0),
                        (0.97, -55.0),
                        (1.4, 400.0),
                        (1.7, 360.0),
                    ],
                );
                rise = tr(n.u, &[(0.0, 0.0), (0.8, 0.6), (1.1, 0.3), (1.6, 0.0)]);
            }
            Some(Act::Hit | Act::Stagger) => {
                rise = 0.5 * tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)])
            }
            _ => {}
        }
        y += rise * 0.42 + heave * 0.20;
        let up = (12.0 * g + 52.0 * rise + 34.0 * heave) * DEG;
        let turned = e(0.0, spin, 0.0);
        let mut p = v(0.0, y, fwd);
        let mut path = vec![p];
        for i in 0..5 {
            let k = i as f32;
            let side = wide * (1.0 + 0.35 * k) * ((ph - k * 1.05).cos());
            // the chest is raised, the rest trails at the surface
            let down = -(up * (1.0 - 0.36 * k).max(0.0)).sin();
            let flop = 0.5 * dry * heave * if i % 2 == 0 { 1.0 } else { -1.0 };
            let d = v(
                (side + flop) * 1.6,
                down + heave * 0.25 * if i % 2 == 0 { -1.0 } else { 1.0 },
                -1.0,
            )
            .normalized();
            p += d * if i == 0 { 0.54 } else { 0.44 };
            p.y = p.y.max(-0.06 * (1.0 - dry) + 0.11 * dry);
            path.push(p);
        }
        for q in &mut path {
            *q = turned * *q;
        }
        let bend = |i: usize| path[i + 1] - path[i];
        self.at[0] = Some(lie(path[0], bend(0)));
        for i in 0..4 {
            self.at[2 + i] = Some(lie(path[1 + i], bend(1 + i)));
        }
        let look = turned
            * e(
                -10.0 + 24.0 * dry - 26.0 * rise + (9.0 * gasp - 30.0 * heave) * dry,
                14.0 * (n.t * 0.9).sin(),
                28.0 * dry,
            );
        let head = path[0] - bend(0).normalized() * 0.07 + v(0.0, 0.03, 0.0);
        self.at[1] = Some(at(head, look));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let root = path[0] + turned * v(s * 0.17, 0.0, -0.12);
            let a = arm[i];
            let swim = v(
                s * (0.36 + 0.14 * a.cos().abs()),
                0.26 * a.sin().max(0.0) - 0.10,
                0.62 * a.cos(),
            );
            let lies = v(s * 0.62, -y + 0.03 + 0.10 * heave, 0.34 + 0.05 * gasp);
            let grab = v(s * 0.16, 0.10 - 0.25 * reach[i], 0.98);
            let hand = swim.lerp(lies, dry).lerp(grab, reach[i].max(rise * 0.4));
            let (u, l) = limb(
                root,
                path[0] + turned * hand,
                (0.46, 0.52),
                turned * v(s * 0.8, 0.8, -0.2),
            );
            self.at[6 + i * 2] = Some(u);
            self.at[7 + i * 2] = Some(l);
        }
        self.hips = path[2];
        self.chest = path[1];
        self.head = head + v(0.0, 0.12, 0.0);
        self.hand = path[0] + turned * v(0.0, 0.0, 1.0);
        self.shocked(n, 0.0, 0.3);
    }

    // --- three men tall --------------------------------------------------------------------------------------------------------------------------
    pub(super) fn tidewife(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let slow = (n.t * 0.9).sin();
        let mut dive = sm((n.wet - 0.30) / 0.25);
        let mut lift = 0.0;
        let mut y = WAIST + g * 0.09 * (ph * TAU * 2.0).cos() + 0.03 * slow;
        let mut b = v(5.0 + 5.0 * g, 0.0, 6.0 * g * (ph * TAU).sin() + 1.5 * slow);
        let mut fwd = 0.0;
        let mut spin = 0.0;
        let mut head = (
            0.0,
            14.0 * (n.t * 0.5).sin() * (1.0 - g),
            7.0 * g * ((ph - 0.12) * TAU).sin(),
        );
        // hands, seen from the waist
        let mut left = v(0.95, 0.10 + 0.05 * slow, 0.50 + 0.25 * g * (ph * TAU).sin());
        let mut right = v(-0.95, 0.25, 0.42);
        // where the anchor's ring is, on the floor plan: distance ahead, angle, height; None: it hangs from her hand
        let mut away: Option<(f32, f32, f32)> = None;
        let mut stranded = 0.0;
        match n.act {
            Some(Act::AnchorSwing) => {
                let a = tr(
                    n.u,
                    &[
                        (0.0, -60.0),
                        (0.8, -108.0),
                        (0.95, -104.0),
                        (1.16, 96.0),
                        (1.5, 112.0),
                        (2.0, -60.0),
                    ],
                );
                let r = tr(
                    n.u,
                    &[(0.0, 1.6), (0.8, 2.6), (1.05, 4.2), (1.5, 3.4), (2.0, 1.6)],
                );
                let h = tr(
                    n.u,
                    &[(0.0, 1.0), (0.8, 2.8), (1.02, 0.9), (1.3, 0.7), (2.0, 1.0)],
                );
                away = Some((r, a, h));
                b.y = a * 0.38;
                b.x = tr(n.u, &[(0.0, 5.0), (0.8, -8.0), (1.05, 24.0), (1.6, 5.0)]);
                let q = e(0.0, a * 0.6, 0.0);
                right = q * v(-0.25, 0.75, 1.25);
                left = q * v(0.45, 0.45, 0.75);
            }
            Some(Act::Cast) => {
                let r = tr(n.u, &[(0.0, 1.2), (0.55, -2.2), (0.86, -2.6), (1.0, 11.5)]);
                let h = tr(
                    n.u,
                    &[
                        (0.0, 1.0),
                        (0.55, 4.6),
                        (0.86, 4.2),
                        (0.95, 3.2),
                        (1.0, 0.15),
                    ],
                );
                away = Some((r, 0.0, h));
                b.x = tr(n.u, &[(0.0, 5.0), (0.8, -22.0), (1.0, 32.0)]);
                right = v(
                    -0.2,
                    tr(n.u, &[(0.0, 0.3), (0.7, 1.9), (0.9, 1.8), (1.0, 0.7)]),
                    tr(n.u, &[(0.0, 0.4), (0.8, -0.8), (1.0, 1.5)]),
                );
                left = v(0.8, 0.9, 0.5);
            }
            Some(Act::Haul) => {
                // the same line, back again: hand over hand
                let r = tr(n.u, &[(0.0, 11.5), (0.88, 11.2), (1.10, 1.8), (1.6, 1.2)]);
                away = Some((r, 0.0, tr(n.u, &[(0.0, 0.15), (1.05, 0.25), (1.5, 1.0)])));
                b.x = tr(n.u, &[(0.0, 32.0), (0.8, 38.0), (1.1, -18.0), (1.8, 5.0)]);
                let k = tr(n.u, &[(0.0, 0.0), (0.88, 0.0), (1.1, 1.0)]);
                right = v(-0.18, 0.55 + 0.1 * k, 1.55 - 1.5 * k);
                left = v(0.18, 0.65, 1.25 - 0.9 * k);
            }
            Some(Act::CallWater) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.6, 1.0), (1.2, 1.0), (1.8, 0.0)]);
                left = left.lerp(v(1.5, 1.9, 0.35), k);
                right = right.lerp(v(-1.5, 1.9, 0.35), k);
                b.x -= 14.0 * k;
                head = (
                    -22.0 * k,
                    20.0 * k * (n.t * 9.0).sin(),
                    14.0 * k * (n.t * 9.0 + 1.0).cos(),
                );
                lift = 0.75 * k;
            }
            Some(Act::Spouts | Act::Breaker | Act::Undertow | Act::Drowned) => {
                // out of the water to the waist, arms high, and down with them
                let k = tr(
                    n.u,
                    &[(0.0, 0.0), (0.7, 1.0), (0.93, 1.0), (1.02, 0.1), (1.5, 0.0)],
                );
                lift = 0.70 * k;
                left = v(0.9, 0.1, 0.5).lerp(v(0.95, 2.0, 0.2), k);
                right = v(-0.9, 0.1, 0.5).lerp(v(-0.95, 2.0, 0.2), k);
                b.x += -12.0 * k + tr(n.u, &[(0.95, 0.0), (1.05, 34.0), (1.6, 0.0)]);
                if n.act == Some(Act::Undertow) {
                    spin = tr(n.u, &[(0.0, 0.0), (0.9, -50.0), (1.6, 360.0)]);
                }
            }
            Some(Act::Lash) => {
                let a = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.75, -95.0),
                        (0.93, -98.0),
                        (1.10, 85.0),
                        (1.5, 60.0),
                        (1.9, 0.0),
                    ],
                );
                lift = tr(n.u, &[(0.0, 0.0), (0.6, 0.6), (1.2, 0.6), (1.8, 0.0)]);
                b.y = a * 0.55;
                right = e(0.0, a * 0.7, 0.0) * v(-0.2, 0.75, 1.65);
            }
            Some(Act::Strand | Act::TideFall) => {
                stranded = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.30, 0.55),
                        (0.6, 1.0),
                        (0.75, 0.96),
                        (0.9, 1.0),
                        (4.0, 1.0),
                        (4.5, 0.0),
                    ],
                );
                if n.act == Some(Act::TideFall) && n.u > 0.9 {
                    stranded = 1.0;
                }
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 12.0 * k;
                head.0 -= 24.0 * k;
            }
            _ => {}
        }
        dive *= 1.0 - lift;
        // when she dives only the copper is left on the water, nodding, with her hair behind it
        y += (-1.62 - y) * dive;
        b.x += 24.0 * dive;
        head.0 += dive * (-16.0 + 7.0 * (n.t * 1.9).sin());
        head.2 += dive * 9.0 * (n.t * 1.4).cos();
        let mut root = at(v(0.0, y, fwd), e(b.x, b.y + spin, b.z));
        if stranded > 0.0 {
            // the ebb has left her: over on her side, ribs in the air
            fwd = 1.1 * stranded;
            let heave = 3.0 * (n.t * 2.4).sin();
            root = at(
                v(0.0, y + (0.95 - y) * stranded, fwd - 1.1),
                e(
                    b.x + (72.0 - b.x + heave) * stranded,
                    16.0 * stranded,
                    (b.z + 16.0) * stranded,
                ),
            );
            left = left.lerp(v(1.35, 0.75, 0.55), stranded);
            right = right.lerp(v(-1.15, 1.35, 0.40), stranded);
            head.0 += stranded * (-30.0 + 9.0 * (n.t * 2.4 + 0.6).sin());
        }
        // the skirt hangs: it follows her lean only half
        self.at[0] = Some(root * at(V3::ZERO, e(-b.x * 0.55 * (1.0 - stranded), 0.0, -b.z * 0.5)));
        self.at[1] = Some(root);
        let neck = root * v(0.0, 1.36, 0.06);
        self.at[2] = Some(at(
            neck,
            root.basis * e(head.0 - b.x * 0.5 * (1.0 - stranded), head.1, head.2),
        ));
        let mut hands = [V3::ZERO; 2];
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let h = if i == 0 { left } else { right };
            // the hands have been turned with the body already where a swing says so
            let want = if away.is_some() && stranded == 0.0 {
                at(root.origin, e(b.x, 0.0, 0.0)) * h
            } else {
                root * h
            };
            let (a, c) = limb(
                root * v(s * 0.50, 0.96, 0.0),
                want,
                (0.98, 1.06),
                root.basis * v(s * 0.8, -0.5, -0.5),
            );
            self.at[3 + i * 2] = Some(a);
            self.at[4 + i * 2] = Some(c);
            hands[i] = c * v(0.0, -1.06, 0.0);
        }
        // the anchor and its chain
        let grip = hands[1];
        let ring = match away {
            Some((r, a, h)) => e(0.0, a, 0.0) * v(0.0, 0.0, r) + v(0.0, h, 0.0),
            None => {
                let low = (grip.y - 0.55).max(0.35);
                v(
                    grip.x - 0.05,
                    low - 0.08 * slow,
                    grip.z + 0.05 + 0.18 * g * (ph * TAU).sin(),
                )
            }
        };
        let pull = ring - grip;
        // in flight it points away from her, else it hangs and drags its arms on the floor
        let hangs = away.is_none();
        let dir = if hangs {
            v(0.12 * slow, -1.0, 0.10)
        } else {
            v(pull.x, pull.y * 0.4 - 0.1, pull.z)
        };
        let shown = dive < 0.6 || away.is_some();
        self.at[7] = shown.then(|| along(ring, dir, v(0.0, 1.0, 0.3)));
        let l = pull.length();
        let sag = if hangs {
            0.0
        } else {
            (0.5 - 0.03 * l).max(0.05)
        };
        let q = |k: f32| grip.lerp(ring, k) - v(0.0, sag * 4.0 * k * (1.0 - k), 0.0);
        for i in 0..CHAIN {
            let (k0, k1) = (i as f32 / CHAIN as f32, (i + 1) as f32 / CHAIN as f32);
            let (p0, p1) = (q(k0), q(k1));
            let d = p1 - p0;
            let mut x = along(
                p0,
                d,
                if i % 2 == 0 {
                    v(0.0, 1.0, 0.2)
                } else {
                    v(1.0, 0.0, 0.2)
                },
            );
            x.basis = x.basis * Basis::from_scale(v(1.2, (d.length() / 0.22).max(0.05), 1.2));
            self.at[8 + i] = (shown && l > 0.2).then_some(x);
        }
        self.hips = root.origin;
        self.chest = root * v(0.0, 0.8, 0.0);
        self.head = neck + v(0.0, 0.8, 0.0);
        self.hand = ring;
        self.shocked(n, 1.0, 0.10);
    }
}
