//! Each skill and each variant alone against the four everybody had before: how fast and how whole one gets through a map
//! with it. Averages over maps, seeds and builds; a single run says nothing.
//!
//! `cargo test --release -p knell-sim --test balance -- --ignored --nocapture`; `RUNS=6`, `ONLY=7,8` (some skills), `MAPS=almonry,cloister`,
//! `HOW=alone` (nothing but this one) or `with` (this one with three of the usual ones, the default is both).

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

#[derive(Debug, Default, Clone, Copy)]
struct Sum {
    secs: f32,
    /// Of that with somebody after us: walking is the same for everybody.
    fights: f32,
    lost: f32,
    /// Health that came back in fights, but for the flask.
    back: f32,
    falls: f32,
    n: f32,
}

/// One map straight through, with these skills in the slots; `nodes`: what is learned, in this order, as far as the points go
/// (without it: a branch, by the seed).
fn plays(
    c: &std::sync::Arc<Content>,
    area: &AreaDef,
    level: u8,
    set: &[(u8, u8)],
    nodes: Option<&[u8]>,
    seed: u64,
) -> Sum {
    let mut t = Table::with(c.clone(), seed);
    let mut rng = geom::Rng::new(seed * 7);
    let id = t.join("Ada");
    let p = &mut t.players[0];
    p.hero.save.sheet.level = level;
    let s = &mut p.hero.save.skills;
    // (Slots that are empty would fill by themselves: numbers that mean nothing stay.)
    s.had = set.iter().map(|x| x.0).collect();
    for (i, slot) in s.slots.iter_mut().enumerate() {
        *slot = set.get(i).map_or(0, |x| x.0);
    }
    s.ways = set.iter().copied().filter(|x| x.1 > 0).collect();
    (p.bot.lapse, p.bot.slow) = (0.25, 450.0);
    p.bot.branch = Some([Branch::Blade, Branch::Bowl, Branch::Rose][seed as usize % 3]);
    if let Some(nodes) = nodes {
        p.bot.branch = None;
        p.hero.save.learned = nodes.to_vec();
        p.hero.dress();
    }
    let n = (2 * u32::from(level)).min(14) * u32::from(level > 1);
    let bag = (0..n).filter_map(|_| loot::roll(&c.loot, level, (0, 1.0), &mut rng));
    p.bot.tidy(c, &mut p.hero, bag.collect());
    p.hero.hp = p.hero.stats.hp;
    t.world.open_ways(&[(area.id, 1)]);
    let go = ClientMsg::Travel {
        area: area.id,
        way: 0,
    };
    t.world.handle(id, go);
    t.run(0.5, |_| false);
    let main = area.groups.iter().enumerate().filter(|(_, g)| !g.side);
    let main = main.fold(0u32, |b, (i, _)| b | 1 << i);
    let from = t.time;
    let (mut back, mut had, mut busy) = (0.0, t.players[0].hero.hp, 0.0);
    t.run(2400.0, |t| {
        let p = &t.players[0];
        let h = &p.hero;
        let fights = !h.at_ease(&p.mirror) && !h.drinks.heals() && !h.downed;
        back += if fights {
            (h.hp - had).max(0.0) / h.stats.hp
        } else {
            0.0
        };
        had = h.hp;
        busy += if h.at_ease(&p.mirror) { 0.0 } else { FRAME };
        p.mirror.area.cleared & main == main
    });
    let p = &t.players[0];
    Sum {
        secs: t.time - from,
        fights: busy,
        lost: p.hurt / p.hero.stats.hp,
        back,
        falls: p.downs as f32,
        n: 1.0,
    }
}

/// Everything is known from the first level on: what is compared is the skill, not who has it when. And alone means alone:
/// what is in no slot is not known.
fn content(area: &str, only: &[(u8, u8)]) -> std::sync::Arc<Content> {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/data");
    let text = std::fs::read_to_string(format!("{data}/{area}.json")).unwrap();
    let mut c = Content::alone(&text).unwrap();
    let h = &mut std::sync::Arc::get_mut(&mut c).unwrap().hero;
    for s in &mut h.pool {
        let there = only.iter().any(|x| x.0 == s.id);
        s.level = if there { 1 } else { 99 };
        for w in &mut s.ways {
            w.level = 1;
        }
    }
    c
}

#[test]
#[ignore = "only measures"]
fn each_skill_and_variant_against_the_usual_four() {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let runs: u64 = var("RUNS").parse().unwrap_or(6);
    let maps = match &*var("MAPS") {
        "" => "graveyard,cloister,scriptorium,undercroft".to_owned(),
        some => some.to_owned(),
    };
    let only: Vec<u8> = var("ONLY")
        .split(',')
        .filter_map(|k| k.parse().ok())
        .collect();
    let c = Content::game().unwrap();
    let usual = [(1, 0), (2, 0), (3, 0), (4, 0)];
    let mut cases: Vec<(String, Vec<(u8, u8)>)> = Vec::new();
    cases.push(("the usual four".into(), usual.to_vec()));
    cases.push(("no skill at all".into(), vec![]));
    let how = var("HOW");
    for s in &c.hero.pool {
        for way in 0..=3u8 {
            if !only.is_empty() && !only.contains(&s.id) {
                continue;
            }
            let name = usize::from(way).checked_sub(1).map(|w| &s.ways[w].name);
            let name = name.map_or(s.name().to_owned(), |w| format!("  {w}"));
            if how != "with" {
                cases.push((format!("{name}, alone"), vec![(s.id, way)]));
            }
            if how != "alone" {
                // (In the place of the last of the four, or in its own.)
                let mut set = usual;
                let at = usual.iter().position(|u| u.0 == s.id).unwrap_or(3);
                set[at] = (s.id, way);
                cases.push((format!("{name}, with three"), set.to_vec()));
            }
        }
    }
    let areas: Vec<&AreaDef> = maps
        .split(',')
        .map(|k| &c.area_by_key(k).unwrap().def)
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let rows = std::sync::Mutex::new(vec![Sum::default(); cases.len()]);
    let each = areas.len() * runs as usize;
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let (case, k) = (i / each, i % each);
                    let Some((_, set)) = cases.get(case) else {
                        return;
                    };
                    let (area, seed) = (areas[k % areas.len()], (k / areas.len()) as u64 + 1);
                    let one = plays(
                        &content(&area.key, set),
                        area,
                        area.level.max(1),
                        set,
                        None,
                        seed,
                    );
                    let mut all = rows.lock().unwrap();
                    let sum = &mut all[case];
                    sum.secs += one.secs;
                    sum.lost += one.lost;
                    sum.falls += one.falls;
                    sum.back += one.back;
                    sum.n += one.n;
                }
            });
        }
    });
    let rows = rows.into_inner().unwrap();
    let base = rows[0];
    println!("{maps}, {runs} runs of each map: time, health lost (parts of all), falls a map");
    for ((name, _), r) in cases.iter().zip(&rows) {
        println!(
            "{name:34} {:4.0} s {:+4.0} %   lost {:.2} {:+4.0} %   given back {:.2}   falls {:.2}",
            r.secs / r.n,
            (r.secs / base.secs - 1.0) * 100.0,
            r.lost / r.n,
            (r.lost / base.lost - 1.0) * 100.0,
            r.back / r.n,
            r.falls / r.n
        );
    }
}

/// What it is called, the skills with their variants, and what is learned.
type Case = (String, Vec<(u8, u8)>, Vec<u8>);

/// Each of these sets with these nodes on each of the maps, `runs` times.
fn all_of(cases: &[Case], maps: &str, runs: u64, more: usize) -> Vec<Sum> {
    let c = Content::game().unwrap();
    let areas: Vec<&AreaDef> = maps
        .split(',')
        .map(|k| &c.area_by_key(k).unwrap().def)
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let rows = std::sync::Mutex::new(vec![Sum::default(); cases.len()]);
    let each = areas.len() * runs as usize;
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let (case, k) = (i / each, i % each);
                    let Some((_, set, nodes)) = cases.get(case) else {
                        return;
                    };
                    let (area, seed) = (areas[k % areas.len()], (k / areas.len()) as u64 + 1);
                    let level = area.level.max(1);
                    // (As many as one has points for; 0 in front: all of them.)
                    let nodes: Vec<u8> = match nodes.split_first() {
                        Some((0, all)) => all.to_vec(),
                        _ => nodes.iter().copied().take(points(level) + more).collect(),
                    };
                    let c = content(&area.key, set);
                    let one = plays(&c, area, level, set, Some(&nodes), seed);
                    let mut all = rows.lock().unwrap();
                    let sum = &mut all[case];
                    sum.secs += one.secs;
                    sum.fights += one.fights;
                    sum.lost += one.lost;
                    sum.falls += one.falls;
                    sum.back += one.back;
                    sum.n += one.n;
                }
            });
        }
    });
    rows.into_inner().unwrap()
}

fn says(name: &str, r: &Sum, best: f32) {
    println!(
        "{name:44} {:4.0} s   in fights {:4.0} s {:+4.0} %   lost {:.2}   given back {:.2}   falls {:.2}",
        r.secs / r.n,
        r.fights / r.n,
        (r.fights / r.n / best - 1.0) * 100.0,
        r.lost / r.n,
        r.back / r.n,
        r.falls / r.n
    );
}

const ACT: &str = "almonry,cloister,graveyard,scriptorium,undercroft,high_table";

/// Whole sets of four with the nodes that fit them: does somebody with the newer skills gain as much by levelling as somebody
/// with the four of before? Each map of act 1 at its own level, so with as many points as one has there.
///
/// `RUNS`, `MAPS` as above; `SETS=new,mixed`: only those with this in their name (the usual ones always); `MORE=6`: so many
/// points more than one has there, for what is farther down in the tree.
#[test]
#[ignore = "only measures"]
fn sets_of_four_with_the_nodes_that_fit() {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let maps = Some(var("MAPS")).filter(|m| !m.is_empty());
    let old = [1, 2, 3, 4];
    let cases: [(&str, [u8; 4], &[u8]); 12] = [
        ("old: blade", old, &[1, 2, 5, 4, 6, 7, 8, 3, 21, 23, 24, 11]),
        (
            "old: bowl",
            old,
            &[11, 13, 12, 14, 17, 15, 18, 16, 1, 2, 5, 3],
        ),
        (
            "old: rose",
            old,
            &[21, 23, 24, 22, 26, 25, 27, 28, 1, 2, 5, 3],
        ),
        (
            "old: rose and blade",
            old,
            &[21, 23, 24, 1, 2, 5, 4, 6, 7, 8, 11, 13],
        ),
        // (The same skills with what there was for them before: chain, bowl, roses.)
        (
            "before: lid sheet candle salt",
            [5, 6, 7, 8],
            &[1, 2, 3, 4, 7, 8, 11, 12, 14, 17, 18, 15],
        ),
        (
            "new: lid sheet candle salt",
            [5, 6, 7, 8],
            &[41, 42, 39, 40, 1, 2, 4, 7, 8, 35, 36, 31],
        ),
        (
            "before: sheet candle salt ribbon",
            [6, 7, 8, 9],
            &[1, 2, 3, 4, 7, 8, 11, 12, 14, 17, 18, 15],
        ),
        (
            "new: sheet candle salt ribbon",
            [6, 7, 8, 9],
            &[41, 42, 39, 40, 1, 2, 33, 34, 8, 35, 36, 3],
        ),
        (
            "new: lid ribbon candle sheet",
            [5, 9, 7, 6],
            &[39, 40, 35, 36, 31, 32, 33, 34, 8, 1, 2, 3],
        ),
        (
            "mixed: field nail candle salt",
            [1, 2, 7, 8],
            &[39, 40, 41, 42, 11, 13, 37, 38, 18, 1, 2, 5],
        ),
        (
            "mixed: field ground sheet candle",
            [1, 3, 6, 7],
            &[39, 40, 21, 24, 35, 36, 37, 38, 18, 1, 2, 5],
        ),
        (
            "mixed: field leap lid ribbon",
            [1, 4, 5, 9],
            &[1, 2, 5, 33, 34, 8, 31, 32, 4, 6, 7, 3],
        ),
    ];
    let some = var("SETS");
    let cases = cases.into_iter().filter(|c| {
        c.0.starts_with("old") || some.is_empty() || some.split(',').any(|s| c.0.contains(s))
    });
    let cases = cases.map(|(name, set, nodes)| {
        let set = set.iter().map(|s| (*s, 0)).collect();
        (name.to_owned(), set, nodes.to_vec())
    });
    let cases: Vec<_> = cases.collect();
    let runs = var("RUNS").parse().unwrap_or(6);
    let more = var("MORE").parse().unwrap_or(0);
    let rows = all_of(&cases, &maps.unwrap_or(ACT.into()), runs, more);
    let old = cases.iter().zip(&rows).filter(|c| c.0.0.starts_with("old"));
    let best = old.map(|r| r.1.fights / r.1.n).fold(f32::MAX, f32::min);
    println!(
        "{runs} runs of each map, {more} points more than one has there; against the best of the old sets"
    );
    for ((name, ..), r) in cases.iter().zip(&rows) {
        says(name, r, best);
    }
}

/// What each pair of nodes does for its skill in each variant: the skill with three others, without nodes and with them.
/// `ONLY=5,7`: only these skills, 0: the two nodes for a mixed set; `OLD=1`: what the nodes of before do for the four of before, as a measure.
#[test]
#[ignore = "only measures"]
fn what_nodes_do_for_each_variant() {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let only: Vec<u8> = var("ONLY")
        .split(',')
        .filter_map(|k| k.parse().ok())
        .collect();
    let c = Content::game().unwrap();
    let pairs: [(u8, &[u8]); 9] = [
        (1, &[5]),
        (2, &[13, 23]),
        (3, &[21, 24]),
        (4, &[6]),
        (5, &[31, 32]),
        (6, &[35, 36]),
        (7, &[39, 40]),
        (8, &[41, 42]),
        (9, &[33, 34]),
    ];
    let mut cases = Vec::new();
    for (id, nodes) in pairs {
        let asked = if only.is_empty() {
            id >= 5 || !var("OLD").is_empty()
        } else {
            only.contains(&id)
        };
        for way in 0..=3u8 {
            if !asked {
                continue;
            }
            let s = c.hero.skill(id).unwrap();
            let name = usize::from(way)
                .checked_sub(1)
                .map_or(s.name(), |w| &s.ways[w].name);
            // (Beside it two that are about nothing of this, and nobody else for the same moment.)
            let mut set = vec![(1, 0), (2, 0), (4, 0)];
            set.retain(|x| x.0 != id);
            set.push((id, way));
            let mut steps = vec![vec![], vec![nodes[0]]];
            if nodes.len() > 1 {
                steps.push(nodes.to_vec());
            }
            for n in steps {
                let mut all = vec![0];
                all.extend(&n);
                cases.push((format!("{name} {n:?}"), set.clone(), all));
            }
        }
    }
    // The two for a mixed set, in two of them; the second also where everything is of one kind.
    if only.is_empty() || only.contains(&0) {
        for set in [[1, 2, 7, 8], [1, 3, 6, 9], [1, 2, 3, 4]] {
            for n in [vec![], vec![37], vec![38], vec![37, 38]] {
                let all = [vec![0], n.clone()].concat();
                let slots = set.iter().map(|s| (*s, 0)).collect();
                cases.push((format!("{set:?} {n:?}"), slots, all));
            }
        }
    }
    let runs = var("RUNS").parse().unwrap_or(4);
    let maps = Some(var("MAPS")).filter(|m| !m.is_empty());
    let rows = all_of(&cases, &maps.unwrap_or(ACT.into()), runs, 0);
    let mut best = 1.0;
    for ((name, _, nodes), r) in cases.iter().zip(&rows) {
        if nodes.len() == 1 {
            best = r.fights / r.n;
        }
        says(name, r, best);
    }
}
