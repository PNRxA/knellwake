//! Somebody says something: a box at the lower edge with the speaker's portrait, or, if nobody has drawn one, their own face,
//! cut large out of the picture like on the boss's card.
//! It covers the edge only and one can walk on while it is there.

use godot::prelude::*;

use super::hud::{Face, Hud, Op, col};
use super::{Id, Kind, View};

/// What is being said now. The game sets `Hud::talk`; `t` counts up while it stands.
#[derive(Clone, Default)]
pub struct Talk {
    /// whose face; none: a note or a voice from nowhere
    pub who: Option<Id>,
    /// The key of whoever speaks: the name of their portrait.
    pub face: String,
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

/// Who has a portrait: `assets/gen/portrait/<who>.kpng`, made by `tools/artgen/portraits.py`.
pub const PORTRAITS: [&str; 14] = [
    "osk",
    "tamsin",
    "maud",
    "wat",
    "ghost",
    "dead_monk",
    "penny",
    "dog",
    "novice_1",
    "novice_2",
    "novice_3",
    "novice_4",
    "novice_5",
    "novice_6",
];
/// A portrait is a square of so many pixels, and there are three side by side: calm, eyes shut, speaking.
const SQUARE: f32 = 96.0;

/// Which of the three is shown `t` seconds after somebody has begun, `done`: with all they have to say.
fn mood(t: f32, done: bool) -> usize {
    // (Now and then, not like a clock.)
    let blink = (t % 3.7 - 1.9).abs() < 0.07 || (t % 5.9 - 4.6).abs() < 0.07;
    let open = !done && (t * 7.0) as i32 % 5 % 2 == 0;
    if blink {
        1
    } else if open {
        2
    } else {
        0
    }
}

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
        let wide = (w - 40.0).min(436.0);
        // above the candle and the skills
        let (x, y) = (((w - wide) / 2.0).round(), (h - 64.0 - bh).round());
        self.fill(o, x - 2.0, y - 2.0, wide + 4.0, bh + 4.0, col(INK, 0.94));
        self.fill(o, x - 1.0, y - 1.0, wide + 2.0, 1.0, col(BRASS, 1.0));
        self.fill(o, x - 1.0, y + bh, wide + 2.0, 1.0, col(BRASS, 1.0));
        let mut left = x + 12.0;
        if let Some(i) = PORTRAITS.iter().position(|p| *p == s.face) {
            // It stands on the same line as the box and looks over its upper edge.
            let high = (SQUARE * open).round();
            let top = y + bh - high;
            self.fill(
                o,
                x - 2.0,
                top - 2.0,
                SQUARE + 4.0,
                high + 4.0,
                col(INK, 1.0),
            );
            self.fill(
                o,
                x - 1.0,
                top - 1.0,
                SQUARE + 2.0,
                high + 2.0,
                col(BRASS, 1.0),
            );
            let to = Rect2::new(Vector2::new(x, top), Vector2::new(SQUARE, high));
            let left_of = mood(s.t, s.done()) as f32 * SQUARE;
            let from = Rect2::new(Vector2::new(left_of, 0.0), to.size);
            o.push(Op::Portrait(i, self.scaled(to), from));
            left += SQUARE;
        } else if let Some(head) = s.who.and_then(|id| view.face_of(id)) {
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
    fn everybody_who_speaks_in_act_one_has_a_portrait_and_nobody_else() {
        let c = knell_sim::Content::everything().unwrap();
        let mut speak = std::collections::BTreeSet::new();
        for p in c.areas.iter().flat_map(|a| &a.def.people) {
            if p.says.iter().any(|s| s.text.starts_with("act1/")) {
                speak.insert(p.who.clone());
            }
        }
        let drawn = PORTRAITS.map(String::from).into();
        assert_eq!(speak, drawn);
        let dir = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../godot/assets/gen/portrait"
        );
        let mut files = std::collections::BTreeSet::new();
        for f in std::fs::read_dir(dir).unwrap() {
            let path = f.unwrap().path();
            let png = std::fs::read(&path).unwrap();
            assert_eq!(&png[1..4], b"PNG", "{path:?}");
            let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            let one = SQUARE as u32;
            assert_eq!((side(16), side(20)), (3 * one, one), "{path:?}");
            files.insert(path.file_stem().unwrap().to_str().unwrap().to_owned());
        }
        assert_eq!(files, drawn);
    }

    #[test]
    fn whoever_is_done_shuts_their_mouth_and_blinks() {
        let seen = |done| -> std::collections::BTreeSet<usize> {
            (0..600).map(|i| mood(i as f32 / 60.0, done)).collect()
        };
        assert_eq!(seen(true), [0, 1].into());
        assert_eq!(seen(false), [0, 1, 2].into());
    }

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

    #[test]
    fn what_is_said_has_room_at_the_largest_letters() {
        let c = knell_sim::Content::everything().unwrap();
        let wide = crate::game::menus::tests::letters();
        // (The box is as wide at 480 x 270, the largest letters at 1080p, as at 640 x 360, those at 720p.)
        let room = 436.0 - 12.0 - SQUARE - 10.0;
        let (mut most, mut said) = (0, 0);
        for a in &c.areas {
            for s in a.def.people.iter().flat_map(|p| &p.says) {
                let t = c.said(&s.text).unwrap();
                let n = lines(&t.text, room, |s| wide(Face::Small, s)).len();
                // (Below the third line stands which button closes it.)
                assert!(n <= 3, "{}: {n} lines", s.text);
                (most, said) = (most.max(n), said + 1);
            }
        }
        assert!(most > 1 && said > 100, "{most} {said}");
    }
}
