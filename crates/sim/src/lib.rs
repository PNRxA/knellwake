//! The world: enemies, bosses, loot, areas. Knows neither the engine nor the network.
//!
//! * [`World`]: messages of players in, messages for players out, `step(dt)` between them.
//! * [`Mirror`] and [`Hero`]: the other side, one player's view and character. The client's glue
//!   and the [`Bot`] use them.
//! * [`Content`]: the data files. docs/CONTENT.md describes them.

mod bot;
mod content;
mod foe;
pub mod geom;
mod ground;
mod hero;
pub mod loot;
mod mirror;
mod run;
mod world;

pub use bot::Bot;
pub use content::*;
pub use foe::{Foe, Prey};
pub use geom::{V2, mix, v2};
pub use ground::{Flow, Ground};
pub use hero::{Burning, Flying, Hero, Input, Out, Save, Stats, stats};
pub use mirror::{BEHIND, Danger, FoeView, Friend, Mirror, Shot, Threat, attack_def};
pub use world::{Recipient, Seat, TICKS, WIPE, World};
