//! Somebody says something: a box at the lower edge with the speaker's own face, cut large out of the picture like on the boss's card.
//! It covers the edge only and one can walk on while it is there.

use godot::prelude::*;

use super::hud::{Face, Hud, Op, col};
use super::{Id, Kind, View};

/// What is being said now. The game sets `Hud::talk`; `t` counts up while it stands.
#[derive(Clone, Default)]
pub struct Talk {
    /// whose face; none: a note or a voice from nowhere
    pub who: Option<Id>,
    pub name: String,
    pub text: String,
    /// small and dim below it: a hint, the key that goes on
    pub hint: String,
    pub t: f32,
}

const INK: u32 = 0x0c0e1b;
const BRASS: u32 = 0xa6683c;
const BONE: u32 = 0xf6ecca;
const DIM: u32 = 0xa1aba7;
/// Letters that appear in a second.
const PACE: f32 = 55.0;
const FACE: (f32, f32) = (90.0, 72.0);
const ZOOM: f32 = 3.0;

/// Breaks a text into lines no wider than `room`.
fn lines(text: &str, room: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut all: Vec<String> = vec![];
    for part in text.lines() {
        let mut line = String::new();
        for word in part.split_whitespace() {
            let longer = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if width(&longer) > room && !line.is_empty() {
                all.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = longer;
            }
        }
        all.push(line);
    }
    all
}

impl Talk {
    /// Whether every letter has appeared.
    pub fn done(&self) -> bool {
        self.t * PACE >= self.text.chars().count() as f32
    }
}

impl Hud {
    pub(super) fn say(&self, o: &mut Vec<Op>, view: &View, s: &Talk, w: f32, h: f32) {
        let open = 1.0 - (1.0 - (s.t / 0.16).min(1.0)).powi(2);
        let bh = (FACE.1 * open).round();
        if bh < 4.0 {
            return;
        }
        let wide = (w - 40.0).min(430.0);
        // above the candle and the skills
        let (x, y) = (((w - wide) / 2.0).round(), (h - 64.0 - bh).round());
        self.fill(o, x - 2.0, y - 2.0, wide + 4.0, bh + 4.0, col(INK, 0.94));
        self.fill(o, x - 1.0, y - 1.0, wide + 2.0, 1.0, col(BRASS, 1.0));
        self.fill(o, x - 1.0, y + bh, wide + 2.0, 1.0, col(BRASS, 1.0));
        let mut left = x + 12.0;
        if let Some(head) = s.who.and_then(|id| view.face_of(id)) {
            // (a mule's head is a long one)
            let mule = s
                .who
                .and_then(|id| view.figure(id))
                .is_some_and(|f| f.kind == Kind::Penny);
            let zoom = if mule { ZOOM - 1.0 } else { ZOOM };
            let src = Vector2::new(FACE.0, bh) / zoom;
            let at = (view.to_picture(head) - src * 0.5).floor();
            let to = Rect2::new(Vector2::new(x, y), Vector2::new(FACE.0, bh));
            o.push(Op::Picture(self.scaled(to), Rect2::new(at, src)));
            self.fill(o, x - 1.0, y, 1.0, bh, col(BRASS, 1.0));
            self.fill(o, x + FACE.0, y, 1.0, bh, col(BRASS, 1.0));
            left += FACE.0;
        }
        if open < 1.0 {
            return;
        }
        self.text(
            o,
            Face::Head,
            left,
            y + 16.0,
            &s.name,
            col(BONE, 1.0),
            false,
        );
        let room = x + wide - left - 10.0;
        let mut shown = (s.t * PACE) as usize;
        let step = self.line_height(Face::Small) as f32 + 2.0;
        for (i, l) in lines(&s.text, room, |t| self.width(Face::Small, t))
            .iter()
            .enumerate()
        {
            let part: String = l.chars().take(shown).collect();
            shown = shown.saturating_sub(l.chars().count() + 1);
            let at = y + 31.0 + step * i as f32;
            self.text(o, Face::Small, left, at, &part, col(BONE, 1.0), false);
        }
        if s.done() && !s.hint.is_empty() {
            let end = x + wide - 8.0 - self.width(Face::Small, &s.hint);
            self.text(
                o,
                Face::Small,
                end,
                y + bh - 6.0,
                &s.hint,
                col(DIM, 1.0),
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_word_is_lost_and_no_line_too_wide() {
        let text = "I speak with the dead. It is the living who never let me finish.\nSit.";
        let all = lines(text, 20.0, |s| s.len() as f32);
        assert!(all.iter().all(|l| l.len() <= 20), "{all:?}");
        let words = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
        assert_eq!(words(&all.join(" ")), words(text));
        // a word that is wider than the box stands alone, it does not vanish
        assert_eq!(lines("a bbbbbbbb c", 3.0, |s| s.len() as f32).len(), 3);
    }
}
