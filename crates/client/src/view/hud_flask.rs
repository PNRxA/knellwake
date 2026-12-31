//! The flask beside the skills: how many draughts are in it, and how far the next one is.

use super::hud::{DIM, Face, GOLD, Hud, INK, Op, PALE, col};

/// What there is to see of it.
#[derive(Debug, Clone, Default)]
pub struct Shown {
    pub left: u8,
    pub most: u8,
    /// How far the next draught is, 0..1.
    pub part: f32,
    /// How much of the pause after a draught is still to come, 0..1.
    pub pause: f32,
    /// It would do good now.
    pub needed: bool,
    pub key: String,
    /// Seconds since it was refused, or since a draught came back.
    pub refused: f32,
    pub filled: f32,
}

const AMBER: u32 = 0xf08a2c;

impl Hud {
    /// `x`: its left edge, `y`: that of the skills' plates.
    pub(super) fn flask(&self, o: &mut Vec<Op>, x: f32, y: f32) {
        let Some(f) = &self.flask else { return };
        let white = |on: bool| col(if on { 0xffffff } else { 0x707890 }, 1.0);
        // (It shakes its head.)
        let off = if f.refused < 0.35 {
            ((f.refused * 50.0).sin() * 2.0).round()
        } else {
            0.0
        };
        let (fx, fy) = (x + off, y - 3.0);
        let level = f32::from(f.left) / f32::from(f.most.max(1));
        self.icon(o, "flask_dark", fx, fy, 1.0, white(true));
        // (The broth stands between the neck and the bottom of the picture.)
        let part = if f.left == 0 {
            0.0
        } else if f.left == f.most {
            1.0
        } else {
            0.14 + 0.55 * level
        };
        self.icon(o, "flask", fx, fy, part, white(f.pause <= 0.0));
        let n = f.left.to_string();
        let c = if f.refused < 0.5 && f.left == 0 {
            super::hud::HOT
        } else {
            PALE
        };
        self.centred(o, Face::Head, fx + 11.0, fy + 22.0, &n, col(c, 1.0));
        // One stroke for each draught, the lowest first; the next one grows from below.
        let high = 24.0 / f32::from(f.most.max(1));
        for i in 0..f.most {
            let top = y + 24.0 - high * f32::from(i + 1);
            let (bx, h) = (x + 24.0, (high - 1.0).floor());
            self.fill(o, bx, top, 5.0, h, col(INK, 1.0));
            let part = match i {
                i if i < f.left => 1.0,
                i if i == f.left => f.part,
                _ => 0.0,
            };
            let full = part >= 1.0;
            let new = i + 1 == f.left && f.filled < 0.6;
            let c = if new {
                PALE
            } else if full {
                AMBER
            } else {
                0x8a4a22
            };
            let up = ((h - 2.0) * part).round();
            self.fill(o, bx + 1.0, top + h - 1.0 - up, 3.0, up, col(c, 1.0));
        }
        let calls = f.needed && f.left > 0 && (self.time() * 5.0).sin() > -0.3;
        let c = if calls { GOLD } else { DIM };
        self.centred(o, Face::Small, x + 14.0, y + 32.0, &f.key, col(c, 1.0));
    }
}
