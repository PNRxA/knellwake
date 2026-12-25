//! The connection between this player and a world, wherever that is. Knows nothing of the engine.
//!
//! [`Session`] is all the game needs (docs/NETWORK.md). Below it: [`link`], a world of our own or
//! one behind a WebSocket; [`tunnel`], the way between friends' computers.

pub mod link;
mod session;
pub mod tape;
pub mod tunnel;
mod ws;

pub use session::{HostView, Notice, Session, Show, State};
pub use tunnel::{Trouble, server_address};
