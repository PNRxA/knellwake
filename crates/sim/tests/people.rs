//! People who talk, wayside tables, fires that have to be lit, and what is given for certain.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn place() -> Table {
    let text = r#"{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
        "walk": [ { "poly": [[0,-14],[90,-14],[90,14],[0,14]] } ],
        "waypoints": [ { "key": "in", "at": [2, 0] }, { "key": "lamp", "at": [32, 0], "after": ["lamp"] } ],
        "events": [ { "key": "lamp", "name": "act1/shrine_1", "text": "act1/light_it", "points": [[30, 0]], "radius": 2, "hold": 1, "keep": 999, "story": true, "gives": "hood" }, { "key": "book", "name": "act1/book", "text": "act1/book_do", "options": ["act1/book_keep", "act1/book_burn"], "points": [[32, -2]], "radius": 2, "keep": 9, "story": true, "choose": 2 } ],
        "people": [
            { "who": "osk", "at": [28, 3], "says": [ { "text": "act1/osk_meets" }, { "text": "act1/osk_lit_1", "after": ["lamp"] }, { "text": "act1/osk_fell", "after": ["lamp"], "fallen": true } ] },
            { "who": "osk", "at": [60, 3], "after": ["lamp"], "says": [ { "text": "act1/osk_bowl", "hint": "act1/hint_pour" } ] },
            { "who": "dog", "at": [10, 3], "until": ["lamp"], "says": [ { "text": "act1/dog_1" } ] },
            { "who": "monk", "at": [32, -4], "until": ["book=2"], "says": [ { "text": "act1/monk_book" }, { "text": "act1/osk_kept", "after": ["book=1"] } ] } ],
        "hums": [ { "at": [45, 0], "radius": 5, "charge": 60, "until": ["pack"] } ],
        "groups": [ { "key": "pack", "zone": [75, 0, 5], "rest": [70, 0], "pack": true, "waves": [[ { "foe": "gaunt", "at": [75, 0] } ]] } ] }"#;
    let mut t = Table::with(Content::alone(text).unwrap(), 3);
    t.world.open_ways(&[(99, 1)]);
    let id = t.join("Ada");
    t.world.handle(id, ClientMsg::Travel { area: 99, way: 0 });
    t.players[0].passive = true;
    t.run(0.3, |_| false);
    t
}

/// Who is there for somebody at `x`, and the key of what they say.
fn here(t: &Table, x: f32) -> Vec<(String, f32, String)> {
    let all = t.players[0].mirror.people(&t.content, v2(x, 0.0));
    let one = |(p, s): (&PersonDef, Option<&SayDef>)| {
        let text = s.map(|s| s.text.clone()).unwrap_or_default();
        (p.who.clone(), p.at.x, text)
    };
    all.into_iter().map(one).collect()
}

fn stand(t: &mut Table, x: f32, secs: f32) {
    t.players[0].hero.pos = v2(x, 0.0);
    t.run(secs, |_| false);
}

#[test]
fn people_say_what_is_due_and_are_never_in_two_places() {
    let mut t = place();
    let says = |t: &Table, x: f32, who: &str| here(t, x).into_iter().find(|h| h.0 == who);
    assert_eq!(says(&t, 28.0, "osk").unwrap().2, "act1/osk_meets");
    // (The other one is not there yet, however near one is.)
    assert_eq!(says(&t, 60.0, "osk").unwrap().1, 28.0);
    assert!(says(&t, 10.0, "dog").is_some());
    stand(&mut t, 30.0, 2.0);
    assert_eq!(says(&t, 28.0, "osk").unwrap().2, "act1/osk_lit_1");
    assert_eq!(says(&t, 60.0, "osk").unwrap().2, "act1/osk_bowl");
    assert!(says(&t, 60.0, "dog").is_none(), "the dog is gone");
    assert_eq!(here(&t, 60.0).iter().filter(|h| h.0 == "osk").count(), 1);
    let said = t.content.said("act1/osk_bowl").unwrap();
    assert!(said.who == "Brother Osk" && !said.text.is_empty());
    // Words of older areas stand for themselves.
    assert_eq!(t.content.words("The Mute Bell"), "The Mute Bell");
}

#[test]
fn whoever_falls_gets_up_at_the_last_fire_that_burns() {
    let mut t = place();
    let falls = |t: &mut Table| {
        t.world.handle(PlayerId(0), ClientMsg::Downed);
        t.players[0].hero.downed = true;
        assert!(t.run(6.0, |t| !t.players[0].hero.downed));
        t.players[0].hero.pos.x
    };
    // The lamp does not burn yet: being near it is not enough.
    stand(&mut t, 32.0, 0.1);
    t.players[0].hero.pos = v2(36.0, 0.0);
    assert!(falls(&mut t) < 4.0);
    stand(&mut t, 30.0, 2.0);
    // It gives a hood for certain, to be seen on one's head at once.
    let hoods = t.players[0].found.iter().filter(|i| {
        let d = loot::describe(&t.content.loot, i).unwrap();
        d.slot == Slot::Hood && i.rarity >= 1
    });
    assert_eq!(hoods.count(), 1);
    // Whatever it gives is marked as a reward: no rule sells it.
    let told = t.players[0].heard.iter().filter_map(|m| match m {
        ServerMsg::Loot { gift, .. } => Some(*gift),
        _ => None,
    });
    let told: Vec<bool> = told.collect();
    assert!(!told.is_empty() && told.iter().all(|gift| *gift));
    stand(&mut t, 50.0, 0.3);
    assert!((falls(&mut t) - 32.0).abs() < 2.0);
    let says = here(&t, 30.0);
    assert_eq!(says[0].2, "act1/osk_fell");
}

#[test]
fn a_wayside_table_fills_ours_until_it_is_no_longer_needed() {
    let mut t = place();
    stand(&mut t, 38.0, 1.0);
    assert!(t.players[0].hero.bowl < 20.0);
    stand(&mut t, 44.0, 2.0);
    assert!(t.players[0].hero.bowl >= 100.0);
    t.players[0].hero.bowl = 0.0;
    t.players[0].hero.pos = v2(66.0, 0.0);
    assert!(t.run(3.0, |t| t.world.foes(99).len() == 1));
    let id = t.world.foes(99)[0].id;
    let hit = ClientMsg::Hit {
        enemy: id,
        source: 0,
        damage: 5000,
        stagger: 1,
        crit: false,
        dir: Angle(0),
        push: 0,
    };
    t.world.handle(PlayerId(0), hit);
    assert!(t.run(2.0, |t| t.players[0].mirror.area.cleared == 1));
    stand(&mut t, 44.0, 1.0);
    assert!(t.players[0].hero.bowl < 20.0);
}

/// The room above the gate: no enemies, a way in and out, and whoever has been met moves in.
#[test]
fn the_gatehouse_is_a_place_to_rest() {
    let text = include_str!("../../../godot/data/gatehouse.json");
    let c = Content::with_area(text).unwrap();
    let a = c.area_by_key("gatehouse").unwrap();
    assert!(a.def.groups.is_empty() && a.def.exits.len() >= 2);
    let mut t = Table::with(c.clone(), 3);
    t.world.open_ways(&[(a.def.id, 1)]);
    let id = t.join("Ada");
    t.world.handle(
        id,
        ClientMsg::Travel {
            area: a.def.id,
            way: 0,
        },
    );
    t.players[0].passive = true;
    t.run(3.0, |_| false);
    let p = &t.players[0];
    assert_eq!(p.mirror.area.area, a.def.id);
    assert!(p.hero.at_ease(&p.mirror), "{:?}", p.mirror.foes.len());
    // At first there is only Osk. (The others come with the story of areas before.)
    let who = |t: &Table| {
        let all = t.players[0]
            .mirror
            .people(&t.content, t.players[0].hero.pos);
        all.iter().map(|p| p.0.who.clone()).collect::<Vec<_>>()
    };
    assert_eq!(who(&t), ["osk"]);
    // The lane is behind them, and nothing else yet.
    assert_eq!(t.players[0].mirror.behind(&c, 1), 1);
    // Nobody stands on a way out or in the furniture, and each can be talked to.
    for p in &a.def.people {
        let room = a.ground.clearance(p.at, u32::MAX);
        assert!(room > 0.3, "{} stands in something: {room}", p.who);
        let near = |e: &ExitDef| v2(e.at[0], e.at[1]).dist(p.at) < e.at[2] + 1.0;
        assert!(!a.def.exits.iter().any(near), "{}", p.who);
        assert!(p.does.is_empty() || ["smith", "stash"].contains(&p.does.as_str()));
    }
}

#[test]
fn people_know_what_was_answered() {
    for option in [0, 1] {
        let mut t = place();
        stand(&mut t, 32.0, 0.3);
        t.world
            .handle(PlayerId(0), ClientMsg::Choose { event: 1, option });
        t.run(0.5, |_| false);
        let monk = here(&t, 32.0).into_iter().find(|h| h.0 == "monk");
        match option {
            0 => assert_eq!(monk.unwrap().2, "act1/osk_kept"),
            _ => assert!(monk.is_none()),
        }
    }
}

/// Whoever wins against the first one in iron without the bowl hears what Osk thinks of it; whoever
/// has used it does not.
#[test]
fn osk_notices_whether_one_has_used_the_bowl() {
    let text = include_str!("../../../godot/data/lych_lane.json");
    for poured in [false, true] {
        let c = Content::alone(text).unwrap();
        let mut t = Table::with(c.clone(), 5);
        t.world.open_ways(&[(10, 1)]);
        let id = t.join("Ada");
        t.world.handle(id, ClientMsg::Travel { area: 10, way: 0 });
        t.players[0].passive = true;
        let a = &c.areas[0].def;
        let point = |key: &str| a.events[a.event(key).unwrap()].points[0];
        let at = |t: &mut Table, p: V2, secs: f32| {
            for _ in 0..(secs * 4.0) as u32 {
                let h = &mut t.players[0].hero;
                (h.pos, h.hp) = (p, 9999.0);
                t.run(0.25, |_| false);
            }
        };
        at(&mut t, point("shrine_1"), 5.0);
        let iron = a.groups.iter().find(|g| g.key == "iron").unwrap();
        let there = iron.waves[0][0].at;
        at(&mut t, there + v2(-3.0, 0.0), 1.0);
        let says = |t: &Table| {
            let all = t.players[0].mirror.people(&t.content, there);
            let osk = all.into_iter().find(|p| p.0.who == "osk").unwrap();
            osk.1.unwrap().text.clone()
        };
        assert_eq!(says(&t), "act1/osk_bowl");
        if poured {
            let ring = ClientMsg::Pour {
                pos: point("way_table").into(),
                radius: 96,
                damage: 1,
                crack: 90,
                small: false,
            };
            t.world.handle(id, ring);
        }
        let foes = t.world.foes(10).iter();
        let foes: Vec<_> = foes
            .filter(|f| f.pos.dist(there) < 9.0)
            .map(|f| f.id)
            .collect();
        for enemy in foes {
            for _ in 0..3 {
                let hit = ClientMsg::Hit {
                    enemy,
                    source: 0,
                    damage: 9000,
                    stagger: 1,
                    crit: false,
                    dir: Angle(0),
                    push: 0,
                };
                t.world.handle(id, hit);
            }
        }
        t.run(1.0, |_| false);
        let now = if poured {
            "act1/osk_bowl_poured"
        } else {
            "act1/osk_bowl_without"
        };
        assert_eq!(says(&t), now);
        let said = &c.said(now).unwrap().text;
        assert!(!said.is_empty());
    }
}

/// An inn is mended as far as the host has come, for everybody who is there: also for a guest who
/// is much farther in their own story, or has never been anywhere.
#[test]
fn a_guest_sees_the_hosts_inn() {
    let c = Content::everything().unwrap();
    let ways = |keys: &[&str]| -> Vec<(u8, u32)> {
        let all = keys.iter().map(|k| (c.area_by_key(k).unwrap().def.id, 1));
        all.collect()
    };
    let inn = c.area_by_key("rowan_inn").unwrap().def.id;
    let mut t = Table::with(c.clone(), 3);
    t.world.open_ways(&ways(&[
        "lych_lane",
        "high_table",
        "drove_road",
        "rowan_inn",
    ]));
    for (n, been) in [
        ("Ada", ways(&["rowan_inn"])),
        ("Bryn", ways(&["rowan_inn", "rowanfall", "saltmere"])),
        ("Cass", vec![]),
    ] {
        let id = t.join(n);
        let hero = &mut t.players.last_mut().unwrap().hero;
        for (area, bits) in been {
            hero.save.been_at(area, bits);
        }
        t.world.handle(id, ClientMsg::Travel { area: inn, way: 0 });
        t.players.last_mut().unwrap().passive = true;
    }
    t.run(1.5, |_| false);
    let steps = |t: &Table, act| -> Vec<usize> {
        t.players.iter().map(|p| p.mirror.behind(&c, act)).collect()
    };
    for p in &t.players {
        assert_eq!(p.mirror.area.area, inn);
    }
    assert_eq!(steps(&t, 2), [1, 1, 1]);
    // The host comes farther, and it is mended for all.
    t.world.open_ways(&ways(&["orchards"]));
    t.run(1.5, |_| false);
    assert_eq!(steps(&t, 2), [2, 2, 2]);
}
