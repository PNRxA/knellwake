//! The world: enemies, bosses, loot, areas. Knows neither the engine nor the network.
//!
//! * [`World`]: messages of players in, messages for players out, `step(dt)` between them.
//! * [`Mirror`] and [`Hero`]: the other side, one player's view and character. The client's glue
//!   and the [`Bot`] use them.
//! * [`Content`]: the data files. docs/CONTENT.md describes them.

mod beat;
mod bot;
mod breaks;
mod cloud;
mod content;
mod crafts;
mod crew;
mod errand;
pub mod fair;
mod fire;
mod flask;
mod foe;
pub mod geom;
mod ground;
mod growth;
mod habits;
mod hero;
pub mod loot;
mod mirror;
mod pack;
mod place;
mod powers;
mod renamed;
mod run;
mod save;
mod skills;
mod tide;
mod topple;
pub mod trade;
pub mod trial;
mod world;

pub use bot::Bot;
pub use breaks::{Body, BreakDef, BreaksDef, Broken, Does, Open, Smash, Thing};
pub use cloud::Cloud;
pub use content::*;
pub use crafts::{LINKED, Ribbon, Stood, linked};
pub use fire::{BARE, BURNS, CATCHES, FIRE_HURTS, Stubble};
pub use flask::{Dry, FlaskDef, Held};
pub use foe::{FAR, Foe, HEAVY, NEAR, Prey, ahead_of};
pub use geom::{V2, mix, v2};
pub use ground::{Flow, Ground};
pub use growth::{Effect, Idle, build, forged, idle, open_nodes, points, sheltered};
pub use hero::{Burning, Flying, Hero, Input, Out, Stats, Works, stats};
pub use mirror::{
    BEHIND, Break, Danger, Errand, Flash, FoeView, Friend, Furrow, Gust, Mirror, Shot, Threat,
    Tide, attack_def,
};
pub use renamed::{RENAMED, name_now};
pub use run::{ECHO, UNSEEN};
pub use save::{BUY_BACK, Picked, Place, SAVE_VERSION, Save, SaveError, SellRule, Sold, of_tier};
pub use skills::{
    Burst, Guards, Own, Refused, RibbonDef, SLOTS, SkillDef, Skills, Stands, Ties, Trips, Variant,
    WAYS,
};
pub use tide::{CURRENT, Depth, FOAM, SWIM, WADE};
pub use trade::Deal;
pub use world::{GENTLE, HARD, NORMAL, Recipient, Seat, TICKS, WIPE, World};
