//! Keys, mouse and pad: what is held and pressed, what it means, and what it is called.
//!
//! Knows no engine: the numbers are Godot's (physical keys, mouse and pad buttons), the names are here.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

macro_rules! actions {
    ($($(#[$m:meta])* $name:ident $label:literal),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Action { $($(#[$m])* $name),* }
        impl Action {
            pub const ALL: &[Action] = &[$(Action::$name),*];
            pub fn label(self) -> &'static str {
                match self { $(Action::$name => $label),* }
            }
        }
    };
}
actions! {
    Up "Walk up", Down "Walk down", Left "Walk left", Right "Walk right",
    Attack "Attack", Skill1 "Skill 1", Skill2 "Skill 2", Skill3 "Skill 3", Skill4 "Skill 4",
    Dodge "Dodge", #[serde(alias = "toll")] Pour "Empty the bowl", Drink "Drink from the flask", Use "Take, help, open", Ping "Point at something", Errand "Which errand is shown", Bag "Bag and other tabs", Map "Map", Menu "Menu",
    Yes "Accept a request", No "Refuse a request",
}

/// Something that can be pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Button {
    Key(i32),
    Mouse(u8),
    Pad(u8),
    /// Trigger or stick; `true`: towards less.
    Axis(u8, bool),
}

impl Button {
    pub fn is_pad(self) -> bool {
        matches!(self, Button::Pad(_) | Button::Axis(..))
    }
}

pub mod key {
    //! Godot's numbers.
    pub const SPECIAL: i32 = 1 << 22;
    pub const ESCAPE: i32 = SPECIAL | 1;
    pub const TAB: i32 = SPECIAL | 2;
    pub const BACKSPACE: i32 = SPECIAL | 4;
    pub const ENTER: i32 = SPECIAL | 5;
    pub const LEFT: i32 = SPECIAL | 15;
    pub const UP: i32 = SPECIAL | 16;
    pub const RIGHT: i32 = SPECIAL | 17;
    pub const DOWN: i32 = SPECIAL | 18;
    pub const PAGE_UP: i32 = SPECIAL | 19;
    pub const PAGE_DOWN: i32 = SPECIAL | 20;
    pub const SHIFT: i32 = SPECIAL | 21;
    pub const CTRL: i32 = SPECIAL | 22;
    pub const META: i32 = SPECIAL | 23;
    pub const ALT: i32 = SPECIAL | 24;
    pub const SPACE: i32 = 32;
}

/// The same on every keyboard layout: physical keys. What stands on them the engine knows.
pub fn key_name(k: i32) -> String {
    match k {
        key::SPACE => "Spc".into(),
        key::ESCAPE => "Esc".into(),
        key::TAB => "Tab".into(),
        key::BACKSPACE => "Bksp".into(),
        key::ENTER => "Enter".into(),
        key::LEFT => "Left".into(),
        key::UP => "Up".into(),
        key::RIGHT => "Right".into(),
        key::DOWN => "Down".into(),
        key::SHIFT => "Shift".into(),
        key::CTRL => "Ctrl".into(),
        key::META => "Meta".into(),
        key::ALT => "Alt".into(),
        k if (33..127).contains(&k) => char::from(k as u8).to_string(),
        k if (key::SPECIAL | 28..=key::SPECIAL | 51).contains(&k) => {
            format!("F{}", (k & 0xff) - 27)
        }
        k => format!("Key {}", k & 0xffff),
    }
}

pub fn name(b: Button) -> String {
    match b {
        Button::Key(k) => key_name(k),
        Button::Mouse(1) => "LMB".into(),
        Button::Mouse(2) => "RMB".into(),
        Button::Mouse(3) => "MMB".into(),
        Button::Mouse(n) => format!("M{n}"),
        Button::Pad(n) => match n {
            0 => "A",
            1 => "B",
            2 => "X",
            3 => "Y",
            4 => "Back",
            5 => "Guide",
            6 => "Start",
            7 => "LS",
            8 => "RS",
            9 => "LB",
            10 => "RB",
            11 => "D-Up",
            12 => "D-Dn",
            13 => "D-Lt",
            14 => "D-Rt",
            _ => "Pad",
        }
        .into(),
        Button::Axis(4, _) => "LT".into(),
        Button::Axis(5, _) => "RT".into(),
        Button::Axis(a, less) => format!("Ax{a}{}", if less { "-" } else { "+" }),
    }
}

/// For each action a key or mouse button, and one of the pad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bindings {
    pub desk: BTreeMap<Action, Button>,
    pub pad: BTreeMap<Action, Button>,
}

impl Default for Bindings {
    fn default() -> Self {
        use Action as A;
        use Button::{Axis, Key, Mouse, Pad};
        let c = |c: char| Key(c as i32);
        Self {
            desk: BTreeMap::from([
                (A::Up, c('W')),
                (A::Down, c('S')),
                (A::Left, c('A')),
                (A::Right, c('D')),
                (A::Attack, Mouse(1)),
                (A::Skill1, Mouse(2)),
                (A::Skill2, c('1')),
                (A::Skill3, c('2')),
                (A::Skill4, c('3')),
                (A::Dodge, Key(key::SPACE)),
                (A::Pour, c('Q')),
                (A::Drink, c('R')),
                (A::Use, c('E')),
                (A::Ping, Mouse(3)),
                (A::Errand, c('F')),
                (A::Bag, Key(key::TAB)),
                (A::Map, c('M')),
                (A::Menu, Key(key::ESCAPE)),
                (A::Yes, c('T')),
                (A::No, c('N')),
            ]),
            pad: BTreeMap::from([
                (A::Up, Axis(1, true)),
                (A::Down, Axis(1, false)),
                (A::Left, Axis(0, true)),
                (A::Right, Axis(0, false)),
                (A::Attack, Pad(2)),
                (A::Skill1, Pad(3)),
                (A::Skill2, Pad(10)),
                (A::Skill3, Pad(9)),
                (A::Skill4, Axis(5, false)),
                (A::Dodge, Pad(0)),
                (A::Pour, Axis(4, false)),
                (A::Drink, Pad(7)),
                (A::Use, Pad(1)),
                (A::Ping, Pad(8)),
                (A::Errand, Pad(12)),
                (A::Bag, Pad(4)),
                (A::Map, Pad(11)),
                (A::Menu, Pad(6)),
                (A::Yes, Pad(14)),
                (A::No, Pad(13)),
            ]),
        }
    }
}

impl Bindings {
    /// A file from an older version may lack something.
    pub fn complete(&mut self) {
        let whole = Self::default();
        for (mine, all) in [(&mut self.desk, whole.desk), (&mut self.pad, whole.pad)] {
            for (a, b) in all {
                // (Not if somebody has given that button to something else.)
                if !mine.values().any(|x| *x == b) {
                    mine.entry(a).or_insert(b);
                }
            }
        }
        // (The flask is newer than many of these files, and nobody can do without it.)
        for (mine, some) in [
            (
                &mut self.desk,
                ["F", "C", "G", "V", "X"].map(|k| Button::Key(i32::from(k.as_bytes()[0]))),
            ),
            (&mut self.pad, [12, 8, 11, 13, 14].map(Button::Pad)),
        ] {
            let free = some.into_iter().find(|b| !mine.values().any(|x| x == b));
            if let Some(b) = free {
                mine.entry(Action::Drink).or_insert(b);
            }
        }
    }

    pub fn of(&self, a: Action, pad: bool) -> Option<Button> {
        if pad { &self.pad } else { &self.desk }.get(&a).copied()
    }

    /// Whoever had the button before gets the one that is free now, so that nothing is ever without.
    pub fn set(&mut self, a: Action, b: Button) {
        let all = if b.is_pad() {
            &mut self.pad
        } else {
            &mut self.desk
        };
        let old = all.insert(a, b);
        let other = all.iter().find(|(x, y)| **x != a && **y == b).map(|x| *x.0);
        if let (Some(o), Some(old)) = (other, old) {
            all.insert(o, old);
        }
    }
}

/// What is held and was pressed. A press shorter than a frame is not lost.
#[derive(Debug, Default)]
pub struct Buttons {
    held: BTreeSet<Button>,
    /// Held, but the press has been used up: does nothing more until it is let go.
    spent: BTreeSet<Button>,
    pressed: Vec<Button>,
    axes: BTreeMap<u8, f32>,
    /// Whether the pad was used last. Decides which names are shown.
    pub pad: bool,
    pub mouse: (f32, f32),
    pub mouse_moved: bool,
    /// Letters for a text field; `\u{8}`: delete.
    pub typed: Vec<char>,
}

/// A stick counts as pressed from here, and no more below 0.4.
const DEEP: f32 = 0.55;
const DEAD: f32 = 0.22;

impl Buttons {
    pub fn down(&mut self, b: Button) {
        if self.held.insert(b) {
            self.pressed.push(b);
        }
        self.pad = b.is_pad();
    }

    pub fn up(&mut self, b: Button) {
        self.held.remove(&b);
        self.spent.remove(&b);
    }

    pub fn axis(&mut self, axis: u8, v: f32) {
        self.axes.insert(axis, v);
        for less in [false, true] {
            let b = Button::Axis(axis, less);
            let deep = if less { -v } else { v };
            if deep > DEEP {
                self.down(b);
            } else if deep < 0.4 {
                self.up(b);
            }
        }
    }

    pub fn point(&mut self, x: f32, y: f32) {
        // (A mouse that trembles does not take the pad's place.)
        let (dx, dy) = (x - self.mouse.0, y - self.mouse.1);
        if dx.abs() + dy.abs() > 1.5 {
            self.pad = false;
            self.mouse_moved = true;
        }
        self.mouse = (x, y);
    }

    /// The window has lost the keyboard: nothing is held any more.
    pub fn let_go(&mut self) {
        self.held.clear();
        self.spent.clear();
        self.pressed.clear();
        self.axes.clear();
    }

    /// At the end of each frame.
    pub fn next(&mut self) {
        self.pressed.clear();
        self.typed.clear();
        self.mouse_moved = false;
    }

    pub fn pressed(&self) -> &[Button] {
        &self.pressed
    }

    pub fn was(&self, b: Button) -> bool {
        self.pressed.contains(&b)
    }

    pub fn is(&self, b: Button) -> bool {
        self.held.contains(&b)
    }

    pub fn holds(&self, k: &Bindings, a: Action) -> bool {
        // (Pressed and let go within one frame counts for that frame.)
        let on = |b: Option<Button>| {
            b.is_some_and(|b| (self.is(b) && !self.spent.contains(&b)) || self.was(b))
        };
        on(k.of(a, false)) || on(k.of(a, true))
    }

    pub fn hits(&self, k: &Bindings, a: Action) -> bool {
        let on = |b: Option<Button>| b.is_some_and(|b| self.was(b));
        on(k.of(a, false)) || on(k.of(a, true))
    }

    /// Takes a press away, so that nobody else acts on it, also not while the button is still held.
    pub fn eat(&mut self) {
        self.spent.extend(&self.held);
        self.pressed.clear();
        self.typed.clear();
    }

    fn stick(&self, x: u8) -> (f32, f32) {
        let of = |a| self.axes.get(&a).copied().unwrap_or(0.0);
        let (x, y) = (of(x), of(x + 1));
        let l = x.hypot(y);
        if l < DEAD {
            return (0.0, 0.0);
        }
        // From nothing at the edge of the dead zone to everything a little before the end.
        let k = ((l - DEAD) / (0.92 - DEAD)).min(1.0) / l;
        (x * k, y * k)
    }

    /// Where to walk: at most 1 long, slower with a stick held gently.
    pub fn go(&self, k: &Bindings) -> (f32, f32) {
        if self.pad {
            let s = self.stick(0);
            if s != (0.0, 0.0) {
                return s;
            }
        }
        let on = |a| {
            let b = k.of(a, self.pad);
            // (The stick has been asked already.)
            let stick = matches!(b, Some(Button::Axis(..)));
            f32::from(u8::from(!stick && b.is_some_and(|b| self.is(b))))
        };
        let x = on(Action::Right) - on(Action::Left);
        let y = on(Action::Down) - on(Action::Up);
        let l = x.hypot(y).max(1.0);
        (x / l, y / l)
    }

    /// Where the right stick points to, if it does.
    pub fn look(&self) -> Option<(f32, f32)> {
        let s = self.stick(2);
        (s != (0.0, 0.0)).then_some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_has_a_button_with_a_name() {
        let b = Bindings::default();
        for a in Action::ALL {
            for pad in [false, true] {
                let x = b.of(*a, pad).unwrap();
                assert!(!name(x).is_empty() && x.is_pad() == pad);
                let same = |m: &BTreeMap<Action, Button>| m.values().filter(|y| **y == x).count();
                assert_eq!(same(&b.desk) + same(&b.pad), 1, "{a:?}");
            }
        }
        assert_eq!(key_name(key::SPECIAL | 28), "F1");
        assert_eq!(key_name(key::SPECIAL | 39), "F12");
    }

    #[test]
    fn a_new_button_changes_places_with_the_old_one() {
        let mut b = Bindings::default();
        let (q, e) = (Button::Key('Q' as i32), Button::Key('E' as i32));
        b.set(Action::Pour, e);
        assert_eq!(b.of(Action::Pour, false), Some(e));
        assert_eq!(b.of(Action::Use, false), Some(q));
        assert_eq!(b.pad, Bindings::default().pad);
        let text = serde_json::to_string(&b).unwrap();
        assert_eq!(serde_json::from_str::<Bindings>(&text).unwrap(), b);
        let mut old: Bindings = serde_json::from_str(r#"{"desk": {}}"#).unwrap();
        old.complete();
        assert_eq!(old, Bindings::default());
    }

    /// Whoever has set their buttons before there was a flask gets one for it, whatever they have given away.
    #[test]
    fn an_older_file_gets_a_button_for_the_flask() {
        let mut old = Bindings::default();
        old.desk.remove(&Action::Drink);
        old.pad.remove(&Action::Drink);
        old.desk.insert(Action::Pour, Button::Key('R' as i32));
        old.pad.insert(Action::Ping, Button::Pad(7));
        old.complete();
        assert_eq!(old.of(Action::Drink, false), Some(Button::Key('C' as i32)));
        assert_eq!(old.of(Action::Drink, true), Some(Button::Pad(8)));
    }

    #[test]
    fn a_short_press_counts_once_and_a_lost_window_lets_go() {
        let (k, mut b) = (Bindings::default(), Buttons::default());
        let space = Button::Key(key::SPACE);
        b.down(space);
        b.up(space);
        assert!(b.hits(&k, Action::Dodge) && b.holds(&k, Action::Dodge));
        b.next();
        assert!(!b.hits(&k, Action::Dodge) && !b.holds(&k, Action::Dodge));
        b.down(Button::Key('W' as i32));
        b.next();
        assert_eq!(b.go(&k), (0.0, -1.0));
        b.let_go();
        assert_eq!(b.go(&k), (0.0, 0.0));
    }

    #[test]
    fn sticks_have_a_dead_zone_and_the_last_device_counts() {
        let (k, mut b) = (Bindings::default(), Buttons::default());
        b.axis(0, 0.1);
        assert!(!b.pad && b.go(&k) == (0.0, 0.0));
        b.axis(0, 0.95);
        assert!(b.pad && b.go(&k).0 > 0.99);
        b.axis(5, 1.0);
        assert!(b.hits(&k, Action::Skill4));
        b.next();
        b.axis(5, 0.8);
        assert!(!b.hits(&k, Action::Skill4), "once for each pull");
        b.point(0.5, 0.5);
        assert!(b.pad, "a trembling mouse");
        b.point(40.0, 0.0);
        assert!(!b.pad);
        b.down(Button::Key('D' as i32));
        b.down(Button::Key('S' as i32));
        let (x, y) = b.go(&k);
        assert!((x.hypot(y) - 1.0).abs() < 1e-3, "no faster aslant");
    }
}
