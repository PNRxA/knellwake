//! Things that break: how each of them stands, leans when it has been struck, flies apart, and what is left of it on the
//! ground. The game says what has happened ([`super::area::Area::broke`]); nothing here decides anything.
//!
//! Cheap when there are many: what stands is one mesh, what is left is one flat mesh in its place, and the bits that fly are
//! among those of [`Fx::toss`], of which there are never more than so many.

use godot::prelude::*;

use super::fx::Fx;

type V3 = Vector3;

/// How long something heavy takes to fall over. (`fall.secs` in `breaks.json`.)
pub const TIPS: f32 = 0.3;

/// What it is made of: what is left lying (one of these), the bits that fly (mesh, how many), how much dust, how much it
/// shakes the picture for whoever struck it, and the sound. All of it is made by `tools/artgen/loose.py`.
pub struct Stuff {
    pub wrecks: &'static [&'static str],
    pub bits: &'static [(&'static str, usize)],
    pub dust: usize,
    pub shake: f32,
    pub sound: &'static str,
}

/// By kind (`breaks.json`).
pub fn stuff(kind: &str) -> Stuff {
    const WOOD: &str = "lo_bit_plank";
    const CLAY: &str = "lo_bit_shard";
    const RAG: &str = "lo_bit_rag";
    type Bits = &'static [(&'static str, usize)];
    let (wrecks, bits, dust, shake, sound): (&'static [&'static str], Bits, _, _, _) = match kind {
        "jar" => (
            &["lo_w_clay_a", "lo_w_clay_b"],
            &[(CLAY, 7)],
            3,
            0.05,
            "thing/pot_break",
        ),
        "oil" => (&["lo_w_oil"], &[(CLAY, 6)], 2, 0.08, "break/oil"),
        "sack" => (
            &["lo_w_sack_a", "lo_w_sack_b"],
            &[(RAG, 4), ("br_bit_straw", 4)],
            6,
            0.04,
            "break/sack",
        ),
        "shrub" => (
            &["lo_w_leaf"],
            &[("br_bit_leaf", 7), ("br_bit_twig", 5)],
            1,
            0.03,
            "break/shrub",
        ),
        "hay" => (
            &["lo_w_straw"],
            &[("br_bit_straw", 12)],
            7,
            0.08,
            "thing/straw_search",
        ),
        "stone" => (&["lo_w_stone"], &[("rock", 5)], 5, 0.12, "break/stone"),
        "candles" => (
            &["lo_w_wax"],
            &[("br_bit_wax", 4)],
            1,
            0.05,
            "break/candles",
        ),
        "books" => (
            &["lo_w_books"],
            &[("loose_book", 3), ("loose_book_b", 3)],
            4,
            0.05,
            "hero/hit_cloth",
        ),
        "shelf" => (
            &["lo_w_books"],
            &[(WOOD, 5), ("loose_book", 4), ("loose_book_b", 3)],
            8,
            0.18,
            "break/heavy",
        ),
        "barrel" => (
            &["lo_w_barrel_a", "lo_w_barrel_b"],
            &[("stave", 7), ("hoop", 1)],
            4,
            0.12,
            "thing/barrel_burst",
        ),
        "stack" => (
            &["lo_w_stack"],
            &[(WOOD, 9), (RAG, 3)],
            9,
            0.2,
            "break/heavy",
        ),
        "cart" => (
            &["lo_w_cart"],
            &[(WOOD, 9), (RAG, 3)],
            9,
            0.2,
            "break/heavy",
        ),
        "stool" => (&["lo_w_stool"], &[(WOOD, 5)], 1, 0.05, "break/hurdle"),
        "cross" => (&["lo_w_cross"], &[(WOOD, 5)], 1, 0.05, "break/hurdle"),
        "fence" => (&["lo_w_fence"], &[(WOOD, 5)], 1, 0.05, "break/hurdle"),
        "table" => (&["lo_w_table"], &[(WOOD, 7)], 4, 0.09, "break/table"),
        "bed" => (&["lo_w_bed"], &[(WOOD, 7)], 4, 0.09, "break/crate"),
        "coffin" => (&["lo_w_coffin"], &[(WOOD, 7)], 4, 0.09, "break/crate"),
        // crate
        _ => (
            &["lo_w_crate_a", "lo_w_crate_b", "lo_w_crate_c"],
            &[(WOOD, 7)],
            4,
            0.09,
            "break/crate",
        ),
    };
    Stuff {
        wrecks,
        bits,
        dust,
        shake,
        sound,
    }
}

/// One of them.
pub struct Piece {
    pub kind: String,
    /// Which of the things of the area it is (`Things::all`).
    pub thing: usize,
    /// How it was put there.
    pub at: Transform3D,
    /// What will be left of it: told by where it stands, so that everybody sees the same.
    pub wreck: &'static str,
    /// Blows it still holds, as shown.
    pub left: u8,
    /// How far it leans by now.
    pub lean: Basis,
    /// It is falling over: which way, and for how long already.
    pub tips: Option<(V3, f32)>,
}

impl Piece {
    pub fn new(kind: &str, thing: usize, at: Transform3D) -> Self {
        let of = stuff(kind).wrecks;
        let (x, z) = ((at.origin.x * 3.0) as usize, (at.origin.z * 3.0) as usize);
        Self {
            kind: kind.into(),
            thing,
            at,
            wreck: of[(x + z * 5) % of.len()],
            left: u8::MAX,
            lean: Basis::IDENTITY,
            tips: None,
        }
    }

    /// The axis round which something leans towards `dir`.
    fn axis(dir: V3) -> V3 {
        V3::UP.cross(dir).try_normalized().unwrap_or(V3::RIGHT)
    }

    /// It has taken a blow and stands: it leans, a little lower than before, and stays so.
    pub fn struck(&mut self, dir: V3) -> Transform3D {
        self.lean = Basis::from_axis_angle(Self::axis(dir), 0.13) * self.lean;
        let sunk = Basis::from_scale(V3::new(1.0, 0.95, 1.0));
        Transform3D::new(self.lean * self.at.basis * sunk, self.at.origin)
    }

    /// `t` seconds after the last blow, for what falls over.
    pub fn tipping(&self, dir: V3, t: f32) -> Transform3D {
        // (In key drawings, like everything else that moves here.)
        let u = ((t / TIPS).clamp(0.0, 1.0) * 5.0).round() / 5.0;
        let turn = Basis::from_axis_angle(Self::axis(dir), u * u * 1.35);
        let by = dir * (0.55 * u) + V3::UP * (0.1 * u);
        Transform3D::new(turn * self.lean * self.at.basis, self.at.origin + by)
    }

    /// What is left lies the way it was struck.
    pub fn rests(&self, dir: V3) -> Transform3D {
        let far = if stuff(&self.kind).shake > 0.15 {
            0.7
        } else {
            0.12
        };
        let yaw = self.at.origin.x * 7.3 + self.at.origin.z * 3.1;
        // (What is long lies where it stood, and not across it.)
        let turn = match &*self.kind {
            "bed" | "coffin" | "table" | "fence" => self.at.basis.orthonormalized(),
            _ => Basis::from_axis_angle(V3::UP, yaw),
        };
        let big = if far > 0.5 { 1.35 } else { 1.0 };
        let b = turn * Basis::from_scale(V3::new(big, 1.0, big));
        Transform3D::new(b, self.at.origin + dir * far)
    }
}

/// Only struck: a few bits, a little dust.
pub fn chips(fx: &mut Fx, kind: &str, p: V3) {
    let s = stuff(kind);
    if let Some((mesh, _)) = s.bits.first() {
        fx.toss(mesh, p + V3::UP * 0.5, 2, 1.6, 2.6);
    }
    fx.dust(p + V3::UP * 0.3, 2, 0.4, 0.8, false);
}

/// It flies apart, most of it the way it was struck.
pub fn burst(fx: &mut Fx, kind: &str, p: V3, dir: V3) {
    let s = stuff(kind);
    for (mesh, n) in s.bits {
        fx.toss(mesh, p + V3::UP * 0.45 + dir * 0.25, *n, 2.7, 3.6);
    }
    fx.dust(p + V3::UP * 0.15, s.dust, 0.5, 1.3, s.dust > 6);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind of the game has its bits and its remains, and the files are there.
    #[test]
    fn everything_that_breaks_leaves_something() {
        let mesh = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/mesh/");
        let there = |m: &str| std::path::Path::new(&format!("{mesh}{m}.kmsh")).exists();
        let c = knell_sim::Content::game().unwrap();
        for k in &c.breaks.kinds {
            let s = stuff(&k.key);
            assert!(!s.wrecks.is_empty(), "{}", k.key);
            assert!(s.wrecks.iter().all(|w| there(w)), "{}", k.key);
            assert!(s.bits.iter().all(|b| there(b.0)), "{}", k.key);
            // (Together no more than a third of what may fly at once.)
            assert!(s.bits.iter().map(|b| b.1).sum::<usize>() <= 14, "{}", k.key);
            assert!(s.shake <= 0.2);
        }
        assert!((c.breaks.fall.secs - TIPS).abs() < 1e-3);
    }

    /// What was made by hand for act 1 is as broad and as high as what stood there before: what stops feet and what hides
    /// somebody is told by the game, and has to be true of what one sees.
    #[test]
    fn a_crooked_thing_is_as_large_as_the_straight_one() {
        use crate::view::assets::Raw;
        let gen_ = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/");
        // half its width, its height, half its depth
        let size = |m: &str| {
            let b = std::fs::read(format!("{gen_}mesh/{m}.kmsh")).unwrap();
            let all = Raw::parse(&b).unwrap().v;
            let most = |f: fn(&V3) -> f32| all.iter().map(f).fold(0.0, f32::max);
            [
                most(|v| v.x.abs()),
                most(|v| v.y),
                most(|v| v.z.abs()),
                all.len() as f32,
            ]
        };
        #[derive(serde::Deserialize)]
        struct Built {
            #[serde(default)]
            breaks: Vec<(String, f32, f32, f32, f32, String)>,
        }
        let c = knell_sim::Content::game().unwrap();
        let (mut off, mut sorts) = (vec![], std::collections::BTreeSet::new());
        for a in &c.areas {
            let path = format!("{gen_}area/{}/area.json", a.def.key);
            let Ok(text) = std::fs::read(path) else {
                continue;
            };
            let built: Built = serde_json::from_slice(&text).unwrap();
            let old = a.def.props.iter().filter(|p| p.breaks.is_some());
            let old: Vec<_> = old.collect();
            assert_eq!(old.len(), built.breaks.len(), "{}", a.def.key);
            for (p, b) in old.iter().zip(&built.breaks) {
                // (A plain box is left nowhere.)
                assert!(!b.0.starts_with("br_"), "{}: {}", a.def.key, b.0);
                if b.0.starts_with("lo_") {
                    sorts.insert((p.mesh.clone(), b.0.clone()));
                }
            }
        }
        for (was, is) in &sorts {
            let (a, b) = (size(was), size(is));
            if (0..3).any(|i| (a[i] - b[i]).abs() > 0.13) || b[3] > 6000.0 {
                off.push(format!("{was} {a:?}, {is} {b:?}"));
            }
        }
        assert!(off.is_empty(), "{}", off.join("\n"));
        assert!(sorts.len() > 40, "{}", sorts.len());
    }

    #[test]
    fn it_leans_away_from_whoever_strikes_it() {
        let mut p = Piece::new("cart", 0, Transform3D::IDENTITY);
        let east = V3::new(1.0, 0.0, 0.0);
        let top = |t: Transform3D| t * V3::UP;
        assert!(top(p.struck(east)).x > 0.05);
        assert!(top(p.struck(east)).x > 0.2);
        assert!(top(p.tipping(east, TIPS)).x > 1.0);
        assert!(p.rests(east).origin.x > 0.5);
    }
}
