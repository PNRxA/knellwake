//! Friends who fall, and whether they are helped up again while the fight goes on.

mod common;

use common::*;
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
