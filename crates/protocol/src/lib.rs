//! Wire format shared by client and server: message enums, quantised numbers, bounded codec.
//!
//! No float ever travels: a decoded message cannot contain a NaN, and every list and text has a
//! length limit that is checked while it is read.

mod bounded;
mod codec;
mod messages;
mod quant;
mod state;

pub use bounded::{List, Text};
pub use codec::{CodecError, MAX_CLIENT_BYTES, MAX_SERVER_BYTES, decode, encode, hello_version};
pub use messages::*;
pub use quant::{Angle, Pos};
pub use state::{Act, EnemySnap, HeroAct, PlayerState, Snapshot};

/// Raise it with every change to the wire format or to what the messages mean.
pub const PROTOCOL_VERSION: u16 = 3;

/// Most players one world can hold; ids are seat numbers below this.
pub const MAX_PLAYERS: usize = 8;
/// Most enemies one snapshot can carry.
pub const MAX_SNAPSHOT_ENEMIES: usize = 120;

/// Snapshots per second.
pub const SNAPSHOT_HZ: u32 = 15;

/// A seat in the world. Free again after a player has left.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct PlayerId(pub u8);

/// One enemy in one world. Not used again soon.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct EnemyId(pub u16);
