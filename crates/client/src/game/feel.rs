//! The pad shakes: here, and only here, the engine is told. How strongly and for what: `logic/feel.rs`.

use godot::classes::Input as Engine;
use godot::prelude::*;

use super::Game;
use super::menus::Screen;
use crate::logic::feel::{Feel, Hands, Now, Order};

/// The pad in somebody's hands.
#[derive(Default)]
pub struct Shaker {
    pub hands: Hands,
    /// Which one was touched last.
    pub device: i32,
    /// The one that shakes now, as far as we know.
    shakes: Option<i32>,
    /// Another window is in front.
    pub away: bool,
    /// Felt in this frame, beside what the stage has to tell.
    pub more: Vec<Feel>,
}

impl Shaker {
    pub fn stop(&mut self) {
        if let Some(d) = self.shakes.take() {
            Engine::singleton().stop_joy_vibration(d);
        }
    }

    fn obeys(&mut self, o: Order) {
        self.stop();
        let Order::Start(s) = o else { return };
        let mut i = Engine::singleton();
        // (Not every pad can, and not every system lets it: then there is nothing, and nobody is told.)
        let there = i
            .get_connected_joypads()
            .iter_shared()
            .any(|d| d == i64::from(self.device));
        if !there || !i.has_joy_vibration(self.device) {
            return;
        }
        i.start_joy_vibration_ex(self.device, s.weak, s.strong)
            .duration(s.secs)
            .done();
        self.shakes = Some(self.device);
    }
}

impl Game {
    /// Once a frame, after everything that can be felt has happened.
    pub(super) fn feels(&mut self, dt: f32) {
        let mut all = std::mem::take(&mut self.stage.feels);
        all.append(&mut self.shaker.more);
        if std::mem::take(&mut self.audio.refused) {
            all.push(Feel::Refused);
        }
        let now = if !self.buttons.pad || self.shaker.away {
            Now::Away
        } else if self.run.is_none() || self.screen != Screen::None {
            Now::Menu
        } else {
            Now::Play
        };
        let order = self
            .shaker
            .hands
            .step(dt, &all, self.settings.vibration, now);
        if let Some(o) = order {
            self.shaker.obeys(o);
        }
    }
}
