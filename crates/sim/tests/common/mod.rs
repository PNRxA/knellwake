//! What several tests need.
#![allow(dead_code, unused_imports)]

pub mod field;

use std::sync::Arc;

use knell_sim::Content;
pub use knell_sim::trial::*;

/// Four small areas with walls in known places, as the game had them once, with levels that come
/// quickly. For all that is about rules and not about the campaign.
pub fn courts() -> Arc<Content> {
    let mut c = Content::parse(
        [
            include_str!("../../../../godot/data/foes.json"),
            include_str!("../../../../godot/data/hero.json"),
            include_str!("../../../../godot/data/loot.json"),
            include_str!("../../../../godot/data/growth.json"),
        ],
        &[
            include_str!("../data/cloister.json"),
            include_str!("../data/rowanfall.json"),
            include_str!("../data/saltmere.json"),
            include_str!("../../../../godot/data/glasshouse.json"),
        ],
    )
    .expect("the content is tested");
    for a in &mut c.growth.acts {
        (a.released, a.whole) = (true, false);
    }
    for (a, level) in c.areas.iter_mut().zip([1, 5, 9, 13]) {
        a.def.level = level;
    }
    Arc::new(c)
}

/// A table in those four.
pub fn small(seed: u64) -> Table {
    Table::with(courts(), seed)
}

/// The four skills everybody had once, whatever the level.
pub fn four() -> knell_sim::Skills {
    knell_sim::Skills {
        slots: [1, 2, 3, 4],
        had: vec![1, 2, 3, 4],
        ..Default::default()
    }
}
