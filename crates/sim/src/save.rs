//! What is kept of a character, and what can be done with it between fights: learning, forgetting,
//! the smith, the stash. The client saves it; it goes into every world.

use std::collections::BTreeMap;

use knell_protocol::{DealId, Item, Sheet};
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::content::Content;
use crate::geom::Rng;
use crate::growth::{open_nodes, points};
use crate::loot;
use crate::trade::Deal;

/// Raise it with every change that an older game could not read, and add a step to [`migrate`].
pub const SAVE_VERSION: u32 = 4;

/// However it is read (also as a part of something else), one of an older version is brought up to
/// date, and one of a newer version is an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, remote = "Self")]
pub struct Save {
    pub version: u32,
    pub sheet: Sheet,
    pub xp: f32,
    pub gold: u32,
    /// Nodes of the tree, by `id`.
    pub learned: Vec<u8>,
    /// Points of mastery, in the order of [`crate::growth::MASTERIES`].
    pub mastery: [u8; 3],
    /// Seconds this character has been in the world, for the end of the story.
    pub played: f64,
    pub worn: Vec<Item>,
    pub pack: Vec<Item>,
    pub stash: Vec<Item>,
    /// The hardest tier that is open.
    pub tier: u8,
    /// Waypoints one has been at: area and one bit for each.
    pub ways: Vec<(u8, u32)>,
    /// What this character has done of the story: `area/event`, in harder tiers with the tier in
    /// front (`1:area/event`); and what was chosen, from 1 on.
    pub story: BTreeMap<String, u8>,
    /// Groups that are cleared: tier, area, one bit for each.
    pub quiet: Vec<(u8, u8, u32)>,
    /// Where they rested last: area and waypoint.
    pub at: Option<(u8, u8)>,
    /// Names this save among all, once it has one (not 0). For trades (`trade.rs`).
    pub mark: u64,
    /// Trades of which it is not known whether they count: what is given is in here and not in the
    /// pack.
    pub deals: Vec<Deal>,
    /// The last ones that counted, and that did not.
    pub dealt: Vec<DealId>,
    pub undealt: Vec<DealId>,
    /// Those that counted in this player's own world, whoever they were between.
    pub judged: Vec<DealId>,
    /// They have been asked once whether they want it gentler (`Hero::struggles`).
    pub asked: bool,
    /// Gold of theirs that lies in somebody's scales. It comes back, whatever happens.
    pub weighed: u32,
}

/// How a part of the story is called in a tier.
pub fn tier_key(tier: u8, key: &str) -> String {
    if tier == 0 {
        key.into()
    } else {
        format!("{tier}:{key}")
    }
}

/// The parts of one tier, without the tier in front.
pub fn of_tier(all: &BTreeMap<String, u8>, tier: u8) -> BTreeMap<String, u8> {
    let one = all.iter().filter_map(|(k, v)| {
        let (t, k) = k.split_once(':').unwrap_or(("0", k));
        (t.parse() == Ok(tier)).then(|| (k.to_string(), *v))
    });
    one.collect()
}

impl Serialize for Save {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Save::serialize(self, s)
    }
}

impl<'de> Deserialize<'de> for Save {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut v = Value::deserialize(d)?;
        migrate(&mut v).map_err(D::Error::custom)?;
        let mut s = Save::deserialize(v).map_err(D::Error::custom)?;
        s.version = SAVE_VERSION;
        Ok(s)
    }
}

impl Default for Save {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            sheet: Sheet {
                level: 1,
                ..Default::default()
            },
            xp: 0.0,
            gold: 0,
            learned: Vec::new(),
            mastery: [0; 3],
            played: 0.0,
            worn: Vec::new(),
            pack: Vec::new(),
            stash: Vec::new(),
            tier: 0,
            ways: Vec::new(),
            story: BTreeMap::new(),
            quiet: Vec::new(),
            at: None,
            mark: 0,
            deals: Vec::new(),
            dealt: Vec::new(),
            undealt: Vec::new(),
            judged: Vec::new(),
            asked: false,
            weighed: 0,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    /// Leave the file alone.
    #[error("this character was played with a newer version of the game")]
    Newer,
    #[error("the character cannot be read: {0}")]
    Broken(#[from] serde_json::Error),
}

/// Where an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Worn(usize),
    Pack(usize),
    Stash(usize),
}

fn version(v: &Value) -> u64 {
    v.get("version").and_then(Value::as_u64).unwrap_or(1)
}

/// From version to version, on the bare JSON: the types of old versions need not be kept.
fn migrate(v: &mut Value) -> Result<(), SaveError> {
    if !v.is_object() {
        return Err(SaveError::Broken(serde::de::Error::custom(
            "this is no character",
        )));
    }
    let version = version(v);
    if version > u64::from(SAVE_VERSION) {
        return Err(SaveError::Newer);
    }
    if version < 2
        && let Some(o) = v.as_object_mut()
    {
        // 1: had neither a version nor gold, tree, stash and relics. There was no limit to what one
        // carries; what is too much goes to the stash. Those who have come far get a little gold.
        let level = o
            .get("sheet")
            .and_then(|s| s.get("level"))
            .and_then(Value::as_u64);
        o.insert("gold".into(), (level.unwrap_or(1) * 20).into());
        if let Some(Value::Array(pack)) = o.get_mut("pack") {
            let rest = pack.split_off(pack.len().min(24));
            o.insert("stash".into(), rest.into());
        }
        o.insert("version".into(), 2.into());
    }
    // 2: had no story. It begins from the beginning, with everything they have.
    if version < 3
        && let Some(o) = v.as_object_mut()
    {
        o.insert("version".into(), 3.into());
    }
    // 3: knew no trades. (An older game would throw away what is put aside for one.)
    if version < 4
        && let Some(o) = v.as_object_mut()
    {
        moved(o);
        o.insert("version".into(), 4.into());
    }
    Ok(())
}

/// Areas whose old, small versions are gone: their numbers belong to other maps now, much later in
/// the campaign.
const GONE: [u64; 2] = [2, 3];
/// Whoever was there goes on where the second act begins.
const INSTEAD: u64 = 20;

/// What a save of version 3 says about those: nothing there is cleared, and nobody wakes in the
/// middle of a map they have never seen.
fn moved(o: &mut serde_json::Map<String, Value>) {
    let gone = |v: &Value| v.as_u64().is_some_and(|a| GONE.contains(&a));
    if let Some(Value::Array(quiet)) = o.get_mut("quiet") {
        quiet.retain(|q| !gone(&q[1]));
    }
    if let Some(Value::Array(ways)) = o.get_mut("ways") {
        let had = ways.len();
        ways.retain(|w| !gone(&w[0]));
        if ways.len() < had {
            ways.push(serde_json::json!([INSTEAD, 1]));
        }
    }
    if let Some(at) = o.get_mut("at").filter(|a| gone(&a[0])) {
        *at = serde_json::json!([INSTEAD, 0]);
    }
}

impl Save {
    /// Reads a character of this or an older version.
    pub fn read(c: &Content, text: &str) -> Result<Save, SaveError> {
        let v: Value = serde_json::from_str(text)?;
        if version(&v) > u64::from(SAVE_VERSION) {
            return Err(SaveError::Newer);
        }
        let mut s: Save = serde_json::from_value(v)?;
        s.tidy(c);
        Ok(s)
    }

    /// Puts right what does not fit the content. (`Hero::new` does it, too.)
    pub fn tidy(&mut self, c: &Content) {
        let s = self;
        s.sheet.level = s.sheet.level.clamp(1, c.hero.xp.most_level);
        s.played = if s.played.is_finite() {
            s.played.max(0.0)
        } else {
            0.0
        };
        s.xp = if s.xp.is_finite() { s.xp.max(0.0) } else { 0.0 };
        s.tier = s.tier.min(c.growth.tiers.len() as u8 - 1);
        // Nodes that no longer exist, or that one could not have: the points are free again.
        let mut kept = Vec::new();
        loop {
            let next = open_nodes(c, &kept)
                .find(|n| s.learned.contains(&n.id))
                .map(|n| n.id);
            let Some(n) = next else { break };
            kept.push(n);
        }
        kept.truncate(points(s.sheet.level));
        s.learned = kept;
        let most = crate::growth::mastery(s.sheet.level);
        while s.mastery.iter().map(|n| usize::from(*n)).sum::<usize>() > most {
            if let Some(n) = s.mastery.iter_mut().max() {
                *n -= 1;
            }
        }
        s.judge();
        s.unweigh(1.0);
    }

    pub(crate) fn unweigh(&mut self, times: f32) {
        let gold = std::mem::take(&mut self.weighed) as f32 * times;
        self.gold = self.gold.saturating_add(gold.round() as u32);
    }

    pub fn write(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Points that are not spent yet.
    pub fn free_points(&self) -> usize {
        points(self.sheet.level).saturating_sub(self.learned.len())
    }

    /// Points of mastery that are not spent yet.
    pub fn free_mastery(&self) -> usize {
        let spent = self.mastery.iter().map(|n| usize::from(*n)).sum();
        crate::growth::mastery(self.sheet.level).saturating_sub(spent)
    }

    pub fn item(&self, at: Place) -> Option<&Item> {
        match at {
            Place::Worn(i) => self.worn.get(i),
            Place::Pack(i) => self.pack.get(i),
            Place::Stash(i) => self.stash.get(i),
        }
    }

    fn item_mut(&mut self, at: Place) -> Option<&mut Item> {
        match at {
            Place::Worn(i) => self.worn.get_mut(i),
            Place::Pack(i) => self.pack.get_mut(i),
            Place::Stash(i) => self.stash.get_mut(i),
        }
    }

    pub fn remove(&mut self, at: Place) -> Option<Item> {
        let (list, i) = match at {
            Place::Worn(i) => (&mut self.worn, i),
            Place::Pack(i) => (&mut self.pack, i),
            Place::Stash(i) => (&mut self.stash, i),
        };
        (i < list.len()).then(|| list.remove(i))
    }

    /// Into the pack. `Err`: it is full, here it is again.
    pub fn carry(&mut self, c: &Content, item: Item) -> Result<(), Item> {
        if self.room(c) == 0 {
            return Err(item);
        }
        self.pack.push(item);
        Ok(())
    }

    /// Between pack and stash. `false`: no room, or no such thing.
    pub fn stow(&mut self, c: &Content, at: Place) -> bool {
        let p = &c.growth.prices;
        let room = match at {
            Place::Pack(_) => self.stash.len() < p.stash,
            Place::Stash(_) => self.room(c) > 0,
            Place::Worn(_) => false,
        };
        let Some(item) = room.then(|| self.remove(at)).flatten() else {
            return false;
        };
        match at {
            Place::Pack(_) => self.stash.push(item),
            _ => self.pack.push(item),
        }
        true
    }

    fn by_rarity(prices: &[f32; 5], item: &Item) -> u32 {
        let p = prices[usize::from(item.rarity).min(4)] * f32::from(item.level.max(1));
        p.round() as u32
    }

    pub fn worth(&self, c: &Content, item: &Item) -> u32 {
        Self::by_rarity(&c.growth.prices.sale, item)
    }

    /// Sells it for this much.
    pub fn sell(&mut self, c: &Content, at: Place) -> Option<u32> {
        let item = self.remove(at)?;
        let gold = self.worth(c, &item);
        self.gold = self.gold.saturating_add(gold);
        Some(gold)
    }

    /// What the smith wants for another affix. `None`: there is nothing to replace.
    pub fn reroll_price(&self, c: &Content, at: Place) -> Option<u32> {
        let item = self.item(at).filter(|i| !i.affixes.is_empty())?;
        Some(Self::by_rarity(&c.growth.prices.reroll, item))
    }

    /// The smith puts another affix in place of number `i`. `false`: not enough gold, or no such
    /// affix. (Through `Hero::reroll`, if it is worn.)
    pub fn reroll(&mut self, c: &Content, at: Place, i: usize, rng: &mut Rng) -> bool {
        let Some(price) = self.reroll_price(c, at).filter(|p| *p <= self.gold) else {
            return false;
        };
        let done = self
            .item_mut(at)
            .is_some_and(|item| loot::reroll(&c.loot, item, i, rng));
        if done {
            self.gold -= price;
        }
        done
    }

    pub fn respec_price(&self, c: &Content) -> u32 {
        let spent =
            self.learned.len() + self.mastery.iter().map(|n| usize::from(*n)).sum::<usize>();
        (c.growth.prices.respec * spent as f32) as u32
    }

    /// Remembers which groups are cleared.
    pub fn is_quiet(&mut self, tier: u8, area: u8, cleared: u32) {
        match self.quiet.iter_mut().find(|q| (q.0, q.1) == (tier, area)) {
            Some(q) => q.2 = cleared,
            None if cleared != 0 => self.quiet.push((tier, area, cleared)),
            None => {}
        }
    }

    /// Remembers waypoints.
    pub fn been_at(&mut self, area: u8, ways: u32) {
        if ways == 0 {
            return;
        }
        match self.ways.iter_mut().find(|w| w.0 == area) {
            Some(w) => w.1 |= ways,
            None => self.ways.push((area, ways)),
        }
    }
}
