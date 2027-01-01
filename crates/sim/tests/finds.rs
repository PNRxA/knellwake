//! The open: things that lie around, packs that walk, sleep and come together.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn field(more: &str) -> Table {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
        "walk": [ {{ "poly": [[0,-12],[80,-12],[80,12],[0,12]] }} ],
        "waypoints": [ {{ "key": "in", "at": [2, 0] }} ], {more} }}"#
    );
    let mut t = Table::with(Content::alone(&text).unwrap(), 3);
    t.world.open_ways(&[(99, 1)]);
    for n in ["Ada", "Bryn"] {
        let id = t.join(n);
        t.world.handle(id, ClientMsg::Travel { area: 99, way: 0 });
    }
    for p in &mut t.players {
        p.passive = true;
    }
    t.run(0.3, |_| false);
    t
}

#[test]
fn what_lies_around_is_found_once_and_for_everybody_near() {
    let mut t = field(
        r#""groups": [], "finds": [ { "kind": "chest", "at": [10, 0] }, { "kind": "gold", "at": [14, 0] },
            { "kind": "shrine", "at": [18, 0] }, { "kind": "pot", "at": [22, 0] }, { "kind": "note", "at": [26, 0], "text": "x/y" } ]"#,
    );
    let to = |t: &mut Table, x: f32| {
        t.players[0].hero.pos = v2(x, 0.0);
        t.run(1.0, |_| false);
    };
    let had = [t.players[0].hero.save.gold, t.players[1].hero.save.gold];
    to(&mut t, 10.0);
    assert!(!t.players[0].found.is_empty() && !t.players[1].found.is_empty());
    assert!(t.players[0].hero.save.gold > had[0] && t.players[1].hero.save.gold > had[1]);
    let n = t.players[0].found.len();
    to(&mut t, 14.0);
    to(&mut t, 10.0);
    assert_eq!(t.players[0].found.len(), n, "only once");
    t.players[0].hero.hp = 20.0;
    t.players[1].hero.hp = 20.0;
    to(&mut t, 18.0);
    assert!(t.players[0].hero.hp > 60.0 && t.players[0].hero.bowl >= 100.0);
    assert!(t.players[1].hero.hp < 60.0, "too far away");
    // A pot wants a blow.
    to(&mut t, 22.0);
    assert!(!t.players[0].mirror.found.contains(&3));
    let p = &mut t.players[0];
    let strike = Input {
        attack: true,
        aim: v2(22.0, 1.0),
        ..Default::default()
    };
    for _ in 0..30 {
        for o in p.hero.step(FRAME, &strike, &mut p.mirror) {
            if let Out::Send(m) = o {
                t.world.handle(p.id, m);
            }
        }
        t.world.step(FRAME);
    }
    to(&mut t, 26.0);
    let all: Vec<u8> = t.players[0].mirror.found.iter().copied().collect();
    assert_eq!(all, [0, 1, 2, 3, 4]);
    // Whoever comes later knows what is open.
    t.join("Cass");
    t.run(0.3, |_| false);
    assert_eq!(t.players[2].mirror.found.len(), 5);
}

#[test]
fn a_pack_walks_its_round_until_it_sees_somebody() {
    let mut t = field(
        r#""groups": [ { "key": "round", "zone": [30, 0, 6], "rest": [2, 0], "side": true, "walks": [[30, -8], [44, -8], [30, -8]],
            "waves": [[{ "foe": "gaunt", "n": 4, "at": [30, -8], "within": 2 }]] } ]"#,
    );
    t.players[0].hero.pos = v2(26.0, 11.0);
    t.players[1].hero.pos = v2(2.0, 0.0);
    let middle = |t: &Table| {
        let all = t.world.foes(99);
        all.iter().fold(V2::ZERO, |m, f| m + f.pos) * (1.0 / all.len().max(1) as f32)
    };
    t.run(1.0, |t| !t.world.foes(99).is_empty());
    let from = middle(&t);
    let far = t.run(16.0, |t| middle(t).dist(from) > 8.0);
    assert!(far, "{from:?} {:?}", middle(&t));
    let foes = t.world.foes(99);
    assert!(foes.iter().all(|f| !f.awake && f.act == Act::Move));
    t.players[0].hero.pos = middle(&t) + v2(-4.0, 3.0);
    assert!(t.run(2.0, |t| t.world.foes(99).iter().all(|f| f.awake)));
}

/// Those who sleep can be passed at a distance at which others wake.
#[test]
fn one_can_go_round_those_who_sleep() {
    let wakes = |sight: f32| {
        let mut t = field(&format!(
            r#""groups": [ {{ "key": "nap", "zone": [30, 0, 7], "rest": [2, 0], "sight": {sight},
                "waves": [[{{ "foe": "gaunt", "n": 4, "at": [30, 0], "within": 1 }}]] }} ]"#
        ));
        t.players[0].hero.pos = v2(30.0, 7.0);
        t.run(2.0, |_| false);
        t.world.foes(99).iter().any(|f| f.awake)
    };
    assert!(wakes(1.0));
    assert!(!wakes(0.35));
}

/// In the open they gather first, and some go round: when the first blow comes most of them are
/// there, and not all on one side.
#[test]
fn a_pack_comes_together_and_from_more_than_one_side() {
    let first = |pack: bool| {
        let mut t = field(&format!(
            r#""groups": [ {{ "key": "p", "zone": [44, 0, 7], "rest": [2, 0], "pack": {pack},
                "waves": [[{{ "foe": "gaunt", "n": 7, "at": [46, 0], "within": 4 }}, {{ "foe": "mourner", "n": 3, "at": [47, 0], "within": 3 }}]] }} ]"#
        ));
        // (Near enough that they wake, wherever chance has laid the first of them.)
        let me = v2(33.0, 0.0);
        t.players[0].hero.pos = me;
        t.players[1].hero.pos = v2(2.0, 0.0);
        let blow = |t: &Table| {
            let heard = &t.players[0].heard;
            heard
                .iter()
                .any(|m| matches!(m, ServerMsg::Telegraph { .. }))
        };
        assert!(t.run(15.0, blow), "{pack}");
        let foes = t.world.foes(99);
        let near = foes.iter().filter(|f| f.pos.dist(me) < 9.5).count();
        let side = |s: f32| foes.iter().filter(|f| (f.pos.z - me.z) * s > 2.5).count();
        let behind = foes.iter().filter(|f| f.pos.x < me.x + 1.0).count();
        (near, side(1.0).min(side(-1.0)), behind)
    };
    let (near, side, behind) = first(true);
    assert!(
        near >= 7 && side >= 2 && behind >= 1,
        "{near} {side} {behind}"
    );
    println!(
        "with a plan {near} {side} {behind}, without {:?}",
        first(false)
    );
}

/// Whoever is among them already does not see them walk away to gather.
#[test]
fn a_pack_that_is_run_into_does_not_wait() {
    let mut t = field(
        r#""groups": [ { "key": "p", "zone": [44, 0, 7], "rest": [2, 0], "pack": true, "sight": 0.2,
            "waves": [[{ "foe": "gaunt", "n": 8, "at": [44, 0], "within": 3 }]] } ]"#,
    );
    t.players[0].hero.pos = v2(44.0, 0.0);
    let from = t.time;
    let blow = |t: &Table| {
        let heard = &t.players[0].heard;
        heard
            .iter()
            .any(|m| matches!(m, ServerMsg::Telegraph { .. }))
    };
    assert!(t.run(3.0, blow));
    assert!(t.time - from < 2.2, "{}", t.time - from);
}

/// Not everybody wakes at once, however many there are.
#[test]
fn there_is_a_most_of_enemies_awake() {
    let group = |i: usize| {
        format!(
            r#"{{ "key": "g{i}", "zone": [{x}, 0, 7], "rest": [2, 0], "pack": true, "left": 9,
                "waves": [[{{ "foe": "gaunt", "n": 12, "at": [{x}, 0], "within": 4 }}], [{{ "foe": "gaunt", "n": 12, "at": [{x}, 0], "within": 4 }}]] }}"#,
            x = 24 + i * 9
        )
    };
    let all: Vec<String> = (0..5).map(group).collect();
    let mut t = field(&format!(r#""groups": [ {} ]"#, all.join(",")));
    t.players[0].hero.pos = v2(40.0, 0.0);
    let mut most = 0;
    t.run(20.0, |t| {
        let up = t.world.foes(99).iter().filter(|f| f.awake).count();
        most = most.max(up);
        false
    });
    // (Two players: 12 and 7 for each, and the pack that was the last to wake with its second wave.)
    assert!((20..=26 + 24).contains(&most), "{most}");
}
