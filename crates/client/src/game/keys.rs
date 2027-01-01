//! The keyboard on the screen: when it opens, how it is drawn, and the line that is written with it. Its keys: `logic/keyboard.rs`.
//!
//! What stands in the line may be a code: nothing here is printed.

use super::menus::Facts;
use super::ui::{Pen, Ui};
use crate::logic::buttons::{Button, Buttons, key};
use crate::logic::keyboard::{self, CODE, Ends, Key, Keyboard, Kind, Stroke, dashed, edit};
use crate::view::hud::{BONE, BRASS, DIM, EDGE, Face, GOLD, HOT, PALE};

/// It is open.
pub struct Open {
    pub keys: Keyboard,
    /// What is being written, for the picture.
    pub line: String,
    ends: Option<Ends>,
}

/// What belongs to writing, of all that `Ui` knows.
#[derive(Default)]
pub struct Writing {
    pub open: Option<Open>,
    strokes: Vec<Stroke>,
    /// Where in the line one writes, in signs from its beginning.
    pub at: usize,
    /// A screen has just been opened: if there is something to write, the keyboard comes by itself.
    offers: bool,
    /// Somebody has asked for it in this frame. Without that it goes.
    wanted: bool,
}

impl Writing {
    /// A new screen.
    pub fn reset(&mut self) {
        *self = Self {
            at: usize::MAX,
            offers: true,
            ..Self::default()
        };
    }

    /// It is not to open by itself here.
    pub fn stays_shut(&mut self) {
        self.offers = false;
    }

    /// One frame of the keyboard. `true`: whatever was pressed was for it, and for nothing else.
    pub fn begin(&mut self, b: &Buttons, go: (i32, i32), dt: f32) -> bool {
        self.strokes.clear();
        let wanted = std::mem::take(&mut self.wanted);
        let Some(o) = &mut self.open else {
            return false;
        };
        // Somebody writes on a real one, or takes the mouse: this one is not needed. (That a mouse trembles is no reason.)
        let desk = |x: &Button| matches!(x, Button::Key(_) | Button::Mouse(_));
        if !wanted || !b.typed.is_empty() || b.pressed().iter().any(desk) {
            self.open = None;
            // (Escape and a click are for the keyboard; letters and Enter count as they always do.)
            return b.was(Button::Key(key::ESCAPE)) || b.was(Button::Mouse(1));
        }
        (self.strokes, o.ends) = o.keys.step(b, go, dt);
        true
    }
}

impl Pen<'_> {
    pub fn opens_keys(&mut self, kind: Kind, f: &Facts) {
        self.ui.writing_on.open = Some(Open {
            keys: Keyboard::new(kind, f.pastes),
            line: String::new(),
            ends: None,
        });
    }

    /// Writes what was typed, on either keyboard, into the line. `good`: it can be finished like this. Returns whether the
    /// clipboard is asked for.
    pub fn writes(
        &mut self,
        f: &Facts,
        kind: Kind,
        into: &mut String,
        good: impl Fn(&str) -> bool,
    ) -> bool {
        self.ui.writing = true;
        *into = kind.tidy(into);
        if std::mem::take(&mut self.ui.writing_on.offers) && self.ui.pad && f.typed.is_empty() {
            self.opens_keys(kind, f);
        }
        let w = &mut self.ui.writing_on;
        w.wanted = true;
        w.at = w.at.min(into.chars().count());
        for c in f.typed {
            let s = if *c == '\u{8}' {
                Stroke::Delete
            } else {
                Stroke::Typed(*c)
            };
            edit(kind, None, into, &mut w.at, s);
        }
        let mut pastes = false;
        for s in std::mem::take(&mut w.strokes) {
            pastes |= s == Stroke::Paste;
            let before = into.chars().count();
            edit(
                kind,
                w.open.as_mut().map(|o| &mut o.keys),
                into,
                &mut w.at,
                s,
            );
            self.ui.sounds.push(match s {
                Stroke::Key(_) if into.chars().count() == before => "ui/error",
                Stroke::Key(_) => "ui/confirm",
                _ => "ui/move",
            });
        }
        if let Some(o) = &mut w.open {
            o.keys.paste = f.pastes;
            o.line.clone_from(into);
        }
        self.finishes(good(into));
        pastes
    }

    /// The same for gold: a number that is changed as one types. Gives what was typed.
    pub fn counts(&mut self, f: &Facts, line: String) -> Vec<char> {
        let w = &mut self.ui.writing_on;
        w.wanted = true;
        let mut all = f.typed.to_vec();
        for s in std::mem::take(&mut w.strokes) {
            match s {
                Stroke::Key(c) => all.push(c),
                Stroke::Delete => all.push('\u{8}'),
                _ => continue,
            }
            self.ui.sounds.push("ui/confirm");
        }
        if let Some(o) = &mut w.open {
            o.line = line;
        }
        self.finishes(true);
        all
    }

    fn finishes(&mut self, good: bool) {
        let w = &mut self.ui.writing_on;
        let Some(o) = &mut w.open else { return };
        match o.ends.take() {
            Some(Ends::Done) if !good => {
                o.keys.wrong = 0.0;
                self.ui.sounds.push("ui/error");
            }
            Some(ends) => {
                // (To the button that goes on from here: it is the first.)
                if ends == Ends::Done && o.keys.kind != Kind::Gold {
                    self.ui.focus = 0;
                }
                w.open = None;
                self.ui.sounds.push(if ends == Ends::Done {
                    "ui/confirm"
                } else {
                    "ui/back"
                });
            }
            None => {}
        }
    }

    /// A line that one writes in. With the pad one goes there and presses A, and the keyboard opens (again).
    pub fn field(
        &mut self,
        f: &Facts,
        (x, y, w): (f32, f32, f32),
        kind: Kind,
        s: &str,
        empty: &str,
    ) {
        let h = self.spot(x, y, w, 22.0);
        self.ui.names[h.index] = WRITE.into();
        if h.hit && self.ui.pad {
            self.opens_keys(kind, f);
            self.ui.sounds.push("ui/confirm");
        }
        let on = h.on && self.ui.pad;
        self.plate(x, y, w, 22.0, if on { BONE } else { GOLD });
        if on {
            self.fill(x + 2.0, y + 2.0, w - 4.0, 18.0, BRASS, 0.55);
        }
        if s.is_empty() {
            self.text(Face::Small, x + 8.0, y + 14.0, empty, 0x4a5468);
        }
        let shown = if kind == Kind::Code {
            dashed(s)
        } else {
            s.to_owned()
        };
        self.text(Face::Head, x + 8.0, y + 16.0, &shown, BONE);
        if self.ui.t.fract() < 0.55 {
            let at = self.ui.writing_on.at.min(s.chars().count());
            // (Past the dash.)
            let at = at + usize::from(kind == Kind::Code && at > CODE / 2);
            let before: String = shown.chars().take(at).collect();
            let at = x + 8.0 + self.width(Face::Head, &before);
            self.fill(at, y + 5.0, 1.0, 12.0, GOLD, 1.0);
        }
    }

    /// Over everything else, as long as it is open.
    pub fn keyboard(&mut self) {
        let Some(o) = self.ui.writing_on.open.take() else {
            return;
        };
        let at = self.ui.writing_on.at;
        self.shade(0.78);
        let l = layout(o.keys.kind, self.w, self.h);
        let [x, y, w, h] = l.all;
        self.plate(x, y, w, h, BRASS);
        let (title, wrong) = words(o.keys.kind);
        if o.keys.wrong < 2.0 {
            self.text(Face::Small, x + 10.0, y + 14.0, wrong, HOT);
        } else {
            self.text(Face::Small, x + 10.0, y + 14.0, title, DIM);
        }
        self.written(&o, at, (x + 10.0, y + 19.0, w - 20.0));
        let before: String = o.line.chars().take(at).collect();
        for (j, r) in o.keys.rows().iter().enumerate() {
            for (i, s) in r.iter().enumerate() {
                let (kx, ky) = (x + 10.0 + s.x * l.key.0, l.top + l.key.1 * j as f32);
                let (kw, kh) = (s.w * l.key.0 - 2.0, l.key.1 - 2.0);
                let on = o.keys.at == (j, i);
                self.plate(kx, ky, kw, kh, if on { GOLD } else { EDGE });
                if on {
                    self.fill(kx + 2.0, ky + 2.0, kw - 4.0, kh - 4.0, BRASS, 0.75);
                }
                let c = if on { BONE } else { PALE };
                let (f, text) = match s.key {
                    Key::Sign(n) if o.keys.kind != Kind::Name => {
                        // (One of them, the Q, reaches below the line.)
                        let down = ((kh + 18.0) / 2.0).round();
                        self.large(kx + kw / 2.0, ky + down, &n.to_string(), c);
                        continue;
                    }
                    Key::Sign(c) => (Face::Head, o.keys.cased(c, &before).to_string()),
                    k => (Face::Small, label(k, o.keys.large(&before)).to_owned()),
                };
                let tw = self.width(f, &text);
                let down = if f == Face::Small { 3.0 } else { 5.0 };
                self.text(
                    f,
                    kx + (kw - tw) / 2.0,
                    ky + (kh / 2.0).floor() + down,
                    &text,
                    c,
                );
            }
        }
        let mut hx = x + 10.0;
        for (k, s) in hints(o.keys.kind) {
            self.hud.key(&mut self.o, hx, y + h - 17.0, k);
            hx += self.width(Face::Small, k) + 11.0;
            if !s.is_empty() {
                self.text(Face::Small, hx, y + h - 9.0, s, DIM);
                hx += self.width(Face::Small, s) + 8.0;
            }
        }
        self.ui.writing_on.open = Some(o);
    }

    /// The line itself, large, above the keys.
    fn written(&mut self, o: &Open, at: usize, (x, y, w): (f32, f32, f32)) {
        let blink = self.ui.t.fract() < 0.55;
        if o.keys.kind != Kind::Code {
            self.plate(x, y, w, 22.0, GOLD);
            self.text(Face::Head, x + 8.0, y + 16.0, &o.line, BONE);
            if o.keys.kind == Kind::Name && blink {
                let before: String = o.line.chars().take(at).collect();
                let at = x + 8.0 + self.width(Face::Head, &before);
                self.fill(at, y + 5.0, 1.0, 12.0, GOLD, 1.0);
            }
            return;
        }
        // (A place for each sign, so that one sees how many are still to come.)
        const WIDE: f32 = 30.0;
        const DASH: f32 = 14.0;
        let from = x + ((w + 2.0 - WIDE * CODE as f32 - DASH) / 2.0).round();
        let mut all = o.line.chars();
        for i in 0..CODE {
            let px = from + WIDE * i as f32 + if i < CODE / 2 { 0.0 } else { DASH };
            let here = i == at.min(CODE - 1);
            self.plate(px, y, WIDE - 2.0, 30.0, if here { GOLD } else { EDGE });
            if let Some(c) = all.next() {
                let s = c.to_string();
                self.large(px + (WIDE - 2.0) / 2.0, y + 24.0, &s, BONE);
            }
            if here && blink {
                // (Behind the last one when all are there.)
                let past = if at >= CODE { WIDE - 6.0 } else { 3.0 };
                self.fill(px + past, y + 4.0, 1.0, 19.0, GOLD, 1.0);
            }
            if i == CODE / 2 {
                self.fill(px - DASH + 2.0, y + 14.0, DASH - 6.0, 2.0, DIM, 1.0);
            }
        }
    }
}

/// The name of every line one writes in. (For the smoke run.)
pub const WRITE: &str = "the line";

fn words(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Name => ("Your warden's name", "A name needs at least one letter."),
        Kind::Code => (
            "Your friend's code",
            "A code has eight signs. Some are still missing.",
        ),
        Kind::Gold => ("Gold", ""),
    }
}

fn label(k: Key, large: bool) -> &'static str {
    match k {
        Key::Sign(_) => "",
        Key::Caps if large => "Small letter",
        Key::Caps => "Capital letter",
        Key::Space => "Space",
        Key::Delete => "Delete",
        Key::Paste => "Paste",
        Key::Done => "Done",
    }
}

fn hints(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Name => &[
            ("X", "Delete"),
            ("Y", "Space"),
            ("LB", ""),
            ("RB", "Cursor"),
            ("Start", "Done"),
            ("B", "Close"),
        ],
        Kind::Code => &[
            ("X", "Delete"),
            ("LB", ""),
            ("RB", "Cursor"),
            ("Start", "Done"),
            ("B", "Close"),
        ],
        Kind::Gold => &[("X", "Delete"), ("B", "Close")],
    }
}

struct Layout {
    /// The whole plate: x, y, width, height.
    all: [f32; 4],
    /// Where the keys begin.
    top: f32,
    /// How large a key is, with the gap after it.
    key: (f32, f32),
}

fn layout(kind: Kind, w: f32, h: f32) -> Layout {
    let key = match kind {
        Kind::Name => (29.0, 21.0),
        Kind::Code => (38.0, 32.0),
        Kind::Gold => (38.0, 28.0),
    };
    let rows = keyboard::rows(kind, false);
    let across = rows[0].last().map_or(0.0, |s| s.x + s.w);
    let wide = across * key.0 + 18.0;
    let line = if kind == Kind::Code { 36.0 } else { 27.0 };
    let high = 19.0 + line + rows.len() as f32 * key.1 + 21.0;
    // (Over the line it writes, where the screens have that.)
    let low = if kind == Kind::Gold { h } else { 50.0 };
    let (x, y) = ((w - wide) / 2.0, ((h - high) / 2.0).min(low));
    let (x, y) = (x.round(), y.round());
    Layout {
        all: [x, y, wide, high],
        top: y + 19.0 + line,
        key,
    }
}

impl Ui {
    /// The keyboard on the screen is open.
    pub fn has_keys(&self) -> bool {
        self.writing_on.open.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::menus::tests::letters;

    /// 480 x 270: the largest letters at 1080p; 640 x 360: at 720p.
    #[test]
    fn everything_has_room_at_the_largest_letters() {
        let wide = letters();
        for (w, h) in [(480.0, 270.0), (640.0, 360.0)] {
            for kind in [Kind::Name, Kind::Code, Kind::Gold] {
                let l = layout(kind, w, h);
                let [x, y, lw, lh] = l.all;
                assert!(
                    x >= 8.0 && y >= 4.0 && x + lw <= w - 8.0 && y + lh <= h - 4.0,
                    "{kind:?}"
                );
                for paste in [false, true] {
                    for s in keyboard::rows(kind, paste).iter().flatten() {
                        let room = s.w * l.key.0 - 8.0;
                        let (f, t) = match s.key {
                            Key::Sign(c) if kind == Kind::Name => (Face::Head, c.to_string()),
                            // (Codes and numbers in letters twice as large.)
                            Key::Sign(c) => (Face::Head, c.to_string().repeat(2)),
                            k => (Face::Small, label(k, true).to_owned()),
                        };
                        assert!(wide(f, &t) <= room, "{t}: {} in {room}", wide(f, &t));
                        assert!(wide(f, label(s.key, false)) <= room);
                    }
                }
                let hint = |(k, s): &(&str, &str)| {
                    let more = if s.is_empty() {
                        0.0
                    } else {
                        wide(Face::Small, s) + 8.0
                    };
                    wide(Face::Small, k) + 11.0 + more
                };
                let all: f32 = hints(kind).iter().map(hint).sum();
                assert!(all - 8.0 <= lw - 20.0, "{kind:?}: {all} in {lw}");
                let (a, b) = words(kind);
                assert!(wide(Face::Small, a).max(wide(Face::Small, b)) <= lw - 20.0);
            }
        }
        // The longest name.
        assert!(wide(Face::Head, &"W".repeat(16)) <= 290.0 - 16.0);
    }

    #[test]
    fn what_is_pressed_is_for_the_keyboard_alone_and_a_real_one_takes_its_place() {
        let open = || Writing {
            open: Some(Open {
                keys: Keyboard::new(Kind::Name, false),
                line: String::new(),
                ends: None,
            }),
            wanted: true,
            ..Default::default()
        };
        let press = |b: Button| {
            let mut all = Buttons::default();
            all.down(b);
            all
        };
        for n in 0..15 {
            let mut w = open();
            assert!(w.begin(&press(Button::Pad(n)), (0, 0), 0.016) && w.open.is_some());
        }
        // A letter, or Enter, also does what it always does.
        for k in ['K' as i32, key::ENTER] {
            let mut w = open();
            assert!(!w.begin(&press(Button::Key(k)), (0, 0), 0.016) && w.open.is_none());
        }
        // Escape only puts it away.
        let mut w = open();
        assert!(w.begin(&press(Button::Key(key::ESCAPE)), (0, 0), 0.016) && w.open.is_none());
        // A mouse that is only touched does not.
        let mut b = Buttons::default();
        b.point(90.0, 90.0);
        let mut w = open();
        assert!(w.begin(&b, (0, 0), 0.016) && w.open.is_some());
        // The screen it belonged to is gone.
        assert!(!w.begin(&Buttons::default(), (0, 0), 0.016) && w.open.is_none());
    }
}
