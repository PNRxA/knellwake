//! Who one meets in the third act (meshes: `tools/artgen/tidefolk.py`). Each moves as nothing else does: the saint not at all, oarsmen
//! by strokes, the buoyman as the water says, the wrackman like something that is dragged, the eel as a wave.

use super::*;

/// Seconds between two marks of a row, as in the rules.
const LETTER: f32 = knell_sim::LETTER;
/// Pieces of the Eel Father between head and tail.
const EEL: usize = 11;
/// Links from the cask down to whoever hangs from it.
const HANG: usize = 4;
/// Links of the chain on his weight.
const DROP: usize = 5;

impl Beast {
    pub(super) fn tide_parts(kind: Kind) -> Option<Vec<&'static str>> {
        Some(match kind {
            Kind::SaltSaint => vec!["ss_body", "ss_head", "ss_arm", "ss_arm"],
            Kind::Oarsman => vec![
                "om_body", "om_head", "om_oar", "om_arm_u", "om_arm_l", "om_arm_u", "om_arm_l",
            ],
            Kind::Buoyman => {
                let mut p = vec!["bo_body", "bo_head", "bo_cask", "bo_dipper", "bo_weight"];
                p.extend(["bo_arm_u", "bo_arm_l", "bo_arm_u", "bo_arm_l"]);
                p.extend(["bo_leg", "bo_leg"]);
                p.extend(["sea_link"; HANG + DROP]);
                p
            }
            Kind::Children => vec![
                "child_a", "child_b", "child_c", "child_d", "child_b", "child_a", "child_d",
                "child_c", "child_a", "child_d", "child_c", "child_b",
            ],
            Kind::Wrackman => vec![
                "wm_heap", "wm_top", "wm_hook", "wm_arm", "wm_arm", "wm_arm", "wm_arm",
            ],
            Kind::Harbourmaster => vec![
                "hm_coat", "hm_head", "hm_ring", "hm_arm_u", "hm_arm_l", "hm_hand", "hm_arm_u",
                "hm_arm_l", "hm_hand", "hm_leg", "hm_leg",
            ],
            Kind::EelFather => {
                let mut p = vec!["ef_head", "ef_jaw", "ef_tail", "ef_wave"];
                p.extend(["ef_seg"; EEL]);
                p
            }
            _ => return None,
        })
    }

    // --- Salt Saint: does not walk. Its head follows whom it sees; what it calls up it calls up with both arms -----------------------------
    pub(super) fn salt_saint(&mut self, n: &Now) {
        let mut up = 0.0;
        let mut jolt = 0.0;
        // it turns its head as stone would: not at all, and then all at once a little
        let look = 9.0 * ((n.t * 0.45 + self.seed * 8.0).sin() * 1.6).round() / 1.6;
        let mut nod = 6.0;
        match n.act {
            Some(Act::SaltRise) => {
                up = tr(n.u, &[(0.0, 0.0), (0.75, 1.0), (1.05, 1.06), (1.8, 0.0)]);
                nod = 6.0 - 24.0 * up;
            }
            Some(Act::Hit) => jolt = tr(n.u, &[(0.0, 0.0), (0.12, 1.0), (0.7, 0.0)]),
            Some(Act::Stagger) => {
                jolt = 2.2 * tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.4, 1.0), (2.0, 0.0)]);
                nod = 30.0 * jolt * 0.45;
            }
            _ => {}
        }
        let root = at(v(0.0, 0.0, 0.0), e(-2.5 * jolt, 0.0, 1.5 * jolt));
        self.at[0] = Some(root);
        self.at[1] = Some(root * at(v(0.0, 1.88, 0.02), e(nod, look, 0.0)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let lift = 46.0 * up - 5.0 * jolt;
            // (turned about, the left arm is the right one)
            let b = if i == 0 {
                e(0.0, 6.0 - 20.0 * up, lift)
            } else {
                Basis::from_cols(v(-1.0, 0.0, 0.0), V3::UP, v(0.0, 0.0, 1.0))
                    * e(0.0, 6.0 - 20.0 * up, lift)
            };
            self.at[2 + i] = Some(root * at(v(s * 0.20, 1.66, 0.03), b));
        }
        self.hips = v(0.0, 1.0, 0.0);
        self.chest = root * v(0.0, 1.5, 0.1);
        self.head = root * v(0.0, 2.1, 0.05);
        self.hand = root * v(0.7, 1.9 + 0.3 * up, 0.2);
        self.shocked(n, 0.0, 0.10);
    }

    // --- The children: two rows, hands folded. They breathe, they look at the door; the twelfth is a little out of breath ---------------
    pub(super) fn children(&mut self, n: &Now) {
        for i in 0..12u8 {
            let k = f32::from(i);
            let (row, col) = (f32::from(i / 6), f32::from(i % 6));
            let own = (k * 0.618).fract();
            let late = if i == 11 { 2.6 } else { 1.0 };
            let sway = 1.4 * late * (n.t * (0.7 + 0.2 * own) * late + own * 9.0).sin();
            let look = 10.0 * (n.t * 0.23 + own * 6.0).sin().powi(5);
            let p = v(
                (col - 2.5) * 0.52 + 0.22 * row,
                0.0,
                -0.62 * row + 0.08 * (own - 0.5),
            );
            let mut x = at(p, e(0.0, look, sway));
            x.basis = x.basis * Basis::from_scale(v(1.0, 0.92 + 0.14 * own, 1.0));
            self.at[usize::from(i)] = (i < 11 || n.posed).then_some(x);
        }
        self.hips = v(0.0, 0.5, 0.0);
        self.chest = v(0.0, 0.7, 0.0);
        self.head = v(0.0, 1.0, 0.0);
        self.hand = self.chest;
    }

    // --- Oarsman: he rows through the air. Every stroke carries him on, between two strokes he glides ------------------------------------
    pub(super) fn oarsman(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist * 0.62;
        let c = (ph * TAU).cos();
        let pull = (ph * TAU).sin();
        let bob = 0.03 * (n.t * 1.9 + self.seed * 9.0).sin();
        let mut y = 0.66 + bob + 0.05 * g * pull;
        let mut b = v(
            6.0 + 15.0 * g * c,
            0.0,
            2.0 * (n.t * 1.2 + self.seed * 5.0).sin(),
        );
        let mut fwd = 0.07 * g * pull;
        // both hands on the oar: at rest it stands beside him, on the way its blade goes through the ground at his side
        let mut hold = v(-0.30, 0.32, 0.26).lerp(v(-0.30, 0.20 + 0.10 * c, 0.34 + 0.22 * c), g);
        let mut to =
            v(-0.05, -1.0, 0.10).lerp(v(-0.62, -0.62 + 0.30 * (-pull).max(0.0), 0.85 * c), g);
        let mut slide = 0.35 * (1.0 - g);
        let mut grip = 0.46;
        match n.act {
            Some(Act::Stroke) => {
                // over the head, and down in front of him
                let up = tr(n.u, &[(0.0, 0.0), (0.52, 1.0), (0.70, 1.06), (0.80, 0.0)]);
                let down = tr(n.u, &[(0.70, 0.0), (0.80, 1.0), (1.05, 1.0), (1.45, 0.0)]);
                hold = hold
                    .lerp(v(-0.10, 0.78, -0.06), up)
                    .lerp(v(-0.06, 0.22, 0.50), down);
                to = to
                    .lerp(v(0.0, 0.72, -0.70), up)
                    .lerp(v(0.0, -0.30, 1.0), down);
                b.x += -20.0 * up + 26.0 * down;
                fwd += -0.10 * up + 0.32 * down;
                slide *= (1.0 - up - down).max(0.0);
                y += 0.10 * up - 0.08 * down;
            }
            Some(Act::Ram) => {
                // all eight at once: the oar under the arm, he draws back, and goes
                let back = tr(n.u, &[(0.0, 0.0), (0.8, 1.0), (1.14, 1.1), (1.20, 0.0)]);
                let out = tr(n.u, &[(1.14, 0.0), (1.22, 1.0), (1.75, 1.0), (2.2, 0.0)]);
                let on = (back + out).min(1.0);
                hold = hold.lerp(v(-0.24, 0.20, 0.10 - 0.30 * back + 0.25 * out), on);
                to = to.lerp(v(0.05, -0.06, 1.0), on);
                grip = 0.46 + 0.10 * on;
                slide *= 1.0 - on;
                b.x += -14.0 * back + 30.0 * out;
                y -= 0.10 * on;
                fwd += -0.22 * back + 0.20 * out;
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.1, 0.0)]);
                b.x -= 22.0 * k;
                b.z += 14.0 * k;
                y -= 0.14 * k;
            }
            _ => {}
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        let look = 16.0 * (n.t * 0.7 + self.seed * 6.0).sin().powi(3) * (1.0 - g);
        self.at[1] = Some(root * at(v(0.0, 0.52, -0.02), e(-0.6 * b.x + 4.0, look, 0.0)));
        let to = to.normalized_or_zero();
        let oar = root * along(hold + to * slide, to, v(0.0, 0.0, 1.0));
        self.at[2] = Some(oar);
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            // the left hand is farther down the shaft
            let hand = root * (hold + if i == 0 { to * grip } else { V3::ZERO });
            let (a, k) = limb(
                root * v(s * 0.21, 0.42, -0.01),
                hand,
                (0.29, 0.31),
                root.basis * v(s * 0.8, -0.6, -0.3),
            );
            self.at[3 + i * 2] = Some(a);
            self.at[4 + i * 2] = Some(k);
        }
        self.hips = v(0.0, y, fwd);
        self.chest = root * v(0.0, 0.3, 0.0);
        self.head = root * v(0.0, 0.68, 0.0);
        self.hand = oar * v(0.0, -1.7, 0.0);
        self.shocked(n, y, 0.5);
    }

    // --- Buoyman: at high water his cask swims above everybody's head and he hangs below it; at low water he has to carry it --------------
    pub(super) fn buoyman(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let up = sm(n.lift);
        let swell = 0.10 * (n.t * 1.1 + self.seed * 7.0).sin();
        let rock = 7.0 * (n.t * 0.9 + self.seed * 3.0).sin();
        let mut b = v(
            26.0 * (1.0 - up) + 4.0 * g,
            0.0,
            6.0 * g * (ph * TAU).sin() * (1.0 - up),
        );
        // up there he trails behind his cask
        b += v(-16.0 * g * n.dir.z, 0.0, 12.0 * g * n.dir.x) * up;
        let mut y = 1.36 + (0.95 + swell) * up - 0.05 * g * (1.0 - up) * (ph * TAU * 2.0).cos();
        let mut cask_tilt = v(rock * 0.6 * up, 0.0, rock * up);
        let mut left = v(0.30, -0.50, 0.24);
        let mut right = v(-0.30, -0.50, 0.24);
        // the weight: how far below his hands
        let mut let_go = 0.34;
        let mut swing = 0.0;
        match n.act {
            Some(Act::DropWeight) => {
                // he takes it up to his chest, holds it out, and lets go
                let lift = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (0.92, 1.05), (0.98, 0.0)]);
                let gone = tr(n.u, &[(0.94, 0.0), (1.1, 1.0), (1.35, 1.0), (1.9, 0.0)]);
                left = left
                    .lerp(v(0.16, -0.16, 0.46), lift)
                    .lerp(v(0.24, -0.34, 0.44), gone);
                right = right
                    .lerp(v(-0.16, -0.16, 0.46), lift)
                    .lerp(v(-0.24, -0.34, 0.44), gone);
                let floor = (y - 0.75).max(0.3);
                let_go = 0.34 + (floor - 0.34) * gone - 0.12 * lift;
                b.x += 18.0 * lift - 10.0 * gone;
                cask_tilt.x += 14.0 * lift - 18.0 * gone;
            }
            Some(Act::Slop) => {
                // on the ground he swings the whole thing off his back and round him
                let back = tr(n.u, &[(0.0, 0.0), (0.72, 1.0), (0.90, 1.0), (1.0, 0.0)]);
                let hit = tr(n.u, &[(0.90, 0.0), (1.0, 1.0), (1.2, 1.0), (1.8, 0.0)]);
                b.x += -20.0 * back + 30.0 * hit;
                b.y = -50.0 * back + 60.0 * hit;
                left = left.lerp(v(0.30, 0.30, -0.10), (back + hit).min(1.0));
                right = right.lerp(v(-0.30, 0.30, -0.10), (back + hit).min(1.0));
                swing = hit * (1.0 - tr(n.u, &[(1.0, 0.0), (1.8, 1.0)]));
                y -= 0.12 * hit;
                cask_tilt.x += -20.0 * back + 40.0 * hit;
            }
            Some(Act::Hit) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 14.0 * k;
                swing = 0.5 * k;
            }
            Some(Act::Stagger) => {
                // the water has gone from under him: he sits, the cask on top
                let k = tr(n.u, &[(0.0, 0.0), (0.3, 1.0), (4.2, 1.0), (4.9, 0.0)]);
                y -= 0.46 * k;
                b.x += 14.0 * k;
                left = left.lerp(v(0.46, -0.62, 0.10), k);
                right = right.lerp(v(-0.46, -0.62, 0.10), k);
                swing = 0.5 * (1.0 - sm(n.u));
            }
            _ => {}
        }
        let root = at(v(0.0, y, 0.0), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        let look = 20.0 * (n.t * 0.5 + self.seed * 6.0).sin() * (1.0 - g);
        self.at[1] = Some(root * at(v(0.0, 0.05, 0.02), e(12.0 * up - 0.7 * b.x, look, 0.0)));
        // the cask: straight above him, or on his back
        let above = at(v(0.0, y + 1.28, 0.0), e(cask_tilt.x, 0.0, cask_tilt.z));
        let back = root * at(v(0.0, -0.02, -0.56), e(-34.0 + cask_tilt.x, 0.0, 0.0));
        let cask = X::new(
            {
                let (p, q) = (above.basis, back.basis);
                let a = p.col_a() * up + q.col_a() * (1.0 - up);
                let c = p.col_c() * up + q.col_c() * (1.0 - up);
                Basis::from_cols(a, c.cross(a), c).orthonormalized()
            },
            back.origin.lerp(above.origin, up),
        );
        self.at[2] = Some(cask);
        let tip = 13.0 * (n.t * 1.6 + self.seed * 3.0).sin() * (0.4 + 0.6 * up)
            + 40.0 * swing * (n.u * 24.0).sin();
        self.at[3] = Some(cask * at(v(0.0, 1.04, 0.0), e(tip, 0.0, 0.5 * tip)));
        for (i, (s, h)) in [(1.0f32, left), (-1.0, right)].into_iter().enumerate() {
            let (a, k) = limb(
                root * v(s * 0.23, -0.06, 0.0),
                root * h,
                (0.32, 0.32),
                root.basis * v(s * 0.9, -0.4, -0.4),
            );
            self.at[5 + i * 2] = Some(a);
            self.at[6 + i * 2] = Some(k);
            // legs walk down there and dangle up here
            let (f, high) = tread(ph + 0.5 * i as f32, 0.64, self.stride(n.speed), 0.10);
            let hip = root * v(s * 0.11, -0.66, 0.0);
            let foot = v(s * 0.16, 0.02 + high * g, -0.10) + n.dir * (f * g);
            let kick = 0.12 * (n.t * 1.4 + i as f32 * 2.0).sin();
            let hang = hip + v(s * 0.03, -0.62, -0.06 + kick) - n.dir * (0.25 * g);
            let d = foot.lerp(hang, up) - hip;
            let mut leg = along(hip, d, v(s * 0.25, 0.0, 1.0));
            let long = (d.length() / 0.64).clamp(0.45, 1.1);
            leg.basis = leg.basis * Basis::from_scale(v(1.0, long, 1.0));
            self.at[9 + i] = Some(leg);
        }
        // the chain he hangs by, and the one in his hands
        let top = cask * v(0.0, -0.40, 0.0);
        let neck = root * v(0.0, 0.02, -0.16);
        for i in 0..HANG {
            let (p, q) = (
                top.lerp(neck, i as f32 / HANG as f32),
                top.lerp(neck, (i + 1) as f32 / HANG as f32),
            );
            self.at[11 + i] = (up > 0.15).then(|| link(p, q, i));
        }
        let mid = root * ((left + right) * 0.5);
        let w = mid - V3::UP * let_go;
        let w = v(w.x, w.y.max(0.34), w.z);
        self.at[4] = Some(at(w, e(0.0, 40.0, 0.0)));
        for i in 0..DROP {
            let k = |j: usize| mid.lerp(w + V3::UP * 0.08, j as f32 / DROP as f32);
            self.at[11 + HANG + i] = Some(link(k(i), k(i + 1), i));
        }
        self.hips = root * v(0.0, -0.6, 0.0);
        self.chest = root * v(0.0, -0.25, 0.0);
        self.head = root * v(0.0, 0.2, 0.05);
        self.hand = w;
        self.shocked(n, y, 0.35);
    }

    // --- Wrackman: heaves himself on; the heap spreads and draws together. The hook comes after him ---------------------------------------
    pub(super) fn wrackman(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist * 0.7;
        let heave = (ph * TAU).sin();
        let breath = 0.025 * (n.t * 1.4 + self.seed * 5.0).sin();
        // long and flat, then short and high
        let mut tall = 1.0 + breath + 0.13 * g * heave;
        let mut long = 1.0 - breath - 0.12 * g * heave;
        let mut lean = v(
            4.0 + 9.0 * g * (ph * TAU).cos(),
            0.0,
            3.0 * (n.t * 0.8).sin(),
        );
        let mut fwd = 0.0;
        let mut top = v(
            6.0 * (1.0 - g),
            14.0 * (n.t * 0.6 + self.seed * 5.0).sin() * (1.0 - g),
            0.0,
        );
        let mut hold = v(-0.62, 0.62, 0.36);
        let mut to = v(-0.10, -1.0, 0.45 - 0.55 * g);
        let mut left = v(0.72, 0.30 + 0.05 * heave * g, 0.36);
        match n.act {
            Some(Act::ThrowRope) => {
                // the free arm goes round above him three times, longer and longer, and lets fly
                let on = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (0.82, 1.0), (0.90, 0.0)]);
                let out = tr(n.u, &[(0.82, 0.0), (0.92, 1.0), (1.3, 1.0), (1.7, 0.0)]);
                let a = n.u * TAU * 2.6;
                left = left
                    .lerp(v(0.45 + 0.45 * a.sin(), 1.62, 0.45 * a.cos()), on)
                    .lerp(v(0.22, 0.95, 1.20), out);
                lean.x += -8.0 * on + 22.0 * out;
                tall += 0.10 * on - 0.10 * out;
                fwd = 0.15 * out;
            }
            Some(Act::HaulRope) => {
                // hand over hand
                let on = tr(n.u, &[(0.0, 0.0), (0.4, 1.0), (1.25, 1.0), (1.7, 0.0)]);
                let jerk = tr(n.u, &[(0.6, 0.0), (0.86, 1.0), (1.0, -1.0), (1.4, 0.0)]);
                left = left.lerp(v(0.20, 0.82, 0.80 + 0.40 * jerk), on);
                hold = hold.lerp(v(-0.20, 0.80, 0.62 - 0.30 * jerk), on);
                to = to.lerp(v(-0.9, -0.2, -0.3), on);
                lean.x += -20.0 * on + 24.0 * jerk;
                long += 0.14 * on * jerk;
            }
            Some(Act::HookSwing) => {
                let back = tr(n.u, &[(0.0, 0.0), (0.58, 1.0), (0.74, 1.05), (0.80, 0.0)]);
                let cut = tr(n.u, &[(0.74, 0.0), (0.86, 1.0), (1.05, 1.0), (1.6, 0.0)]);
                let level = tr(n.u, &[(0.0, 0.0), (0.4, 1.0), (1.05, 1.0), (1.6, 0.0)]);
                let a = (-125.0 * back + 78.0 * cut) * DEG;
                hold = hold.lerp(v(0.72 * a.sin(), 0.82 + 0.25 * back, 0.72 * a.cos()), level);
                to = to.lerp(v(a.sin(), -0.22, a.cos()), level);
                lean.y = -28.0 * back + 30.0 * cut;
                lean.x += -6.0 * back + 12.0 * cut;
                top.y -= 0.5 * lean.y;
                tall += 0.08 * back - 0.08 * cut;
            }
            Some(Act::Hit | Act::Stagger) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.1, 0.0)]);
                tall -= 0.20 * k;
                long += 0.14 * k;
                lean.x -= 10.0 * k;
            }
            _ => {}
        }
        let root = at(v(0.0, 0.0, fwd), e(lean.x, lean.y, lean.z));
        let mut heap = root;
        heap.basis = heap.basis * Basis::from_scale(v(long, tall, long));
        self.at[0] = Some(heap);
        let crest = heap * v(0.0, 0.74, 0.02);
        self.at[1] = Some(at(
            crest,
            root.basis * e(top.x - 0.5 * lean.x, top.y, -1.6 * lean.z),
        ));
        let to = to.normalized_or_zero();
        let hook = root * along(hold, to, v(1.0, 0.0, 0.0));
        self.at[2] = Some(hook);
        for (i, (s, h)) in [(1.0f32, left), (-1.0, hold)].into_iter().enumerate() {
            let from = crest + root.basis * v(s * 0.26, 0.10, 0.06);
            let d = root * h - from;
            // (weed gives: two pieces that grow as long as they have to)
            let part = d.length() * 0.54;
            let (mut a, mut k) = limb(
                from,
                root * h,
                (part, part),
                root.basis * v(s * 0.7, 0.5, -0.3),
            );
            let fit = Basis::from_scale(v(1.0, (part / 0.62).max(0.2), 1.0));
            a.basis = a.basis * fit;
            k.basis = k.basis * Basis::from_scale(v(0.82, (part / 0.62).max(0.2), 0.82));
            self.at[3 + i * 2] = Some(a);
            self.at[4 + i * 2] = Some(k);
        }
        self.hips = root * v(0.0, 0.4, 0.0);
        self.chest = root * v(0.0, 0.8, 0.1);
        self.head = crest + v(0.0, 0.3, 0.1);
        self.hand = root * left;
        self.shocked(n, 0.0, 0.4);
    }

    // --- the Harbourmaster: walks as if every quay were his, belly first; the keys do the rest ----------------------------------------------
    pub(super) fn harbourmaster(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist * 0.8;
        let sway = (ph * TAU).sin();
        let breath = 0.012 * (n.t * 1.3).sin();
        let mut y = 1.18 + breath * (1.0 - g) + g * 0.05 * (ph * TAU * 2.0).cos().abs();
        let mut b = v(-5.0 - 2.0 * g, 5.0 * g * sway, 6.0 * g * sway);
        let mut fwd = 0.0;
        let mut look = v(8.0, 20.0 * (n.t * 0.5).sin().powi(3) * (1.0 - g), 0.0);
        // one hand behind his back, the other counts its keys
        let count = (n.t * 2.2).sin();
        let mut right = v(-0.50, 0.12 + 0.03 * count, 0.46);
        let mut left = v(0.40, 0.02, -0.34);
        let mut rwrist = v(-0.2, -0.3, 1.0);
        let mut lwrist = v(-0.4, -0.7, -0.4);
        let mut twist = 14.0 * count;
        let mut stab = 1.0;
        // the ring at his belt, or in his hand
        let ring = root_free(
            v(0.42, 0.02, 0.10),
            16.0 * g * sway + 5.0 * (n.t * 1.7).sin(),
        );
        let mut held = 0.0;
        let mut round = 0.0;
        match n.act {
            Some(Act::KeyStab) => {
                // drawn back to the ear, thrust, and turned round in the lock
                let back = tr(n.u, &[(0.0, 0.0), (0.55, 1.0), (0.70, 1.05), (0.80, 0.0)]);
                let out = tr(n.u, &[(0.70, 0.0), (0.80, 1.0), (1.15, 1.0), (1.6, 0.0)]);
                right = right
                    .lerp(v(-0.62, 0.62, -0.30), back)
                    .lerp(v(-0.12, 0.42, 1.02), out);
                rwrist = rwrist.lerp(v(0.0, 0.0, 1.0), (back + out).min(1.0));
                stab = 1.0 + 1.1 * out;
                twist = 95.0 * tr(n.u, &[(0.82, 0.0), (1.02, 1.0), (1.5, 0.0)]);
                b.y += -30.0 * back + 32.0 * out;
                b.x += 14.0 * out;
                fwd = -0.12 * back + 0.40 * out;
            }
            Some(Act::KeyRing) => {
                held = tr(n.u, &[(0.0, 0.0), (0.25, 1.0), (1.5, 1.0), (2.0, 0.0)]);
                let up = tr(n.u, &[(0.1, 0.0), (0.6, 1.0), (1.3, 1.0), (1.9, 0.0)]);
                round = 1180.0 * tr(n.u, &[(0.2, 0.0), (0.9, 0.35), (1.35, 0.92), (2.0, 1.0)]);
                left = left.lerp(v(0.30, 1.10, 0.20), up);
                lwrist = lwrist.lerp(v(0.0, 1.0, 0.1), up);
                right = right.lerp(v(-0.72, 0.30, 0.10), up);
                b.z += 6.0 * up * (n.u * 13.0).sin();
            }
            Some(Act::OpenSluice) => {
                // both hands go into a lock nobody else sees, down in front of him, and turn it
                let on = tr(n.u, &[(0.0, 0.0), (0.45, 1.0), (1.5, 1.0), (1.95, 0.0)]);
                let turned = tr(n.u, &[(0.55, 0.0), (0.9, 0.45), (1.0, 0.45), (1.4, 1.0)]);
                right = right.lerp(v(-0.16, -0.20, 0.80), on);
                left = left.lerp(v(0.16, -0.14, 0.76), on);
                rwrist = rwrist.lerp(v(0.1, -1.0, 0.35), on);
                lwrist = lwrist.lerp(v(-0.1, -1.0, 0.35), on);
                twist = 14.0 * count * (1.0 - on) + 180.0 * turned * on;
                b.x += 30.0 * on;
                b.z += 9.0 * on * (turned * PI * 2.0).sin();
                y -= 0.20 * on;
                look.x += 12.0 * on;
            }
            Some(Act::PipeUp) => {
                // the whistle: cheeks, elbow, and the whole man goes up on his toes
                let on = tr(n.u, &[(0.0, 0.0), (0.4, 1.0), (1.6, 1.0), (2.0, 0.0)]);
                let blow = tr(n.u, &[(0.9, 0.0), (1.15, 1.0), (1.6, 1.0), (1.8, 0.0)]);
                right = right.lerp(v(-0.10, 0.98, 0.40), on);
                rwrist = rwrist.lerp(v(0.3, 0.5, 0.2), on);
                left = left.lerp(v(0.66, 0.92, 0.26), on);
                lwrist = lwrist.lerp(v(0.2, 1.0, 0.1), on);
                b.x -= 9.0 * blow;
                y += 0.06 * blow;
                look.x -= 12.0 * on;
            }
            Some(Act::Hit) => {
                let k = tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
                b.x -= 9.0 * k;
            }
            Some(Act::Stagger) => {
                // wet to the knees: he holds up his coat with both hands and does not know where to put his feet
                let k = tr(n.u, &[(0.0, 0.0), (0.3, 1.0), (1.9, 1.0), (2.4, 0.0)]);
                let step = (n.u * 9.0).sin();
                right = right.lerp(v(-0.62, -0.10, 0.30), k);
                left = left.lerp(v(0.62, -0.10, 0.30), k);
                rwrist = rwrist.lerp(v(0.0, -1.0, 0.0), k);
                lwrist = lwrist.lerp(v(0.0, -1.0, 0.0), k);
                b.x += 24.0 * k;
                b.z += 11.0 * k * step;
                y += 0.05 * k * step.abs();
                look.x += 16.0 * k;
            }
            _ => {}
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        let neck = v(0.0, 0.80, -0.02);
        self.at[1] = Some(root * at(neck, e(look.x - b.x * 0.6, look.y - b.y * 0.6, -b.z * 0.7)));
        for (i, (s, h, w)) in [(1.0f32, left, lwrist), (-1.0, right, rwrist)]
            .into_iter()
            .enumerate()
        {
            let hand = root * h;
            let (a, k) = limb(
                root * v(s * 0.36, 0.62, -0.02),
                hand,
                (0.42, 0.40),
                root.basis * v(s * 0.9, -0.5, -0.4),
            );
            self.at[3 + i * 3] = Some(a);
            self.at[4 + i * 3] = Some(k);
            let mut x = along(
                k * v(0.0, -0.36, 0.0),
                root.basis * w,
                root.basis * v(s, 0.2, 0.0),
            );
            let turned = if i == 1 { twist } else { -twist };
            x.basis = x.basis * e(0.0, turned, 0.0);
            if i == 1 {
                x.basis = x.basis * Basis::from_scale(v(1.0, stab, 1.0));
            }
            self.at[5 + i * 3] = Some(x);
        }
        let belt = root * ring;
        let fist = self.at[5].map_or(belt.origin, |x| x.origin);
        let a = round * DEG;
        // (in his hand it stands out flat, and the circle it draws is the one on the floor)
        let out = v(a.sin(), -0.10, a.cos());
        let swung = along(fist, out, V3::UP);
        self.at[2] = Some(if held > 0.5 {
            let mut x = swung;
            x.basis = x.basis * Basis::from_scale(v(1.7, 2.3, 1.7));
            x
        } else {
            belt
        });
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (f, high) = tread(ph + 0.5 * i as f32, 0.62, self.stride(n.speed), 0.13);
            let hip = v(s * 0.17, y - 0.02, fwd * 0.4 - 0.02);
            let foot = v(s * 0.22, 0.10 + high * g, 0.02 + fwd * 0.4) + n.dir * (f * g);
            let d = foot - hip;
            let mut leg = along(hip, d, v(s * 0.35, 0.0, 1.0));
            let long = (d.length() / 1.14).clamp(0.6, 1.1);
            leg.basis = leg.basis * Basis::from_scale(v(1.0, long, 1.0));
            self.at[9 + i] = Some(leg);
        }
        self.hips = v(0.0, y, fwd);
        self.chest = root * v(0.0, 0.45, 0.1);
        self.head = root * v(0.0, 1.05, 0.0);
        self.hand = self.at[8].map_or(self.chest, |x| x * v(0.0, -0.3, 0.0));
        self.shocked(n, 0.0, 0.18);
    }

    // --- the Eel Father: a wave. When he bites a neck as thick as a barrel stands out of it; when he is tired all of him lies there --------
    pub(super) fn eel_father(&mut self, n: &Now) {
        let below = sm(n.lift);
        let lies = 1.0 - below;
        let aim = n.pull.unwrap_or(v(0.0, 0.0, 4.2));
        let aim = v(aim.x, 0.0, aim.z).limit_length(Some(7.6));
        self.at.iter_mut().for_each(|a| *a = None);
        // the wave under which he goes; it sinks where he comes out
        let swell = 1.0 + 0.10 * (n.t * 2.6).sin();
        let mut wave = below * (0.72 + 0.28 * n.gait) * swell;
        let mut neck: Option<(V3, V3, V3, f32)> = None;
        let mut hoop: Option<f32> = None;
        match n.act {
            Some(Act::EelBite) => {
                let up = tr(
                    n.u,
                    &[
                        (0.05, 0.0),
                        (0.62, 1.0),
                        (0.98, 1.08),
                        (1.10, 1.0),
                        (1.35, 0.9),
                        (1.85, 0.0),
                    ],
                );
                let hit = tr(n.u, &[(0.96, 0.0), (1.10, 1.0), (1.30, 1.0), (1.85, 0.7)]);
                let d = aim.normalized_or_zero();
                let high = v(0.0, 3.1 * up - 1.6 * (1.0 - up), 0.0) + d * (0.5 - 0.6 * up);
                let floor = aim + v(0.0, 0.35 - 2.6 * tr(n.u, &[(1.3, 0.0), (1.85, 1.0)]), 0.0);
                let head = high.lerp(floor, hit);
                let bend = v(0.0, 2.5 * up + 1.0 * hit, 0.0) - d * (1.1 * up * (1.0 - hit))
                    + d * (aim.length() * 0.45 * hit);
                let gape = tr(n.u, &[(0.3, 0.0), (0.85, 1.0), (1.06, 1.15), (1.10, 0.0)]);
                neck = Some((v(0.0, -0.9, 0.0), bend, head, gape));
                wave *= 0.6;
            }
            Some(Act::EelSpray) => {
                let up = tr(n.u, &[(0.05, 0.0), (0.7, 1.0), (1.5, 1.0), (2.0, 0.0)]);
                let gape = tr(n.u, &[(0.5, 0.0), (1.1, 1.0), (1.45, 1.0), (1.7, 0.0)]);
                let wag = 0.9 * (n.u * 9.0).sin() * up;
                let head = v(wag, 3.6 * up - 1.6 * (1.0 - up), 0.5);
                neck = Some((v(0.0, -0.9, 0.0), v(-0.6 * wag, 2.2 * up, -0.6), head, gape));
                wave *= 0.6;
            }
            Some(Act::EelCoil) => {
                // a hoop of him stands across the way, over whoever he means; it comes down from one end to the other, as the
                // marks do (`net`: the first of them)
                hoop = Some(n.u);
                wave = 0.0;
            }
            _ => {}
        }
        if wave > 0.05 {
            let mut x = at(v(0.0, 0.0, 0.4), e(0.0, 0.0, 0.0));
            x.basis = x.basis * Basis::from_scale(v(1.0, wave.max(0.1), 0.8 + 0.3 * wave));
            self.at[3] = Some(x);
        }
        let size = |k: f32| 0.98 - 0.42 * k * k;
        if let Some(u) = hoop {
            let first = n.pull.unwrap_or(v(-6.0, 0.0, 4.2)).limit_length(Some(11.0));
            let (half, over) = (first.x.abs().clamp(3.0, 6.4) + 0.5, first.z);
            let from = if first.x < 0.0 { -1.0 } else { 1.0 };
            let c = |k: f32| {
                // (every place on it comes down a little later than the one before)
                let u = u - k * 4.0 * LETTER;
                let rise = tr(
                    u,
                    &[
                        (0.0, -0.5),
                        (0.9, 1.0),
                        (1.14, 1.08),
                        (1.32, 0.04),
                        (1.7, 0.0),
                        (2.1, -0.6),
                    ],
                );
                let a = PI * k;
                v(
                    from * half * a.cos(),
                    2.9 * rise * a.sin().max(0.0).powf(0.7) + 0.25 * (rise - 1.0),
                    over + 0.25 * (k * 9.0).sin(),
                )
            };
            for i in 0..EEL {
                let (p, q) = (c(i as f32 / EEL as f32), c((i + 1) as f32 / EEL as f32));
                self.at[4 + i] = body(p, q, 0.92);
            }
            let rise = c(0.5).y / 2.9;
            self.at[2] = None;
            self.head = v(0.0, 1.6 * rise.max(0.3), over);
        } else if let Some((a, m, h, gape)) = neck {
            let c = |k: f32| a.lerp(m, k).lerp(m.lerp(h, k), k);
            for i in 0..EEL {
                // (from the head down, so that the thick end is up there)
                let (p, q) = (
                    c(1.0 - (i + 1) as f32 / EEL as f32),
                    c(1.0 - i as f32 / EEL as f32),
                );
                self.at[4 + i] = body(p, q, size(0.5 * i as f32 / EEL as f32));
            }
            let face = (h - m).normalized_or_zero() * 0.45
                + (aim + v(0.0, 0.3, 0.0) - h).normalized_or_zero();
            self.skull(h, face, gape);
        } else if lies > 0.02 {
            // he lies in great bends over the wall, his flanks go, his mouth opens and shuts
            let pant = (n.t * 3.4).sin();
            let c = |k: f32| {
                let s = k * 6.4;
                v(
                    1.15 * (s * 1.05 + 0.4).sin() * (0.35 + 0.65 * k.min(0.7) / 0.7),
                    0.46 - 1.8 * below + 0.03 * pant * (1.0 - k),
                    1.1 - s * 0.86,
                )
            };
            for i in 0..EEL {
                let (p, q) = (c((i + 1) as f32 / EEL as f32), c(i as f32 / EEL as f32));
                self.at[4 + i] = body(p, q, size(i as f32 / EEL as f32) * (1.0 + 0.02 * pant));
            }
            let (end, near) = (c(1.0), c(0.93));
            self.at[2] = body(end + (end - near) * 1.6, end, 0.66);
            let h = c(0.0);
            self.skull(h, h - c(0.05) - v(0.0, 0.06, 0.0), 0.32 + 0.22 * pant);
        }
        self.hips = v(0.0, 0.5, 0.0);
        self.chest = self.at[4].map_or(v(0.0, 0.5, 0.0), |x| x.origin);
        self.hand = self.head;
        self.shocked(n, 0.0, 0.12 * lies);
    }
    /// His head, looking along `d`, and how far his mouth is open.
    fn skull(&mut self, p: V3, d: V3, gape: f32) {
        let mut x = body(
            p - d.normalized_or_zero() * 0.3,
            p + d.normalized_or_zero() * 0.3,
            1.0,
        )
        .unwrap_or(X::IDENTITY);
        x.origin = p;
        let head = x * at(v(0.0, 0.0, 0.0), e(-16.0 * gape, 0.0, 0.0));
        self.at[0] = Some(head);
        self.at[1] = Some(x * at(v(0.0, -0.14, 0.22), e(6.0 + 40.0 * gape, 0.0, 0.0)));
        self.head = head * v(0.0, 0.1, 0.8);
    }
}

/// A piece of eel from `p` to `q` (its front), its back up; none where it is under the ground.
fn body(p: V3, q: V3, size: f32) -> Option<X> {
    let m = (p + q) * 0.5;
    if m.y < -0.42 * size {
        return None;
    }
    let d = q - p;
    let z = d.normalized_or_zero();
    let side = if z.y.abs() > 0.92 {
        V3::RIGHT
    } else {
        V3::UP.cross(z).normalized_or_zero()
    };
    let b = Basis::from_cols(side, z.cross(side), z);
    Some(X::new(
        b * Basis::from_scale(v(size, size, (d.length() / 0.62).max(0.3))),
        m,
    ))
}
/// One link of a chain from `p` to `q`, every other one on edge.
fn link(p: V3, q: V3, i: usize) -> X {
    let f = if i.is_multiple_of(2) {
        v(0.0, 0.2, 1.0)
    } else {
        v(1.0, 0.2, 0.0)
    };
    let mut x = along(p, q - p, f);
    x.basis = x.basis * Basis::from_scale(v(1.5, ((q - p).length() / 0.16).max(0.2), 1.5));
    x
}
/// Something that hangs at a belt and swings.
fn root_free(p: V3, roll: f32) -> X {
    at(p, e(0.0, 64.0, 0.0) * e(0.0, 0.0, roll))
}
