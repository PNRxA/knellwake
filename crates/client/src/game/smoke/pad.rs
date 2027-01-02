//! `--smoke=pad`: from the first start to inviting and joining, with nothing but a pad. Every press is an event of the engine, and whatever
//! is wanted is reached with the cross, as by somebody without mouse and keyboard. `scripts/smoke.sh pad [outdir]`, and a part of `short`.

use godot::classes::{
    DisplayServer, Input as Engine, InputEventJoypadButton, InputEventKey, RenderingServer,
};
use godot::global::{JoyButton, Key as EngineKey};
use godot::prelude::*;

use super::super::Game;
use super::super::keys::WRITE;
use super::super::menus::Screen;
use super::super::window;
use super::Smoke;
use crate::logic::keyboard::Key;
use crate::logic::saves::Place;
use crate::logic::tabs::{At, Tab};

const A: i32 = 0;
const B: i32 = 1;
const X: i32 = 2;
const Y: i32 = 3;
const SELECT: i32 = 4;
const START: i32 = 6;
const RS: i32 = 8;
const LB: i32 = 9;
const RB: i32 = 10;
const UP: i32 = 11;
const DOWN: i32 = 12;
const LEFT: i32 = 13;
const RIGHT: i32 = 14;

/// Invented: no world has ever had them.
const CODE: &str = "7K3MQX9D";
const PASTED: &str = "abcd-2345";

/// What somebody wants next.
enum Want {
    Press(i32),
    /// This button of a screen: goes there, and presses A.
    Button(&'static str),
    /// The same, with another button.
    On(&'static str, i32),
    /// Writes this on the keyboard on the screen.
    Write(&'static str),
    Key(Key),
    /// By a real keyboard.
    Real(char),
    /// This has to come true soon. Then everything on the screen can be reached with the cross.
    Is(&'static str, fn(&Game) -> bool),
    /// Presses this until it is true.
    Until(i32, &'static str, fn(&Game) -> bool),
    Does(fn(&mut Game)),
    Shot(&'static str),
}

pub struct Pad {
    all: Vec<Want>,
    /// Which of them, how many of its letters are written, and frames since it began.
    at: usize,
    letters: usize,
    frames: u32,
    held: Option<i32>,
    rest: u32,
    presses: u32,
}

fn send(n: i32, down: bool) {
    let mut e = InputEventJoypadButton::new_gd();
    e.set_button_index(JoyButton::from_ord(n));
    e.set_pressed(down);
    Engine::singleton().parse_input_event(&e);
}

fn real(c: char, down: bool) {
    let mut e = InputEventKey::new_gd();
    e.set_physical_keycode(EngineKey::from_ord(c.to_ascii_uppercase() as i32));
    e.set_unicode(u32::from(c));
    e.set_pressed(down);
    Engine::singleton().parse_input_event(&e);
}

fn cross(way: (i32, i32)) -> i32 {
    match way {
        (-1, _) => LEFT,
        (1, _) => RIGHT,
        (_, -1) => UP,
        _ => DOWN,
    }
}

fn tab(g: &Game, t: Tab) -> bool {
    matches!(window::at(&g.screen), At::Window { tab, .. } if tab == t)
}
fn page(g: &Game, n: usize) -> bool {
    matches!(&g.screen, Screen::Settings { tab, bind: None, .. } if *tab == n)
}
fn named(g: &Game, s: &str) -> bool {
    matches!(&g.screen, Screen::NewWarden { name, .. } if name == s)
}
fn coded(g: &Game, s: &str) -> bool {
    matches!(&g.screen, Screen::Join { typed, .. } if typed == s)
}
fn slots(g: &Game) -> [u8; 4] {
    g.run.as_ref().map_or([0; 4], |r| r.hero.save.skills.slots)
}
fn fills(g: &Game, n: usize) -> bool {
    matches!(g.screen, Screen::Skills { slot, .. } if slot == n)
}
fn on(g: &Game, name: &str) -> bool {
    g.ui.names.get(g.ui.focus).is_some_and(|n| n == name)
}
fn felt(g: &Game, what: &str) -> u32 {
    g.shaker.hands.told.get(what).copied().unwrap_or(0)
}
fn on_the_way(g: &Game) -> bool {
    g.run.as_ref().is_some_and(|r| r.session.is_joining())
}

fn script() -> Vec<Want> {
    use Want::{Button, Does, Is, Key as OnKey, On, Press, Real, Shot, Until, Write};
    vec![
        Is("the title", |g| g.screen == Screen::Title),
        Button("Play"),
        Is("the wardens", |g| g.screen == Screen::Wardens),
        Press(A),
        Is("the keyboard for a name opens by itself", |g| {
            matches!(g.screen, Screen::NewWarden { .. }) && g.ui.has_keys()
        }),
        Press(START),
        Is("no name is no name", |g| {
            g.ui.has_keys() && felt(g, "refused") == 1
        }),
        Write("mab"),
        Press(Y),
        Write("ash"),
        Is("the name is written", |g| named(g, "Mab Ash")),
        Shot("140_keyboard_name"),
        Press(LB),
        Press(LB),
        Press(LB),
        Press(X),
        Is("X deletes before the cursor", |g| named(g, "MabAsh")),
        Press(Y),
        Press(B),
        Is("B puts the keyboard away and keeps the name", |g| {
            named(g, "Mab Ash") && !g.ui.has_keys()
        }),
        Button(WRITE),
        Is("A opens it again", |g| g.ui.has_keys()),
        Press(RB),
        Press(RB),
        Press(RB),
        Real('y'),
        Is("a real keyboard takes its place", |g| {
            named(g, "Mab Ashy") && !g.ui.has_keys()
        }),
        Button(WRITE),
        Press(X),
        Press(START),
        Is("Start finishes", |g| {
            named(g, "Mab Ash") && !g.ui.has_keys()
        }),
        Button("Woman"),
        Shot("new_warden_by_pad"),
        Button("Begin"),
        Is("a game has begun, and it is saved", |g| {
            let saved =
                matches!(g.saves.load(0), Place::Taken(c) if *c.save.sheet.name == *"Mab Ash");
            g.run.is_some() && g.screen == Screen::None && saved
        }),
        // The window, from tab to tab.
        Press(SELECT),
        Is("the bag", |g| tab(g, Tab::Bag)),
        Press(RB),
        Is("the skills", |g| tab(g, Tab::Skills)),
        // (Two are known, in the first two slots.)
        Button("Slot 3"),
        Is("the slot is chosen, and nothing is in it yet", |g| {
            fills(g, 2) && slots(g) == [1, 2, 0, 0] && on(g, "Mown Field")
        }),
        Button("Slot 1"),
        Is("one is among the skills, not further", |g| {
            fills(g, 0) && slots(g) == [1, 2, 0, 0] && on(g, "Mown Field")
        }),
        Press(A),
        Is("its variants", |g| on(g, "Plain")),
        Press(RB),
        Is("the tree", |g| tab(g, Tab::Tree)),
        Press(RB),
        Is("the map", |g| tab(g, Tab::Map)),
        Press(RB),
        Is("the diary", |g| tab(g, Tab::Diary)),
        Press(RB),
        Is("the friends", |g| tab(g, Tab::Friends)),
        Press(B),
        Is("the world", |g| g.screen == Screen::None),
        Press(UP),
        Is("the map at once", |g| tab(g, Tab::Map)),
        Press(B),
        Is("the world again", |g| g.screen == Screen::None),
        // The settings, and the pad that shakes.
        Press(START),
        Is("the menu", |g| g.screen == Screen::Pause),
        Button("Settings"),
        Is("the sounds", |g| page(g, 0)),
        On("Music", LEFT),
        Is("softer music", |g| (g.settings.music - 0.65).abs() < 0.01),
        On("Vibration", RIGHT),
        Is("off, and nothing is felt", |g| {
            g.settings.vibration == 0 && felt(g, "try") == 0
        }),
        Press(RIGHT),
        Is("lightly, and it is felt at once", |g| {
            g.settings.vibration == 1 && felt(g, "try") == 1
        }),
        Shot("settings_vibration"),
        Press(RIGHT),
        Is("as meant", |g| {
            g.settings.vibration == 2 && felt(g, "try") == 2
        }),
        Press(RB),
        Is("the picture", |g| page(g, 1)),
        Press(RB),
        Is("the playing", |g| page(g, 2)),
        Press(RB),
        Is("the buttons", |g| page(g, 3)),
        Button("Point at something"),
        Is("it waits for a button", |g| {
            matches!(g.screen, Screen::Settings { bind: Some(_), .. })
        }),
        Press(RS),
        Is("the button is taken", |g| page(g, 3)),
        Press(B),
        Is("back in the menu", |g| g.screen == Screen::Pause),
        // Inviting. (Nobody answers at this address: what is shown meanwhile has to be usable.)
        Button("Invite friends"),
        Is("the page for inviting", |g| {
            matches!(g.screen, Screen::Invite { .. })
        }),
        Button("Open the world"),
        Is("the world opens", |g| {
            g.run
                .as_ref()
                .is_some_and(|r| r.session.hosting().is_some())
        }),
        Button("Stop hosting"),
        Is("the menu after inviting", |g| g.screen == Screen::Pause),
        // Joining.
        Button("Join a friend"),
        Is("the keyboard for a code opens by itself", |g| {
            coded(g, "") && g.ui.has_keys()
        }),
        Write("7K3M"),
        Press(START),
        Is("half a code is no code", |g| {
            coded(g, "7K3M") && g.ui.has_keys() && felt(g, "refused") == 2
        }),
        Press(B),
        Is("B keeps the half of a code", |g| {
            coded(g, "7K3M") && !g.ui.has_keys()
        }),
        Button(WRITE),
        Write("QX9D"),
        Is("the code is written", |g| coded(g, CODE)),
        Shot("141_keyboard_code"),
        Press(START),
        Is("the code is finished", |g| !g.ui.has_keys()),
        Shot("join_by_pad"),
        // (Start has led to the button that goes on.)
        Press(A),
        Is("on the way, or told why not", |g| {
            on_the_way(g) || !g.trouble.is_empty()
        }),
        // (Once to stop it, if it still goes on, and once to go back.)
        Until(B, "the menu after joining", |g| g.screen == Screen::Pause),
        Button("To the title"),
        Is("the title again", |g| {
            g.screen == Screen::Title && g.run.is_none()
        }),
        // From the title, with a code that somebody has copied.
        Does(|_| DisplayServer::singleton().clipboard_set(PASTED)),
        Button("Join a friend"),
        Is("there is something to paste", |g| {
            g.pastes && g.ui.has_keys()
        }),
        OnKey(Key::Paste),
        Is("it is pasted", |g| coded(g, "ABCD2345")),
        OnKey(Key::Done),
        Is("finished by its key", |g| !g.ui.has_keys()),
        Press(B),
        Is("the title once more", |g| g.screen == Screen::Title),
    ]
}

impl Pad {
    pub fn new() -> Self {
        Self {
            all: script(),
            at: 0,
            letters: 0,
            frames: 0,
            held: None,
            rest: 20,
            presses: 0,
        }
    }

    fn press(&mut self, n: i32) {
        send(n, true);
        self.held = Some(n);
        self.presses += 1;
    }

    fn next(&mut self) {
        (self.at, self.letters, self.frames) = (self.at + 1, 0, 0);
    }
}

/// Everything on the screen that can be chosen can be reached with the cross.
pub(super) fn all_reached(g: &Game) -> Result<(), String> {
    if g.screen == Screen::None || g.ui.has_keys() {
        return Ok(());
    }
    g.ui.lost().map_or(Ok(()), |i| {
        let s = format!("the cross does not lead to number {i} of {:?}", g.ui.names);
        Err(s)
    })
}

impl Smoke {
    pub(super) fn by_pad(&mut self, g: &mut Game) {
        let Some(mut x) = self.pads.take() else {
            return;
        };
        if !std::mem::replace(&mut self.by_hand, true) {
            // (A port where nobody listens, whatever address was built in: a released game knows the real server, and that is somebody
            // else's machine.)
            g.settings.lilypad = "127.0.0.1:9".into();
        }
        let how = self.pad_step(g, &mut x);
        self.pads = Some(x);
        match how {
            Ok(None) => {}
            Ok(Some(s)) => self.end(g, Ok(s)),
            Err(e) => self.end(g, Err(format!("by pad: {e}"))),
        }
    }

    fn pad_step(&mut self, g: &mut Game, x: &mut Pad) -> Result<Option<String>, String> {
        // (Without a graphics card a picture takes long: only what is looked at is drawn.)
        let shot = matches!(x.all.get(x.at), Some(Want::Shot(_)));
        RenderingServer::singleton().set_render_loop_enabled(shot);
        if let Some(n) = x.held.take() {
            send(n, false);
            x.rest = 3;
            return Ok(None);
        }
        if x.rest > 0 {
            x.rest -= 1;
            return Ok(None);
        }
        x.frames += 1;
        let Some(want) = x.all.get(x.at) else {
            let s = format!(
                "everything reached with the pad alone, {} presses",
                x.presses
            );
            return Ok(Some(s));
        };
        let late = x.frames > 3000;
        let (mut next, mut press) = (false, None);
        match *want {
            Want::Press(n) => (next, press) = (true, Some(n)),
            Want::Button(name) | Want::On(name, _) => {
                let n = if let Want::On(_, n) = *want { n } else { A };
                let to = g.ui.names.iter().position(|n| n == name);
                let way = to.and_then(|i| g.ui.way_to(i));
                match way {
                    Some((0, 0)) => (next, press) = (true, Some(n)),
                    Some(way) => press = Some(cross(way)),
                    None if late => {
                        return Err(format!("no way to {name:?} among {:?}", g.ui.names));
                    }
                    None => {}
                }
            }
            Want::Write(_) | Want::Key(_) => {
                let (key, more) = match *want {
                    Want::Key(k) => (Some(k), false),
                    Want::Write(s) => {
                        let mut all = s.chars().skip(x.letters);
                        (all.next().map(Key::Sign), true)
                    }
                    _ => (None, false),
                };
                let Some(key) = key else {
                    x.next();
                    return Ok(None);
                };
                let open = g.ui.writing_on.open.as_ref();
                let way = open.and_then(|o| o.keys.way_to(key));
                match way {
                    Some((0, 0)) => {
                        press = Some(A);
                        x.letters += 1;
                        next = !more;
                    }
                    Some(way) => press = Some(cross(way)),
                    None => return Err("a key is missing, or the keyboard is shut".into()),
                }
            }
            Want::Real(c) => {
                real(c, true);
                real(c, false);
                x.rest = 3;
                next = true;
            }
            Want::Is(what, good) => {
                if good(g) {
                    all_reached(g).map_err(|e| format!("{what}: {e}"))?;
                    godot_print!("SMOKE: by pad: {what}");
                    next = true;
                } else if late {
                    let felt = &g.shaker.hands.told;
                    let s = format!("not so: {what}. {:?}, {felt:?}, {}", g.ui.names, g.trouble);
                    return Err(s);
                }
            }
            Want::Until(n, what, good) => match good(g) {
                true => {
                    all_reached(g).map_err(|e| format!("{what}: {e}"))?;
                    godot_print!("SMOKE: by pad: {what}");
                    next = true;
                }
                false if x.frames > 20 => return Err(format!("not so: {what}")),
                false => press = Some(n),
            },
            Want::Does(f) => {
                f(g);
                next = true;
            }
            Want::Shot(name) => match x.frames {
                1..=5 => {}
                6 => self.shot(name),
                7..=9 => {}
                _ => next = true,
            },
        }
        if let Some(n) = press {
            x.press(n);
        }
        if next {
            x.next();
        }
        Ok(None)
    }
}
