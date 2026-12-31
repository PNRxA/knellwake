//! Things that break, for eyes and ears: what the world and the own hero say of them (`knell_sim::Mirror::broke`,
//! `Out::Smashed`) goes to the picture (`view::breaks`), with a sound.

use godot::prelude::*;
use knell_sim::{Content, Hero, Mirror, V2};

use super::stage::{Stage, up, v3};
use crate::view::breaks::stuff;
use crate::view::hud::{GREEN, Hud};
use crate::view::{Id, View};

/// So many of them are heard at once; more is only noise.
const HEARD: usize = 3;

impl Stage {
    /// Our own blow or dodge, at once.
    pub(super) fn smashes(
        &mut self,
        view: &mut View,
        hero: &Hero,
        me: Id,
        (thing, left, dir): (u8, u8, V2),
    ) {
        let Some(kind) = view.broke(usize::from(thing), left, Some(v3(dir))) else {
            return;
        };
        let s = stuff(&kind);
        // (A short one: enough to feel that something was there.)
        view.shake(if left > 0 { s.shake * 0.4 } else { s.shake });
        if s.shake > 0.1 {
            view.hitstop(&[me], if left > 0 { 0.03 } else { 0.045 });
        }
        self.crunches(&kind, left, up(hero.pos + dir, 0.4));
    }

    /// What the world says: everything that has just been struck by others, and all that was broken before we came.
    pub(super) fn sync_breaks(&mut self, view: &mut View, c: &Content, hero: &Hero, m: &Mirror) {
        let Some(area) = c.area(m.area.area).filter(|a| !a.things.is_empty()) else {
            return;
        };
        if view.breakable() != area.things.len() {
            // (The place is not built yet.)
            return;
        }
        let mut heard = 0;
        for b in &m.broke {
            let Some(t) = area.things.get(usize::from(b.thing)) else {
                continue;
            };
            let at = t.body.middle();
            let near = at.dist(hero.pos) < 24.0;
            let dir = near.then(|| v3(b.dir));
            if let Some(kind) = view.broke(usize::from(b.thing), b.left, dir)
                && near
                && heard < HEARD
            {
                heard += 1;
                self.crunches(&kind, b.left, up(at, 0.4));
            }
        }
        for (i, t) in area.things.iter().enumerate() {
            let took = m.took(i as u8);
            if took > 0 {
                let blows = c.breaks.kinds[t.kind].blows;
                view.broke(i, blows.saturating_sub(took), None);
            }
        }
    }

    fn crunches(&mut self, kind: &str, left: u8, at: Vector3) {
        let name = match (stuff(kind).sound, left) {
            (s, 0) => s,
            ("thing/stone_land", _) => "thing/stone_loose",
            ("thing/straw_search", _) => "hero/hit_straw",
            _ => "hero/hit_wood",
        };
        self.hear(name, 1.0, Some(at));
        if left == 0 {
            match kind {
                "oil" => self.hear("world/fire_start", 1.0, Some(at)),
                "candles" => self.hear("world/fire_out", 1.0, Some(at)),
                _ => {}
            }
        }
    }

    /// A little broth was in it.
    pub(super) fn trickles(&mut self, view: &mut View, hud: &mut Hud, p: V2, numbers: bool) {
        view.fx.twinkle(up(p, 0.5), 4, 0.35, view.assets.ramp.fire);
        if numbers {
            hud.number_in(up(p, 0.9), "+broth", 0, GREEN);
        }
        self.hear("thing/bottle", 1.0, Some(v3(p)));
    }
}
