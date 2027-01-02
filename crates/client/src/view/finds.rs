//! What one finds: which models stand for a chest, a pot, gold, a shrine or a note.

use knell_sim::FindKind;

/// The models of find number `i`, one beside the other: of each row the first there is. In act 1 chests and pots are
/// made by hand (`tools/artgen/ironwork.py`), as large as the others; the other acts keep those they have.
pub fn meshes(kind: FindKind, done: bool, act: u8, i: usize) -> &'static [&'static [&'static str]] {
    let by_hand = act == 1;
    match (kind, done) {
        (FindKind::Chest, false) if by_hand => &[&["lo_chest"]],
        (FindKind::Chest, true) if by_hand => &[&["lo_chest_open"]],
        // (Of those that stand together every second one is another: two sorts in one picture, not three.)
        (FindKind::Pot, false) if by_hand => match i % 4 {
            1 => &[&["lo_pot_b"]],
            3 => &[&["lo_pot_c"]],
            _ => &[&["lo_pot_a"]],
        },
        (FindKind::Chest, false) => &[&["find_chest", "coffin"]],
        (FindKind::Chest, true) => &[&["find_chest_open", "coffin_open"]],
        (FindKind::Pot, false) => &[&["find_pot", "cask"]],
        (FindKind::Gold, false) => &[&["find_gold", "offering"]],
        (FindKind::Pot | FindKind::Gold, true) => &[],
        (FindKind::Shrine, false) => &[&["wayside_shrine", "shrine"]],
        (FindKind::Shrine, true) => &[&["wayside_shrine", "shrine"], &["shrine_flames"]],
        (FindKind::Note, _) => &[&["find_note", "milestone"]],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::assets::Raw;

    /// Whoever knows a chest and a pot from act 2 knows them in act 1: each is there, closed and open, and as large.
    #[test]
    fn what_one_finds_in_act_one_is_as_large_as_elsewhere() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/mesh/");
        // half its width, its height, half its depth, its corners
        let size = |m: &str| {
            let all = Raw::parse(&std::fs::read(format!("{root}{m}.kmsh")).unwrap()).unwrap();
            let most =
                |f: fn(&godot::builtin::Vector3) -> f32| all.v.iter().map(f).fold(0., f32::max);
            [most(|v| v.x.abs()), most(|v| v.y), most(|v| v.z.abs())]
        };
        for (kind, done) in [
            (FindKind::Chest, false),
            (FindKind::Chest, true),
            (FindKind::Pot, false),
        ] {
            for i in 0..4 {
                let (new, old) = (
                    meshes(kind, done, 1, i)[0][0],
                    meshes(kind, done, 2, i)[0][0],
                );
                assert!(new.starts_with("lo_") && old.starts_with("find_"));
                let (a, b) = (size(new), size(old));
                assert!(
                    (0..3).all(|k| (a[k] - b[k]).abs() <= 0.13),
                    "{new} {a:?}, {old} {b:?}"
                );
            }
        }
        for kind in [FindKind::Gold, FindKind::Shrine, FindKind::Note] {
            assert_eq!(meshes(kind, false, 1, 0), meshes(kind, false, 2, 0));
        }
        assert!(meshes(FindKind::Pot, true, 1, 0).is_empty());
    }
}
