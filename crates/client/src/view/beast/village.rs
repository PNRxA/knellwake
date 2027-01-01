//! Rowanfall: the Reeve, who has a pair of scales instead of a head (meshes: `tools/artgen/reeve.py`).

use super::*;

/// How high his hips are above the floor, and the beam above the hips.
const HIPS: f32 = 1.10;
const BEAM: f32 = 1.58;
/// Half of the beam: from the middle to the hook of a pan.
const HALF: f32 = 0.66;

impl Beast {
    pub(super) fn village_parts(kind: Kind) -> Option<Vec<&'static str>> {
        (kind == Kind::Reeve).then(|| {
            vec![
                "rv_coat", "rv_leg", "rv_leg", "rv_arm_u", "rv_arm_l", "rv_arm_u", "rv_arm_l",
                "rv_rod", "rv_post", "rv_beam", "rv_pan", "rv_pan", "rv_heap1", "rv_heap2",
                "rv_heap3", "rv_heap4", "rv_heap5", "rv_heap2",
            ]
        })
    }

    // --- the Reeve: everything he does is exact, only the scales are never at rest ----------------------------------------------------------------
    pub(super) fn reeve(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let sway = (ph * TAU).sin();
        let mut b = v(2.0 + 3.0 * g, 0.0, 1.6 * g * sway);
        let mut y = HIPS - 0.02 + 0.03 * g * (ph * TAU * 2.0).cos().abs();
        let mut fwd = 0.0;
        // the rod stands beside him like a sentry; it is set down with every second step
        let tap = g * 0.12 * (ph * TAU).cos().max(0.0);
        let mut hold = v(-0.52, 0.24 + tap, 0.26);
        let mut to = v(-0.02, -1.0, 0.04 - 0.8 * tap);
        // the other hand is open, and stays open
        let ask = 0.04 * (n.t * 1.3 + self.seed * 4.0).sin();
        let mut open = v(0.44, 0.16 + ask, 0.50);
        // the beam: what lies in the left pan pulls it down, step by step
        let load = n.scales.min(5) as f32;
        let mut dip = v(
            0.0,
            0.0,
            15.0 - 7.0 * load + 3.0 * (n.t * 1.9 + self.seed * 6.0).sin(),
        );
        let mut spin = 0.0;
        // how far the pans fly out, and how far they swing after him
        let mut out = 0.0;
        let mut lag = v(
            -14.0 * g * n.dir.z + 4.0 * (n.t * 2.3).sin(),
            0.0,
            14.0 * g * n.dir.x,
        );
        let mut clash = 0.0;
        let mut spilt = false;
        match n.act {
            Some(Act::RodSweep) => {
                let back = tr(n.u, &[(0.0, 0.0), (0.58, 1.0), (0.74, 1.04), (0.80, 0.0)]);
                let cut = tr(n.u, &[(0.74, 0.0), (0.86, 1.0), (1.05, 1.0), (1.6, 0.0)]);
                let level = tr(n.u, &[(0.0, 0.0), (0.40, 1.0), (1.05, 1.0), (1.6, 0.0)]);
                let a = (-108.0 * back + 82.0 * cut) * DEG;
                b.y = -44.0 * back + 40.0 * cut;
                b.x += 9.0 * cut;
                hold = hold.lerp(
                    v(-0.20 + 0.42 * a.sin(), 0.44, 0.46 * a.cos() + 0.14),
                    level,
                );
                to = to.lerp(v(a.sin(), -0.16, a.cos()), level);
                open = open.lerp(v(0.52, 0.10, -0.20), level);
                fwd = 0.30 * cut;
                lag.z += -30.0 * cut;
                dip.y = -24.0 * back + 30.0 * cut;
            }
            Some(Act::Seize) => {
                // both arms wide, he sinks into his knees; then he is there, and has it
                let wide = tr(n.u, &[(0.0, 0.0), (0.55, 1.0), (0.86, 1.05), (0.98, 0.0)]);
                let grip = tr(n.u, &[(0.88, 0.0), (1.05, 1.0), (1.75, 1.0), (2.3, 0.0)]);
                hold = hold
                    .lerp(v(-0.86, 0.52, -0.10), wide)
                    .lerp(v(-0.16, 0.34, 0.74), grip);
                open = open
                    .lerp(v(0.86, 0.52, -0.06), wide)
                    .lerp(v(0.16, 0.36, 0.78), grip);
                to = to.lerp(v(-0.55, -0.55, -0.62), (wide + grip).min(1.0));
                y -= 0.20 * wide + 0.06 * grip;
                b.x += -9.0 * wide + 24.0 * grip;
                lag.x += 20.0 * wide - 44.0 * tr(n.u, &[(0.88, 0.0), (1.0, 1.0), (1.6, 0.0)]);
            }
            Some(Act::Reckon) => {
                // the beam begins to turn, faster and faster, and the pans stand out like a skirt
                let up = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (1.32, 1.05), (1.40, 0.0)]);
                let down = tr(n.u, &[(1.32, 0.0), (1.41, 1.0), (1.9, 1.0), (2.5, 0.0)]);
                spin = 1500.0 * tr(n.u, &[(0.0, 0.0), (0.7, 0.16), (1.4, 0.72), (2.5, 1.0)]);
                out = tr(n.u, &[(0.1, 0.0), (1.3, 1.0), (1.5, 1.0), (2.5, 0.0)]);
                hold = hold
                    .lerp(v(-0.34, 1.18, 0.22), up)
                    .lerp(v(-0.24, 0.06, 0.62), down);
                open = open
                    .lerp(v(0.34, 1.14, 0.20), up)
                    .lerp(v(0.18, 0.12, 0.60), down);
                y += 0.05 * up - 0.18 * down;
                b.x += -9.0 * up + 20.0 * down;
                dip.z *= 1.0 - out;
            }
            Some(Act::Summons) => {
                // three knocks: whoever owes anything, come
                let on = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.25, 1.0), (1.7, 0.0)]);
                let knock = (((n.u - 0.15) / 0.36).rem_euclid(1.0) * PI).sin();
                hold = hold.lerp(v(-0.36, 0.30 + 0.34 * knock, 0.48), on);
                to = to.lerp(v(0.0, -1.0, 0.0), on);
                open = open.lerp(v(0.66, 0.92, 0.30), on);
                b.x -= 6.0 * on;
                dip.z += 9.0 * on * (n.u * 17.0).sin();
            }
            Some(Act::CountUp) => {
                // he forgets the world: bent over the pan, one finger goes from coin to coin
                let on = tr(n.u, &[(0.0, 0.0), (0.45, 1.0), (2.9, 1.0), (3.4, 0.0)]);
                let pick = (n.u * TAU / 0.5).sin();
                b.x += 30.0 * on;
                y -= 0.30 * on;
                hold = hold.lerp(v(-0.62, 0.52, 0.18), on);
                to = to.lerp(v(0.10, -1.0, -0.42), on);
                open = open.lerp(v(0.50 + 0.10 * pick, 0.78 + 0.14 * pick.max(0.0), 0.44), on);
                dip.z = dip.z * (1.0 - on) - 17.0 * on;
                lag *= 1.0 - on;
            }
            Some(Act::Collection) => {
                // the pans come up on both sides and meet above him like two halves of a shell
                let up = tr(n.u, &[(0.0, 0.0), (1.1, 1.0), (1.50, 1.08), (1.60, 0.0)]);
                clash = tr(
                    n.u,
                    &[
                        (1.46, 0.0),
                        (1.60, 1.0),
                        (1.74, 0.62),
                        (1.9, 0.9),
                        (3.0, 0.0),
                    ],
                );
                out = 1.5 * up;
                hold = hold
                    .lerp(v(-0.92, 0.94, 0.05), up)
                    .lerp(v(-0.62, 0.20, 0.36), clash);
                to = to.lerp(v(-0.30, 1.0, 0.0), up);
                open = open.lerp(v(0.92, 0.94, 0.05), up);
                b.x += -15.0 * up + 9.0 * clash;
                dip.z = dip.z * (1.0 - up) + 5.0 * clash * (n.u * 40.0).sin();
                y += 0.05 * up;
            }
            Some(Act::Hit) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 8.0 * k;
                dip.z += 24.0 * k * (n.u * 14.0).sin();
            }
            Some(Act::Stagger) => {
                // everything lies on the ground, and he does not know how to pick it up without counting it
                let k = tr(n.u, &[(0.0, 0.0), (0.25, 1.0), (1.9, 1.0), (2.4, 0.0)]);
                spilt = n.u < 2.0;
                b.x += -26.0 * tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (0.7, 0.0)]) + 26.0 * k;
                y -= 0.34 * k;
                hold = hold.lerp(v(-0.50, -0.30, 0.52), k);
                open = open.lerp(v(0.42, -0.42 + 0.10 * (n.u * 9.0).sin(), 0.62), k);
                dip.z = 30.0 * k * (n.u * 5.0).sin() * (1.0 - 0.3 * n.u).max(0.0);
                lag.z += 30.0 * k * (n.u * 6.0).cos();
            }
            _ => {}
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (f, h) = tread(ph + 0.5 * i as f32, 0.62, self.stride(n.speed), 0.12);
            let hip = root * v(s * 0.13, 0.02, 0.0);
            let foot = v(s * 0.16, 0.06 + h * g, 0.04 * s + fwd * 0.4) + n.dir * (f * g);
            let d = foot - hip;
            let mut leg = along(hip, d, v(s * 0.2, 0.0, 1.0));
            let long = (d.length() / 1.02).clamp(0.5, 1.15);
            leg.basis = leg.basis * Basis::from_scale(v(1.0, long, 1.0));
            self.at[1 + i] = Some(leg);
            let hand = root * if i == 0 { open } else { hold };
            let bend = root.basis * v(s * 0.8, -0.7, -0.4);
            let (a, k) = limb(root * v(s * 0.38, 0.70, 0.0), hand, (0.46, 0.49), bend);
            self.at[3 + i * 2] = Some(a);
            self.at[4 + i * 2] = Some(k);
        }
        // the rod keeps to the world, not to his back
        let to = to.normalized_or_zero();
        let turned = Basis::from_axis_angle(V3::UP, b.y * DEG * 0.3);
        let rod = along(root * hold, turned * to, v(0.0, 0.0, 1.0));
        self.at[7] = Some(rod);
        self.at[8] = Some(root * at(v(0.0, BEAM - 0.52, 0.0), Basis::IDENTITY));
        let beam = root * at(v(0.0, BEAM, 0.0), e(dip.x - 0.6 * b.x, dip.y + spin, dip.z));
        self.at[9] = Some(beam);
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let hook = beam * v(s * HALF, -0.05, 0.0);
            // a pan hangs down, whatever he does; when he spins it stands out
            let away = (beam.basis * v(s, 0.0, 0.0)).normalized();
            let away = v(away.x, 0.0, away.z).normalized_or_zero();
            let mut down = v(lag.z * DEG, -1.0, lag.x * DEG);
            down += away * (1.5 * out);
            down = down.lerp(v(-away.x * 0.78, 0.62, -away.z * 0.78), clash);
            let pan = along(hook, down, v(0.0, 0.0, 1.0));
            self.at[10 + i] = Some(pan);
            if i == 0 {
                for q in 0..5 {
                    let lies = q + 1 == n.scales.min(5) && !spilt;
                    self.at[12 + q] = lies.then_some(pan);
                }
            } else {
                self.at[17] = (!spilt).then_some(pan);
            }
        }
        self.hips = root * v(0.0, 0.0, 0.0);
        self.chest = root * v(0.0, 0.55, 0.0);
        self.head = beam * v(0.0, 0.05, 0.05);
        self.hand = rod * v(0.0, -1.1, 0.0);
        self.shocked(n, 0.0, 0.35);
    }
}
