//! Names that are written into a warden's file, and what they are called today: areas, steps of the story, texts of the diary.
//!
//! Things, relics, nodes, skills, areas of waypoints and groups are kept by number and need nothing of this. Whoever renames
//! an area, an event with `story` or a text adds it here and raises [`SAVE_VERSION`](crate::SAVE_VERSION). Never take anything
//! out: old files stay old.

use std::borrow::Cow;

/// Old, new. `area/event`, `act/text`, or only an area: then it counts for all that is in it.
pub const RENAMED: &[(&str, &str)] = &[
    ("belfry_court", "high_table"),
    ("belfry_court/frames", "high_table/trestles"),
    ("lych_lane/way_bell", "lych_lane/way_table"),
    ("cloister/mute_bell", "cloister/dry_cup"),
    ("undercroft/rope", "undercroft/hoist"),
    ("threshing_hill/clapper", "threshing_hill/cup"),
    ("act1/osk_bell", "act1/osk_bowl"),
    ("act1/osk_bell_rang", "act1/osk_bowl_poured"),
    ("act1/osk_bell_without", "act1/osk_bowl_without"),
    ("act1/way_bell", "act1/way_table"),
    ("act1/hint_toll", "act1/hint_pour"),
    ("act1/mute_bell", "act1/dry_cup"),
    ("act1/mute_bell_do", "act1/dry_cup_do"),
    ("act1/rope", "act1/hoist"),
    ("act1/rope_do", "act1/hoist_do"),
    ("act1/osk_belfry", "act1/osk_high_table"),
    ("act1/frames", "act1/trestles"),
    ("act1/frames_do", "act1/trestles_do"),
    ("act1/be_1", "act1/ht_1"),
    ("act1/be_2", "act1/ht_2"),
    ("act1/be_3", "act1/ht_3"),
    ("act1/be_4", "act1/ht_4"),
    ("act2/clapper", "act2/cup"),
    ("act2/clapper_do", "act2/cup_do"),
    // The third act, since version 8 of the saves.
    ("bell_chapel", "low_chapel"),
    ("bell_chapel/ring", "low_chapel/table"),
    ("bell_chapel/clapper", "low_chapel/cup"),
    ("act3/ring", "act3/table"),
    ("act3/ring_do", "act3/table_do"),
    ("act3/wick_rung", "act3/wick_laid"),
    ("act3/clapper", "act3/cup"),
    ("act3/clapper_do", "act3/cup_do"),
];

/// What `name` is called today, with its tier in front if it had one (`1:area/event`).
pub fn name_now(name: &str) -> Cow<'_, str> {
    let (tier, key) = match name.split_once(':') {
        Some((t, k)) => (Some(t), k),
        None => (None, name),
    };
    let find = |k: &str| RENAMED.iter().find(|r| r.0 == k).map(|r| r.1);
    let new = find(key).map(str::to_owned).or_else(|| {
        let (area, rest) = key.split_once('/')?;
        Some(format!("{}/{rest}", find(area)?))
    });
    match (new, tier) {
        (Some(n), Some(t)) => format!("{t}:{n}").into(),
        (Some(n), None) => n.into(),
        (None, _) => name.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn each_name_has_one_new_one_and_no_other_has_it() {
        let old: BTreeSet<_> = RENAMED.iter().map(|r| r.0).collect();
        let new: BTreeSet<_> = RENAMED.iter().map(|r| r.1).collect();
        assert_eq!((old.len(), new.len()), (RENAMED.len(), RENAMED.len()));
        // (So it does not matter how often it is done.)
        assert!(old.is_disjoint(&new));
        for (old, new) in RENAMED {
            assert_eq!(name_now(old), *new);
            assert_eq!(name_now(new), *new);
        }
    }

    #[test]
    fn tiers_and_all_that_is_in_an_area_go_with_it() {
        for (old, new) in [
            ("belfry_court/novice", "high_table/novice"),
            ("1:belfry_court/novice", "1:high_table/novice"),
            ("3:belfry_court/frames", "3:high_table/trestles"),
            ("1:undercroft/rope", "1:undercroft/hoist"),
            ("almonry/iron", "almonry/iron"),
            ("2:almonry/iron", "2:almonry/iron"),
            ("act2/note_toll", "act2/note_toll"),
            ("rope", "rope"),
            ("", ""),
        ] {
            assert_eq!(name_now(old), new);
        }
    }
}
