//! A bag and a stash without an end, rules that sell what is picked up, and sales taken back.

use std::time::{Duration, Instant};

use knell_protocol::*;
use knell_sim::*;

fn content() -> std::sync::Arc<Content> {
    Content::game().unwrap()
}

fn many(c: &Content, n: usize, seed: u64) -> Vec<Item> {
    let mut rng = geom::Rng::new(seed);
    let one = |i: usize| loot::roll(&c.loot, 1 + (i % 20) as u8, (i % 5, 1.0), &mut rng);
    (0..n).filter_map(one).collect()
}

fn thing(base: u8, rarity: u8, level: u8) -> Item {
    Item {
        base,
        rarity,
        level,
        affixes: List::default(),
        relic: 0,
    }
}

fn save(level: u8) -> Save {
    let mut s = Save::default();
    s.sheet.level = level;
    s
}

fn rule(rarities: &[u8]) -> SellRule {
    SellRule {
        on: true,
        rarities: rarities.to_vec(),
        ..Default::default()
    }
}

fn is_sold(p: Picked) -> bool {
    matches!(p, Picked::Sold { .. })
}

#[test]
fn five_thousand_things_in_each() {
    let c = content();
    let mut s = save(20);
    s.pack = many(&c, 5000, 1);
    s.stash = many(&c, 5000, 2);
    s.rules = vec![rule(&[0, 1])];
    for i in 0..30 {
        s.pick(&c, thing(1, 0, i + 1), true);
    }
    s.tidy(&c);
    let from = Instant::now();
    let text = s.write();
    let wrote = from.elapsed();
    let from = Instant::now();
    let back = Save::read(&c, &text).unwrap();
    let read = from.elapsed();
    println!(
        "{} things: {} bytes, written in {wrote:?}, read in {read:?}",
        s.pack.len() + s.stash.len(),
        text.len()
    );
    assert_eq!(back, s);
    assert_eq!(
        (s.pack.len(), s.stash.len(), s.sold.len()),
        (5000, 5000, 20)
    );
    // (Far more than it takes, so that a busy computer does not matter.)
    assert!(wrote + read < Duration::from_secs(2));
    // To and fro, and nothing stops it.
    let mut h = Hero::new(c.clone(), back, 1);
    for _ in 0..5000 {
        assert!(h.save.stow(Place::Pack(0)));
    }
    assert_eq!((h.save.pack.len(), h.save.stash.len()), (0, 10_000));
    for _ in 0..10_000 {
        assert!(h.save.stow(Place::Stash(0)));
    }
    assert!(!h.save.stow(Place::Stash(0)) && h.save.pack.len() == 10_000);
    let laid = h.lay(&(0..10_000).collect::<Vec<_>>(), 5);
    assert_eq!(laid.items.len(), 24);
}

#[test]
fn without_a_rule_nothing_is_sold() {
    let c = content();
    let mut s = save(20);
    assert!(s.rules.is_empty());
    for i in many(&c, 200, 3) {
        assert_eq!(s.pick(&c, i, true), Picked::Kept);
    }
    // One that is off, and one that names nothing.
    s.rules = vec![
        SellRule {
            on: false,
            ..rule(&[0, 1, 2, 3, 4])
        },
        rule(&[]),
    ];
    for i in many(&c, 200, 4) {
        assert_eq!(s.pick(&c, i, true), Picked::Kept);
    }
    assert_eq!((s.pack.len(), s.gold), (400, 0));
}

#[test]
fn each_part_of_a_rule_counts() {
    let c = content();
    // By rarity, at the price it has everywhere.
    let mut s = save(10);
    s.rules = vec![rule(&[0, 1])];
    let price = s.worth(&c, &thing(1, 1, 5));
    assert!(price > 0);
    let sold = s.pick(&c, thing(1, 1, 5), true);
    assert_eq!(sold, Picked::Sold { gold: price });
    assert_eq!((s.gold, s.pack.len(), s.sold.len()), (price, 0, 1));
    assert_eq!(s.pick(&c, thing(1, 2, 5), true), Picked::Kept);
    // By slot.
    s.rules = vec![SellRule {
        slots: vec![Slot::Boots, Slot::Hood],
        ..rule(&[0, 1, 2, 3])
    }];
    assert!(is_sold(s.pick(&c, thing(40, 3, 5), true)));
    assert!(is_sold(s.pick(&c, thing(10, 0, 5), true)));
    assert!(!is_sold(s.pick(&c, thing(20, 0, 5), true)));
    // By how far it is below the character.
    s.rules = vec![SellRule {
        below: Some(3),
        ..rule(&[0])
    }];
    assert!(is_sold(s.pick(&c, thing(1, 0, 7), true)));
    assert!(!is_sold(s.pick(&c, thing(1, 0, 8), true)));
    assert!(!is_sold(s.pick(&c, thing(1, 0, 255), true)));
    // Only what is no better than what is worn; nothing worn there: it is kept.
    s.rules = vec![SellRule {
        worse: true,
        ..rule(&[0, 1, 2, 3])
    }];
    assert!(!is_sold(s.pick(&c, thing(1, 0, 1), true)));
    s.worn = vec![thing(1, 1, 8)];
    assert!(is_sold(s.pick(&c, thing(1, 0, 8), true)));
    assert!(is_sold(s.pick(&c, thing(1, 1, 8), true)), "the same");
    assert!(!is_sold(s.pick(&c, thing(1, 0, 20), true)));
    assert!(!is_sold(s.pick(&c, thing(20, 0, 1), true)), "another slot");
    let mut other = thing(1, 0, 2);
    other.affixes = [Affix { id: 7, value: 1 }].into_iter().collect();
    assert!(!is_sold(s.pick(&c, other, true)), "one number is higher");
    // All of it together, and one of several rules is enough.
    s.rules = vec![
        SellRule {
            slots: vec![Slot::Coat],
            below: Some(2),
            ..rule(&[1])
        },
        rule(&[3]),
    ];
    assert!(is_sold(s.pick(&c, thing(20, 1, 8), true)));
    for no in [thing(20, 1, 9), thing(20, 0, 8), thing(1, 1, 8)] {
        assert!(!is_sold(s.pick(&c, no, true)));
    }
    assert_eq!(s.matching(&c, &thing(1, 3, 10)), Some(1));
    s.rules[1].on = false;
    assert_eq!(s.matching(&c, &thing(1, 3, 10)), None);
}

/// A charm with a rule of its own is never "no better": numbers do not say what it does.
#[test]
fn a_rule_of_its_own_is_worth_something() {
    let c = content();
    let mut s = save(20);
    let charm = c.loot.bases.iter().find(|b| !b.effects.is_empty()).unwrap();
    s.worn = vec![thing(charm.id, 3, 20)];
    s.rules = vec![SellRule {
        worse: true,
        ..rule(&[0])
    }];
    assert_eq!(s.pick(&c, thing(charm.id, 0, 9), true), Picked::Kept);
}

#[test]
fn what_no_rule_sells() {
    let c = content();
    let mut s = save(20);
    s.rules = vec![rule(&[0, 1, 2, 3])];
    // Relics, unless they are named.
    let r = &c.loot.relics[0];
    let base = c.loot.bases.iter().find(|b| b.slot == r.slot).unwrap().id;
    for rarity in [4, 0] {
        let relic = Item {
            relic: r.id,
            ..thing(base, rarity, 1)
        };
        assert_eq!(s.pick(&c, relic, true), Picked::Kept);
    }
    s.rules.push(rule(&[4]));
    let relic = Item {
        relic: r.id,
        ..thing(base, 4, 1)
    };
    assert!(is_sold(s.pick(&c, relic, true)));
    // What was given, dropped by oneself, or earned.
    assert_eq!(s.pick(&c, thing(1, 0, 1), false), Picked::Kept);
    // What this version does not know.
    assert_eq!(s.pick(&c, thing(250, 0, 1), true), Picked::Kept);
    // Out of the stash, and what comes by a trade.
    s.stash.push(thing(1, 0, 1));
    assert!(s.stow(Place::Stash(0)) && s.pack.last() == Some(&thing(1, 0, 1)));
    let id = DealId {
        judge: 7,
        number: 1,
    };
    let laid = Laid {
        items: [thing(1, 0, 2)].into_iter().collect(),
        gold: 0,
    };
    s.deals.push(Deal {
        id,
        with: "Bryn".into(),
        other: 9,
        gives: Laid::default(),
        gets: laid,
    });
    let gold = s.gold;
    assert!(s.settle(id, true) && s.pack.last() == Some(&thing(1, 0, 2)));
    assert_eq!(s.gold, gold);
}

#[test]
fn the_last_twenty_sales_can_be_taken_back() {
    let c = content();
    let mut s = save(30);
    s.rules = vec![rule(&[0])];
    for level in 1..=15 {
        assert!(is_sold(s.pick(&c, thing(1, 0, level), true)));
        s.pack.push(thing(20, 2, level));
        assert!(s.sell(&c, Place::Pack(0)).is_some());
    }
    assert_eq!((s.sold.len(), s.pack.len()), (BUY_BACK, 0));
    assert_eq!(s.sold.last().unwrap().item, thing(20, 2, 15));
    // It is kept, and costs what it went for, whatever it would bring now.
    let mut s = Save::read(&c, &s.write()).unwrap();
    let (gold, one) = (s.gold, s.sold[3].clone());
    assert!(s.buy_back(3));
    assert_eq!(
        (s.gold, s.pack.as_slice()),
        (gold - one.gold, &[one.item][..])
    );
    assert_eq!(s.sold.len(), 19);
    // Not without the gold, and not what is not there.
    s.gold = s.sold[0].gold - 1;
    let before = s.clone();
    assert!(!s.buy_back(0) && !s.buy_back(19) && s == before);
    // A purse that is full gets no more than fits, and that is the price then.
    s.gold = u32::MAX - 1;
    s.pack = vec![thing(20, 3, 9)];
    assert_eq!(s.sell(&c, Place::Pack(0)), Some(1));
    assert!(s.buy_back(s.sold.len() - 1) && s.gold == u32::MAX - 1);
}

/// The game is killed after any step, with any older state on the disk: all that there is of things
/// and gold is what it was at one moment, never both and never neither.
#[test]
fn killed_between_picking_up_selling_and_saving() {
    let c = content();
    let mut rng = geom::Rng::new(8);
    let mut s = save(12);
    s.gold = 5000;
    s.rules = vec![rule(&[0, 1])];
    // What all is worth together: a sale and a way back change nothing of it.
    let worth = |s: &Save| -> u64 {
        let all = s.pack.iter().chain(&s.stash);
        all.map(|i| u64::from(s.worth(&c, i))).sum::<u64>() + u64::from(s.gold)
    };
    let mut disk = s.write();
    let (mut kills, mut found) = (0, worth(&s));
    for _ in 0..3000 {
        match rng.below(5) {
            0 | 1 => {
                let level = 1 + rng.below(12) as u8;
                let item = loot::roll(&c.loot, level, (0, 1.0), &mut rng).unwrap();
                found += u64::from(s.worth(&c, &item));
                s.pick(&c, item, true);
            }
            2 if !s.pack.is_empty() => {
                s.sell(&c, Place::Pack(rng.below(s.pack.len())));
            }
            3 if !s.sold.is_empty() => {
                s.buy_back(rng.below(s.sold.len()));
            }
            _ => {
                s.stow(Place::Pack(0));
            }
        }
        assert_eq!(worth(&s), found);
        match rng.below(3) {
            0 => disk = s.write(),
            1 => {
                s = Save::read(&c, &disk).unwrap();
                (kills, found) = (kills + 1, worth(&s));
            }
            _ => {}
        }
    }
    assert!(kills > 500);
}

/// A save of the version before: with a full bag and a chest, and no word about rules.
#[test]
fn older_saves_go_on() {
    let c = content();
    let mut s = save(9);
    (s.pack, s.stash) = (many(&c, 24, 5), many(&c, 120, 6));
    let mut old = serde_json::to_value(&s).unwrap();
    old["version"] = 4.into();
    for new in ["rules", "sold"] {
        assert!(old.as_object_mut().unwrap().remove(new).is_some());
    }
    let read = Save::read(&c, &old.to_string()).unwrap();
    // (Which skills there were is said in `skills.rs`.)
    s.skills = read.skills.clone();
    assert_eq!(read, s);
    // Things no version knows are kept as well.
    s.pack.push(thing(250, 9, 0));
    assert_eq!(Save::read(&c, &s.write()).unwrap().pack.len(), 25);
    // And nonsense is refused, not half read.
    old["pack"] = "many".into();
    assert!(matches!(
        Save::read(&c, &old.to_string()),
        Err(SaveError::Broken(_))
    ));
    old["pack"] = serde_json::json!([{ "base": 1 }]);
    assert!(Save::read(&c, &old.to_string()).is_err());
}
