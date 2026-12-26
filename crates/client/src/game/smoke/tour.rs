//! From waystone to waystone through all areas: how long each way through the dark is, and what its frames are made of.
//! `scripts/smoke.sh tour`. (With a renderer in software: only our own part says something about real machines.)

use super::super::Game;
use super::super::menus::Do;
use super::Smoke;
use godot::prelude::*;

/// So long somebody looks at the list before they choose.
const LOOKS: f32 = 1.5;
/// ms; longer than this is reported as too long.
const MOST: u128 = 1000;

#[derive(Default)]
pub struct Tour {
    n: usize,
    t: f32,
    asked: bool,
    slow: Vec<String>,
}

impl Smoke {
    pub(super) fn tour(&mut self, g: &mut Game, dt: f32) {
        let Some(mut x) = self.tour.take() else {
            return;
        };
        x.t += dt;
        // (All areas with a waystone, twice: the second time everything has been drawn before.)
        let c = g.content.clone();
        let built = |k: &String| g.built.contains(k);
        let all = c.areas.iter().filter(|a| built(&a.def.key));
        let all: Vec<_> = all.filter(|a| !a.def.waypoints.is_empty()).collect();
        let Some(a) = all
            .get(x.n % all.len().max(1))
            .filter(|_| x.n < all.len() * 2)
        else {
            let s = format!("{} ways; longer than {MOST} ms: {:?}", x.n, x.slow);
            return self.end(g, Ok(s));
        };
        let here = g.run.as_ref().map(|r| r.session.mirror.area.area);
        if !x.asked {
            g.act(Do::Ahead(a.def.id, 0));
            if x.t > LOOKS {
                g.loaded = None;
                self.frames.clear();
                g.act(Do::Travel(a.def.id, 0));
                (x.asked, x.t) = (true, 0.0);
            }
        } else if let Some((_, load, Some(took))) = g.loaded.filter(|_| here == Some(a.def.id)) {
            let took = took.as_millis();
            let frames = std::mem::take(&mut self.frames);
            let frames: Vec<String> = frames
                .iter()
                .map(|(all, world, own)| format!("{all}/{world}/{own}"))
                .collect();
            let key = &a.def.key;
            godot_print!(
                "SMOKE: to {key}, time {}: {took} ms, of which loading {} ms and the ground {} ms; frames, ms in all/to the figures/all of our own: {}",
                x.n / all.len() + 1,
                load.as_millis(),
                g.view.area.as_ref().map_or(0, |a| a.waited().as_millis()),
                frames.join(" ")
            );
            if took > MOST {
                x.slow.push(format!("{key} {took} ms"));
            }
            x = Tour {
                n: x.n + 1,
                slow: x.slow,
                ..Tour::default()
            };
        } else if x.t > 8.0 {
            // (Already there: nothing to load.)
            x = Tour {
                n: x.n + 1,
                slow: x.slow,
                ..Tour::default()
            };
        }
        self.tour = Some(x);
    }

    /// Every waystone burns for whoever goes on this tour.
    pub(super) fn all_ways(g: &Game) -> Result<(), String> {
        let crate::logic::saves::Place::Taken(mut w) = g.saves.load(0) else {
            return Err("nobody to travel".into());
        };
        let all = g
            .content
            .areas
            .iter()
            .filter(|a| g.built.contains(&a.def.key));
        w.save.ways = all
            .map(|a| (a.def.id, (1 << a.def.waypoints.len()) - 1))
            .collect();
        g.saves.store(0, &w)
    }
}
