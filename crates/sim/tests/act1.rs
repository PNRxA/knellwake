//! The later enemies of the first act.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn field(groups: &str) -> Table {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
        "walk": [ {{ "poly": [[0,-14],[90,-14],[90,14],[0,14]] }} ],
        "waypoints": [ {{ "key": "in", "at": [2, 0] }} ], "groups": [ {groups} ] }}"#
    );
    let mut t = Table::with(Content::alone(&text).unwrap(), 3);
    t.world.open_ways(&[(99, 1)]);
    let id = t.join("Ada");
    t.world.handle(id, ClientMsg::Travel { area: 99, way: 0 });
    t.players[0].passive = true;
    t.run(0.3, |_| false);
    t
}

fn group(key: &str, x: f32, foes: &str) -> String {
    format!(r#"{{ "key": "{key}", "zone": [{x}, 0, 7], "rest": [2, 0], "waves": [[ {foes} ]] }}"#)
}

fn stand(t: &mut Table, p: V2) {
    let h = &mut t.players[0].hero;
    (h.pos, h.hp) = (p, 9999.0);
}

fn kind(t: &Table, key: &str) -> Vec<(EnemyId, V2, Act)> {
    let c = t.content.clone();
    let all = t.world.foes(99).iter();
    all.filter(|f| c.foes[f.def].key == key)
        .map(|f| (f.id, f.pos, f.act))
        .collect()
}

fn hit(t: &mut Table, enemy: EnemyId, damage: u16) {
    let hit = ClientMsg::Hit {
        enemy,
        source: 0,
        damage,
        stagger: 2,
        crit: false,
        dir: Angle(0),
        push: 0,
    };
    t.world.handle(PlayerId(0), hit);
}

fn pour(t: &mut Table) {
    let pos = t.players[0].hero.pos.into();
    let ring = ClientMsg::Pour {
        pos,
        radius: 48,
        damage: 1,
        crack: 90,
        small: false,
    };
    t.world.handle(PlayerId(0), ring);
}

#[test]
fn a_novice_fetches_the_next_pack_unless_it_is_caught() {
    for caught in [false, true] {
        let first = group("first", 20.0, r#"{ "foe": "novice", "at": [20, 0] }"#);
        let next = group(
            "next",
            50.0,
            r#"{ "foe": "gaunt", "n": 5, "at": [50, 0], "within": 2 }"#,
        );
        let mut t = field(&format!("{first}, {next}"));
        stand(&mut t, v2(12.0, 0.0));
        assert!(t.run(4.0, |t| kind(t, "novice").iter().any(|n| n.1.x > 27.0)));
        if caught {
            let n = kind(&t, "novice")[0].0;
            hit(&mut t, n, 500);
        }
        let up = |t: &Table| {
            let mut all = t.world.foes(99).iter();
            all.any(|f| f.awake && t.content.foes[f.def].key == "gaunt")
        };
        assert_eq!(t.run(14.0, up), !caught, "{caught}");
        if !caught {
            // It stays laid for as long as its sound lasts.
            let heard = &t.players[0].heard;
            assert!(heard.iter().any(|m| matches!(m, ServerMsg::Called { .. })));
            let n = t.content.foe_index("novice").unwrap();
            assert_eq!(t.content.foes[n].attacks[0].windup, 1.4);
            // Afterwards nobody has to hunt it down.
            assert!(t.run(3.0, |t| t.players[0].mirror.area.cleared & 1 == 1));
        }
    }
}

#[test]
fn a_grave_gives_gaunts_until_it_is_closed() {
    let mut t = field(&group("g", 30.0, r#"{ "foe": "delver", "at": [30, 0] }"#));
    let near = v2(24.0, 0.0);
    stand(&mut t, near);
    let grave = |t: &Table| kind(t, "open_grave").first().copied();
    assert!(t.run(12.0, |t| {
        kind(t, "gaunt").len() >= 2 && grave(t).is_some()
    }));
    let g = grave(&t).unwrap();
    hit(&mut t, g.0, 5000);
    assert!(
        kind(&t, "open_grave").iter().any(|x| x.0 == g.0),
        "no blow closes it"
    );
    // The one who digs is gone; the hole ends with it, those who climbed out stay.
    let gaunts = kind(&t, "gaunt").len();
    let d = kind(&t, "delver")[0].0;
    t.run(2.0, |t| kind(t, "delver")[0].2 != Act::Hidden);
    hit(&mut t, d, 5000);
    assert!(grave(&t).is_none() && kind(&t, "gaunt").len() >= gaunts);
    // Standing in one closes it, and so does a Pouring.
    for pours in [false, true] {
        let at = v2(60.0, 0.0);
        let id = t.world.put(99, "open_grave", at).unwrap();
        let there = |t: &Table| kind(t, "open_grave").iter().any(|x| x.0 == id);
        if pours {
            stand(&mut t, at + v2(4.0, 0.0));
            t.run(0.3, |_| false);
            pour(&mut t);
            assert!(!there(&t));
        } else {
            stand(&mut t, at);
            t.run(0.6, |_| false);
            assert!(there(&t));
            assert!(t.run(1.2, |t| !there(t)));
        }
    }
}

#[test]
fn whoever_stands_at_the_end_wipes_out_the_line() {
    let mut t = field(&group(
        "g",
        30.0,
        r#"{ "foe": "scrivener", "at": [30, 0] }"#,
    ));
    let mut ends = 0;
    for wipe in [false, true, false, true] {
        let mut line = None;
        stand(&mut t, v2(23.0, 0.0));
        t.players[0].heard.clear();
        let found = t.run(25.0, |t| {
            line = t.players[0].heard.iter().find_map(|m| match m {
                ServerMsg::Telegraph {
                    marks,
                    attack: 0,
                    at,
                    ..
                } => Some((marks.clone(), *at)),
                _ => None,
            });
            line.is_some()
        });
        assert!(found);
        let (marks, at) = line.unwrap();
        assert_eq!(marks.len(), 8);
        // The letters take their time, and nothing goes off before the last one.
        let lands = t.content.foes[t.content.foe_index("scrivener").unwrap()].attacks[0].windup;
        assert!(lands >= marks.len() as f32 * LETTER);
        let end: V2 = marks[7].into();
        stand(&mut t, if wipe { end } else { v2(10.0, 0.0) });
        t.run(lands + 0.2, |_| false);
        let off = |m: &ServerMsg| matches!(m, ServerMsg::Cancel { at: c, .. } if *c >= at);
        assert_eq!(t.players[0].heard.iter().any(off), wipe);
        ends += 1;
    }
    assert_eq!(ends, 4);
}

/// Close to him one is safe from it, and farther off; in between it comes by every 1.7 s.
#[test]
fn a_censer_goes_round_at_its_own_distance() {
    let hurt = |off: f32| {
        let mut t = field("");
        // (From one side of the field, since he drives us before him.)
        let at = v2(40.0, -11.0);
        let id = t.world.put(99, "thurifer", at).unwrap();
        let mut hits = vec![];
        for _ in 0..60 * 8 {
            let f = t.world.foes(99).iter().find(|f| f.id == id).unwrap().pos;
            stand(&mut t, f + v2(0.0, off));
            // (Only the censer: nothing he does himself.)
            t.players[0].mirror.threats.clear();
            let before = t.players[0].hurt;
            t.frame();
            if t.players[0].hurt > before {
                hits.push(t.time);
            }
        }
        hits
    };
    assert!(hurt(1.3).is_empty(), "close to him");
    assert!(hurt(5.0).is_empty(), "far from him");
    let hits = hurt(3.0);
    assert!(hits.len() >= 3, "{hits:?}");
    for two in hits.windows(2) {
        assert!((two[1] - two[0] - 1.7).abs() < 0.35, "{hits:?}");
    }
}

#[test]
fn while_three_sing_nobody_dies() {
    let all = r#"{ "foe": "chorister", "n": 3, "at": [34, 0], "within": 2 }, { "foe": "gaunt", "at": [28, 0] }"#;
    let mut t = field(&group("g", 30.0, all));
    stand(&mut t, v2(25.0, 0.0));
    let sing = |t: &Table| {
        let all = kind(t, "chorister");
        all.len() == 3 && all.iter().all(|c| c.2 == Act::Move)
    };
    assert!(t.run(5.0, sing));
    let g = kind(&t, "gaunt")[0].0;
    for _ in 0..5 {
        hit(&mut t, g, 1000);
    }
    assert_eq!(kind(&t, "gaunt").len(), 1, "it is kept from dying");
    // One voice less.
    let c = kind(&t, "chorister")[0].0;
    hit(&mut t, c, 1);
    assert_eq!(kind(&t, "chorister")[0].2, Act::Stagger);
    hit(&mut t, g, 1000);
    assert!(kind(&t, "gaunt").is_empty());
    // It takes up its song again after four seconds.
    t.run(3.0, |_| false);
    assert!(!sing(&t));
    stand(&mut t, v2(25.0, 0.0));
    assert!(t.run(8.0, |t| {
        kind(t, "chorister").iter().all(|c| c.2 != Act::Stagger)
    }));
}

/// Bots know what to do about each of them, and get through a mixed lot.
#[test]
fn bots_deal_with_all_of_them() {
    let all = [
        r#"{ "foe": "delver", "at": [30, 0] }, { "foe": "gaunt", "n": 4, "at": [28, 3], "within": 2 }"#,
        r#"{ "foe": "scrivener", "n": 2, "at": [30, 0], "within": 3 }, { "foe": "mourner", "n": 2, "at": [28, 3], "within": 2 }"#,
        r#"{ "foe": "thurifer", "at": [30, 0] }, { "foe": "gaunt", "n": 5, "at": [28, 3], "within": 2 }"#,
        r#"{ "foe": "chorister", "n": 3, "at": [32, 0], "within": 2 }, { "foe": "gaunt", "n": 5, "at": [28, 3], "within": 2 }"#,
        r#"{ "foe": "novice", "at": [24, 0] }, { "foe": "penitent", "at": [30, 0] }"#,
    ];
    for foes in all {
        let mut t = field(&group("g", 30.0, foes));
        t.players[0].passive = false;
        t.players[0].bot.lapse = 0.25;
        let done = t.run(90.0, |t| t.players[0].mirror.area.cleared == 1);
        let p = &t.players[0];
        println!(
            "{:.0} s, lost {:.0} %, {} downs: {foes}",
            t.time,
            p.hurt / p.hero.stats.hp * 100.0,
            p.downs
        );
        assert!(done, "{foes}");
    }
}

fn arms(t: &Table) -> u8 {
    let c = &t.content;
    let mut all = t.world.foes(99).iter();
    let f = all.find(|f| c.foes[f.def].arms.is_some());
    let f = f.expect("the heap");
    let n = c.foes[f.def].arms.unwrap().count(f.armour, f.armour_max);
    // (What the picture shows, if it is in sight. It may be a moment behind.)
    let m = &t.players[0].mirror;
    let seen = m.foes.values().find_map(|f| m.arms(c, f));
    assert!(seen.is_none_or(|s| s.abs_diff(n) <= 2), "{seen:?} {n}");
    n
}

/// Its arms are those who fall beside it; it throws them, and without any it runs.
#[test]
fn the_heap_has_as_many_arms_as_have_fallen_beside_it() {
    let foes = r#"{ "foe": "the_heap", "at": [34, 0] }, { "foe": "gaunt", "n": 3, "at": [36, 4], "within": 1 }, { "foe": "gaunt", "at": [22, 0] }"#;
    let mut t = field(&group("g", 34.0, foes));
    stand(&mut t, v2(24.0, 8.0));
    assert!(t.run(3.0, |t| kind(t, "gaunt").len() == 4));
    t.run(0.3, |_| false);
    assert_eq!(arms(&t), 2);
    let heap = kind(&t, "the_heap")[0];
    let (mut near, mut far) = (vec![], vec![]);
    for g in kind(&t, "gaunt") {
        if g.1.dist(heap.1) < 8.0 {
            near.push(g.0);
        } else {
            far.push(g.0);
        }
    }
    let n = near.len() as u8;
    assert!(n >= 2 && !far.is_empty());
    for id in far {
        hit(&mut t, id, 5000);
    }
    t.run(0.2, |_| false);
    assert_eq!(arms(&t), 2, "that one was too far away");
    for id in near {
        hit(&mut t, id, 5000);
    }
    t.run(0.2, |_| false);
    assert_eq!(arms(&t), 2 + n);
    // One less with every blow, until there is none. (It is not hurt here.)
    let until = |t: &mut Table, secs: f32, ok: &dyn Fn(&Table) -> bool| {
        let end = t.time + secs;
        while t.time < end && !ok(t) {
            t.players[0].hero.hp = 9999.0;
            t.frame();
        }
        ok(t)
    };
    assert!(until(&mut t, 60.0, &|t| arms(t) == 0));
    // Then it runs, and is hurt more, until it has gathered new ones.
    let gap = |t: &Table| kind(t, "the_heap")[0].1.dist(t.players[0].hero.pos);
    let (at, began) = (gap(&t), t.time);
    until(&mut t, 2.0, &|_| false);
    assert!(gap(&t) > at + 1.5, "{at} {}", gap(&t));
    assert!(until(&mut t, 12.0, &|t| arms(t) == 2));
    assert!(t.time - began > 4.5);
}

/// A field with him and some others, and everything they announce, as (kind, lands at).
fn concert(secs: f32, mut each: impl FnMut(&mut Table)) -> (Table, Vec<(u8, u8, u32)>) {
    let foes = r#"{ "foe": "choirmaster", "at": [34, 0] }, { "foe": "gaunt", "n": 5, "at": [30, 0], "within": 2 }, { "foe": "candler", "at": [35, 3] }, { "foe": "mourner", "n": 2, "at": [32, -3], "within": 1 }"#;
    let mut t = field(&group("g", 33.0, foes));
    stand(&mut t, v2(27.0, 0.0));
    let end = t.time + secs;
    while t.time < end {
        t.players[0].hero.hp = 9999.0;
        t.frame();
        each(&mut t);
    }
    let said = t.players[0].heard.iter().filter_map(|m| match m {
        ServerMsg::Telegraph {
            kind,
            attack,
            at,
            windup,
            ..
        } => Some((*kind, *attack, at + u32::from(*windup))),
        _ => None,
    });
    let said = said.collect();
    (t, said)
}

#[test]
fn all_strike_on_the_beat() {
    let (_, said) = concert(40.0, |_| ());
    let off = |lands: u32| (lands + 1500) as i64 % 3000 - 1500;
    let (mut others, mut beats, mut holds) = (0, 0, 0);
    for (kind, attack, lands) in &said {
        match (kind, attack) {
            (47, 0 | 3) => beats += 1,
            (47, 1) => holds += 1,
            // (His own blows fall in between.)
            (47, _) => continue,
            _ => others += 1,
        }
        assert!(off(*lands).abs() <= 70, "{kind}/{attack}: {}", off(*lands));
    }
    println!(
        "{others} blows, {} of his own, {beats} beats, {holds} held",
        said.iter().filter(|s| s.0 == 47 && s.1 == 2).count()
    );
    assert!(others > 12 && beats >= 6 && holds >= 2);
    let own = |s: &&(u8, u8, u32)| s.0 == 47 && s.1 == 2;
    assert!(said.iter().filter(own).count() >= 2);
}

#[test]
fn a_pouring_into_the_beat_brings_silence() {
    let mut poured = None;
    let (t, said) = concert(30.0, |t| {
        let Some(m) = kind(t, "choirmaster").first().copied() else {
            return;
        };
        let up = t
            .world
            .foes(99)
            .iter()
            .any(|f| f.id == m.0 && f.attack == 0);
        if poured.is_none() && t.time > 12.0 && m.2 == Act::Windup && up {
            stand(t, m.1 + v2(-2.0, 0.0));
            // (The world hears of it with the next state.)
            t.run(0.1, |_| false);
            let before: f32 = t.world.foes(99).iter().map(|f| f.hp).sum();
            pour(t);
            // Each turns on another and hits them; nobody gets two.
            t.run(0.2, |_| false);
            let heard = t.players[0].heard.iter();
            let pairs = heard.filter_map(|m| match m {
                ServerMsg::Quarrel { by, enemy, .. } => Some((*by, *enemy)),
                _ => None,
            });
            let pairs: Vec<_> = pairs.collect();
            let struck: std::collections::BTreeSet<_> = pairs.iter().map(|p| p.1).collect();
            assert!(pairs.len() >= 5 && struck.len() == pairs.len(), "{pairs:?}");
            assert!(pairs.iter().all(|(by, enemy)| by != enemy && *by != m.0));
            t.run(0.4, |_| false);
            let after: f32 = t.world.foes(99).iter().map(|f| f.hp).sum();
            assert!(after < before * 0.95, "{before} {after}");
            poured = Some(t.players[0].mirror.now as u32);
        }
    });
    let poured = poured.expect("he beats time");
    let quiet = |s: &&(u8, u8, u32)| s.2 > poured + 1200 && s.2 < poured + 6000 && s.0 != 47;
    assert_eq!(said.iter().filter(quiet).count(), 0);
    // And then they begin again.
    assert!(said.iter().any(|s| s.2 > poured + 6000));
    assert!(!kind(&t, "choirmaster").is_empty());
}

#[test]
fn whoever_hits_him_while_he_holds_silences_one_beat() {
    let mut fell = 0;
    concert(30.0, |t| {
        let all = t.world.foes(99);
        let holds = |f: &&Foe| {
            t.content.foes[f.def].key == "choirmaster" && f.act == Act::Windup && f.attack == 1
        };
        let Some(id) = all.iter().find(holds).map(|f| f.id) else {
            return;
        };
        for _ in 0..3 {
            let blow = ClientMsg::Hit {
                enemy: id,
                source: 0,
                damage: 1,
                stagger: 10,
                crit: false,
                dir: Angle(0),
                push: 0,
            };
            t.world.handle(PlayerId(0), blow);
        }
        let up = t.world.foes(99).iter().any(|f| f.act == Act::Windup);
        assert!(!up, "nobody strikes without him");
        assert!(kind(t, "choirmaster")[0].2 == Act::Stagger);
        fell += 1;
    });
    assert!(fell >= 2, "{fell}");
}

#[test]
fn bots_beat_both_mini_bosses() {
    let all = [
        (
            4,
            r#"{ "foe": "the_heap", "at": [34, 0] }, { "foe": "gaunt", "n": 5, "at": [30, 3], "within": 2 }"#,
        ),
        (
            6,
            r#"{ "foe": "choirmaster", "at": [34, 0] }, { "foe": "chorister", "n": 3, "at": [38, 0], "within": 2 }, { "foe": "gaunt", "n": 5, "at": [30, 3], "within": 2 }"#,
        ),
    ];
    for (level, foes) in all {
        for players in [1, 4] {
            let mut t = field(&group("g", 32.0, foes));
            while t.players.len() < players {
                let id = t.join("Bea");
                t.world.handle(id, ClientMsg::Travel { area: 99, way: 0 });
            }
            for p in &mut t.players {
                (p.passive, p.bot.lapse) = (false, 0.25);
                p.hero.save.sheet.level = level;
                p.hero.dress();
                p.hero.hp = p.hero.stats.hp;
            }
            let done = t.run(200.0, |t| t.players[0].mirror.area.cleared == 1);
            let p = &t.players[0];
            println!(
                "{players}: {:.0} s, lost {:.0} %, {} downs: {}",
                t.time,
                p.hurt / p.hero.stats.hp * 100.0,
                t.players.iter().map(|p| p.downs).sum::<u32>(),
                &foes[10..22]
            );
            assert!(done, "{foes}");
            // The first relic is certain, for each of them.
            if level == 6 {
                t.run(1.0, |_| false);
                let had = |p: &One| p.found.iter().any(|i| i.relic != 0);
                assert!(t.players.iter().all(had));
            }
        }
    }
}
