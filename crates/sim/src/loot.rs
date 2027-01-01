//! What the dead leave: for everybody their own.

use std::collections::BTreeMap;

use knell_protocol::{Affix, Item};

use crate::content::{AffixDef, BaseDef, LootDef, Slot, Stat};
use crate::geom::Rng;

/// `chance`: how many things on average. Beyond 1 something is certain, and the first of it at
/// least hallowed.
///
/// `luck`: what the weight of everything rare is multiplied with.
pub fn drops(d: &LootDef, (chance, luck): (f32, f32), level: u8, rng: &mut Rng) -> Vec<Item> {
    let n = chance as usize + usize::from(rng.unit() < chance.fract());
    (0..n)
        .filter_map(|i| {
            roll(
                d,
                level,
                (if chance >= 1.0 && i == 0 { 2 } else { 0 }, luck),
                rng,
            )
        })
        .collect()
}

/// One item. `at_least`: index of the lowest rarity it may have.
pub fn roll(d: &LootDef, level: u8, rarity: (usize, f32), rng: &mut Rng) -> Option<Item> {
    roll_for(d, level, rarity, None, rng)
}

/// The same, for this slot. (Then it is no relic: those choose their kind themselves.)
pub fn roll_for(
    d: &LootDef,
    level: u8,
    (at_least, luck): (usize, f32),
    slot: Option<Slot>,
    rng: &mut Rng,
) -> Option<Item> {
    let known = |b: &BaseDef| b.from_level <= level && slot.is_none_or(|s| s == b.slot);
    // (Those with a rule of their own share what the plain ones of their slot have: they make
    // nothing else rarer, weapons least of all.)
    let share = |b: &BaseDef| {
        let same = || d.bases.iter().filter(|o| o.slot == b.slot && known(o));
        let plain = same().filter(|o| o.effects.is_empty()).count();
        if known(b) {
            plain as f32 / same().count().max(1) as f32
        } else {
            0.0
        }
    };
    let mut base = &d.bases[rng.pick(d.bases.iter().map(share))?];
    let weights = d.rarities.iter().enumerate().map(|(i, r)| match i {
        _ if i < at_least || i == RELIC && slot.is_some() => 0.0,
        0 | 1 => r.weight,
        _ => r.weight * luck,
    });
    let rarity = rng.pick(weights)?;
    let mut relic = 0;
    if rarity == RELIC {
        // Which one comes first, then a thing of its kind.
        let old = |r: &crate::content::RelicDef| if r.from_level <= level { 1.0 } else { 0.0 };
        let r = &d.relics[rng.pick(d.relics.iter().map(old))?];
        // (One that has a rule of its own already is no relic besides.)
        let kind = |b: &BaseDef| {
            let ok = b.slot == r.slot && known(b) && b.effects.is_empty();
            if ok { 1.0 } else { 0.0 }
        };
        base = &d.bases[rng.pick(d.bases.iter().map(kind))?];
        relic = r.id;
    }
    let [from, to] = d.rarities[rarity].affixes;
    let n = usize::from(from) + rng.below(usize::from(to.saturating_sub(from)) + 1);
    let mut affixes: Vec<Affix> = Vec::new();
    for _ in 0..n {
        let free = |a: &AffixDef| {
            let here = a.slots.is_empty() || a.slots.contains(&base.slot);
            if here && !affixes.iter().any(|b| b.id == a.id) {
                a.weight
            } else {
                0.0
            }
        };
        let Some(i) = rng.pick(d.affixes.iter().map(free)) else {
            break;
        };
        affixes.push(worth(&d.affixes[i], level, rng));
    }
    let affixes = affixes.into_iter().collect();
    Some(Item {
        base: base.id,
        rarity: rarity as u8,
        level,
        affixes,
        relic,
    })
}

/// Index of the rarity whose items have a relic's power.
pub const RELIC: usize = 4;

fn worth(a: &AffixDef, level: u8, rng: &mut Rng) -> Affix {
    let grown = 1.0 + a.grow * f32::from(level.max(1) - 1);
    let value = (rng.range(a.range[0], a.range[1] + 0.99) * grown)
        .floor()
        .max(1.0);
    Affix {
        id: a.id,
        value: value as u16,
    }
}

/// Another affix in place of number `i`: never the same one, if there is another. `false`: there is
/// none to replace.
pub fn reroll(d: &LootDef, item: &mut Item, i: usize, rng: &mut Rng) -> bool {
    let Some(base) = d.bases.iter().find(|b| b.id == item.base) else {
        return false;
    };
    let mut all = item.affixes.clone().into_vec();
    if i >= all.len() {
        return false;
    }
    let free = |a: &AffixDef| {
        let here = a.slots.is_empty() || a.slots.contains(&base.slot);
        if here && !all.iter().any(|b| b.id == a.id) {
            a.weight
        } else {
            0.0
        }
    };
    let new = rng.pick(d.affixes.iter().map(free));
    let new = new.or_else(|| d.affixes.iter().position(|a| a.id == all[i].id));
    let Some(new) = new else { return false };
    all[i] = worth(&d.affixes[new], item.level, rng);
    item.affixes = all.into_iter().collect();
    true
}

/// What an item is and does, in words the client can show.
#[derive(Debug, Clone, PartialEq)]
pub struct Described {
    pub name: String,
    pub slot: Slot,
    /// What a relic does, in a sentence.
    pub text: Option<String>,
    /// And what it does besides if its twin is worn, too.
    pub twin: Option<String>,
    /// The base first.
    pub stats: Vec<(Stat, f32)>,
}

/// `None` for an item of another version of the game.
pub fn describe(d: &LootDef, item: &Item) -> Option<Described> {
    let base = d.bases.iter().find(|b| b.id == item.base)?;
    let rarity = d.rarities.get(usize::from(item.rarity))?;
    let grown = 1.0 + base.grow * f32::from(item.level.max(1) - 1);
    let mut stats = vec![(base.stat, (base.value * grown * rarity.times).round())];
    let mut name = base.name.clone();
    let (mut before, mut after) = (false, false);
    for a in item.affixes.iter() {
        let def = d.affixes.iter().find(|x| x.id == a.id)?;
        stats.push((def.stat, f32::from(a.value)));
        // One word before the name and one after it.
        if def.name.starts_with("of ") {
            if !std::mem::replace(&mut after, true) {
                name = format!("{name} {}", def.name);
            }
        } else if !std::mem::replace(&mut before, true) {
            name = format!("{} {name}", def.name);
        }
    }
    let relic = d.relics.iter().find(|r| r.id == item.relic);
    if let Some(r) = relic {
        name.clone_from(&r.name);
    }
    Some(Described {
        text: relic.map(|r| r.text.clone()).or(base.text.clone()),
        twin: relic.and_then(|r| r.twin.as_ref()).map(|t| t.text.clone()),
        name,
        slot: base.slot,
        stats,
    })
}

/// Sum of all that is worn.
pub fn total<'a>(d: &LootDef, worn: impl IntoIterator<Item = &'a Item>) -> BTreeMap<Stat, f32> {
    let mut sum = BTreeMap::new();
    for (stat, value) in worn
        .into_iter()
        .filter_map(|i| describe(d, i))
        .flat_map(|i| i.stats)
    {
        *sum.entry(stat).or_insert(0.0) += value;
    }
    sum
}
