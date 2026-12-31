//! The whole world: areas remember, friends are in several at once, waypoints, tiers.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn area(t: &Table, i: usize) -> u8 {
    t.players[i].mirror.area.area
}

fn go(t: &mut Table, i: usize, m: ClientMsg) {
    let id = t.players[i].id;
    t.world.handle(id, m);
    t.run(0.2, |_| false);
}

/// Two fight in the cloister while two others fight in Rowanfall.
#[test]
fn two_groups_of_friends_in_two_areas_at_once() {
    let mut t = small(6);
    for n in ["Ada", "Bryn", "Cass", "Dorn"] {
        t.join(n);
    }
    t.world.open_ways(&[(2, 1)]);
    for i in [2, 3] {
        t.world
            .handle(PlayerId(i), ClientMsg::Travel { area: 2, way: 0 });
    }
    t.run(0.2, |_| false);
    assert_eq!([0, 1, 2, 3].map(|i| area(&t, i)), [1, 1, 2, 2]);
    t.run(60.0, |_| false);
    // (How long two need for the first group is another matter: `slow.rs`.)
    t.run(120.0, |t| {
        t.players
            .iter()
            .all(|p| p.mirror.realm.iter().all(|a| a.cleared != 0))
    });
    for (i, p) in t.players.iter().enumerate() {
        let here = if i < 2 { 1 } else { 2 };
        assert_eq!(p.mirror.area.area, here);
        assert!(p.mirror.area.cleared != 0, "{i} has got somewhere");
        // Kinds of the other area are never seen here, nor its blows heard. (Candles can be
        // anywhere.)
        let mine = |k: u8| (k < 10) == (here == 1) || k == 40;
        assert!(p.mirror.foes.values().all(|f| mine(f.snap.kind)));
        for m in &p.heard {
            if let ServerMsg::Telegraph { kind, .. } | ServerMsg::Death { kind, .. } = m {
                assert!(mine(*kind), "{i} hears of {kind}");
            }
        }
        // Friends elsewhere are known, but nowhere to be drawn.
        for f in p.mirror.friends.values() {
            assert_eq!(f.state.is_some(), f.info.area == here);
        }
        // Everybody knows how far both areas are.
        assert_eq!(p.mirror.realm.len(), 2);
        assert!(p.mirror.realm.iter().all(|a| a.cleared != 0));
    }
    // Enemies are as strong as two make them, not four.
    let c = t.content.clone();
    let foes = t.world.foes(1).iter().filter(|f| !f.elite && f.def == 0);
    for f in foes {
        assert!(
            (f.hp_max / c.foes[0].hp - 1.85).abs() < 0.01,
            "{}",
            f.hp_max
        );
    }
    // One follows the others, who go on fighting.
    let to = t.players[2].id;
    let peace = t.run(90.0, |t| t.players[0].hero.at_ease(&t.players[0].mirror));
    assert!(peace);
    go(&mut t, 0, ClientMsg::Follow { friend: to });
    assert_eq!(area(&t, 0), 2);
    let near = t.players[0].hero.pos.dist(t.players[2].hero.pos);
    assert!(near < 6.0, "{near}");
}

#[test]
fn areas_remember_what_was_done() {
    let mut t = small(8);
    t.join("Ada");
    t.run(60.0, |t| t.players[0].mirror.area.cleared.count_ones() == 2);
    t.run(20.0, |t| t.players[0].hero.at_ease(&t.players[0].mirror));
    let before = t.players[0].mirror.area;
    assert!(before.cleared != 0 && before.ways != 0, "{before:?}");
    t.players[0].passive = true;
    // Not everywhere: only where somebody has been.
    go(&mut t, 0, ClientMsg::Travel { area: 2, way: 0 });
    let unknown = ServerMsg::No(No::Unknown);
    assert!(t.players[0].heard.contains(&unknown) && area(&t, 0) == 1);
    go(&mut t, 0, ClientMsg::Travel { area: 1, way: 99 });
    go(
        &mut t,
        0,
        ClientMsg::Follow {
            friend: PlayerId(3),
        },
    );
    assert!(t.players[0].heard.contains(&ServerMsg::No(No::Unable)));
    t.world.open_ways(&[(2, 2)]);
    go(&mut t, 0, ClientMsg::Travel { area: 2, way: 1 });
    assert_eq!(area(&t, 0), 2);
    assert!(t.players[0].hero.pos.dist(v2(53.0, -18.5)) < 2.0);
    t.run(3.0, |_| false);
    let way = before.ways.trailing_zeros() as u8;
    t.players[0].hero.pos = v2(-6.0, 5.0);
    t.run(12.0, |_| false);
    go(&mut t, 0, ClientMsg::Travel { area: 1, way });
    let now = t.players[0].mirror.area;
    assert_eq!(
        (now.area, now.cleared, now.open),
        (1, before.cleared, before.open)
    );
    // The character remembers where it has been, for another day.
    let ways = &t.players[0].hero.save.ways;
    assert!(
        ways.iter().any(|w| w.0 == 1) && ways.iter().any(|w| w.0 == 2),
        "{ways:?}"
    );
}

#[test]
fn nobody_leaves_in_the_middle_of_a_fight() {
    let mut t = small(8);
    t.join("Ada");
    t.players[0].passive = true;
    t.world.open_ways(&[(2, 1)]);
    t.world.put(1, "gaunt", v2(-2.0, 6.0)).unwrap();
    go(&mut t, 0, ClientMsg::Travel { area: 2, way: 0 });
    assert_eq!(area(&t, 0), 1);
    assert!(t.players[0].heard.contains(&ServerMsg::No(No::Fighting)));
}

#[test]
fn a_harder_night_begins_anew_for_everybody() {
    let mut t = small(8);
    t.join("Ada");
    t.join("Bryn");
    t.world.open_ways(&[(2, 1)]);
    go(&mut t, 1, ClientMsg::Travel { area: 2, way: 0 });
    t.run(20.0, |_| false);
    assert!(t.players[0].mirror.area.cleared != 0);
    t.world.set_tier(2);
    t.run(0.2, |_| false);
    let c = t.content.clone();
    for p in &t.players {
        assert_eq!(
            (p.mirror.tier, p.mirror.area.area, p.mirror.area.cleared),
            (2, 1, 0)
        );
        assert_eq!(p.mirror.foe_level(&c), 1 + c.growth.tiers[2].levels);
        assert!(p.hero.pos.dist(c.areas[0].def.start) < 3.0);
    }
    assert!(
        t.players[0]
            .mirror
            .realm
            .iter()
            .any(|a| a.area == 2 && a.ways & 1 == 1)
    );
    t.run(1.0, |t| !t.world.foes(1).is_empty());
    let f = &t.world.foes(1)[0];
    assert!(f.hp_max > 58.0 * 4.0, "{}", f.hp_max);
    // Far beyond the last one is the last one.
    t.world.set_tier(200);
    assert_eq!(usize::from(t.world.tier()), c.growth.tiers.len() - 1);
}

#[test]
fn the_last_boss_opens_the_next_night() {
    for (boss, area, tier) in [
        ("wheelbearer", 1, 0),
        ("old_harrow", 2, 0),
        ("mother_vetch", 4, 1),
    ] {
        let mut t = small(8);
        t.join("Ada");
        t.world.open_ways(&[(area, 1)]);
        if area != 1 {
            t.world
                .handle(PlayerId(0), ClientMsg::Travel { area, way: 0 });
        }
        t.run(0.2, |_| false);
        assert_eq!(t.players[0].mirror.area.area, area);
        t.players[0].passive = true;
        let at = t.players[0].hero.pos + v2(6.0, 0.0);
        let b = t.world.put(area, boss, at).unwrap();
        // (It stands up first.)
        for _ in 0..60 * 3 {
            t.players[0].hero.hp = 9999.0;
            t.frame();
        }
        // (And changes, on the way.)
        for _ in 0..60 * 12 {
            t.players[0].hero.hp = 9999.0;
            let hit = ClientMsg::Hit {
                enemy: b,
                source: 0,
                damage: 60_000,
                stagger: 0,
                crit: false,
                dir: Angle(0),
                push: 0,
            };
            go(&mut t, 0, hit);
            t.frame();
        }
        assert_eq!(t.players[0].hero.save.tier, tier, "{boss}");
    }
}
