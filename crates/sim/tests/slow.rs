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
