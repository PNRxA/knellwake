//! The game as a whole, played by bots.

mod common;

use common::*;
use knell_sim::*;

/// Saltmere: the last act of the first release.
const LAST: u8 = 3;

struct Game {
    players: usize,
    seed: u64,
    /// How many ms before it lands the bots see a blow coming. 0: they don't care.
    reaction: f64,
    branch: Option<Branch>,
}

/// All areas, one after the other. How long it takes, and how often somebody went down.
fn play_through(g: Game) -> (f32, u32) {
    let mut t = Table::new(g.seed);
    for i in 0..g.players {
        t.join(["Ada", "Bryn", "Cass", "Dorn"][i]);
        t.players[i].bot.reaction = g.reaction;
        t.players[i].bot.careless = g.reaction == 0.0;
        t.players[i].bot.branch = g.branch;
    }
    if g.reaction == 0.0 {
        t.world.set_ease(GENTLE);
    }
    let mut told = (0, 0);
    let last = LAST;
    let done = t.run(4000.0, |t| {
        let p = &t.players[0];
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
        let all = t.content.area(now.0).map_or(9, |a| a.def.groups.len() as u32);
        now == (last, all)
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
        "stuck at {:?} with {told:?}, foes {near:?}",
        p.hero.pos
    );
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
        let branch = Some(Branch::Bell);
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
    let all = [Branch::Blade, Branch::Bell, Branch::Rose].map(|b| {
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

/// In a gentle world somebody who never dodges gets through, too.
#[test]
fn a_gentle_world_carries_even_the_careless() {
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
    assert!(downs < 10, "{downs}");
}

/// What a group costs somebody who plays well but does not see everything, on the first tier.
struct Cost {
    name: String,
    boss: bool,
    /// Damage taken, as a part of all health: on average over all worlds.
    part: f32,
    /// The least health in any of them, as a part.
    least: f32,
    downs: u32,
}

fn costs(seeds: std::ops::Range<u64>, lapse: f32) -> Vec<Cost> {
    let c = Content::game().unwrap();
    let mut all: std::collections::BTreeMap<(u8, u32), Cost> = Default::default();
    let last = LAST;
    let n = (seeds.end - seeds.start) as f32;
    for seed in seeds {
        let mut t = Table::new(seed);
        t.join("Ada");
        t.players[0].bot = Bot::new(seed);
        t.players[0].bot.lapse = lapse;
        t.players[0].bot.careless = lapse >= 1.0;
        let all_ways = [Branch::Blade, Branch::Bell, Branch::Rose];
        t.players[0].bot.branch = Some(all_ways[seed as usize % 3]);
        let (mut told, mut hurt, mut down, mut least) = ((1, 0), 0.0, 0, 1.0f32);
        let done = t.run(3000.0, |t| {
            let p = &t.players[0];
            least = least.min(p.hero.hp / p.hero.stats.hp);
            let now = (p.mirror.area.area, p.mirror.area.cleared.count_ones());
            if now != told {
                if now.1 > 0 {
                    let a = &c.area(now.0).unwrap().def;
                    let x = all.entry(now).or_insert(Cost {
                        name: format!("{} {}", a.key, a.groups[now.1 as usize - 1].key),
                        boss: now.1 as usize == a.groups.len(),
                        part: 0.0,
                        least: 1.0,
                        downs: 0,
                    });
                    x.part += (p.hurt - hurt) / p.hero.stats.hp / n;
                    x.least = x.least.min(least);
                    x.downs += p.downs - down;
                }
                (told, hurt, down, least) = (now, p.hurt, p.downs, 1.0);
            }
            // (Whoever never dodges may not get past the last boss, unless the world is gentle.)
            now == (last, c.area(LAST).unwrap().def.groups.len() as u32)
                || lapse >= 1.0 && now.0 == last
        });
        assert!(done, "seed {seed} gets stuck at {told:?}");
    }
    all.into_values().collect()
}

/// (See [`Bot::lapse`].)
const SKILLED: f32 = 0.25;

/// The campaign begins gently and gets harder; nothing in it is a wall.
#[test]
fn playing_well_costs_something_but_not_everything() {
    let print = |all: &[Cost]| {
        for x in all {
            println!(
                "{}: {:.0} % of the health, least {:.0} %, {} downs in 12 worlds",
                x.name,
                x.part * 100.0,
                x.least * 100.0,
                x.downs
            );
        }
        let usual: Vec<_> = all.iter().filter(|x| !x.boss).map(|x| x.part).collect();
        let mean = usual.iter().sum::<f32>() / usual.len() as f32;
        println!("on average {:.0} %", mean * 100.0);
        mean
    };
    let skilled = costs(50..62, SKILLED);
    let mean = print(&skilled);
    assert!((0.12..0.45).contains(&mean), "{mean}");
    assert!(skilled[0].part < 0.15, "it begins gently");
    for x in &skilled {
        assert!(x.downs == 0, "{}", x.name);
        if x.boss {
            assert!((0.3..0.75).contains(&x.part), "{}: {}", x.name, x.part);
        } else {
            assert!(x.least > 0.2, "{}: {}", x.name, x.least);
        }
    }
    println!("somebody who never dodges:");
    let careless = costs(50..62, 1.0);
    print(&careless);
    assert_eq!(
        careless[0].downs, 0,
        "even they get through the first fight"
    );
    assert!(careless.iter().map(|x| x.downs).sum::<u32>() > 6);
}

/// Many worlds, to find the one in fifty where something gets stuck, and the tiers after the
/// first with the character one then has: `cargo test --release -p knell-sim --test play many --
/// --ignored --nocapture`. Takes a minute.
#[test]
#[ignore]
fn many_worlds_and_all_tiers() {
    for seed in 100..130 {
        let branch = Some([Branch::Blade, Branch::Bell, Branch::Rose][seed as usize % 3]);
        let players = [1, 1, 2, 4][seed as usize % 4];
        play_through(Game {
            players,
            seed,
            reaction: 300.0,
            branch,
        });
    }
    for branch in [Branch::Blade, Branch::Bell, Branch::Rose] {
        let mut t = Table::new(9);
        t.join("Ada");
        t.players[0].bot.branch = Some(branch);
        let last = &t.content.areas.last().unwrap().def;
        let end = (last.id, last.groups.len() as u32);
        for tier in 0..t.content.growth.tiers.len() as u8 {
            t.world.set_tier(tier);
            t.run(0.2, |_| false);
            let from = t.time;
            let done = t.run(4000.0, |t| {
                let a = &t.players[0].mirror.area;
                (a.area, a.cleared.count_ones()) == end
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
