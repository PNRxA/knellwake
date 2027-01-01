//! The keyboard on the screen, for whoever has only a pad: its keys, how one moves about on them, and what becomes of the line.
//!
//! Knows no engine and draws nothing (`game/keys.rs`). Nothing in here can be printed: a code belongs into no log.

use super::buttons::{Button, Buttons};
use super::saves::in_names;

/// What is being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Name,
    /// A friend's code: only the signs that codes are made of.
    Code,
    Gold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Sign(char),
    /// The next letter large, or small if it would have been large.
    Caps,
    Space,
    Delete,
    Paste,
    Done,
}

/// A key and where it is in its row, in widths of a letter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub key: Key,
    pub x: f32,
    pub w: f32,
}

/// Something that happens to the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stroke {
    /// From the keys on the screen; large or small is still to be decided.
    Key(char),
    /// From a real keyboard, as it is.
    Typed(char),
    Delete,
    Left,
    Right,
    Paste,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ends {
    /// It is finished.
    Done,
    /// Put away. What was written stays.
    Close,
}

/// How long a name is, and a code without its dash.
const NAME: usize = 16;
pub const CODE: usize = 8;

/// The signs of a code. (Nothing that looks like something else: no I, L, O, U.)
const SIGNS: [&str; 4] = ["01234567", "89ABCDEF", "GHJKMNPQ", "RSTVWXYZ"];

impl Kind {
    /// The sign as it is written down here, if it can be.
    fn takes(self, c: char) -> Option<char> {
        match self {
            Kind::Name => in_names(c).then_some(c),
            Kind::Gold => c.is_ascii_digit().then_some(c),
            Kind::Code => {
                let c = match c.to_ascii_uppercase() {
                    'O' => '0',
                    'I' | 'L' => '1',
                    'U' => 'V',
                    c => c,
                };
                SIGNS.iter().any(|r| r.contains(c)).then_some(c)
            }
        }
    }

    fn most(self) -> usize {
        match self {
            Kind::Name => NAME,
            Kind::Code => CODE,
            Kind::Gold => 9,
        }
    }

    /// Only what belongs there.
    pub fn tidy(self, s: &str) -> String {
        let all = s.chars().filter_map(|c| self.takes(c));
        all.take(self.most()).collect()
    }
}

/// All keys, from above. `paste`: there is something to paste.
pub fn rows(kind: Kind, paste: bool) -> Vec<Vec<Spot>> {
    let signs = |s: &str| s.chars().map(|c| (Key::Sign(c), 1.0)).collect::<Vec<_>>();
    let all = match kind {
        Kind::Name => {
            let mut four = signs("zxcvbnm-");
            four.push((Key::Delete, 2.0));
            let mut five = signs("àäèéêöü");
            five.push((Key::Caps, 3.0));
            vec![
                signs("1234567890"),
                signs("qwertyuiop"),
                signs("asdfghjkl'"),
                four,
                five,
                vec![(Key::Space, 6.0), (Key::Done, 4.0)],
            ]
        }
        Kind::Code => {
            let mut all: Vec<_> = SIGNS.iter().map(|r| signs(r)).collect();
            all.push(if paste {
                vec![(Key::Delete, 2.5), (Key::Paste, 3.0), (Key::Done, 2.5)]
            } else {
                vec![(Key::Delete, 4.0), (Key::Done, 4.0)]
            });
            all
        }
        Kind::Gold => vec![
            signs("789"),
            signs("456"),
            signs("123"),
            vec![(Key::Sign('0'), 1.0), (Key::Delete, 2.0)],
            vec![(Key::Done, 3.0)],
        ],
    };
    let placed = |r: Vec<(Key, f32)>| {
        let mut x = 0.0;
        let mut one = |(key, w)| {
            x += w;
            Spot { key, x: x - w, w }
        };
        r.into_iter().map(&mut one).collect()
    };
    all.into_iter().map(placed).collect()
}

pub struct Keyboard {
    pub kind: Kind,
    /// Row and key that have the focus.
    pub at: (usize, usize),
    /// The next letter the other way.
    caps: bool,
    pub paste: bool,
    /// A button that goes on working while it is held, and when it does so again.
    held: Option<(Button, f32)>,
    /// Seconds since it was finished too early.
    pub wrong: f32,
}

const DELETE: Button = Button::Pad(2);
const LEFT: Button = Button::Pad(9);
const RIGHT: Button = Button::Pad(10);

impl Keyboard {
    pub fn new(kind: Kind, paste: bool) -> Self {
        let mut k = Self {
            kind,
            at: (0, 0),
            caps: false,
            paste,
            held: None,
            wrong: 9.0,
        };
        let first = match kind {
            Kind::Name => 'g',
            Kind::Code => '9',
            Kind::Gold => '5',
        };
        k.at = k.find(Key::Sign(first)).unwrap_or_default();
        k
    }

    pub fn rows(&self) -> Vec<Vec<Spot>> {
        rows(self.kind, self.paste)
    }

    fn find(&self, key: Key) -> Option<(usize, usize)> {
        let all = self.rows().into_iter().enumerate();
        let mut of = all.filter_map(|(y, r)| Some((y, r.iter().position(|s| s.key == key)?)));
        of.next()
    }

    pub fn on(&self) -> Option<Key> {
        Some(self.rows().get(self.at.0)?.get(self.at.1)?.key)
    }

    /// Where a press on the cross leads from there; round and round.
    fn beyond(&self, (y, i): (usize, usize), go: (i32, i32)) -> (usize, usize) {
        let all = self.rows();
        let turn = |i: usize, by: i32, n: usize| (i as i32 + by).rem_euclid(n as i32) as usize;
        let mid = |s: &Spot| s.x + s.w / 2.0;
        let i = turn(i, go.0, all[y].len());
        if go.1 == 0 {
            return (y, i);
        }
        let from = mid(&all[y][i]);
        let y = turn(y, go.1, all.len());
        // (What lies under it, then what is nearest.)
        let off =
            |s: &Spot| ((mid(s) - from).abs() - s.w / 2.0).max(0.0) + (mid(s) - from).abs() * 0.01;
        let best = all[y].iter().enumerate();
        let best = best.min_by(|a, b| off(a.1).total_cmp(&off(b.1)));
        (y, best.map_or(0, |b| b.0))
    }

    /// The first press on the shortest way to this key; (0, 0): there. (For the smoke run.)
    pub fn way_to(&self, key: Key) -> Option<(i32, i32)> {
        let to = self.find(key)?;
        let mut seen = vec![self.at];
        let mut open = std::collections::VecDeque::from([(self.at, (0, 0))]);
        while let Some((at, first)) = open.pop_front() {
            if at == to {
                return Some(first);
            }
            for go in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let next = self.beyond(at, go);
                if !seen.contains(&next) {
                    seen.push(next);
                    open.push_back((next, if first == (0, 0) { go } else { first }));
                }
            }
        }
        None
    }

    /// One frame. `go`: where the stick or the cross leads, already slowed down.
    pub fn step(&mut self, b: &Buttons, go: (i32, i32), dt: f32) -> (Vec<Stroke>, Option<Ends>) {
        self.wrong += dt;
        if go != (0, 0) {
            self.at = self.beyond(self.at, go);
        }
        let mut out = Vec::new();
        for (x, s) in [
            (DELETE, Stroke::Delete),
            (LEFT, Stroke::Left),
            (RIGHT, Stroke::Right),
        ] {
            if b.was(x) {
                self.held = Some((x, 0.4));
                out.push(s);
            } else if let Some((h, left)) = &mut self.held
                && *h == x
                && b.is(x)
            {
                *left -= dt;
                if *left <= 0.0 {
                    *left = 0.08;
                    out.push(s);
                }
            }
        }
        if b.was(Button::Pad(3)) && self.kind == Kind::Name {
            out.push(Stroke::Key(' '));
        }
        let mut ends = None;
        if b.was(Button::Pad(0)) {
            match self.on() {
                Some(Key::Sign(c)) => out.push(Stroke::Key(c)),
                Some(Key::Space) => out.push(Stroke::Key(' ')),
                Some(Key::Delete) => out.push(Stroke::Delete),
                Some(Key::Paste) => out.push(Stroke::Paste),
                Some(Key::Caps) => self.caps = !self.caps,
                Some(Key::Done) => ends = Some(Ends::Done),
                None => {}
            }
        }
        if b.was(Button::Pad(6)) {
            ends = Some(Ends::Done);
        }
        if b.was(Button::Pad(1)) {
            ends = Some(Ends::Close);
        }
        (out, ends)
    }

    /// Whether the next letter is a large one: every word of a name begins with one.
    pub fn large(&self, before: &str) -> bool {
        let begins = before.is_empty() || before.ends_with([' ', '-']);
        self.kind == Kind::Name && begins != self.caps
    }

    /// The sign on this key as it would be written now. (Names have no large letters with dots and strokes.)
    pub fn cased(&self, c: char, before: &str) -> char {
        if self.large(before) {
            c.to_ascii_uppercase()
        } else {
            c
        }
    }
}

/// A line and where in it one writes, in signs from its beginning.
pub fn edit(kind: Kind, keys: Option<&mut Keyboard>, s: &mut String, at: &mut usize, by: Stroke) {
    let all: Vec<char> = s.chars().collect();
    *at = (*at).min(all.len());
    let (before, after) = all.split_at(*at);
    let mut before: String = before.iter().collect();
    let after: String = after.iter().collect();
    let c = match by {
        Stroke::Left => {
            *at = at.saturating_sub(1);
            return;
        }
        Stroke::Right => {
            *at = (*at + 1).min(all.len());
            return;
        }
        Stroke::Paste => return,
        Stroke::Delete => {
            if before.pop().is_some() {
                *at -= 1;
                *s = before + &after;
            }
            return;
        }
        Stroke::Typed(c) => c,
        Stroke::Key(c) => {
            let large = keys.as_ref().map_or(c, |k| k.cased(c, &before));
            if let Some(k) = keys.filter(|_| c.is_alphabetic()) {
                k.caps = false;
            }
            large
        }
    };
    // (A name does not begin with a space.)
    let good = kind.takes(c).filter(|c| *c != ' ' || !before.is_empty());
    if let Some(c) = good.filter(|_| all.len() < kind.most()) {
        before.push(c);
        *at += 1;
        *s = before + &after;
    }
}

/// A code as it is read: with a dash in the middle.
pub fn dashed(code: &str) -> String {
    match code.char_indices().nth(CODE / 2) {
        Some((i, _)) => format!("{}-{}", &code[..i], &code[i..]),
        None => code.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::saves::tidy_name;
    use crate::net::tunnel::tidy_code;

    const KINDS: [(Kind, bool); 4] = [
        (Kind::Name, false),
        (Kind::Code, false),
        (Kind::Code, true),
        (Kind::Gold, false),
    ];

    /// Somebody with a pad who wants these words.
    struct Hand {
        k: Keyboard,
        b: Buttons,
        s: String,
        at: usize,
        ends: Option<Ends>,
    }

    impl Hand {
        fn new(kind: Kind) -> Self {
            Self {
                k: Keyboard::new(kind, false),
                b: Buttons::default(),
                s: String::new(),
                at: 0,
                ends: None,
            }
        }
        fn press(&mut self, n: u8) {
            self.b.down(Button::Pad(n));
            let (all, ends) = self.k.step(&self.b, (0, 0), 0.016);
            for s in all {
                edit(self.k.kind, Some(&mut self.k), &mut self.s, &mut self.at, s);
            }
            self.ends = ends;
            self.b.up(Button::Pad(n));
            self.b.next();
        }
        fn key(&mut self, key: Key) {
            for _ in 0..40 {
                let go = self.k.way_to(key).expect("a way to every key");
                if go == (0, 0) {
                    return self.press(0);
                }
                self.k.step(&self.b, go, 0.016);
            }
            panic!("{key:?} is never reached");
        }
        fn write(&mut self, s: &str) {
            s.chars().for_each(|c| self.key(Key::Sign(c)));
        }
    }

    #[test]
    fn the_cross_leads_to_every_key_from_every_key() {
        for (kind, paste) in KINDS {
            let mut k = Keyboard::new(kind, paste);
            let all = k.rows();
            let wide = |r: &Vec<Spot>| r.last().map_or(0.0, |s| s.x + s.w);
            assert!(all.iter().all(|r| wide(r) == wide(&all[0])), "{kind:?}");
            for (y, r) in all.iter().enumerate() {
                for (i, from) in r.iter().enumerate() {
                    k.at = (y, i);
                    for s in all.iter().flatten() {
                        assert!(k.way_to(s.key).is_some(), "{kind:?}: {:?}", s.key);
                    }
                    // Down and up again is where one was, among keys as wide as each other.
                    let down = k.beyond((y, i), (0, 1));
                    if from.w == 1.0 && all[down.0][down.1].w == 1.0 {
                        assert_eq!(k.beyond(down, (0, -1)), (y, i));
                    }
                }
            }
        }
    }

    #[test]
    fn all_that_can_be_in_a_name_or_a_code_is_there_and_nothing_else() {
        let has = |kind, c| {
            let all = rows(kind, false);
            all.iter().flatten().any(|s| s.key == Key::Sign(c))
        };
        for c in (32..0x250u32).filter_map(char::from_u32) {
            let name =
                !tidy_name(&format!("a{c}a")).eq("aa") && c != ' ' && !c.is_ascii_uppercase();
            assert_eq!(has(Kind::Name, c), name, "{c:?}");
            // (Those that are taken for another one are not offered.)
            let code = tidy_code(&c.to_string().repeat(CODE));
            let same = code.is_some_and(|x| x.starts_with(c));
            assert_eq!(has(Kind::Code, c), same, "{c:?}");
        }
    }

    #[test]
    fn a_name_is_written_with_large_letters_where_words_begin() {
        let mut h = Hand::new(Kind::Name);
        h.press(3);
        assert_eq!(h.s, "", "no space at the beginning");
        h.write("mab");
        h.press(3);
        h.write("o'dell-fay");
        assert_eq!(h.s, "Mab O'dell-Fay");
        h.key(Key::Caps);
        h.write("no");
        assert_eq!(h.s, "Mab O'dell-FayNo");
        h.write("x");
        assert_eq!(h.s.chars().count(), NAME, "no more than there is room for");
        assert_eq!(tidy_name(&h.s), h.s);
    }

    #[test]
    fn the_shoulders_move_about_in_the_line() {
        let mut h = Hand::new(Kind::Name);
        h.write("ana");
        h.press(9);
        h.press(9);
        h.press(2);
        assert_eq!((h.s.as_str(), h.at), ("na", 0));
        h.press(2);
        h.press(9);
        h.write("e");
        assert_eq!((h.s.as_str(), h.at), ("Ena", 1));
        (0..9).for_each(|_| h.press(10));
        h.press(2);
        assert_eq!(h.s, "En");
        // Held, it goes on deleting.
        h.b.down(Button::Pad(2));
        let mut n = 0;
        for _ in 0..60 {
            n += h.k.step(&h.b, (0, 0), 0.016).0.len();
            h.b.next();
        }
        assert!((5..10).contains(&n), "{n}");
    }

    #[test]
    fn a_code_is_written_sign_by_sign_and_read_with_a_dash() {
        let mut h = Hand::new(Kind::Code);
        h.write("2B2B2B2B2");
        assert_eq!(h.s, "2B2B2B2B");
        assert_eq!(tidy_code(&h.s), Some(dashed(&h.s)));
        assert_eq!(
            (dashed("2B2"), dashed("2B2B")),
            ("2B2".into(), "2B2B".into())
        );
        // By a real keyboard, with everything people put in between.
        let mut s = String::new();
        let mut at = 0;
        for c in "o2b-2 b2".chars() {
            edit(Kind::Code, None, &mut s, &mut at, Stroke::Typed(c));
        }
        assert_eq!(s, "02B2B2");
        assert_eq!(Kind::Code.tidy("2b2b-2b2b and more"), "2B2B2B2B");
    }

    #[test]
    fn start_finishes_and_b_puts_it_away_with_all_that_was_written() {
        for (kind, _) in KINDS {
            let mut h = Hand::new(kind);
            h.write("12");
            h.press(1);
            assert_eq!((h.ends, h.s.as_str()), (Some(Ends::Close), "12"));
            h.press(6);
            assert_eq!((h.ends, h.s.as_str()), (Some(Ends::Done), "12"));
            h.key(Key::Done);
            assert_eq!(h.ends, Some(Ends::Done));
        }
    }
}
