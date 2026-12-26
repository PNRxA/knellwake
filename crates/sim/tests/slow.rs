//! Somebody who plays such a game for the first time: slow, and overlooks things.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

#[derive(Debug, Default)]
struct Played {
    secs: f32,
    blows: usize,
    hits: usize,
    falls: u32,
    packs: usize,
    lost: f32,
}

/// Goes straight through this map, alone.
fn plays(c: &std::sync::Arc<Content>, key: &str, (slow, ease): (f64, u8), seed: u64) -> Played {
    let area = &c.area_by_key(key).unwrap().def;
    let mut t = Table::with(c.clone(), seed);
    let mut rng = geom::Rng::new(seed);
    t.world.set_ease(ease);
    t.world.open_ways(&[(area.id, 1)]);
    let id = t.join("Ada");
    let p = &mut t.players[0];
    p.hero.save.sheet.level = area.level;
    p.hero.dress();
    p.hero.hp = p.hero.stats.hp;
    (p.bot.explore, p.bot.lapse, p.bot.slow) = (true, 0.25, slow);
    let n = (2 * u32::from(area.level)).min(14) * u32::from(area.level > 1);
    let bag = (0..n).filter_map(|_| loot::roll(&c.loot, area.level, (0, 1.0), &mut rng));
    p.bag = bag.collect();
    let to = ClientMsg::Travel {
        area: area.id,
        way: 0,
    };
    t.world.handle(id, to);
    t.run(0.5, |_| false);
    let mut sum = Played::default();
    let main = area.groups.iter().enumerate().filter(|(_, g)| !g.side);
    let main = main.fold(0u32, |b, (i, _)| b | 1 << i);
    let (from, mut hurt) = (t.time, 0.0);
    let ok = t.run(2400.0, |t| {
        let p = &t.players[0];
        sum.hits += usize::from(p.hurt > hurt);
        hurt = p.hurt;
        let m = &p.mirror;
        let story = area.events.iter().enumerate();
        let mut story = story.filter(|(_, e)| e.story && !e.side);
        let done = |i: usize| m.events.get(i).is_some_and(|e| e.0 == EventState::Done);
        m.area.cleared & main == main && story.all(|(i, _)| done(i))
    });
    let p = &t.players[0];
    assert!(ok, "{key}: does not get through at {:?}", p.hero.pos);
    let told = |m: &&ServerMsg| matches!(m, ServerMsg::Telegraph { .. });
    sum.blows = p.heard.iter().filter(told).count();
    (sum.secs, sum.falls) = (t.time - from, p.downs);
    sum.packs = p.mirror.area.cleared.count_ones() as usize;
    sum.lost = p.hurt / p.hero.stats.hp;
    sum
}

fn act(slow: f64, ease: u8, seeds: u64) -> Played {
    let c = Content::everything().unwrap();
    let mut all = Played::default();
    let maps = c.areas.iter().map(|a| &a.def);
    for a in maps.filter(|a| a.act == 1 && !a.groups.is_empty()) {
        let mut one = Played::default();
        for seed in 1..=seeds {
            let p = plays(&c, &a.key, (slow, ease), seed);
            one.secs += p.secs;
            one.blows += p.blows;
            one.hits += p.hits;
            one.falls += p.falls;
            one.packs += p.packs;
            one.lost += p.lost;
        }
        println!("  {}: {one:?}", a.key);
        all.secs += one.secs;
        all.blows += one.blows;
        all.hits += one.hits;
        all.falls += one.falls;
        all.packs += one.packs;
        all.lost += one.lost;
    }
    println!(
        "slow {slow}, ease {ease}: {:.1} % of the blows hit, {:.0} % lost a pack, {:.1} falls an act, {:.0} s",
        all.hits as f32 / all.blows as f32 * 100.0,
        all.lost / all.packs as f32 * 100.0,
        all.falls as f32 / seeds as f32,
        all.secs / seeds as f32
    );
    all
}

#[test]
#[ignore = "only measures"]
fn how_slow_one_may_be() {
    for ease in [NORMAL, GENTLE] {
        for slow in [0.0, 300.0, 450.0, 600.0] {
            act(slow, ease, 3);
        }
    }
}

/// On gentle even somebody who needs 0.6 s, and overlooks one blow in four, gets through the end of
/// the first act.
#[test]
fn the_first_act_is_there_for_everybody() {
    let c = Content::everything().unwrap();
    let mut falls = 0;
    for key in ["undercroft", "belfry_court"] {
        for seed in 1..=2 {
            let p = plays(&c, key, (600.0, GENTLE), seed);
            println!("{key}: {p:?}");
            falls += p.falls;
        }
    }
    assert!(falls <= 2, "{falls} falls");
}

/// Somebody, or four, before a boss, with everything else in the map done: at which try they win, and
/// for how many seconds that try fought.
fn before(
    c: &std::sync::Arc<Content>,
    boss: &str,
    players: usize,
    (slow, ease): (f64, u8),
    seed: u64,
) -> (u32, f32) {
    let has = |g: &GroupDef| g.waves.iter().flatten().any(|s| s.foe == boss);
    let area = c
        .areas
        .iter()
        .find(|a| a.def.act < 4 && a.def.groups.iter().any(has));
    let area = &area.unwrap().def;
    let i = area.groups.iter().position(has).unwrap();
    let key = &area.groups[i].key;
    let zone = v2(area.groups[i].zone[0], area.groups[i].zone[1]);
    let ways = area.waypoints.iter().enumerate();
    let ways = ways.filter(|(_, w)| !w.after.contains(key));
    let near = ways.min_by(|a, b| a.1.at.dist(zone).total_cmp(&b.1.at.dist(zone)));
    let way = near.unwrap().0;
    let all = (1u64 << area.groups.len()) - 1;
    let mut save = Save {
        ways: vec![(area.id, 1 << way)],
        quiet: vec![(0, area.id, (all & !(1 << i)) as u32)],
        at: Some((area.id, way as u8)),
        ..Save::default()
    };
    for e in area.events.iter().filter(|e| e.story) {
        save.story.insert(format!("{}/{}", area.key, e.key), 0);
    }
    let mut t = Table::with(c.clone(), seed);
    let mut rng = geom::Rng::new(seed * 7);
    t.world.set_ease(ease);
    t.world.begin(&save);
    for k in 0..players {
        t.join(["Ada", "Bryn", "Cass", "Dorn"][k]);
        let p = &mut t.players[k];
        p.hero.save.sheet.level = area.level;
        p.hero.dress();
        p.hero.hp = p.hero.stats.hp;
        // (Below 0: they never get out of the way at all.)
        (p.bot.lapse, p.bot.slow, p.bot.careless) = (0.25, slow.max(0.0), slow < 0.0);
        p.bot.branch = Some([Branch::Blade, Branch::Bell, Branch::Rose][(k + seed as usize) % 3]);
        let bag = (0..14).filter_map(|_| loot::roll(&c.loot, area.level, (0, 1.0), &mut rng));
        p.bag = bag.collect();
    }
    // (Dressed first, and then in full health.)
    for p in &mut t.players {
        p.bot.tidy(c, &mut p.hero, std::mem::take(&mut p.bag));
        p.hero.hp = p.hero.stats.hp;
    }
    let kind = c.foes.iter().find(|f| f.key == boss).unwrap().id;
    let (mut falls, mut was, mut began) = (0, 0, None);
    let won = t.run(1800.0, |t| {
        // (All are down: from the beginning.)
        let wakes = |m: &&ServerMsg| matches!(m, ServerMsg::Wake { .. });
        let now = t.players[0].heard.iter().filter(wakes).count();
        if now > was {
            (was, falls, began) = (now, falls + 1, None);
        }
        let foes = t.players[0].mirror.foes.values();
        let mut foes = foes.filter(|f| f.snap.kind == kind);
        if began.is_none() && foes.any(|f| f.snap.act != Act::Idle) {
            began = Some(t.time);
        }
        t.players[0].mirror.area.cleared >> i & 1 == 1
    });
    if !won {
        return (99, 0.0);
    }
    (falls + 1, t.time - began.unwrap_or(t.time))
}

/// `BOSS=the_reeve cargo test --release -p knell-sim --test slow how_often -- --ignored --nocapture`
/// (without `BOSS`: all of them)
#[test]
#[ignore = "only measures"]
fn how_often_a_boss_is_tried() {
    let c = Content::everything().unwrap();
    let who = [
        (1, -1.0, NORMAL),
        (1, 0.0, NORMAL),
        (1, 450.0, NORMAL),
        (1, 600.0, NORMAL),
        (1, 450.0, GENTLE),
        (1, 600.0, GENTLE),
        (4, 0.0, NORMAL),
        (4, 450.0, NORMAL),
    ];
    let all = [
        "the_heap",
        "choirmaster",
        "wheelbearer",
        "the_reeve",
        "mother_rook",
        "old_harrow",
        "harbourmaster",
        "eel_father",
        "tidewife",
    ];
    let only = std::env::var("BOSS").unwrap_or_default();
    let all = all.into_iter().filter(|b| b.contains(&only));
    let all: Vec<_> = all.collect();
    const RUNS: u64 = 24;
    std::thread::scope(|s| {
        for part in 0..4 {
            let (c, all) = (&c, &all);
            s.spawn(move || {
                let cases = all.iter().flat_map(|b| who.iter().map(move |w| (b, w)));
                for (boss, &(n, slow, ease)) in cases.skip(part).step_by(4) {
                    let runs: Vec<_> = (1..=RUNS).map(|k| before(c, boss, n, (slow, ease), k)).collect();
                    let at = |k: u32| runs.iter().filter(|r| r.0 == k).count() as f32 / RUNS as f32 * 100.0;
                    let later = 100.0 - at(1) - at(2) - at(3);
                    let secs = runs.iter().map(|r| r.1).sum::<f32>() / RUNS as f32;
                    println!(
                        "{boss:12} players {n}, slow {slow:3}, ease {ease}: 1st {:3.0} %, 2nd {:3.0} %, 3rd {:3.0} %, later {later:3.0} %; the fight {secs:.0} s",
                        at(1), at(2), at(3)
                    );
                }
            });
        }
    });
}

/// Falls and minutes of one who goes everywhere alone, in each map of an act, over some seeds.
/// `ACT=3 cargo test --release -p knell-sim --test slow falls_on -- --ignored --nocapture`
#[test]
#[ignore = "only measures"]
fn falls_on_the_way() {
    let c = Content::everything().unwrap();
    let act = std::env::var("ACT").ok().and_then(|a| a.parse().ok());
    let act = act.unwrap_or(3u8);
    let areas = c.areas.iter().map(|a| &a.def);
    let areas = areas.filter(|a| a.act == act && !a.groups.is_empty() && !a.side);
    let areas: Vec<_> = areas.collect();
    const RUNS: u64 = 8;
    std::thread::scope(|s| {
        for part in 0..4 {
            let (c, areas) = (&c, &areas);
            s.spawn(move || {
                for area in areas.iter().skip(part).step_by(4) {
                    let runs: Vec<_> = (1..=RUNS).map(|k| on_the_way(c, area, k)).collect();
                    let downs: Vec<_> = runs.iter().map(|r| r.1).collect();
                    let secs = runs.iter().map(|r| r.0).sum::<f32>() / RUNS as f32;
                    let falls = downs.iter().sum::<u32>() as f32 / RUNS as f32;
                    println!(
                        "{:16} falls {falls:.1} {downs:?}, {:.0} min, where {:?}",
                        area.key,
                        secs / 60.0,
                        runs.iter().flat_map(|r| &r.2).fold(
                            std::collections::BTreeMap::new(),
                            |mut m, k| {
                                *m.entry(k.as_str()).or_insert(0) += 1;
                                m
                            }
                        )
                    );
                }
            });
        }
    });
}

/// Seconds, falls, and the group each of them was nearest to.
fn on_the_way(c: &std::sync::Arc<Content>, area: &AreaDef, seed: u64) -> (f32, u32, Vec<String>) {
    let mut t = Table::with(c.clone(), seed);
    let mut rng = geom::Rng::new(seed * 7);
    let id = t.join("Ada");
    let p = &mut t.players[0];
    p.hero.save.sheet.level = area.level;
    p.hero.dress();
    (p.bot.explore, p.bot.thorough, p.bot.lapse) = (true, true, 0.25);
    p.bot.branch = Some([Branch::Blade, Branch::Bell, Branch::Rose][seed as usize % 3]);
    let bag = (0..14).filter_map(|_| loot::roll(&c.loot, area.level, (0, 1.0), &mut rng));
    p.bot.tidy(c, &mut p.hero, bag.collect());
    p.hero.hp = p.hero.stats.hp;
    t.world.open_ways(&[(area.id, 1)]);
    let go = ClientMsg::Travel {
        area: area.id,
        way: 0,
    };
    t.world.handle(id, go);
    t.run(0.5, |_| false);
    let all = (1u64 << area.groups.len()) - 1;
    let (mut was, mut places) = (0, Vec::new());
    t.run(3000.0, |t| {
        let p = &t.players[0];
        if p.downs > was {
            was = p.downs;
            let off = |g: &&GroupDef| p.hero.pos.dist(v2(g.zone[0], g.zone[1]));
            let near = area.groups.iter().min_by(|a, b| off(a).total_cmp(&off(b)));
            places.push(near.unwrap().key.clone());
        }
        u64::from(p.mirror.area.cleared) == all
    });
    (t.time, t.players[0].downs, places)
}
