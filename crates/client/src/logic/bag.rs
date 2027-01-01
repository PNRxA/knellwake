//! What lies around, what is carried, what is worn.

use knell_protocol::Item;
use knell_sim::loot::{Described, describe};
use knell_sim::{Content, Hero, Picked, Place, Slot, Stat, V2};

/// From so near a thing can be taken up.
pub const REACH: f32 = 1.8;

pub const SLOTS: [Slot; 6] = [
    Slot::Weapon,
    Slot::Hood,
    Slot::Coat,
    Slot::Gloves,
    Slot::Boots,
    Slot::Charm,
];

pub fn slot_name(s: Slot) -> &'static str {
    match s {
        Slot::Weapon => "Weapon",
        Slot::Hood => "Hood",
        Slot::Coat => "Coat",
        Slot::Gloves => "Gloves",
        Slot::Boots => "Boots",
        Slot::Charm => "Charm",
    }
}

/// Name and whether it is a percentage.
pub fn stat_name(s: Stat) -> (&'static str, bool) {
    match s {
        Stat::Power => ("power", false),
        Stat::Might => ("damage", true),
        Stat::Health => ("health", false),
        Stat::Guard => ("guard", true),
        Stat::Speed => ("speed", true),
        Stat::Haste => ("shorter cooldowns", true),
        Stat::Crit => ("chance of a critical blow", true),
        Stat::Bowl => ("fills the bowl", true),
        Stat::Leech => ("health for each blow", false),
        Stat::Vigour => ("health", true),
        Stat::Greed => ("gold", true),
        Stat::Throat => ("room in the bowl", true),
    }
}

pub fn stat_line(s: Stat, v: f32) -> String {
    if s == Stat::Haste {
        return change_line(s, v);
    }
    let (name, percent) = stat_name(s);
    format!("{v:+.0}{} {name}", if percent { "%" } else { "" })
}

/// What one gains or loses, in words that can be read one way only: "1% less guard".
pub fn change_line(s: Stat, v: f32) -> String {
    // (Shorter is better: "less shorter" is what nobody says.)
    if s == Stat::Haste {
        let how = if v < 0.0 { "longer" } else { "shorter" };
        return format!("cooldowns {:.0}% {how}", v.abs());
    }
    let (name, percent) = stat_name(s);
    let much = if v < 0.0 { "less" } else { "more" };
    format!(
        "{:.0}{} {much} {name}",
        v.abs(),
        if percent { "%" } else { "" }
    )
}

/// What is worn in this place.
pub fn worn(c: &Content, hero: &Hero, slot: Slot) -> Option<Item> {
    let here = |i: &&Item| describe(&c.loot, i).is_some_and(|d| d.slot == slot);
    hero.save.worn.iter().find(here).cloned()
}

/// What it has of each stat, all together, in the order in which they are named: first what its kind always has.
pub fn sums(d: &Described) -> Vec<(Stat, f32)> {
    let mut all: Vec<(Stat, f32)> = Vec::new();
    for (s, v) in &d.stats {
        match all.iter_mut().find(|x| x.0 == *s) {
            Some(x) => x.1 += v,
            None => all.push((*s, *v)),
        }
    }
    all
}

/// Every stat that would change if `new` were put on in place of `old`.
pub fn compare(new: &Described, old: Option<&Described>) -> Vec<(Stat, f32)> {
    let sum = |d: Option<&Described>, s: Stat| -> f32 {
        d.map_or(0.0, |d| {
            d.stats.iter().filter(|x| x.0 == s).map(|x| x.1).sum()
        })
    };
    let mut stats: Vec<Stat> = new.stats.iter().map(|s| s.0).collect();
    stats.extend(old.iter().flat_map(|d| d.stats.iter().map(|s| s.0)));
    stats.sort_unstable();
    stats.dedup();
    let of = |s: Stat| (s, sum(Some(new), s) - sum(old, s));
    stats.into_iter().map(of).filter(|d| d.1 != 0.0).collect()
}

/// What of this rarity lies in the bag and can go all at once. Never what is worn, a relic, a charm, or what lies on the table of a
/// trade; nor what this version does not know.
pub fn heap(hero: &Hero, rarity: u8, only: Option<Slot>) -> Vec<usize> {
    let lies = crate::logic::trade::placed(&hero.save.pack, hero.laid());
    let loot = &hero.content().loot;
    let plain = |i: &Item| {
        i.rarity == rarity
            && i.relic == 0
            && describe(loot, i)
                .is_some_and(|d| d.slot != Slot::Charm && only.is_none_or(|s| s == d.slot))
    };
    let all = hero.save.pack.iter().enumerate();
    all.filter(|(n, i)| plain(i) && !lies.get(*n).copied().unwrap_or(false))
        .map(|(n, _)| n)
        .collect()
}

/// Sells that; how many it was, and for how much.
pub fn sell_all(hero: &mut Hero, rarity: u8, only: Option<Slot>) -> (usize, u32) {
    let c = hero.content().clone();
    let all = heap(hero, rarity, only);
    let sold = all
        .iter()
        .rev()
        .filter_map(|i| hero.save.sell(&c, Place::Pack(*i)));
    let gold: Vec<u32> = sold.collect();
    (gold.len(), gold.iter().sum())
}

/// So many are dropped at once at most: more would not find room around one's feet.
pub const DROPS: usize = 100;

/// Takes that out of the bag.
pub fn empty_out(hero: &mut Hero, rarity: u8, only: Option<Slot>) -> Vec<Item> {
    let mut all = heap(hero, rarity, only);
    all.truncate(DROPS);
    all.iter()
        .rev()
        .map(|i| hero.save.pack.remove(*i))
        .collect()
}

/// What the rules have sold: several in quick succession are told of in one line.
#[derive(Debug, Default)]
pub struct Sales {
    count: usize,
    gold: u32,
    line: String,
    since: f32,
    /// Which line the new one takes the place of.
    pub instead_of: Option<String>,
}

impl Sales {
    /// So long after the last one a sale begins a new line.
    const APART: f32 = 3.0;

    pub fn pass(&mut self, dt: f32) {
        self.since += dt;
    }

    /// Whether a rule has sold anything since the game was started.
    pub fn any(&self) -> bool {
        self.count > 0
    }

    /// The line, its colour, and whether it is to be heard.
    pub fn sold(&mut self, name: String, color: u32, gold: u32) -> (String, u32, bool) {
        let more = self.count > 0 && self.since < Self::APART;
        // (Not one coin for each of ten things.)
        let heard = !more || self.since > 0.4;
        if more {
            self.instead_of = Some(std::mem::take(&mut self.line));
        } else {
            (self.count, self.gold) = (0, 0);
        }
        self.count += 1;
        self.gold = self.gold.saturating_add(gold);
        self.since = 0.0;
        self.line = match self.count {
            1 => format!("{name} sold: {gold} gold"),
            n => format!("{n} things sold: {} gold", self.gold),
        };
        let color = if self.count == 1 {
            color
        } else {
            crate::view::hud::GOLD
        };
        (self.line.clone(), color, heard)
    }
}

/// Puts on the thing at `i`; the old one takes its place in the bag.
pub fn put_on(hero: &mut Hero, i: usize) -> bool {
    if i >= hero.save.pack.len() {
        return false;
    }
    let item = hero.save.pack.remove(i);
    let known = describe(&hero.content().loot, &item).is_some();
    if !known {
        // (From another version of the game: it stays where it is.)
        hero.save.pack.insert(i, item);
        return false;
    }
    if let Some(old) = hero.wear(item) {
        hero.save.pack.insert(i, old);
    }
    true
}

/// `false`: nothing is worn there.
pub fn take_off(hero: &mut Hero, slot: Slot) -> bool {
    let c = hero.content().clone();
    let Some(item) = worn(&c, hero, slot) else {
        return false;
    };
    hero.save.worn.retain(|w| *w != item);
    hero.save.pack.push(item);
    hero.dress();
    true
}

/// Things on the ground.
#[derive(Debug, Default)]
pub struct Around<T> {
    pub things: Vec<(V2, Item, T)>,
}

impl<T> Around<T> {
    /// The one that would be taken up now.
    pub fn nearest(&self, at: V2) -> Option<usize> {
        let near = self.things.iter().enumerate();
        let near = near.map(|(i, t)| (i, t.0.dist(at))).filter(|t| t.1 < REACH);
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|t| t.0)
    }

    /// Takes it up. `free`: whether the rules for selling count for it.
    pub fn take(
        &mut self,
        i: usize,
        hero: &mut Hero,
        free: impl Fn(&T) -> bool,
    ) -> Option<(Item, T, Picked)> {
        if i >= self.things.len() {
            return None;
        }
        let (_, item, t) = self.things.remove(i);
        let what = hero.pick(item.clone(), free(&t));
        Some((item, t, what))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::{Save, v2};

    fn item(base: u8, level: u8) -> Item {
        Item {
            base,
            rarity: 0,
            level,
            affixes: Default::default(),
            relic: 0,
        }
    }

    #[test]
    fn things_change_places_and_none_is_lost() {
        let c = Content::game().unwrap();
        let mut h = Hero::new(c.clone(), Save::default(), 1);
        let power = h.stats.power;
        h.save.pack = vec![item(1, 1), item(1, 9), item(20, 1), item(99, 1)];
        assert!(put_on(&mut h, 0) && h.stats.power > power);
        assert!(put_on(&mut h, 0) && h.save.pack[0] == item(1, 1));
        assert!(!put_on(&mut h, 2) && !put_on(&mut h, 7), "unknown, or none");
        assert_eq!(h.save.pack.len() + h.save.worn.len(), 4);
        assert!(take_off(&mut h, Slot::Weapon) && !take_off(&mut h, Slot::Weapon));
        assert_eq!(h.stats.power, power);
        assert_eq!(h.save.pack.len(), 4);
    }

    #[test]
    fn a_heap_goes_at_once_and_what_is_dear_to_one_stays() {
        let c = Content::game().unwrap();
        let mut h = Hero::new(c.clone(), Save::default(), 1);
        let kept = Item {
            rarity: 1,
            ..item(1, 5)
        };
        let relic = Item {
            relic: 1,
            ..item(1, 5)
        };
        let (charm, unknown) = (item(50, 5), item(99, 5));
        let all = [
            item(1, 5),
            kept.clone(),
            relic.clone(),
            charm.clone(),
            unknown.clone(),
            item(20, 7),
            item(1, 5),
        ];
        h.save.pack = all.to_vec();
        assert!(put_on(&mut h, 5));
        assert_eq!(heap(&h, 0, None), [0, 5]);
        assert_eq!(heap(&h, 0, Some(Slot::Gloves)), [0usize; 0]);
        let worth = 2 * h.save.worth(&c, &item(1, 5));
        assert_eq!(sell_all(&mut h, 0, None), (2, worth));
        assert_eq!(h.save.gold, worth);
        let left = [kept.clone(), relic, charm, unknown];
        assert_eq!(h.save.pack, left);
        assert_eq!(h.save.worn, [item(20, 7)]);
        assert_eq!(empty_out(&mut h, 1, None), [kept]);
        assert_eq!(
            (h.save.pack.len(), sell_all(&mut h, 1, Some(Slot::Weapon))),
            (3, (0, 0))
        );
    }

    #[test]
    fn what_is_sold_in_quick_succession_is_one_line() {
        let mut s = Sales::default();
        assert!(!s.any());
        assert_eq!(
            s.sold("Mud Boots".into(), 7, 4),
            ("Mud Boots sold: 4 gold".into(), 7, true)
        );
        s.pass(0.2);
        assert!(s.any());
        let (line, _, heard) = s.sold("Road Coat".into(), 7, 5);
        assert_eq!((line.as_str(), heard), ("2 things sold: 9 gold", false));
        assert_eq!(
            s.instead_of.take().as_deref(),
            Some("Mud Boots sold: 4 gold")
        );
        s.pass(5.0);
        assert_eq!(s.sold("Road Coat".into(), 7, 5).0, "Road Coat sold: 5 gold");
        assert_eq!(s.instead_of, None);
    }

    #[test]
    fn the_bag_has_no_end() {
        let c = Content::game().unwrap();
        let mut h = Hero::new(c, Save::default(), 1);
        let mut a = Around { things: vec![] };
        for i in 0..30 {
            a.things.push((v2(i as f32 * 0.01, 0.0), item(1, i), i));
        }
        assert_eq!(a.nearest(v2(9.0, 0.0)), None);
        while let Some(i) = a.nearest(V2::ZERO) {
            if a.take(i, &mut h, |_| true).is_none() {
                break;
            }
        }
        assert_eq!((h.save.pack.len(), a.things.len()), (30, 0));
    }

    #[test]
    fn a_comparison_names_gains_and_losses() {
        let c = Content::game().unwrap();
        let of = |i: &Item| describe(&c.loot, i).unwrap();
        let (a, b) = (of(&item(20, 5)), of(&item(21, 5)));
        let d = compare(&a, Some(&b));
        assert!(d.iter().any(|x| x.0 == Stat::Health && x.1 > 0.0));
        assert!(d.iter().any(|x| x.0 == Stat::Guard && x.1 < 0.0));
        assert!(compare(&a, Some(&a)).is_empty());
        // What is compared is what is shown: for each stat one line, and the change is the difference of the two lines.
        let mut twice = a.clone();
        twice.stats.extend(a.stats.clone());
        let of = |all: &[(Stat, f32)], s| all.iter().find(|x| x.0 == s).map_or(0.0, |x| x.1);
        for (s, v) in compare(&twice, Some(&b)) {
            assert_eq!(v, of(&sums(&twice), s) - of(&sums(&b), s));
            assert_eq!(sums(&twice).iter().filter(|x| x.0 == s).count().max(1), 1);
        }
        assert_eq!(stat_line(Stat::Guard, 3.0), "+3% guard");
        assert_eq!(change_line(Stat::Guard, -3.0), "3% less guard");
        assert_eq!(change_line(Stat::Health, 12.0), "12 more health");
        assert_eq!(change_line(Stat::Haste, -5.0), "cooldowns 5% longer");
        assert_eq!(stat_line(Stat::Haste, 5.0), "cooldowns 5% shorter");
        // Read them all once: `cargo test one_reads -- --nocapture`.
        let all = [
            Stat::Power,
            Stat::Might,
            Stat::Health,
            Stat::Guard,
            Stat::Speed,
            Stat::Haste,
            Stat::Crit,
            Stat::Bowl,
            Stat::Leech,
            Stat::Vigour,
            Stat::Greed,
            Stat::Throat,
        ];
        for s in all {
            let (plain, more, less) =
                (stat_line(s, 5.0), change_line(s, 5.0), change_line(s, -5.0));
            println!("{plain:36} {more:36} {less}");
            // One word of comparison in each, no two against each other.
            for l in [&more, &less] {
                let words = l.split(' ');
                let much = ["more", "less", "shorter", "longer"];
                assert_eq!(words.filter(|w| much.contains(w)).count(), 1, "{l}");
            }
        }
    }
}
