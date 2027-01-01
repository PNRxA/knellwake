//! Things that break: by either side, for everybody, and never what is needed.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::geom::on_segment;
use knell_sim::*;

fn thing(kind: &str, x: f32, z: f32, more: &str) -> String {
    format!(r#"{{ "mesh": "x", "at": [{x}, {z}], "r": 0.4, "breaks": "{kind}"{more} }}"#)
}

/// An empty field with these things on it, Ada at its left end.
fn field(props: &[String]) -> Table {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
        "walk": [ {{ "poly": [[0,-12],[60,-12],[60,12],[0,12]] }} ], "groups": [],
        "waypoints": [ {{ "key": "in", "at": [2, 0] }} ], "props": [ {} ] }}"#,
        props.join(",")
    );
    let mut t = Table::with(Content::alone(&text).unwrap(), 3);
    t.world.open_ways(&[(99, 1)]);
    comes(&mut t, "Ada");
    t
}

fn comes(t: &mut Table, name: &str) -> usize {
    let id = t.join(name);
    t.world.handle(id, ClientMsg::Travel { area: 99, way: 0 });
    let i = t.players.len() - 1;
    t.players[i].passive = true;
    t.run(0.3, |_| false);
    i
}

fn put(t: &mut Table, x: f32, z: f32) {
    t.players[0].hero.pos = v2(x, z);
    t.run(0.2, |_| false);
}

fn acts(t: &mut Table, secs: f32, input: Input) {
    let end = t.time + secs;
    while t.time < end {
        t.players[0].input = Some(input);
        t.frame();
    }
}

fn broken(t: &Table, player: usize, thing: u8) -> bool {
    t.players[player].mirror.broken.has(thing)
}

/// The room at a place, as a player has it.
fn room(t: &Table, player: usize, p: V2) -> f32 {
    let p_ = &t.players[player];
    let g = &t.content.areas[0].ground;
    g.clearance(p, p_.hero.ways(&p_.mirror))
}

#[test]
fn a_blow_bursts_what_is_light_and_two_what_is_not() {
    let mut t = field(&[thing("jar", 20.0, 0.0, ""), thing("table", 20.0, 6.0, "")]);
    assert!(room(&t, 0, v2(20.0, 0.0)) < 0.0, "it stands");
    put(&mut t, 18.6, 0.0);
    let cut = |z: f32| Input {
        aim: v2(20.0, z),
        attack: true,
        ..Default::default()
    };
    acts(&mut t, 0.2, cut(0.0));
    // (Before the world has said a word about it.)
    assert!(room(&t, 0, v2(20.0, 0.0)) > 2.0, "out of the way at once");
    t.run(0.4, |_| false);
    assert!(broken(&t, 0, 0) && !broken(&t, 0, 1));
    let g = &t.content.areas[0].ground;
    let m = &t.players[0].mirror;
    assert!(g.sees(v2(18.0, 0.0), v2(22.0, 0.0), m.open()), "nor shots");

    put(&mut t, 18.6, 6.0);
    t.run(1.0, |_| false);
    acts(&mut t, 0.2, cut(6.0));
    t.run(0.5, |_| false);
    assert!(!broken(&t, 0, 1), "a table holds a light blow");
    assert_eq!(t.players[0].mirror.took(1), 1);
    acts(&mut t, 1.0, cut(6.0));
    t.run(0.3, |_| false);
    assert!(broken(&t, 0, 1));
}

/// As far as two thirds of it, all around; a splash does it, too.
#[test]
fn a_pouring_bursts_what_is_light() {
    let mut t = field(&[
        thing("jar", 20.0, 0.0, ""),
        thing("jar", 20.0, 5.0, ""),
        thing("jar", 27.0, 0.0, ""),
    ]);
    put(&mut t, 18.0, 2.0);
    t.players[0].hero.bowl = 100.0;
    let pour = Input {
        aim: v2(20.0, 2.0),
        pour: true,
        ..Default::default()
    };
    acts(&mut t, 0.1, pour);
    t.run(1.0, |_| false);
    assert!(t.players[0].hero.bowl < 100.0, "it was emptied");
    assert!(broken(&t, 0, 0) && broken(&t, 0, 1) && !broken(&t, 0, 2));
}

#[test]
fn a_dodge_goes_through_what_is_light() {
    for (kind, through) in [("crate", true), ("barrel", false)] {
        let mut t = field(&[thing(kind, 20.0, 0.0, "")]);
        put(&mut t, 18.5, 0.0);
        let roll = Input {
            go: v2(1.0, 0.0),
            dodge: true,
            ..Default::default()
        };
        t.players[0].input = Some(roll);
        t.frame();
        t.run(0.6, |_| false);
        assert_eq!(broken(&t, 0, 0), through, "{kind}");
        let x = t.players[0].hero.pos.x;
        assert_eq!(x > 21.5, through, "{kind}: {x}");
    }
}

#[test]
fn a_shot_bursts_what_is_light_and_is_held_by_what_is_not() {
    let things = [
        thing("jar", 16.0, 0.0, ""),
        thing("jar", 18.0, 0.0, ""),
        thing("cart", 20.0, 0.0, ""),
        thing("jar", 22.0, 0.0, ""),
    ];
    let mut t = field(&things);
    put(&mut t, 13.0, 0.0);
    let shoot = Input {
        aim: v2(25.0, 0.0),
        skill: Some(1),
        ..Default::default()
    };
    t.players[0].input = Some(shoot);
    t.frame();
    t.run(1.2, |_| false);
    let all: Vec<bool> = (0..4).map(|i| broken(&t, 0, i)).collect();
    assert_eq!(all, [true, true, false, false]);
}

/// The skills one can choose from, those that strike whoever stands there: a jar 1.6 m away does not hold.
#[test]
fn every_skill_that_strikes_bursts_what_is_light() {
    for (id, way) in [
        (1, 0),
        (1, 2),
        (2, 0),
        (2, 3),
        (3, 0),
        (3, 2),
        (4, 1),
        (8, 0),
        (8, 1),
    ] {
        let mut t = field(&[thing("jar", 20.0, 0.0, "")]);
        t.run(8.0, |_| false);
        {
            let p = &mut t.players[0];
            p.hero.save.sheet.level = 20;
            p.hero.put_skill(&p.mirror, 0, id).unwrap();
            p.hero.choose_way(&p.mirror, id, way).unwrap();
        }
        put(&mut t, 18.4, 0.0);
        t.run(16.0, |_| false);
        let skill = Input {
            aim: v2(20.0, 0.0),
            skill: Some(0),
            keep: [true, false, false, false],
            ..Default::default()
        };
        t.players[0].input = Some(skill);
        t.frame();
        let held = Input {
            skill: None,
            ..skill
        };
        acts(&mut t, 0.6, held);
        t.run(2.5, |_| false);
        assert!(broken(&t, 0, 0), "skill {id}, variant {way}");
    }
}

#[test]
fn enemies_burst_it_too() {
    // A blow aimed at somebody behind the jar; a leap or a charge goes through everything.
    for (foe, kind) in [
        ("gaunt", "jar"),
        ("penitent", "crate"),
        ("pallbearer", "cart"),
    ] {
        let mut things = vec![];
        // (Half a ring round whoever stands there; they come from the open side.)
        for k in 0..5 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            things.push(thing(
                kind,
                30.0 + 1.35 * a.cos(),
                1.35 * a.sin(),
                r#", "scale": 1"#,
            ));
        }
        let mut t = field(&things);
        put(&mut t, 30.0, 0.0);
        for x in [28.0, 32.0] {
            t.world.put(99, foe, v2(x, -4.0)).unwrap();
        }
        let done = t.run(25.0, |t| {
            t.players[0].mirror.broken.count() > 0 || t.players[0].hero.downed
        });
        assert!(done, "{foe} never strikes a {kind}");
        let n = t.players[0].mirror.broken.count();
        assert!(n > 0, "{foe}: went down behind a whole {kind}");
        let by = t.players[0].heard.iter().any(|m| {
            matches!(
                m,
                ServerMsg::Broke {
                    by: None,
                    left: 0,
                    ..
                }
            )
        });
        assert!(by, "nobody of ours has done it");
    }
}

#[test]
fn it_is_the_same_for_all_friends_also_for_those_who_come_later() {
    let things: Vec<String> = (0..20)
        .map(|i| {
            let kind = ["jar", "cart"][i % 2];
            thing(kind, 10.0 + 2.0 * i as f32, 5.0, "")
        })
        .collect();
    let mut t = field(&things);
    comes(&mut t, "Bryn");
    let smash = |t: &mut Table, thing: u8| {
        let m = ClientMsg::Smash {
            area: 99,
            thing,
            blows: 1,
            dir: Angle(0),
        };
        t.world.handle(PlayerId(0), m);
    };
    for i in [0, 1, 2, 9, 12] {
        smash(&mut t, i);
    }
    // (Out of reach, unknown, or of another place: nothing.)
    t.world.handle(
        PlayerId(0),
        ClientMsg::Smash {
            area: 98,
            thing: 4,
            blows: 1,
            dir: Angle(0),
        },
    );
    smash(&mut t, 200);
    t.run(0.4, |_| false);
    comes(&mut t, "Cass");
    for p in 0..3 {
        let m = &t.players[p].mirror;
        assert_eq!(m.broken.iter().collect::<Vec<_>>(), [0, 2, 12], "{p}");
        assert_eq!((m.took(1), m.took(9), m.took(3)), (1, 1, 0), "{p}");
        assert!(room(&t, p, v2(10.0, 5.0)) > 1.0, "{p}");
        assert!(room(&t, p, v2(12.0, 5.0)) < 0.0, "{p}");
    }
    // Whoever loses the world goes on with the same.
    let guest = &t.players[1];
    let (at, snap) = guest.mirror.last();
    let area = guest.mirror.area;
    let mut w = World::go_on(t.content.clone(), 9, at, area, &snap, (0, &[]));
    w.keep_broken(guest.mirror.broken);
    let mut n = Table::with(t.content.clone(), 9);
    n.world = w;
    n.join("Bryn");
    n.players[0].passive = true;
    n.run(0.3, |_| false);
    assert_eq!(n.players[0].mirror.broken, guest.mirror.broken);
}

#[test]
fn it_is_whole_again_only_when_the_place_begins_anew() {
    let mut t = field(&[thing("jar", 20.0, 0.0, "")]);
    let m = ClientMsg::Smash {
        area: 99,
        thing: 0,
        blows: 1,
        dir: Angle(0),
    };
    t.world.handle(PlayerId(0), m);
    t.run(20.0, |_| false);
    assert!(broken(&t, 0, 0));
    // Everybody is down: enemies come back, and so does this.
    t.players[0].hero.hp = 0.0;
    t.players[0].hero.downed = true;
    t.world.handle(PlayerId(0), ClientMsg::Downed);
    t.run(WIPE + 1.0, |_| false);
    assert!(!t.players[0].hero.downed && !broken(&t, 0, 0));
    assert!(room(&t, 0, v2(20.0, 0.0)) < 0.0);
}

#[test]
fn oil_burns_a_moment_later_and_hurts_both_sides() {
    let mut t = field(&[thing("oil", 20.0, 0.0, ""), thing("hay", 21.8, 0.0, "")]);
    let foe = t.world.put(99, "penitent", v2(20.5, 0.9)).unwrap();
    let hp = |t: &Table| {
        let f = t.world.foes(99).iter().find(|f| f.id == foe);
        f.map_or(0.0, |f| f.hp / f.hp_max)
    };
    put(&mut t, 19.2, -0.4);
    t.players[0].hero.hp = 100.0;
    let m = ClientMsg::Smash {
        area: 99,
        thing: 0,
        blows: 1,
        dir: Angle(0),
    };
    t.world.handle(PlayerId(0), m);
    let of_fire = |t: &Table| {
        let z = t.players[0].mirror.dangers.iter();
        z.filter(|d| matches!(d.zone.kind, ZoneKind::Thing(_)))
            .count()
    };
    t.run(0.35, |_| false);
    assert_eq!(of_fire(&t), 1, "one is warned");
    assert!(t.players[0].hero.hp >= 100.0, "and has time");
    // (Not in the way of its blows.)
    let mut before = hp(&t);
    let mut burnt = 0.0;
    t.run(1.6, |t| {
        t.players[0].hero.hp > 0.0 && {
            burnt += (before - hp(t)).max(0.0);
            before = hp(t);
            false
        }
    });
    assert!(t.players[0].hero.hp < 100.0, "it burns whoever stays");
    assert!(burnt > 0.04, "and enemies: {burnt}");
    assert!(broken(&t, 0, 1), "the hay has caught it");
    let left = t.players[0].hero.hp;
    t.run(5.0, |_| false);
    assert_eq!(of_fire(&t), 0, "for a moment only");
    put(&mut t, 20.0, 0.0);
    assert!(t.players[0].hero.hp > 0.0 || left > 0.0);
}

#[test]
fn something_heavy_falls_on_whoever_is_behind_it() {
    let mut t = field(&[thing("stack", 20.0, 0.0, "")]);
    let behind = t.world.put(99, "penitent", v2(21.4, 0.0)).unwrap();
    let before = t.world.put(99, "penitent", v2(18.4, 1.0)).unwrap();
    let hp = |t: &Table, id| {
        let f = t.world.foes(99).iter().find(|f| f.id == id);
        f.map_or(0.0, |f| f.hp)
    };
    let had = (hp(&t, behind), hp(&t, before));
    for _ in 0..2 {
        let m = ClientMsg::Smash {
            area: 99,
            thing: 0,
            blows: 1,
            dir: Angle::new(0.0),
        };
        t.world.handle(PlayerId(0), m);
    }
    t.run(0.5, |_| false);
    assert!(hp(&t, behind) < had.0 - 10.0, "{} {had:?}", hp(&t, behind));
    assert!(hp(&t, before) >= had.1);
    let ours = |m: &ServerMsg| matches!(m, ServerMsg::Hit { by, .. } if by.0 == 0);
    assert!(t.players[0].heard.iter().any(ours), "the number is ours");
}

/// What is in them, over many: for each of two their own, far less than enemies give.
#[test]
fn there_is_little_in_them() {
    let things: Vec<String> = (0..240)
        .map(|i| {
            let (x, z) = (i % 24, i / 24);
            thing("crate", 6.0 + 2.0 * x as f32, -10.0 + 2.0 * z as f32, "")
        })
        .collect();
    let mut t = field(&things);
    comes(&mut t, "Bryn");
    for p in &mut t.players {
        p.hero.save.flask = Some(Held { left: 0, part: 0.0 });
        p.hero.pos = v2(30.0, 11.0);
    }
    t.run(0.3, |_| false);
    for i in 0..240 {
        let m = ClientMsg::Smash {
            area: 99,
            thing: i,
            blows: 1,
            dir: Angle(0),
        };
        t.world.handle(PlayerId(0), m);
    }
    t.run(1.0, |_| false);
    assert_eq!(t.players[1].mirror.broken.count(), 240);
    for p in &t.players {
        let gold: u32 = p.hero.save.gold;
        let flask = p.hero.flask();
        let broth = f32::from(flask.left) + flask.part;
        println!(
            "of 240: {gold} gold, {broth:.2} draughts, {} things",
            p.found.len()
        );
        assert!((20..70).contains(&gold), "{gold}");
        assert!((0.8..3.0).contains(&broth), "{broth}");
        assert!(p.found.len() < 7);
    }
    assert_ne!(t.players[0].hero.save.gold, 0);
}

// ---- The areas of the game -----------------------------------------------------------------------

const ACT: [&str; 8] = [
    "gatehouse",
    "lych_lane",
    "almonry",
    "graveyard",
    "cloister",
    "scriptorium",
    "undercroft",
    "high_table",
];

/// Where one fights there is something to break; nowhere else than in act 1.
#[test]
fn there_is_something_to_break_where_one_fights() {
    let c = Content::game().unwrap();
    let mut kinds = std::collections::BTreeSet::new();
    for a in &c.areas {
        if !ACT.contains(&&*a.def.key) {
            assert!(a.things.is_empty(), "{}", a.def.key);
            continue;
        }
        assert!(a.things.len() >= 6, "{}", a.def.key);
        kinds.extend(a.things.iter().map(|t| t.kind));
        let near = |g: &GroupDef| {
            let m = v2(g.zone[0], g.zone[1]);
            a.things.iter().filter(|t| t.body.off(m) < 9.0).count()
        };
        let all: Vec<usize> = a.def.groups.iter().map(near).collect();
        println!(
            "{}: {} in all, at fights {all:?}",
            a.def.key,
            a.things.len()
        );
        let (few, n) = (all.iter().filter(|n| **n < 3).count(), all.len());
        assert!(
            few * 8 <= n,
            "{}: {few} of {n} fights with nothing",
            a.def.key
        );
    }
    assert_eq!(kinds.len(), c.breaks.kinds.len(), "every kind is somewhere");
}

/// Nothing that the story, an errand, a door, a way, a waystone or a find needs breaks; nor walls and houses, which are
/// no props at all.
#[test]
fn nothing_that_is_needed_breaks() {
    // What says something, leads somewhere or gives light, whatever stands near it.
    const NEVER: [&str; 26] = [
        "lantern",
        "brazier",
        "wayside_shrine",
        "wayside_table",
        "great_spit",
        "dry_cup",
        "trestle",
        "scaffold",
        "rope_lift",
        "choir_stall",
        "great_oven",
        "anvil",
        "hearth",
        "kettle",
        "hearse",
        "well",
        "tomb",
        "statue_a",
        "statue_b",
        "column",
        "vault_pillar",
        "coach_wreck",
        "dead_horse",
        "gibbet",
        "master_desk",
        "great_globe",
    ];
    let c = Content::game().unwrap();
    for a in c.areas.iter().filter(|a| !a.things.is_empty()) {
        let (k, d) = (&a.def.key, &a.def);
        let mut needed: Vec<(&str, V2, f32)> = vec![("start", d.start, 1.5)];
        needed.extend(d.waypoints.iter().map(|w| ("waystone", w.at, 1.8)));
        needed.extend(d.people.iter().map(|p| ("somebody", p.at, 0.9)));
        needed.extend(d.finds.iter().map(|f| ("a find", f.at, 0.6)));
        needed.extend(d.hums.iter().map(|h| ("what hums", h.at, 1.0)));
        for e in &d.events {
            needed.extend(e.points.iter().map(|p| ("an errand", *p, 1.5)));
            needed.extend(e.carry.iter().map(|x| ("where it is carried", x.to, 1.5)));
            needed.extend(e.lead.iter().map(|x| ("where they are led", x.to, 1.5)));
        }
        let doors = d.exits.iter().filter_map(|e| e.door);
        let gates = d.gates.iter().map(|g| g.wall).chain(doors);
        let gates: Vec<(V2, V2)> = gates.map(|w| (v2(w[0], w[1]), v2(w[2], w[3]))).collect();
        needed.extend(d.exits.iter().map(|e| ("a way", v2(e.at[0], e.at[1]), 1.5)));
        for t in &a.things {
            let p = &d.props[t.prop];
            assert!(!NEVER.contains(&&*p.mesh), "{k}: a {} breaks", p.mesh);
            for (what, at, far) in &needed {
                let off = t.body.off(*at);
                assert!(
                    off > *far,
                    "{k}: a {} at {:?}: {what}, {off:.1} m",
                    p.mesh,
                    p.at
                );
            }
            for (x, y) in &gates {
                let off = on_segment(p.at, *x, *y).dist(p.at);
                assert!(off > 1.5, "{k}: a {} at a door, {:?}", p.mesh, p.at);
            }
        }
    }
}

/// However much of it is broken or not: from everywhere one gets to everywhere, and nobody has to break anything.
#[test]
fn nobody_is_shut_in_by_it() {
    let c = Content::game().unwrap();
    for a in c.areas.iter().filter(|a| !a.things.is_empty()) {
        let (g, k) = (&a.ground, &a.def.key);
        let mut all = Broken::default();
        let mut some = Broken::default();
        for i in 0..a.things.len() {
            all.set(i as u8);
            if i % 3 != 0 {
                some.set(i as u8);
            }
        }
        let gates = u32::MAX;
        for broken in [Broken::default(), some, all] {
            let open = Open { gates, broken };
            let flow = g.flow(a.def.start, open, 4000.0);
            let mut lost = 0;
            for t in &a.things {
                for j in 0..12 {
                    let dir = V2::from_angle(j as f32 * std::f32::consts::TAU / 12.0);
                    let p = t.body.a + dir * (t.body.r + 0.42);
                    // (Whoever stands beside it, as near as one gets.)
                    if g.clearance(p, open) >= 0.38 && flow.next(p).is_none() {
                        lost += 1;
                    }
                }
            }
            assert!(lost == 0, "{k}: {lost} places nobody gets out of");
        }
    }
}

/// Somebody is pushed against every one of them from eight sides, and gets away again: with it whole, and once it is gone.
#[test]
fn nobody_gets_stuck_between_them() {
    let c = Content::game().unwrap();
    let r = c.hero.radius;
    for a in c.areas.iter().filter(|a| !a.things.is_empty()) {
        let g = &a.ground;
        let whole = Open::from(u32::MAX);
        for t in &a.things {
            for j in 0..8 {
                let dir = V2::from_angle(j as f32 * std::f32::consts::FRAC_PI_4);
                let from = t.body.middle() - dir * 2.2;
                if g.clearance(from, whole) < r {
                    continue;
                }
                let mut p = from;
                for _ in 0..40 {
                    p = g.slide(p, dir * 0.12, r, whole);
                }
                let room = g.clearance(p, whole);
                assert!(room > r - 0.13, "{}: inside at {p:?}: {room}", a.def.key);
                // Any one of sixteen ways leads a metre and a half away from there.
                let out = (0..16).any(|i| {
                    let d = V2::from_angle(i as f32 * std::f32::consts::TAU / 16.0);
                    let mut q = p;
                    for _ in 0..20 {
                        q = g.slide(q, d * 0.12, r, whole);
                    }
                    q.dist(p) > 1.5
                });
                assert!(out, "{}: stuck at {p:?}", a.def.key);
            }
        }
    }
}

/// What the others have to be told is small.
#[test]
fn it_is_small_on_the_wire() {
    let one = ServerMsg::Broke {
        at: u32::MAX,
        thing: 255,
        by: Some(PlayerId(7)),
        dir: Angle(255),
        left: 3,
    };
    assert!(encode(&one).unwrap().len() <= 13);
    let mut all = Broken::default();
    (0..=255).for_each(|i| all.set(i));
    let everything = ServerMsg::Rubble {
        broken: all.bytes(),
        cracked: (0..64).map(|i| (i, 1)).collect(),
    };
    assert!(encode(&everything).unwrap().len() < 240);
    assert_eq!(Broken::read(&all.bytes()), all);
    assert_eq!(Broken::default().bytes().len(), 0);
}
