//! How a character grows: the skill tree, relics, prices, and the tiers of the world.
//!
//! What a node or relic does is data: it changes numbers of the hero's kit ([`Effect::Kit`]), or it
//! is a rule of the form "when this happens, do that" ([`Rule`]), which `hero.rs` plays out.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::content::{AttackDef, Content, Slot, Stat, Strike};
use crate::geom::V2;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrowthDef {
    pub acts: Vec<ActDef>,
    pub tree: Vec<NodeDef>,
    pub tiers: Vec<TierDef>,
    pub prices: Prices,
}

/// A part of the campaign.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActDef {
    pub act: u8,
    pub name: String,
    /// In this release: its areas can be entered, and everything in it has to have a figure and
    /// sounds. The ways into others are shut.
    pub released: bool,
    /// All of its maps are in the game, not only one of them. With the first act that is so, the
    /// experience of the long campaign begins to count ([`crate::content::LongXp`]).
    pub whole: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Branch {
    Blade,
    Bowl,
    Rose,
}

/// One point each.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeDef {
    /// Kept in saves: never changed and never used again.
    pub id: u8,
    pub key: String,
    pub name: String,
    pub text: String,
    pub branch: Branch,
    /// Column and row in the picture.
    pub at: [u8; 2],
    /// One of these has to be learned before. Empty: a beginning.
    #[serde(default)]
    pub after: Vec<u8>,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelicDef {
    pub id: u8,
    pub key: String,
    pub name: String,
    pub text: String,
    pub slot: Slot,
    #[serde(default)]
    pub from_level: u8,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    Stat { stat: Stat, value: f32 },
    Kit(Change),
    When(Rule),
}

/// Changes attacks of the kit, each by its `key`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub of: Vec<String>,
    /// What these are multiplied with.
    #[serde(default = "one")]
    pub damage: f32,
    #[serde(default = "one")]
    pub cooldown: f32,
    /// Of wind-up and recovery.
    #[serde(default = "one")]
    pub time: f32,
    /// Of reach, radius, width; and of the ground it leaves.
    #[serde(default = "one")]
    pub size: f32,
    #[serde(default = "one")]
    pub stagger: f32,
    /// Shots more, over so many degrees more.
    #[serde(default)]
    pub shots: u8,
    #[serde(default)]
    pub degrees: f32,
    /// Times it can be used before it has to recover.
    #[serde(default)]
    pub charges: u8,
    /// Seconds longer the ground burns.
    #[serde(default)]
    pub lasts: f32,
    /// What the wounds of that ground are multiplied with.
    #[serde(default = "one")]
    pub burns: f32,
    /// What goes on while one walks: at least at this part of one's speed.
    #[serde(default)]
    pub walk: f32,
    /// Two of what stands there can stand at once, and whoever is between them is wounded for so much, again and again.
    #[serde(default)]
    pub links: f32,
    /// A ribbon bursts when its button is pressed again, and this part of the time it had left comes off its wait.
    #[serde(default)]
    pub unties: f32,
}

fn one() -> f32 {
    1.0
}

/// When this happens, that is done.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub on: On,
    /// Keys of the attacks it is about; `ground` is burning ground, `pour` the bowl. Empty: all of
    /// the kit.
    #[serde(default)]
    pub of: Vec<String>,
    #[serde(default = "one")]
    pub chance: f32,
    /// Not more often than every so many seconds.
    #[serde(default)]
    pub every: f32,
    /// Only every so-manieth time.
    #[serde(default)]
    pub nth: u32,
    /// Only below this part of health.
    #[serde(default = "one")]
    pub below: f32,
    /// Of `catches`: only if the lid had not been up for longer than so many seconds.
    #[serde(default)]
    pub early: f32,
    /// Only when so many different ones of `of` have come one after the other, none twice. Then it begins anew.
    #[serde(default)]
    pub turns: u8,
    #[serde(rename = "do")]
    pub does: Vec<Do>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum On {
    /// The button of a skill is pressed, and it can be used.
    Begins,
    /// A blow falls, whether it hits or not. At the place where it falls.
    Falls,
    /// It hits somebody. At that place, once for each of them.
    Lands,
    Crits,
    /// Somebody has died by us. At that place.
    Kills,
    /// A dodge begins, or saves us.
    Dodges,
    Evades,
    Pours,
    Hurt,
    /// A lid has caught something.
    Catches,
}

/// What a rule does, at the place where its cause was. Damage is a part of the weapon's power. None
/// of it is the cause of another rule, but for kills.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Do {
    /// Hits everybody around, `after` seconds.
    Blast {
        radius: f32,
        damage: f32,
        #[serde(default)]
        stagger: f32,
        #[serde(default)]
        after: f32,
        /// Metres outwards; negative: together.
        #[serde(default)]
        push: f32,
    },
    /// Nails, spread evenly (360: all around).
    Shots {
        count: u8,
        degrees: f32,
        damage: f32,
        reach: f32,
    },
    /// Hallowed ground.
    Grow {
        radius: f32,
        secs: f32,
        damage: f32,
    },
    /// All hallowed ground within `reach` bursts, and is gone.
    Bloom {
        reach: f32,
        radius: f32,
        damage: f32,
    },
    /// The one that was hit loses this over so many seconds.
    Bleed {
        secs: f32,
        damage: f32,
    },
    /// A small splash out of the bowl.
    Splash {
        radius: f32,
        damage: f32,
        crack: f32,
        #[serde(default)]
        after: f32,
    },
    /// A part of our health.
    Heal {
        part: f32,
    },
    Charge {
        bowl: f32,
    },
    /// Cooldowns are so many seconds shorter. `of` empty: all.
    Cool {
        secs: f32,
        #[serde(default)]
        of: Vec<String>,
    },
    /// For so many seconds stronger, faster, better guarded (parts).
    Boost {
        secs: f32,
        #[serde(default)]
        power: f32,
        #[serde(default)]
        speed: f32,
        #[serde(default)]
        guard: f32,
    },
    /// Sets fire to what can burn there.
    Spark {},
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prices {
    /// Gold for one enemy at level 1 per point of its experience.
    pub gold_per_xp: f32,
    /// The smith: another affix in place of one, by rarity, times the item's level.
    pub reroll: [f32; 5],
    /// To forget everything one has learned, for each point.
    pub respec: f32,
    /// What one gets for an item, by rarity, times its level.
    pub sale: [f32; 5],
}

/// How hard the whole world is. The first one is the beginning.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TierDef {
    pub key: String,
    pub name: String,
    /// Added to the level of every area.
    pub levels: u8,
    /// What these are multiplied with, beyond what the level does.
    pub hp: f32,
    pub damage: f32,
    pub xp: f32,
    /// Weight of everything better than `kept`, and chance of relics.
    pub luck: f32,
    /// Share of ordinary enemies that are elite.
    pub elites: f32,
}

impl Change {
    fn apply(&self, a: &mut AttackDef) {
        a.damage *= self.damage;
        a.cooldown *= self.cooldown;
        a.windup *= self.time;
        a.recover *= self.time;
        a.stagger *= self.stagger;
        a.own.change(self);
        let k = self.size;
        match &mut a.strike {
            Strike::Arc { reach, .. } => *reach *= k,
            Strike::Dash { width, .. } => *width *= k,
            Strike::Lane { length, width } => (*length, *width) = (*length * k, *width * k),
            Strike::Blast { radius, .. } | Strike::Ring { radius, .. } => *radius *= k,
            Strike::Wave { radius, .. } | Strike::Aura { radius, .. } => *radius *= k,
            Strike::Shots {
                count,
                degrees,
                size,
                ..
            } => {
                *count = count.saturating_add(self.shots).min(24);
                *degrees += self.degrees;
                *size *= k;
            }
            Strike::Sweep { reach, .. } => *reach *= k,
            Strike::Call { .. }
            | Strike::Order { .. }
            | Strike::Water { .. }
            | Strike::Roots {}
            | Strike::Alarm { .. }
            | Strike::Drive { .. }
            | Strike::Turn {}
            | Strike::Sluice {}
            | Strike::Beat {} => {}
        }
        if let Some(l) = &mut a.leaves {
            l.damage *= self.burns;
            l.radius *= k;
            l.secs += self.lasts;
        }
        a.charges = a.charges.saturating_add(self.charges);
    }

    pub(crate) fn apply_all<'a>(&self, kit: impl Iterator<Item = &'a mut AttackDef>) {
        for a in kit.filter(|a| self.of.contains(&a.key)) {
            self.apply(a);
        }
    }
}

/// Which nodes can be learned next with these.
pub fn open_nodes<'a>(c: &'a Content, learned: &'a [u8]) -> impl Iterator<Item = &'a NodeDef> {
    let next = |n: &&NodeDef| {
        !learned.contains(&n.id)
            && (n.after.is_empty() || n.after.iter().any(|a| learned.contains(a)))
    };
    c.growth.tree.iter().filter(next)
}

/// The skills these effects are about, by id. (Not those that are about everything.)
fn about(c: &Content, effects: &[Effect]) -> Vec<u8> {
    let of = |e: &Effect| match e {
        Effect::Kit(k) => k.of.clone(),
        Effect::When(r) => r.of.clone(),
        Effect::Stat { .. } => Vec::new(),
    };
    let names: Vec<String> = effects.iter().flat_map(of).collect();
    let skill = |n: &String| c.hero.pool.iter().find(|s| s.key() == n);
    // (Something else of it always works.)
    let all: Option<Vec<u8>> = names.iter().map(|n| Some(skill(n)?.id)).collect();
    let mut all = all.unwrap_or_default();
    all.sort_unstable();
    all.dedup();
    all
}

/// Why something does nothing just now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idle {
    /// This skill is in no slot.
    Skill(u8),
    /// One skill brings back another, and there is none of the one kind or of the other.
    Partner,
}

/// Whether what these effects are about is in no slot.
pub fn idle(c: &Content, save: &crate::save::Save, effects: &[Effect]) -> Option<Idle> {
    let there = |of: &[String]| {
        let all = c
            .hero
            .pool
            .iter()
            .filter(|s| of.iter().any(|o| o == s.key()));
        all.into_iter().any(|s| save.skills.slots.contains(&s.id))
    };
    let about = about(c, effects);
    if let Some(first) = about.first()
        && !about.iter().any(|s| save.skills.slots.contains(s))
    {
        return Some(Idle::Skill(*first));
    }
    let works = |e: &Effect| match e {
        Effect::When(r) if !r.of.is_empty() => r.does.iter().any(|d| match d {
            Do::Cool { of, .. } if !of.is_empty() => there(&r.of) && there(of),
            _ => true,
        }),
        _ => true,
    };
    (!effects.is_empty() && !effects.iter().any(works)).then_some(Idle::Partner)
}

/// How many points a level gives in all.
pub fn points(level: u8) -> usize {
    usize::from(level.saturating_sub(1))
}

impl Content {
    /// Places in the dark that a rule or change names must exist.
    pub(crate) fn check_growth(&self) -> Result<(), String> {
        let ensure = |ok: bool, what: String| if ok { Ok(()) } else { Err(what) };
        let h = &self.hero;
        let mut names: BTreeSet<&str> = h
            .chain
            .iter()
            .map(|a| a.key.as_str())
            .chain(h.pool.iter().map(|s| s.key()))
            .collect();
        let effects = |k: &str, all: &[Effect], names: &BTreeSet<&str>| {
            for e in all {
                let of = match e {
                    Effect::Stat { .. } => continue,
                    Effect::Kit(c) => &c.of,
                    Effect::When(r) => &r.of,
                };
                ensure(
                    of.iter().all(|n| names.contains(n.as_str())),
                    format!("{k}: of what?"),
                )?;
            }
            Ok::<(), String>(())
        };
        names.extend(["ground", "pour"]);
        let g = &self.growth;
        let ids: BTreeSet<u8> = g.tree.iter().map(|n| n.id).collect();
        ensure(
            ids.len() == g.tree.len(),
            "tree: an id is used twice".into(),
        )?;
        for n in &g.tree {
            ensure(
                n.after.iter().all(|a| ids.contains(a)),
                format!("{}: after what?", n.key),
            )?;
            ensure(!n.effects.is_empty(), format!("{}: does nothing", n.key))?;
            effects(&n.key, &n.effects, &names)?;
        }
        // (No node that can't be reached.)
        let mut learned: Vec<u8> = Vec::new();
        loop {
            let next = open_nodes(self, &learned).next().map(|n| n.id);
            let Some(n) = next else { break };
            learned.push(n);
        }
        ensure(
            learned.len() == g.tree.len(),
            "tree: some nodes are out of reach".into(),
        )?;
        let ids: BTreeSet<u8> = self.loot.relics.iter().map(|n| n.id).collect();
        ensure(
            ids.len() == self.loot.relics.len() && !ids.contains(&0),
            "relics: ids".into(),
        )?;
        for b in &self.loot.bases {
            effects(&b.key, &b.effects, &names)?;
            let said = b.text.is_some() == !b.effects.is_empty();
            ensure(
                said,
                format!("{}: does and says something, or neither", b.key),
            )?;
        }
        for s in &h.pool {
            for w in &s.ways {
                effects(&w.key, &w.effects, &names)?;
            }
        }
        for r in &self.loot.relics {
            effects(&r.key, &r.effects, &names)?;
            let base = self.loot.bases.iter().any(|b| b.slot == r.slot);
            ensure(base, format!("{}: no such thing to wear", r.key))?;
        }
        ensure(
            !g.tiers.is_empty() && self.areas.iter().all(|a| a.stubble.fits()),
            "tiers".into(),
        )
    }
}

/// All that tree, relics and charms do.
fn effects<'a>(
    c: &'a Content,
    save: &'a crate::save::Save,
) -> impl Iterator<Item = &'a Effect> + 'a {
    let nodes = c.growth.tree.iter();
    let nodes = nodes.filter(|n| save.learned.contains(&n.id));
    let worn = save.worn.iter().filter(|i| i.relic != 0);
    let relics = worn.filter_map(|i| c.loot.relics.iter().find(|r| r.id == i.relic));
    let charms = save.worn.iter();
    let charms = charms.filter_map(|i| c.loot.bases.iter().find(|b| b.id == i.base));
    nodes
        .flat_map(|n| &n.effects)
        .chain(relics.flat_map(|r| &r.effects))
        .chain(charms.flat_map(|b| &b.effects))
}

/// A skill with this variant, as tree and things make it for them, whether it is in a slot or not.
pub fn forged(c: &Content, save: &crate::save::Save, id: u8, way: u8) -> Option<AttackDef> {
    let mut a = c.hero.skill(id)?.with(way).clone();
    for e in effects(c, save) {
        if let Effect::Kit(change) = e {
            change.apply_all(std::iter::once(&mut a));
        }
    }
    Some(a)
}

/// What a level, clothes and what was learned make of the kit.
pub fn build(
    c: &Content,
    save: &crate::save::Save,
) -> (crate::content::HeroDef, Vec<Rule>, Vec<(Stat, f32)>) {
    let mut kit = c.hero.clone();
    let (mut rules, mut stats) = (Vec::new(), Vec::new());
    kit.skills = Vec::new();
    for id in save.skills.slots {
        let way = save.way_of(c, id);
        let def = forged(c, save, id, way);
        kit.skills.push(def.unwrap_or_else(AttackDef::none));
        let of = c.hero.skill(id).zip(usize::from(way).checked_sub(1));
        let of = of.and_then(|(s, w)| s.ways.get(w));
        for e in of.iter().flat_map(|w| &w.effects) {
            if let Effect::When(r) = e {
                rules.push(r.clone());
            }
        }
    }
    for e in effects(c, save) {
        match e {
            Effect::Stat { stat, value } => stats.push((*stat, *value)),
            Effect::When(r) => rules.push(r.clone()),
            Effect::Kit(change) => {
                change.apply_all(kit.chain.iter_mut());
                if change.of.iter().any(|o| o == "pour") {
                    let t = &mut kit.pour;
                    t.radius = (t.radius * change.size).min(14.0);
                    t.damage *= change.damage;
                    t.crack *= change.stagger;
                }
            }
        }
    }
    (kit, rules, stats)
}

/// Whether wind from direction `dir` does not reach `p`, because something solid is close by.
pub fn sheltered(
    ground: &crate::ground::Ground,
    p: V2,
    dir: V2,
    open: impl Into<crate::breaks::Open>,
) -> bool {
    !ground.sees(p, p - dir * 2.6, open)
}
