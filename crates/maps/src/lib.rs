//! The map tool: joins hand-made pieces to maps by a recipe and a seed, throws away what is not
//! fair or dull, and lets bots try the rest. Runs when somebody makes maps, never in the game.
//!
//! What comes out are ordinary files: the ground for the game (`godot/data`), the looks for the
//! builder of pictures (`godot/assets/areas`). docs/MAPS.md describes pieces and recipes.

pub mod breaks;
pub mod check;
pub mod draw;
pub mod join;
pub mod land;
pub mod pace;
pub mod piece;
pub mod recipe;
pub mod rows;
pub mod stones;
pub mod wild;
pub mod write;

/// Why something is no good, in words for whoever makes pieces.
pub type Fault = String;
