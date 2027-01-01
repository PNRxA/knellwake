//! What a boss can do, it does: each attack of the bosses of acts 1 and 2 is struck in fights on
//! their own maps, and what a phase begins with is not lost.

mod common;

use std::collections::BTreeMap;
use std::sync::Arc;

use common::*;
use knell_protocol::*;
use knell_sim::*;

#[derive(Debug, Default)]
struct Seen {
    /// How often each attack was announced, and how often it was struck.
    attacks: BTreeMap<String, (u32, u32)>,
    /// Phases that lasted, and in how many of them their first attack was struck.
    phases: (u32, u32),
}

/// One fight on the map of this boss, everything before it done.
fn fight(c: &Arc<Content>, boss: &str, (players, slow): (usize, f64), seed: u64, seen: &mut Seen) {
    let has = |g: &GroupDef| g.waves.iter().flatten().any(|s| s.foe == boss);
    let area = c
        .areas
        .iter()
        .find(|a| a.def.act < 3 && a.def.groups.iter().any(has));
    let area = &area.unwrap().def;
    let i = area.groups.iter().position(has).unwrap();
    let zone = v2(area.groups[i].zone[0], area.groups[i].zone[1]);
    let ways = area.waypoints.iter().enumerate();
    let ways = ways.filter(|(_, w)| !w.after.contains(&area.groups[i].key));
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
    t.world.begin(&save);
    for k in 0..players {
        t.join(["Ada", "Bryn", "Cass", "Dorn"][k]);
        let p = &mut t.players[k];
        p.hero.save.sheet.level = area.level;
        p.hero.dress();
        (p.bot.lapse, p.bot.slow) = (0.25, slow);
        p.bot.branch = Some([Branch::Blade, Branch::Bowl, Branch::Rose][(k + seed as usize) % 3]);
        let bag = (0..14).filter_map(|_| loot::roll(&c.loot, area.level, (0, 1.0), &mut rng));
        p.bot.tidy(c, &mut p.hero, bag.collect());
        p.hero.hp = p.hero.stats.hp;
    }
    let d = c.foes.iter().find(|f| f.key == boss).unwrap();
    // (Phase, act, attack; since when it is in this phase; whether its first attack was struck.)
    let (mut was, mut since, mut first) = ((0, Act::Idle, 0), 0.0, false);
    t.run(900.0, |t| {
        let done = t.players[0].mirror.area.cleared >> i & 1 == 1;
        let Some(f) = t
            .world
            .foes(area.id)
            .iter()
            .find(|f| c.foes[f.def].key == boss)
        else {
            return done;
        };
        let now = (f.phase, f.act, f.attack);
        if now.0 != was.0 {
            (since, first) = (t.time, false);
        }
        if now != was && matches!(now.1, Act::Windup | Act::Strike) {
            let key = &d.attacks[now.2].key;
            let n = seen.attacks.entry(key.clone()).or_default();
            if now.1 == Act::Windup {
                n.0 += 1;
            } else {
                n.1 += 1;
                first |= d.phases[now.0].first.as_ref() == Some(key);
            }
        }
        // Counted once, when it has had the time.
        if now.0 > 0 && d.phases[now.0].first.is_some() && since > 0.0 && t.time - since > 12.0 {
            seen.phases.0 += 1;
            seen.phases.1 += u32::from(first);
            since = 0.0;
        }
        was = now;
        done
    });
}

/// (The Reeve's Collection comes only when nobody disturbs him, which bots do: see below. Old Harrow's
/// burning plough is so rare that no number of fights here is sure to have it.)
const SELDOM: [&str; 3] = ["count", "collection", "fire_plough"];

#[test]
fn bosses_do_all_they_can() {
    let c = Content::everything().unwrap();
    for boss in [
        "the_heap",
        "choirmaster",
        "wheelbearer",
        "the_reeve",
        "mother_rook",
        "old_harrow",
    ] {
        let mut seen = Seen::default();
        // (With its last arms it strikes round itself so seldom, about once in twenty fights, that it needs more of them.)
        let seeds = if boss == "the_heap" { 16 } else { 8 };
        for (players, slow) in [(1, 0.0), (1, 450.0), (3, 450.0)] {
            for seed in 1..=seeds {
                fight(&c, boss, (players, slow), seed, &mut seen);
            }
        }
        let d = c.foes.iter().find(|f| f.key == boss).unwrap();
        let keys = d.attacks.iter().map(|a| a.key.as_str());
        let never = keys.filter(|k| seen.attacks.get(*k).is_none_or(|n| n.1 == 0));
        let never: Vec<_> = never.filter(|k| !SELDOM.contains(k)).collect();
        println!("{boss}: {seen:?}");
        assert!(never.is_empty(), "{boss} never strikes {never:?}");
        let (all, begun) = seen.phases;
        assert!(
            begun * 10 >= all * 9,
            "{boss}: {begun} of {all} phases began as they should"
        );
    }
}

/// Whoever lets him count in peace gets the Collection.
#[test]
fn the_reeve_left_in_peace_collects() {
    let area = r#"{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
        "walk": [ { "poly": [[0,-14],[90,-14],[90,14],[0,14]] } ],
        "waypoints": [ { "key": "in", "at": [2, 0] } ], "groups": [] }"#;
    let mut t = Table::with(Content::alone(area).unwrap(), 3);
    t.world.open_ways(&[(99, 1)]);
    let id = t.join("Ada");
    t.world.handle(id, ClientMsg::Travel { area: 99, way: 0 });
    t.players[0].passive = true;
    t.run(0.3, |_| false);
    t.world.put(99, "the_reeve", v2(33.0, 0.0)).unwrap();
    t.players[0].hero.save.gold = 1000;
    let c = t.content.clone();
    let mut did = vec![];
    let struck = (Act::Strike, "collection".to_string());
    for _ in 0..60 * 120 {
        let h = &mut t.players[0].hero;
        (h.pos, h.hp) = (v2(30.0, 0.0), 9999.0);
        t.frame();
        let f = &t.world.foes(99)[0];
        let now = (f.act, c.foes[f.def].attacks[f.attack].key.clone());
        if did.last() != Some(&now) {
            did.push(now);
        }
        if did.last() == Some(&struck) {
            break;
        }
    }
    let has = |act, key: &str| did.contains(&(act, key.to_string()));
    assert!(
        did.contains(&struck) && has(Act::Windup, "count") && has(Act::Windup, "collection"),
        "{did:?}"
    );
}
