//! Tree, relics, smith, stash, tiers, saves.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn content() -> std::sync::Arc<Content> {
    courts()
}

/// The same fight, once more: what the character does in it, as text.
fn fight(save: Save) -> String {
    let mut t = small(21);
    t.join("Ada");
    let p = &mut t.players[0];
    p.hero = Hero::new(t.content.clone(), save, 3);
    p.passive = true;
    t.frame();
    let mut log = String::new();
    let script = [
        (
            0.2,
            Input {
                attack: true,
                ..Default::default()
            },
        ),
        (
            2.5,
            Input {
                skill: Some(0),
                attack: true,
                ..Default::default()
            },
        ),
        (
            3.5,
            Input {
                skill: Some(1),
                attack: true,
                ..Default::default()
            },
        ),
        (
            5.6,
            Input {
                skill: Some(2),
                attack: true,
                ..Default::default()
            },
        ),
        (
            5.0,
            Input {
                toll: true,
                attack: true,
                ..Default::default()
            },
        ),
        (
            6.2,
            Input {
                skill: Some(3),
                attack: true,
                ..Default::default()
            },
        ),
        (
            7.5,
            Input {
                dodge: true,
                attack: true,
                ..Default::default()
            },
        ),
        (
            8.2,
            Input {
                skill: Some(2),
                attack: true,
                ..Default::default()
            },
        ),
        (
            9.4,
            Input {
                skill: Some(3),
                attack: true,
                ..Default::default()
            },
        ),
        (
            9.2,
            Input {
                skill: Some(0),
                attack: true,
                ..Default::default()
            },
        ),
    ];
    // A crowd that stands still for us to hit: gaunts in the mirror only.
    let snap = |at: u32| {
        let enemy = |i: u16| EnemySnap {
            id: EnemyId(500 + i),
            kind: 1,
            burden: 0,
            pos: Pos::new(-4.8 + f32::from(i % 3) * 0.8, 6.0 + f32::from(i / 3) * 0.8),
            face: Angle(128),
            hp: 255,
            act: Act::Move,
            attack: 0,
            since: 0,
            armour: 0,
            lit: false,
            elite: false,
        };
        let enemies = (0..9).map(enemy).collect();
        ServerMsg::Snapshot(Snapshot {
            at,
            area: 1,
            players: List::default(),
            enemies,
        })
    };
    let c = t.content.clone();
    let p = &mut t.players[0];
    p.hero.pos = v2(-5.6, 6.8);
    for frame in 0..60 * 13 {
        let time = frame as f32 * FRAME;
        p.mirror.take(&c, &snap(1000 + frame * 17));
        p.mirror.step(&c, FRAME);
        let mut input = Input {
            attack: true,
            aim: v2(-4.0, 6.8),
            ..Default::default()
        };
        for (at, i) in &script {
            if (time - at).abs() < FRAME / 2.0 {
                input = Input {
                    aim: input.aim,
                    ..*i
                };
            }
        }
        let mut all = p.hero.step(FRAME, &input, &mut p.mirror);
        // Now and then somebody dies by us, and something hits us (or would).
        if frame % 100 == 50 {
            let death = ServerMsg::Death {
                at: 0,
                enemy: EnemyId(9000 + frame as u16),
                kind: 1,
                pos: Pos::new(-4.0, 6.8),
                by: Some(PlayerId(0)),
                xp: 0,
            };
            all.extend(p.hero.take(&p.mirror, &death));
        }
        if matches!(frame, 200 | 455 | 640) {
            p.mirror.take(
                &c,
                &ServerMsg::Telegraph {
                    at: p.mirror.now as u32,
                    windup: 50,
                    enemy: EnemyId(500),
                    kind: 13,
                    attack: 2,
                    from: p.hero.pos.into(),
                    dir: Angle(0),
                    marks: List::default(),
                },
            );
        }
        if frame == 290 {
            p.hero.hp = p.hero.stats.hp * 0.3;
            p.hero.bell = p.hero.bell.max(100.0);
        }
        for o in all {
            if !matches!(o, Out::Send(ClientMsg::State(_))) {
                log.push_str(&format!("{frame} {o:?}\n"));
            }
        }
        if frame % 6 == 0 {
            log.push_str(&format!(
                "{:.0} {:.0} {:?}\n",
                p.hero.hp, p.hero.bell, p.hero.stock
            ));
        }
    }
    log
}

fn with(learned: Vec<u8>, relic: Option<&RelicDef>, c: &Content) -> Save {
    let mut s = Save {
        learned,
        ..Default::default()
    };
    s.sheet.level = 25;
    if let Some(r) = relic {
        let base = c.loot.bases.iter().find(|b| b.slot == r.slot).unwrap().id;
        let affixes = List::default();
        s.worn.push(Item {
            base,
            rarity: 4,
            level: 1,
            affixes,
            relic: r.id,
        });
    }
    s
}

/// None of them is a mere word: with each one the same fight goes differently.
#[test]
fn every_node_and_relic_changes_the_fight() {
    let c = content();
    assert_eq!(c.growth.tree.len(), 24);
    assert_eq!(c.loot.relics.len(), 24);
    let bare = fight(with(vec![], None, &c));
    assert!(bare.lines().count() > 200 && bare == fight(with(vec![], None, &c)));
    for n in &c.growth.tree {
        // The way there, with and without the last step.
        let mut way = vec![n.id];
        while let Some(before) = c
            .growth
            .tree
            .iter()
            .find(|m| m.id == way[0])
            .unwrap()
            .after
            .first()
        {
            way.insert(0, *before);
        }
        let with_it = fight(with(way.clone(), None, &c));
        way.pop();
        // (Not `assert_ne`: it would print both fights.)
        assert!(
            with_it != fight(with(way, None, &c)),
            "{} does nothing",
            n.key
        );
    }
    for r in &c.loot.relics {
        let mut plain = with(vec![], Some(r), &c);
        plain.worn[0].relic = 0;
        assert!(
            fight(plain) != fight(with(vec![], Some(r), &c)),
            "{} does nothing",
            r.key
        );
    }
    // How many of them do more than change numbers.
    let new = |e: &Effect| matches!(e, Effect::When(_));
    let nodes = c
        .growth
        .tree
        .iter()
        .filter(|n| n.effects.iter().any(new))
        .count();
    assert!(nodes >= 16, "{nodes}");
}

fn worn(base: u8, relic: u8) -> Item {
    Item {
        base,
        rarity: 1,
        level: 20,
        affixes: List::default(),
        relic,
    }
}

/// Charms with a rule of their own: the fight goes differently from one with a charm that only has
/// the same number.
#[test]
fn every_charm_changes_the_fight() {
    let c = content();
    let charms = c.loot.bases.iter().filter(|b| !b.effects.is_empty());
    let mut n = 0;
    for b in charms {
        n += 1;
        assert!(b.slot == Slot::Charm && b.from_level >= 9);
        let mut save = with(vec![], None, &c);
        save.worn.push(worn(b.id, 0));
        let ruled = Hero::new(c.clone(), save.clone(), 3);
        let words = loot::describe(&c.loot, &save.worn[0]).unwrap();
        assert_eq!(words.text, b.text);
        // What it says as a rule and what it adds as a number are two things.
        let (kit, rules, _) = build(&c, &save);
        let bare = build(&c, &with(vec![], None, &c));
        assert!(rules.len() > bare.1.len() || format!("{kit:?}") != format!("{:?}", bare.0));
        assert!(ruled.stats != Hero::new(c.clone(), with(vec![], None, &c), 3).stats);
        assert!(
            fight(save) != fight(with(vec![], None, &c)),
            "{} does nothing",
            b.key
        );
    }
    assert!(n >= 5, "{n}");
}

/// A pair does more than its two halves, once, and only while both are worn.
#[test]
fn twins_are_more_than_two() {
    let c = content();
    let base = |s: Slot| c.loot.bases.iter().find(|b| b.slot == s).unwrap().id;
    let mut pairs = 0;
    for r in &c.loot.relics {
        let Some(t) = &r.twin else { continue };
        let o = c.loot.relics.iter().find(|o| o.id == t.with).unwrap();
        let mut save = with(vec![], None, &c);
        save.worn = vec![worn(base(r.slot), r.id)];
        let half = build(&c, &save).1.len();
        assert!(
            loot::describe(&c.loot, &save.worn[0])
                .unwrap()
                .twin
                .is_some()
        );
        save.worn = vec![worn(base(o.slot), o.id)];
        let other = build(&c, &save).1.len();
        save.worn.push(worn(base(r.slot), r.id));
        assert_eq!(build(&c, &save).1.len(), half + other + 1, "{}", r.key);
        // And it is to be seen in a fight.
        let both = fight(save.clone());
        save.worn[0].relic = 0;
        assert!(both != fight(save));
        pairs += 1;
    }
    // (Each of the two pairs from both sides.)
    assert_eq!(pairs, 4);
}

/// The last node comes at level 25; from then on each level gives a point of mastery.
#[test]
fn mastery_begins_where_the_tree_ends() {
    let c = content();
    let mut save = Save {
        gold: 100_000,
        ..Default::default()
    };
    save.sheet.level = 28;
    assert_eq!(
        (points(FULL), points(40), mastery(25), mastery(28)),
        (24, 24, 0, 3)
    );
    let mut h = Hero::new(c.clone(), save, 1);
    let before = h.stats;
    assert!(h.master(1) && h.stats.hp > before.hp);
    assert!(h.master(0) && h.stats.power > before.power);
    assert!(h.master(2) && h.stats.bell > before.bell);
    assert!(!h.master(0) && !h.master(7) && h.save.free_mastery() == 0);
    // It is kept, and a save that has more than its level gives loses some.
    let mut back = Save::read(&c, &h.save.write()).unwrap();
    assert_eq!(back.mastery, [1, 1, 1]);
    back.sheet.level = 26;
    back.tidy(&c);
    assert_eq!(back.free_mastery(), 0);
    assert_eq!(back.mastery.iter().sum::<u8>(), 1);
    assert!(h.forget() && h.save.mastery == [0; 3] && h.save.free_mastery() == 3);
    assert!(!h.forget());
}

/// Beyond the first tier enemies are as strong in one act as in another.
#[test]
fn later_tiers_are_the_same_level_everywhere() {
    let c = Content::game().unwrap();
    let levels = |tier: usize| {
        let t = &c.growth.tiers[tier];
        let all = c.areas.iter().map(|a| t.level(a.def.level));
        all.collect::<std::collections::BTreeSet<_>>()
    };
    assert!(levels(0).len() > 10);
    for (tier, level) in [(1, 25), (2, 32), (3, 38), (4, 44)] {
        assert_eq!(levels(tier), [level].into(), "tier {tier}");
    }
}

#[test]
fn learning_takes_points_and_a_way_forgetting_takes_gold() {
    let c = content();
    let mut h = Hero::new(c.clone(), Save::default(), 1);
    assert!(!h.learn(1), "no point at level 1");
    h.save.sheet.level = 4;
    assert!(!h.learn(4), "too far up");
    assert!(h.learn(1) && !h.learn(1) && h.learn(3) && h.learn(4));
    assert!(!h.learn(2), "three points, three nodes");
    assert!(!h.forget(), "no gold");
    h.save.gold = 80;
    let crit = h.stats.crit;
    assert!(h.forget() && h.save.gold == 5 && h.save.learned.is_empty());
    assert!(h.stats.crit < crit && h.save.free_points() == 3);
    assert!(!h.forget(), "nothing to forget");
}

#[test]
fn a_second_charge_is_ready_at_once() {
    let c = content();
    let mut h = Hero::new(c.clone(), with(vec![21, 22, 24], None, &c), 1);
    let mut m = Mirror::default();
    m.take(
        &c,
        &ServerMsg::Welcome {
            you: PlayerId(0),
            at: 0,
            pos: Pos::new(-6.0, 6.0),
            area: AreaState {
                area: 1,
                ..Default::default()
            },
            players: List::default(),
            zones: List::default(),
        },
    );
    h.pos = v2(-6.0, 6.0);
    assert_eq!(h.stock[2], 2);
    let mut cast = |h: &mut Hero, secs: f32| {
        let mut n = 0;
        for i in 0..(secs / FRAME) as u32 {
            let skill = (i % 30 == 0).then_some(2);
            let input = Input {
                skill,
                ..Default::default()
            };
            m.step(&c, FRAME);
            n += h
                .step(FRAME, &input, &mut m)
                .iter()
                .filter(|o| **o == Out::Skill(2))
                .count();
        }
        n
    };
    assert_eq!(cast(&mut h, 3.0), 2);
    assert!(!h.ready(2) && h.cooldowns[2] > 0.0);
    assert_eq!(cast(&mut h, 6.0), 1, "each comes back after its own time");
}

#[test]
fn the_smith_replaces_one_affix_and_takes_gold() {
    let c = content();
    let mut rng = geom::Rng::new(5);
    let item = loot::roll(&c.loot, 5, (2, 1.0), &mut rng).unwrap();
    let n = item.affixes.len();
    let mut s = Save {
        gold: 10_000,
        pack: vec![item.clone()],
        ..Default::default()
    };
    let at = Place::Pack(0);
    let price = s.reroll_price(&c, at).unwrap();
    assert!(price > 0);
    for i in 0..n {
        let before = s.pack[0].clone();
        assert!(s.reroll(&c, at, i, &mut rng));
        let after = &s.pack[0];
        assert_ne!(before.affixes[i].id, after.affixes[i].id);
        for k in (0..n).filter(|k| *k != i) {
            assert_eq!(before.affixes[k], after.affixes[k]);
        }
        let d = loot::describe(&c.loot, after).unwrap();
        assert_eq!(d.stats.len(), n + 1);
    }
    assert_eq!(s.gold, 10_000 - price * n as u32);
    assert!(!s.reroll(&c, at, n, &mut rng), "no such affix");
    s.gold = price - 1;
    assert!(!s.reroll(&c, at, 0, &mut rng));
    assert_eq!(s.gold, price - 1);
    let bare = Item {
        affixes: List::default(),
        rarity: 0,
        ..item
    };
    s.pack.push(bare);
    assert_eq!(s.reroll_price(&c, Place::Pack(1)), None);
    // Into the stash, back, and sold.
    assert!(s.stow(&c, Place::Pack(0)) && s.stash.len() == 1 && s.pack.len() == 1);
    assert!(s.stow(&c, Place::Stash(0)) && s.stash.is_empty());
    assert!(!s.stow(&c, Place::Stash(3)) && !s.stow(&c, Place::Worn(0)));
    let gold = s.gold;
    let got = s.sell(&c, Place::Pack(1)).unwrap();
    assert!(got > 0 && s.gold == gold + got && s.pack.len() == 1);
    // A full pack takes no more.
    let one = s.pack[0].clone();
    while s.carry(&c, one.clone()).is_ok() {}
    assert_eq!(s.pack.len(), c.growth.prices.pack);
    assert!(s.pack.len() < 100);
}

#[test]
fn relics_are_found_and_more_of_them_at_night() {
    let c = content();
    let mut rng = geom::Rng::new(5);
    let mut count = |luck| {
        let mut n = 0;
        for _ in 0..6000 {
            let i = loot::roll(&c.loot, 10, (0, luck), &mut rng).unwrap();
            assert_eq!(i.relic != 0, usize::from(i.rarity) == loot::RELIC);
            if let Some(r) = c.loot.relics.iter().find(|r| r.id == i.relic) {
                let d = loot::describe(&c.loot, &i).unwrap();
                assert_eq!(
                    (d.slot, &d.name, d.text.as_ref()),
                    (r.slot, &r.name, Some(&r.text))
                );
                n += 1;
            }
        }
        n
    };
    let (first, later) = (count(1.0), count(5.5));
    assert!(
        (90..220).contains(&first) && later > first * 2,
        "{first} {later}"
    );
}

/// A character of the first version, as it was written then. Never change this text.
const VERSION_1: &str = r#"{
  "sheet": { "name": "Ada", "level": 7, "look": [1, 0, 3, 0, 0, 0, 0, 0] },
  "xp": 123.5,
  "worn": [ { "base": 1, "rarity": 2, "level": 6, "affixes": [ { "id": 2, "value": 7 }, { "id": 7, "value": 3 }, { "id": 9, "value": 1 } ] } ],
  "pack": [ { "base": 40, "rarity": 0, "level": 5, "affixes": [] } ]
}"#;

#[test]
fn old_characters_live_on() {
    let c = content();
    let s = Save::read(&c, VERSION_1).unwrap();
    assert_eq!((s.version, s.sheet.level, s.xp), (SAVE_VERSION, 7, 123.5));
    assert_eq!((&*s.sheet.name, s.sheet.look[2], s.gold), ("Ada", 3, 140));
    assert_eq!((s.worn.len(), s.worn[0].relic, s.pack.len()), (1, 0, 1));
    assert_eq!((s.free_points(), s.tier, s.stash.len()), (6, 0, 0));
    // More than one can carry now goes to the stash.
    let one = r#"{ "base": 40, "rarity": 0, "level": 5, "affixes": [] }"#;
    let many = VERSION_1.replace(one, &[one; 55].join(","));
    let much = Save::read(&c, &many).unwrap();
    assert_eq!((much.pack.len(), much.stash.len()), (24, 31));
    // Written and read again it is the same.
    assert_eq!(Save::read(&c, &s.write()).unwrap(), s);
    // Also as a part of something larger, as the game keeps it.
    let whole = format!("[7, {VERSION_1}]");
    let (_, part): (u8, Save) = serde_json::from_str(&whole).unwrap();
    assert_eq!(part, s);
    let hero = Hero::new(c.clone(), s, 1);
    assert!(hero.stats.power > 17.0);
}

#[test]
fn odd_saves_are_put_right_or_left_alone() {
    let c = content();
    let newer =
        r#"{ "version": 99, "sheet": { "name": "Ada", "level": 7, "look": [0,0,0,0,0,0,0,0] } }"#;
    assert!(matches!(Save::read(&c, newer), Err(SaveError::Newer)));
    assert!(matches!(
        Save::read(&c, "{ half"),
        Err(SaveError::Broken(_))
    ));
    assert!(matches!(Save::read(&c, "[]"), Err(SaveError::Broken(_))));
    assert!(serde_json::from_str::<(u8, Save)>(&format!("[7, {newer}]")).is_err());
    // Nodes that are gone, that hang in the air, or that are too many.
    let mut s = Save {
        learned: vec![1, 200, 8, 11, 12, 13],
        tier: 250,
        ..Default::default()
    };
    s.sheet.level = 4;
    let back = Save::read(&c, &s.write()).unwrap();
    assert_eq!((back.learned.len(), back.free_points()), (3, 0));
    assert!(!back.learned.contains(&200) && !back.learned.contains(&8));
    assert_eq!(usize::from(back.tier), c.growth.tiers.len() - 1);
}

/// The maps of three acts by their level (docs/CAMPAIGN.md), walked by one who hurries and by one
/// who clears everything. Until those maps are there this counts with the graveyard as the measure
/// of each: what its packs on the way are worth, and all of them.
#[test]
fn nobody_runs_away_from_the_level_of_the_maps() {
    let c = courts();
    let text = include_str!("../../../godot/data/graveyard.json");
    let map = Content::with_area(text).unwrap();
    let def = &map.area_by_key("graveyard").unwrap().def;
    let worth = |all: bool| -> f32 {
        let some = def.groups.iter().filter(|g| all || !g.side);
        some.flat_map(|g| g.waves.iter().flatten())
            .map(|s| {
                let d = &map.foes[map.foe_index(&s.foe).unwrap()];
                d.xp * s.n as f32 * if s.elite { 2.5 } else { 1.0 }
            })
            .sum()
    };
    let maps = [
        1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 14, 15, 16, 17, 18, 19, 20, 22, 23, 24,
    ];
    let x = &c.hero.xp.long;
    for (who, all) in [("in a hurry", false), ("thorough", true)] {
        let (mut level, mut xp) = (1u8, 0.0);
        for place in maps {
            // (Pack after pack, as it comes.)
            for _ in 0..100 {
                xp += worth(all) / 100.0 * level_times(place) * x.part(level, place);
                let need = x.needed(level);
                if xp >= need {
                    (level, xp) = (level + 1, xp - need);
                }
            }
            println!("{who}: level {level} after the map of level {place}");
            let off = i32::from(level) - i32::from(place);
            assert!((-1..=2).contains(&off), "{who}: {level} after {place}");
        }
        assert!((24..=26).contains(&level), "{who}: {level} at the end");
    }
}

/// What is not in this release cannot be entered, and the last map that is opens the next tier.
#[test]
fn ways_into_later_acts_are_shut() {
    let c = Content::game().unwrap();
    assert!(c.released(1) && !c.released(4));
    assert!(c.leads("rowanfall").is_some() && c.leads("glasshouse").is_none());
    let whole = Content::everything().unwrap();
    assert!(whole.leads("glasshouse").is_some());
    assert_eq!(c.hash, whole.hash);
}

/// How one keeps up with the enemies: how long one lasts and how hard one strikes, compared with
/// enemies of the same level, for somebody who wears the best of what they find. After the first
/// levels, in which empty slots are filled, that hardly changes: later maps need no ever larger
/// `danger`.
#[test]
fn what_one_wears_keeps_pace_with_the_enemies() {
    let c = courts();
    let at = |level: u8| {
        let (mut lasts, mut strikes) = (0.0, 0.0);
        let n = 12;
        for seed in 0..n {
            let mut rng = geom::Rng::new(seed);
            let mut save = Save::default();
            save.sheet.level = level;
            let mut h = Hero::new(c.clone(), save, seed);
            let mut bot = Bot::new(seed);
            bot.branch = Some(Branch::Blade);
            // (About as much as lies on the way of the last two maps.)
            for l in [level.saturating_sub(1).max(1), level] {
                let bag = (0..18).filter_map(|_| loot::roll(&c.loot, l, (0, 1.0), &mut rng));
                bot.tidy(&c, &mut h, bag.collect());
            }
            let (s, (damage, health)) = (&h.stats, c.foe_times(level));
            lasts += s.hp / (1.0 - s.guard) / damage / n as f32;
            strikes += s.power * (1.0 + s.crit) / (1.0 - s.haste * 0.5) / health / n as f32;
        }
        println!("level {level}: lasts {lasts:.0}, strikes {strikes:.1}");
        (lasts, strikes)
    };
    let (lasts, strikes) = at(4);
    for level in [6, 9, 13, 17, 21, 25] {
        let now = at(level);
        for (then, now) in [(lasts, now.0), (strikes, now.1)] {
            assert!(
                (now / then - 1.0).abs() < 0.2,
                "level {level}: {then} {now}"
            );
        }
    }
}

/// A character of the third version, saved by that game after a bot had played a while with it.
/// (Never change this file.)
#[test]
fn a_character_of_version_3_goes_on() {
    let text = include_str!("data/save_v3.json");
    let old: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(old["version"], 3);
    let c = Content::game().unwrap();
    let s = Save::read(&c, text).unwrap();
    assert_eq!((s.version, s.sheet.level, s.gold), (SAVE_VERSION, 5, 3448));
    let many = |k: &str| old[k].as_array().unwrap().len();
    assert_eq!(s.worn.len(), many("worn"));
    assert_eq!((s.pack.len(), s.stash.len()), (many("pack"), many("stash")));
    assert!(!s.worn.is_empty() && !s.pack.is_empty() && !s.stash.is_empty());
    assert_eq!((s.story.len(), s.ways.len()), (8, 2));
    assert!(s.deals.is_empty() && !s.asked);
    // It is played, and saved and read again: everything is there.
    let h = Hero::new(c.clone(), s.clone(), 3);
    assert!(h.save.mark != 0);
    for i in s.pack.iter().chain(&s.stash).chain(&s.worn) {
        assert!(h.can_give(i), "{i:?}");
    }
    let again = Save::read(&c, &h.save.write()).unwrap();
    assert_eq!(again, h.save);
    assert_eq!(
        (again.pack, again.stash, again.story),
        (s.pack, s.stash, s.story)
    );
}

/// The first Rowanfall was small and came straight after the cloister. Whoever stood in it then does
/// not wake up in the middle of the new one.
#[test]
fn whoever_stood_in_the_old_rowanfall_goes_on_where_the_second_act_begins() {
    let mut old: serde_json::Value =
        serde_json::from_str(include_str!("data/save_v3.json")).unwrap();
    let c = Content::game().unwrap();
    for area in [2, 3] {
        old["at"] = serde_json::json!([area, 1]);
        old["ways"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!([area, 7]));
        let quiet = serde_json::json!([0, area, 127]);
        old["quiet"].as_array_mut().unwrap().push(quiet);
        let s = Save::read(&c, &old.to_string()).unwrap();
        assert_eq!(s.at, Some((20, 0)));
        assert!(s.ways.contains(&(20, 1)) && s.ways.contains(&(11, 5)));
        assert!(s.ways.iter().all(|w| w.0 != 2 && w.0 != 3));
        assert!(s.quiet.iter().all(|q| q.1 != 2 && q.1 != 3) && s.quiet.len() == 4);
        // And that is where they are, among enemies that are all still there.
        let mut w = World::new(c.clone(), 1);
        w.begin(&s);
        let id = w.join(s.sheet.clone(), true, None).unwrap();
        let mut m = Mirror::default();
        for (to, msg) in w.drain() {
            if to.includes(id) {
                m.take(&c, &msg);
            }
        }
        assert_eq!((m.area.area, m.area.cleared), (20, 0));
        let road = &c.area(20).unwrap().def;
        let here = w.foes(20).len();
        assert!(here > 0 || !road.groups.is_empty());
    }
}
