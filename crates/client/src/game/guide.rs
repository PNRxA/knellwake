//! What is followed now, and what of it is shown: for the maps, and for the arrow and the mark in the picture.

use knell_sim::{Content, Mirror, V2};

use crate::logic::atlas::{Next, Seen};
use crate::logic::signpost::{self, Follow, Look, Place, Ways};
use crate::view::signpost::Lead;

use super::stage::up;

/// So often it is looked at anew.
const AGAIN: f32 = 0.2;

#[derive(Default)]
pub struct Guide {
    pub follow: Follow,
    ways: Ways,
    /// The present step, as every map shows it.
    pub next: Option<Next>,
    /// In which area that was.
    area: u8,
    again: f32,
    /// What is in the picture, and how much of it.
    shows: Option<Place>,
    there: f32,
}

impl Guide {
    pub fn look(&mut self, c: &Content, m: &Mirror, me: V2, built: &[String], dt: f32) {
        self.again -= dt;
        if self.again > 0.0 && self.area == m.area.area {
            return;
        }
        if self.area != m.area.area {
            (self.shows, self.there) = (None, 0.0);
        }
        (self.again, self.area) = (AGAIN, m.area.area);
        let open = &|k: &str| built.iter().any(|b| b == k);
        let l = Look { c, m, me, open };
        self.next = signpost::next(&l, &mut self.ways, &mut self.follow);
    }

    /// The next errand one knows of, or the story again. In words, for the news.
    pub fn turn(
        &mut self,
        c: &Content,
        m: &Mirror,
        me: V2,
        built: &[String],
        seen: &Seen,
    ) -> String {
        let open = &|k: &str| built.iter().any(|b| b == k);
        let l = Look { c, m, me, open };
        let all = l.errands(&mut self.ways, seen);
        if all.is_empty() && self.follow == Follow::Story {
            return "No errand is known yet".into();
        }
        self.follow = signpost::turn(self.follow, &all);
        self.again = 0.0;
        self.look(c, m, me, built, 0.0);
        let Follow::Errand(area, event) = self.follow else {
            return "Shown now: the story".into();
        };
        let e = c
            .area(area)
            .and_then(|a| a.def.events.get(usize::from(event)));
        format!("Shown now: {}", e.map_or("", |e| c.words(&e.name)))
    }

    /// What is drawn. `may`: whether anything is to be shown just now.
    pub fn lead(&mut self, me: V2, may: bool, dt: f32) -> Option<Lead> {
        let want = self.next.as_ref().and_then(|n| n.place);
        // (Another place: the old one goes first. One that walks is the same one.)
        let same = match (&self.shows, &want) {
            (Some(a), Some(b)) => a.at.dist(b.at) < 3.0 && a.search == b.search,
            _ => false,
        };
        if same || self.there <= 0.0 {
            self.shows = want;
        }
        let p = self.shows?;
        let may = may && (same || self.there <= 0.0);
        self.there = signpost::fade(self.there, may, me.dist(p.at), p.near, dt);
        (self.there > 0.0).then(|| Lead {
            at: up(p.over, p.high),
            me: up(me, 1.0),
            there: self.there,
            mark: p.search.is_none(),
        })
    }
}
