//! The data files (`godot/data/*.json`, described in docs/CONTENT.md), built into the program so
//! that a server and a client of the same version always agree.

use std::collections::BTreeMap;
use std::sync::Arc;

use knell_protocol::{Act, EnemyId};
use serde::{Deserialize, Serialize};

use crate::breaks::{self, BreaksDef, Thing};
pub use crate::cloud::CloudDef;
use crate::fire::Stubble;
use crate::geom::{Shape, V2, mix};
use crate::ground::Ground;
pub use crate::growth::*;
pub use crate::tide::{FlatDef, RaftDef, TideDef, Waters};

const FILES: [&str; 33] = [
    include_str!("../../../godot/data/foes.json"),
    include_str!("../../../godot/data/hero.json"),
    include_str!("../../../godot/data/loot.json"),
    include_str!("../../../godot/data/growth.json"),
    include_str!("../../../godot/data/lych_lane.json"),
    include_str!("../../../godot/data/gatehouse.json"),
    include_str!("../../../godot/data/almonry.json"),
    include_str!("../../../godot/data/graveyard.json"),
    include_str!("../../../godot/data/cloister.json"),
    include_str!("../../../godot/data/scriptorium.json"),
    include_str!("../../../godot/data/undercroft.json"),
    include_str!("../../../godot/data/high_table.json"),
    include_str!("../../../godot/data/drove_road.json"),
    include_str!("../../../godot/data/rowan_inn.json"),
    include_str!("../../../godot/data/root_cellar.json"),
    include_str!("../../../godot/data/orchards.json"),
    include_str!("../../../godot/data/mill_brook.json"),
    include_str!("../../../godot/data/rowanfall.json"),
    include_str!("../../../godot/data/hollow_elm.json"),
    include_str!("../../../godot/data/rookery.json"),
    include_str!("../../../godot/data/tithe_barn.json"),
    include_str!("../../../godot/data/threshing_hill.json"),
    include_str!("../../../godot/data/dunes.json"),
    include_str!("../../../godot/data/lightship.json"),
    include_str!("../../../godot/data/saltmere.json"),
    include_str!("../../../godot/data/salt_pans.json"),
    include_str!("../../../godot/data/captains_cabin.json"),
    include_str!("../../../godot/data/wreck_field.json"),
    include_str!("../../../godot/data/school.json"),
    include_str!("../../../godot/data/drowned_village.json"),
    include_str!("../../../godot/data/sea_wall.json"),
    include_str!("../../../godot/data/bell_chapel.json"),
    include_str!("../../../godot/data/glasshouse.json"),
];

/// All that is said and read in an act. A key of it is written `act1/osk_meets`.
const TEXTS: [(&str, &str); 3] = [
    ("act1", include_str!("../../../godot/text/act1.json")),
    ("act2", include_str!("../../../godot/text/act2.json")),
    ("act3", include_str!("../../../godot/text/act3.json")),
];

/// What the things are like that break.
const BREAKS: &str = include_str!("../../../godot/data/breaks.json");

#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("{0} cannot be read: {1}")]
    Json(&'static str, serde_json::Error),
    #[error("{0}")]
    Wrong(String),
}

#[derive(Debug)]
pub struct Content {
    /// By key: `act1/osk_meets`.
    pub texts: BTreeMap<String, Said>,
    pub foes: Vec<FoeDef>,
    pub hero: HeroDef,
    pub loot: LootDef,
    pub growth: GrowthDef,
    pub breaks: BreaksDef,
    pub areas: Vec<Area>,
    /// The same on both sides, or they can't play together.
    pub hash: u32,
}

#[derive(Debug)]
pub struct Area {
    pub def: AreaDef,
    pub ground: Ground,
    pub stubble: Stubble,
    pub waters: Waters,
    /// What breaks here, in the order of the props.
    pub things: Vec<Thing>,
}

fn one() -> f32 {
    1.0
}

// ---- Enemies -------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoeDef {
    pub id: u8,
    pub key: String,
    pub name: String,
    /// The part of the campaign it belongs to.
    #[serde(default = "one_act")]
    pub act: u8,
    /// For people who read this; what it does is in `mind` and `attacks`.
    pub role: String,
    pub radius: f32,
    pub hp: f32,
    /// Takes most of each blow until it has burst.
    #[serde(default)]
    pub armour: f32,
    /// So much stagger at once throws it off balance.
    pub poise: f32,
    /// m/s
    pub speed: f32,
    /// Radians a second.
    pub turn: f32,
    /// How little it is pushed around.
    #[serde(default = "one")]
    pub weight: f32,
    pub xp: f32,
    /// Chance to drop something, for each player.
    pub loot: f32,
    pub sight: f32,
    pub mind: Vec<Mind>,
    pub attacks: Vec<AttackDef>,
    /// Walls and water are nothing to it.
    #[serde(default)]
    pub flies: bool,
    /// Only walls and other solid things stop it, no water and no railing.
    #[serde(default)]
    pub leaps: bool,
    /// Water carries it nowhere; it is much faster in it.
    #[serde(default)]
    pub swims: bool,
    /// Belongs to the place or to another enemy: nobody has to kill it to get on. Never moves if its
    /// speed is 0.
    #[serde(default)]
    pub thing: bool,
    /// What it leaves instead of dying.
    pub stump: Option<Stump>,
    /// The attack it does when it dies.
    pub last: Option<String>,
    /// While one it has called lives, blows do only this part of their damage; when the last is
    /// gone it is off balance.
    pub warded: Option<f32>,
    /// A hole in the ground: blows do nothing, but whoever stands in it for so long closes it, and
    /// so does a Pouring.
    #[serde(default)]
    pub closes: f32,
    /// Something that goes round it all the time while it is on its feet.
    pub orbit: Option<OrbitDef>,
    /// While so many of its kind sing in its group, nobody of them dies.
    #[serde(default)]
    pub choir: u8,
    /// Beats time for its group (`beat.rs`).
    pub beat: Option<BeatDef>,
    /// Leaves a relic for everybody, for certain.
    #[serde(default)]
    pub relic: bool,
    /// Whom it sees grows a crust ([`GazeDef`]).
    pub gaze: Option<GazeDef>,
    /// Hangs over the water while it is high, out of reach. A Pouring brings it down.
    #[serde(default)]
    pub aloft: bool,
    /// Always below: nothing reaches it but when it is off balance.
    #[serde(default)]
    pub below: bool,
    /// At the highest water it goes somewhere else, at most so far from where it began.
    #[serde(default)]
    pub moves: f32,
    /// It does not go into the water; if that comes to it, it is off balance for so many seconds.
    #[serde(default)]
    pub soaks: f32,
    /// After so many attacks it lies there for so many seconds.
    pub tires: Option<(u8, f32)>,
    /// It weighs what it takes from those it strikes ([`AttackDef::takes`]). When its scales are full
    /// it does this attack: it counts. A good blow or a Pouring meanwhile, and everything spills.
    pub counts: Option<String>,
    /// Its armour is arms, made of those who fall beside it.
    pub arms: Option<ArmsDef>,
    /// It strikes at nobody, but runs away from whatever frightens it.
    pub startles: Option<StartleDef>,
    /// Holds a net together with another of its kind.
    pub net: Option<NetDef>,
    /// Belongs to the players: nobody can hurt it, and it hurts nobody.
    #[serde(default)]
    pub friend: bool,
    /// The ebb throws it off balance for so long if it is not on stone.
    #[serde(default)]
    pub strands: f32,
    /// It can be set on fire. (Others are only hurt by it.)
    pub tinder: Option<Tinder>,
    /// What becomes of it off balance, if that is more than usual.
    pub fall: Option<Fall>,
    /// Bosses have them.
    #[serde(default)]
    pub phases: Vec<Phase>,
    /// What is made of a boss on the screen: every boss has it, and nobody else.
    pub fame: Option<Fame>,
}

/// How a boss is announced, and what is said when it changes and falls.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fame {
    /// Stands under the name.
    pub title: String,
    /// Holds one of the cups, and has a piece of its own. The others are lesser bosses.
    pub cup: bool,
    /// A lesser one with a piece of its own all the same: its name in the audio manifest.
    pub piece: Option<String>,
    /// The large line and the small one.
    pub fall: [String; 2],
    /// One for each phase after the first.
    pub changes: Vec<Change>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub line: String,
    /// A name of the audio manifest.
    pub sound: String,
}

impl FoeDef {
    pub fn is_boss(&self) -> bool {
        !self.phases.is_empty()
    }

    /// Holds one of the cups.
    pub fn has_cup(&self) -> bool {
        self.fame.as_ref().is_some_and(|f| f.cup)
    }

    /// What the check of the content says about its fame, if something is missing.
    fn unsung(&self) -> Option<&'static str> {
        let Some(f) = &self.fame else {
            return self.is_boss().then_some("a boss without fame");
        };
        if self.phases.len() != f.changes.len() + 1 {
            return Some("fame: one change for each phase after the first");
        }
        let changes = f.changes.iter().flat_map(|c| [&c.line, &c.sound]);
        let mut all = f.fall.iter().chain([&f.title]).chain(changes);
        all.any(|s| s.trim().is_empty())
            .then_some("fame: an empty text")
    }

    pub fn attack(&self, i: usize) -> &AttackDef {
        &self.attacks[i.min(self.attacks.len() - 1)]
    }
}

/// Seconds from letter to letter.
pub const LETTER: f32 = 0.2;

/// Close to it one is safe, and farther away.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrbitDef {
    pub radius: f32,
    pub size: f32,
    /// Seconds for one turn.
    pub secs: f32,
    pub damage: f32,
    pub push: f32,
}

/// All blows of its group land on the beat.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeatDef {
    /// From beat to beat, by the clock of the world.
    pub secs: f32,
    /// The attacks that are the sign for a beat, one after the other; each lands on its beat. A call
    /// that has nobody left to call is left out, for the first of them.
    pub signs: Vec<String>,
    /// Seconds of silence after a Pouring into the sign, and the part of their health the others lose.
    pub hushed: f32,
    pub part: f32,
}

/// A Pouring, a fire or somebody who drives it (`Strike::Drive`) makes it do its `attack` straight away
/// from there: the same for friend and foe.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartleDef {
    pub attack: String,
    /// It hears a Pouring from so far, and is afraid of a fire as near as this.
    pub hears: f32,
    pub fire: f32,
}

/// Each arm is an equal part of its armour. Attacks use them up ([`AttackDef::arms`]).
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmsDef {
    pub most: u8,
    /// So many at the beginning.
    pub first: u8,
    /// Whoever falls within this distance becomes one.
    pub radius: f32,
    /// Without any it runs away, so many times as fast, for so many seconds at least, and blows do
    /// so many times their damage.
    pub speed: f32,
    pub secs: f32,
    pub times: f32,
}

impl ArmsDef {
    /// How many that are.
    pub fn count(&self, armour: f32, most: f32) -> u8 {
        let one = most / f32::from(self.most.max(1));
        (armour / one - 0.02).ceil().max(0.0) as u8
    }
}

impl OrbitDef {
    /// Whether it goes round somebody who does this.
    pub fn goes(act: Act) -> bool {
        !matches!(act, Act::Idle | Act::Stagger | Act::Rise | Act::Hidden)
    }

    /// Where it is, by the clock of the world (ms): the same for all who look.
    pub fn angle(&self, now: f64, id: EnemyId) -> f32 {
        let part = (now / 1000.0 / f64::from(self.secs) + f64::from(id.0) * 0.37) % 1.0;
        part as f32 * std::f32::consts::TAU
    }
}

/// How something burns: so many seconds and that is its end, `speed` times as fast meanwhile.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tinder {
    pub secs: f32,
    pub speed: f32,
}

/// It lies there for so long, and blows do so many times their damage.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fall {
    pub secs: f32,
    pub times: f32,
}

/// This kind, which becomes again what it was after so many seconds, with this part of its health,
/// unless it is killed as well.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stump {
    pub foe: u8,
    pub secs: f32,
    pub health: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetDef {
    /// Longer than this it tears nobody.
    pub length: f32,
    pub width: f32,
    /// Every half second. One is slow in it.
    pub damage: f32,
}

/// One habit. An enemy has several; each adds to what it does (`mind.rs`). Everybody goes after
/// the target when it is their turn to attack.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Mind {
    /// Waits for its turn at this distance, walking around the target.
    Circle { radius: f32, speed: f32 },
    /// Never comes closer than `min` by itself, and shoots from up to `max`.
    Keep { min: f32, max: f32 },
    /// Goes around to the target's back.
    Flank {},
    /// Faster for each of its kind nearby.
    Pack { each: f32, most: f32 },
    /// Goes under the ground when it has not attacked for `again` seconds, and comes up beside the
    /// target.
    Burrow {
        again: f32,
        speed: f32,
        #[serde(default)]
        sand: bool,
    },
    /// Blows from the front, within so many degrees, do only `through` of their damage while it is
    /// not attacking or off balance.
    Guard { degrees: f32, through: f32 },
    /// Stays with the others, on their far side from the target.
    Tend { behind: f32 },
    /// Never farther than this from where it began.
    Stay { radius: f32 },
    /// Goes behind the one of its kind before it, until it is near the target.
    File { gap: f32 },
    /// Stands like a thing of the place until somebody comes as near as this, or hits it. Does so
    /// again when nobody has been near for `again` seconds.
    Pose { near: f32, again: f32 },
    /// Sees only who moves: attacks nobody who stands still.
    Heed {},
    /// Does the target's steps mirrored, and attacks only as an answer to a blow of theirs from
    /// within `near`.
    Twin { near: f32 },
    /// Stays at the walls, whatever happens.
    Hug {},
    /// Does not leave the water. On dry ground it lies there.
    Water {},
    /// Two of them, one on each side of the target and `apart` from each other, sweep a net over it.
    Pair { apart: f32 },
    /// Grows harder with everybody who dies within `radius`; after `most` of them it bursts (its
    /// first attack that has the mark `ends`).
    Feed { radius: f32, most: u8 },
    /// Rides on another, who is quicker and heals; looks for the next one when that has died.
    Ride { reach: f32 },
    /// Walks about without any aim.
    Potter {},
    /// Strikes nobody: runs to the next pack that is not awake and makes a noise there (its attack `alarm`). When
    /// there is none it only keeps away.
    Runs {},
    /// Sits in a boat that is not there any more: eight in two rows (`crew.rs`).
    Row {},
    /// Always about to fall: one step to where it wants, two somewhere else.
    Reel {},
    /// Stands on a post of the area (`AreaDef::perches`), looks where the wind blows, and hops to
    /// another one within `radius` when it has lost this part of its health there.
    Perch { radius: f32, hurt: f32 },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    /// Begins when health falls below this part.
    pub below: f32,
    /// Keys of the attacks it uses.
    pub attacks: Vec<String>,
    #[serde(default = "one")]
    pub speed: f32,
    /// Time between attacks, compared with the first phase.
    #[serde(default = "one")]
    pub pause: f32,
    /// Armour it gets back at the beginning, as part of its full armour.
    #[serde(default)]
    pub armour: f32,
    /// The first attack of the phase.
    pub first: Option<String>,
    /// It burns from now on, which does it no harm.
    #[serde(default)]
    pub lit: bool,
}

/// An attack of an enemy, or a blow or skill of the hero.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttackDef {
    pub key: String,
    #[serde(default)]
    pub name: String,
    pub strike: Strike,
    /// An enemy begins it from so far away.
    #[serde(default)]
    pub range: [f32; 2],
    /// Seconds from the announcement to the blow.
    pub windup: f32,
    /// How long it goes on (dashes, waves).
    #[serde(default = "short")]
    pub active: f32,
    pub recover: f32,
    #[serde(default)]
    pub cooldown: f32,
    /// Enemies: health it costs at level 1. Hero: part of the weapon's power.
    #[serde(default)]
    pub damage: f32,
    /// Hero only: how much it puts an enemy off balance.
    #[serde(default)]
    pub stagger: f32,
    /// Metres it pushes.
    #[serde(default)]
    pub push: f32,
    /// Metres the attacker steps forward.
    #[serde(default)]
    pub step: f32,
    /// What it takes from the attention of its target (`mind.rs`). 0: may always be used.
    #[serde(default)]
    pub near: u8,
    #[serde(default)]
    pub far: u8,
    #[serde(default = "one")]
    pub weight: f32,
    /// Goes on without a pause into the attack with this key.
    pub then: Option<String>,
    /// Blows alone don't interrupt it, only a Pouring.
    #[serde(default)]
    pub firm: bool,
    /// Danger that stays where it came down (a dash: all along its way).
    pub leaves: Option<Leaves>,
    /// Only while it burns (`true`) or does not.
    pub lit: Option<bool>,
    /// It hurts whoever of its own side is there as well, so many times as much.
    #[serde(default)]
    pub foes: f32,
    /// It is the end of the attacker, too.
    #[serde(default)]
    pub ends: bool,
    /// A dash that runs into something solid: off balance for so long, and the armour is gone.
    pub crash: Option<f32>,
    /// A dash that tears up a furrow of this width.
    pub ploughs: Option<f32>,
    /// A dash that crosses an older furrow: off balance for so long.
    pub trips: Option<f32>,
    /// Whoever is hit hangs on a rope.
    pub ties: Option<TieDef>,
    /// Only while somebody hangs on its rope.
    #[serde(default)]
    pub tied: bool,
    /// Whoever is hit is held for so long. A dodge frees.
    #[serde(default)]
    pub holds: f32,
    /// Throws enemies near it off balance for so long, too.
    #[serde(default)]
    pub downs: f32,
    /// Only at high (`true`) or low water.
    pub water: Option<bool>,
    /// Whoever stands at the last of its places when that is written stops it.
    #[serde(default)]
    pub wiped: bool,
    /// Arms it costs, or gives (negative), and how many it needs. One that gives some is only done
    /// without any.
    #[serde(default)]
    pub arms: i8,
    #[serde(default)]
    pub needs: u8,
    /// While it is announced, blows put off balance so many times as much.
    #[serde(default = "one")]
    pub soft: f32,
    /// The part of their gold that whoever is hit loses for now.
    #[serde(default)]
    pub takes: f32,
    /// Only while some of those it has called live (`true`), or none.
    pub ward: Option<bool>,
    /// It flies with the wind (`Run::gale`), whoever is there.
    #[serde(default)]
    pub wind: bool,
    /// So many degrees it may miss its aim, to both sides together. (Announced as it comes.)
    #[serde(default)]
    pub wild: f32,
    /// A cloud goes out from where it comes down.
    pub cloud: Option<CloudDef>,
    /// Hero only: times it can be used more before it has to recover.
    #[serde(default)]
    pub charges: u8,
    /// Hero only: what a skill does besides its blow.
    #[serde(default)]
    pub own: crate::skills::Own,
}

fn short() -> f32 {
    0.12
}

/// Neither gets farther than `length` metres from the other: whoever walks is held, but a dodge
/// drags the enemy along. So many blows on it cut the rope.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TieDef {
    pub length: f32,
    pub secs: f32,
    pub cuts: u8,
}

/// Whoever is in sight within `reach` gets a layer of salt each `secs` seconds. Each makes slower
/// and harder to hurt, by this part. With the last of `most` it bursts, for this part of their
/// health. Water washes it off; out of sight it crumbles, one a second.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GazeDef {
    pub reach: f32,
    pub secs: f32,
    pub slow: f32,
    pub guard: f32,
    pub most: u8,
    pub bursts: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leaves {
    pub radius: f32,
    pub secs: f32,
    /// Every half second.
    #[serde(default)]
    pub damage: f32,
    /// One slides on it.
    #[serde(default)]
    pub slick: bool,
    /// What can burn there does.
    #[serde(default)]
    pub fire: bool,
}

/// The shape of an attack. From `from`, in direction `dir`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Strike {
    Arc {
        reach: f32,
        degrees: f32,
    },
    /// The attacker itself moves along this line while the attack is active.
    Dash {
        length: f32,
        width: f32,
    },
    /// A line that is hit all at once.
    Lane {
        length: f32,
        width: f32,
    },
    /// Comes down at one or more places.
    Blast {
        radius: f32,
        at: Where,
        #[serde(default)]
        marks: u8,
        #[serde(default)]
        spread: f32,
    },
    /// Everything between the two distances.
    Ring {
        inner: f32,
        radius: f32,
    },
    /// A ring that grows from the attacker to `radius` while the attack is active.
    Wave {
        radius: f32,
        width: f32,
    },
    Shots {
        count: u8,
        degrees: f32,
        speed: f32,
        size: f32,
        reach: f32,
    },
    /// Heals this part of the health of other enemies, and hurries them for some seconds.
    Aura {
        radius: f32,
        heal: f32,
        haste: f32,
    },
    /// Calls others: out of the ground, or into the air if they fly. They are its own, and end with
    /// it. Not if it has `most` already.
    Call {
        foe: CallKey,
        count: u8,
        radius: f32,
        #[serde(default = "eight")]
        most: u8,
        #[serde(default)]
        places: Vec<V2>,
        /// They come from things of this kind (`PropDef::mesh`) that stand near, if there are any.
        #[serde(default)]
        stalls: String,
        /// They are not its own: they stay when it is gone.
        #[serde(default)]
        stays: bool,
    },
    /// Those it has called do this attack now, towards it.
    Order {
        attack: String,
    },
    /// Like the hand of a clock, over so many degrees while it is active (negative: the other way).
    Sweep {
        reach: f32,
        width: f32,
        degrees: f32,
    },
    /// Calls the water: high or low.
    Water {
        high: bool,
    },
    /// Roots of the area that only grow when they are called do so.
    Roots {},
    /// Wakes every group within this distance.
    Alarm {
        radius: f32,
    },
    /// The sign for the others to strike (`BeatDef`).
    Beat {},
    /// Frightens those within this distance who can be frightened ([`StartleDef`]).
    Drive {
        radius: f32,
    },
    /// The wind turns by a quarter, towards the target.
    Turn {},
    /// Opens a sluice: the pool where the target stands, or the nearest to it, fills.
    Sluice {},
}

fn eight() -> u8 {
    8
}

/// Index of an enemy kind, by `id`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct CallKey(pub u8);

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Where {
    /// So many metres ahead.
    Ahead(f32),
    /// Where the target is (hero: where the player aims).
    Target,
    /// `marks` places around the attacker, the first one at the target.
    Around,
    /// `marks` places in a row through the target, `spread` apart, written one after the other
    /// ([`LETTER`]).
    Line,
}

impl AttackDef {
    /// Whether it touches a body of radius `r` at `p`, `t` seconds after the blow began. For
    /// everything but shots, auras and calls.
    pub fn touches(&self, from: V2, dir: V2, marks: &[V2], t: f32, p: V2, r: f32) -> bool {
        if t < 0.0 || t > self.active {
            return false;
        }
        let d = p - from;
        let part = (t / self.active.max(0.01)).clamp(0.0, 1.0);
        match self.strike {
            Strike::Arc { reach, degrees } => {
                let near = d.len() < r + 0.3;
                let off = crate::geom::turn(dir.angle(), d.angle()).abs();
                // (The body's own width counts at the sides.)
                let half = (degrees.to_radians() / 2.0) + (r / d.len().max(0.3)).min(0.6);
                d.len() < reach + r && (near || off < half)
            }
            Strike::Dash { length, width } => {
                let along = d.dot(dir);
                let front = length * part;
                along > front - 1.2 - r
                    && along < front + 0.6 + r
                    && d.cross(dir).abs() < width / 2.0 + r
            }
            Strike::Blast { radius, .. } => marks.iter().any(|m| m.dist(p) < radius + r * 0.5),
            Strike::Ring { inner, radius } => d.len() > inner - r * 0.5 && d.len() < radius + r,
            Strike::Wave { radius, width } => {
                (d.len() - radius * part).abs() < width / 2.0 + r * 0.5
            }
            Strike::Lane { length, width } => {
                let along = d.dot(dir);
                along > -r && along < length + r && d.cross(dir).abs() < width / 2.0 + r
            }
            Strike::Sweep {
                reach,
                width,
                degrees,
            } => {
                // (`dir` is where it begins.)
                let hand = V2::from_angle(dir.angle() + (degrees * part).to_radians());
                let along = d.dot(hand);
                along > -r && along < reach + r && d.cross(hand).abs() < width / 2.0 + r
            }
            Strike::Water { .. }
            | Strike::Roots {}
            | Strike::Alarm { .. }
            | Strike::Beat {}
            | Strike::Drive { .. }
            | Strike::Turn {}
            | Strike::Sluice {}
            | Strike::Shots { .. }
            | Strike::Aura { .. }
            | Strike::Call { .. }
            | Strike::Order { .. } => false,
        }
    }
}

// ---- The hero ------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroDef {
    pub radius: f32,
    pub speed: f32,
    pub hp: f32,
    pub hp_per_level: f32,
    pub power: f32,
    pub power_per_level: f32,
    /// Chance of a critical blow, and what it multiplies.
    pub crit: [f32; 2],
    pub dodge: Dodge,
    /// The basic attack: one after the other.
    pub chain: Vec<AttackDef>,
    /// So long after a blow the next one still belongs to the chain.
    pub chain_gap: f32,
    /// All there are to choose from.
    #[serde(rename = "skills")]
    pub pool: Vec<crate::skills::SkillDef>,
    /// Those in the four slots, as they are with their variants, the tree and what is worn. Only in the kit of a hero.
    #[serde(skip)]
    pub skills: Vec<AttackDef>,
    pub pour: PourDef,
    /// Seconds beside a friend until they are up.
    pub lift: f32,
    /// How fast that is with one, two or three who help.
    pub lift_many: [f32; 3],
    /// So long after the last help it stays as it is; then it goes back as fast as one fills it.
    pub lift_grace: f32,
    /// Part of the health one gets up with.
    pub lifted_hp: f32,
    /// Seconds without a wound until health comes back by itself, how much of it each second, and up to
    /// which part. (At a waystone and where nobody fights: all of it.)
    pub mend: [f32; 3],
    pub flask: crate::flask::FlaskDef,
    pub xp: Xp,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dodge {
    pub length: f32,
    pub secs: f32,
    /// Nothing hits for so long from its beginning.
    pub safe: f32,
    pub cooldown: f32,
}

impl Dodge {
    /// How much of its way is done `t` seconds after it began: fast at first, and slower towards
    /// the end.
    pub fn part(&self, t: f32) -> f32 {
        let k = (t / self.secs).clamp(0.0, 1.0);
        k * (1.6 - 0.6 * k)
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PourDef {
    pub radius: f32,
    pub damage: f32,
    /// Armour it takes away.
    pub crack: f32,
    /// Two pourings within so many seconds and metres are a Feast.
    pub feast_secs: f32,
    pub feast_apart: f32,
    pub feast_radius: f32,
    /// What a Feast does compared with a Pouring.
    pub feast_times: f32,
    /// Charge of the bowl for each blow that lands, and for each blow taken. Full at 100.
    pub charge_hit: f32,
    pub charge_hurt: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Xp {
    /// From level 1 to 2; each further level takes `grow` times as much.
    pub first: f32,
    pub grow: f32,
    pub most_level: u8,
    pub long: LongXp,
}

/// Experience in the long campaign: about one level for each map, whatever one leaves out or
/// clears twice.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LongXp {
    /// For one level, times what a level makes of enemies ([`level_times`]).
    pub each: f32,
    /// The first levels take only this part of it.
    pub early: Vec<f32>,
    /// What enemies grow beyond that.
    pub foes: Beyond,
    /// What counts of it for whoever is so many levels above the place: 0, 1, 2 and so on.
    pub above: Vec<f32>,
    /// For whoever is below it.
    pub below: f32,
}

/// By level 4 there is something in every slot. What one wears and has learned grows a little faster
/// than [`level_times`] from then on, and enemies with it: by so much with each level after `from`.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beyond {
    pub from: u8,
    pub damage: f32,
    pub health: f32,
}

impl LongXp {
    /// What it takes to get from this level to the next.
    pub fn needed(&self, level: u8) -> f32 {
        let part = self
            .early
            .get(usize::from(level.max(1)) - 1)
            .unwrap_or(&1.0);
        self.each * level_times(level) * part
    }

    /// The part that counts for somebody of `level` in a place of level `place`.
    pub fn part(&self, level: u8, place: u8) -> f32 {
        if level < place {
            return self.below;
        }
        let last = self.above.len().saturating_sub(1);
        self.above
            .get(usize::from(level - place).min(last))
            .copied()
            .unwrap_or(0.0)
    }
}

// ---- Loot ----------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LootDef {
    pub bases: Vec<BaseDef>,
    pub rarities: Vec<RarityDef>,
    pub affixes: Vec<AffixDef>,
    pub relics: Vec<RelicDef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Weapon,
    Hood,
    Coat,
    Gloves,
    Boots,
    Charm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stat {
    /// Points of weapon power.
    Power,
    /// Percent more weapon power.
    Might,
    Health,
    /// Percent less damage taken; all pieces together at most 60.
    Guard,
    /// Percent.
    Speed,
    /// Percent shorter cooldowns, together at most 40.
    Haste,
    /// Percent.
    Crit,
    /// Percent more charge for the bowl.
    Bowl,
    /// Health for each blow that lands.
    Leech,
    /// Percent more health.
    Vigour,
    /// Percent more gold.
    Greed,
    /// How much more than one Pouring the bowl can hold, in percent.
    Throat,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaseDef {
    pub id: u8,
    pub key: String,
    pub name: String,
    pub slot: Slot,
    /// Not found below this level.
    #[serde(default)]
    pub from_level: u8,
    pub stat: Stat,
    /// Its value at level 1, and how much of that each level adds.
    pub value: f32,
    pub grow: f32,
    /// A small rule of its own (charms), and how it is said.
    #[serde(default)]
    pub effects: Vec<crate::growth::Effect>,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RarityDef {
    pub key: String,
    pub name: String,
    pub weight: f32,
    pub affixes: [u8; 2],
    /// What the value of the base is multiplied with.
    pub times: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AffixDef {
    pub id: u8,
    pub key: String,
    /// "of ..." or a word before the name.
    pub name: String,
    pub stat: Stat,
    pub range: [f32; 2],
    /// Part of the value that each level adds.
    #[serde(default)]
    pub grow: f32,
    /// Where it can be. Empty: everywhere.
    #[serde(default)]
    pub slots: Vec<Slot>,
    #[serde(default = "one")]
    pub weight: f32,
}

// ---- Areas ---------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AreaDef {
    pub id: u8,
    pub key: String,
    pub name: String,
    /// Stands under the name when one comes there.
    #[serde(default)]
    pub line: String,
    #[serde(default = "one_act")]
    pub act: u8,
    pub level: u8,
    /// A side place: it lies before the one it is entered from in the order of the areas, and is no
    /// step of the act ([`crate::Mirror::behind`]).
    #[serde(default)]
    pub side: bool,
    /// How hard its enemies and dangers hit, compared with others of their level. (What one wears
    /// grows faster than they do: the map tool measures it.)
    #[serde(default = "one")]
    pub danger: f32,
    /// How much they stand, compared with others of their level. (Those who play strike harder with
    /// each act than their level says.)
    #[serde(default = "one")]
    pub sturdy: f32,
    /// Kinds that want an answer: with three players or more one of them comes with each wave that
    /// has none, instead of only more of the same.
    #[serde(default)]
    pub helpers: Vec<String>,
    pub start: V2,
    /// Ground: the union of these.
    pub walk: Vec<Shape>,
    /// Without these.
    #[serde(default)]
    pub block: Vec<Shape>,
    /// Stops feet, but no shots and no eyes. No walls stand at its edge. Fords are gaps in it.
    #[serde(default)]
    pub water: Vec<Shape>,
    /// Places where a flame burns that sets off spores.
    #[serde(default)]
    pub flames: Vec<V2>,
    /// Stops feet, but no shots and no eyes: a railing.
    #[serde(default)]
    pub rails: Vec<Shape>,
    /// Posts to sit on (`Mind::Perch`): they stop feet as well.
    #[serde(default)]
    pub perches: Vec<V2>,
    pub tide: Option<TideDef>,
    /// What the tide comes over.
    #[serde(default)]
    pub flats: Vec<FlatDef>,
    #[serde(default)]
    pub rafts: Vec<RaftDef>,
    /// Passages that grow shut and can be cut open.
    #[serde(default)]
    pub roots: Vec<RootDef>,
    #[serde(default)]
    pub events: Vec<EventDef>,
    /// Things to find, at most 128.
    #[serde(default)]
    pub finds: Vec<FindDef>,
    /// What grows on the ground.
    #[serde(default)]
    pub patches: Vec<PatchDef>,
    /// Places one can come back to.
    #[serde(default)]
    pub waypoints: Vec<WayDef>,
    /// What stands around. The picture is built from the same list (`tools/artgen/area.py`).
    #[serde(default)]
    pub props: Vec<PropDef>,
    /// Walls that come down on whoever passes.
    #[serde(default)]
    pub topples: Vec<ToppleDef>,
    #[serde(default)]
    pub people: Vec<PersonDef>,
    #[serde(default)]
    pub hums: Vec<HumDef>,
    #[serde(default)]
    pub gates: Vec<GateDef>,
    pub groups: Vec<GroupDef>,
    #[serde(default)]
    pub exits: Vec<ExitDef>,
    #[serde(default)]
    pub hazards: Vec<HazardDef>,
}

impl AreaDef {
    fn ways(&self) -> impl Iterator<Item = &Vec<String>> {
        self.waypoints.iter().map(|w| &w.after)
    }

    /// Index of an event, by key.
    pub fn event(&self, key: &str) -> Option<usize> {
        self.events.iter().position(|e| e.key == key)
    }

    /// Whether some gate here waits for this.
    pub fn opens_gate(&self, e: &EventDef) -> bool {
        let mut all = self.gates.iter().flat_map(|g| &g.after);
        all.any(|k| answer(k).0 == e.key)
    }

    /// The steps of the story without which one gets no further than this area.
    pub fn steps_on(&self) -> impl Iterator<Item = &EventDef> {
        let out = |e: &EventDef| {
            let mut all = self.exits.iter().flat_map(|x| &x.after);
            all.any(|k| answer(k).0 == e.key)
        };
        let main = self.events.iter().filter(|e| e.story && !e.side);
        main.filter(move |e| self.opens_gate(e) || out(e))
    }
}

/// Somebody who is there and talks. The world knows nothing of them: they are in nobody's way, and
/// nothing depends on them (`Mirror::people`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonDef {
    /// The kind of figure. Of several of the same kind only the nearest is there.
    pub who: String,
    pub at: V2,
    /// Degrees.
    #[serde(default)]
    pub yaw: f32,
    /// There after these, until one of those: groups or events of this area, or `area/event`; with
    /// `=2` behind it, if the second answer was given there.
    #[serde(default)]
    pub after: Vec<String>,
    #[serde(default)]
    pub until: Vec<String>,
    /// Only as long as this act is not in the release.
    pub before: Option<u8>,
    /// What there is to do with them: `smith`, `stash`.
    #[serde(default)]
    pub does: String,
    /// They say the last of these that is due.
    pub says: Vec<SayDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SayDef {
    pub text: String,
    /// What to press, as a text with `{pour}` and the like in it.
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub after: Vec<String>,
    /// Only when we have been struck down here and got up again.
    #[serde(default)]
    pub fallen: bool,
}

/// Something said or read, and by whom (nobody: a thing, or what one sees).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    pub who: String,
    pub text: String,
}

/// `book=2`: the event, and which answer it is about.
pub(crate) fn answer(key: &str) -> (&str, Option<u8>) {
    match key.split_once('=') {
        Some((k, n)) => (k, n.parse().ok()),
        None => (key, None),
    }
}

/// Fills the bowls of all who are near.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumDef {
    pub at: V2,
    pub radius: f32,
    /// Parts of a hundred each second.
    pub charge: f32,
    /// Until one of these is done.
    #[serde(default)]
    pub until: Vec<String>,
}

/// A thing on the ground, and the round (or long) place it takes there.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropDef {
    /// The model. Only the view knows what it looks like.
    pub mesh: String,
    pub at: V2,
    /// Degrees.
    #[serde(default)]
    pub yaw: f32,
    #[serde(default = "one")]
    pub scale: f32,
    /// Radius of the place it takes.
    pub r: f32,
    /// It goes on for so far, seen from the thing itself; with `mid` just as far to the other side.
    #[serde(default)]
    pub to: V2,
    #[serde(default)]
    pub mid: bool,
    /// It breaks, and is of this kind (`breaks.json`).
    pub breaks: Option<String>,
}

impl PropDef {
    /// What one bumps into.
    pub fn body(&self) -> Shape {
        let (s, c) = self.yaw.to_radians().sin_cos();
        // (Turned as the view turns it.)
        let to = V2 {
            x: self.to.x * c + self.to.z * s,
            z: self.to.z * c - self.to.x * s,
        };
        let from = if self.mid { self.at - to } else { self.at };
        let end = self.at + to;
        if to == V2::ZERO {
            Shape::Circle([self.at.x, self.at.z, self.r])
        } else {
            Shape::Wall([from.x, from.z, end.x, end.z, self.r * 2.0])
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchDef {
    pub kind: PatchKind,
    pub shape: Shape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatchKind {
    /// Burns, and burns its neighbours (`fire.rs`).
    Stubble,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WayDef {
    pub key: String,
    pub at: V2,
    /// It does not burn before this: groups or events of the area.
    #[serde(default)]
    pub after: Vec<String>,
}

/// Comes down once, when somebody comes near, and then lies in the way until the place is as it was
/// at first. Counts as a gate, after the roots: open while it stands.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToppleDef {
    /// The middle of its foot.
    pub at: V2,
    /// Degrees: 0 falls to the south, 90 to the east.
    pub turn: f32,
    /// Parts beside each other.
    pub many: u8,
    /// Seconds it creaks before it falls.
    pub wait: f32,
    pub near: f32,
    pub damage: f32,
}

/// Counts as a gate, after those in `gates`: open unless its root stands.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootDef {
    pub key: String,
    pub wall: [f32; 5],
    /// The kind of enemy that it is.
    pub foe: String,
    /// Grows again so many seconds after it was cut; 0: only when it is called (`Strike::Roots`).
    pub again: f32,
}

/// Something that is worth doing and need not be done.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventDef {
    pub key: String,
    pub name: String,
    pub text: String,
    /// All of them have to be full at the same time.
    pub points: Vec<V2>,
    pub radius: f32,
    /// Seconds for one player to fill a point by standing there; more are faster.
    #[serde(default)]
    pub hold: f32,
    /// Filled by Pourings instead, by this part each. A Feast fills it.
    #[serde(default)]
    pub pour: f32,
    /// A full point stays full for so long; one that is not empties in that time.
    pub keep: f32,
    /// Only while the ground there is dry.
    #[serde(default)]
    pub dry: bool,
    /// Only while the water is high: it lifts one up to it.
    #[serde(default)]
    pub high: bool,
    /// Those who come against it, one wave after the other.
    #[serde(default)]
    pub waves: Vec<Vec<Spawn>>,
    /// Things for each player who is there (as `loot` of an enemy), and gold.
    #[serde(default)]
    pub loot: f32,
    /// Besides, a thing for this slot for certain.
    pub gives: Option<Slot>,
    #[serde(default)]
    pub gold: u16,
    /// Stays done, and is remembered with the character.
    #[serde(default)]
    pub story: bool,
    /// Beside the way: no gate or exit asks for it.
    #[serde(default)]
    pub side: bool,
    /// Begins only after these: an event or a group of this area, or `area/event`.
    #[serde(default)]
    pub after: Vec<String>,
    /// Something lies at the first point and has to get to `to`.
    pub carry: Option<CarryDef>,
    /// Somebody at the first point has to get to `to`.
    pub lead: Option<LeadDef>,
    /// What is carried burns: when it is there it sets fire to what can burn so far around.
    #[serde(default)]
    pub fire: f32,
    /// Something comes after everybody from the first point on, all the way to `to`.
    pub outrun: Option<OutrunDef>,
    /// The points are held against those who come, for so many seconds.
    #[serde(default)]
    pub defend: f32,
    /// A question with so many answers, asked at the first point.
    #[serde(default)]
    pub choose: u8,
    /// The answers, as texts.
    #[serde(default)]
    pub options: Vec<String>,
}

/// Something that is there for whoever comes by.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindDef {
    pub kind: FindKind,
    pub at: V2,
    /// Opens only after these: groups or events.
    #[serde(default)]
    pub after: Vec<String>,
    /// Key of a text, for those who tell something.
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindKind {
    /// Things for everybody who is near. Opens for whoever stands there for a moment.
    Chest,
    /// Breaks at a blow beside it. A little gold, now and then a thing.
    Pot,
    /// Gold on the ground.
    Gold,
    /// Mends, and makes everybody near stronger for a while.
    Shrine,
    /// A few words: a letter, a stone, a body.
    Note,
}

/// Whoever carries has no hand free. A dodge or a wound drops it; when time is up it is back
/// where it was.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarryDef {
    pub to: V2,
    /// 0: there is no hurry.
    #[serde(default)]
    pub secs: f32,
}

/// Goes on foot, and never dies: with enemies close by it cowers, until they are gone and somebody
/// is beside it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeadDef {
    /// The kind of figure (`friend` in foes.json).
    pub foe: String,
    pub to: V2,
    /// Goes only while somebody is as near as this.
    pub near: f32,
    /// It knows the way itself, and waits for those who follow. Else it stays behind them.
    #[serde(default)]
    pub ahead: bool,
    /// A Pouring near it frightens it: it runs so many metres away from there, and has to be fetched.
    #[serde(default)]
    pub bolts: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutrunDef {
    pub to: V2,
    /// m/s
    pub speed: f32,
    /// Seconds before it begins to move.
    pub wait: f32,
    /// Somebody has to be carried: whoever is nearest has them on their back, and cannot strike.
    #[serde(default)]
    pub load: bool,
    /// It is a fire: whatever can burn so far around its front does.
    #[serde(default)]
    pub fire: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateDef {
    #[serde(default)]
    pub key: String,
    /// x1, z1, x2, z2, thickness
    pub wall: [f32; 5],
    /// Opens when all these groups are cleared.
    pub after: Vec<String>,
    /// And not before this act is in the release: the end of what there is to play.
    pub act: Option<u8>,
    /// Somebody can shut it for a while.
    pub lever: Option<LeverDef>,
    /// It holds back water and nobody: while it is shut this stands under water, and one wades.
    pub pool: Option<Shape>,
}

/// Whoever stands at it for `hold` seconds shuts the gate for `shut` seconds; `again` after that it
/// can be used once more. (A sluice: the wheel stands still, and the ford is under water.)
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeverDef {
    pub at: V2,
    pub radius: f32,
    pub hold: f32,
    pub shut: f32,
    pub again: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupDef {
    pub key: String,
    /// x, z, radius: they notice whoever comes in here.
    pub zone: [f32; 3],
    /// Players wake here once it is cleared.
    pub rest: V2,
    /// The next wave comes when no more than `left` are alive.
    pub waves: Vec<Vec<Spawn>>,
    #[serde(default)]
    pub left: usize,
    /// What the ground is like there, in one word, and what is met here for the first time: kinds
    /// of enemies, rules, people. Nobody but the check of variety (`crates/maps`) reads these.
    #[serde(default)]
    pub ground: String,
    #[serde(default)]
    pub new: Vec<String>,
    /// Not on the main way.
    #[serde(default)]
    pub side: bool,
    /// How far they see before they are awake, as part of what their kind sees. Little: asleep, or
    /// busy; one can go round them.
    #[serde(default = "one")]
    pub sight: f32,
    /// They come together: gather out of reach first, then attack from two sides (`pack.rs`).
    #[serde(default)]
    pub pack: bool,
    /// They walk from place to place, and round again, until they see somebody.
    #[serde(default)]
    pub walks: Vec<V2>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    pub foe: String,
    #[serde(default = "one_u")]
    pub n: u32,
    pub at: V2,
    /// Scattered within this distance.
    #[serde(default)]
    pub within: f32,
    /// Lies under the ground until somebody is near.
    #[serde(default)]
    pub buried: bool,
    #[serde(default)]
    pub elite: bool,
    /// Pretends to be a thing (needs the habit `pose`).
    #[serde(default)]
    pub posed: bool,
    /// On fire from the beginning.
    #[serde(default)]
    pub lit: bool,
    /// Always this one. (Others have one by chance.)
    pub burden: Option<Burden>,
    /// Not if one of these was done, or answered so: `area/event`, `area/event=2`.
    #[serde(default)]
    pub unless: Vec<String>,
    /// More of them with more players. Off for bosses.
    #[serde(default = "yes")]
    pub more: bool,
}

/// What makes a rare elite fight differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(u8)]
pub enum Burden {
    /// Each of its attacks falls a second time on the same place, a moment later.
    Echoing = 1,
    /// While it stands, blows throw nobody near it off balance; but a Pouring that reaches it does,
    /// all of them.
    Gorged = 2,
    /// Leaves a candle; if nobody snuffs it, it stands up again.
    Candlebound = 3,
}

fn one_act() -> u8 {
    1
}

fn one_u() -> u32 {
    1
}
fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExitDef {
    /// x, z, radius
    pub at: [f32; 3],
    /// Key of the area. One that is not made yet stays shut.
    pub to: String,
    pub arrive: V2,
    #[serde(default)]
    pub after: Vec<String>,
    /// The door that leads there, solid at all times: x1, z1, x2, z2, thickness. Whoever may go on is
    /// led on by a press, and nobody walks through it. None: a way without a door.
    pub door: Option<[f32; 5]>,
}

impl ExitDef {
    /// Whether somebody at `p` can go through, give or take `slack`.
    pub fn near(&self, p: V2, slack: f32) -> bool {
        let at = V2 {
            x: self.at[0],
            z: self.at[1],
        };
        let door = self.door.map(|d| {
            let (a, b) = (V2 { x: d[0], z: d[1] }, V2 { x: d[2], z: d[3] });
            p.dist(crate::geom::on_segment(p, a, b)) - d[4] / 2.0
        });
        p.dist(at) < self.at[2] + slack || door.is_some_and(|d| d < slack)
    }
}

/// Something that comes down now and then near players in its zone. Hurts enemies too.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HazardDef {
    pub key: String,
    pub zone: Shape,
    /// Seconds between two, at random.
    pub every: [f32; 2],
    #[serde(default)]
    pub radius: f32,
    pub windup: f32,
    #[serde(default)]
    pub damage: f32,
    /// How far from a player.
    #[serde(default)]
    pub near: f32,
    /// What can burn there does.
    #[serde(default)]
    pub sets_fire: bool,
    /// Only while this event runs.
    pub during: Option<String>,
    /// Not a thing that falls but wind: everybody in the zone is pushed.
    pub gust: Option<GustDef>,
    /// A cloud, from one of `vents`.
    pub cloud: Option<CloudDef>,
    #[serde(default)]
    pub vents: Vec<V2>,
}

/// Who has something solid close by on the side the wind comes from is not pushed.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GustDef {
    pub metres: f32,
    pub secs: f32,
}

// --------------------------------------------------------------------------------------------

/// What level `n` multiplies the health and damage of enemies with.
pub fn level_times(level: u8) -> f32 {
    1.0 + 0.14 * f32::from(level.max(1) - 1)
}

impl Content {
    /// The content of the game. (Read once: large maps take a while.)
    pub fn game() -> Result<Arc<Content>, ContentError> {
        static GAME: std::sync::Mutex<Option<Arc<Content>>> = std::sync::Mutex::new(None);
        let mut game = GAME.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(c) = &*game {
            return Ok(c.clone());
        }
        let files = [FILES[0], FILES[1], FILES[2], FILES[3]];
        // (What is built in cannot change any more: the tests check it, not everybody at every start.)
        let c = if cfg!(debug_assertions) {
            Self::parse(files, &FILES[4..])?
        } else {
            Self::read(files, &FILES[4..])?
        };
        Ok(game.insert(Arc::new(c)).clone())
    }

    /// Reads and checks. (Tests bring their own files.)
    /// The content of the game with the ways into acts open that are not in this release: for tests
    /// and tools.
    pub fn everything() -> Result<Arc<Content>, ContentError> {
        let files = [FILES[0], FILES[1], FILES[2], FILES[3]];
        let mut c = Self::parse(files, &FILES[4..])?;
        c.growth.acts.iter_mut().for_each(|a| a.released = true);
        Ok(Arc::new(c))
    }

    /// Whether this act is in this release.
    pub fn released(&self, act: u8) -> bool {
        self.growth.acts.iter().any(|a| a.act == act && a.released)
    }

    /// Whether anybody may be in this area. Each host asks this before it lets somebody in: the one
    /// switch is `released` of the act in `growth.json`.
    pub fn is_open(&self, area: usize) -> bool {
        self.areas
            .get(area)
            .is_some_and(|a| self.released(a.def.act))
    }

    /// Whether the experience of the long campaign counts.
    pub fn long(&self) -> bool {
        self.growth.acts.first().is_some_and(|a| a.whole)
    }

    /// Where a way leads, if there is such an area and it is in this release.
    pub fn leads(&self, to: &str) -> Option<&Area> {
        self.area_by_key(to).filter(|a| self.released(a.def.act))
    }

    /// The content of the game with one more area, or with this one in the place of the one that
    /// has its key; levels as in the long campaign. For the map tool.
    pub fn with_area(area: &str) -> Result<Arc<Content>, ContentError> {
        #[derive(Deserialize)]
        struct Key {
            key: String,
        }
        let key = |s: &str| serde_json::from_str::<Key>(s).map(|k| k.key).ok();
        let new = key(area);
        let mut areas: Vec<&str> = FILES[4..].to_vec();
        match areas.iter().position(|a| key(a) == new) {
            Some(i) => areas[i] = area,
            None => areas.push(area),
        }
        let mut c = Self::parse([FILES[0], FILES[1], FILES[2], FILES[3]], &areas)?;
        for a in &mut c.growth.acts {
            (a.released, a.whole) = (true, true);
        }
        Ok(Arc::new(c))
    }

    /// The game with areas before its first one that are made but not in the game yet: one begins there.
    pub fn draft(new: &[String]) -> Result<Arc<Content>, ContentError> {
        let mut areas: Vec<&str> = new.iter().map(String::as_str).collect();
        areas.extend(&FILES[4..]);
        let mut c = Self::parse([FILES[0], FILES[1], FILES[2], FILES[3]], &areas)?;
        for a in &mut c.growth.acts {
            a.released = true;
        }
        Ok(Arc::new(c))
    }

    /// Only this area, with the enemies and things of the game; levels as in the long campaign.
    /// (For tests: nothing in it changes when the game gets another area.)
    pub fn alone(area: &str) -> Result<Arc<Content>, ContentError> {
        let mut c = Self::parse([FILES[0], FILES[1], FILES[2], FILES[3]], &[area])?;
        for a in &mut c.growth.acts {
            (a.released, a.whole) = (true, true);
        }
        Ok(Arc::new(c))
    }

    /// Reads and checks.
    pub fn parse(files: [&str; 4], areas: &[&str]) -> Result<Content, ContentError> {
        let c = Self::read(files, areas)?;
        c.check().map_err(ContentError::Wrong)?;
        Ok(c)
    }

    fn read(
        [foes, hero, loot, growth]: [&str; 4],
        areas: &[&str],
    ) -> Result<Content, ContentError> {
        let mut all = vec![foes, hero, loot, growth];
        all.push(BREAKS);
        all.extend(areas);
        // (Without the line ends, which git may change.)
        let hash = all.iter().flat_map(|s| s.bytes()).filter(|b| *b != b'\r');
        let hash = hash.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
        let foes: Vec<FoeDef> =
            serde_json::from_str(foes).map_err(|e| ContentError::Json("foes", e))?;
        let hero = serde_json::from_str(hero).map_err(|e| ContentError::Json("hero", e))?;
        let loot = serde_json::from_str(loot).map_err(|e| ContentError::Json("loot", e))?;
        let growth = serde_json::from_str(growth).map_err(|e| ContentError::Json("growth", e))?;
        let breaks: BreaksDef =
            serde_json::from_str(BREAKS).map_err(|e| ContentError::Json("breaks", e))?;
        let defs: Result<Vec<AreaDef>, _> = areas.iter().map(|a| serde_json::from_str(a)).collect();
        let defs = defs.map_err(|e| ContentError::Json("an area", e))?;
        let area = |def: AreaDef| {
            let ground = Ground::new(&def);
            Area {
                waters: Waters::new(&def, &ground),
                ground,
                stubble: Stubble::new(&def),
                things: breaks::things(&def, &breaks),
                def,
            }
        };
        // (Measuring the ground takes the longest: all areas at once.)
        let areas = std::thread::scope(|s| {
            let area = &area;
            let all: Vec<_> = defs.into_iter().map(|d| s.spawn(move || area(d))).collect();
            all.into_iter()
                .map(|t| t.join().expect("an area is measured"))
                .collect()
        });
        let mut texts = BTreeMap::new();
        for (act, all) in TEXTS {
            let all: BTreeMap<String, Said> =
                serde_json::from_str(all).map_err(|e| ContentError::Json("texts", e))?;
            texts.extend(all.into_iter().map(|(k, v)| (format!("{act}/{k}"), v)));
        }
        let c = Content {
            texts,
            foes,
            hero,
            loot,
            growth,
            breaks,
            areas,
            hash: mix(&[hash]) as u32,
        };
        Ok(c)
    }

    pub fn foe(&self, id: u8) -> Option<&FoeDef> {
        self.foes.iter().find(|f| f.id == id)
    }

    pub fn foe_index(&self, key: &str) -> Option<usize> {
        self.foes.iter().position(|f| f.key == key)
    }

    pub fn area(&self, id: u8) -> Option<&Area> {
        self.areas.iter().find(|a| a.def.id == id)
    }

    pub fn area_by_key(&self, key: &str) -> Option<&Area> {
        self.areas.iter().find(|a| a.def.key == key)
    }

    /// What the damage of enemies of this level is multiplied with, and what their health is.
    pub fn foe_times(&self, level: u8) -> (f32, f32) {
        let more = &self.hero.xp.long.foes;
        let after = f32::from(level.saturating_sub(more.from));
        let k = level_times(level);
        (
            k * (1.0 + more.damage * after),
            k * (1.0 + more.health * after),
        )
    }

    /// What stands behind the key of a text. (Older areas have the words themselves in its place.)
    pub fn said(&self, key: &str) -> Option<&Said> {
        self.texts.get(key)
    }

    /// The kind of enemy with this key.
    pub fn foe_named(&self, key: &str) -> Option<&FoeDef> {
        self.foe_index(key).map(|i| &self.foes[i])
    }

    /// The words of an event's name or text.
    pub fn words<'a>(&'a self, key: &'a str) -> &'a str {
        self.said(key).map_or(key, |s| &s.text)
    }

    /// What the types can't say.
    fn check(&self) -> Result<(), String> {
        let ensure = |ok: bool, what: String| if ok { Ok(()) } else { Err(what) };
        ensure(!self.areas.is_empty(), "no area".into())?;
        let mut ids = BTreeMap::new();
        for f in &self.foes {
            let k = &f.key;
            ensure(ids.insert(f.id, k).is_none(), format!("{k}: id used twice"))?;
            ensure(
                (1..=16).contains(&f.attacks.len()),
                format!("{k}: 1 to 16 attacks"),
            )?;
            ensure(
                f.hp > 0.0 && f.radius > 0.0 && f.poise > 0.0,
                format!("{k}: hp, radius, poise"),
            )?;
            let known = |a: &String| f.attacks.iter().any(|b| b.key == *a);
            for a in &f.attacks {
                ensure(a.then.iter().all(known), format!("{k}/{}: then", a.key))?;
                ensure(
                    a.windup >= 0.25,
                    format!("{k}/{}: nobody can react to that", a.key),
                )?;
                ensure(
                    a.near <= 3 && a.far <= 2,
                    format!("{k}/{}: near or far", a.key),
                )?;
                if let Strike::Order { attack } = &a.strike {
                    // (Some kind it calls knows it.)
                    let called = f.attacks.iter().filter_map(|b| match b.strike {
                        Strike::Call { foe, .. } => self.foe(foe.0),
                        _ => None,
                    });
                    let ok = called.flat_map(|c| &c.attacks).any(|b| b.key == *attack);
                    ensure(ok, format!("{k}/{}: orders whom?", a.key))?;
                }
                if let Strike::Call { foe, .. } = a.strike {
                    ensure(
                        self.foe(foe.0).is_some(),
                        format!("{k}/{}: calls whom?", a.key),
                    )?;
                }
                if let Strike::Blast { marks, .. } = a.strike {
                    ensure(marks <= 12, format!("{k}/{}: marks", a.key))?;
                }
                if let Some(l) = &f.last {
                    ensure(known(l), format!("{k}: last"))?;
                }
                if let Strike::Shots { count, .. } = a.strike {
                    ensure((1..=24).contains(&count), format!("{k}/{}: shots", a.key))?;
                }
            }
            ensure(f.counts.iter().all(known), format!("{k}: counts"))?;
            let afraid = f.startles.as_ref().is_none_or(|s| known(&s.attack));
            ensure(afraid, format!("{k}: startles"))?;
            let sits = f.mind.iter().any(|m| matches!(m, Mind::Perch { .. }));
            ensure(!sits || f.speed <= 0.0, format!("{k}: sits, and walks?"))?;
            if let Some(b) = &f.beat {
                let sign = |k: &String| {
                    let a = f.attacks.iter().find(|a| a.key == *k);
                    a.is_some_and(|a| a.weight == 0.0 && a.windup + 0.3 < b.secs)
                };
                ensure(
                    !b.signs.is_empty() && b.signs.iter().all(sign) && f.is_boss(),
                    format!("{k}: beat"),
                )?;
            }
            if let Some(a) = &f.arms {
                let ok = a.most > 0 && a.first <= a.most && f.armour > 0.0;
                ensure(ok, format!("{k}: arms"))?;
            }
            if let Some(s) = f.unsung() {
                ensure(false, format!("{k}: {s}"))?;
            }
            for p in &f.phases {
                let ok = !p.attacks.is_empty() && p.attacks.iter().chain(&p.first).all(known);
                ensure(ok, format!("{k}: attacks of a phase"))?;
            }
        }
        ensure(
            self.hero.chain.len() == 3 && self.hero.skills.is_empty(),
            "the hero's kit".into(),
        )?;
        self.check_skills()?;
        ensure(
            !self.loot.bases.is_empty() && !self.loot.rarities.is_empty(),
            "loot".into(),
        )?;
        self.check_growth()?;
        for a in &self.areas {
            let (k, g) = (&a.def.key, &a.ground);
            ensure(!a.def.line.trim().is_empty(), format!("{k}: no line"))?;
            ensure(
                a.def.groups.len() <= 32
                    && a.def.finds.len() <= 128
                    && a.def.gates.len() + a.def.roots.len() + a.def.topples.len() <= 31
                    && a.def.roots.iter().all(|r| self.foe_index(&r.foe).is_some())
                    && a.def
                        .events
                        .iter()
                        .all(|e| (1..=8).contains(&e.points.len())),
                format!("{k}: too many"),
            )?;
            ensure(
                g.clearance(a.def.start, 0) > 0.6,
                format!("{k}: starts in a wall"),
            )?;
            let known = |x: &String| {
                a.def.groups.iter().any(|g| g.key == *x) || a.def.event(answer(x).0).is_some()
            };
            let mut needed = a
                .def
                .gates
                .iter()
                .map(|g| &g.after)
                .chain(a.def.ways())
                .chain(a.def.exits.iter().map(|e| &e.after));
            ensure(
                needed.all(|n| n.iter().all(known)),
                format!("{k}: which group?"),
            )?;
            // Everything can be reached on foot once the gates are open.
            let flow = g.flow(a.def.start, u32::MAX, 2000.0);
            let reached = |p: V2| g.clearance(p, u32::MAX) > 0.35 && flow.distance(p).is_some();
            for e in &a.def.events {
                let k = format!("{k}/{}", e.key);
                let to = e.carry.map(|c| c.to);
                let to = to.or(e.lead.as_ref().map(|l| l.to));
                let to = to.or(e.outrun.map(|o| o.to));
                for p in e.points.iter().chain(&to) {
                    ensure(reached(*p), format!("{k}: {p:?} is out of reach"))?;
                }
                if let Some(l) = &e.lead {
                    let who = self.foe_index(&l.foe).map(|i| &self.foes[i]);
                    ensure(
                        who.is_some_and(|f| f.friend),
                        format!("{k}: {} is no friend", l.foe),
                    )?;
                }
                let itself = e.after.contains(&e.key);
                ensure(!itself, format!("{k}: waits for itself"))?;
                let group = |x: &&String| a.def.groups.iter().any(|g| g.key == **x);
                for x in e.after.iter().filter(|x| !group(x)) {
                    let (area, event) = x.split_once('/').unwrap_or((&a.def.key, x));
                    let there = self.area_by_key(area).and_then(|a| a.def.event(event));
                    ensure(
                        there.is_some_and(|i| {
                            self.area_by_key(area)
                                .is_some_and(|a| a.def.events[i].story)
                        }),
                        format!("{k}: {x} is no part of the story"),
                    )?;
                }
                let kinds = u8::from(e.carry.is_some())
                    + u8::from(e.lead.is_some())
                    + u8::from(e.outrun.is_some())
                    + u8::from(e.defend > 0.0)
                    + u8::from(e.choose > 0)
                    + u8::from(e.hold > 0.0 || e.pour > 0.0);
                ensure(kinds == 1, format!("{k}: is one thing to do, not {kinds}"))?;
            }
            // (Whatever looks like a key is one.)
            let there = |t: &String| !t.starts_with("act") || self.said(t).is_some();
            let says = a.def.people.iter().flat_map(|p| &p.says);
            let says = says.flat_map(|s| [&s.text, &s.hint]);
            let of = a.def.events.iter();
            let of = of.flat_map(|e| [&e.name, &e.text].into_iter().chain(&e.options));
            let notes = a.def.finds.iter().map(|f| &f.text);
            for t in says.chain(of).chain(notes) {
                ensure(there(t), format!("{k}: no text {t}"))?;
            }
            for h in &a.def.helpers {
                let d = self.foe_index(h).map(|i| &self.foes[i]);
                let ok = d.is_some_and(|d| !d.is_boss() && !d.thing);
                ensure(ok, format!("{k}: {h} is no helper"))?;
            }
            let during = |h: &HazardDef| h.during.as_ref().is_none_or(|e| a.def.event(e).is_some());
            ensure(
                a.def.hazards.iter().all(during),
                format!("{k}: a danger during what?"),
            )?;
            let of = a.def.groups.iter().flat_map(|g| g.waves.iter().flatten());
            for x in of.flat_map(|s| &s.unless) {
                let (key, n) = answer(x);
                let there = key.split_once('/').and_then(|(area, event)| {
                    let a = self.area_by_key(area)?;
                    Some(&a.def.events[a.def.event(event)?])
                });
                let ok =
                    there.is_some_and(|e| e.story && n.is_none_or(|n| (1..=e.choose).contains(&n)));
                ensure(ok, format!("{k}: unless {x}?"))?;
            }
            for p in &a.def.people {
                let k = format!("{k}/{}", p.who);
                ensure(!p.says.is_empty(), format!("{k}: has nothing to say"))?;
                ensure(
                    reached(g.free(p.at, 0.5, u32::MAX)),
                    format!("{k}: out of reach"),
                )?;
                let says = p.says.iter().flat_map(|s| &s.after);
                for x in p.after.iter().chain(&p.until).chain(says) {
                    let (x, answer) = answer(x);
                    if let Some(n) = answer {
                        let of = a.def.event(x).map(|i| &a.def.events[i]);
                        let ok = of.is_none_or(|e| (1..=e.choose).contains(&n));
                        ensure(ok, format!("{k}: {x} has no answer {n}"))?;
                    }
                    // (An area that is not made yet: never, then.)
                    let ok = match x.split_once('/') {
                        Some((area, event)) => self
                            .area_by_key(area)
                            .is_none_or(|a| a.def.event(event).is_some()),
                        None => known(&x.to_string()),
                    };
                    ensure(ok, format!("{k}: after what is {x}?"))?;
                }
            }
            ensure(
                a.things.len() <= breaks::MOST,
                format!("{k}: {} things that break", a.things.len()),
            )?;
            for p in &a.def.props {
                let kind = |b: &String| self.breaks.kinds.iter().any(|x| x.key == *b);
                ensure(
                    p.breaks.as_ref().is_none_or(kind),
                    format!("{k}: how does a {} break?", p.mesh),
                )?;
            }
            // However many walls lie there, one gets everywhere.
            if !a.def.topples.is_empty() {
                let n = a.def.gates.len() + a.def.roots.len();
                let fallen = (0..a.def.topples.len()).fold(u32::MAX, |b, i| b & !(1 << (n + i)));
                let flow = g.flow(a.def.start, fallen, 2000.0);
                let groups = a.def.groups.iter().map(|x| V2 {
                    x: x.zone[0],
                    z: x.zone[1],
                });
                let points = a.def.events.iter().flat_map(|e| e.points.iter().copied());
                let ways = a.def.exits.iter().map(|e| V2 {
                    x: e.at[0],
                    z: e.at[1],
                });
                let finds = a.def.finds.iter().map(|f| f.at);
                for p in groups.chain(points).chain(ways).chain(finds) {
                    let ok = flow.distance(g.free(p, 0.5, fallen)).is_some();
                    ensure(ok, format!("{k}: a wall that falls cuts off {p:?}"))?;
                }
                let ok = a
                    .def
                    .topples
                    .iter()
                    .all(|t| (1..=8).contains(&t.many) && t.wait >= 0.5);
                ensure(ok, format!("{k}: topples"))?;
            }
            for h in &a.def.hums {
                ensure(h.until.iter().all(known), format!("{k}: hums until?"))?;
            }
            for f in &a.def.finds {
                ensure(
                    // (Near enough to open it.)
                    reached(g.free(f.at, 0.5, u32::MAX))
                        && g.free(f.at, 0.5, u32::MAX).dist(f.at) < 0.7
                        && f.after.iter().all(known),
                    format!("{k}: {:?} at {:?}", f.kind, f.at),
                )?;
            }
            for gr in &a.def.groups {
                let k = format!("{k}/{}", gr.key);
                ensure(
                    gr.walks.iter().all(|p| reached(*p)),
                    format!("{k}: walks out of reach"),
                )?;
                ensure(reached(gr.rest), format!("{k}: rest is out of reach"))?;
                ensure(!gr.waves.is_empty(), format!("{k}: no waves"))?;
                for s in gr.waves.iter().flatten() {
                    ensure(
                        self.foe_index(&s.foe).is_some(),
                        format!("{k}: who is {}?", s.foe),
                    )?;
                    ensure(
                        // (Things may stand in the middle: they are put beside them.)
                        reached(g.free(s.at, 0.6, u32::MAX)),
                        format!("{k}: {} at {:?} is out of reach", s.foe, s.at),
                    )?;
                }
            }
        }
        Ok(())
    }
}
