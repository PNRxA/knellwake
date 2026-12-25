//! The animals one comes home to (meshes: `tools/artgen/people.py`).

use super::*;

impl Beast {
    pub(super) fn home_parts(kind: Kind) -> Option<Vec<&'static str>> {
        Some(match kind {
            Kind::Penny => vec![
                "pn_body", "pn_head", "pn_tail", "pn_leg", "pn_leg", "pn_leg_b", "pn_leg_b",
            ],
            Kind::Dog => vec![
                "dg_body", "dg_head", "dg_tail", "dg_leg", "dg_leg", "dg_leg", "dg_leg",
            ],
            _ => return None,
        })
    }

    /// Now and then something happens and then not for a while: 0 at rest, 1 in the middle of it; `every` and `long` in seconds.
    pub(super) fn whim(&self, t: f32, every: f32, long: f32, which: f32) -> f32 {
        let at = (t + self.seed * 31.0 + which * every * 0.37).rem_euclid(every) / long;
        if at < 1.0 { (at * PI).sin() } else { 0.0 }
    }

    /// Feet in the order left front, right front, left back, right back: a walk of four beats.
    fn paws(&mut self, n: &Now, hips: [V3; 4], stride: f32, swing: f32) {
        for (i, h) in hips.into_iter().enumerate() {
            let ph = self.dist + [0.25, 0.75, 0.0, 0.5][i];
            let (go, up) = tread(ph, 0.62, stride, 0.10);
            let a = (go / h.y).atan() / DEG * n.gait;
            let up = up * n.gait * swing;
            self.at[3 + i] = Some(at(h + v(0.0, up, 0.0), e(-a, 0.0, 0.0)));
        }
    }

    // --- Penny: patient, one ear always at you, shifts her weight, shakes her head ------------------------------------------------------------
    pub(super) fn penny(&mut self, n: &Now) {
        let g = n.gait;
        let breath = 0.006 * (n.t * 1.5 + self.seed * 5.0).sin();
        let step = (self.dist * TAU * 2.0).cos();
        let lean = 1.4 * (n.t * 0.31 + self.seed * 7.0).sin() * (1.0 - g);
        let body = at(
            v(0.0, breath + 0.012 * g * step, 0.0),
            e(0.6 * g * step, 0.0, lean),
        );
        self.at[0] = Some(body);
        // she looks for something to eat, she listens, she shakes off a fly
        let graze = self.whim(n.t, 17.0, 5.5, 0.0) * (1.0 - g);
        let look = self.whim(n.t, 11.0, 3.0, 1.0) * (1.0 - g);
        let shake = self.whim(n.t, 13.0, 0.9, 2.0) * (n.t * 34.0).sin() * (1.0 - g);
        let nod = 4.0 * g * (self.dist * TAU * 2.0 + 0.8).cos();
        let turn_ = 26.0
            * look
            * if (self.seed * 10.0) as i32 % 2 == 0 {
                1.0
            } else {
                -1.0
            };
        let neck = e(
            4.0 + 62.0 * sm(graze) + nod,
            turn_ + 9.0 * shake,
            14.0 * shake,
        );
        let neck = body * at(v(0.0, 1.16, 0.46), neck);
        self.at[1] = Some(neck);
        let flick = 24.0 * self.whim(n.t, 4.7, 0.7, 0.4) * (n.t * 13.0).sin();
        self.at[2] = Some(body * at(v(0.0, 1.17, -0.74), e(10.0 + 6.0 * g, 0.0, flick + 3.0)));
        let hips = [(0.13, 0.34), (-0.13, 0.34), (0.13, -0.50), (-0.13, -0.50)];
        self.paws(n, hips.map(|(x, z)| v(x, 0.86, z)), 1.1, 1.0);
        self.hips = v(0.0, 0.9, -0.3);
        self.chest = v(0.0, 1.1, 0.3);
        self.head = neck * v(0.0, 0.52, 0.50);
        self.hand = self.head;
        self.shocked(n, 0.0, 0.3);
    }

    // --- the dog: sits when nothing happens, its tail says the rest ---------------------------------------------------------------------------
    pub(super) fn dog(&mut self, n: &Now) {
        let g = n.gait;
        // `posed`: it has been fed, and is glad
        let glad = if n.posed { 1.0 } else { 0.25 };
        let sit = (1.0 - g) * (1.0 - self.whim(n.t, 23.0, 5.0, 0.0)).clamp(0.0, 1.0);
        let sit = sm(sit * 1.6 - 0.3);
        let pant = 0.004 * (n.t * 9.0).sin();
        let bob = 0.02 * g * (self.dist * TAU * 2.0).cos();
        // the hind end goes down, the front stays where it is
        let front = v(0.0, 0.34, 0.14);
        let b = e(-46.0 * sit, 0.0, 0.0);
        let body = at(front - b * front + v(0.0, pant + bob - 0.01 * sit, 0.0), b);
        self.at[0] = Some(body);
        let tilt = 22.0 * self.whim(n.t, 7.0, 1.8, 1.0);
        let look = 30.0 * self.whim(n.t, 9.0, 2.6, 2.0) * (n.t * 0.7).sin().signum();
        let head = body * v(0.0, 0.49, 0.20);
        self.at[1] = Some(at(head, e(-6.0 * sit + 5.0 * g, look, tilt)));
        let wag = (n.t * (6.0 + 12.0 * glad)).sin() * (10.0 + 30.0 * glad);
        self.at[2] = Some(body * at(v(0.0, 0.44, -0.28), e(-30.0 * sit, 0.0, wag)));
        let hips = [(0.065, 0.16), (-0.065, 0.16), (0.07, -0.21), (-0.07, -0.21)];
        self.paws(n, hips.map(|(x, z)| v(x, 0.365, z)), 0.62, 0.7);
        for i in [2usize, 3] {
            // sitting: the hind legs fold forward under it
            let (x, z) = hips[i];
            let stand = self.at[3 + i].unwrap_or(X::IDENTITY);
            let z_ = stand.basis.col_c();
            let a = (-z_.y).atan2(z_.z) / DEG;
            let a = a + (-80.0 - a) * sit;
            let down = v(x * 1.5, 0.12, z + 0.10);
            let p = stand.origin + (down - stand.origin) * sit;
            self.at[3 + i] = Some(at(p, e(a, 0.0, 0.0)));
        }
        self.hips = body * v(0.0, 0.4, -0.2);
        self.chest = body * v(0.0, 0.42, 0.1);
        self.head = head + v(0.0, 0.16, 0.12);
        self.hand = self.head;
        self.shocked(n, 0.0, 0.3);
    }
}
