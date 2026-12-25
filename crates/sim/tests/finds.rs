//! Things that lie around, and packs that walk.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn field(more: &str) -> Table {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "level": 1, "start": [2, 0],
        "walk": [ {{ "poly": [[0,-12],[80,-12],[80,12],[0,12]] }} ],
        "waypoints": [ {{ "key": "in", "at": [2, 0] }} ], {more} }}"#
    );
    let mut t = Table::with(Content::with_area(&text).unwrap(), 3);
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
    assert!(t.players[0].hero.hp > 60.0 && t.players[0].hero.bell >= 100.0);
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
