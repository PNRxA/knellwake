//! The flask of broth at the belt: a few draughts that heal. Blows that land and enemies that fall fill it again, waiting
//! does not. Like the skills it belongs to its warden alone: decided here at once, the world only tells the others.

use knell_protocol::ClientMsg;
use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::hero::{Hero, Out};
use crate::mirror::Mirror;

/// Asked for so shortly before it is possible still counts.
const EARLY: f32 = 0.6;
/// A waystone is as near as this.
pub(crate) const WAYSTONE: f32 = 3.0;

/// The numbers (`flask` in `hero.json`).
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlaskDef {
    pub draughts: u8,
    /// The part of one's health that one draught gives back, and in how many seconds.
    pub heals: f32,
    pub secs: f32,
    /// So long it is at the mouth: one walks at this part of one's speed, and strikes no new blow.
    pub sip: f32,
    pub walk: f32,
    /// Seconds from one draught to the next.
    pub pause: f32,
    /// What a blow that lands and an enemy that falls nearby give, as parts of a draught.
    pub blow: f32,
    pub foe: f32,
}

/// What is saved of it: whole draughts, and how far the next one is.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Held {
    pub left: u8,
    pub part: f32,
}

/// What it does just now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Drinking {
    /// Seconds: until the next draught, that the flask is still at the mouth, that this one still heals.
    pub pause: f32,
    pub sip: f32,
    heals: f32,
    /// Asked for, and not possible yet.
    wants: f32,
}

impl Drinking {
    /// Whether the last draught still heals.
    pub fn heals(&self) -> bool {
        self.heals > 0.0
    }
}

/// Why nobody drinks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dry {
    Empty,
    /// Nothing hurts.
    Whole,
}

impl Hero {
    fn draughts(&self) -> u8 {
        self.content.hero.flask.draughts
    }

    /// How many are left, and how far the next one is, 0..1. (An older save says nothing: full.)
    pub fn flask(&self) -> Held {
        let most = self.draughts();
        let part = |p: f32| {
            if p.is_finite() {
                p.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        match self.save.flask {
            Some(h) if h.left < most => Held {
                left: h.left,
                part: part(h.part),
            },
            _ => Held {
                left: most,
                part: 0.0,
            },
        }
    }

    pub fn fill_flask(&mut self) {
        self.save.flask = None;
    }

    /// So much of a draught comes back.
    pub(crate) fn fills(&mut self, by: f32) {
        let mut h = self.flask();
        h.part += by;
        while h.part >= 1.0 && h.left < self.draughts() {
            h.left += 1;
            h.part -= 1.0;
        }
        self.save.flask = (h.left < self.draughts()).then_some(h);
    }

    /// One frame of it.
    pub(crate) fn drink(&mut self, dt: f32, wanted: bool, m: &Mirror, out: &mut Vec<Out>) {
        let def = self.content.hero.flask;
        let d = &mut self.drinks;
        for left in [&mut d.pause, &mut d.sip, &mut d.wants] {
            *left = (*left - dt).max(0.0);
        }
        if d.heals > 0.0 {
            let now = d.heals.min(dt);
            d.heals -= now;
            let gives = self.stats.hp * def.heals * now / def.secs;
            self.hp = (self.hp + gives).min(self.stats.hp);
        }
        if wanted {
            let whole = self.hp >= self.stats.hp;
            let empty = self.flask().left == 0;
            if whole || empty {
                self.drinks.wants = 0.0;
                out.push(Out::Dry(if whole { Dry::Whole } else { Dry::Empty }));
                return;
            }
            self.drinks.wants = EARLY;
        }
        if self.drinks.wants <= 0.0 || self.drinks.pause > 0.0 || self.dodges() || m.carries() {
            return;
        }
        if !self.frees_a_hand() {
            return;
        }
        let mut h = self.flask();
        h.left -= 1;
        self.save.flask = Some(h);
        self.save.drank = true;
        self.drinks = Drinking {
            pause: def.pause,
            sip: def.sip,
            heals: def.secs,
            wants: 0.0,
        };
        out.push(Out::Drink);
        // (So that nobody has it back by leaving the game.)
        out.push(Out::Save);
        if !m.friends.is_empty() {
            out.push(Out::Send(ClientMsg::Drink));
        }
    }

    /// Whether health comes back by itself all the way here: at a waystone, or where nobody fights.
    pub(crate) fn sheltered(&self, m: &Mirror, c: &Content) -> bool {
        c.area(m.area.area).is_some_and(|a| {
            let mut ways = a.def.waypoints.iter();
            a.def.groups.is_empty() || ways.any(|w| w.at.dist(self.pos) < WAYSTONE)
        })
    }
}
