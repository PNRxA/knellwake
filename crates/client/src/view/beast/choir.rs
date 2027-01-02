//! The later dead of the cloister (meshes: `tools/artgen/choirfolk.py`): each goes, works and strikes in a way of its own.

use super::*;

/// Links of the Thurifer's chain.
const CHAIN: usize = 14;
/// Pages that follow the Scrivener.
const PAGES: usize = 6;
/// The most arms the Heap can have.
pub const ARMS: usize = 6;

/// Where the hand of an arm with these two lengths ends up when it reaches for `to`.
type Arm = (X, X);

impl Beast {
    pub(super) fn choir_parts(kind: Kind) -> Option<Vec<&'static str>> {
        let mut more = vec![];
        let first: &[&'static str] = match kind {
            Kind::Novice => &[
                "nv_body", "nv_head", "nv_arm", "nv_arm", "nv_pan", "nv_foot", "nv_foot",
                "nv_spoon",
            ],
            Kind::NoviceFree(one) => {
                const HEADS: [&str; 7] = [
                    "nf_head",
                    "nf_head_1",
                    "nf_head_2",
                    "nf_head_3",
                    "nf_head_4",
                    "nf_head_5",
                    "nf_head_6",
                ];
                more = vec![
                    HEADS[usize::from(one).min(6)],
                    "nv_arm",
                    "nv_arm",
                    "maud_light",
                    "nv_foot",
                    "nv_foot",
                ];
                &["nv_body"]
            }
            Kind::Delver => &[
                "dl_body", "dl_head", "dl_arm", "dl_spade", "dl_arm", "dl_spade", "dl_leg",
                "dl_leg",
            ],
            Kind::OpenGrave => &["og_pit", "og_board", "og_board", "og_hand", "og_hand"],
            Kind::Scrivener => {
                more = vec!["sc_page"; PAGES];
                &[
                    "sc_body", "sc_desk", "sc_head", "sc_arm", "sc_fore", "sc_arm", "sc_fore",
                    "sc_quill",
                ]
            }
            Kind::Thurifer => {
                more = vec!["th_link"; CHAIN];
                &["th_body", "th_head", "th_arm", "th_arm", "th_censer"]
            }
            Kind::Chorister => &[
                "cs_body", "cs_head", "cs_jaw", "cs_arm", "cs_arm", "cs_book", "cs_halo",
            ],
            Kind::TheHeap => {
                more = ["hp_arm", "hp_fist"].repeat(ARMS);
                &["hp_core", "hp_skull", "hp_jaw", "hp_leg", "hp_leg"]
            }
            Kind::Choirmaster => &[
                "mr_lectern",
                "mr_wheel",
                "mr_wheel",
                "mr_wheel",
                "mr_wheel",
                "mr_body",
                "mr_head",
                "mr_arm",
                "mr_fore",
                "mr_arm",
                "mr_fore",
                "mr_baton",
            ],
            Kind::Candle => &["cd_stub", "cd_flame"],
            _ => return None,
        };
        let mut all = first.to_vec();
        all.append(&mut more);
        Some(all)
    }

    fn known(&mut self, hips: V3, chest: V3, head: V3, hand: V3) {
        (self.hips, self.chest, self.head, self.hand) = (hips, chest, head, hand);
    }
    /// How far a blow has thrown it back, 0..1.
    fn reels(n: &Now) -> f32 {
        match n.act {
            Some(Act::Hit) => tr(n.u, &[(0.0, 0.0), (0.12, 1.0), (0.5, 0.0)]),
            Some(Act::Stagger) => tr(n.u, &[(0.0, 0.0), (0.2, 1.0), (0.8, 0.6), (1.1, 0.0)]),
            _ => 0.0,
        }
    }

    // --- Novice: never strikes; it runs with its habit gathered up, and wakes the others --------------------------------------------------------------------
    pub(super) fn novice(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let hurt = Self::reels(n);
        let bob = (ph * TAU * 2.0).cos();
        let mut b = v(
            4.0 + 15.0 * g - 24.0 * hurt,
            0.0,
            5.0 * g * (ph * TAU).sin(),
        );
        // asleep on its feet: it nods
        let nod = 8.0 + 7.0 * (n.t * 0.9 + self.seed * 6.0).sin() * (1.0 - g);
        let mut head = v(
            nod - 12.0 * g,
            16.0 * (n.t * 3.0 + self.seed).sin() * g,
            0.0,
        );
        // the pan it wakes them with held to its chest so that it makes no sound yet, the spoon beside it
        let mut right = v(-0.10, 0.12, 0.26);
        let mut held = v(10.0, 0.0, 8.0 * bob * g);
        let mut left = v(0.15, 0.02 - 0.10 * g, 0.20);
        let mut spoon = v(-35.0, 0.0, 20.0);
        if matches!(self.kind, Kind::NoviceFree(_)) {
            // sings, badly and gladly: sways, and holds a light with both hands
            let sway = (n.t * 1.7 + self.seed * 6.0).sin();
            b.z += 6.0 * sway * (1.0 - g);
            head = v(
                -14.0 - 8.0 * (n.t * 3.4 + self.seed * 9.0).sin(),
                0.0,
                9.0 * sway,
            );
            right = v(0.0, 0.16, 0.30);
            held = V3::ZERO;
        }
        if n.act == Some(Act::Alarm) {
            let up = tr(n.u, &[(0.0, 0.0), (0.35, 1.0), (1.55, 1.0), (1.9, 0.0)]);
            let loud = tr(
                n.u,
                &[(0.3, 0.0), (0.6, 0.6), (1.2, 1.0), (1.6, 0.8), (1.8, 0.0)],
            );
            let shake = (n.u * 23.0).sin() * loud;
            // the pan over its head, leaning back so that one sees it from everywhere, and the spoon comes down on it again and again
            right = right.lerp(v(-0.24, 0.62 + 0.02 * shake, 0.20), up);
            held = held.lerp(v(-48.0, 0.0, -12.0 + 9.0 * shake), up);
            left = left.lerp(v(0.20, 0.66 + 0.05 * shake, 0.24), up);
            spoon = spoon.lerp(v(-30.0, 0.0, 44.0 - 36.0 * shake), up);
            b.x += -12.0 * up;
            b.z += 7.0 * shake;
            head.x = nod - 34.0 * up;
        }
        let y = 0.58 + 0.035 * g * bob;
        let root = at(v(0.0, y, 0.0), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        self.at[1] = Some(root * at(v(0.0, 0.44, 0.0), e(head.x - b.x * 0.4, head.y, head.z)));
        let front = root.basis * v(0.0, -0.3, 1.0);
        for (i, (s, to)) in [(1.0f32, left), (-1.0, right)].into_iter().enumerate() {
            let from = root * v(s * 0.14, 0.36, 0.0);
            self.at[2 + i] = Some(along(from, root * to - from, front));
        }
        let hand = |s: f32, to: V3| {
            let from = root * v(s * 0.14, 0.36, 0.0);
            from + (root * to - from).normalized_or_zero() * 0.42
        };
        let hold = hand(-1.0, right);
        // in the air it stands up from the hand, at rest down
        let over = if n.act == Some(Act::Alarm) && (0.2..1.7).contains(&n.u) {
            180.0
        } else {
            0.0
        };
        self.at[4] = Some(at(hold, e(held.x, held.y, held.z + over)));
        if self.kind == Kind::Novice {
            self.at[7] = Some(at(hand(1.0, left), e(spoon.x, spoon.y, spoon.z + over)));
        }
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (f, h) = tread(ph + 0.5 * i as f32, 0.45, self.stride(n.speed), 0.13);
            let foot = v(s * 0.10, h * g, 0.02) + n.dir * (f * g);
            self.at[5 + i] = Some(at(foot, e(0.0, 0.0, 0.0)));
        }
        self.known(
            root.origin,
            root * v(0.0, 0.3, 0.0),
            root * v(0.0, 0.62, 0.0),
            hold,
        );
        self.shocked(n, 0.0, 0.7);
    }

    // --- Delver: goes on its two spades like on crutches, the legs come after ---------------------------------------------------------------------
    pub(super) fn delver(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let hurt = Self::reels(n);
        let heave = (ph * TAU).sin();
        let breath = 0.012 * (n.t * 1.7 + self.seed * 5.0).sin();
        let mut b = v(
            6.0 + 9.0 * g * heave - 15.0 * hurt,
            0.0,
            3.0 * g * (ph * TAU).cos(),
        );
        let mut y = 0.80 + breath + 0.05 * g * heave;
        let mut fwd = 0.0;
        // where the two blades stand: side, height, ahead
        let mut blade = [1.0f32, -1.0].map(|s| {
            let (f, h) = tread(ph + if s > 0.0 { 0.0 } else { 0.12 }, 0.6, 0.9, 0.24);
            v(s * 0.58, 0.30 + h * g, 0.36 + f * g)
        });
        match n.act {
            Some(Act::Dig) => {
                // in with one, in with the other, and then both throw it out
                let stab = |t: f32| {
                    tr(
                        n.u,
                        &[
                            (t - 0.32, 0.0),
                            (t - 0.12, 1.0),
                            (t, -0.35),
                            (t + 0.2, -0.2),
                        ],
                    )
                };
                let throw = tr(n.u, &[(0.80, 0.0), (1.02, 1.0), (1.2, 1.1), (1.7, 0.0)]);
                blade[0].y += 0.55 * stab(0.36) + 0.75 * throw;
                blade[1].y += 0.55 * stab(0.68) + 0.75 * throw;
                blade[0].z += 0.10 - 0.25 * throw;
                blade[1].z += 0.10 - 0.25 * throw;
                b.x += tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.3, 20.0),
                        (0.8, 26.0),
                        (1.05, -22.0),
                        (1.6, 0.0),
                    ],
                );
            }
            Some(Act::Spade) => {
                let up = tr(n.u, &[(0.0, 0.0), (0.45, 1.0), (0.58, 1.0), (0.68, 0.0)]);
                let out = tr(n.u, &[(0.56, 0.0), (0.68, 1.0), (0.95, 1.0), (1.4, 0.0)]);
                blade[1] += v(
                    0.24 * (up + out),
                    1.25 * up - 0.12 * out,
                    -0.65 * up + 0.95 * out,
                );
                b.y = -26.0 * up + 20.0 * out;
                b.x += -12.0 * up + 20.0 * out;
                fwd = -0.08 * up + 0.24 * out;
            }
            Some(Act::Collapse) => y -= 0.3 * n.u.min(1.0),
            _ => {}
        }
        let root = at(v(0.0, y, fwd), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        let sniff = 20.0 * (n.t * 1.3 + self.seed * 9.0).sin().powi(3) * (1.0 - g);
        self.at[1] = Some(root * at(v(0.0, 0.02, 0.36), e(8.0 - b.x * 0.7, sniff, 0.0)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (a, k) = limb(
                root * v(s * 0.44, 0.08, 0.02),
                blade[i] + v(0.0, 0.0, fwd),
                (0.33, 0.60),
                v(s * 1.0, 0.3, -0.7),
            );
            self.at[2 + i * 2] = Some(a);
            self.at[3 + i * 2] = Some(k);
            let (f, h) = tread(ph + 0.45 + 0.1 * i as f32, 0.55, 0.7, 0.10);
            let hip = root * v(s * 0.17, -0.22, -0.34);
            let foot = v(s * 0.24, 0.02 + h * g, -0.36 + f * g);
            self.at[6 + i] = Some(along(hip, foot - hip, v(0.0, 0.0, 1.0)));
        }
        self.known(
            v(0.0, y - 0.3, -0.2),
            root.origin,
            root * v(0.0, 0.0, 0.5),
            blade[1],
        );
        self.shocked(n, 0.0, 0.3);
    }

    // --- Open Grave: the boards go aside, hands feel for the edge ----------------------------------------------------------------------------------
    pub(super) fn grave(&mut self, n: &Now) {
        let open = sm(n.t / 0.6);
        let grow = 0.35 + 0.65 * open;
        self.at[0] = Some(at(V3::ZERO, Basis::from_scale(v(grow, 1.0, grow))));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let p = v(s * (0.18 + 0.72 * open), 0.10 + 0.04 * open, 0.10 * s);
            self.at[1 + i] = Some(at(p, e(0.0, 6.0 * s + 9.0 * open, -s * 16.0 * open)));
        }
        let climbs = n.act == Some(Act::Climb);
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let feel = (n.t * (2.1 + 0.6 * i as f32) + self.seed * 8.0 + i as f32 * 2.0).sin();
            let mut up = 0.10 + 0.07 * feel;
            let mut shake = 0.0;
            if climbs {
                up += tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.5, 0.30),
                        (0.9, 0.34),
                        (1.05, -0.4),
                        (1.3, -0.4),
                    ],
                );
                shake = 9.0 * (n.u * 31.0 + i as f32).sin();
            }
            let p = v(
                s * 0.34,
                up * open - 0.25 * (1.0 - open),
                0.10 + 0.12 * i as f32,
            );
            self.at[3 + i] = Some(at(p, e(18.0 + 14.0 * feel, -s * 20.0, s * 10.0 + shake)));
        }
        let mid = v(0.0, 0.1, 0.0);
        self.known(mid, mid, v(0.0, 0.3, 0.0), mid);
    }

    // --- Scrivener: does not walk, it is carried along by its pages; the hand never rests ---------------------------------------------------------------
    pub(super) fn scrivener(&mut self, n: &Now) {
        let g = n.gait;
        let hurt = Self::reels(n);
        let w = n.t * 1.1 + self.seed * 6.0;
        let mut b = v(
            7.0 + 10.0 * g * n.dir.z - 20.0 * hurt,
            0.0,
            2.5 * w.sin() - 9.0 * g * n.dir.x,
        );
        let y = 0.97 + 0.025 * (w * 1.7).sin();
        // it writes on its desk, small and quick
        let scratch = v(
            0.05 * (n.t * 9.0).sin(),
            0.02 * (n.t * 17.0).sin().abs(),
            0.03 * (n.t * 3.1).sin(),
        );
        let mut nib = v(-0.02, 0.24, 0.52) + scratch;
        let mut tilt = v(-26.0, 0.0, -22.0);
        let mut fast = 0.0;
        let mut look = v(26.0, 8.0 * (n.t * 0.7).sin(), 0.0);
        match n.act {
            Some(Act::Letters) => {
                // eight strokes in the air, one after another
                let in_ = tr(n.u, &[(0.0, 0.0), (0.18, 1.0), (1.85, 1.0), (2.3, 0.0)]);
                let i = ((n.u - 0.2) / 0.2).clamp(0.0, 7.99);
                let (stroke, part) = (i.floor(), i.fract());
                let air = v(
                    -0.52 + 0.13 * stroke + 0.05 * (part * TAU).sin(),
                    0.62 + 0.20
                        * (part * PI).cos()
                        * if stroke as i32 % 2 == 0 { 1.0 } else { -1.0 },
                    0.72,
                );
                nib = nib.lerp(air, in_);
                tilt = tilt.lerp(v(-70.0, 0.0, -10.0), in_);
                look = look.lerp(v(4.0, 14.0 * (stroke - 3.5) / 3.5, 0.0), in_);
                b.x -= 8.0 * in_;
                fast = in_;
            }
            Some(Act::Blot) => {
                let back = tr(n.u, &[(0.0, 0.0), (0.55, 1.0), (0.76, 1.0), (0.88, 0.0)]);
                let out = tr(n.u, &[(0.76, 0.0), (0.88, 1.0), (1.1, 1.0), (1.5, 0.0)]);
                nib = nib
                    .lerp(v(-0.50, 0.95, -0.15), back)
                    .lerp(v(0.15, 0.45, 0.95), out);
                tilt = tilt + v(60.0, 0.0, 0.0) * back + v(-46.0, 0.0, 0.0) * out;
                b.y = -30.0 * back + 24.0 * out;
                b.x += -8.0 * back + 12.0 * out;
                fast = 0.5 * (back + out);
            }
            _ => {}
        }
        let root = at(v(0.0, y, 0.0), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        self.at[1] = Some(root * at(v(0.0, 0.22, 0.42), e(-b.x * 0.6, 0.0, -b.z * 0.5)));
        self.at[2] = Some(root * at(v(0.0, 0.80, 0.28), e(look.x - b.x * 0.4, look.y, look.z)));
        let quill = at(root * nib, root.basis * e(tilt.x, tilt.y, tilt.z))
            * at(v(0.0, 0.56, 0.0), Basis::IDENTITY);
        // it holds the quill a hand above the nib
        let holds = [root * v(0.22, 0.26, 0.40), quill * v(0.0, -0.22, 0.0)];
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (a, k): Arm = limb(
                root * v(s * 0.17, 0.60, 0.04),
                holds[i],
                (0.42, 0.44),
                root.basis * v(s, -0.5, -0.4),
            );
            self.at[3 + i * 2] = Some(a);
            self.at[4 + i * 2] = Some(k);
        }
        self.at[7] = Some(quill);
        for i in 0..PAGES {
            let k = i as f32 / PAGES as f32;
            let a = n.t * (0.8 + 2.6 * fast) + k * TAU + self.seed * 5.0;
            let r = 0.52 + 0.14 * (n.t * 1.3 + k * 9.0).sin() + 0.25 * fast;
            let trail = -n.dir * (g * (0.25 + 0.5 * k));
            let p = v(
                a.sin() * r,
                0.42 + 1.05 * k + 0.10 * (n.t * 2.0 + k * 7.0).sin(),
                a.cos() * r * 0.8 - 0.1,
            ) + trail;
            let flap = 24.0 * (n.t * 5.0 + k * 11.0).sin();
            self.at[8 + i] = Some(at(p, e(30.0 + flap, a / DEG, 20.0 * (a * 1.7).sin())));
        }
        self.known(
            root.origin,
            root * v(0.0, 0.5, 0.0),
            root * v(0.0, 0.9, 0.3),
            quill * v(0.0, -0.6, 0.0),
        );
        self.shocked(n, 0.0, 0.6);
    }

    // --- Thurifer: hardly moves himself; what goes round him does ---------------------------------------------------------------------------------------
    pub(super) fn thurifer(&mut self, n: &Now) {
        let g = n.gait;
        let hurt = Self::reels(n);
        let sway = (self.dist * TAU).sin();
        let round = n
            .swing
            .map_or(V3::ZERO, |s| v(s.x, 0.0, s.z).normalized_or_zero());
        // he leans away from the weight
        let mut b = v(
            -7.0 * round.z - 9.0 * hurt + 2.0 * g,
            0.0,
            7.0 * round.x + 5.0 * g * sway,
        );
        let y = 0.89 + 0.02 * g * (self.dist * TAU * 2.0).cos();
        let hang = v(4.0 * (n.t * 1.9).sin(), 0.0, 0.0) * 0.02;
        let mut hand = v(-0.42, 0.62, 0.52);
        let mut pot = v(-0.42, 0.48, 0.60) + hang;
        let mut sag = 0.02;
        if let Some(s) = n.swing {
            hand = v(0.10 * round.x - 0.10, 1.22, 0.16 * round.z + 0.05);
            pot = v(s.x, 0.62, s.z);
            sag = -0.22;
        }
        if n.act == Some(Act::CenserDrop) {
            let up = tr(n.u, &[(0.0, 0.0), (0.62, 1.0), (0.82, 1.0), (0.96, 0.0)]);
            let down = tr(n.u, &[(0.82, 0.0), (0.96, 1.0), (1.35, 1.0), (1.9, 0.0)]);
            let calm = (v(-0.42, 0.62, 0.52), v(-0.42, 0.48, 0.60));
            hand = calm
                .0
                .lerp(v(-0.20, 1.35, -0.05), up)
                .lerp(v(-0.12, 0.45, 0.72), down);
            pot = calm
                .1
                .lerp(v(-0.12, 2.75, -0.55), up)
                .lerp(v(0.0, 0.30, 1.32), down);
            sag = 0.05;
            b.x += -13.0 * up + 17.0 * down;
        }
        let root = at(v(0.0, y, 0.0), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        self.at[1] = Some(
            root * at(
                v(0.0, 0.60, 0.03),
                e(6.0 - b.x * 0.8, 14.0 * (n.t * 0.6).sin(), -b.z * 0.7),
            ),
        );
        let holds = [root * v(0.34, 0.10, 0.52), root * hand];
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let from = root * v(s * 0.30, 0.42, 0.02);
            let d = holds[i] - from;
            let mut a = along(from, d, v(0.0, 0.2, 1.0));
            a.basis = a.basis * Basis::from_scale(v(1.0, (d.length() / 0.56).clamp(0.7, 1.7), 1.0));
            self.at[2 + i] = Some(a);
        }
        let from = holds[1];
        let line = pot + v(0.0, 0.42, 0.0) - from;
        let d = line.normalized_or_zero();
        self.at[4] = Some(if n.swing.is_some() {
            // the cord pulls its head inwards
            let out = round * 0.55 + V3::UP * -1.0;
            along(pot, out, v(-round.z, 0.0, round.x))
        } else {
            at(pot, Basis::IDENTITY)
        });
        for i in 0..CHAIN {
            let k = (i as f32 + 0.5) / CHAIN as f32;
            let p = from + line * k - V3::UP * (sag * 4.0 * k * (1.0 - k));
            let mut x = along(
                p,
                d,
                if i % 2 == 0 {
                    v(0.0, 0.3, 1.0)
                } else {
                    v(1.0, 0.3, 0.0)
                },
            );
            x.basis = x.basis
                * Basis::from_scale(v(
                    1.25,
                    (line.length() / CHAIN as f32 / 0.13).max(0.5),
                    1.25,
                ));
            self.at[5 + i] = Some(x);
        }
        self.known(
            root.origin,
            root * v(0.0, 0.4, 0.2),
            root * v(0.0, 0.8, 0.0),
            pot,
        );
        self.shocked(n, 0.0, 0.25);
    }

    // --- Chorister: sings, whatever happens ----------------------------------------------------------------------------------------------------------------
    pub(super) fn chorister(&mut self, n: &Now) {
        let g = n.gait;
        let quiet = matches!(
            n.act,
            Some(Act::Stagger | Act::Kneel | Act::Rise | Act::Collapse)
        );
        let hurt = Self::reels(n);
        // all three breathe together: by the clock, not by their age
        let song = if quiet {
            0.0
        } else {
            0.55 + 0.45 * (n.t * 2.4).sin()
        };
        let mut b = v(
            -3.0 * song - 26.0 * hurt,
            0.0,
            4.0 * (n.t * 1.2 + self.seed).sin() + 4.0 * g * (self.dist * TAU).sin(),
        );
        let mut head = -12.0 * song + 26.0 * f32::from(u8::from(quiet));
        let mut jaw = 26.0 * song;
        let mut open = 0.0;
        if n.act == Some(Act::Note) {
            let up = tr(
                n.u,
                &[(0.0, 0.0), (0.7, 0.6), (0.88, 1.0), (1.2, 1.0), (1.6, 0.0)],
            );
            head = -12.0 - 24.0 * up;
            jaw = 20.0 + 40.0 * up;
            b.x -= 12.0 * tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (0.88, -0.9), (1.5, 0.0)]);
            open = tr(n.u, &[(0.6, 0.0), (0.88, 1.0), (1.2, 1.0), (1.6, 0.0)]);
        }
        let y = 0.77 + 0.02 * song + 0.02 * g * (self.dist * TAU * 2.0).cos()
            - 0.10 * f32::from(u8::from(quiet));
        let root = at(v(0.0, y, 0.0), e(b.x, b.y, b.z));
        self.at[0] = Some(root);
        let skull = root * at(v(0.0, 0.61, 0.02), e(head, 0.0, 0.0));
        self.at[1] = Some(skull);
        self.at[2] = Some(skull * at(v(0.0, -0.035, 0.0), e(jaw, 0.0, 0.0)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let from = root * v(s * 0.20, 0.44, 0.02);
            let to = v(s * 0.15, 0.24, 0.42).lerp(v(s * 0.62, 0.62, 0.20), open);
            self.at[3 + i] = Some(along(from, root * to - from, v(0.0, -0.2, 1.0)));
        }
        let drop = f32::from(u8::from(quiet));
        self.at[5] = Some(
            root * at(
                v(
                    0.15 * open,
                    0.27 + 0.3 * open - 0.12 * drop,
                    0.44 - 0.2 * open,
                ),
                e(38.0 + 20.0 * drop, 0.0, 60.0 * open),
            ),
        );
        // a sign that this one sings, and holds the others up
        self.at[6] = (!quiet).then(|| {
            let turn_ = n.t * 40.0;
            at(
                root * v(0.0, 0.98 + 0.03 * song, -0.02),
                e(0.0, turn_, 0.0) * Basis::from_scale(V3::ONE * (0.92 + 0.12 * song)),
            )
        });
        self.known(
            root.origin,
            root * v(0.0, 0.35, 0.0),
            skull * v(0.0, 0.08, 0.0),
            root * v(0.0, 0.3, 0.4),
        );
        self.shocked(n, 0.0, 0.7);
    }

    // --- The Heap: two arms are its legs, the rest reach for you; without any it is small and runs ----------------------------------------------------------
    pub(super) fn heap(&mut self, n: &Now) {
        let g = n.gait;
        let ph = self.dist;
        let hurt = Self::reels(n);
        let arms = n.arms.min(ARMS);
        let bare = arms == 0;
        let big = if bare {
            0.60
        } else {
            0.86 + 0.14 * (arms as f32 / ARMS as f32)
        };
        let grind = (n.t * 1.4 + self.seed * 3.0).sin();
        let mut y = if bare {
            0.62 + 0.05 * g * (ph * TAU * 2.0).cos()
        } else {
            0.84 + 0.03 * grind + 0.05 * g * (ph * TAU * 2.0).cos()
        };
        let mut b = v(-10.0 * hurt, 0.0, 6.0 * g * (ph * TAU).sin());
        let mut jaw = 8.0 + 6.0 * grind;
        let (mut reach, mut wide, mut lift, mut spin, mut quake) =
            (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut throws: Option<(f32, f32)> = None;
        match n.act {
            Some(Act::ThrowArm) => {
                let back = tr(n.u, &[(0.0, 0.0), (0.62, 1.0), (0.78, 1.0), (0.88, 0.0)]);
                let out = tr(n.u, &[(0.78, 0.0), (0.88, 1.0), (1.15, 1.0), (1.5, 0.0)]);
                throws = Some((back, out));
                b.x += -16.0 * back + 14.0 * out;
                b.y = -24.0 * back + 16.0 * out;
            }
            Some(Act::Embrace) => {
                wide = tr(n.u, &[(0.0, 0.0), (0.7, 1.0), (0.94, 1.05), (1.06, 0.0)]);
                reach = tr(n.u, &[(0.94, 0.0), (1.06, 1.0), (1.4, 1.0), (1.8, 0.0)]);
                b.x += -14.0 * wide + 20.0 * reach;
                jaw = 14.0 + 26.0 * wide;
            }
            Some(Act::Flail) => {
                wide = tr(
                    n.u,
                    &[(0.0, 0.0), (0.9, 0.8), (1.25, 1.2), (1.9, 1.1), (2.3, 0.0)],
                );
                spin = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (1.05, -70.0),
                        (1.2, -60.0),
                        (1.95, 700.0),
                        (2.3, 720.0),
                    ],
                );
                y -= 0.10 * tr(n.u, &[(0.0, 0.0), (1.0, 1.0), (1.3, 0.0)]);
            }
            Some(Act::Rattle) => {
                quake = tr(n.u, &[(0.0, 0.0), (0.5, 0.5), (1.15, 1.0), (1.4, 0.0)]);
                lift = quake;
                jaw = 24.0 + 22.0 * (n.u * 38.0).sin() * quake;
            }
            Some(Act::GatherUp) => {
                let in_ = tr(
                    n.u,
                    &[
                        (0.0, 0.0),
                        (0.9, 1.0),
                        (1.45, 1.0),
                        (1.6, -0.25),
                        (2.0, 0.0),
                    ],
                );
                y -= 0.16 * in_;
                lift = -0.6 * in_;
                spin = 26.0 * in_;
                quake = 0.4 * in_.max(0.0);
            }
            _ => {}
        }
        let shake = v((n.t * 71.0).sin(), (n.t * 57.0).cos(), (n.t * 83.0).sin()) * (0.035 * quake);
        let root = at(v(0.0, y, 0.0) + shake, e(b.x, b.y + spin, b.z));
        self.at[0] = Some(root * at(v(0.0, 0.0, 0.0), Basis::from_scale(V3::ONE * big)));
        let look = if bare {
            30.0 * (n.t * 5.0).sin()
        } else {
            12.0 * (n.t * 0.8).sin()
        };
        let head = root
            * at(
                v(0.0, 0.42, 0.30) * big,
                e(-b.x * 0.6 - 6.0, look, 0.0)
                    * Basis::from_scale(V3::ONE * if bare { 0.85 } else { 1.0 }),
            );
        self.at[1] = Some(head);
        self.at[2] = Some(head * at(v(0.0, 0.02, 0.0), e(jaw, 0.0, 0.0)));
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            self.at[3 + i] = bare.then(|| {
                let (f, h) = tread(ph * 1.6 + 0.5 * i as f32, 0.45, 0.8, 0.16);
                let hip = root * v(s * 0.20, -0.20, 0.0);
                let foot = v(s * 0.26, 0.02 + h * g, 0.0) + n.dir * (f * g);
                along(hip, foot - hip, v(0.0, 0.0, 1.0))
            });
        }
        let mut hand = root * v(0.0, 0.0, 1.0);
        for i in 0..ARMS {
            let slot = 5 + i * 2;
            if i >= arms {
                (self.at[slot], self.at[slot + 1]) = (None, None);
                continue;
            }
            let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
            let row = (i / 2) as f32;
            let own = (n.t * (1.1 + 0.23 * i as f32) + i as f32 * 1.9 + self.seed).sin();
            let from = root
                * (v(
                    s * (0.58 - 0.10 * row),
                    0.10 + 0.24 * row,
                    0.24 - 0.28 * row,
                ) * big);
            // the first two stand on the ground and carry it
            let to = if i < 2 {
                let (f, h) = tread(ph + 0.5 * i as f32, 0.62, self.stride(n.speed), 0.30);
                let stand = v(s * 0.86, 0.16 + h * g, 0.40) + n.dir * (f * g);
                let free = root
                    * v(
                        s * (0.70 + 0.75 * wide - 0.62 * reach),
                        0.12 + 0.30 * wide,
                        0.60 + 0.80 * reach - 0.30 * wide,
                    );
                stand.lerp(free, (wide + reach).clamp(0.0, 1.0))
            } else {
                root * v(
                    s * (0.98 + 0.12 * own + 0.45 * wide - 0.85 * reach),
                    0.55 + 0.22 * row + 0.16 * own + 0.65 * lift - 0.35 * reach,
                    0.40 - 0.30 * row + 0.20 * own + 1.0 * reach - 0.25 * wide,
                )
            };
            let mut to = to;
            if let Some((back, out)) = throws
                && i == arms - 1
            {
                to = to
                    .lerp(root * v(s * 0.55, 1.25, -0.95), back)
                    .lerp(root * v(s * 0.10, 0.55, 1.45), out);
                hand = to;
            }
            let (a, k): Arm = limb(from, to, (0.62, 0.72), v(s * 1.0, 0.7, -0.2));
            self.at[slot] = Some(a);
            self.at[slot + 1] = Some(k);
        }
        self.known(
            v(0.0, y * 0.6, 0.0),
            root.origin,
            head * v(0.0, 0.15, 0.0),
            hand,
        );
        self.shocked(n, 0.0, 0.2);
    }

    // --- The Choirmaster: rolls on his lectern; the hands say when -------------------------------------------------------------------------------------------
    pub(super) fn choirmaster(&mut self, n: &Now) {
        let g = n.gait;
        let hurt = Self::reels(n);
        let lag = -8.0 * g * n.dir.z;
        let mut b = v(
            lag - 26.0 * hurt,
            0.0,
            -6.0 * g * n.dir.x + 2.0 * (n.t * 0.9).sin(),
        );
        // between the beats the hands float, small and exact
        let small = (n.t * TAU / 1.5).sin();
        let mut hands = [
            v(0.44, 0.52 + 0.05 * small, 0.42),
            v(-0.40, 0.56 + 0.07 * small, 0.50),
        ];
        let mut stick = v(-62.0 + 9.0 * small, 0.0, 0.0);
        let mut head = v(8.0, 14.0 * (n.t * 0.8).sin(), 0.0);
        match n.act {
            Some(Act::Downbeat) => {
                // slowly up, a breath, down like an axe
                let up = tr(n.u, &[(0.0, 0.0), (0.75, 1.0), (0.98, 1.08), (1.10, 0.0)]);
                let down = tr(n.u, &[(0.98, 0.0), (1.10, 1.0), (1.22, 0.85), (1.5, 0.0)]);
                for (h, s) in hands.iter_mut().zip([1.0f32, -1.0]) {
                    *h = h
                        .lerp(v(s * 0.52, 1.52, 0.08), up)
                        .lerp(v(s * 0.34, 0.02, 0.66), down);
                }
                stick = stick
                    .lerp(v(-172.0, 0.0, 0.0), up)
                    .lerp(v(-70.0, 0.0, 0.0), down);
                b.x += -13.0 * up + 22.0 * down;
                head.x = 8.0 - 22.0 * up + 16.0 * down;
            }
            Some(Act::Fermata) => {
                let up = tr(n.u, &[(0.0, 0.0), (0.45, 1.0), (1.84, 1.0), (1.97, 0.0)]);
                let out = tr(n.u, &[(1.84, 0.0), (1.97, 1.0), (2.4, 1.0), (2.8, 0.0)]);
                let held =
                    0.03 * (n.u * 44.0).sin() * tr(n.u, &[(0.5, 0.0), (1.8, 1.0), (1.86, 0.0)]);
                for (h, s) in hands.iter_mut().zip([1.0f32, -1.0]) {
                    *h = h
                        .lerp(v(s * 0.92, 1.30 + held, 0.12), up)
                        .lerp(v(s * 1.05, 0.40, 0.45), out);
                }
                stick = stick.lerp(v(-160.0, 0.0, -30.0), up);
                b.x += -17.0 * up + 16.0 * out;
                head.x = 8.0 - 30.0 * up;
            }
            Some(Act::Baton) => {
                let back = tr(n.u, &[(0.0, 0.0), (0.42, 1.0), (0.56, 1.0), (0.65, 0.0)]);
                let out = tr(n.u, &[(0.56, 0.0), (0.65, 1.0), (0.85, 1.0), (1.2, 0.0)]);
                hands[1] = hands[1]
                    .lerp(v(-0.55, 0.85, -0.35), back)
                    .lerp(v(-0.12, 0.58, 1.10), out);
                stick = stick.lerp(v(-90.0, 0.0, 0.0), (back + out).min(1.0));
                b.y = -30.0 * back + 24.0 * out;
                b.x += 12.0 * out;
            }
            Some(Act::Voices) => {
                let low = tr(n.u, &[(0.0, 0.0), (0.4, 1.0), (0.7, 1.0), (1.1, 0.0)]);
                let up = tr(n.u, &[(0.6, 0.0), (1.10, 1.0), (1.4, 1.0), (1.8, 0.0)]);
                for (h, s) in hands.iter_mut().zip([1.0f32, -1.0]) {
                    *h = h
                        .lerp(v(s * 0.60, -0.10, 0.62), low)
                        .lerp(v(s * 0.70, 1.28, 0.50), up);
                }
                b.x += 14.0 * low - 14.0 * up;
                head.x = 20.0 * low - 16.0 * up;
            }
            Some(Act::Stagger | Act::Kneel) => {
                // his beat is broken: he hangs over the board
                let k = tr(n.u, &[(0.0, 0.0), (0.3, 1.0)]);
                for (h, s) in hands.iter_mut().zip([1.0f32, -1.0]) {
                    *h = h.lerp(v(s * 0.34, -0.30, 0.52), k);
                }
                b.x += 44.0 * k;
                head.x = 34.0 * k;
            }
            _ => {}
        }
        let rattle = 0.010 * g * (self.dist * 40.0).sin();
        let cart = at(
            v(0.0, 1.05 + rattle, 0.0),
            e(1.5 * g * (self.dist * 23.0).sin(), 0.0, 0.0),
        );
        self.at[0] = Some(cart);
        for i in 0..4 {
            let (x, z) = ([0.40, -0.40][i % 2], [0.27, -0.27][i / 2]);
            let roll = e(
                self.dist * self.stride(n.speed) / 0.19 / DEG % 360.0,
                0.0,
                0.0,
            );
            self.at[1 + i] = Some(at(v(x, 0.19, z), roll));
        }
        let hip = v(0.0, 1.05, -0.20);
        let root = at(hip, e(b.x, b.y, b.z)) * at(v(0.0, 0.0, 0.20), Basis::IDENTITY);
        self.at[5] = Some(root);
        self.at[6] = Some(root * at(v(0.0, 0.90, -0.10), e(head.x - b.x * 0.5, head.y, head.z)));
        let mut grip = root.origin;
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let to = root * (hands[i] + v(0.0, 0.0, -0.05));
            let (a, k): Arm = limb(
                root * v(s * 0.15, 0.68, -0.14),
                to,
                (0.50, 0.56),
                root.basis * v(s * 1.0, -0.6, -0.5),
            );
            self.at[7 + i * 2] = Some(a);
            self.at[8 + i * 2] = Some(k);
            if i == 1 {
                grip = k * v(0.0, -0.55, 0.02);
            }
        }
        self.at[11] = Some(at(grip, root.basis * e(stick.x, stick.y, stick.z)));
        self.known(
            hip,
            root * v(0.0, 0.45, -0.1),
            root * v(0.0, 1.0, -0.1),
            grip,
        );
        self.shocked(n, 0.0, 0.3);
    }

    // --- Candle ----------------------------------------------------------------------------------------------------------------------------------------------------
    pub(super) fn candle(&mut self, n: &Now) {
        let f = (n.t * 11.0 + self.seed * 20.0).sin() * 0.5 + (n.t * 17.3).sin() * 0.5;
        self.at[0] = Some(at(V3::ZERO, e(0.0, 40.0 * (self.seed - 0.5), 0.0)));
        self.at[1] = Some(at(
            v(0.0, 0.62, 0.0),
            e(4.0 * f, 0.0, 6.0 * f) * Basis::from_scale(v(1.0, 1.0 + 0.16 * f, 1.0)),
        ));
        let p = v(0.0, 0.5, 0.0);
        self.known(v(0.0, 0.2, 0.0), p, v(0.0, 0.8, 0.0), p);
    }
}
