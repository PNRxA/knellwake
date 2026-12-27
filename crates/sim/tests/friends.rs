//! Friends who fall, and whether they are helped up again while the fight goes on.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

#[derive(Debug, Default)]
struct Falls {
    all: usize,
    /// Up again by a friend, within ten seconds, and at all.
    soon: usize,
    up: usize,
    /// Everybody was down.
    wiped: usize,
    /// Seconds until they were up, all together.
    secs: f32,
    /// So many others fell meanwhile.
    more: usize,
}

/// Four play this area, and again and again one of them is brought to fall in the middle of a fight.
fn falls(key: &str, seed: u64, secs: f32, sum: &mut Falls) {
    let c = Content::game().unwrap();
    let area = &c.area_by_key(key).unwrap().def;
    let mut t = Table::with(c.clone(), seed);
    let mut rng = geom::Rng::new(seed);
    t.world.open_ways(&[(area.id, 1)]);
    for n in ["Ada", "Bryn", "Cass", "Dorn"] {
        let id = t.join(n);
        let p = t.players.last_mut().unwrap();
        p.hero.save.sheet.level = area.level;
        p.hero.dress();
        p.hero.hp = p.hero.stats.hp;
        (p.bot.explore, p.bot.lapse) = (true, 0.25);
        let n = if area.level == 1 { 0 } else { 14 };
        let bag = (0..n).filter_map(|_| loot::roll(&c.loot, area.level, (0, 1.0), &mut rng));
        p.bag = bag.collect();
        let to = knell_protocol::ClientMsg::Travel {
            area: area.id,
            way: 0,
        };
        t.world.handle(id, to);
    }
    t.run(0.5, |_| false);
    let end = t.time + secs;
    // Who is to fall, who lies there and since when, and until when nobody else has to.
    let (mut next, mut lies, mut pause): (Option<usize>, Option<(usize, f32)>, f32) =
        (None, None, 0.0);
    let mut downs = 0;
    while t.time < end {
        let fights = |p: &One| {
            let near = p.mirror.foes.values();
            let near = near.filter(|f| !f.is_calm() && f.pos.dist(p.hero.pos) < 8.0);
            near.count() >= 4
        };
        if next.is_none() && lies.is_none() && t.time > pause {
            let k = rng.below(4);
            next = Some(k).filter(|k| !t.players[*k].hero.downed && fights(&t.players[*k]));
        }
        if let Some(k) = next {
            let p = &mut t.players[k];
            p.hero.hp = p.hero.hp.min(1.0);
            p.bot.careless = true;
            if !fights(p) {
                p.bot.careless = false;
                next = None;
            }
        }
        t.frame();
        if let Some(k) = next.filter(|k| t.players[*k].hero.downed) {
            t.players[k].bot.careless = false;
            (next, lies) = (None, Some((k, t.time)));
            downs = t.players.iter().map(|p| p.downs).sum();
            sum.all += 1;
        }
        let Some((k, since)) = lies else { continue };
        let all = t.players.iter().all(|p| p.hero.downed);
        if all || !t.players[k].hero.downed {
            let took = t.time - since;
            sum.wiped += usize::from(all);
            if !all {
                sum.up += 1;
                sum.soon += usize::from(took < 10.0);
                sum.secs += took;
            }
            sum.more += t.players.iter().map(|p| p.downs).sum::<u32>() as usize - downs as usize;
            (lies, pause) = (None, t.time + 6.0);
        }
    }
}

#[test]
fn whoever_falls_in_a_fight_is_helped_up_in_it() {
    let mut sum = Falls::default();
    for key in ["graveyard", "scriptorium", "belfry_court"] {
        let mut one = Falls::default();
        for seed in 1..=2 {
            falls(key, seed, 240.0, &mut one);
        }
        println!("{key}: {one:?}");
        sum.all += one.all;
        sum.soon += one.soon;
        sum.up += one.up;
        sum.wiped += one.wiped;
        sum.secs += one.secs;
        sum.more += one.more;
    }
    println!("{sum:?}, {:.1} s", sum.secs / sum.up.max(1) as f32);
    // (When any blow began it anew: 80 %, 41 % and 12 % of 108.)
    assert!(sum.all >= 25, "{sum:?}");
    assert!(sum.up * 100 >= sum.all * 85, "{sum:?}");
    assert!(sum.soon * 100 >= sum.all * 55, "{sum:?}");
    assert!(sum.wiped * 100 <= sum.all * 12, "{sum:?}");
}

/// The game offers a gentler world to whoever is stuck: also at a boss with much room around it, also
/// among friends, where the host is asked and not the others. A yes counts at once for everybody, in
/// the middle of the world as it is, and nothing is lost by it.
#[test]
fn a_gentler_world_is_offered_and_costs_nothing() {
    let c = Content::game().unwrap();
    let area = c.area_by_key("threshing_hill").unwrap();
    let boss = |g: &GroupDef| g.key == "threshing";
    let at = area.def.groups.iter().position(boss).unwrap();
    let mut save = Save {
        ways: vec![(area.def.id, 0b1111)],
        at: Some((area.def.id, 2)),
        quiet: vec![(0, area.def.id, ((1u32 << at) - 1) & !1)],
        ..Default::default()
    };
    save.story.insert("threshing_hill/posts".into(), 0);
    let mut t = Table::with(c.clone(), 4);
    t.world.begin(&save);
    for name in ["Ada", "Bryn", "Cass"] {
        t.join(name);
    }
    t.players.iter_mut().for_each(|p| p.passive = true);
    t.run(1.0, |_| false);
    let zone = area.def.groups[at].zone;
    // They all go down before him three times, each time at another end of his place.
    for (k, off) in [v2(-11.0, 0.0), v2(11.0, 8.0), v2(0.0, -12.0)]
        .into_iter()
        .enumerate()
    {
        assert!(
            t.players.iter().all(|p| !p.hero.struggles(&p.mirror)),
            "{k}"
        );
        for p in &mut t.players {
            p.hero.pos = v2(zone[0], zone[1]) + off;
        }
        t.run(3.0, |_| false);
        let awake = |t: &Table| {
            let of = t.players[0].mirror.foes.values();
            of.filter(|f| !f.is_calm())
                .any(|f| c.foe(f.snap.kind).unwrap().is_boss())
        };
        assert!(awake(&t), "he sleeps");
        for p in &mut t.players {
            p.hero.pos = v2(zone[0], zone[1]) + off;
            p.hero.hp = 0.5;
        }
        // (Whatever hits them next is enough.)
        for _ in 0..4000 {
            for p in t.players.iter_mut().filter(|p| !p.hero.downed) {
                p.hero.pos = v2(zone[0], zone[1]) + off;
                p.hero.hp = p.hero.hp.min(0.5);
            }
            t.frame();
            if t.players.iter().all(|p| p.hero.downed) {
                break;
            }
        }
        assert!(
            t.players.iter().all(|p| p.hero.downed),
            "{k}: somebody stands"
        );
        assert!(t.run(8.0, |t| t.players.iter().all(|p| !p.hero.downed)));
    }
    let asked: Vec<bool> = t
        .players
        .iter()
        .map(|p| p.hero.struggles(&p.mirror))
        .collect();
    assert_eq!(asked, [true, false, false], "the host, and nobody else");
    // Yes.
    let state = |t: &Table| {
        let one = |p: &trial::One| {
            let a = p.mirror.area;
            let area = (a.area, a.cleared, a.open, a.ways);
            (area, p.mirror.story.clone(), p.hero.save.xp)
        };
        let all: Vec<_> = t.players.iter().map(one).collect();
        (all, t.world.story().clone())
    };
    let before = state(&t);
    t.players[0].hero.gentle_asked();
    t.world.set_ease(GENTLE);
    t.run(0.2, |_| false);
    assert_eq!(state(&t), before, "nothing begins anew");
    assert!(before.0[0].0.1 != 0);
    for p in &t.players {
        assert_eq!(p.mirror.ease, GENTLE);
        assert!(!p.hero.struggles(&p.mirror), "once is enough");
    }
    // It is remembered, whatever was answered.
    let text = t.players[0].hero.save.write();
    assert!(Save::read(&c, &text).unwrap().asked);
}

/// Snapshots and all other messages come on different ways: one from before may arrive after somebody has been told to have
/// gone to another area. They must not stand here for ever for that.
#[test]
fn a_late_snapshot_leaves_no_ghost_of_whoever_has_gone() {
    let mut t = small(3);
    t.join("Ada");
    let bea = t.join("Bea");
    t.run(1.0, |_| false);
    let (c, area) = (t.content.clone(), t.players[0].mirror.area.area);
    let state = t.players[0].mirror.friends[&bea]
        .state
        .expect("she is here");
    let now = t.world.now();
    let m = &mut t.players[0].mirror;
    let snapshot = |at, with: bool| {
        ServerMsg::Snapshot(Snapshot {
            at,
            area,
            players: with.then_some((bea, state)).into_iter().collect(),
            ..Snapshot::default()
        })
    };
    let elsewhere = c.areas.iter().map(|a| a.def.id).find(|a| *a != area);
    let moved = ServerMsg::Moved {
        player: bea,
        area: elsewhere.unwrap(),
    };
    m.take(&c, &moved);
    assert!(m.friends[&bea].state.is_none());
    m.take(&c, &snapshot(now + 50, true));
    m.take(&c, &snapshot(now + 100, false));
    assert!(m.friends[&bea].state.is_none(), "a ghost");
    // And here again.
    m.take(&c, &snapshot(now + 150, true));
    assert!(m.friends[&bea].state.is_some());
}
