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
pub const PROTOCOL_VERSION: u16 = 10;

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

#[cfg(test)]
mod tests {
    use super::*;

    /// What goes over the wire is written in these files. Whoever changes them has to look here:
    /// an older game must be told that it is older, not understand something else.
    #[test]
    fn the_version_goes_up_with_the_messages() {
        let files = [
            include_str!("messages.rs"),
            include_str!("state.rs"),
            include_str!("quant.rs"),
            include_str!("bounded.rs"),
            include_str!("codec.rs"),
        ];
        // (Without comments, blanks and tests: they change nothing.)
        let text = files.iter().flat_map(|f| f.split("#[cfg(test)]").take(1));
        let lines = text.flat_map(str::lines);
        let lines = lines.map(|l| l.split("//").next().unwrap_or_default());
        let mut sum = 0xcbf2_9ce4_8422_2325_u64;
        for b in lines
            .flat_map(str::bytes)
            .filter(|b| !b.is_ascii_whitespace())
        {
            sum = (sum ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        assert_eq!(
            (PROTOCOL_VERSION, sum),
            (10, 12_040_019_398_813_358_918),
            "raise PROTOCOL_VERSION if the wire has changed, then write both numbers here"
        );
    }
}
