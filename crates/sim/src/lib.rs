//! The world: enemies, bosses, loot, areas. Knows neither the engine nor the network.
//!
//! * [`World`]: messages of players in, messages for players out, `step(dt)` between them.
//! * [`Mirror`] and [`Hero`]: the other side, one player's view and character. The client's glue
//!   and the [`Bot`] use them.
//! * [`Content`]: the data files. docs/CONTENT.md describes them.

mod bot;
mod content;
mod fire;
mod foe;
pub mod geom;
mod ground;
mod growth;
mod hero;
pub mod loot;
mod mirror;
mod powers;
mod run;
mod save;
mod world;

pub use bot::Bot;
pub use content::*;
pub use fire::{BARE, BURNS, CATCHES, FIRE_HURTS, Stubble};
pub use foe::{FAR, Foe, NEAR, Prey, ahead_of};
pub use geom::{V2, mix, v2};
pub use ground::{Flow, Ground};
pub use growth::{open_nodes, points, sheltered};
pub use hero::{Burning, Flying, Hero, Input, Out, Stats, stats};
pub use mirror::{BEHIND, Danger, FoeView, Friend, Furrow, Gust, Mirror, Shot, Threat, attack_def};
pub use save::{Place, SAVE_VERSION, Save, SaveError};
pub use world::{GENTLE, HARD, NORMAL, Recipient, Seat, TICKS, WIPE, World};
