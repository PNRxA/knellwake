//! The rules, one at a time.

mod common;

use std::collections::BTreeSet;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn sheet() -> Sheet {
    Sheet {
        name: Text::new("Ada"),
        level: 1,
        ..Default::default()
    }
}

/// A quiet place near the beginning, and a world with one player in it.
fn world() -> (World, PlayerId) {
    let mut w = World::new(courts(), 5);
    let id = w.join(sheet(), true, None).unwrap();
    stand(&mut w, id, HERE);
    w.drain();
    (w, id)
}

/// Out of sight of the first group.
const HERE: V2 = v2(-6.0, 8.0);

fn stand(w: &mut World, id: PlayerId, pos: V2) {
    let state = PlayerState {
        pos: pos.into(),
        hp: 100,
        hp_max: 100,
        ..Default::default()
    };
    w.handle(id, ClientMsg::State(state));
}

/// Stands there and does this.
fn state(w: &mut World, id: PlayerId, pos: V2, act: HeroAct) {
    let state = PlayerState {
        pos: pos.into(),
        act,
        hp: 100,
        hp_max: 100,
        ..Default::default()
    };
    w.handle(id, ClientMsg::State(state));
}

fn hit(w: &mut World, id: PlayerId, enemy: EnemyId, damage: u16, stagger: u8, dir: V2) {
    let dir = Angle::new(dir.angle());
    let m = ClientMsg::Hit {
        enemy,
        source: 0,
        damage,
        stagger,
        crit: false,
        dir,
        push: 0,
    };
    w.handle(id, m);
}

fn pour(pos: V2) -> ClientMsg {
    ClientMsg::Pour {
        pos: pos.into(),
        radius: 48,
        damage: 14,
        crack: 90,
        small: false,
    }
}

fn foe(w: &World, id: EnemyId) -> &Foe {
    w.foes(1).iter().find(|f| f.id == id).expect("it is alive")
}

fn run(w: &mut World, secs: f32) -> Vec<ServerMsg> {
    let mut out = Vec::new();
    for _ in 0..(secs * 30.0) as u32 {
        w.step(1.0 / 30.0);
        out.extend(w.drain().into_iter().map(|m| m.1));
    }
    out
}

fn has(out: &[ServerMsg], f: impl Fn(&ServerMsg) -> bool) -> bool {
    out.iter().any(f)
}

#[test]
fn the_same_seed_makes_the_same_world() {
    let play = |seed| {
        let mut t = small(seed);
        t.join("Ada");
        let mut hash = 0u64;
        t.run(20.0, |_| false);
        t.join("Bryn");
        t.run(20.0, |_| false);
        for m in t.players.iter().flat_map(|p| &p.heard) {
            for b in encode(m).unwrap() {
                hash = geom::mix(&[hash, u64::from(b)]);
            }
        }
        (hash, t.content.areas[0].ground.fingerprint())
    };
    let one = play(3);
    assert_eq!(one, play(3));
    assert_ne!(one.0, play(4).0);
}

/// Twenty-five gaunts around one player who does nothing: a few attack, one after the other.
#[test]
fn a_crowd_takes_turns() {
    let mut t = small(5);
    let ada = t.join("Ada");
    t.players[0].passive = true;
    for i in 0..25 {
        t.world
            .put(1, "gaunt", v2(-8.0 + (i % 5) as f32, 6.0 - (i / 5) as f32))
            .unwrap();
    }
    let mut most = 0;
    t.run(6.0, |t| {
        let busy = t
            .world
            .foes(1)
            .iter()
            .filter(|f| matches!(f.act, Act::Windup | Act::Strike));
        most = most.max(busy.count());
        false
    });
    let at: Vec<u32> = t.players[0]
        .heard
        .iter()
        .filter_map(|m| match m {
            ServerMsg::Telegraph { at, .. } => Some(*at),
            _ => None,
        })
        .collect();
    assert!((2..=5).contains(&most), "{most} at once");
    assert!(
        at.windows(2).all(|w| w[1] - w[0] >= 200),
        "one after the other: {at:?}"
    );
    assert!(at.len() > 8, "but they do attack: {}", at.len());
    assert!(t.players[0].hurt > 20.0);
    // They don't stand on top of each other.
    let foes = t.world.foes(1);
    for (i, a) in foes.iter().enumerate() {
        for b in &foes[i + 1..] {
            assert!(a.pos.dist(b.pos) > 0.4, "{:?} {:?}", a.pos, b.pos);
        }
    }
    assert_eq!(ada, PlayerId(0));
}

#[test]
fn a_blow_hurts_and_kills_once() {
    let (mut w, me) = world();
    let g = w.put(1, "gaunt", v2(-3.0, 7.0)).unwrap();
    hit(&mut w, me, g, 30, 0, v2(1.0, 0.0));
    let left = foe(&w, g).hp;
    assert_eq!(left, foe(&w, g).hp_max - 30.0);
    hit(&mut w, me, g, 500, 0, v2(1.0, 0.0));
    hit(&mut w, me, g, 500, 0, v2(1.0, 0.0));
    let out: Vec<_> = w.drain().into_iter().map(|m| m.1).collect();
    let deaths = out
        .iter()
        .filter(|m| matches!(m, ServerMsg::Death { xp: 8, .. }))
        .count();
    assert_eq!(deaths, 1, "{out:?}");
}

#[test]
fn stagger_breaks_off_an_attack_but_not_a_firm_one() {
    let (mut w, me) = world();
    for (kind, falls) in [("gaunt", true), ("penitent", false)] {
        let g = w.put(1, kind, v2(-4.7, 7.5)).unwrap();
        let started = (0..300).any(|_| {
            run(&mut w, 0.04);
            let f = foe(&w, g);
            // (Attack 0 of the penitent is a firm one.)
            f.act == Act::Windup && f.attack == 0
        });
        assert!(started, "{kind} attacks");
        hit(&mut w, me, g, 1, 200, v2(1.0, 0.0));
        let act = foe(&w, g).act;
        assert_eq!(act == Act::Stagger, falls, "{kind}: {act:?}");
        let cancelled = w
            .drain()
            .iter()
            .any(|m| matches!(m.1, ServerMsg::Cancel { .. }));
        assert_eq!(cancelled, falls);
        hit(&mut w, me, g, 60_000, 0, v2(1.0, 0.0));
        hit(&mut w, me, g, 60_000, 0, v2(1.0, 0.0));
    }
}

#[test]
fn armour_holds_until_a_pouring_cracks_it() {
    let (mut w, me) = world();
    let g = w.put(1, "penitent", v2(-4.0, 7.0)).unwrap();
    hit(&mut w, me, g, 50, 0, v2(1.0, 0.0));
    let f = foe(&w, g);
    assert_eq!((f.hp, f.armour), (f.hp_max - 20.0, f.armour_max - 50.0));
    w.drain();
    w.handle(me, pour(HERE));
    let out: Vec<_> = w.drain().into_iter().map(|m| m.1).collect();
    assert!(
        has(&out, |m| matches!(m, ServerMsg::Cracked { .. })),
        "{out:?}"
    );
    assert_eq!(foe(&w, g).act, Act::Stagger);
    let before = foe(&w, g).hp;
    hit(&mut w, me, g, 50, 0, v2(1.0, 0.0));
    assert_eq!(foe(&w, g).hp, before - 50.0);
    // Too far away for the next one.
    let far = w.put(1, "gaunt", v2(5.0, 7.0)).unwrap();
    w.handle(me, pour(HERE));
    assert_ne!(foe(&w, far).act, Act::Stagger);
}

#[test]
fn a_shield_covers_the_front_only() {
    let (mut w, me) = world();
    let p = w.put(1, "pallbearer", v2(-3.0, 7.0)).unwrap();
    // (It has seen us, and stands there with its shield up.)
    let up = (0..100).any(|_| {
        run(&mut w, 0.04);
        let f = foe(&w, p);
        f.act == Act::Move && geom::turn(f.face, (HERE - f.pos).angle()).abs() < 0.3
    });
    assert!(up);
    let face = V2::from_angle(foe(&w, p).face);
    let kinds = |w: &mut World, dir: V2| {
        w.drain();
        hit(w, me, p, 10, 0, dir);
        let hit = w.drain().into_iter().find_map(|m| match m.1 {
            ServerMsg::Hit { kind, .. } => Some(kind.blocked),
            _ => None,
        });
        hit.unwrap()
    };
    assert!(kinds(&mut w, -face), "from the front");
    assert!(!kinds(&mut w, face), "from behind");
}

#[test]
fn two_pourings_are_a_feast_that_lifts_friends() {
    let (mut w, ada) = world();
    let [bryn, cass] = [(); 2].map(|()| w.join(sheet(), false, None).unwrap());
    stand(&mut w, bryn, HERE + v2(3.0, 0.0));
    stand(&mut w, cass, HERE + v2(5.0, 0.0));
    w.handle(cass, ClientMsg::Downed);
    w.handle(cass, pour(HERE));
    w.drain();
    let pour = |w: &mut World, id, x| {
        w.handle(id, pour(HERE + v2(x, 0.0)));
        w.drain().into_iter().map(|m| m.1).collect::<Vec<_>>()
    };
    // Whoever is down can't pour, and one alone is no Feast.
    let out = pour(&mut w, ada, 0.0);
    assert!(!has(&out, |m| matches!(m, ServerMsg::Feast { .. })));
    run(&mut w, 1.2);
    let out = pour(&mut w, bryn, 3.0);
    assert!(
        !has(&out, |m| matches!(m, ServerMsg::Feast { .. })),
        "too late"
    );
    run(&mut w, 0.5);
    let out = pour(&mut w, ada, 0.0);
    assert!(
        has(&out, |m| matches!(m, ServerMsg::Feast { .. })),
        "{out:?}"
    );
    let lifted = ServerMsg::Lifted {
        player: cass,
        by: Some(ada),
    };
    assert!(out.contains(&lifted), "{out:?}");
    let out = pour(&mut w, bryn, 3.0);
    assert!(
        !has(&out, |m| matches!(m, ServerMsg::Feast { .. })),
        "that one is used up"
    );
}

#[test]
fn a_friend_helps_up_from_nearby_only() {
    let (mut w, ada) = world();
    let bryn = w.join(sheet(), false, None).unwrap();
    w.handle(bryn, ClientMsg::Downed);
    let up = |w: &World| !w.players().find(|p| p.id == bryn).unwrap().downed;
    stand(&mut w, bryn, HERE + v2(6.0, 0.0));
    let kneel = |w: &mut World, id, secs: f32, act| {
        for _ in 0..(secs * 30.0) as usize {
            state(w, id, HERE, act);
            w.step(1.0 / 30.0);
        }
    };
    kneel(&mut w, ada, 3.0, HeroAct::Help);
    assert!(!up(&w), "too far");
    stand(&mut w, bryn, HERE + v2(1.0, 0.0));
    kneel(&mut w, ada, 1.5, HeroAct::Help);
    // What was done stays for a moment, and does not go all at once.
    kneel(&mut w, ada, 1.4, HeroAct::Idle);
    assert!(!up(&w));
    kneel(&mut w, ada, 0.6, HeroAct::Help);
    assert!(!up(&w));
    kneel(&mut w, ada, 0.7, HeroAct::Help);
    assert!(up(&w));
    // Two are quicker than one.
    w.handle(bryn, ClientMsg::Downed);
    let cass = w.join(sheet(), false, None).unwrap();
    for _ in 0..42 {
        state(&mut w, ada, HERE, HeroAct::Help);
        state(&mut w, cass, HERE, HeroAct::Help);
        w.step(1.0 / 30.0);
    }
    assert!(up(&w));
}

#[test]
fn when_all_are_down_the_group_begins_anew() {
    let (mut w, me) = world();
    stand(&mut w, me, v2(2.0, 0.0));
    run(&mut w, 1.0);
    let n = w.foes(1).len();
    let g = w.foes(1)[0].id;
    hit(&mut w, me, g, 9999, 0, v2(1.0, 0.0));
    w.handle(me, ClientMsg::Downed);
    let out = run(&mut w, 3.5);
    assert!(has(&out, |m| matches!(m, ServerMsg::Wake { .. })));
    assert!(w.players().all(|p| !p.downed));
    assert_eq!(w.foes(1).len(), n, "all are back");
    assert!(w.foes(1).iter().all(|f| f.id != g));
}

#[test]
fn enemies_get_stronger_with_every_friend_and_keep_their_wounds() {
    let (mut w, ada) = world();
    let g = w.put(1, "gaunt", v2(-3.0, 7.0)).unwrap();
    let max = foe(&w, g).hp_max;
    hit(&mut w, ada, g, (max / 2.0) as u16, 0, v2(1.0, 0.0));
    let bryn = w.join(sheet(), false, None).unwrap();
    let f = foe(&w, g);
    assert!(f.hp_max > max * 1.2);
    assert!((f.hp / f.hp_max - 0.5).abs() < 0.02);
    w.leave(bryn, Gone::Left);
    assert_eq!(foe(&w, g).hp_max, max);
}

#[test]
fn whoever_comes_later_stands_beside_a_friend_and_sees_the_same() {
    let mut t = small(9);
    t.join("Ada");
    t.run(16.0, |t| t.players[0].mirror.foes.len() > 4 && t.time > 9.0);
    t.join("Bryn");
    t.run(0.5, |_| false);
    let [a, b] = &t.players[..] else { panic!() };
    assert!(a.hero.pos.dist(b.hero.pos) < 8.0);
    // (Those that both are near enough to: each is sent what is around them.)
    let near = |f: &&FoeView| f.pos.dist(a.hero.pos) < 16.0;
    let ids = |p: &One| {
        let all = p.mirror.foes.values().filter(near);
        all.map(|f| f.snap.id).collect::<BTreeSet<_>>()
    };
    assert_eq!(ids(a), ids(b));
    for (id, f) in a.mirror.foes.iter().filter(|f| near(&f.1)) {
        assert!(b.mirror.foes[id].pos.dist(f.pos) < 0.05);
    }
    assert!(a.mirror.friends.contains_key(&b.id) && b.mirror.friends.contains_key(&a.id));
}

#[test]
fn far_away_things_are_not_sent() {
    let (mut w, ada) = world();
    let bryn = w.join(sheet(), false, None).unwrap();
    let g = w.put(1, "gaunt", v2(-4.0, 7.0)).unwrap();
    stand(&mut w, bryn, v2(63.0, 22.0));
    let mut seen = [false; 2];
    for _ in 0..30 {
        w.step(1.0 / 30.0);
        for (to, m) in w.drain() {
            if let ServerMsg::Snapshot(s) = m {
                let who = usize::from(to.includes(bryn));
                seen[who] |= s.enemies.iter().any(|e| e.id == g);
                assert_eq!(s.players.len(), 1, "friends always are");
            }
        }
    }
    assert_eq!(seen, [true, false]);
    let _ = ada;
}

#[test]
fn everybody_has_loot_of_their_own() {
    let c = courts();
    let mut t = small(2);
    t.join("Ada");
    t.join("Bryn");
    t.run(60.0, |_| false);
    let [a, b] = &t.players[..] else { panic!() };
    assert!(!a.found.is_empty() && !b.found.is_empty() && a.found != b.found);
    // The tables: every item makes sense, better ones are rarer.
    let mut rng = geom::Rng::new(1);
    let mut n = [0; 5];
    for i in 0..4000 {
        let level = 1 + (i % 20) as u8;
        let item = loot::roll(&c.loot, level, (0, 1.0), &mut rng).unwrap();
        n[usize::from(item.rarity)] += 1;
        let d = loot::describe(&c.loot, &item).unwrap();
        assert_eq!(d.stats.len(), 1 + item.affixes.len());
        assert!(d.stats.iter().all(|s| s.1 >= 1.0), "{d:?}");
        let ids: BTreeSet<u8> = item.affixes.iter().map(|a| a.id).collect();
        assert_eq!(ids.len(), item.affixes.len(), "none twice");
    }
    assert!(
        n[0] > n[1] && n[1] > n[2] && n[2] > n[3] && n[3] > 40,
        "{n:?}"
    );
    assert!(loot::drops(&c.loot, (3.0, 1.0), 1, &mut rng).len() == 3);
}

#[test]
fn the_boss_changes_its_ways_as_it_weakens() {
    let mut t = small(11);
    t.join("Ada");
    let boss = t.world.put(1, "wheelbearer", v2(-3.0, 0.0)).unwrap();
    t.players[0].passive = true;
    let (mut phases, mut used) = (vec![], [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()]);
    for step in 0..180 {
        t.run(0.5, |_| false);
        t.players[0].hero.hp = 9999.0;
        let f = foe(&t.world, boss);
        let part = f.hp / f.hp_max;
        let goal = 1.0 - step as f32 / 60.0 * 0.33;
        let damage = ((part - goal) * f.hp_max).max(0.0);
        // (The armour takes some: this is only roughly so.)
        if damage > 1.0 && goal > 0.05 {
            hit(
                &mut t.world,
                PlayerId(0),
                boss,
                damage as u16,
                0,
                v2(1.0, 0.0),
            );
        }
    }
    let mut phase = 0;
    for m in &t.players[0].heard {
        match m {
            ServerMsg::Phase { phase: p, .. } => {
                phases.push(*p);
                phase = usize::from(*p);
            }
            ServerMsg::Telegraph { enemy, attack, .. } if *enemy == boss => {
                used[phase].insert(*attack);
            }
            _ => {}
        }
    }
    assert_eq!(phases, [1, 2]);
    assert!(used.iter().all(|u| u.len() >= 3), "{used:?}");
    assert!(
        used[1].contains(&7) && !used[0].contains(&7),
        "calls others: {used:?}"
    );
    assert!(used[2].contains(&6), "the quake: {used:?}");
}

/// Kinds that only exist here, for habits no kind of the first area has.
#[test]
fn an_ambusher_goes_under_and_comes_up_beside_you() {
    let foes = r#"[ { "id": 1, "key": "mole", "name": "Mole", "role": "ambusher", "radius": 0.4,
        "hp": 50, "poise": 10, "speed": 2, "turn": 6, "xp": 1, "loot": 0, "sight": 20,
        "mind": [ { "burrow": { "again": 1, "speed": 6 } } ],
        "attacks": [ { "key": "bite", "strike": { "arc": { "reach": 1.5, "degrees": 90 } },
            "range": [0, 1.5], "windup": 0.5, "recover": 0.5, "near": 1, "damage": 5 } ] } ]"#;
    let mut w = World::new(other(foes), 1);
    let me = w.join(sheet(), true, None).unwrap();
    stand(&mut w, me, v2(2.0, 2.0));
    let g = w.put(1, "mole", v2(17.0, 2.0)).unwrap();
    let mut acts = vec![];
    for _ in 0..240 {
        run(&mut w, 0.035);
        let f = foe(&w, g);
        if acts.last() != Some(&f.act) {
            acts.push(f.act);
        }
        if f.act == Act::Hidden {
            hit(&mut w, me, g, 10, 0, v2(1.0, 0.0));
        }
        if f_rises(&w, g) {
            assert!(foe(&w, g).pos.dist(v2(2.0, 2.0)) < 3.0);
        }
    }
    assert_eq!(
        acts[..4],
        [Act::Move, Act::Hidden, Act::Rise, Act::Move],
        "{acts:?}"
    );
    assert!(acts.contains(&Act::Windup), "{acts:?}");
    assert_eq!(foe(&w, g).hp, 50.0, "nothing reaches it down there");
}

fn f_rises(w: &World, g: EnemyId) -> bool {
    foe(w, g).act == Act::Rise
}

/// Two bare areas with an exit between them.
fn other(foes: &str) -> std::sync::Arc<Content> {
    let area = |id: u8, to: u8| {
        format!(
            r#"{{ "id": {id}, "key": "a{id}", "name": "A", "line": "-", "level": 1, "start": [2, 2],
            "walk": [ {{ "poly": [[0,0],[20,0],[20,9],[0,9]] }} ], "groups": [],
            "exits": [ {{ "at": [18, 5, 1], "to": "a{to}", "arrive": [4, 4] }} ] }}"#
        )
    };
    let read = |f: &str| std::fs::read_to_string(format!("../../godot/data/{f}.json")).unwrap();
    let (hero, loot) = (read("hero"), read("loot"));
    let areas = [area(1, 2), area(2, 9)];
    let areas = areas.each_ref().map(String::as_str);
    std::sync::Arc::new(Content::parse([foes, &hero, &loot, &read("growth")], &areas).unwrap())
}

/// Without these the client would have nothing to say when one falls, and nobody would notice.
#[test]
fn a_boss_without_fame_and_an_area_without_a_line_are_refused() {
    let read = |f: &str| std::fs::read_to_string(format!("../../godot/data/{f}.json")).unwrap();
    let (foes, hero, loot, growth) = (read("foes"), read("hero"), read("loot"), read("growth"));
    let area = r#"{ "id": 1, "key": "a", "name": "A", "line": "-", "level": 1, "start": [2, 2],
        "walk": [ { "poly": [[0,0],[20,0],[20,9],[0,9]] } ], "groups": [] }"#;
    let tried = |foes: &str, area: &str| {
        Content::parse([foes, &hero, &loot, &growth], &[area]).map_err(|e| format!("{e:?}"))
    };
    assert!(tried(&foes, area).is_ok());
    let no_line = tried(&foes, &area.replace("\"-\"", "\" \"")).unwrap_err();
    assert!(no_line.contains("no line"), "{no_line}");
    // A boss nobody has heard of, made out of the Heap.
    type Spoil = fn(&mut serde_json::Value);
    let with = |spoil: Spoil| {
        let mut all: Vec<serde_json::Value> = serde_json::from_str(&foes).unwrap();
        let mut new = all.iter().find(|f| f["key"] == "the_heap").unwrap().clone();
        (new["key"], new["id"]) = ("the_tallow".into(), 200.into());
        spoil(&mut new);
        all.push(new);
        tried(&serde_json::to_string(&all).unwrap(), area).map(|_| ())
    };
    with(|_| ()).unwrap();
    let wrong: [(Spoil, &str); 5] = [
        (
            |f| drop(f.as_object_mut().unwrap().remove("fame")),
            "without fame",
        ),
        (
            |f| f["fame"]["changes"] = serde_json::json!([]),
            "one change",
        ),
        (|f| f["fame"]["title"] = "".into(), "empty text"),
        (|f| f["fame"]["fall"][1] = " ".into(), "empty text"),
        (
            |f| f["fame"]["changes"][0]["line"] = "".into(),
            "empty text",
        ),
    ];
    for (spoil, why) in wrong {
        let e = with(spoil).unwrap_err();
        assert!(e.contains("the_tallow") && e.contains(why), "{e}");
    }
}

#[test]
fn friends_can_be_in_different_areas() {
    let read = std::fs::read_to_string("../../godot/data/foes.json").unwrap();
    let mut w = World::new(other(&read), 1);
    let [ada, bryn] = [(); 2].map(|()| w.join(sheet(), false, None).unwrap());
    w.drain();
    w.handle(ada, ClientMsg::Exit { exit: 0 });
    w.handle(ada, ClientMsg::Exit { exit: 200 });
    // Too far from it: she stays, and hears that it was no use.
    let no = |m: &(Recipient, ServerMsg)| m.1 == ServerMsg::No(No::Unable) && m.0.includes(ada);
    let out = w.drain();
    assert!(out.len() == 2 && out.iter().all(no), "{out:?}");
    stand(&mut w, ada, v2(18.0, 5.0));
    w.handle(ada, ClientMsg::Exit { exit: 0 });
    let out = w.drain();
    assert!(
        matches!(out[0], (to, ServerMsg::Enter { area: AreaState { area: 2, .. }, .. }) if to.includes(ada))
    );
    assert!(out.iter().any(|m| m.1
        == ServerMsg::Moved {
            player: ada,
            area: 2
        }));
    w.step(0.1);
    for (to, m) in w.drain() {
        if let ServerMsg::Snapshot(s) = m {
            assert_eq!(s.area, if to.includes(ada) { 2 } else { 1 });
            assert!(s.players.is_empty());
        }
    }
    // The next one is where somebody is.
    w.leave(bryn, Gone::Left);
    let cass = w.join(sheet(), false, None).unwrap();
    assert_eq!(w.players().find(|p| p.id == cass).unwrap().area, 2);
    // This exit leads to a place that is not made yet.
    stand(&mut w, ada, v2(18.0, 5.0));
    w.drain();
    w.handle(ada, ClientMsg::Exit { exit: 0 });
    let out = w.drain();
    assert!(out.len() == 1 && out.iter().all(no), "{out:?}");
}

#[test]
fn seats_are_limited_and_one_gets_ones_own_back() {
    let (mut w, ada) = world();
    let others: Vec<_> = (1..MAX_PLAYERS)
        .map(|_| w.join(sheet(), false, None).unwrap())
        .collect();
    assert_eq!(w.join(sheet(), false, None), Err(Reject::Full));
    let (b, c) = (others[0], others[1]);
    stand(&mut w, c, v2(-8.0, 2.0));
    w.handle(c, ClientMsg::Downed);
    w.leave(b, Gone::Left).unwrap();
    let seat = w.leave(c, Gone::Lost).unwrap();
    w.drain();
    assert_eq!(w.join(sheet(), false, Some(seat)), Ok(c));
    let me = w.players().find(|p| p.id == c).unwrap();
    assert!(me.downed, "no way to get up again");
    let pos = w.drain().into_iter().find_map(|m| match m.1 {
        ServerMsg::Welcome { pos, .. } => Some(V2::from(pos)),
        _ => None,
    });
    assert!(pos.unwrap().dist(v2(-8.0, 2.0)) < 0.5);
    assert!(w.leave(PlayerId(200), Gone::Left).is_none());
    let _ = ada;
}

/// The guest whose host is gone plays on alone: same enemies, same wounds, same gates.
#[test]
fn a_lost_world_goes_on() {
    let mut t = small(3);
    t.join("Ada");
    t.join("Bryn");
    t.run(120.0, |t| {
        let m = &t.players[1].mirror;
        m.area.cleared.count_ones() >= 2 && m.foes.len() > 5
    });
    let mut bryn = t.players.pop().unwrap();
    let (at, snap) = bryn.mirror.last();
    let (area, foes) = (bryn.mirror.area, snap.enemies.len());
    assert!(foes > 5 && area.cleared != 0);
    let mut world = World::go_on(t.content.clone(), 99, at, area, &snap, (0, &[]));
    assert!(world.now().abs_diff(at) < 50);
    assert_eq!(world.foes(1).len(), foes);
    let id = world
        .join(bryn.hero.save.sheet.clone(), true, None)
        .unwrap();
    for e in snap.enemies.iter() {
        let f = world.foes(1).iter().find(|f| f.id == e.id).unwrap();
        assert!((f.hp / f.hp_max - f32::from(e.hp) / 255.0).abs() < 0.01);
    }
    bryn.id = id;
    bryn.passive = false;
    let mut t = Table {
        content: t.content,
        world,
        players: vec![bryn],
        time: 0.0,
        widest: 0,
    };
    t.players[0].hero.hp = 200.0;
    let done = t.run(900.0, |t| {
        t.players[0].mirror.area.cleared.count_ones() == 6
    });
    assert!(done, "and it can still be finished");
}

/// Whatever a client says, the world goes on.
#[test]
fn nonsense_does_no_harm() {
    let (mut w, me) = world();
    let bryn = w.join(sheet(), false, None).unwrap();
    let mut r = geom::Rng::new(8);
    for i in 0..6000 {
        let pos = Pos {
            x: r.bits() as i16,
            z: r.bits() as i16,
        };
        let enemy = EnemyId(r.below(60) as u16);
        let any = r.bits();
        let m = match r.below(12) {
            0 => ClientMsg::State(PlayerState {
                pos,
                ..Default::default()
            }),
            1 => ClientMsg::Hit {
                enemy,
                source: any as u8,
                damage: any as u16,
                stagger: any as u8,
                crit: true,
                dir: Angle(any as u8),
                push: 255,
            },
            2 => ClientMsg::Pour {
                pos,
                radius: any as u8,
                damage: any as u16,
                crack: any as u16,
                small: any & 1 == 0,
            },
            3 => ClientMsg::State(PlayerState {
                pos,
                act: HeroAct::Help,
                ..Default::default()
            }),
            4 => ClientMsg::Exit { exit: any as u8 },
            5 => ClientMsg::Downed,
            6 => ClientMsg::Ping { pos, kind: 255 },
            7 => ClientMsg::Hurt { amount: 65535 },
            8 => ClientMsg::Travel {
                area: any as u8 % 4,
                way: (any >> 8) as u8,
            },
            9 => ClientMsg::Follow {
                friend: PlayerId((any >> 8) as u8 % 9),
            },
            10 => ClientMsg::Spark { pos },
            _ => ClientMsg::Cast(Cast {
                skill: 255,
                way: any as u8,
                then: any.is_multiple_of(2),
                size: 255,
                secs: 255,
                many: 255,
                on: Some(EnemyId(any as u16)),
                pos,
                aim: pos,
            }),
        };
        let who = [me, bryn, PlayerId(5), PlayerId(255)][r.below(4)];
        w.handle(who, m);
        if i % 4 == 0 {
            w.step(r.range(0.0, 0.1));
        }
        for (_, m) in w.drain() {
            assert!(encode(&m).unwrap().len() <= MAX_SERVER_BYTES);
        }
    }
    w.step(f32::NAN);
    w.step(-1.0);
    w.step(f32::INFINITY);
}

/// In a gentle world wounds are lighter, and the first blow of a fight that would be the last is not.
#[test]
fn a_gentle_world_gives_a_second_chance() {
    let blow = |ease: u8, hp: f32, damage: u16| {
        let mut t = Table::new(3);
        t.join("Ada");
        t.world.set_ease(ease);
        t.run(0.3, |_| false);
        let p = &mut t.players[0];
        assert_eq!(p.mirror.ease, ease);
        p.hero.hp = hp;
        let mut outs = Vec::new();
        for i in 0..2 {
            let at = p.mirror.now as u32;
            let zone = Zone {
                at,
                kind: ZoneKind::Hazard(0),
                pos: p.hero.pos.into(),
                radius: 32,
                windup: 0,
                life: 0,
                damage,
            };
            p.mirror.take(&t.content, &ServerMsg::Zone(zone));
            for _ in 0..if i == 0 { 150 } else { 30 } {
                p.mirror.step(&t.content, FRAME);
                outs.extend(p.hero.step(FRAME, &Input::default(), &mut p.mirror));
                // (Somebody is near all the time: it is one fight.)
            }
        }
        (outs, p.hero.hp, p.hero.downed)
    };
    let hurt = |o: &[Out]| {
        o.iter()
            .find_map(|o| match o {
                Out::Hurt { amount } => Some(*amount),
                _ => None,
            })
            .unwrap()
    };
    let (gentle, normal, hard) = (
        blow(GENTLE, 900.0, 100),
        blow(NORMAL, 900.0, 100),
        blow(HARD, 900.0, 100),
    );
    assert_eq!(
        (hurt(&gentle.0), hurt(&normal.0), hurt(&hard.0)),
        (25.0, 100.0, 135.0)
    );
    let (outs, _, down) = blow(GENTLE, 20.0, 400);
    assert!(
        outs.iter().any(|o| matches!(o, Out::Spared)) && down,
        "once, not twice"
    );
    let (outs, _, down) = blow(NORMAL, 20.0, 400);
    assert!(!outs.iter().any(|o| matches!(o, Out::Spared)) && down);
}

/// Whoever goes down three times at one place is asked once whether they want it gentler.
#[test]
fn a_gentle_world_is_offered_once() {
    let mut t = small(3);
    t.join("Ada");
    t.join("Bryn");
    t.players.iter_mut().for_each(|p| p.passive = true);
    t.run(0.3, |_| false);
    let falls = |t: &mut Table, k: usize, at: V2| {
        let p = &mut t.players[k];
        (p.hero.pos, p.hero.hp) = (at, 1.0);
        let me = p.id;
        let blow = Zone {
            at: p.mirror.now as u32,
            kind: ZoneKind::Attack { kind: 1, attack: 0 },
            pos: at.into(),
            radius: 40,
            windup: 0,
            life: 500,
            damage: 200,
        };
        let c = t.content.clone();
        p.mirror.take(&c, &ServerMsg::Zone(blow));
        assert!(t.run(4.0, |t| t.players[k].hero.downed), "down");
        // (Until the world has heard of it.)
        t.run(0.3, |_| false);
        let up = ServerMsg::Lifted {
            player: me,
            by: None,
        };
        let p = &mut t.players[k];
        p.hero.take(&p.mirror, &up);
        p.mirror.dangers.clear();
        p.hero.hp = 9999.0;
        t.run(2.0, |_| false);
        assert!(!t.players[k].hero.downed);
    };
    let here = v2(-4.0, 4.0);
    falls(&mut t, 0, here);
    falls(&mut t, 0, here + v2(3.0, 0.0));
    assert!(!t.players[0].hero.struggles(&t.players[0].mirror));
    falls(&mut t, 0, here);
    let p = &mut t.players[0];
    assert!(p.hero.struggles(&p.mirror));
    p.hero.gentle_asked();
    assert!(!p.hero.struggles(&p.mirror));
    // (A guest has no say in it.)
    for _ in 0..3 {
        falls(&mut t, 1, here);
    }
    assert!(!t.players[1].hero.struggles(&t.players[1].mirror));
}

/// Two who stand still on the very same spot are a heap nobody can read.
#[test]
fn friends_who_stand_still_make_room_for_each_other() {
    let foes = std::fs::read_to_string("../../godot/data/foes.json").unwrap();
    let mut t = Table::with(other(&foes), 4);
    for n in ["Ada", "Bryn", "Cass"] {
        t.join(n);
    }
    for p in &mut t.players {
        p.passive = true;
    }
    // (They come in beside each other; and only when all is quiet does it matter how one stands.)
    t.run(2.5, |_| false);
    t.players
        .iter_mut()
        .for_each(|p| p.hero.pos = v2(10.0, 5.0));
    let gaps = |t: &Table| {
        let at: Vec<V2> = t.players.iter().map(|p| p.hero.pos).collect();
        [at[0].dist(at[1]), at[1].dist(at[2]), at[0].dist(at[2])]
    };
    assert!(t.players.iter().all(|p| p.hero.at_ease(&p.mirror)));
    t.run(0.4, |_| false);
    assert!(gaps(&t).iter().any(|g| *g < 0.6), "gently: {:?}", gaps(&t));
    t.run(6.0, |_| false);
    let apart = gaps(&t);
    assert!(apart.iter().all(|g| (0.8..3.0).contains(g)), "{apart:?}");
    // And then they stand.
    let was: Vec<V2> = t.players.iter().map(|p| p.hero.pos).collect();
    t.run(2.0, |_| false);
    for (p, was) in t.players.iter().zip(was) {
        let off = p.hero.pos.dist(was);
        assert!(off < 0.1, "{off}: {apart:?}");
    }
}

/// Each of four has as much of a boss as one alone: he stands longer, in health and in armour, and
/// it is the same part of both when somebody comes in the middle.
#[test]
fn a_boss_grows_with_those_who_come() {
    let mut t = small(3);
    t.join("Ada");
    t.world.open_ways(&[(2, 7)]);
    let go = ClientMsg::Travel { area: 2, way: 1 };
    t.world.handle(PlayerId(0), go.clone());
    t.players[0].passive = true;
    t.run(0.2, |_| false);
    let id = t.world.put(2, "old_harrow", v2(76.5, -70.0)).unwrap();
    let of = |t: &Table| {
        let f = t.world.foes(2).iter().find(|f| f.id == id).unwrap();
        (f.hp, f.hp_max, f.armour)
    };
    let alone = of(&t);
    let friend = t.join("Bryn");
    t.world.handle(friend, go);
    t.players[1].passive = true;
    t.run(0.2, |_| false);
    let two = of(&t);
    for (a, b) in [(alone.0, two.0), (alone.1, two.1), (alone.2, two.2)] {
        assert!((b / a - 1.85).abs() < 0.02, "{alone:?} {two:?}");
    }
    t.leave(friend);
    t.run(0.2, |_| false);
    let again = of(&t);
    assert!((again.2 / alone.2 - 1.0).abs() < 0.01 && (again.1 / alone.1 - 1.0).abs() < 0.01);
}
