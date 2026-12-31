//! What one sees and hears of the flask: one's own at once, a friend's as soon as the world tells.

use godot::prelude::*;
use knell_sim::{Dry, Hero};

use super::stage::{Stage, up};
use crate::view::hud::{GOLD, GREEN, HOT, Hud};
use crate::view::hud_flask::Shown;
use crate::view::lights::Hue;
use crate::view::{Id, View};

/// How it looks beside the skills; what was shown before says what is new.
pub fn shown(h: &Hero, key: String, dt: f32, old: Option<&Shown>) -> Shown {
    let (now, def) = (h.flask(), &h.content().hero.flask);
    let more = old.is_some_and(|o| now.left > o.left);
    let since = |f: fn(&Shown) -> f32| old.map_or(9.0, f) + dt;
    Shown {
        left: now.left,
        most: def.draughts,
        part: now.part,
        pause: (h.drinks.pause / def.pause).clamp(0.0, 1.0),
        needed: h.hp < h.stats.hp * 0.5 && !h.downed && !h.drinks.heals(),
        key,
        refused: since(|o| o.refused),
        filled: if more { 0.0 } else { since(|o| o.filled) },
    }
}

impl Stage {
    /// Somebody lifts the flask to the mouth: `me`, or a friend.
    pub fn sips(&mut self, view: &mut View, id: Id, secs: f32, mine: bool) {
        let Some(at) = view.figure(id).map(|f| f.pose.pos) else {
            return;
        };
        if let Some(f) = view.figure_mut(id) {
            f.sip(secs);
        }
        let ramp = view.assets.ramp.gold;
        view.fx.twinkle(
            at + Vector3::new(0.0, 1.1, 0.0),
            if mine { 16 } else { 10 },
            0.55,
            ramp,
        );
        view.fx
            .glow(at + Vector3::new(0.0, 1.2, 0.0), 2.6, 1.5, Hue::Candle, 0.8);
        let place = (!mine).then_some(at);
        self.hear("thing/bottle", 0.8, place);
        self.hear("pitcher_monk/drink", if mine { 1.0 } else { 0.7 }, place);
    }

    /// The same for oneself, and how much it gives.
    pub fn drinks(&mut self, view: &mut View, hud: &mut Hud, hero: &Hero, numbers: bool) {
        let def = &hero.content().hero.flask;
        if let Some(me) = self.me {
            self.sips(view, me, def.sip, true);
        }
        if numbers {
            let gives = (hero.stats.hp * def.heals).min(hero.stats.hp - hero.hp);
            hud.number_in(up(hero.pos, 2.2), &format!("+{gives:.0}"), 1, GREEN);
        }
    }

    /// It is not lifted at all, and a small sign says why.
    pub fn refuses(&mut self, hud: &mut Hud, hero: &Hero, why: Dry) {
        if let Some(f) = &mut hud.flask {
            f.refused = 0.0;
        }
        let (text, color) = match why {
            Dry::Empty => ("Flask empty", HOT),
            Dry::Whole => ("Not hurt", GOLD),
        };
        hud.number_in(up(hero.pos, 2.2), text, 0, color);
        self.hear("ui/error", 0.7, None);
    }

    /// The hint at the first wound of somebody who has never drunk.
    pub fn teaches(&mut self, hero: &Hero) {
        let part = hero.hp / hero.stats.hp;
        if !hero.save.drank && !self.taught && part < 0.8 && hero.flask().left > 0 {
            self.taught = true;
            self.wants_hint = true;
        }
    }
}
