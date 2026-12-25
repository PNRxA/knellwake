//! What the dead leave: for everybody their own.

use std::collections::BTreeMap;

use knell_protocol::{Affix, Item};

use crate::content::{AffixDef, BaseDef, LootDef, Slot, Stat};
use crate::geom::Rng;

/// `chance`: how many things on average. Beyond 1 something is certain, and better than usual.
pub fn drops(d: &LootDef, chance: f32, level: u8, rng: &mut Rng) -> Vec<Item> {
    let n = chance as usize + usize::from(rng.unit() < chance.fract());
    (0..n)
        .filter_map(|i| roll(d, level, usize::from(chance >= 1.0 && i == 0), rng))
        .collect()
}

/// One item. `at_least`: index of the lowest rarity it may have.
pub fn roll(d: &LootDef, level: u8, at_least: usize, rng: &mut Rng) -> Option<Item> {
    let fits = |b: &BaseDef| if b.from_level <= level { 1.0 } else { 0.0 };
    let base = &d.bases[rng.pick(d.bases.iter().map(fits))?];
    let weights = d.rarities.iter().enumerate();
    let rarity = rng.pick(weights.map(|(i, r)| if i >= at_least { r.weight } else { 0.0 }))?;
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
        let a = &d.affixes[i];
        let grown = 1.0 + a.grow * f32::from(level.max(1) - 1);
        let value = (rng.range(a.range[0], a.range[1] + 0.99) * grown)
            .floor()
            .max(1.0);
        affixes.push(Affix {
            id: a.id,
            value: value as u16,
        });
    }
    let affixes = affixes.into_iter().collect();
    Some(Item {
        base: base.id,
        rarity: rarity as u8,
        level,
        affixes,
    })
}

/// What an item is and does, in words the client can show.
#[derive(Debug, Clone, PartialEq)]
pub struct Described {
    pub name: String,
    pub slot: Slot,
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
    Some(Described {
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
