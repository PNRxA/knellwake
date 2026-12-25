//! The first minutes of the game: what somebody who has never played finds in the Lych Lane.

use knell_sim::*;

fn lane() -> std::sync::Arc<Content> {
    Content::with_area(include_str!("../../../godot/data/lych_lane.json")).unwrap()
}

#[test]
fn the_first_minute_is_a_blow_and_no_words() {
    let c = lane();
    let a = c.area_by_key("lych_lane").unwrap();
    let horse = &a.def.groups[0];
    let two = &horse.waves[0];
    assert!(two.len() == 1 && two[0].foe == "gaunt" && two[0].n == 2);
    // In sight at once, and nobody else that could come.
    let off = two[0].at.dist(a.def.start);
    assert!(
        off < 11.0 && a.ground.sees(a.def.start, two[0].at, 0),
        "{off}"
    );
    for g in a.def.groups.iter().skip(1) {
        let far = v2(g.zone[0], g.zone[1]).dist(a.def.start);
        assert!(far > 20.0, "{}: {far}", g.key);
    }
    for p in &a.def.people {
        assert!(p.at.dist(a.def.start) > 15.0, "{} talks too soon", p.who);
    }
}

/// The bell is full before one reaches the one in iron, whichever way one comes.
#[test]
fn the_first_toll_is_sure_to_come() {
    let c = lane();
    let a = c.area_by_key("lych_lane").unwrap();
    let iron = a.def.groups.iter().find(|g| g.key == "iron").unwrap();
    let hum = &a.def.hums[0];
    let at = iron.waves[0][0].at;
    // (Seconds at a run from the edge of the sound to where a Toll reaches him.)
    let way = hum.radius - hum.at.dist(at) - c.hero.toll.radius;
    let secs = way.max(0.0) / c.hero.speed;
    let full = secs * hum.charge;
    let sees = c.foes[c.foe_index("penitent").unwrap()].sight;
    assert!(way > 0.0 && full >= 100.0, "{way} m, {full} full");
    assert!(sees < 40.0);
    // One Toll cracks him.
    let armour = c.foes[c.foe_index("penitent").unwrap()].armour;
    assert!(armour <= c.hero.toll.crack);
}

/// Lines that are said with enemies near are two short sentences at most.
#[test]
fn nobody_makes_speeches() {
    let c = lane();
    let a = c.area_by_key("lych_lane").unwrap();
    let ends = |t: &str| {
        t.split_inclusive(['.', '?', '!'])
            .filter(|s| s.trim().len() > 1)
            .count()
    };
    for p in &a.def.people {
        let near = a
            .def
            .groups
            .iter()
            .any(|g| v2(g.zone[0], g.zone[1]).dist(p.at) < 14.0);
        for s in &p.says {
            let said = c.said(&s.text).expect("the content is checked");
            assert!(said.text.len() <= 190, "{}", s.text);
            assert!(!near || ends(&said.text) <= 2, "{}", s.text);
        }
    }
}
