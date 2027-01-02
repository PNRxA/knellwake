//! The skills a warden can choose from: more than there are slots, each with variants that change how it works.
//!
//! What a skill is stands in `hero.json` (`skills`): one blow in the format of all attacks, what only skills can do besides it
//! ([`Own`]), and three variants, each of which says what is different about the blow. Which ones somebody knows follows from
//! their level; which are in the slots is in the save ([`Skills`]). What they do in a fight is in `crafts.rs`.

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::content::{AttackDef, Content, HeroDef, Strike, Where};
use crate::growth::Effect;
use crate::hero::{Hero, Out};
use crate::mirror::Mirror;
use crate::save::Save;

/// Slots, and variants of a skill (the plain one not counted).
pub const SLOTS: usize = 4;
pub const WAYS: usize = 3;
/// `Out::Struck` and the like of somebody who holds the button for a moment only.
pub(crate) const TAP: f32 = 0.2;

#[derive(Debug, Clone)]
pub struct SkillDef {
    /// Kept in saves and sent to friends: never changed and never used again. From 1 on.
    pub id: u8,
    /// Everybody of this level knows it.
    pub level: u8,
    pub text: String,
    pub blow: AttackDef,
    pub ways: Vec<Variant>,
}

/// A variant of a skill.
#[derive(Debug, Clone)]
pub struct Variant {
    pub key: String,
    pub name: String,
    pub text: String,
    pub level: u8,
    /// The whole blow, as it is with this variant.
    pub blow: AttackDef,
    /// Rules that go with it while it is in a slot.
    pub effects: Vec<Effect>,
}

impl<'de> Deserialize<'de> for SkillDef {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Bare {
            id: u8,
            level: u8,
            text: String,
            blow: Value,
            ways: Vec<BareWay>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct BareWay {
            key: String,
            name: String,
            text: String,
            level: u8,
            /// Only what is different.
            blow: serde_json::Map<String, Value>,
            #[serde(default)]
            effects: Vec<Effect>,
        }
        let b = Bare::deserialize(d)?;
        let read = |v: Value| serde_json::from_value::<AttackDef>(v).map_err(D::Error::custom);
        let way = |w: BareWay| {
            let mut blow = b.blow.clone();
            if let Some(o) = blow.as_object_mut() {
                o.extend(w.blow);
            }
            Ok(Variant {
                key: w.key,
                name: w.name,
                text: w.text,
                level: w.level,
                blow: read(blow)?,
                effects: w.effects,
            })
        };
        let ways = b.ways.into_iter().map(way).collect::<Result<_, _>>()?;
        Ok(Self {
            id: b.id,
            level: b.level,
            text: b.text,
            blow: read(b.blow.clone())?,
            ways,
        })
    }
}

impl SkillDef {
    /// The blow with this variant, 0: the plain one.
    pub fn with(&self, way: u8) -> &AttackDef {
        let w = usize::from(way).checked_sub(1);
        w.and_then(|w| self.ways.get(w))
            .map_or(&self.blow, |w| &w.blow)
    }

    pub fn key(&self) -> &str {
        &self.blow.key
    }

    pub fn name(&self) -> &str {
        &self.blow.name
    }
}

/// What a skill does besides its blow. (Damage is always a part of the weapon's power.)
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Own {
    /// It goes on while it is `active`: it falls anew each so many seconds, from where one is by then. One may walk
    /// meanwhile, at this part of one's speed.
    pub again: f32,
    pub walk: f32,
    /// But no longer than the button is held.
    pub held: bool,
    /// It only falls when the button is let go, or `active` is over: so many times as hard, from a tap to all of the time.
    pub gathers: Option<[f32; 2]>,
    /// How much one of its hits counts for the belt: bowl, flask and what heals. A blow is 1.
    pub counts: f32,
    /// While it goes on it leaves its ground ahead: each so many seconds, so many metres away.
    pub trail: Option<[f32; 2]>,
    /// Shots: they stop in the first they hit, or turn round at the end and come back.
    pub stops: bool,
    pub returns: bool,
    /// Its ground goes along with us.
    pub follows: bool,
    /// So many places in a row, from us towards the target.
    pub row: u8,
    /// It comes down so many seconds later than the hand.
    pub later: f32,
    /// A dash: nothing hits meanwhile; it goes away from the target; what comes down where it begins, and where it ends.
    pub safe: bool,
    pub back: bool,
    pub starts: Option<Burst>,
    pub ends: Option<Burst>,
    /// It draws us to the last one it touches.
    pub hauls: bool,
    pub stands: Option<Stands>,
    pub guards: Option<Guards>,
    pub ribbon: Option<RibbonDef>,
}

impl Default for Own {
    fn default() -> Self {
        Self {
            again: 0.0,
            walk: 0.0,
            held: false,
            gathers: None,
            counts: 1.0,
            trail: None,
            stops: false,
            returns: false,
            follows: false,
            row: 1,
            later: 0.0,
            safe: false,
            back: false,
            starts: None,
            ends: None,
            hauls: false,
            stands: None,
            guards: None,
            ribbon: None,
        }
    }
}

/// Everybody around is hit, once.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Burst {
    pub radius: f32,
    pub damage: f32,
    #[serde(default)]
    pub stagger: f32,
    #[serde(default)]
    pub push: f32,
    /// So far ahead of us.
    #[serde(default)]
    pub ahead: f32,
}

/// Something that stands there and acts by itself. It leaves those alone who are asleep.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stands {
    pub secs: f32,
    /// Its flame leaps to the nearest one within `reach`, each `every` seconds. 0: it has none.
    #[serde(default)]
    pub every: f32,
    #[serde(default)]
    pub reach: f32,
    #[serde(default)]
    pub damage: f32,
    #[serde(default)]
    pub stagger: f32,
    /// So many of them, so far from the middle.
    #[serde(default = "single")]
    pub many: u8,
    #[serde(default)]
    pub apart: f32,
    /// Whoever set it gets this part of their health each second, within so many metres.
    #[serde(default)]
    pub heals: f32,
    #[serde(default)]
    pub near: f32,
    /// It waits until somebody comes as near as this, or its time is over, and bursts.
    #[serde(default)]
    pub waits: f32,
    pub bursts: Option<Burst>,
    /// Two of them can stand at once, and whoever is between them is wounded for so much (see `crafts::LINK`).
    #[serde(default)]
    pub links: f32,
}

fn single() -> u8 {
    1
}

/// While it is `active` no blow and no shot gets through from any side. (Fire on the ground and the like do.)
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guards {
    /// What the first thing that is caught is answered with; and so many nails to all sides.
    pub answers: Option<Burst>,
    #[serde(default)]
    pub nails: u8,
    #[serde(default)]
    pub nail_damage: f32,
    /// Without an answer it stays up, and each blow that is caught gives back this part of one's health.
    #[serde(default)]
    pub heals: f32,
    /// And lends so much power (a part of it) for so many seconds.
    #[serde(default)]
    pub lends: [f32; 2],
    /// If nothing was caught one waits only this part of the time.
    #[serde(default = "whole")]
    pub idle: f32,
}

fn whole() -> f32 {
    1.0
}

/// Tied to one enemy. It keeps a part of what we do to them, and bursts with it when they die or the time is over.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RibbonDef {
    pub secs: f32,
    pub keeps: f32,
    /// What is in it at least and at most.
    pub least: f32,
    pub most: f32,
    pub radius: f32,
    #[serde(default)]
    pub stagger: f32,
    /// If they die in time it does not burst: it goes on to the next within so many metres, for as long again.
    #[serde(default)]
    pub passes: f32,
    /// It ties so many others within so many metres to them, who get this part of all we do to the first.
    pub ties: Option<Ties>,
    /// Each so many seconds they stumble.
    pub trips: Option<Trips>,
    /// Above 0: it bursts when the button is pressed again, and this part of the time it had left comes off its wait.
    #[serde(default)]
    pub unties: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ties {
    pub many: u8,
    pub within: f32,
    pub part: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trips {
    pub every: f32,
    pub damage: f32,
    pub stagger: f32,
}

impl Own {
    /// What tree and relics change about it, besides the blow.
    pub(crate) fn change(&mut self, by: &crate::growth::Change) {
        let (damage, size) = (by.damage, by.size);
        let bursts = [
            self.starts.as_mut(),
            self.ends.as_mut(),
            self.guards.as_mut().and_then(|g| g.answers.as_mut()),
            self.stands.as_mut().and_then(|s| s.bursts.as_mut()),
        ];
        for b in bursts.into_iter().flatten() {
            b.damage *= damage;
            b.radius *= size;
            b.stagger *= by.stagger;
        }
        if let Some(g) = &mut self.guards {
            g.nail_damage *= damage;
            g.heals *= damage;
            g.lends[0] *= damage;
        }
        if let Some(s) = &mut self.stands {
            s.damage *= damage;
            s.reach *= size;
            s.stagger *= by.stagger;
            s.secs += by.lasts;
            s.links += by.links;
        }
        if let Some(r) = &mut self.ribbon {
            for part in [&mut r.keeps, &mut r.least, &mut r.most] {
                *part *= damage;
            }
            if let Some(t) = &mut r.ties {
                t.part *= damage;
            }
            if let Some(t) = &mut r.trips {
                t.damage *= damage;
            }
            r.radius *= size;
            r.stagger *= by.stagger;
            r.secs += by.lasts;
            r.unties = r.unties.max(by.unties);
        }
        if self.walk > 0.0 {
            self.walk = self.walk.max(by.walk);
        }
    }
}

impl AttackDef {
    /// It has no button to press: the slot is empty.
    pub(crate) fn none() -> Self {
        serde_json::from_value(serde_json::json!({
            "key": "", "strike": { "turn": {} }, "windup": 0.0, "recover": 0.0
        }))
        .expect("tested")
    }

    /// Whether one points at a place on the ground with it.
    pub fn is_placed(&self) -> bool {
        matches!(
            self.strike,
            Strike::Blast {
                at: Where::Target,
                ..
            }
        )
    }

    /// How far it reaches, for the picture and for who plays by rules.
    pub fn reach(&self) -> f32 {
        match self.strike {
            Strike::Arc { reach, .. } | Strike::Shots { reach, .. } => reach,
            Strike::Dash { length, .. } | Strike::Lane { length, .. } => length,
            Strike::Ring { radius, .. } => radius,
            Strike::Blast { radius, .. } => self.range[1] + radius,
            _ => 0.0,
        }
    }

    /// The radius of what it does on the ground.
    pub fn wide(&self) -> f32 {
        match self.strike {
            Strike::Ring { radius, .. } | Strike::Blast { radius, .. } => radius,
            Strike::Arc { reach, .. } => reach,
            Strike::Lane { width, .. } | Strike::Dash { width, .. } => width / 2.0,
            Strike::Shots { size, .. } => size,
            _ => 0.0,
        }
    }
}

impl HeroDef {
    pub fn skill(&self, id: u8) -> Option<&SkillDef> {
        self.pool.iter().find(|s| s.id == id)
    }
}

/// What a save says about them. Everything else follows from the level.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skills {
    /// `id` of the skill in each slot, 0: none.
    pub slots: [u8; SLOTS],
    /// The variants that are chosen, also of skills in no slot: skill, and 1 to 3.
    pub ways: Vec<(u8, u8)>,
    /// Skills they know whatever their level: those everybody had before there were more.
    pub had: Vec<u8>,
    /// What they have looked at in the window: skill, and variant or 0.
    pub seen: Vec<(u8, u8)>,
}

/// Why nothing is changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Enemies are near, or a boss is awake.
    Fighting,
    /// They do not know it yet.
    Unknown,
}

impl Save {
    /// Whether they know this skill, or this variant of it.
    pub fn knows(&self, c: &Content, id: u8, way: u8) -> bool {
        let level = self.sheet.level;
        let Some(s) = c.hero.skill(id) else {
            return false;
        };
        let skill = level >= s.level || self.skills.had.contains(&id);
        let w = usize::from(way).checked_sub(1);
        skill && w.is_none_or(|w| s.ways.get(w).is_some_and(|w| level >= w.level))
    }

    /// The variant that is chosen for it, 0: the plain one.
    pub fn way_of(&self, c: &Content, id: u8) -> u8 {
        let chosen = self.skills.ways.iter().find(|w| w.0 == id).map(|w| w.1);
        chosen.filter(|w| self.knows(c, id, *w)).unwrap_or(0)
    }

    /// Everything they know, in the order in which it is learned: skill, and variant or 0.
    pub fn known<'a>(&'a self, c: &'a Content) -> impl Iterator<Item = (u8, u8)> + 'a {
        let all = |s: &SkillDef| {
            (0..=s.ways.len() as u8)
                .map(|w| (s.id, w))
                .collect::<Vec<_>>()
        };
        let all = c.hero.pool.iter().flat_map(all);
        all.filter(|(s, w)| self.knows(c, *s, *w))
    }

    /// What they know and have not looked at yet.
    pub fn unseen<'a>(&'a self, c: &'a Content) -> impl Iterator<Item = (u8, u8)> + 'a {
        self.known(c).filter(|k| !self.skills.seen.contains(k))
    }

    /// No skill they do not know, none twice; and a slot that is empty takes the first one that is free.
    pub(crate) fn fill_slots(&mut self, c: &Content) {
        for i in 0..SLOTS {
            let s = self.skills.slots[i];
            let twice = self.skills.slots[..i].contains(&s);
            if s != 0 && (twice || !self.knows(c, s, 0)) {
                self.skills.slots[i] = 0;
            }
        }
        let mut free: Vec<(u8, u8)> = c.hero.pool.iter().map(|s| (s.level, s.id)).collect();
        free.sort_unstable();
        free.retain(|s| self.knows(c, s.1, 0) && !self.skills.slots.contains(&s.1));
        let mut free = free.into_iter();
        for slot in &mut self.skills.slots {
            if *slot == 0 {
                *slot = free.next().map_or(0, |s| s.1);
            }
        }
    }

    /// Sorts out what is written there twice or does not exist.
    pub(crate) fn tidy_skills(&mut self, c: &Content) {
        let there = |s: &(u8, u8)| {
            let ways = c.hero.skill(s.0).map(|d| d.ways.len());
            ways.is_some_and(|n| usize::from(s.1) <= n)
        };
        let s = &mut self.skills;
        // (What everybody begins with is not news.)
        let first = c.hero.pool.iter().filter(|d| d.level == 1);
        s.seen.extend(first.map(|d| (d.id, 0)));
        for all in [&mut s.ways, &mut s.seen] {
            all.retain(there);
            all.sort_unstable();
            all.dedup();
        }
        s.ways.retain(|w| w.1 > 0);
        s.ways.dedup_by_key(|w| w.0);
        self.fill_slots(c);
    }
}

impl Hero {
    /// `id` of the skill in this slot, and which variant.
    pub fn skill_in(&self, slot: usize) -> Option<(u8, u8)> {
        let id = self.save.skills.slots.get(slot).copied()?;
        (id != 0).then(|| (id, self.save.way_of(&self.content, id)))
    }

    /// Which slot this skill is in, by its key.
    pub fn slot_of(&self, key: &str) -> Option<usize> {
        self.kit.skills.iter().position(|s| s.key == key)
    }

    /// Whether skills can be changed now: nobody is after us, and no boss is awake in the area.
    pub fn may_change(&self, m: &Mirror) -> bool {
        self.at_ease(m) && m.area.boss.is_none()
    }

    fn may(&self, m: &Mirror, id: u8, way: u8) -> Result<(), Refused> {
        if !self.save.knows(&self.content, id, way) {
            Err(Refused::Unknown)
        } else if !self.may_change(m) {
            Err(Refused::Fighting)
        } else {
            Ok(())
        }
    }

    /// Puts this skill into this slot. If it is in another one, the two change places, and both go on recovering as they
    /// did. What comes in anew has to recover first, as if it had just been used: nobody has a blow more by changing.
    pub fn put_skill(&mut self, m: &Mirror, slot: usize, id: u8) -> Result<(), Refused> {
        self.may(m, id, 0)?;
        let slots = &mut self.save.skills.slots;
        if slot >= SLOTS || slots[slot] == id {
            return Ok(());
        }
        if let Some(from) = slots.iter().position(|s| *s == id) {
            slots.swap(slot, from);
            self.cooldowns.swap(slot, from);
            self.stock.swap(slot, from);
            self.lets_go_of_all();
            self.dress();
        } else {
            slots[slot] = id;
            self.lets_go_of_all();
            self.dress();
            self.has_to_wait(slot);
        }
        Ok(())
    }

    /// Chooses a variant, 0: the plain one. If the skill is in a slot it has to recover first.
    pub fn choose_way(&mut self, m: &Mirror, id: u8, way: u8) -> Result<(), Refused> {
        self.may(m, id, way)?;
        if self.save.way_of(&self.content, id) == way {
            return Ok(());
        }
        self.save.skills.ways.retain(|w| w.0 != id);
        if way > 0 {
            self.save.skills.ways.push((id, way));
        }
        self.lets_go_of_all();
        self.dress();
        if let Some(slot) = self.save.skills.slots.iter().position(|s| *s == id) {
            self.has_to_wait(slot);
        }
        Ok(())
    }

    fn has_to_wait(&mut self, slot: usize) {
        self.stock[slot] = 0;
        self.cooldowns[slot] = self.wait(slot);
    }

    /// They have looked at it.
    pub fn looked_at(&mut self, id: u8, way: u8) {
        if self.save.knows(&self.content, id, way) && !self.save.skills.seen.contains(&(id, way)) {
            self.save.skills.seen.push((id, way));
        }
    }

    /// What has been learned with this level. (Whoever begins has looked at nothing yet, but needs not be told.)
    pub(crate) fn learns(&self, out: &mut Vec<Out>) {
        let level = self.save.sheet.level;
        let had = |id: &u8| self.save.skills.had.contains(id);
        for s in &self.content.hero.pool {
            if s.level == level && !had(&s.id) {
                out.push(Out::Learned(s.id, 0));
            }
            for (i, w) in s.ways.iter().enumerate() {
                if w.level == level {
                    out.push(Out::Learned(s.id, i as u8 + 1));
                }
            }
        }
    }
}

impl Content {
    pub(crate) fn check_skills(&self) -> Result<(), String> {
        let ensure = |ok: bool, what: String| if ok { Ok(()) } else { Err(what) };
        let pool = &self.hero.pool;
        let ids: Vec<u8> = pool.iter().map(|s| s.id).collect();
        ensure(
            ids.iter().copied().eq(1..=9),
            "skills: the numbers 1 to 9, in order".into(),
        )?;
        let from = pool.iter().filter(|s| s.level == 1).count();
        ensure((1..=2).contains(&from), "skills: to begin with".into())?;
        let mut words = std::collections::BTreeSet::new();
        for s in pool {
            let k = s.key();
            ensure(
                words.insert(k) && words.insert(s.name()) && !s.text.is_empty(),
                format!("{k}: a name of its own"),
            )?;
            ensure(s.ways.len() == WAYS, format!("{k}: three variants"))?;
            for w in &s.ways {
                let ok = words.insert(&w.key) && words.insert(&w.name) && !w.text.is_empty();
                ensure(ok && w.blow.key == k, format!("{k}/{}: a name", w.key))?;
                let level = w.level > s.level && w.level <= self.hero.xp.most_level;
                ensure(level, format!("{k}/{}: level", w.key))?;
            }
            for way in 0..=WAYS as u8 {
                let b = s.with(way);
                let o = &b.own;
                let k = format!("{k}/{way}");
                ensure(
                    b.cooldown > 0.0 && b.windup > 0.0 && b.recover > 0.0,
                    format!("{k}: times"),
                )?;
                let goes_on = o.again > 0.0 || o.gathers.is_some() || o.guards.is_some();
                ensure(
                    goes_on || !o.held && o.walk == 0.0 && o.trail.is_none(),
                    format!("{k}: held for what?"),
                )?;
                let does = b.damage > 0.0
                    || o.starts.is_some()
                    || o.ends.is_some()
                    || o.stands.is_some()
                    || o.guards.is_some()
                    || o.ribbon.is_some();
                ensure(does, format!("{k}: does nothing"))?;
                ensure(
                    o.trail.is_none() || b.leaves.is_some(),
                    format!("{k}: a trail of what?"),
                )?;
            }
        }
        Ok(())
    }
}
