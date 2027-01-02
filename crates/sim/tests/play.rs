//! The game as a whole, played by bots.

mod common;

use common::*;
use knell_sim::*;

struct Game {
    players: usize,
    seed: u64,
    /// How many ms before it lands the bots see a blow coming. 0: they don't care.
    reaction: f64,
    branch: Option<Branch>,
}

/// All areas, one after the other. How long it takes, and how often somebody went down.
/// Whether this is the last map of the release, and everything that stands on its way is cleared.
fn at_the_end(c: &Content, a: &knell_protocol::AreaState) -> bool {
    let groups = &c.area(a.area).unwrap().def.groups;
    let main = groups.iter().enumerate().filter(|(_, g)| !g.side);
    let main = main.fold(0u32, |b, (i, _)| b | 1 << i);
    a.area == last_map(c) && a.cleared & main == main
}

/// The last map of the release.
fn last_map(c: &Content) -> u8 {
    let mut open = c.areas.iter().filter(|a| c.released(a.def.act));
    open.rfind(|a| !a.def.side).unwrap().def.id
}

fn play_through(g: Game) -> (f32, u32) {
    let mut t = Table::new(g.seed);
    for i in 0..g.players {
        t.join(["Ada", "Bryn", "Cass", "Dorn"][i]);
        t.players[i].bot.reaction = g.reaction;
        t.players[i].bot.careless = g.reaction == 0.0;
        // (Whoever never dodges is offered a gentler world by the game, and takes it.)
        t.players[i].takes = g.reaction == 0.0;
        t.players[i].bot.branch = g.branch;
    }
    let mut told = (0, 0);
    // Falls before each boss once it is gentler.
    let (mut before, mut was) = (std::collections::BTreeMap::new(), 0);
    let done = t.run(8000.0, |t| {
        let p = &t.players[0];
        if p.downs > was {
            was = p.downs;
            let awake = p.mirror.foes.values().filter(|f| !f.is_calm());
            let mut kinds = awake.filter_map(|f| t.content.foe(f.snap.kind));
            if let Some(boss) = kinds.find(|d| d.is_boss() && p.mirror.ease == GENTLE) {
                *before.entry(boss.key.clone()).or_insert(0) += 1;
            }
        }
        let area = &p.mirror.area;
        let now = (area.area, area.cleared.count_ones());
        if now != told {
            told = now;
            println!(
                "  {:5.0} s: area {}, {} groups cleared, level {}, {} downs, {} items, took {:.0} (least {:.2}), dealt {:.0}, up to {} foes, {} gold",
                t.time, now.0, now.1, p.hero.save.sheet.level, p.downs, p.found.len(), p.hurt,
                p.least, p.dealt, p.crowd, p.hero.save.gold
            );
        }
        at_the_end(&t.content, &p.mirror.area)
    });
    let p = &t.players[0];
    // (Those that are in the way.)
    let foes = t.world.foes(told.0);
    let near = foes.iter().filter(|f| f.group < 90 && f.awake);
    let near: Vec<_> = near
        .map(|f| (f.id, f.def, f.group, f.act, f.pos, f.target))
        .collect();
    assert!(
        done,
        "stuck at {:?} with {told:?}, foes {near:?}, events {:?} {:?}",
        p.hero.pos, p.mirror.events, p.mirror.errands
    );
    // Whoever has taken the offer gets past any boss in three tries.
    println!(
        "  gentle: {}, falls before bosses then: {before:?}",
        t.world.ease() == GENTLE
    );
    assert!(before.values().all(|n| *n <= 2), "{before:?}");
    (t.time, t.players.iter().map(|p| p.downs).sum())
}

#[test]
fn a_lone_bot_clears_all_areas() {
    for (seed, reaction) in [(1, 420.0), (2, 420.0), (3, 180.0)] {
        let game = Game {
            players: 1,
            seed,
            reaction,
            branch: Some(Branch::Blade),
        };
        let (secs, downs) = play_through(game);
        println!("alone, seed {seed}, reaction {reaction}: {secs:.0} s, {downs} downs");
    }
}

#[test]
fn bots_clear_them_together() {
    for players in [2, 4] {
        let branch = Some(Branch::Bowl);
        let (secs, downs) = play_through(Game {
            players,
            seed: 7,
            reaction: 420.0,
            branch,
        });
        println!("{players} players: {secs:.0} s, {downs} downs");
    }
}

/// Each way to play gets through on its own: no worse than twice the time of the best.
#[test]
fn each_branch_of_the_tree_is_a_way_to_play() {
    let all = [Branch::Blade, Branch::Bowl, Branch::Rose].map(|b| {
        let runs = [31, 32].map(|seed| {
            play_through(Game {
                players: 1,
                seed,
                reaction: 300.0,
                branch: Some(b),
            })
        });
        let secs = (runs[0].0 + runs[1].0) / 2.0;
        println!("build {b:?}: {secs:.0} s, {} downs", runs[0].1 + runs[1].1);
        secs
    });
    let best = all.iter().copied().fold(f32::MAX, f32::min);
    assert!(all.iter().all(|s| *s < best * 1.6), "{all:?}");
}

/// Somebody who never dodges gets through, too, but not without a fall.
#[test]
fn a_careless_bot_falls_and_gets_there() {
    let mut downs = 0;
    for seed in 41..46 {
        let branch = Some(Branch::Blade);
        let (secs, d) = play_through(Game {
            players: 1,
            seed,
            reaction: 0.0,
            branch,
        });
        println!("alone and careless: {secs:.0} s, {d} downs");
        downs += d;
    }
    // (Per map with enemies in it, so that it means the same however long the campaign gets.)
    let c = Content::game().unwrap();
    let open = c.areas.iter().filter(|a| c.released(a.def.act));
    let maps = open.filter(|a| !a.def.groups.is_empty()).count();
    let each = downs as f32 / (5 * maps) as f32;
    println!("careless: {each:.2} falls a map");
    assert!((0.05..1.2).contains(&each), "{each}");
}

/// What each group costs somebody who plays well but does not see everything, on the first night, as a part of all their
/// health. (Fights with a boss are counted, too, but not in the average.)
fn costs(seeds: std::ops::Range<u64>) -> Vec<(String, f32, u32)> {
    let c = Content::game().unwrap();
    let mut all: std::collections::BTreeMap<(u8, u32), Vec<f32>> = Default::default();
    let mut downs: std::collections::BTreeMap<(u8, u32), u32> = Default::default();
    for seed in seeds.clone() {
        let mut t = Table::new(seed);
        t.join("Ada");
        t.players[0].bot = Bot::new(seed);
        t.players[0].bot.lapse = SKILLED;
        t.players[0].bot.branch =
            Some([Branch::Blade, Branch::Bowl, Branch::Rose][seed as usize % 3]);
        let (mut told, mut hurt, mut down) = ((1, 0), 0.0, 0);
        let done = t.run(8000.0, |t| {
            let p = &t.players[0];
            let now = (p.mirror.area.area, p.mirror.area.cleared.count_ones());
            if now != told && now.1 > 0 {
                all.entry(now)
                    .or_default()
                    .push((p.hurt - hurt) / p.hero.stats.hp);
                *downs.entry(now).or_default() += p.downs - down;
            }
            if now != told {
                (told, hurt, down) = (now, p.hurt, p.downs);
            }
            at_the_end(&c, &p.mirror.area)
        });
        assert!(done, "seed {seed} gets stuck at {told:?}");
    }
    let name = |k: &(u8, u32)| {
        let a = &c.area(k.0).unwrap().def;
        format!("{} {}", a.key, a.groups[k.1 as usize - 1].key)
    };
    let n = (seeds.end - seeds.start) as f32;
    all.iter()
        .map(|(k, v)| (name(k), v.iter().sum::<f32>() / n, downs[k]))
        .collect()
}

/// (See [`Bot::lapse`].)
const SKILLED: f32 = 0.25;

#[test]
fn playing_well_costs_something_but_not_everything() {
    let all = costs(50..56);
    for (k, part, downs) in &all {
        println!(
            "{k}: {:.0} % of the health, {downs} downs in 6 worlds",
            part * 100.0
        );
    }
    let usual: Vec<_> = all
        .iter()
        .filter(|a| !a.0.ends_with("court") && !a.0.ends_with("threshing"))
        .collect();
    let mean = usual.iter().map(|a| a.1).sum::<f32>() / usual.len() as f32;
    let downs: u32 = all.iter().map(|a| a.2).sum();
    println!("on average {:.0} %, {downs} downs", mean * 100.0);
    // (Packs in the open are many: about a tenth of one's health each, and then it mends. No blow is
    // as hard as it once was: `hits.rs`.)
    assert!((0.08..0.35).contains(&mean), "{mean}");
    assert!(downs <= 30, "{downs}");
}

/// The first act as it is in the game, from the coach to the wheel, by one who goes straight on
/// and by one who looks at everything: nobody is ever more than two levels off the map.
#[test]
fn nobody_leaves_the_levels_of_the_first_act_behind() {
    for thorough in [false, true] {
        let mut t = Table::new(77);
        t.join("Ada");
        let bot = &mut t.players[0].bot;
        (bot.explore, bot.thorough, bot.lapse) = (true, thorough, SKILLED);
        let mut told = 0;
        let mut seen = vec![];
        let there = t.run(6000.0, |t| {
            let p = &t.players[0];
            let area = p.mirror.area.area;
            if area != told {
                told = area;
                let def = &t.content.area(area).unwrap().def;
                let level = p.hero.save.sheet.level;
                println!(
                    "thorough {thorough}, {:.0} s: {} (level {}) at level {level}, {} downs",
                    t.time, def.key, def.level, p.downs
                );
                // How long one lasts and how fast one is, compared with enemies of that level.
                let (s, k) = (&p.hero.stats, level_times(def.level));
                println!(
                    "    lasts {:.0}, strikes {:.1} (health {:.0}, guard {:.2}, power {:.0}, crit {:.2}, leech {:.1}, haste {:.2}, {} worn)",
                    s.hp / (1.0 - s.guard) / k, s.power * (1.0 + s.crit) / k, s.hp, s.guard, s.power, s.crit, s.leech, s.haste, p.hero.save.worn.len()
                );
                seen.push((def.key.clone(), def.act, def.level, level));
            }
            seen.last().is_some_and(|s| s.1 == 2)
        });
        assert!(there, "{seen:?}");
        assert_eq!(seen.len(), 9, "{seen:?}");
        for (key, _, place, level) in seen.iter().filter(|s| s.0 != "gatehouse") {
            assert!(
                level.abs_diff(*place) <= 2,
                "{thorough} {key}: {level} for {place}"
            );
        }
        // Whoever was met moves into the gatehouse, for one who has done all of it.
        if thorough {
            let events = t.content.areas.iter().filter(|a| a.def.act == 1);
            let all = events.flat_map(|a| {
                a.def
                    .events
                    .iter()
                    .filter(|e| e.story)
                    .map(|e| format!("{}/{}", a.def.key, e.key))
            });
            for key in all {
                assert!(t.world.story().contains_key(&key), "{key}");
            }
        }
    }
}

/// Many worlds, to find the one in fifty where something gets stuck, and the tiers after the
/// first with the character one then has: `cargo test --release -p knell-sim --test play many --
/// --ignored --nocapture`. Takes a minute.
#[test]
#[ignore]
fn many_worlds_and_all_tiers() {
    // (`WORLDS=8`: only so many, and no other tiers.)
    let some = std::env::var("WORLDS").ok().and_then(|n| n.parse().ok());
    for seed in 100..100 + some.unwrap_or(30u64) {
        let branch = Some([Branch::Blade, Branch::Bowl, Branch::Rose][seed as usize % 3]);
        let players = [1, 1, 2, 4][seed as usize % 4];
        let (secs, downs) = play_through(Game {
            players,
            seed,
            reaction: 300.0,
            branch,
        });
        println!("world {seed}: {players} players, {branch:?}: {secs:.0} s, {downs} downs");
    }
    if some.is_some() {
        return;
    }
    for branch in [Branch::Blade, Branch::Bowl, Branch::Rose] {
        let mut t = Table::new(9);
        t.join("Ada");
        t.players[0].bot.branch = Some(branch);
        for tier in 0..t.content.growth.tiers.len() as u8 {
            t.world.set_tier(tier);
            t.run(0.2, |_| false);
            let from = t.time;
            let done = t.run(8000.0, |t| {
                at_the_end(&t.content, &t.players[0].mirror.area)
            });
            let p = &t.players[0];
            println!(
                "TIER {tier} {branch:?}: {:.0} s, level {}, {} downs so far, {} gold, {} relics, done {done}",
                t.time - from,
                p.hero.save.sheet.level,
                p.downs,
                p.hero.save.gold,
                p.found.iter().filter(|i| i.relic != 0).count()
            );
            assert!(done);
        }
    }
}

/// So that whoever changes the data sees what it looks like: `cargo test map -- --nocapture`.
#[test]
fn a_map_of_the_area() {
    let c = Content::game().unwrap();
    for (a, (x, z)) in c.areas.iter().zip([
        (-12..80, -60..38),
        (-14..102, -84..46),
        (-16..80, -96..16),
        (-26..56, -108..10),
    ]) {
        println!("{}", a.def.name);
        for z in z.step_by(2) {
            let line = x.clone().map(|x| {
                let p = v2(x as f32, z as f32);
                let d = a.ground.clearance(p, 0);
                if d >= 0.4 && a.stubble.cell(p).is_some() {
                    '.'
                } else if d >= 0.4 {
                    ' '
                } else if a.ground.clearance(p, u32::MAX) >= 0.4 {
                    '='
                } else if a.ground.air(p, u32::MAX) >= 0.4 {
                    '~'
                } else {
                    '#'
                }
            });
            println!("{}", line.collect::<String>());
        }
    }
}

/// Wardens that version 0.1.2 has written: in the middle of the first act, and at the end of the second. (Never change them.)
const OLD: [&str; 2] = [
    include_str!("../../client/tests/saves/v5.json"),
    include_str!("../../client/tests/saves/v5-act2-end.json"),
];

/// Goes on with an old warden, alone or with a friend who is new, until the second cup is taken. `from`: put back there, with all
/// that came later undone. What was done stays done.
fn goes_on(old: &str, from: Option<(&str, u8, &[&str])>, players: usize, seed: u64) {
    let c = Content::game().unwrap();
    let mut file: serde_json::Value = serde_json::from_str(old).unwrap();
    let s = &mut file["save"];
    if let Some((area, way, undone)) = from {
        let of = |id: &serde_json::Value| &c.area(id.as_u64().unwrap() as u8).unwrap().def;
        let here = &c.area_by_key(area).unwrap().def;
        let order = |id: u8| c.areas.iter().position(|a| a.def.id == id).unwrap();
        let before = |d: &AreaDef| order(d.id) < order(here.id);
        // (By the names of today; in the file are those of then.)
        let story = s["story"].as_object_mut().unwrap();
        story.retain(|k, _| {
            let now = name_now(k);
            !now.contains(':') && !undone.iter().any(|u| now.starts_with(u))
        });
        s["quiet"]
            .as_array_mut()
            .unwrap()
            .retain(|q| before(of(&q[1])));
        s["ways"]
            .as_array_mut()
            .unwrap()
            .retain(|w| before(of(&w[0])));
        (s["at"], s["tier"]) = (serde_json::json!([here.id, way]), 0.into());
    }
    let save = Save::read(&c, &s.to_string()).unwrap();
    let had: Vec<_> = save.story.keys().cloned().collect();
    println!("{} steps done, level {}:", had.len(), save.sheet.level);
    let mut t = Table::with(c.clone(), seed);
    t.world.begin(&save);
    for i in 0..players {
        t.join(["Ada", "Bryn"][i]);
        let bot = &mut t.players[i].bot;
        (bot.explore, bot.lapse) = (true, SKILLED);
        bot.branch = Some([Branch::Blade, Branch::Bowl][i]);
    }
    t.players[0].hero = Hero::new(c.clone(), save, 3);
    let (mut told, cup) = (0, "threshing_hill/cup");
    let done = t.run(12_000.0, |t| {
        let (p, story) = (&t.players[0], t.world.story());
        for k in &had {
            assert!(story.contains_key(k), "{k} is lost");
        }
        if p.mirror.area.area != told {
            told = p.mirror.area.area;
            println!(
                "  {:5.0} s: {}, {} steps, level {}, {} falls",
                t.time,
                c.area(told).unwrap().def.key,
                story.len(),
                p.hero.save.sheet.level,
                t.players.iter().map(|p| p.downs).sum::<u32>()
            );
        }
        // (Whose own story has gaps before it, as a new friend's has, does not get it: docs/CAMPAIGN.md, "Friends".)
        p.hero.save.story.contains_key(cup)
    });
    let falls: Vec<_> = t.players.iter().map(|p| p.downs).collect();
    println!(
        "{players} players: {:.0} s, falls {falls:?}, done {done}",
        t.time
    );
    let p = &t.players[0];
    let (at, steps) = (p.hero.pos, t.world.story());
    assert!(done, "stuck at {at:?} in {told} with {steps:?}");
}

#[test]
fn a_warden_of_an_older_version_plays_on_to_the_end() {
    // From the almonry on, through both acts.
    goes_on(OLD[0], None, 1, 61);
    goes_on(OLD[0], None, 2, 62);
    // In the court of the Wheelbearer, whose trestles are done and were called frames then: nobody asks for them again.
    let second = [
        "drove_road",
        "mill_brook",
        "orchards",
        "rookery",
        "root_cellar",
        "hollow_elm",
        "rowanfall",
        "tithe_barn",
        "threshing_hill",
    ];
    goes_on(OLD[1], Some(("high_table", 0, &second)), 1, 63);
    // Before Old Harrow, without the last cup.
    goes_on(
        OLD[1],
        Some(("threshing_hill", 0, &["threshing_hill/cup"])),
        2,
        64,
    );
}

/// How one old warden fares and how two of them do, from the middle of the first act to the end of the second: falls of each on
/// each map, the mean of `RUNS` worlds. `STALL=250`: they look, and change what they do, only
/// once in so many ms, while the world goes on, as in two games on a machine that is too busy for them. `RAREST=1`: they wear what
/// is rarest whatever its level, as the bot of the client does (`wear` in `game/smoke.rs`), and not what makes them strongest.
#[test]
#[ignore = "only measures"]
fn one_old_warden_and_two_of_them() {
    let runs = std::env::var("RUNS").ok().and_then(|n| n.parse().ok());
    let runs: u64 = runs.unwrap_or(4);
    let number = |k: &str| std::env::var(k).ok().and_then(|n| n.parse::<f32>().ok());
    let (stall, rarest) = (
        number("STALL").unwrap_or(0.0) / 1000.0,
        number("RAREST").is_some(),
    );
    let c = Content::game().unwrap();
    let save = Save::read(
        &c,
        &serde_json::from_str::<serde_json::Value>(OLD[0]).unwrap()["save"].to_string(),
    )
    .unwrap();
    // Falls of all and seconds on each map.
    type Fared = std::collections::BTreeMap<usize, (u32, f32)>;
    let run = |players: usize, seed: u64| -> (f32, Vec<u32>, f32, Fared) {
        let mut t = Table::with(c.clone(), seed);
        t.world.begin(&save);
        for i in 0..players {
            t.join(["Ada", "Bryn"][i]);
            t.players[i].hero = Hero::new(c.clone(), save.clone(), seed + i as u64);
            let bot = &mut t.players[i].bot;
            *bot = Bot::new(seed * 10 + i as u64);
            bot.lapse = SKILLED;
            bot.branch = Some(Branch::Blade);
        }
        let (mut all, mut before, mut done) = (Fared::new(), 0, false);
        // How often their whole health each has lost.
        let (mut lost, mut hurt) = (0.0, vec![0.0; players]);
        let mut held = vec![(0.0, Input::default()); players];
        while !done && t.time < 12_000.0 {
            for (p, held) in t.players.iter_mut().zip(&mut held) {
                if rarest && p.hero.at_ease(&p.mirror) {
                    let slot = |i: &knell_protocol::Item| loot::describe(&c.loot, i).unwrap().slot;
                    for item in std::mem::take(&mut p.bag) {
                        let mut worn = p.hero.save.worn.iter();
                        let worn = worn.find(|w| slot(w) == slot(&item));
                        if worn.is_none_or(|w| (item.rarity, item.level) > (w.rarity, w.level)) {
                            p.hero.wear(item);
                        }
                    }
                }
                if stall <= 0.0 {
                    continue;
                }
                if held.0 <= t.time {
                    let i = p.bot.think(stall, &c, &p.hero, &p.mirror);
                    *held = (t.time + stall, i);
                }
                p.input = Some(held.1);
            }
            t.frame();
            let p = &t.players[0];
            let here = c.areas.iter().position(|a| a.def.id == p.mirror.area.area);
            let falls = t.players.iter().map(|p| p.downs).sum::<u32>();
            let one = all.entry(here.unwrap_or_default()).or_default();
            (one.0, one.1) = (one.0 + falls - before, one.1 + trial::FRAME);
            before = falls;
            for (p, had) in t.players.iter().zip(&mut hurt) {
                lost += (p.hurt - *had) / p.hero.stats.hp / players as f32;
                *had = p.hurt;
            }
            let p = &t.players[0];
            done = p.hero.save.story.contains_key("threshing_hill/cup");
        }
        let falls: Vec<_> = t.players.iter().map(|p| p.downs).collect();
        println!(
            "  {players} players, world {seed}: {:.0} s, falls {falls:?}, each lost {lost:.1} times their health, least {:?}, done {done}",
            t.time,
            t.players
                .iter()
                .map(|p| (p.least * 100.0).round())
                .collect::<Vec<_>>()
        );
        (t.time, falls, lost, all)
    };
    let next = std::sync::atomic::AtomicU64::new(0);
    let told = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= runs * 2 {
                        return;
                    }
                    let players = 1 + (i % 2) as usize;
                    let got = run(players, 100 + i / 2);
                    told.lock().unwrap().push((players, got));
                }
            });
        }
    });
    let told = told.into_inner().unwrap();
    for players in [1, 2] {
        let mine: Vec<_> = told
            .iter()
            .filter(|t| t.0 == players)
            .map(|t| &t.1)
            .collect();
        let (n, each) = (mine.len() as f32, (mine.len() * players) as f32);
        let falls: u32 = mine.iter().flat_map(|m| &m.1).sum();
        let secs = mine.iter().map(|m| m.0).sum::<f32>() / n;
        let lost = mine.iter().map(|m| m.2).sum::<f32>() / n;
        println!(
            "{players} players: {:.2} falls each, each lost {lost:.1} times their health, {secs:.0} s",
            falls as f32 / each
        );
        for (i, a) in c.areas.iter().enumerate() {
            let (f, s) = mine
                .iter()
                .filter_map(|m| m.3.get(&i))
                .fold((0, 0.0), |x, y| (x.0 + y.0, x.1 + y.1));
            if s > 0.0 {
                println!(
                    "  {}: {:.2} falls each, {:.0} s",
                    a.def.key,
                    f as f32 / each,
                    s / n
                );
            }
        }
    }
}
