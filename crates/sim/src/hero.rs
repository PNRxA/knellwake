//! The own character: moves, fights, is hurt. All of this is decided here, at once, on the
//! computer of the player; the world hears of it.
//!
//! No engine: the client's glue feeds [`Input`] and shows [`Out`]. The bot of the tests plays with
//! the same code.

use std::collections::BTreeMap;
use std::sync::Arc;

use knell_protocol::{
    Angle, ClientMsg, EnemyId, HeroAct, Item, Laid, PlayerId, PlayerState, ServerMsg,
};

use crate::breaks::Open;
use crate::content::{AttackDef, Content, FindKind, HeroDef, On, Slot, Stat, Strike, Where};
use crate::flask::WAYSTONE;
use crate::geom::{Rng, V2, turn, v2};
use crate::ground::Ground;
use crate::loot;
use crate::mirror::Mirror;
use crate::powers::{Bleed, Boost, Pending, Power};
use crate::save::Save;

/// After a wound nothing else hits for so long.
const MERCY: f32 = 0.35;
/// A button pressed so shortly before it is possible still counts.
/// The same after the lid has caught something.
const CAUGHT: f32 = 0.6;
const EARLY: f32 = 0.35;
const FLINCH: f32 = 0.22;
/// So much of the bowl goes with a part of one's gold, and so many times as much gold comes back when
/// it is struck out of the scales.
const TITHE: f32 = 15.0;
const MORE: f32 = 1.25;
/// Falls are at the same place if they are no farther apart.
const SAME_PLACE: f32 = 25.0;
/// A shrine strengthens those who are as near as this.
const BLESSES: f32 = 9.0;
/// States a second.
const STATES: f32 = 15.0;

/// What the player wants in this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    /// Direction on the ground, at most 1 long.
    pub go: V2,
    /// Place on the ground the player aims at.
    pub aim: V2,
    /// Held down.
    pub attack: bool,
    /// Pressed now.
    pub skill: Option<usize>,
    /// Held down: the button of each slot. (For skills that go on for as long.)
    pub keep: [bool; 4],
    pub dodge: bool,
    pub pour: bool,
    /// Pressed now: a draught from the flask.
    pub drink: bool,
    /// Held down: help the friend next to us.
    pub help: bool,
}

/// What there is to show, and to send.
#[derive(Debug, Clone, PartialEq)]
pub enum Out {
    /// Something has caught up with us, and we were put ahead of it.
    Shoved,
    Send(ClientMsg),
    /// Write the character to the disk now, and only when that has worked send this. If it has not:
    /// send what [`Hero::cannot`] says.
    SaveThen(ClientMsg),
    /// Write the character to the disk soon.
    Save,
    /// A blow of the chain (0-2), or the skill in this slot (0-3) begins: `AttackDef` in [`Hero::kit`].
    Swing(usize),
    Skill(usize),
    /// Its blow falls now (for the effect on the ground).
    Falls {
        skill: Option<usize>,
        at: V2,
        dir: V2,
    },
    Struck {
        enemy: EnemyId,
        pos: V2,
        damage: f32,
        crit: bool,
        /// `None`: the chain, or something that has no button.
        skill: Option<usize>,
        /// Not a blow, only burning ground or what a rule does.
        burns: bool,
        /// One of many small ones.
        light: bool,
    },
    /// A skill that goes on falls once more.
    Again {
        slot: usize,
        at: V2,
        dir: V2,
    },
    /// Something of a skill bursts here: what came later, the end of a leap, a ribbon, a candle, the answer of a lid.
    Bursts {
        slot: usize,
        at: V2,
        radius: f32,
    },
    /// What stands there for us strikes somebody.
    Flame {
        from: V2,
        to: V2,
    },
    /// The lid has caught a blow.
    Caught {
        at: V2,
    },
    /// The ribbon goes on to somebody else.
    Passes {
        from: V2,
        to: V2,
    },
    /// There is nobody it could be used on: it has not been used.
    Nobody,
    /// This skill is known from now on, or this variant of it.
    Learned(u8, u8),
    Hurt {
        amount: f32,
    },
    /// The dodge has saved us from something: worth a sound.
    Evaded,
    /// A rule of a skill or a relic has done something that has no message of its own.
    Works {
        at: V2,
        how: Works,
    },
    /// The same of something that is worn: the key of the relic or the thing. (It has a sound of its own.)
    Worn {
        at: V2,
        by: String,
    },
    /// A rule of tree or relic: something bursts here, or a little of the bowl splashes.
    Burst {
        at: V2,
        radius: f32,
    },
    Splash {
        at: V2,
        radius: f32,
    },
    Dodge,
    Pour,
    /// Our blow or our dodge strikes a thing that breaks: `left` blows more, 0: it is broken.
    Smashed {
        thing: u8,
        left: u8,
        dir: V2,
    },
    /// The flask goes to the mouth; or it does not, and why.
    Drink,
    Dry(crate::flask::Dry),
    Level(u8),
    /// A gentle world: that would have been the end, but for this once it is not.
    Spared,
    Down,
    Up,
}

/// Everything worn and learned, summed up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Works {
    Grow,
    Bloom,
    Shots,
    Spark,
    /// Pulls together instead of pushing.
    Draws,
    Bleed,
    Heal,
    Boost,
    Cool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub hp: f32,
    pub power: f32,
    /// Parts, not percent.
    pub guard: f32,
    pub speed: f32,
    pub haste: f32,
    pub crit: f32,
    pub bowl: f32,
    pub leech: f32,
    /// How much the bowl holds; a Pouring takes 100.
    pub bowl_max: f32,
    pub greed: f32,
}

/// What a wound comes from, for the rules.
#[derive(Debug, Clone)]
pub(crate) struct Source {
    pub key: String,
    /// 0: the chain, 1-4: a skill.
    pub number: u8,
    /// How much it counts for bowl and leech.
    pub times: f32,
}

#[derive(Debug)]
pub(crate) struct Swing<'a> {
    pub def: &'a AttackDef,
    skill: Option<usize>,
}

/// A blow in the making or falling.
#[derive(Debug, Clone)]
pub(crate) struct Blow {
    pub skill: Option<usize>,
    /// Which of the chain.
    link: usize,
    pub since: f32,
    /// When it has fallen, and where it starts.
    fell: Option<f32>,
    from: Option<V2>,
    /// Where it comes down, if that is somewhere else.
    marks: Vec<V2>,
    pub dir: V2,
    pub aim: V2,
    pub hit: Vec<EnemyId>,
    /// Of one that goes on: how often it has fallen anew, how often it has left its ground, and when it was ended.
    pub tick: u32,
    pub left_behind: u32,
    pub over: Option<f32>,
    /// So many times as hard.
    strength: f32,
    pub caught: bool,
    ended: bool,
    /// Where it draws us to: direction and metres.
    haul: Option<(V2, f32)>,
}

/// So long a blow lands that was gathered, and so long we are drawn.
const LANDS: f32 = 0.12;
const HAUL: f32 = 0.22;

impl Blow {
    fn lasts(d: &AttackDef) -> bool {
        d.own.again > 0.0 || d.own.guards.is_some() || d.own.gathers.is_some()
    }

    /// When nothing more comes of it, and recovering begins.
    fn done(&self, d: &AttackDef) -> f32 {
        let whole = d.windup + d.active;
        match (self.over, self.fell) {
            (Some(t), _) => t,
            (_, Some(t)) if d.own.gathers.is_some() => t,
            _ => whole,
        }
    }

    /// When we can walk again.
    fn end(&self, d: &AttackDef) -> f32 {
        if Self::lasts(d) {
            self.done(d) + d.recover
        } else {
            d.windup + d.active.max(d.recover)
        }
    }

    /// When another one can begin.
    fn frees(&self, d: &AttackDef) -> f32 {
        if Self::lasts(d) {
            self.done(d) + d.recover * 0.7
        } else {
            d.windup + d.active.max(d.recover * 0.7)
        }
    }

    /// It has begun, and more comes of it.
    pub fn goes_on(&self, d: &AttackDef) -> bool {
        self.since >= d.windup && self.since < self.done(d)
    }
}

/// Our own shots, and ground that burns for us.
#[derive(Debug, Clone)]
pub struct Flying {
    /// Its own number, for the picture.
    pub id: u32,
    pub pos: V2,
    pub dir: V2,
    pub(crate) left: f32,
    pub speed: f32,
    pub size: f32,
    /// Part of our power.
    pub(crate) damage: f32,
    pub(crate) stagger: f32,
    pub(crate) push: f32,
    pub(crate) stops: bool,
    /// It comes back after so many metres; and it is on its way.
    pub(crate) returns: Option<f32>,
    pub(crate) home: bool,
    /// `None`: a rule has thrown it.
    pub(crate) by: Option<Source>,
    pub(crate) hit: Vec<EnemyId>,
}

#[derive(Debug, Clone)]
pub struct Burning {
    pub pos: V2,
    pub left: f32,
    pub radius: f32,
    /// Every half second, as part of our power.
    pub(crate) damage: f32,
    pub(crate) next: f32,
    /// As in [`Source`].
    pub(crate) number: u8,
    /// It goes along with us.
    pub follows: bool,
}

pub struct Hero {
    pub(crate) content: Arc<Content>,
    /// The kit as tree and relics have made it. For cooldowns, sizes and names in the picture take
    /// this and not the one of the content.
    pub kit: Arc<HeroDef>,
    pub(crate) powers: Vec<Power>,
    pub(crate) pending: Vec<Pending>,
    pub(crate) mine: crate::breaks::Mine,
    /// Seconds until something that goes round can hit us again.
    brushed: f32,
    /// Where we have gone down since we began to play: area and place.
    /// (And before which boss.)
    falls: Vec<(u8, V2, Option<u8>)>,
    /// What we have laid out in a trade, and whether there is one.
    pub(crate) laid: Laid,
    pub(crate) trading: bool,
    pub(crate) boosts: Vec<Boost>,
    pub(crate) bleeds: Vec<Bleed>,
    /// How often each skill can be used at once, now.
    pub stock: [u8; 4],
    /// Until fire on the ground hurts again.
    scorch_in: f32,
    /// Until clouds, nets and the like hurt again.
    breath_in: f32,
    /// Seconds one is still held fast. A dodge frees.
    pub held: f32,
    /// On whose rope we hang, and how many blows still cut it.
    pub tied: Option<(EnemyId, u8)>,
    /// How far we have grown a crust of salt: layers, and what each does. (`GazeDef`)
    pub crust: f32,
    salt: Option<crate::content::GazeDef>,
    /// It has burst: this part of our health.
    bursts: f32,
    pub save: Save,
    pub stats: Stats,
    pub pos: V2,
    pub vel: V2,
    /// Radians.
    pub face: f32,
    pub aim: V2,
    pub hp: f32,
    /// 0 to 100.
    pub bowl: f32,
    pub act: HeroAct,
    pub since: f32,
    pub drinks: crate::flask::Drinking,
    /// Seconds left.
    pub cooldowns: [f32; 4],
    pub dodge_in: f32,
    pub downed: bool,
    /// We go on in a world that was a friend's: what is done in it was not done by us.
    pub borrowed: bool,
    pub flying: Vec<Flying>,
    thrown: u32,
    pub burning: Vec<Burning>,
    /// What stands there for us, and what we have tied to somebody.
    pub standing: Vec<crate::crafts::Stood>,
    /// Until the fire between two of them wounds again.
    pub(crate) link_in: f32,
    pub ribbon: Option<crate::crafts::Ribbon>,
    pub(crate) dues: Vec<crate::crafts::Due>,
    /// Those who are tied together, and what they still get of our last blows.
    pub(crate) owed: Vec<(EnemyId, f32)>,
    /// Seconds beside the friend we are helping, and who it is.
    pub lifting: Option<(PlayerId, f32)>,
    pub(crate) blow: Option<Blow>,
    link: usize,
    chain_left: f32,
    dodging: Option<(V2, f32)>,
    mercy: f32,
    unhurt: f32,
    /// In a gentle world the first blow of a fight that would have been the last is not.
    spare: bool,
    /// Groups that were cleared, as last heard.
    cleared: u32,
    /// A skill or dodge that was asked for a little early.
    wants: Option<(Want, f32)>,
    /// Where they want to go now: a dodge goes there, not where they went before.
    wish: V2,
    tell_in: f32,
    pub(crate) rng: Rng,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Want {
    Skill(usize),
    Dodge,
    Pour,
}

fn needed(c: &Content, level: u8) -> f32 {
    let x = &c.hero.xp;
    if c.long() {
        return x.long.needed(level).round();
    }
    (x.first * x.grow.powi(i32::from(level) - 1)).round()
}

impl Hero {
    pub fn new(content: Arc<Content>, mut save: Save, seed: u64) -> Self {
        save.tidy(&content);
        // (Another table than the one it was won by: never more than the next level at once.)
        let most = needed(&content, save.sheet.level) - 1.0;
        save.xp = save.xp.min(most.max(0.0));
        if save.mark == 0 {
            save.mark =
                crate::geom::mix(&[seed, save.gold.into(), save.xp.to_bits().into()]).max(1);
        }
        let stats = stats(&content, &save);
        let (kit, rules, _) = crate::growth::build(&content, &save);
        Self {
            stock: [0, 1, 2, 3].map(|i| kit.skills[i].charges + 1),
            kit: Arc::new(kit),
            powers: Power::of(&content, &save, rules),
            pending: Vec::new(),
            mine: Default::default(),
            brushed: 0.0,
            falls: Vec::new(),
            laid: Laid::default(),
            trading: false,
            boosts: Vec::new(),
            bleeds: Vec::new(),
            scorch_in: 0.0,
            breath_in: 0.0,
            held: 0.0,
            tied: None,
            crust: 0.0,
            salt: None,
            bursts: 0.0,
            save,
            pos: V2::ZERO,
            vel: V2::ZERO,
            face: 0.0,
            aim: V2::ZERO,
            hp: stats.hp,
            bowl: 0.0,
            act: HeroAct::Idle,
            since: 0.0,
            drinks: Default::default(),
            cooldowns: [0.0; 4],
            dodge_in: 0.0,
            downed: false,
            flying: Vec::new(),
            thrown: 0,
            burning: Vec::new(),
            standing: Vec::new(),
            link_in: 0.0,
            ribbon: None,
            dues: Vec::new(),
            owed: Vec::new(),
            borrowed: false,
            lifting: None,
            blow: None,
            link: 0,
            chain_left: 0.0,
            dodging: None,
            mercy: 0.0,
            unhurt: 0.0,
            spare: true,
            cleared: 0,
            wants: None,
            wish: V2::ZERO,
            tell_in: 0.0,
            rng: Rng::new(seed),
            stats,
            content,
        }
    }

    /// First words to a world.
    pub fn hello(&self) -> ClientMsg {
        ClientMsg::Hello {
            version: knell_protocol::PROTOCOL_VERSION,
            content: self.content.hash,
            sheet: self.save.sheet.clone(),
            token: None,
        }
    }

    /// Takes in what the world says about us.
    pub fn take(&mut self, m: &Mirror, msg: &ServerMsg) -> Vec<Out> {
        let mut out = Vec::new();
        self.trades(m, msg, &mut out);
        match msg {
            // (He is gone, or we are: it is ours again. Struck out of his hands it is a little more.)
            ServerMsg::Spill { .. } => self.save.unweigh(MORE),
            ServerMsg::Tied { player, on, .. } if *player == m.me && !on => self.tied = None,
            ServerMsg::Shoved { pos } if !self.downed => {
                self.place((*pos).into());
                // (A lesson, no death.)
                self.hp = (self.hp - self.stats.hp * 0.1).max(1.0);
                self.mercy = 0.8;
                out.push(Out::Shoved);
            }
            ServerMsg::Story { whole, steps } => self.goes_on(steps, *whole, m),
            ServerMsg::Found { by: Some(_), done } => self.blessed(done, m),
            ServerMsg::Welcome { pos, area, .. } | ServerMsg::Enter { pos, area, .. } => {
                self.save.unweigh(1.0);
                self.cleared = area.cleared;
                self.save.been_at(area.area, area.ways);
                self.place((*pos).into());
                // (After a lost line the world may not know: nobody would be asked to help us up.)
                if self.downed && matches!(msg, ServerMsg::Welcome { .. }) {
                    out.push(Out::Send(ClientMsg::Downed));
                }
            }
            ServerMsg::Wake { pos, .. } => {
                self.save.unweigh(1.0);
                self.place((*pos).into());
                self.rise(1.0);
                self.fill_flask();
                out.push(Out::Up);
            }
            ServerMsg::Downed { player } if *player == m.me => self.downed = true,
            ServerMsg::Lifted { player, .. } if *player == m.me && self.downed => {
                self.rise(self.content.hero.lifted_hp);
                out.push(Out::Up);
            }
            ServerMsg::Death { xp, by, pos, .. } => {
                self.gain(f32::from(*xp), &mut out);
                if *xp > 0 && !self.downed {
                    self.fills(self.content.hero.flask.foe);
                }
                if *by == Some(m.me) && !self.downed {
                    self.happens(On::Kills, "", (*pos).into(), None, &mut out);
                }
            }
            ServerMsg::Gold { amount, .. } => {
                let gold = f32::from(*amount) * self.stats.greed;
                self.save.gold = self.save.gold.saturating_add(gold.round() as u32);
            }
            ServerMsg::Broth { part, .. } if !self.downed => self.fills(f32::from(*part) / 255.0),
            ServerMsg::TierOpen { tier } => self.save.tier = self.save.tier.max(*tier),
            ServerMsg::Realm { areas, .. } => {
                for a in areas.iter() {
                    self.save.been_at(a.area, a.ways);
                }
            }
            ServerMsg::Area(a) => {
                self.cleared = a.cleared;
                self.save.been_at(a.area, a.ways);
                if self.owns(m) {
                    self.save.is_quiet(m.tier, a.area, a.cleared);
                }
            }
            _ => {}
        }
        out
    }

    /// Whoever is near when somebody wakes a shrine is stronger for a while.
    fn blessed(&mut self, done: &[u8], m: &Mirror) {
        let c = self.content.clone();
        let Some(area) = c.area(m.area.area) else {
            return;
        };
        let finds = done
            .iter()
            .filter_map(|i| area.def.finds.get(usize::from(*i)));
        for f in finds.filter(|f| f.kind == FindKind::Shrine) {
            if !self.downed && f.at.dist(self.pos) < BLESSES {
                self.hp = (self.hp + self.stats.hp * 0.5).min(self.stats.hp);
                self.bowl = 100.0f32.max(self.bowl);
                self.boosts.push(Boost::blessing());
            }
        }
    }

    pub(crate) fn is_host(&self, m: &Mirror) -> bool {
        !m.friends.values().any(|f| f.info.host)
    }

    /// Whether what is done in this world is done in ours.
    fn owns(&self, m: &Mirror) -> bool {
        self.is_host(m) && !self.borrowed
    }

    /// The story of this world has gone on. In our own world it is ours. In a friend's only what is
    /// done while we are there and would have come next for us, and never against what we have
    /// chosen ourselves.
    fn goes_on(&mut self, some: &[(u8, u8, u8)], whole: bool, m: &Mirror) {
        let c = self.content.clone();
        let own = self.owns(m);
        if whole && !own {
            return;
        }
        for (area, event, chosen) in some {
            let Some(i) = c.areas.iter().position(|a| a.def.id == *area) else {
                continue;
            };
            let def = &c.areas[i].def;
            let Some(e) = def.events.get(usize::from(*event)) else {
                continue;
            };
            if own || self.is_next(&c, i, usize::from(*event), m) {
                let key = format!("{}/{}", def.key, e.key);
                let key = crate::save::tier_key(m.tier, &key);
                self.save.story.entry(key).or_insert(*chosen);
            }
        }
    }

    /// Whether we could do this step now in a world of our own: everything that has to be done
    /// before it is. (Groups are beaten by all who are here; only the story is one's own.)
    fn is_next(&self, c: &Content, area: usize, event: usize, m: &Mirror) -> bool {
        let def = &c.areas[area].def;
        let e = &def.events[event];
        let own = |area: &str, event: &str| {
            let key = crate::save::tier_key(m.tier, &format!("{area}/{event}"));
            self.save.story.get(&key).copied()
        };
        let after = e.after.iter().all(|k| {
            let (k, asked) = crate::content::answer(k);
            let (area, event) = k.split_once('/').unwrap_or((&def.key, k));
            let told = c.area_by_key(area);
            let told = told.is_some_and(|a| a.def.event(event).is_some());
            !told || own(area, event).is_some_and(|n| asked.is_none_or(|a| a == n))
        });
        if e.side {
            return after && m.area.area == def.id;
        }
        let before = c.areas[..area].iter();
        let mut before = before.flat_map(|a| a.def.steps_on().map(|s| (&a.def.key, &s.key)));
        // (Behind a gate that waits for another step.)
        let mut gates = def.events[..event].iter().filter(|s| def.opens_gate(s));
        after
            && before.all(|(a, s)| own(a, s).is_some())
            && gates.all(|s| own(&def.key, &s.key).is_some())
    }

    fn place(&mut self, pos: V2) {
        self.pos = pos;
        self.vel = V2::ZERO;
        (self.blow, self.dodging, self.wants) = (None, None, None);
        self.lets_go_of_all();
        self.pending.clear();
        self.mine_anew();
        self.bleeds.clear();
    }

    fn rise(&mut self, part: f32) {
        self.downed = false;
        self.drinks = Default::default();
        self.hp = self.stats.hp * part;
        self.mercy = 1.5;
        self.begin(HeroAct::Idle);
    }

    fn gain(&mut self, xp: f32, out: &mut Vec<Out>) {
        self.save.xp += xp;
        while self.save.sheet.level < self.content.hero.xp.most_level
            && self.save.xp >= self.needed()
        {
            self.save.xp -= self.needed();
            self.save.sheet.level += 1;
            self.dress();
            if !self.downed {
                self.hp = self.stats.hp;
            }
            out.push(Out::Level(self.save.sheet.level));
            self.learns(out);
            out.push(Out::Send(ClientMsg::Sheet(self.save.sheet.clone())));
        }
    }

    /// Experience from this level to the next.
    pub fn needed(&self) -> f32 {
        needed(&self.content, self.save.sheet.level)
    }

    /// Puts an item on; returns what it replaces.
    pub fn wear(&mut self, item: Item) -> Option<Item> {
        let c = self.content.clone();
        let slot = |i: &Item| loot::describe(&c.loot, i).map(|d| d.slot);
        let new: Slot = slot(&item)?;
        let old = self.save.worn.iter().position(|w| slot(w) == Some(new));
        let old = old.map(|i| self.save.worn.remove(i));
        self.save.worn.push(item);
        self.dress();
        old
    }

    pub fn content(&self) -> &Arc<Content> {
        &self.content
    }

    /// After every change of `save.worn` or `save.learned` that was not made by a function of ours.
    pub fn dress(&mut self) {
        let part = self.hp / self.stats.hp;
        self.save.fill_slots(&self.content);
        self.stats = stats(&self.content, &self.save);
        let (kit, rules, _) = crate::growth::build(&self.content, &self.save);
        for (i, s) in self.stock.iter_mut().enumerate() {
            *s = (*s).min(kit.skills[i].charges + 1);
        }
        self.kit = Arc::new(kit);
        self.powers = Power::of(&self.content, &self.save, rules);
        self.bowl = self.bowl.min(self.stats.bowl_max);
        self.hp = self.stats.hp * part;
    }

    /// Learns a node of the tree, if there is a point for it and a way to it.
    pub fn learn(&mut self, node: u8) -> bool {
        let c = self.content.clone();
        let ok = self.save.free_points() > 0
            && crate::growth::open_nodes(&c, &self.save.learned).any(|n| n.id == node);
        if ok {
            self.save.learned.push(node);
            self.dress();
        }
        ok
    }

    /// Picks something up from the ground. `free`: see [`crate::Save::pick`]. Whoever plays it saves
    /// at once after a sale.
    pub fn pick(&mut self, item: Item, free: bool) -> crate::save::Picked {
        self.save.pick(&self.content, item, free)
    }

    /// Forgets everything that was learned, for gold.
    pub fn forget(&mut self) -> bool {
        let price = self.save.respec_price(&self.content);
        let ok = !self.save.learned.is_empty() && price <= self.save.gold;
        if ok {
            self.save.gold -= price;
            self.save.learned.clear();
            self.dress();
        }
        ok
    }

    /// The smith: see `Save::reroll`.
    pub fn reroll(&mut self, at: crate::save::Place, i: usize) -> bool {
        let c = self.content.clone();
        let ok = self.save.reroll(&c, at, i, &mut self.rng);
        self.dress();
        ok
    }

    /// Fires are remembered, and a table that waits for a Pouring fills ours.
    fn rest(&mut self, dt: f32, m: &Mirror, c: &Content) {
        let Some(area) = c.area(m.area.area) else {
            return;
        };
        let ways = area.def.waypoints.iter();
        if let Some(i) = ways.clone().position(|w| w.at.dist(self.pos) < WAYSTONE)
            && self.owns(m)
        {
            self.save.at = Some((m.area.area, i as u8));
        }
        if self.at_ease(m) && ways.clone().any(|w| w.at.dist(self.pos) < WAYSTONE) {
            self.fill_flask();
        }
        let calls = |i: usize| {
            let e = &area.def.events[i];
            let near = |p: &V2| p.dist(self.pos) < e.radius + 2.5;
            e.pour > 0.0 && e.points.iter().any(near) && m.ready(c, i)
        };
        self.bowl = self
            .bowl
            .max((self.bowl + m.hum(c, self.pos) * dt).min(100.0));
        // (Or whoever comes with an empty bowl and finds nobody to fight could not go on.)
        if self.at_ease(m) && (0..area.def.events.len()).any(calls) {
            self.bowl = (self.bowl + 14.0 * dt).min(100.0);
        }
    }

    /// Whether there is time for all that, and for travelling: no enemy is after us.
    pub fn at_ease(&self, m: &Mirror) -> bool {
        let near = |f: &crate::mirror::FoeView| !f.is_calm() && f.pos.dist(self.pos) < 14.0;
        !self.downed && self.unhurt > 2.0 && !m.foes.values().any(near)
    }

    /// Whether this skill can be used now.
    pub fn ready(&self, skill: usize) -> bool {
        let there = self.save.skills.slots.get(skill).is_some_and(|s| *s != 0);
        there && self.stock[skill] > 0
    }

    fn begin(&mut self, act: HeroAct) {
        (self.act, self.since) = (act, 0.0);
    }

    /// Whether it is time to offer a gentle world: they have gone down three times at about the same
    /// place or before the same boss, in a world of their own that is not gentle, and nobody has asked them before. Then
    /// call [`Self::gentle_asked`], whatever they answer.
    pub fn struggles(&self, m: &Mirror) -> bool {
        let Some((area, at, boss)) = self.falls.last() else {
            return false;
        };
        // (Some bosses have much room, and one falls now at this end of it and now at that.)
        let same =
            |f: &(u8, V2, Option<u8>)| f.1.dist(*at) < SAME_PLACE || boss.is_some() && f.2 == *boss;
        let here = |f: &&(u8, V2, Option<u8>)| f.0 == *area && same(f);
        let often = self.falls.iter().filter(here).count() >= 3;
        often && !self.save.asked && m.ease != crate::GENTLE && self.is_host(m)
    }

    /// They have been asked, and will not be again.
    pub fn gentle_asked(&mut self) {
        self.save.asked = true;
    }

    /// Seconds until our own blow lets us walk again. (A dodge breaks it off at once.)
    pub fn busy(&self) -> f32 {
        self.blow.as_ref().map_or(0.0, |b| {
            let d = self.def(&self.kit, b).def;
            (b.end(d) - b.since).max(0.0)
        })
    }

    /// The slot of the skill whose button has to stay down now, if there is one.
    pub fn holding(&self) -> Option<usize> {
        let b = self.blow.as_ref().filter(|b| b.over.is_none())?;
        let d = self.def(&self.kit, b).def;
        let open = d.own.gathers.is_none() || b.fell.is_none();
        b.skill.filter(|_| d.own.held && open)
    }

    /// Our blow lets us walk meanwhile, at this part of our speed.
    fn strolls(&self) -> Option<f32> {
        let b = self.blow.as_ref()?;
        let d = self.def(&self.kit, b).def;
        (d.own.walk > 0.0 && b.goes_on(d)).then_some(d.own.walk)
    }

    /// The hands are free, or can be: a blow that has fallen is broken off for it.
    pub(crate) fn frees_a_hand(&mut self) -> bool {
        let kit = self.kit.clone();
        let falls = self.blow.as_ref().is_some_and(|b| {
            let d = self.def(&kit, b).def;
            b.since < b.done(d)
        });
        if !falls && self.blow.take().is_some() {
            self.begin(HeroAct::Idle);
        }
        !falls
    }

    /// Where a dodge takes us just now.
    pub(crate) fn rolls_to(&self) -> Option<V2> {
        self.dodging.map(|d| d.0)
    }

    pub(crate) fn dodges(&self) -> bool {
        self.dodging.is_some()
    }

    /// Nothing hits us now.
    pub fn safe(&self) -> bool {
        let leaps = self.blow.as_ref().is_some_and(|b| {
            let d = self.def(&self.kit, b).def;
            d.own.safe && b.since < d.windup + d.active + 0.05
        });
        leaps || self.evades()
    }

    fn evades(&self) -> bool {
        let d = &self.content.hero.dodge;
        self.dodging.is_some_and(|(_, t)| t < d.safe)
    }

    /// One frame: moves, fights, is hurt. Call `Mirror::step` before.
    pub fn step(&mut self, dt: f32, input: &Input, m: &mut Mirror) -> Vec<Out> {
        let mut out = Vec::new();
        let content = self.content.clone();
        let Some(area) = content.area(m.area.area) else {
            return out;
        };
        let (ground, open) = (&area.ground, self.ways(m));
        self.since += dt;
        self.unhurt += dt;
        self.spare |= self.unhurt > 4.0 && self.at_ease(m);
        self.mercy -= dt;
        self.held -= dt;
        self.dodge_in -= dt;
        self.chain_left -= dt;
        for i in 0..4 {
            let most = self.kit.skills[i].charges + 1;
            self.cooldowns[i] = (self.cooldowns[i] - dt).max(0.0);
            if self.cooldowns[i] <= 0.0 && self.stock[i] < most {
                self.stock[i] += 1;
                if self.stock[i] < most {
                    self.cooldowns[i] = self.wait(i);
                }
            }
        }
        if self.downed {
            self.vel = V2::ZERO;
            // (Deep water carries them ashore, where somebody can kneel beside them.)
            let (_, carried) = m.takes(&content, self.pos);
            self.pos = ground.slide(self.pos, carried * dt, content.hero.radius, open);
        } else {
            self.aim = input.aim;
            // (Full hands: nothing but to walk, and to dodge, which drops it.)
            let full = m.carries();
            if full {
                self.blow = None;
                let dodge = Input {
                    dodge: input.dodge,
                    go: input.go,
                    ..Input::default()
                };
                self.want(dt, &dodge);
                self.wants = self.wants.filter(|w| matches!(w.0, Want::Dodge));
            } else {
                self.want(dt, input);
            }
            self.drink(dt, input.drink, m, &mut out);
            self.start(input.attack && !full, m, &mut out);
            self.rest(dt, m, &content);
            self.help(input, m);
            self.grow_crust(dt, m, &content);
            let open = if self.dodges() {
                self.rolls_through(m, &mut out)
            } else {
                open
            };
            self.walk(dt, input, m, ground, open);
            self.hang(dt, m, &content, ground, open);
            self.stay_out(dt, m, ground, open);
            self.kneel_beside(dt, m, ground, open);
            self.strike(dt, &input.keep, m, (ground, open), &mut out);
            self.suffer(dt, m, ground, open, &mut out);
            // (Only so far that nobody is lost: for the rest there is the flask.)
            let [after, part, most] = content.hero.mend;
            if self.unhurt > after {
                let shelter = self.sheltered(m, &content);
                let most = self.stats.hp * if shelter { 1.0 } else { most };
                let more = self.hp + self.stats.hp * part * dt;
                self.hp = self.hp.max(more.min(most));
            }
        }
        self.fly(dt, m, ground, open, &mut out);
        self.crafts_step(dt, m, (ground, open), &mut out);
        self.powers_step(dt, &content, m, &mut out);
        self.tell_in -= dt;
        if self.tell_in <= 0.0 {
            self.tell_in = (self.tell_in + 1.0 / STATES).max(0.0);
            out.push(Out::Send(ClientMsg::State(self.state())));
        }
        out
    }

    pub fn state(&self) -> PlayerState {
        PlayerState {
            pos: self.pos.into(),
            vel: [(self.vel.x * 8.0) as i8, (self.vel.z * 8.0) as i8],
            face: Angle::new(self.face),
            aim: Angle::new((self.aim - self.pos).angle()),
            act: self.act,
            since: (self.since * 50.0).min(255.0) as u8,
            hp: self.hp.ceil().max(0.0) as u16,
            hp_max: self.stats.hp as u16,
            bowl: self.bowl as u8,
            way: self.shown_way(),
        }
    }

    fn shown_way(&self) -> u8 {
        let slot = self.blow.as_ref().and_then(|b| b.skill);
        slot.and_then(|s| self.skill_in(s)).map_or(0, |s| s.1)
    }

    fn want(&mut self, dt: f32, input: &Input) {
        self.wish = input.go;
        if let Some((_, left)) = &mut self.wants {
            *left -= dt;
        }
        self.wants = self.wants.filter(|w| w.1 > 0.0);
        let new = if input.dodge {
            Some(Want::Dodge)
        } else if input.pour {
            Some(Want::Pour)
        } else {
            input.skill.filter(|s| *s < 4).map(Want::Skill)
        };
        if let Some(w) = new {
            self.wants = Some((w, EARLY));
        }
    }

    /// Seconds until this skill is back.
    pub(crate) fn wait(&self, skill: usize) -> f32 {
        self.kit.skills[skill].cooldown * (1.0 - self.stats.haste)
    }

    pub(crate) fn def<'a>(&self, c: &'a HeroDef, b: &Blow) -> Swing<'a> {
        let def = match b.skill {
            Some(s) => &c.skills[s],
            None => &c.chain[b.link],
        };
        Swing {
            def,
            skill: b.skill,
        }
    }

    /// Begins what is wanted, if it can begin now.
    fn start(&mut self, attack: bool, m: &Mirror, out: &mut Vec<Out>) {
        let c = self.kit.clone();
        if self.dodging.is_some() {
            return;
        }
        let sips = self.drinks.sip > 0.0;
        // A dodge breaks off everything, other things wait until the blow has fallen.
        let busy = self
            .blow
            .as_ref()
            .is_some_and(|b| b.since < b.frees(self.def(&c, b).def));
        let flinches = self.act == HeroAct::Flinch && self.since < FLINCH;
        match self.wants.map(|w| w.0) {
            Some(Want::Dodge) if self.dodge_in <= 0.0 => {
                self.wants = None;
                self.blow = None;
                let to = if self.wish.len() > 0.2 {
                    self.wish.unit()
                } else if self.vel.len() > 0.5 {
                    self.vel.unit()
                } else {
                    V2::from_angle(self.face)
                };
                self.dodging = Some((to, 0.0));
                self.held = 0.0;
                self.dodge_in = c.dodge.cooldown;
                self.face = to.angle();
                self.begin(HeroAct::Dodge);
                out.push(Out::Dodge);
                self.happens(On::Dodges, "", self.pos, None, out);
            }
            Some(Want::Pour) if self.bowl >= 100.0 && !busy && !sips => {
                self.wants = None;
                self.bowl -= 100.0;
                self.blow = None;
                self.begin(HeroAct::Pour);
                out.push(Out::Pour);
                let t = &c.pour;
                out.push(Out::Send(ClientMsg::Pour {
                    pos: self.pos.into(),
                    radius: (t.radius * 8.0) as u8,
                    damage: (t.damage * self.power()).round() as u16,
                    crack: t.crack as u16,
                    small: false,
                }));
                self.happens(On::Pours, "pour", self.pos, None, out);
            }
            // (That needs no hand: the ribbon is tied already.)
            Some(Want::Skill(s)) if self.unties(s) => {
                self.wants = None;
                self.pulls_open(m, out);
            }
            // (Pressed twice while it was being tied: that is not kept for later.)
            Some(Want::Skill(s)) if self.is_tied(s) => self.wants = None,
            Some(Want::Skill(s)) if self.ready(s) && !busy && !flinches && !sips => {
                self.wants = None;
                if !self.finds_somebody(s, m) {
                    return out.push(Out::Nobody);
                }
                self.stock[s] -= 1;
                if self.cooldowns[s] <= 0.0 {
                    self.cooldowns[s] = self.wait(s);
                }
                self.swing(Some(s), m, out);
            }
            _ if attack && self.blow.is_none() && !flinches && !sips => self.swing(None, m, out),
            _ => {}
        }
    }

    fn swing(&mut self, skill: Option<usize>, m: &Mirror, out: &mut Vec<Out>) {
        let to = self.aim - self.pos;
        let dir = if to.len() < 0.05 {
            V2::from_angle(self.face)
        } else {
            to.unit()
        };
        self.face = dir.angle();
        let link = if self.chain_left > 0.0 { self.link } else { 0 };
        let back = skill.is_some_and(|s| self.kit.skills[s].own.back);
        let b = Blow {
            skill,
            link,
            since: 0.0,
            fell: None,
            from: None,
            marks: Vec::new(),
            dir: if back { dir * -1.0 } else { dir },
            aim: self.aim,
            hit: Vec::new(),
            tick: 0,
            left_behind: 0,
            over: None,
            strength: 1.0,
            caught: false,
            ended: false,
            haul: None,
        };
        self.blow = Some(b);
        self.winds_up();
        let Some(s) = skill else {
            out.push(Out::Swing(link));
            return self.begin([HeroAct::Swing1, HeroAct::Swing2, HeroAct::Swing3][link]);
        };
        out.push(Out::Skill(s));
        let key = self.kit.skills[s].key.clone();
        self.happens(On::Begins, &key, self.pos, None, out);
        let id = self.skill_in(s).map_or(1, |s| s.0);
        self.begin(HeroAct::skill(id));
        let d = &self.kit.skills[s];
        // (A ribbon says so when it is tied, and to whom.)
        if d.own.ribbon.is_none() {
            let size = match d.strike {
                Strike::Blast { radius, .. } => radius,
                _ => d.reach(),
            };
            self.shows(s, false, (self.pos, self.aim), size, None, m, out);
        }
    }

    fn help(&mut self, input: &Input, m: &Mirror) {
        let near = |f: &&crate::mirror::Friend| {
            f.info.downed && f.state.is_some() && f.pos.dist(self.pos) < 2.2
        };
        let friend = m.friends.values().find(near).map(|f| f.info.id);
        let flinches = self.act == HeroAct::Flinch && self.since < FLINCH;
        let free =
            !flinches && self.blow.is_none() && self.dodging.is_none() && input.go.len() < 0.1;
        let Some(id) = friend.filter(|_| input.help && free) else {
            self.lifting = None;
            return;
        };
        // (The world counts: others may help, too.)
        let part = m.lifts.get(&id).copied().unwrap_or(0.0);
        self.lifting = Some((id, part * self.content.hero.lift));
        if self.act != HeroAct::Help {
            self.begin(HeroAct::Help);
        }
    }

    fn walk(&mut self, dt: f32, input: &Input, m: &Mirror, ground: &Ground, open: Open) {
        let (content, c) = (self.content.clone(), self.kit.clone());
        let (h, r) = (&*c, c.radius);
        let wind = m.wind(&content, self.pos);
        if wind != V2::ZERO && self.dodging.is_none() {
            self.pos = ground.slide(self.pos, wind * dt, r, open);
        }
        let (wet, carried) = m.takes(&content, self.pos);
        if carried != V2::ZERO && self.dodging.is_none() {
            self.pos = ground.slide(self.pos, carried * dt, r, open);
        }
        let before = self.pos;
        if let Some((dir, t)) = &mut self.dodging {
            let d = &h.dodge;
            let by = *dir * (d.length * (d.part(*t + dt) - d.part(*t)));
            *t += dt;
            let over = *t >= h.dodge.secs;
            self.pos = ground.slide(self.pos, by, r, open);
            if over {
                self.dodging = None;
                self.begin(HeroAct::Idle);
            }
        } else if let Some(b) = self.blow.as_ref().filter(|_| self.strolls().is_none()) {
            let d = self.def(&c, b).def;
            if let Some((dir, far)) = b.haul {
                if b.fell.is_some_and(|t| b.since - t < HAUL) {
                    self.pos = ground.slide(self.pos, dir * (far / HAUL * dt), r, open);
                }
            } else if let (&Strike::Dash { length, .. }, true) = (&d.strike, b.since >= d.windup) {
                if b.since < d.windup + d.active {
                    let by = b.dir * (length / d.active * dt);
                    self.pos = ground.slide(self.pos, by, r, open);
                }
            } else if b.since < d.windup {
                let by = b.dir * (d.step / d.windup * dt);
                self.pos = ground.slide(self.pos, by, r, open);
            }
        } else if self.lifting.is_none() {
            let slow = if self.act == HeroAct::Pour && self.since < 0.35 {
                0.35
            } else {
                1.0
            };
            let slow = slow * wet * if self.held > 0.0 { 0.0 } else { 1.0 };
            let netted = m.nets(&content).any(|n| caught(&n, self.pos, r));
            let slow = if netted { slow * 0.5 } else { slow };
            let slow = if m.torn(self.pos) {
                slow * crate::foe::FURROW
            } else {
                slow
            };
            let slow = slow * (1.0 - self.salted(|g| g.slow));
            let sips = self.drinks.sip > 0.0;
            let slow = slow * if sips { h.flask.walk } else { 1.0 };
            let slow = slow * self.strolls().unwrap_or(1.0);
            let strikes = self.blow.is_some();
            let speed = h.speed * (self.stats.speed + self.boosted(|b| b.speed)) * slow;
            let mut v = input.go.at_most(1.0) * speed;
            if m.slick(&content, self.pos) {
                // One goes on the way one went.
                v = self.vel.at_most(speed * 1.25) * (1.0 - 2.2 * dt) + v * (2.2 * dt);
            }
            self.pos = ground.slide(self.pos, v * dt, r, open);
            if v.len() > 0.2 && !strikes {
                self.face += turn(self.face, v.angle()) * (dt * 18.0).min(1.0);
            }
            let holds = match self.act {
                HeroAct::Pour => self.since < 0.5,
                HeroAct::Flinch => self.since < FLINCH,
                _ => false,
            };
            let act = if v.len() > 0.2 {
                HeroAct::Run
            } else {
                HeroAct::Idle
            };
            if !holds && !strikes && self.act != act {
                self.begin(act);
            }
        }
        self.vel = (self.pos - before) * (1.0 / dt.max(1e-3));
        // (Not with enemies about: there it matters where one stands.)
        let calm = self.act == HeroAct::Idle && self.lifting.is_none() && self.at_ease(m);
        if self.vel.len() < 0.05 && calm {
            self.make_room(dt, m, ground, open);
        }
    }

    /// Two who stand still on the same spot drift apart, each a little, until one can tell them from each other.
    fn make_room(&mut self, dt: f32, m: &Mirror, ground: &Ground, open: Open) {
        const APART: f32 = 0.95;
        const DRIFT: f32 = 0.7;
        let still = |f: &&crate::mirror::Friend| {
            f.state.as_ref().is_some_and(|s| {
                s.act == HeroAct::Idle && s.vel.iter().all(|v| v.unsigned_abs() < 3)
            })
        };
        let mut by = V2::ZERO;
        for f in m.friends.values().filter(still) {
            let off = self.pos - f.pos;
            let gap = APART - off.len();
            // (Close enough is good enough, or they would never come to rest.)
            if gap > 0.1 {
                let way = if off.len() < 0.05 {
                    // (Each into a direction of their own.)
                    V2::from_angle(f32::from(m.me.0) * 2.4)
                } else {
                    off.unit()
                };
                by += way * gap;
            }
        }
        if by.len() < 0.01 {
            return;
        }
        let by = by.unit() * (DRIFT * dt).min(by.len() * 0.5);
        self.pos = ground.slide(self.pos, by, self.content.hero.radius, open);
    }

    /// Layers of salt on us just now.
    pub fn layers(&self) -> u8 {
        self.crust as u8
    }

    /// What the layers make of a part that each of them does.
    fn salted(&self, part: impl Fn(&crate::content::GazeDef) -> f32) -> f32 {
        let of = |g: &crate::content::GazeDef| part(g) * f32::from(self.layers().min(g.most - 1));
        self.salt.as_ref().map_or(0.0, of)
    }

    fn grow_crust(&mut self, dt: f32, m: &Mirror, c: &Content) {
        let seen = m.gazes(c, self.pos).next().map(|g| *g.1);
        if m.depth(c, self.pos) > crate::tide::Depth::Dry {
            self.crust = 0.0;
        } else if let Some(g) = seen {
            self.salt = Some(g);
            self.crust += dt / g.secs;
            if self.crust >= f32::from(g.most) {
                (self.crust, self.bursts) = (0.0, g.bursts);
            }
        } else {
            self.crust = (self.crust - dt).max(0.0);
        }
    }

    /// On a rope: no farther than it reaches. (Whoever dodges drags him along.)
    fn hang(&mut self, dt: f32, m: &Mirror, c: &Content, ground: &Ground, open: Open) {
        let Some((enemy, _)) = self.tied else { return };
        let f = m.foes.get(&enemy);
        let rope = f.and_then(|f| c.foe(f.snap.kind)?.attacks.iter().find_map(|a| a.ties));
        let (Some(f), Some(rope)) = (f, rope) else {
            self.tied = None;
            return;
        };
        let off = f.pos - self.pos;
        let over = off.len() - rope.length;
        if over > 0.0 && self.dodging.is_none() {
            let by = off.unit() * over.min(7.0 * dt);
            self.pos = ground.slide(self.pos, by, self.content.hero.radius, open);
        }
    }

    /// Whoever helps kneels beside the friend, not on them, and looks at them.
    fn kneel_beside(&mut self, dt: f32, m: &Mirror, ground: &Ground, open: Open) {
        let friend = self.lifting.and_then(|l| m.friends.get(&l.0));
        let Some(f) = friend else { return };
        let off = self.pos - f.pos;
        let gap = 0.95 - off.len();
        if gap > 0.0 {
            let way = if off.len() < 0.05 {
                v2(1.0, 0.0)
            } else {
                off.unit()
            };
            let by = way * gap.min(3.0 * dt);
            self.pos = ground.slide(self.pos, by, self.content.hero.radius, open);
        }
        self.face += turn(self.face, (f.pos - self.pos).angle()) * (dt * 10.0).min(1.0);
    }

    /// Nobody stands inside a boss. (Smaller ones make room by themselves.)
    fn stay_out(&mut self, dt: f32, m: &Mirror, ground: &Ground, open: Open) {
        for f in m.foes.values() {
            let Some(d) = self.content.foe(f.snap.kind).filter(|d| d.is_boss()) else {
                continue;
            };
            let off = self.pos - f.pos;
            let gap = d.radius + self.content.hero.radius - off.len();
            if gap > 0.0 {
                let way = if off.len() < 0.01 {
                    v2(0.0, 1.0)
                } else {
                    off.unit()
                };
                // (Shoved aside, not thrown: he may run into us.)
                let by = way * gap.min(14.0 * dt);
                self.pos = ground.slide(self.pos, by, self.content.hero.radius, open);
            }
        }
    }

    /// Our own blow goes on, and lands on whom it touches. `keep`: which buttons are still held.
    fn strike(
        &mut self,
        dt: f32,
        keep: &[bool; 4],
        m: &Mirror,
        (ground, open): (&Ground, Open),
        out: &mut Vec<Out>,
    ) {
        let (content, c) = (self.content.clone(), self.kit.clone());
        let Some(mut b) = self.blow.take() else {
            return;
        };
        let Swing { def, skill } = self.def(&c, &b);
        let own = &def.own;
        b.since += dt;
        let up = b.since - def.windup;
        let lasts = Blow::lasts(def) && b.over.is_none();
        let kept = skill.is_some_and(|s| keep[s]);
        let let_go = own.held && !kept && up > crate::skills::TAP;
        if let_go && own.gathers.is_none() && b.over.is_none() {
            b.over = Some(b.since);
        }
        if let Some(s) = skill.filter(|_| lasts && b.fell.is_none_or(|_| own.gathers.is_none())) {
            self.keeps_on(s, &mut b, out);
        }
        let falls = match own.gathers {
            Some([least, most]) if b.fell.is_none() => {
                let part = (up / def.active).clamp(0.0, 1.0);
                b.strength = least + (most - least) * part;
                let_go || up >= def.active
            }
            _ => up >= 0.0 && b.fell.is_none(),
        };
        if falls {
            let at = match def.strike {
                Strike::Blast {
                    at: Where::Target, ..
                } => {
                    // Not farther than it reaches, and never into a wall.
                    let far = (b.aim - self.pos).at_most(def.range[1]);
                    ground.free(self.pos + far, 0.3, open)
                }
                Strike::Blast {
                    at: Where::Ahead(m),
                    ..
                } => self.pos + b.dir * m,
                _ => self.pos,
            };
            b.fell = Some(if own.gathers.is_some() {
                b.since
            } else {
                def.windup
            });
            b.from = Some(at);
            b.marks = if own.row > 1 {
                // (One beside the other, as far as there is ground.)
                let gap = def.wide() * 1.7;
                let place = |i: u8| self.pos + b.dir * (gap * (0.75 + f32::from(i)));
                let there = |p: &V2| ground.clear(self.pos, *p, 0.05, open);
                let mut all: Vec<V2> = (0..own.row).map(place).filter(there).collect();
                if all.is_empty() {
                    // (A wall just ahead: one, as near to it as there is ground.)
                    let near = (0..=20)
                        .rev()
                        .map(|i| self.pos + b.dir * (gap * 0.0375 * i as f32));
                    all.extend(near.into_iter().find(there));
                }
                all
            } else {
                vec![at]
            };
            if own.hauls {
                b.haul = self.hauls(def, b.dir, m);
            }
            let dir = b.dir;
            out.push(Out::Falls { skill, at, dir });
            if let Some(s) = skill {
                self.sets_off(s, (at, dir), &b.marks, m, (ground, open), out);
                if own.gathers.is_some() {
                    let to = self.pos + dir * def.reach();
                    self.shows(s, true, (self.pos, to), def.reach(), None, m, out);
                }
            }
            self.falls(&def.key, at, out);
        }
        if let (Some(from), Some(fell)) = (b.from, b.fell) {
            let t = b.since - fell;
            let from = if own.again > 0.0 { self.pos } else { from };
            // (What comes later, or does nothing by itself, does not land now.)
            let lands = def.damage > 0.0
                && own.later <= 0.0
                && b.over.is_none()
                && (own.gathers.is_none() || t < LANDS);
            let centre = matches!(def.strike, Strike::Blast { .. }) && def.push < 0.0;
            let hits: Vec<(EnemyId, V2)> = m
                .foes
                .iter()
                .filter(|(id, f)| {
                    let r = content.foe(f.snap.kind).map_or(0.4, |d| d.radius);
                    lands
                        && f.can_be_hit()
                        && !b.hit.contains(id)
                        && def.touches(from, b.dir, &b.marks, t, f.pos, r)
                })
                .map(|(id, f)| (*id, f.pos))
                .collect();
            let (dir, me) = (b.dir, self.pos);
            let near = |p: V2, r: f32| lands && def.touches(from, dir, &b.marks, t, p, r);
            self.bursts(m, def.stagger, true, me, near, out);
            for (id, pos) in hits {
                b.hit.push(id);
                if let Some((enemy, cuts)) = self.tied.filter(|t| t.0 == id) {
                    self.tied = (cuts > 1).then_some((enemy, cuts - 1));
                    if self.tied.is_none() {
                        out.push(Out::Send(ClientMsg::Tied { enemy, on: false }));
                    }
                }
                let s = Source {
                    key: def.key.clone(),
                    number: skill.map_or(0, |s| s as u8 + 1),
                    times: own.counts,
                };
                let off = pos - if centre { from } else { self.pos };
                let push = crate::crafts::pushed(off, def.push);
                let damage = def.damage * b.strength;
                self.wound(Some(&s), damage, def.stagger, push, id, pos, out);
            }
            let whole = own.guards.is_none() && t >= def.active || b.since >= b.done(def);
            if let (Some(e), Some(s), false) = (own.ends, skill, b.ended)
                && (whole || b.caught)
            {
                b.ended = true;
                let at = self.pos + b.dir * e.ahead;
                let by = self.source(s);
                self.burst(&by, at, &e, m, out);
                self.shows(s, true, (at, at), e.radius, None, m, out);
            }
        }
        if b.since < b.end(def) {
            self.blow = Some(b);
        } else {
            if skill.is_none() {
                self.link = (b.link + 1) % 3;
                self.chain_left = c.chain_gap;
            }
            // (A lid that has caught nothing is up again sooner.)
            if let (Some(g), Some(s), false) = (own.guards, skill, b.caught) {
                self.cooldowns[s] = (self.cooldowns[s] - self.wait(s) * (1.0 - g.idle)).max(0.0);
            }
            self.begin(HeroAct::Idle);
        }
    }

    /// What our weapon is worth just now.
    pub(crate) fn power(&self) -> f32 {
        self.stats.power * (1.0 + self.boosted(|b| b.power))
    }

    /// The bowl takes this much more, if it can hold it.
    pub(crate) fn charge(&mut self, by: f32) {
        self.bowl = (self.bowl + by * self.stats.bowl).min(self.stats.bowl_max);
    }

    /// Hurts an enemy. `source`: `None` for what a rule does, which sets off no other.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn wound(
        &mut self,
        source: Option<&Source>,
        part: f32,
        stagger: f32,
        push: V2,
        enemy: EnemyId,
        pos: V2,
        out: &mut Vec<Out>,
    ) {
        let crit = self.rng.unit() < self.stats.crit;
        let k = self.rng.range(0.92, 1.08) * if crit { self.kit.crit[1] } else { 1.0 };
        let damage = (self.power() * part * k).round();
        self.deal(source, damage, crit, stagger, push, enemy, pos, out);
        self.remembers(enemy, damage);
        let Some(s) = source else { return };
        let charge = self.kit.pour.charge_hit * s.times;
        self.charge(charge);
        self.fills(self.content.hero.flask.blow * s.times);
        self.hp = (self.hp + self.stats.leech * s.times).min(self.stats.hp);
        self.happens(On::Lands, &s.key, pos, Some(enemy), out);
        if crit {
            self.happens(On::Crits, &s.key, pos, Some(enemy), out);
        }
    }

    /// Says it: to the world, and to whoever shows it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn deal(
        &mut self,
        source: Option<&Source>,
        damage: f32,
        crit: bool,
        stagger: f32,
        push: V2,
        enemy: EnemyId,
        pos: V2,
        out: &mut Vec<Out>,
    ) {
        out.push(Out::Struck {
            enemy,
            pos,
            damage,
            crit,
            skill: source
                .and_then(|s| s.number.checked_sub(1))
                .map(usize::from),
            burns: source.is_none_or(|s| s.key == "ground"),
            light: source.is_some_and(|s| s.times < 0.8),
        });
        out.push(Out::Send(ClientMsg::Hit {
            enemy,
            source: source.map_or(0, |s| s.number),
            damage: damage.min(65_000.0) as u16,
            stagger: stagger.min(255.0) as u8,
            crit,
            dir: Angle::new(push.angle()),
            push: (push.len() * 8.0).min(255.0) as u8,
        }));
    }

    /// It flies from now on.
    pub(crate) fn throws(&mut self, f: Flying) {
        self.thrown += 1;
        let id = self.thrown;
        self.flying.push(Flying { id, ..f });
    }

    /// Our shots and burning ground.
    fn fly(&mut self, dt: f32, m: &Mirror, ground: &Ground, open: Open, out: &mut Vec<Out>) {
        let (c, here) = (self.content.clone(), self.pos);
        let radius = |kind: u8| c.foe(kind).map_or(0.4, |d| d.radius);
        let mut flying = std::mem::take(&mut self.flying);
        flying.retain_mut(|f| {
            let before = f.pos;
            if f.home {
                f.dir = (here - f.pos).unit();
            }
            f.pos += f.dir * (f.speed * dt);
            f.left -= f.speed * dt;
            let mut stopped = false;
            for (id, foe) in m.foes.iter().filter(|f| f.1.can_be_hit()) {
                let near = crate::geom::on_segment(foe.pos, before, f.pos).dist(foe.pos);
                let hits = near < f.size + radius(foe.snap.kind) && !f.hit.contains(id);
                if hits && !stopped {
                    f.hit.push(*id);
                    let push = f.dir * f.push;
                    let by = f.by.clone();
                    self.wound(by.as_ref(), f.damage, f.stagger, push, *id, foe.pos, out);
                    stopped = f.stops;
                }
            }
            let stops = self.shot_stops(m, (before, f.pos), f.size, f.stagger, out);
            let free = !stops && ground.air(f.pos, open) > 0.0;
            if let Some(far) = f.returns.filter(|_| f.left <= 0.0 || !free) {
                // (Twice as far at most: we may have gone on meanwhile.)
                (f.returns, f.home, f.left) = (None, true, far * 2.0);
                f.pos = if free { f.pos } else { before };
                f.hit.clear();
                return true;
            }
            let back = f.home && f.pos.dist(here) < 0.7;
            !stopped && !back && f.left > 0.0 && free
        });
        // (Rules may have sent out new ones.)
        flying.append(&mut self.flying);
        self.flying = flying;
        let mut burning = std::mem::take(&mut self.burning);
        for b in &mut burning {
            b.left -= dt;
            b.next -= dt;
            if b.follows {
                b.pos = here;
            }
            if b.next > 0.0 {
                continue;
            }
            b.next += 0.5;
            let s = Source {
                key: "ground".into(),
                number: b.number,
                times: 0.3,
            };
            for (id, foe) in m.foes.iter().filter(|f| f.1.can_be_hit()) {
                if foe.pos.dist(b.pos) < b.radius + radius(foe.snap.kind) * 0.5 {
                    self.wound(Some(&s), b.damage, 3.0, V2::ZERO, *id, foe.pos, out);
                }
            }
        }
        burning.retain(|b| b.left > 0.0);
        for new in std::mem::replace(&mut self.burning, burning) {
            self.grow(new);
        }
    }

    /// Whatever touches us now.
    fn suffer(&mut self, dt: f32, m: &mut Mirror, ground: &Ground, open: Open, out: &mut Vec<Out>) {
        let c = self.content.clone();
        let now = m.now;
        // (Kind to the player: a little thinner than the body.)
        let (pos, r) = (self.pos, c.hero.radius * 0.7);
        let mut wounds: Vec<(f32, V2)> = Vec::new();
        let mut holds: f32 = 0.0;
        let mut takes = None;
        let mut ties = None;
        let mut evaded = false;
        let safe = self.safe();
        let (guards, mut stopped) = (self.guards(), 0);
        let mercy = self.mercy > 0.0;
        for i in 0..m.threats.len() {
            let t = &m.threats[i];
            let Some(def) = crate::mirror::attack_def(&c, t.kind, t.attack) else {
                continue;
            };
            let since = ((now - f64::from(t.lands)) / 1000.0) as f32;
            if t.spent
                || t.until.is_some_and(|u| now >= f64::from(u))
                || !def.touches(t.from, t.dir, &t.marks, since, pos, r)
            {
                continue;
            }
            // (A dash stops at walls.)
            let dash = matches!(def.strike, Strike::Dash { .. });
            if dash && !ground.clear(t.from, pos, 0.02, open) {
                continue;
            }
            let part = if t.echo { 0.5 } else { 1.0 };
            let damage = m.damage(&c, t.enemy, t.kind, t.attack) * part;
            let away = if dash { t.dir } else { (pos - t.from).unit() };
            // (Drawn near, not past it.)
            let push = away * def.push.max(1.0 - pos.dist(t.from)).min(def.push.abs());
            evaded |= safe;
            // Dodged once is dodged, but for those that go on: they get another try.
            let goes_on = def.active > 0.4;
            m.threats[i].spent = !(safe && goes_on);
            if !safe && guards && damage > 0.0 {
                (stopped, m.threats[i].spent) = (stopped + 1, true);
            } else if !safe && damage > 0.0 {
                holds = holds.max(def.holds);
                ties = ties.or(def.ties.map(|t| (m.threats[i].enemy, t.cuts)));
                if def.takes > 0.0 {
                    takes = Some((m.threats[i].enemy, def.takes));
                }
                wounds.push((damage, push));
            }
        }
        if self.bursts > 0.0 {
            wounds.push((self.stats.hp * self.bursts, V2::ZERO));
            self.bursts = 0.0;
        }
        self.brushed -= dt;
        if self.brushed <= 0.0 {
            let k = m.hits(&c);
            let near = |f: &crate::mirror::FoeView| {
                let (at, o) = m.orbit(&c, f)?;
                let hit = at.dist(pos) < o.size + r;
                hit.then(|| (o.damage * k, (pos - f.pos).unit() * o.push))
            };
            if let Some(w) = m.foes.values().find_map(near) {
                self.brushed = 0.7;
                if safe {
                    evaded = true;
                } else if guards {
                    stopped += 1;
                } else {
                    wounds.push(w);
                }
            }
        }
        for i in 0..m.shots.len() {
            let s = &m.shots[i];
            let near = now >= f64::from(s.at) && s.pos(now).dist(pos) < s.size + r;
            if s.spent || !near {
                continue;
            }
            if safe {
                evaded = true;
                continue;
            }
            if guards {
                stopped += 1;
                m.shots[i].spent = true;
                continue;
            }
            let push = crate::mirror::attack_def(&c, s.kind, s.attack).map_or(0.0, |d| d.push);
            wounds.push((m.damage(&c, s.enemy, s.kind, s.attack), s.dir * push));
            m.shots[i].spent = true;
        }
        let mut burns = 0.0;
        for d in &mut m.dangers {
            let z = &d.zone;
            let from = f64::from(z.at) + f64::from(z.windup);
            let until = from + f64::from(z.life).max(90.0);
            let radius = f32::from(z.radius) / 16.0;
            if now < from.max(d.next) || now > until || V2::from(z.pos).dist(pos) > radius + r * 0.5
            {
                continue;
            }
            d.next = if z.life == 0 { f64::MAX } else { now + 500.0 };
            if safe {
                evaded = true;
            } else if z.life == 0 && guards {
                stopped += 1;
            } else if z.life == 0 {
                wounds.push((f32::from(z.damage), (pos - z.pos.into()).unit()));
            } else {
                burns += f32::from(z.damage);
            }
        }
        self.breath_in -= dt;
        if self.breath_in <= 0.0 {
            let k = m.hits(&c);
            // (Only the worst of several clouds.)
            let clouds = m
                .clouds
                .iter()
                .filter(|c| c.holds(pos, now))
                .map(|c| c.damage);
            let net = m
                .nets(&c)
                .filter(|n| caught(n, pos, r))
                .map(|n| n.2.damage * k);
            let worst = clouds.fold(0.0, f32::max) + net.fold(0.0, f32::max);
            if worst > 0.0 {
                self.breath_in = 0.5;
                if safe {
                    evaded = true;
                } else {
                    burns += worst;
                }
            }
        }
        for f in m
            .flashes
            .iter_mut()
            .filter(|f| !f.spent && now >= f64::from(f.at))
        {
            if f.pos.dist(pos) < f.radius {
                f.spent = true;
                if safe {
                    evaded = true;
                } else if guards {
                    stopped += 1;
                } else {
                    wounds.push((f.damage, (pos - f.pos).unit() * 0.8));
                }
            }
        }
        self.scorch_in -= dt;
        if self.scorch_in <= 0.0 && m.hot(&c, pos) {
            self.scorch_in = 0.5;
            if safe {
                evaded = true;
            } else {
                burns += crate::fire::FIRE_HURTS * m.hits(&c);
            }
        }
        if evaded && !out.contains(&Out::Evaded) {
            out.push(Out::Evaded);
            if self.evades() {
                self.happens(On::Evades, "", self.pos, None, out);
            }
        }
        if stopped > 0 {
            // (Time to lower it again: whoever has caught one blow of three is not struck by the second.)
            self.mercy = CAUGHT;
            self.catches(stopped, m, out);
        }
        // Several at once count as the worst of them.
        let worst = wounds
            .into_iter()
            .filter(|_| !mercy)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let (amount, push) = worst.unwrap_or_default();
        let total = (amount + burns)
            * crate::world::EASES[usize::from(m.ease.min(2))]
            * (1.0 - (self.stats.guard + self.boosted(|b| b.guard)).min(0.8))
            * (1.0 - self.salted(|g| g.guard));
        if total <= 0.0 {
            return;
        }
        let total = total.round().max(1.0);
        self.unhurt = 0.0;
        self.hp -= total;
        out.push(Out::Hurt { amount: total });
        if amount > 0.0 {
            self.mercy = MERCY;
            self.held = self.held.max(holds);
            if let Some((enemy, cuts)) = ties {
                self.tied = Some((enemy, cuts));
                out.push(Out::Send(ClientMsg::Tied { enemy, on: true }));
            }
            if let Some((enemy, part)) = takes {
                let gold = (self.save.gold as f32 * part) as u32;
                self.save.gold -= gold.min(self.save.gold);
                self.save.weighed = self.save.weighed.saturating_add(gold);
                self.bowl = (self.bowl - TITHE).max(0.0);
                out.push(Out::Send(ClientMsg::Tithe { enemy }));
            }
            self.pos = ground.slide(self.pos, push, c.hero.radius, open);
            let charge = c.hero.pour.charge_hurt;
            self.charge(charge);
            self.happens(On::Hurt, "", self.pos, None, out);
            // Light blows don't stop us.
            if amount > self.stats.hp * 0.12 {
                self.lifting = None;
                self.blow = None;
                self.begin(HeroAct::Flinch);
            }
        }
        if !m.friends.is_empty() {
            out.push(Out::Send(ClientMsg::Hurt {
                amount: total as u16,
            }));
        }
        if self.hp <= 0.0 && self.spare && m.ease == crate::GENTLE {
            self.spare = false;
            self.hp = self.stats.hp * 0.3;
            self.mercy = 1.5;
            out.push(Out::Spared);
        }
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.downed = true;
            (self.blow, self.dodging, self.lifting, self.wants) = (None, None, None, None);
            self.begin(HeroAct::Downed);
            let kinds = m.foes.values().filter(|f| !f.is_calm());
            let kinds = kinds.map(|f| f.snap.kind);
            let boss = |k: &u8| self.content.foe(*k).is_some_and(|d| d.is_boss());
            let boss = kinds.into_iter().find(boss);
            self.falls.push((m.area.area, self.pos, boss));
            out.push(Out::Down);
            out.push(Out::Send(ClientMsg::Downed));
        }
    }
}

/// Whether a net goes over somebody.
fn caught(n: &(V2, V2, &crate::content::NetDef), p: V2, r: f32) -> bool {
    crate::geom::on_segment(p, n.0, n.1).dist(p) < n.2.width / 2.0 + r
}

/// What a level, clothes and what was learned make.
pub fn stats(c: &Content, save: &Save) -> Stats {
    let (h, more) = (&c.hero, f32::from(save.sheet.level.max(1) - 1));
    let mut sum: BTreeMap<Stat, f32> = loot::total(&c.loot, &save.worn);
    for (stat, value) in crate::growth::build(c, save).2 {
        *sum.entry(stat).or_insert(0.0) += value;
    }
    let of = |s: Stat| sum.get(&s).copied().unwrap_or(0.0);
    let part = |s: Stat, most: f32| (of(s) / 100.0).min(most);
    let hp = h.hp + h.hp_per_level * more + of(Stat::Health);
    Stats {
        hp: hp * (1.0 + part(Stat::Vigour, 9.0)).max(0.2),
        power: (h.power + h.power_per_level * more + of(Stat::Power))
            * (1.0 + part(Stat::Might, 9.0)),
        guard: part(Stat::Guard, 0.6),
        speed: 1.0 + part(Stat::Speed, 0.35),
        haste: part(Stat::Haste, 0.4),
        crit: h.crit[0] + part(Stat::Crit, 0.6),
        bowl: 1.0 + part(Stat::Bowl, 1.5),
        leech: of(Stat::Leech),
        bowl_max: 100.0 * (1.0 + part(Stat::Throat, 1.0)),
        greed: 1.0 + part(Stat::Greed, 9.0),
    }
}
