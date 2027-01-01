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
    unsafe impl ExtensionLibrary for KnellExtension {
        /// Everything has been saved and the scene is gone; only threads can still be in here.
        fn on_stage_deinit(stage: InitStage) {
            if stage == InitStage::Scene {
                crate::view::lay_down_brushes();
            }
        }
    }
}

pub mod net;
