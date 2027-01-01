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

/// The bowl is full before one reaches the one in iron, whichever way one comes.
#[test]
fn the_first_pouring_is_sure_to_come() {
    let c = lane();
    let a = c.area_by_key("lych_lane").unwrap();
    let iron = a.def.groups.iter().find(|g| g.key == "iron").unwrap();
    let hum = &a.def.hums[0];
    let at = iron.waves[0][0].at;
    // (Seconds at a run from the edge of the table's light to where a Pouring reaches him.)
    let way = hum.radius - hum.at.dist(at) - c.hero.pour.radius;
    let secs = way.max(0.0) / c.hero.speed;
    let full = secs * hum.charge;
    let sees = c.foes[c.foe_index("penitent").unwrap()].sight;
    assert!(way > 0.0 && full >= 100.0, "{way} m, {full} full");
    assert!(sees < 40.0);
    // One Pouring cracks him.
    let armour = c.foes[c.foe_index("penitent").unwrap()].armour;
    assert!(armour <= c.hero.pour.crack);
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

/// The crooked houses of the lane and of the Almonry: whoever runs or shoots against one ends at its wall, from whichever side, and gets away again.
#[test]
fn the_houses_of_the_lane_are_solid_and_hold_nobody() {
    solid(&lane(), "lych_lane", 20);
}

#[test]
fn the_houses_of_the_almonry_are_solid_and_hold_nobody() {
    let c = Content::with_area(include_str!("../../../godot/data/almonry.json")).unwrap();
    solid(&c, "almonry", 45);
}

fn solid(c: &Content, key: &str, least: usize) {
    let a = c.area_by_key(key).unwrap();
    let g = &a.ground;
    let home = g.flow(a.def.start, 0, 4000.0);
    let turned = |s: &&geom::Shape| matches!(s, geom::Shape::Poly(p) if p.len() == 4 && (p[0].z - p[1].z).abs() > 0.05);
    let houses: Vec<_> = a.def.block.iter().filter(turned).collect();
    assert!(houses.len() >= least, "{} walls", houses.len());
    for s in &houses {
        let (lo, hi) = s.bounds();
        let m = (lo + hi) * 0.5;
        for k in 0..48 {
            let d = V2::from_angle(k as f32 * std::f32::consts::TAU / 48.0);
            let from = m + d * 9.0;
            for (r, step) in [(0.4, 0.08), (0.7, 0.2)] {
                if g.clearance(from, 0) < r {
                    continue;
                }
                let mut p = from;
                for _ in 0..200 {
                    p = g.slide(p, (m - p).unit() * step, r, 0);
                    assert!(!s.contains(p), "in the wall at {p:?}");
                }
                // (Something else was in the way: this is about the houses.)
                let next = v2(p.x.clamp(lo.x, hi.x), p.z.clamp(lo.z, hi.z));
                if p.dist(next) > r + 0.3 {
                    continue;
                }
                // (Pressed into a corner, one still comes away.)
                let was = p;
                for _ in 0..150 {
                    p = g.slide(p, home.next(p).unwrap_or(V2::ZERO) * 0.1, r, 0);
                }
                let away = p.dist(was);
                assert!(away > 5.0, "stuck at {was:?}, {r} m: {away:.1}");
            }
            // What is shot at it ends at it.
            if g.air(from, 0) > 0.0 && !s.contains(from) {
                assert!(!g.sees(from, m, 0), "through the wall from {from:?}");
            }
        }
    }
}
