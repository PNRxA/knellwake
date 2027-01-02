//! The window with tabs, and the short menu beside it: which press leads where. Only decides; what is drawn is in `game/window.rs`.

use super::buttons::{Action, Bindings, Button, Buttons, key};

/// In the order in which they stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Bag,
    Skills,
    Tree,
    Map,
    Diary,
    Friends,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Bag,
        Tab::Skills,
        Tab::Tree,
        Tab::Map,
        Tab::Diary,
        Tab::Friends,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tab::Bag => "Bag",
            Tab::Skills => "Skills",
            Tab::Tree => "Tree",
            Tab::Map => "Map",
            Tab::Diary => "Diary",
            Tab::Friends => "Friends",
        }
    }

    /// So many further; after the last comes the first.
    pub fn next(self, by: i32) -> Tab {
        let at = Self::ALL.iter().position(|t| *t == self).unwrap_or(0);
        Self::ALL[turned(at, by, Self::ALL.len())]
    }
}

/// The page so many further, round and round.
pub fn turned(at: usize, by: i32, of: usize) -> usize {
    (at as i32 + by).rem_euclid(of.max(1) as i32) as usize
}

/// Where one is when something is pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    World,
    /// In the window. `part`: inside something of that tab, from where one step back leads to the tab itself.
    Window {
        tab: Tab,
        part: bool,
    },
    /// The short menu.
    Start,
    /// A window of its own: a stone, a trade, a question, the settings.
    Elsewhere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum To {
    World,
    Tab(Tab),
    Start,
}

/// Left and right shoulder, or Q and E: one page back, one on.
pub fn turns(b: &Buttons) -> i32 {
    let on = |pad: u8, c: char| i32::from(b.was(Button::Pad(pad)) || b.was(Button::Key(c as i32)));
    on(10, 'E') - on(9, 'Q')
}

/// What the buttons that turn pages are called.
pub fn turn_names(pad: bool) -> [&'static str; 2] {
    if pad { ["LB", "RB"] } else { ["Q", "E"] }
}

pub fn goes_back(b: &Buttons) -> bool {
    b.was(Button::Key(key::ESCAPE)) || b.was(Button::Pad(1))
}

/// Buttons that lead from thing to thing in a window.
fn steps(b: Button) -> bool {
    const ARROWS: [i32; 4] = [key::LEFT, key::RIGHT, key::UP, key::DOWN];
    matches!(b, Button::Pad(11..=14) | Button::Axis(0 | 1, _))
        || matches!(b, Button::Key(k) if ARROWS.contains(&k))
}

/// Where what was pressed leads. `last`: the tab that was open last.
pub fn pressed(b: &Buttons, k: &Bindings, at: At, last: Tab) -> Option<To> {
    let hits = |a| b.hits(k, a);
    let (window, start, back) = (hits(Action::Bag), hits(Action::Menu), goes_back(b));
    // (The cross moves about in a tab, whatever else it is bound to. Only on the open map there is nothing for it to do.)
    let leads = |a, free: bool| {
        let own = [false, true].into_iter().filter_map(|pad| k.of(a, pad));
        own.into_iter().any(|x| b.was(x) && (free || !steps(x)))
    };
    match at {
        At::World if start => Some(To::Start),
        At::World if window => Some(To::Tab(last)),
        At::World if hits(Action::Map) => Some(To::Tab(Tab::Map)),
        At::Window { tab, part: true } if back => Some(To::Tab(tab)),
        At::Window { .. } if back => Some(To::World),
        At::Window { tab, part } => {
            let free = tab == Tab::Map && !part;
            if leads(Action::Bag, free) {
                return Some(To::World);
            }
            if leads(Action::Map, free) {
                return Some(if tab == Tab::Map {
                    To::World
                } else {
                    To::Tab(Tab::Map)
                });
            }
            if start {
                return Some(To::Start);
            }
            let by = turns(b);
            (by != 0).then(|| To::Tab(tab.next(by)))
        }
        // (Escape is both; back is for the menu itself to say.)
        At::Start if start && !back => Some(To::World),
        At::Start if leads(Action::Bag, false) => Some(To::Tab(last)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SELECT: Button = Button::Pad(4);
    const START: Button = Button::Pad(6);
    const LB: Button = Button::Pad(9);
    const RB: Button = Button::Pad(10);
    const B: Button = Button::Pad(1);
    const UP: Button = Button::Pad(11);

    /// Somebody with buttons in their hands, and the game as it answers them.
    struct Hand {
        b: Buttons,
        k: Bindings,
        at: At,
        last: Tab,
    }

    impl Hand {
        fn new() -> Self {
            Self {
                b: Buttons::default(),
                k: Bindings::default(),
                at: At::World,
                last: Tab::Bag,
            }
        }
        fn frame(&mut self) {
            if let Some(to) = pressed(&self.b, &self.k, self.at, self.last) {
                self.at = match to {
                    To::World => At::World,
                    To::Start => At::Start,
                    To::Tab(tab) => {
                        self.last = tab;
                        At::Window { tab, part: false }
                    }
                };
                // (As `Game::go` does.)
                self.b.eat();
            }
            self.b.next();
        }
        /// Pressed, held for so many frames, let go, and a few frames more. The place must be reached with the press, and stay.
        fn press(&mut self, x: Button, held: usize) -> At {
            self.b.down(x);
            if held == 0 {
                self.b.up(x);
            }
            self.frame();
            let first = self.at;
            for i in 0..held + 4 {
                if i + 1 == held {
                    self.b.up(x);
                }
                self.frame();
                assert_eq!(self.at, first, "{x:?} held {held}, frame {i}");
            }
            first
        }
    }

    fn on(tab: Tab) -> At {
        At::Window { tab, part: false }
    }

    #[test]
    fn select_opens_the_window_and_it_stays_open() {
        for held in [0, 1, 2, 9, 60] {
            for x in [SELECT, Button::Key(key::TAB)] {
                let mut h = Hand::new();
                assert_eq!(h.press(x, held), on(Tab::Bag));
                assert_eq!(h.press(x, held), At::World, "and closes it");
            }
        }
    }

    #[test]
    fn the_shoulders_turn_the_tabs_round_and_round() {
        for (left, right) in [(LB, RB), (Button::Key('Q' as i32), Button::Key('E' as i32))] {
            let mut h = Hand::new();
            assert_eq!(h.press(right, 3), At::World, "nothing in the world");
            h.press(SELECT, 3);
            for t in [
                Tab::Skills,
                Tab::Tree,
                Tab::Map,
                Tab::Diary,
                Tab::Friends,
                Tab::Bag,
                Tab::Skills,
            ] {
                assert_eq!(h.press(right, 3), on(t));
            }
            for t in [Tab::Bag, Tab::Friends, Tab::Diary] {
                assert_eq!(h.press(left, 3), on(t));
            }
            assert_eq!(h.press(B, 3), At::World);
            assert_eq!(h.press(SELECT, 3), on(Tab::Diary), "the last one again");
        }
    }

    #[test]
    fn b_closes_the_window_or_steps_out_of_a_part() {
        for x in [B, Button::Key(key::ESCAPE)] {
            for tab in Tab::ALL {
                let mut h = Hand::new();
                h.at = At::Window { tab, part: true };
                assert_eq!(h.press(x, 5), on(tab));
                assert_eq!(h.press(x, 5), At::World);
            }
        }
        // (In the world B is for using things.)
        assert_eq!(Hand::new().press(B, 5), At::World);
    }

    #[test]
    fn start_opens_the_short_menu_and_never_the_tabs() {
        for held in [0, 1, 20] {
            let mut h = Hand::new();
            assert_eq!(h.press(START, held), At::Start);
            assert_eq!(h.press(RB, held), At::Start, "no tabs there");
            assert_eq!(h.press(START, held), At::World);
            h.press(SELECT, held);
            assert_eq!(h.press(START, held), At::Start);
            assert_eq!(h.press(SELECT, held), on(Tab::Bag));
        }
        // Escape opens it from the world; in it the menu itself goes back.
        let mut h = Hand::new();
        assert_eq!(h.press(Button::Key(key::ESCAPE), 4), At::Start);
        assert_eq!(h.press(Button::Key(key::ESCAPE), 4), At::Start);
    }

    #[test]
    fn a_direct_key_opens_its_tab_and_closes_it() {
        for x in [Button::Key('M' as i32), UP] {
            let mut h = Hand::new();
            assert_eq!(h.press(x, 2), on(Tab::Map));
            assert_eq!(h.press(x, 2), At::World);
        }
        let m = Button::Key('M' as i32);
        let mut h = Hand::new();
        h.press(SELECT, 2);
        assert_eq!(h.press(m, 2), on(Tab::Map), "from another tab");
        h.at = on(Tab::Bag);
        assert_eq!(h.press(UP, 2), on(Tab::Bag), "the cross moves about there");
        h.at = At::Window {
            tab: Tab::Map,
            part: true,
        };
        let before = h.at;
        assert_eq!(h.press(UP, 2), before, "and among all places");
        // Bound to a button that does nothing else, it leads there from everywhere.
        h.k.set(Action::Map, Button::Pad(5));
        h.at = on(Tab::Bag);
        assert_eq!(h.press(Button::Pad(5), 2), on(Tab::Map));
    }

    /// Whoever opens the window with the cross can still move about in it, and B leads out.
    #[test]
    fn a_window_on_the_cross_is_not_closed_by_moving_about() {
        for (x, back) in [
            (UP, B),
            (Button::Key(key::DOWN), Button::Key(key::ESCAPE)),
            (Button::Pad(13), START),
        ] {
            let mut h = Hand::new();
            h.k.set(Action::Bag, x);
            assert_eq!(h.press(x, 2), on(Tab::Bag));
            for tab in Tab::ALL.into_iter().filter(|t| *t != Tab::Map) {
                h.at = on(tab);
                assert_eq!(h.press(x, 2), on(tab), "{x:?}");
            }
            assert_ne!(h.press(back, 2), on(Tab::Friends));
            h.at = At::Start;
            assert_eq!(h.press(x, 2), At::Start, "and in the short menu");
        }
    }

    #[test]
    fn windows_of_their_own_are_left_alone() {
        for x in [SELECT, START, LB, RB, B, UP] {
            let mut h = Hand::new();
            h.at = At::Elsewhere;
            assert_eq!(h.press(x, 3), At::Elsewhere);
        }
    }
}
