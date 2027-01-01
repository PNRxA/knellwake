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
    for key in ["undercroft", "high_table"] {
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
        p.bot.branch = Some([Branch::Blade, Branch::Bowl, Branch::Rose][(k + seed as usize) % 3]);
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
        (1, -1.0, GENTLE),
        (4, -1.0, GENTLE),
        (2, 450.0, NORMAL),
        (4, -1.0, NORMAL),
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
    // (`CLUMSY=1`: only those who never dodge, in a gentle world.)
    let clumsy = std::env::var("CLUMSY").is_ok();
    let who = who
        .into_iter()
        .filter(|w| !clumsy || w.1 < 0.0 && w.2 == GENTLE);
    let who: Vec<_> = who.collect();
    let only = std::env::var("BOSS").unwrap_or_default();
    let all = all.into_iter().filter(|b| b.contains(&only));
    let all: Vec<_> = all.collect();
    let some = std::env::var("RUNS").ok().and_then(|n| n.parse().ok());
    let times = some.unwrap_or(24u64);
    std::thread::scope(|s| {
        for part in 0..4 {
            let (c, all, who) = (&c, &all, &who);
            s.spawn(move || {
                let cases = all.iter().flat_map(|b| who.iter().map(move |w| (b, w)));
                for (boss, &(n, slow, ease)) in cases.skip(part).step_by(4) {
                    let runs: Vec<_> = (1..=times).map(|k| before(c, boss, n, (slow, ease), k)).collect();
                    let at = |k: u32| runs.iter().filter(|r| r.0 == k).count() as f32 / times as f32 * 100.0;
                    let later = 100.0 - at(1) - at(2) - at(3);
                    let secs = runs.iter().map(|r| r.1).sum::<f32>() / times as f32;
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
    p.bot.branch = Some([Branch::Blade, Branch::Bowl, Branch::Rose][seed as usize % 3]);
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

/// One map, from its beginning to its end on the way that has to be gone.
struct Way {
    secs: f32,
    /// Of all who were there.
    falls: u32,
    /// How often all of them were down at once.
    wipes: u32,
    /// Part of their health that each lost to a pack, bosses left out.
    lost: f32,
    /// What each of them drank; seconds of fighting without any left; and what they had when a boss woke, 0..=3 (or at
    /// the end).
    drunk: f32,
    dry: f32,
    left: f32,
    /// The largest part of anybody's health that went within one second, and within three; bosses
    /// left out.
    burst: [f32; 2],
}

fn way(
    c: &std::sync::Arc<Content>,
    area: &AreaDef,
    players: usize,
    (slow, ease): (f64, u8),
    seed: u64,
) -> Way {
    let mut t = Table::with(c.clone(), seed);
    let mut rng = geom::Rng::new(seed * 7);
    t.world.set_ease(ease);
    for k in 0..players {
        let id = t.join(["Ada", "Bryn", "Cass", "Dorn"][k]);
        let p = &mut t.players[k];
        p.hero.save.sheet.level = area.level;
        p.hero.dress();
        p.bot.explore = true;
        (p.bot.lapse, p.bot.slow, p.bot.careless) = (0.25, slow.max(0.0), slow < 0.0);
        p.bot.branch = Some([Branch::Blade, Branch::Bowl, Branch::Rose][(k + seed as usize) % 3]);
        let n = (2 * u32::from(area.level)).min(14) * u32::from(area.level > 1);
        let bag = (0..n).filter_map(|_| loot::roll(&c.loot, area.level, (0, 1.0), &mut rng));
        p.bot.tidy(c, &mut p.hero, bag.collect());
        p.hero.hp = p.hero.stats.hp;
        t.world.open_ways(&[(area.id, 1)]);
        let go = ClientMsg::Travel {
            area: area.id,
            way: 0,
        };
        t.world.handle(id, go);
    }
    t.run(0.5, |_| false);
    let boss = |g: &GroupDef| {
        let mut all = g.waves.iter().flatten();
        all.any(|s| c.foes[c.foe_index(&s.foe).unwrap()].is_boss())
    };
    let main = area.groups.iter().enumerate().filter(|(_, g)| !g.side);
    let main = main.fold(0u32, |b, (i, _)| b | 1 << i);
    let hurt = |t: &Table| {
        let one = |p: &trial::One| p.hurt / p.hero.stats.hp;
        t.players.iter().map(one).sum::<f32>() / players as f32
    };
    let (mut was, mut before, mut lost, mut packs) = (0, 0.0, 0.0, 0);
    let (mut wakes, mut heard) = (0, 0);
    // Of each: when, and how much they had lost in all by then.
    let mut second = vec![std::collections::VecDeque::from([(0.0, 0.0)]); players];
    let mut burst = [0.0f32; 2];
    let mut left = None;
    let have = |t: &Table| {
        let one = |p: &trial::One| f32::from(p.hero.flask().left) + p.hero.flask().part;
        t.players.iter().map(one).sum::<f32>() / players as f32
    };
    t.run(5400.0, |t| {
        let p = &t.players[0];
        if left.is_none() && p.mirror.area.boss.is_some() {
            left = Some(have(t));
        }
        for m in &p.heard[heard.min(p.heard.len())..] {
            wakes += u32::from(matches!(m, ServerMsg::Wake { .. }));
        }
        heard = p.heard.len();
        for (p, all) in t.players.iter().zip(&mut second) {
            let hurt = p.hurt / p.hero.stats.hp;
            while all.front().is_some_and(|x: &(f32, f32)| x.0 < t.time - 3.0) {
                all.pop_front();
            }
            let awake = p.mirror.foes.values().filter(|f| !f.is_calm());
            let mut kinds = awake.filter_map(|f| c.foe(f.snap.kind));
            if !kinds.any(|d| d.is_boss()) {
                for (b, secs) in burst.iter_mut().zip([1.0, 3.0]) {
                    let from = all.iter().find(|x| x.0 >= t.time - secs);
                    *b = b.max(hurt - from.map_or(hurt, |x| x.1));
                }
            }
            all.push_back((t.time, hurt));
        }
        let now = p.mirror.area.cleared;
        if now != was {
            let new = now & !was;
            let part = hurt(t) - before;
            before += part;
            let ours = area
                .groups
                .iter()
                .enumerate()
                .filter(|(i, _)| new >> i & 1 == 1);
            if ours.clone().all(|(_, g)| !boss(g)) {
                (lost, packs) = (lost + part, packs + ours.count());
            }
            was = now;
        }
        now & main == main
    });
    Way {
        secs: t.time,
        falls: t.players.iter().map(|p| p.downs).sum(),
        wipes: wakes,
        lost: lost / packs.max(1) as f32,
        burst,
        drunk: t.players.iter().map(|p| p.drunk as f32).sum::<f32>() / players as f32,
        dry: t.players.iter().map(|p| p.dry).sum::<f32>() / players as f32,
        left: left.unwrap_or_else(|| have(&t)),
    }
}

/// Every map of the release for one, two and four, on normal and gentle, for slow people and for
/// some who never dodge. `MAP=rowanfall` for one of them, `RUNS=4`.
#[test]
#[ignore = "only measures"]
fn how_each_map_is() {
    let c = Content::game().unwrap();
    let only = std::env::var("MAP").unwrap_or_default();
    let runs = std::env::var("RUNS").ok().and_then(|n| n.parse().ok());
    let runs = runs.unwrap_or(4u64);
    let areas = c.areas.iter().map(|a| &a.def);
    let areas = areas.filter(|a| c.released(a.act) && !a.groups.is_empty() && !a.side);
    let areas: Vec<_> = areas
        .filter(|a| only.is_empty() || only.split(',').any(|k| k == a.key))
        .collect();
    let mut cases = Vec::new();
    if let Ok(who) = std::env::var("WHO") {
        // (`WHO=1:450,4:0`: players and how slow they are.)
        for w in who.split(',') {
            let (n, slow) = w.split_once(':').expect("players:slow");
            cases.push((n.parse().unwrap(), slow.parse().unwrap(), NORMAL));
        }
    } else if std::env::var("FOUR").is_ok() {
        // (Only what packs cost: slow ones and good ones, alone and together.)
        cases.extend([1, 2, 3, 4].map(|n| (n, 450.0, NORMAL)));
        cases.extend([1, 4].map(|n| (n, 0.0, NORMAL)));
    } else {
        for ease in [NORMAL, GENTLE] {
            for slow in [450.0, -1.0] {
                cases.extend([1, 2, 4].map(|n| (n, slow, ease)));
            }
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let (Some(a), (n, slow, ease)) =
                        (areas.get(i / cases.len()), cases[i % cases.len()])
                    else {
                        return;
                    };
                    let all: Vec<_> = (1..=runs).map(|k| way(&c, a, n, (slow, ease), k)).collect();
                    let mean = |f: &dyn Fn(&Way) -> f32| all.iter().map(f).sum::<f32>() / runs as f32;
                    println!(
                        "MAP {} players {n} slow {slow} ease {ease} min {:.1} falls {:.2} wipes {:.2} lost {:.0} second {:.0} three {:.0} drunk {:.1} dry {:.0} left {:.1}",
                        a.key,
                        mean(&|w| w.secs) / 60.0,
                        mean(&|w| w.falls as f32) / n as f32,
                        mean(&|w| w.wipes as f32),
                        mean(&|w| w.lost) * 100.0,
                        all.iter().map(|w| w.burst[0]).fold(0.0, f32::max) * 100.0,
                        all.iter().map(|w| w.burst[1]).fold(0.0, f32::max) * 100.0,
                        mean(&|w| w.drunk),
                        mean(&|w| w.dry),
                        mean(&|w| w.left)
                    );
                }
            });
        }
    });
}

/// Nobody appears out of nothing where the far view reaches: about 10.5 m to each side, 10.7 m up and 10.4 m down, and the
/// camera runs ahead by up to 2.6 m to the side and 2.2 m up and down. Who climbs out of the ground or is thrown may.
#[test]
fn nobody_appears_out_of_nothing_in_the_far_view() {
    let c = Content::everything().unwrap();
    let mut seen_all = 0;
    for a in c.areas.iter().map(|a| &a.def) {
        if a.groups.is_empty() {
            continue;
        }
        let mut t = Table::with(c.clone(), 7);
        t.world.set_ease(GENTLE);
        t.world.open_ways(&[(a.id, 1)]);
        let id = t.join("Ada");
        let p = &mut t.players[0];
        p.hero.save.sheet.level = 40;
        p.hero.dress();
        p.hero.hp = p.hero.stats.hp;
        p.bot.explore = true;
        t.world.handle(id, ClientMsg::Travel { area: a.id, way: 0 });
        t.run(1.0, |_| false);
        let mut known = std::collections::BTreeSet::new();
        let (from, mut near) = (t.time, Vec::new());
        t.run(120.0, |t| {
            let p = &t.players[0];
            for (id, f) in &p.mirror.foes {
                if !known.insert(*id) || t.time - from < 0.5 {
                    continue;
                }
                seen_all += 1;
                let def = c.foe(f.snap.kind).unwrap();
                let made = matches!(f.snap.act, Act::Rise | Act::Hidden) || def.thing || def.flies;
                let off = f.pos - p.hero.pos;
                if !made && off.x.abs() < 13.6 && off.z > -12.9 && off.z < 12.6 {
                    near.push((def.key.clone(), f.snap.act, off));
                }
            }
            false
        });
        assert!(near.is_empty(), "{}: {near:?}", a.key);
    }
    assert!(seen_all > 500, "{seen_all}");
}

/// A pack costs each of four about what it costs one alone: at least two thirds of it, and not much more. An average over
/// maps and worlds; a single one says nothing.
#[test]
fn a_pack_is_as_hard_for_four_as_for_one() {
    let c = Content::game().unwrap();
    let worlds: u64 = 4;
    let lost = |n: usize| {
        let maps = ["almonry", "graveyard", "scriptorium"];
        let all = maps.map(|key| {
            let area = &c.area_by_key(key).unwrap().def;
            let one = |seed| way(&c, area, n, (450.0, NORMAL), seed).lost;
            let mean = (1..=worlds).map(one).sum::<f32>() / worlds as f32;
            println!("{key}, {n}: {:.1} % a pack", mean * 100.0);
            mean
        });
        all.iter().sum::<f32>() / maps.len() as f32
    };
    let (one, four) = std::thread::scope(|s| {
        let one = s.spawn(|| lost(1));
        let four = lost(4);
        (one.join().unwrap(), four)
    });
    println!(
        "alone {:.1} %, each of four {:.1} %",
        one * 100.0,
        four * 100.0
    );
    assert!((0.67..1.4).contains(&(four / one)), "{one} {four}");
}
