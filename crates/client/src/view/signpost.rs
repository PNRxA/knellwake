//! The arrow at the edge of the picture that points to the present step, and the mark over its place. The same red
//! sign as on the map. It stands still, and comes and goes softly.

use super::hud::{BONE, Hud, INK, Op, col};
use super::{V3, View};
use crate::logic::signpost::{Frame, Sign, sign};

/// What is pointed to.
#[derive(Debug, Clone, Copy)]
pub struct Lead {
    pub at: V3,
    /// The warden: the arrow points from there.
    pub me: V3,
    /// 0 to 1: how much of it is to be seen.
    pub there: f32,
    /// Whether the place is marked once it is in view. (Not if one is to search.)
    pub mark: bool,
}

const RED: u32 = 0xb8322c;
/// The lit side, so that it stands out from dark ground, too.
const LIT: u32 = 0xe0604a;

/// Half the width of the sign.
const R: i32 = 7;

impl Hud {
    /// `boxes`: what else is written there.
    pub fn signpost(
        &self,
        o: &mut Vec<Op>,
        view: &View,
        l: &Lead,
        (w, h): (f32, f32),
        boxes: &[Frame],
        now: f32,
    ) {
        let on = |p: V3| {
            let q = view.to_window(p) / self.pixel_now().max(1.0);
            (q.x, q.y)
        };
        let frame = (25.0, 25.0, w - 25.0, h - 66.0);
        match sign(on(l.at), on(l.me), frame, boxes) {
            Sign::Arrow { at, way } => {
                // (Out of the way of a line of text it slides, and does not jump.)
                let last = self.led.get().filter(|(_, t)| now - t < 0.3);
                let at = last.map_or(at, |(q, t)| {
                    let k = 1.0 - (-7.0 * (now - t)).exp();
                    (q.0 + (at.0 - q.0) * k, q.1 + (at.1 - q.1) * k)
                });
                self.led.set(Some((at, now)));
                self.arrow(o, at, way, l.there);
            }
            Sign::Mark { at } if l.mark => self.mark(o, at, l.there),
            Sign::Mark { .. } => {}
        }
    }

    fn diamond(&self, o: &mut Vec<Op>, (x, y): (f32, f32), a: f32) {
        let rows = |r: i32, c: u32, o: &mut Vec<Op>| {
            for i in -r..=r {
                let half = (r - i.abs()) as f32;
                self.fill(o, x - half, y + i as f32, 2.0 * half + 1.0, 1.0, col(c, a));
            }
        };
        rows(R + 1, INK, o);
        rows(R, RED, o);
        for i in 0..R {
            let half = (R - i) as f32;
            self.fill(o, x - half, y - i as f32, 1.0, 1.0, col(LIT, a));
        }
        rows(2, BONE, o);
    }

    /// Over the thing, the person or the door, with a point downwards.
    fn mark(&self, o: &mut Vec<Op>, at: (f32, f32), a: f32) {
        let (x, y) = (at.0.round(), at.1.round() - 6.0);
        for (i, half) in [2.0f32, 1.0, 0.0].into_iter().enumerate() {
            let y = y + R as f32 + 3.0 + i as f32;
            self.fill(o, x - half - 1.0, y, 2.0 * half + 3.0, 1.0, col(INK, a));
            self.fill(o, x - half, y - 1.0, 2.0 * half + 1.0, 1.0, col(BONE, a));
        }
        self.diamond(o, (x, y), a);
    }

    fn arrow(&self, o: &mut Vec<Op>, at: (f32, f32), way: (f32, f32), a: f32) {
        // (Its tip is at the edge, the sign behind it.)
        let tip = |x: f32, y: f32| -> (f32, f32) {
            // Along the way, and across it.
            let (dx, dy) = (x - at.0, y - at.1);
            (dx * way.0 + dy * way.1, dx * -way.1 + dy * way.0)
        };
        let head = |x: f32, y: f32, more: f32| {
            let (along, across) = tip(x, y);
            let room = (LONG - along) * 0.42;
            along > 4.0 - more && across.abs() <= room + more && along < LONG + more
        };
        let n = LONG as i32 + 3;
        for (more, c) in [(1.4, INK), (0.0, BONE)] {
            for j in -n..=n {
                // (In runs: a hundred small squares would be a hundred things to draw.)
                let y = at.1.round() + j as f32;
                let line = (-n..=n).map(|i| at.0.round() + i as f32);
                let hit: Vec<f32> = line.filter(|x| head(*x, y, more)).collect();
                if let (Some(l), Some(r)) = (hit.first(), hit.last()) {
                    self.fill(o, *l, y, r - l + 1.0, 1.0, col(c, a));
                }
            }
        }
        let back = (at.0 - way.0 * 2.0, at.1 - way.1 * 2.0);
        self.diamond(o, (back.0.round(), back.1.round()), a);
    }
}

/// From the middle of the arrow to its tip.
const LONG: f32 = 23.0;
