//! Puts a simulated world on the network.
//!
//! [`Hub::start`] takes a world that may have been running for hours, with the player at this
//! computer in it, and lets others in through [`Entrance`]s. [`Hub::stop`] gives the world back.
//! In between the world lives on the hub's own thread, so that a host whose window hangs does not
//! stop the game for the guests.

mod conn;
mod entrance;
mod hub;
pub mod limits;
mod outbox;
pub mod sigpipe;

pub use entrance::{Entrance, Who};
pub use hub::{FILMED, Hub, Log, Options, Visitor};
pub use outbox::Outbox;
