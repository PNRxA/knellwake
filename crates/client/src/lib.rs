//! The game as a Godot extension. `logic/` is engine-free, `view/` draws, `game/` joins the two.

pub mod game;
pub mod logic;
pub mod view;

// gdext's entry point is an `unsafe impl`; the lint exception stays in this module.
#[allow(unsafe_code)]
mod entry {
    use godot::prelude::*;

    struct KnellExtension;

    #[gdextension]
    unsafe impl ExtensionLibrary for KnellExtension {}
}

pub mod net;
