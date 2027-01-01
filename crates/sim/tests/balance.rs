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
    lost: f32,
    /// Health that came back in fights, but for the flask.
    back: f32,
    falls: f32,
    n: f32,
}

/// One map straight through, with these skills in the slots.
fn plays(
    c: &std::sync::Arc<Content>,
    area: &AreaDef,
    level: u8,
    set: &[(u8, u8)],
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
    p.bot.branch = Some([Branch::Blade, Branch::Bell, Branch::Rose][seed as usize % 3]);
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
    let (mut back, mut had) = (0.0, t.players[0].hero.hp);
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
        p.mirror.area.cleared & main == main
    });
    let p = &t.players[0];
    Sum {
        secs: t.time - from,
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
                    let one = plays(&content(&area.key, set), area, area.level.max(1), set, seed);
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
