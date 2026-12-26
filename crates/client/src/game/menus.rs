//! The screens. Each draws itself and says what is wanted; `Game` does it.

use knell_protocol::PlayerId;
use knell_sim::loot::{Described, describe};
use knell_sim::{Content, Hero, Place as Slotted, Slot};

use super::between;
use super::trade;
use super::ui::Pen;
use crate::logic::bag;
use crate::logic::buttons::{Action, Bindings, name};
use crate::logic::fame::bells;
use crate::logic::saves::{Character, Place, tidy_name};
use crate::logic::settings::Settings;
use crate::net::tunnel::{Line, tidy_code};
use crate::net::{HostView, State};
use crate::view::hud::{
    BONE, BRASS, CLOAKS, DIM, EDGE, Face, GOLD, GREEN, HOT, INK, PALE, PANEL, RED,
};

/// (No `Debug`: a typed code belongs into no log.)
#[derive(Clone, PartialEq, Default)]
pub enum Screen {
    #[default]
    None,
    Title,
    Wardens,
    NewWarden {
        slot: usize,
        name: String,
        /// The first byte of `Sheet::look`.
        look: u8,
    },
    Settings {
        tab: usize,
        /// Waiting for a button for this action.
        bind: Option<Action>,
        from_title: bool,
    },
    Pause,
    Bag {
        /// Number of the thing whose use is asked for (pad and keys).
        at: usize,
    },
    Tree,
    /// The area one is in, as far as one has seen it; or all places together.
    Map {
        all: bool,
    },
    /// What was said, the newest first.
    Diary {
        page: usize,
    },
    Stone {
        tab: usize,
        page: usize,
        pick: Option<Slotted>,
    },
    Invite {
        shown: bool,
        copied: f32,
    },
    Join {
        typed: String,
        from_title: bool,
    },
    /// Whom to trade with, or whom to give this thing of the bag.
    Friends {
        gift: Option<usize>,
    },
    /// Both sides of a trade, and which page of each and of the bag is open.
    Trade {
        pages: [usize; 3],
    },
    /// A question of the story, by number of the event.
    Choice {
        event: usize,
    },
    Ask {
        question: String,
        warning: String,
        yes: Box<Do>,
        back: Box<Screen>,
    },
}

#[derive(Clone, PartialEq)]
pub enum Do {
    Go(Screen),
    /// Back into the game.
    Play,
    Start(usize),
    Create {
        slot: usize,
        name: String,
        look: u8,
    },
    /// The warden looks like this from now on.
    Look(u8),
    Remove(usize),
    /// Settings have changed.
    Apply,
    Store,
    PutOn(usize),
    TakeOff(Slot),
    Drop(usize),
    Learn(u8),
    Forget,
    Stow(Slotted),
    Sell(Slotted),
    Reroll(Slotted, usize),
    Travel(u8, u8),
    /// Begins with the ground there, in case they go.
    Ahead(u8, u8),
    /// The answer to the question of an event: event, option.
    Answer(u8, u8),
    Follow(PlayerId),
    Night(u8),
    Host,
    StopHosting,
    NewCode,
    Copy(String),
    Kick(PlayerId),
    Join(String),
    CancelJoin,
    Leave,
    ToTitle,
    Quit,
    Paste,
    /// Asks this friend to trade.
    Trade(PlayerId),
    /// Gives them this thing of the bag.
    Give(PlayerId, usize),
    /// All that lies on our side of the table from now on.
    Lay(knell_protocol::Laid),
    Say(knell_protocol::ClientMsg),
    /// The world is gentle from now on.
    Gentle,
    /// Ends a trade that was cut off without knowing how it ended for the other one.
    Settle(usize),
}

pub struct Facts<'a> {
    pub content: &'a Content,
    pub saves: &'a [Place],
    pub hero: Option<&'a Hero>,
    /// Where the own figure is in the living picture.
    pub figure: Option<godot::prelude::Vector2>,
    pub state: Option<State>,
    pub hosting: Option<HostView>,
    /// Names of everybody here.
    pub names: Vec<(PlayerId, String)>,
    /// Waystones one can go to: area, number, name.
    pub stones: Vec<(u8, u8, String)>,
    /// What was said or read, the oldest first: by whom (empty: what one saw), and the words.
    pub diary: Vec<(String, String)>,
    /// The map of the area, and how far one has moved it, in metres.
    pub chart: Option<&'a crate::logic::chart::Sheet>,
    pub pan: knell_sim::V2,
    pub seen: Option<&'a crate::logic::atlas::Seen>,
    pub built: &'a [String],
    pub mirror: Option<&'a knell_sim::Mirror>,
    /// Seconds since the offer on the table has changed, and whether it was their side.
    pub changed: Option<(f32, bool)>,
    /// One may agree to it by now.
    pub ready: bool,
    /// We have agreed, and the world has not heard it yet.
    pub word: bool,
    /// What brings the story on.
    pub next: Option<crate::logic::atlas::Next>,
    pub tier: u8,
    /// No enemy is after us: there is time for such things.
    pub at_ease: bool,
    /// There is a Lilypad server.
    pub online: bool,
    pub joining: bool,
    /// What went wrong, for the screen that asked for it.
    pub trouble: &'a str,
    pub typed: &'a [char],
    pub version: &'a str,
}

pub fn draw(p: &mut Pen, s: &mut Screen, f: &Facts, set: &mut Settings) -> Vec<Do> {
    let mut out = Vec::new();
    match s {
        Screen::None => trade::request(p, f, set),
        Screen::Friends { gift } => trade::friends(p, f, *gift, &mut out),
        Screen::Trade { pages } => trade::table(p, f, pages, &mut out),
        Screen::Title => title(p, f, &mut out),
        Screen::Wardens => wardens(p, f, &mut out),
        Screen::NewWarden { slot, name, look } => {
            new_warden(p, f, set, *slot, name, look, &mut out);
        }
        Screen::Settings {
            tab,
            bind,
            from_title,
        } => settings(p, set, tab, bind, *from_title, &mut out),
        Screen::Pause => pause(p, f, &mut out),
        Screen::Bag { at } => bag_screen(p, f, at, set, &mut out),
        Screen::Tree => between::tree(p, f, &mut out),
        Screen::Map { all } => between::map(p, f, *all, &mut out),
        Screen::Diary { page } => between::diary(p, f, page, &mut out),
        Screen::Stone { tab, page, pick } => between::stone(p, f, set, tab, page, pick, &mut out),
        Screen::Invite { shown, copied } => invite(p, f, set, shown, copied, &mut out),
        Screen::Join { typed, from_title } => join(p, f, set, typed, *from_title, &mut out),
        Screen::Choice { event } => between::choice(p, f, *event, &mut out),
        Screen::Ask {
            question,
            warning,
            yes,
            back,
        } => {
            p.shade(0.6);
            let (x, y) = ((p.w - 260.0) / 2.0, p.h * 0.36);
            p.plate(x, y, 260.0, 84.0, BRASS);
            p.centred(Face::Head, p.w / 2.0, y + 22.0, question, BONE);
            p.centred(Face::Small, p.w / 2.0, y + 38.0, warning, DIM);
            if p.button(x + 14.0, y + 56.0, 110.0, "No") || p.ui.back {
                out.push(Do::Go((**back).clone()));
            }
            if p.button(x + 136.0, y + 56.0, 110.0, "Yes") {
                out.push((**yes).clone());
            }
        }
    }
    out
}

fn accept(p: &Pen) -> &'static str {
    p.accept()
}
fn back(p: &Pen) -> &'static str {
    p.back()
}

fn title(p: &mut Pen, f: &Facts, out: &mut Vec<Do>) {
    // The sky darkens towards the name.
    for i in 0..20 {
        let k = i as f32;
        p.fill(
            k * 16.0,
            0.0,
            16.0,
            p.h,
            INK,
            0.86 * (1.0 - k / 20.0).powf(0.8),
        );
    }
    let x = 38.0;
    // The name in letters twice as large as any other.
    big(p, x, 74.0, "Knellwake");
    p.fill(x, 82.0, 190.0, 1.0, BRASS, 1.0);
    p.text(
        Face::Small,
        x,
        95.0,
        "Seven bells are silent. Carry the eighth.",
        PALE,
    );
    let mut y = p.h * 0.44;
    let mut line = |p: &mut Pen, s: &str| {
        let hit = p.entry(x, y, s);
        y += 21.0;
        hit
    };
    if line(p, "Play") {
        out.push(Do::Go(Screen::Wardens));
    }
    if f.online && line(p, "Join a friend") {
        out.push(Do::Go(Screen::Join {
            typed: String::new(),
            from_title: true,
        }));
    }
    if line(p, "Settings") {
        out.push(Do::Go(Screen::Settings {
            tab: 0,
            bind: None,
            from_title: true,
        }));
    }
    if line(p, "Quit") {
        out.push(Do::Quit);
    }
    if !f.trouble.is_empty() {
        p.lines(x, y + 8.0, 230.0, f.trouble, HOT);
    }
    let v = format!("{}   Sounds and music made with ElevenLabs", f.version);
    let w = p.width(Face::Small, &v);
    p.text(Face::Small, p.w - w - 12.0, p.h - 10.0, &v, DIM);
    p.hints(&[(accept(p), "Choose")]);
}

/// Twice the size, still on whole pixels.
fn big(p: &mut Pen, x: f32, y: f32, s: &str) {
    use crate::view::hud::Op;
    let from = p.o.len();
    p.text(Face::Title, 0.0, 0.0, s, INK);
    p.text(Face::Title, 0.0, 0.0, s, BONE);
    let half = (p.o.len() - from) / 2;
    let k = p.hud.pixel_now();
    let org = godot::builtin::Vector2::new(x, y) * k;
    for (i, o) in p.o[from..].iter_mut().enumerate() {
        if let Op::Font(d, _, _) = o {
            let off = if i < half { 2.0 * k } else { 0.0 };
            d.position = d.position * 2.0 + org + godot::builtin::Vector2::splat(off);
            d.size *= 2.0;
        }
    }
}

pub fn head(p: &mut Pen, s: &str, w: f32) -> f32 {
    let h = p.h - 40.0;
    head_of(p, s, w, h)
}

/// The same, only as high as it has to be.
pub fn head_of(p: &mut Pen, s: &str, w: f32, h: f32) -> f32 {
    p.shade(0.5);
    let x = ((p.w - w) / 2.0).round();
    // A calm ground for everything there is to read.
    p.plate(x - 14.0, 12.0, w + 28.0, h, EDGE);
    p.title(x, 34.0, s);
    x
}

fn wardens(p: &mut Pen, f: &Facts, out: &mut Vec<Do>) {
    let w = 380.0;
    let x = head(p, "Who keeps the watch?", w);
    let mut chosen = None;
    for (i, s) in f.saves.iter().enumerate() {
        let y = 50.0 + 30.0 * i as f32;
        let h = p.spot(x, y, w, 26.0);
        p.plate(x, y, w, 26.0, if h.on { GOLD } else { EDGE });
        if h.on {
            chosen = Some(i);
        }
        match s {
            Place::Free => {
                p.text(Face::Small, x + 28.0, y + 16.0, "A new warden", DIM);
                p.text(Face::Head, x + 10.0, y + 18.0, "+", DIM);
                if h.hit {
                    let name = String::new();
                    out.push(Do::Go(Screen::NewWarden {
                        slot: i,
                        name,
                        look: any_look(i as u8),
                    }));
                }
            }
            Place::Taken(c) => {
                warden_line(p, x, y, w, c, bells(&f.content.foes, &c.felled));
                if h.hit {
                    out.push(Do::Start(i));
                }
            }
            Place::Unreadable(why) => {
                p.text(
                    Face::Small,
                    x + 28.0,
                    y + 16.0,
                    &format!("{why}. It is left as it is."),
                    HOT,
                );
                if h.hit {
                    p.ui.sounds.push("ui/error");
                }
            }
        }
        if h.hit {
            p.ui.sounds.push("ui/confirm");
        }
    }
    if let Some(i) = chosen
        && let Place::Taken(c) = &f.saves[i]
        && p.ui.other
    {
        out.push(Do::Go(Screen::Ask {
            question: format!("Delete {}?", &*c.save.sheet.name),
            warning: format!("Level {}, with everything they carry", c.save.sheet.level),
            yes: Box::new(Do::Remove(i)),
            back: Box::new(Screen::Wardens),
        }));
    }
    if !f.trouble.is_empty() {
        p.lines(x, 240.0, w, f.trouble, HOT);
    }
    if p.ui.back {
        out.push(Do::Go(Screen::Title));
    }
    p.hints(&[(accept(p), "Play"), ("X", "Delete"), (back(p), "Back")]);
}

fn warden_line(p: &mut Pen, x: f32, y: f32, w: f32, c: &Character, bells: usize) {
    let cloak = c.save.sheet.look[0] & 3;
    p.fill(
        x + 6.0,
        y + 5.0,
        12.0,
        16.0,
        CLOAKS[usize::from(cloak)],
        1.0,
    );
    p.fill(x + 10.0, y + 9.0, 4.0, 5.0, INK, 1.0);
    p.text(Face::Head, x + 28.0, y + 18.0, &c.save.sheet.name, BONE);
    let mins = (c.played / 60.0) as u32;
    let s = format!(
        "Level {}   {}:{:02} h",
        c.save.sheet.level,
        mins / 60,
        mins % 60
    );
    let tw = p.width(Face::Small, &s);
    p.text(Face::Small, x + w - tw - 10.0, y + 16.0, &s, DIM);
    // One for each that has been rung.
    for i in 0..bells {
        p.icon("bell", x + w - tw - 36.0 - 18.0 * i as f32, y + 3.0);
    }
}

/// Letters to choose from, for those without a keyboard.
fn letters(p: &mut Pen, x: f32, y: f32, into: &mut String, code: bool) -> f32 {
    let rows: &[&str] = if code {
        &["0123456789", "ABCDEFGHJK", "MNPQRSTVWX", "YZ"]
    } else {
        &["ABCDEFGHIJ", "KLMNOPQRST", "UVWXYZ'- "]
    };
    for (j, r) in rows.iter().enumerate() {
        for (i, c) in r.chars().enumerate() {
            let shown = if c == ' ' {
                "_".to_string()
            } else {
                c.to_string()
            };
            if p.button(x + 22.0 * i as f32, y + 19.0 * j as f32, 20.0, &shown) {
                let small = !code && into.chars().last().is_some_and(char::is_alphabetic);
                into.push(if small { c.to_ascii_lowercase() } else { c });
            }
        }
    }
    let y2 = y + 19.0 * (rows.len() as f32 - 1.0);
    if p.button(x + 22.0 * 10.0, y2, 50.0, "Delete") {
        into.pop();
    }
    19.0 * rows.len() as f32
}

fn write(p: &mut Pen, f: &Facts, into: &mut String, most: usize) {
    p.ui.writing = true;
    for c in f.typed {
        match c {
            '\u{8}' => {
                into.pop();
            }
            c if !c.is_control() && into.chars().count() < most => into.push(*c),
            _ => {}
        }
    }
}

fn field(p: &mut Pen, x: f32, y: f32, w: f32, s: &str, empty: &str) {
    p.plate(x, y, w, 22.0, GOLD);
    if s.is_empty() {
        p.text(Face::Small, x + 8.0, y + 14.0, empty, 0x4a5468);
    }
    p.text(Face::Head, x + 8.0, y + 16.0, s, BONE);
    if p.ui.t.fract() < 0.55 {
        let at = x + 9.0 + p.width(Face::Head, s);
        p.fill(at, y + 5.0, 1.0, 12.0, GOLD, 1.0);
    }
}

/// Colours for the swatches: about what one sees on the figure.
const HAIR: [u32; 6] = [0x5e3d28, 0x24222c, 0x9c4020, 0x8c6438, 0xd4a862, 0xdadad2];
const SKIN: [u32; 5] = [0xf0caa4, 0xdca67a, 0xb87c4e, 0x86532f, 0x573722];

/// A row of swatches. `true`: another one has been chosen.
fn swatches(p: &mut Pen, x: f32, y: f32, s: &str, all: &[u32], now: &mut u8) -> bool {
    p.text(Face::Small, x, y + 11.0, s, DIM);
    let old = *now;
    for (i, c) in all.iter().enumerate() {
        let cx = x + 44.0 + 27.0 * i as f32;
        let h = p.spot(cx, y, 24.0, 17.0);
        let on = usize::from(*now) == i;
        p.plate(cx, y, 24.0, 17.0, if h.on { BONE } else { EDGE });
        p.fill(cx + 3.0, y + 3.0, 18.0, 11.0, *c, 1.0);
        if on {
            p.fill(cx + 2.0, y + 18.0, 20.0, 2.0, GOLD, 1.0);
        }
        if h.hit {
            *now = i as u8;
            p.ui.sounds.push("ui/confirm");
        }
    }
    old != *now
}

/// Body, hair, skin, cloak and voice, with the figure beside them. `look`: the first byte of `Sheet::look`.
pub fn looks(
    p: &mut Pen,
    f: &Facts,
    set: &mut Settings,
    (x, y): (f32, f32),
    look: &mut u8,
) -> bool {
    use crate::view::outfit::Outfit;
    if let Some(at) = f.figure {
        // (The whole of them, with room for the cloak.)
        p.plate(x, y, 152.0, 212.0, EDGE);
        p.picture(x + 1.0, y + 1.0, 150.0, 210.0, at, 2.0);
    }
    let (x, mut y) = (x + 164.0, y);
    let o = Outfit::plain(*look);
    let (mut body, mut hair, mut skin, mut cloak) = (o.body, o.hair, o.skin, o.cloak);
    let mut new = false;
    for (i, s) in ["Man", "Woman"].iter().enumerate() {
        if p.tab(x + 82.0 * i as f32, y, 78.0, s, usize::from(body) == i) {
            (body, new) = (i as u8, true);
        }
    }
    y += 28.0;
    new |= swatches(p, x, y, "Hair", &HAIR, &mut hair);
    y += 26.0;
    new |= swatches(p, x, y, "Skin", &SKIN, &mut skin);
    y += 26.0;
    new |= swatches(p, x, y, "Cloak", &CLOAKS, &mut cloak);
    y += 28.0;
    if new {
        *look = Outfit::plain(cloak).on(body, hair, skin).first();
    }
    let mut v = usize::from(set.voice);
    if p.choice(
        x - 7.0,
        y,
        220.0,
        "Voice",
        &["automatic", "deeper", "higher"],
        &mut v,
    ) {
        // (0 as the body, 1 the woman's, 2 the man's.)
        set.voice = [0, 2, 1][v];
    }
    new
}

fn new_warden(
    p: &mut Pen,
    f: &Facts,
    set: &mut Settings,
    slot: usize,
    typed: &mut String,
    look: &mut u8,
    out: &mut Vec<Do>,
) {
    let w = 384.0;
    let x = head(p, "New warden", w);
    write(p, f, typed, 16);
    p.text(Face::Small, x, 60.0, "Name", DIM);
    field(p, x, 66.0, w, typed, "Enter a name");
    let mut y = 98.0;
    if p.ui.pad {
        y += letters(p, x, y, typed, false) + 6.0;
    }
    // (First in the order, so that Enter after the name is enough.)
    let ok = !tidy_name(typed).is_empty();
    let by = (y + 156.0).min(p.h - 52.0);
    if p.button_if(x + 164.0, by, 106.0, "Begin", ok) {
        out.push(Do::Create {
            slot,
            name: typed.clone(),
            look: *look,
        });
    }
    looks(p, f, set, (x, y), look);
    if p.button(x + 278.0, by, 106.0, "Back") || p.ui.back {
        out.push(Do::Go(Screen::Wardens));
    }
    p.hints(&[(accept(p), "Choose"), (back(p), "Back")]);
}

/// Nobody is the usual one: each new warden begins with another face.
fn any_look(cloak: u8) -> u8 {
    use crate::view::outfit::{BODIES, HAIRS, Outfit, SKINS};
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let dice = knell_sim::mix(&[now.map_or(7, |t| t.as_nanos() as u64)]);
    let of = |n: u8, shift: u32| ((dice >> shift) % u64::from(n)) as u8;
    let o = Outfit::plain(cloak & 3);
    o.on(of(BODIES, 8), of(HAIRS, 16), of(SKINS, 24)).first()
}

const TABS: [&str; 4] = ["Sound", "Picture", "Playing", "Buttons"];

fn settings(
    p: &mut Pen,
    set: &mut Settings,
    tab: &mut usize,
    bind: &mut Option<Action>,
    from_title: bool,
    out: &mut Vec<Do>,
) {
    let w = 400.0;
    let x = head(p, "Settings", w);
    for (i, t) in TABS.iter().enumerate() {
        let bx = x + 101.0 * i as f32;
        if p.tab(bx, 48.0, 97.0, t, *tab == i) {
            *tab = i;
        }
    }
    // (The rows are narrower than the tabs: a word and its value belong together.)
    let (x, w) = (x + 40.0, w - 80.0);
    let mut y = 76.0;
    let mut changed = false;
    let step = 17.0;
    match *tab {
        0 => {
            for (s, v) in [
                ("Master volume", &mut set.master),
                ("Music", &mut set.music),
                ("Effects", &mut set.effects),
                ("Ambience", &mut set.world),
                ("Menus", &mut set.menu),
            ] {
                changed |= p.slider(x, y, w, s, v);
                y += step;
            }
        }
        1 => {
            changed |= p.tick(x, y, w, "Fullscreen", &mut set.fullscreen);
            let mut q = usize::from(set.quality);
            changed |= p.choice(
                x,
                y + step,
                w,
                "Quality",
                &["low", "medium", "high"],
                &mut q,
            );
            set.quality = q as u8;
            let mut u = (set.ui + 1) as usize;
            changed |= p.choice(
                x,
                y + step * 2.0,
                w,
                "Size of texts",
                &["smaller", "normal", "larger"],
                &mut u,
            );
            set.ui = u as i8 - 1;
            changed |= p.tick(x, y + step * 3.0, w, "Vertical sync", &mut set.vsync);
            changed |= p.tick(
                x,
                y + step * 4.0,
                w,
                "Reduce flashing lights",
                &mut set.reduced_flash,
            );
            changed |= p.slider(x, y + step * 5.0, w, "Screen shake", &mut set.shake);
            changed |= p.tick(
                x,
                y + step * 6.0,
                w,
                "Outline your warden",
                &mut set.outline,
            );
            p.text(
                Face::Small,
                x + 7.0,
                y + step * 7.0 + 14.0,
                "Larger text needs a window of at least 1440 x 810.",
                DIM,
            );
        }
        2 => {
            let mut e = usize::from(set.ease);
            changed |= p.choice(x, y, w, "Difficulty", &["gentle", "normal", "hard"], &mut e);
            set.ease = e as u8;
            let what = [
                "You take less damage, and once per fight you survive a deadly blow.",
                "The way the game is meant to be played.",
                "You take more damage.",
            ][e.min(2)];
            y += step + p.lines(x + 7.0, y + step + 10.0, w - 14.0, what, DIM) + 4.0;
            changed |= p.tick(x, y, w, "Show damage numbers", &mut set.numbers);
            y += step;
            changed |= p.tick(
                x,
                y,
                w,
                "Show a small map in the corner",
                &mut set.corner_map,
            );
            for (i, (s, v)) in [
                (
                    "Hide my IP address when hosting (slower)",
                    &mut set.hide_hosting,
                ),
                (
                    "Hide my IP address when joining (slower)",
                    &mut set.hide_joining,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                changed |= p.tick(x, y + step * (i as f32 + 1.0), w, s, v);
            }
            changed |= p.tick(
                x,
                y + step * 3.0,
                w,
                "Nobody asks me to trade",
                &mut set.no_trades,
            );
            p.lines(x + 7.0, y + step * 4.0 + 14.0, w - 14.0, "While you host, your friends' addresses are hidden too. The connection server always sees everyone's address. In a shared game the host's difficulty applies.", DIM);
        }
        _ => {
            let rows = Action::ALL.len().div_ceil(2);
            let cw = (w - 8.0) / 2.0;
            for (i, a) in Action::ALL.iter().enumerate() {
                let (cx, cy) = (
                    x + (cw + 8.0) * (i / rows) as f32,
                    y + 15.0 * (i % rows) as f32,
                );
                let h = p.spot(cx, cy, cw, 14.0);
                if h.on {
                    p.fill(cx, cy, cw, 14.0, BRASS, 0.35);
                }
                p.text(
                    Face::Small,
                    cx + 5.0,
                    cy + 10.0,
                    a.label(),
                    if h.on { BONE } else { PALE },
                );
                let word = if *bind == Some(*a) {
                    "press ...".to_string()
                } else {
                    set.keys.of(*a, p.ui.pad).map_or(String::new(), name)
                };
                let tw = p.width(Face::Small, &word);
                p.text(Face::Small, cx + cw - tw - 5.0, cy + 10.0, &word, GOLD);
                if h.hit && bind.is_none() {
                    *bind = Some(*a);
                    p.ui.sounds.push("ui/confirm");
                }
            }
            let by = y + 15.0 * rows as f32 + 6.0;
            if p.button(x, by, 150.0, "Reset to defaults") {
                set.keys = Bindings::default();
                changed = true;
            }
        }
    }
    if changed {
        out.push(Do::Apply);
    }
    if p.ui.back && bind.is_none() {
        out.push(Do::Store);
        out.push(Do::Go(if from_title {
            Screen::Title
        } else {
            Screen::Pause
        }));
    }
    p.hints(&[(accept(p), "Choose"), (back(p), "Back")]);
}

fn pause(p: &mut Pen, f: &Facts, out: &mut Vec<Do>) {
    let w = 200.0;
    let x = head(p, "Paused", w);
    let alone = f.state == Some(State::Alone);
    let away = matches!(f.state, Some(State::Away { .. } | State::Reconnecting));
    let line = match &f.state {
        Some(State::Alone) => "The game is paused.",
        Some(State::Hosting) => "Your friends are still playing.",
        Some(State::Reconnecting) => "Connection lost. Reconnecting.",
        _ => "You are in a friend's world. The game goes on.",
    };
    p.text(Face::Small, x, 52.0, line, DIM);
    let mut y = 64.0;
    let mut b = |p: &mut Pen, s: &str| {
        let hit = p.button(x, y, w, s);
        y += 21.0;
        hit
    };
    if b(p, "Go on") || p.ui.back {
        out.push(Do::Play);
    }
    if b(p, "Bag") {
        out.push(Do::Go(Screen::Bag { at: 0 }));
    }
    if f.at_ease && b(p, "Skills") {
        out.push(Do::Go(Screen::Tree));
    }
    if b(p, "Map") {
        out.push(Do::Go(Screen::Map { all: false }));
    }
    if b(p, "Diary") {
        out.push(Do::Go(Screen::Diary { page: 0 }));
    }
    if f.online
        && !away
        && b(
            p,
            if alone {
                "Invite friends"
            } else {
                "Friends here"
            },
        )
    {
        out.push(Do::Go(Screen::Invite {
            shown: false,
            copied: 9.0,
        }));
    }
    if !f.names.is_empty() && b(p, "Trade") {
        out.push(Do::Go(Screen::Friends { gift: None }));
    }
    if f.online && b(p, "Join a friend") {
        out.push(Do::Go(Screen::Join {
            typed: String::new(),
            from_title: false,
        }));
    }
    if away && b(p, "Leave this game") {
        out.push(Do::Leave);
    }
    if b(p, "Settings") {
        out.push(Do::Go(Screen::Settings {
            tab: 0,
            bind: None,
            from_title: false,
        }));
    }
    if b(p, "To the title") {
        out.push(Do::ToTitle);
    }
    if b(p, "Quit") {
        out.push(Do::Quit);
    }
    p.lines(x, y + 8.0, w, "Your progress is saved automatically.", DIM);
    p.hints(&[(accept(p), "Choose"), (back(p), "Go on")]);
}

/// Every kind of thing has a picture of its own, and so has every relic: `t_` and its key in `loot.json`. Where one is missing
/// (or this version does not know the thing) it is that of its place.
pub fn item_icon(hud: &crate::view::hud::Hud, c: &Content, i: &knell_protocol::Item) -> String {
    let relic = c.loot.relics.iter().find(|r| r.id == i.relic && r.id != 0);
    let base = c.loot.bases.iter().find(|b| b.id == i.base);
    let key = relic.map(|r| &r.key).or(base.map(|b| &b.key));
    let own = key.map(|k| format!("t_{k}")).filter(|n| hud.has_icon(n));
    let slot = || describe(&c.loot, i).map_or("item", |d| slot_icon(d.slot));
    own.unwrap_or_else(|| slot().into())
}

pub fn slot_icon(s: Slot) -> &'static str {
    match s {
        Slot::Weapon => "weapon",
        Slot::Hood => "hood",
        Slot::Coat => "coat",
        Slot::Gloves => "gloves",
        Slot::Boots => "boots",
        Slot::Charm => "charm",
    }
}

pub fn rarity_color(r: u8) -> u32 {
    [PALE, 0x8fc4e8, GOLD, GREEN, 0xe08cff][usize::from(r.min(4))]
}

/// Name, kind and values of a thing; against what is worn, if that is another one.
pub fn sheet(
    p: &mut Pen,
    f: &Facts,
    x: f32,
    y: f32,
    w: f32,
    item: &knell_protocol::Item,
    against: Option<&knell_protocol::Item>,
) {
    let loot = &f.content.loot;
    let Some(d) = describe(loot, item) else {
        p.text(
            Face::Small,
            x,
            y + 10.0,
            "From another version of the game",
            DIM,
        );
        return;
    };
    let old: Option<Described> = against.and_then(|i| describe(loot, i));
    let rarity = loot
        .rarities
        .get(usize::from(item.rarity))
        .map_or("", |r| r.name.as_str());
    let c = rarity_color(item.rarity);
    // (From a sofa one reads larger letters.)
    let (face, step) = if w > 176.0 && p.w >= 900.0 {
        (Face::Head, 16.0)
    } else {
        (Face::Small, 11.0)
    };
    let mut at = y + 12.0;
    // Long names go over two lines.
    let mut first = d.name.clone();
    if p.width(Face::Head, &first) > w
        && let Some(i) = d.name.find(" of ")
    {
        first = d.name[..i].to_string();
        p.text(Face::Head, x, at + 14.0, &d.name[i + 1..], c);
        p.text(Face::Head, x, at, &first, c);
        at += 14.0;
    } else {
        p.text(Face::Head, x, at, &first, c);
    }
    at += 12.0;
    let kind = format!(
        "{rarity} {}, level {}",
        bag::slot_name(d.slot).to_lowercase(),
        item.level
    );
    p.text(face, x, at, &kind, DIM);
    at += 6.0;
    p.fill(x, at, w, 1.0, BRASS, 1.0);
    at += 13.0;
    // The sum of each, as in the comparison below; what a thing of this kind always has comes first and has a mark.
    for (i, (s, v)) in bag::sums(&d).into_iter().enumerate() {
        if i == 0 {
            p.fill(x, at - 5.0, 3.0, 3.0, GOLD, 1.0);
        }
        let c = if i == 0 { BONE } else { PALE };
        p.text(face, x + 6.0, at, &bag::stat_line(s, v), c);
        at += step;
    }
    if let Some(t) = &d.text {
        at += 2.0;
        at += p.lines_of((face, step), (x, at, w), t, c);
    }
    if let Some(o) = &old {
        at += 4.0;
        let s = format!("Instead of {}", o.name);
        at += p.lines_of((face, step), (x, at, w), &s, DIM);
        let all = bag::compare(&d, Some(o));
        if all.is_empty() {
            p.text(face, x + 6.0, at, "just the same", DIM);
        }
        for (s, v) in all {
            let c = if v > 0.0 { GREEN } else { HOT };
            p.text(face, x + 6.0, at, &bag::change_line(s, v), c);
            at += step;
        }
    }
}

const ROW: usize = 6;

/// How large things are drawn where there are many of them, by how much room there is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub wide: f32,
    pub cell: f32,
    /// Icons, so many times as large.
    pub zoom: f32,
}

pub fn size(w: f32, h: f32) -> Size {
    let of = |wide, cell, zoom| Size { wide, cell, zoom };
    if w >= 900.0 && h >= 500.0 {
        of(892.0, 46.0, 2.0)
    } else if w >= 640.0 && h >= 350.0 {
        of(612.0, 32.0, 1.0)
    } else {
        // (Larger letters on a small window.)
        of(452.0, 24.0, 1.0)
    }
}

/// A place for a thing: its icon in the middle, how rare it is below.
pub fn place(p: &mut Pen, x: f32, y: f32, z: Size, icon: Option<(&str, u32)>, on: bool) {
    let side = z.cell - 2.0;
    if on {
        p.fill(x - 1.0, y - 1.0, z.cell, z.cell, BONE, 1.0);
    }
    let edge = icon.map_or(0x1a2038, |i| i.1);
    p.plate(x, y, side, side, if on { BONE } else { edge });
    if let Some((n, c)) = icon {
        let off = ((side - 21.0 * z.zoom) / 2.0).floor();
        p.icon_of(n, x + off, y + off, z.zoom);
        p.fill(x + 2.0, y + side - 4.0, side - 4.0, 2.0, c, 1.0);
    }
}

fn bag_screen(p: &mut Pen, f: &Facts, at: &mut usize, set: &Settings, out: &mut Vec<Do>) {
    let Some(hero) = f.hero else {
        out.push(Do::Play);
        return;
    };
    let z = size(p.w, p.h);
    let big = z.zoom > 1.0;
    // Who wears all this, what they wear, what they carry, and the thing looked at.
    let (fw, ww, high) = match (big, z.wide > 600.0) {
        (true, _) => (222.0, 172.0, 380.0),
        (_, true) => (138.0, 108.0, 256.0),
        _ => (0.0, 118.0, 176.0),
    };
    let w = z.wide;
    let top = 48.0;
    let x = head_of(p, "Bag", w, top + high + 22.0);
    let gap = if fw > 0.0 { 8.0 } else { 0.0 };
    if let Some(at) = f.figure.filter(|_| fw > 0.0) {
        p.plate(x, top, fw, high, EDGE);
        // (The whole of them, from the horns to the feet.)
        let zoom = if big { 3.0 } else { 2.0 };
        p.picture(x + 1.0, top + 1.0, fw - 2.0, high - 2.0, at, zoom);
    }
    // worn
    let wx = x + fw + gap;
    p.plate(wx, top, ww, high, EDGE);
    let mut shown = None;
    let row = ((high - 6.0) / bag::SLOTS.len() as f32).floor();
    for (i, s) in bag::SLOTS.iter().enumerate() {
        let y = top + 5.0 + row * i as f32;
        let item = bag::worn(f.content, hero, *s);
        let h = p.spot(wx + 5.0, y, ww - 10.0, row - 3.0);
        let c = item.as_ref().map_or(0x2a3348, |i| rarity_color(i.rarity));
        let icon = item.as_ref().map(|i| item_icon(p.hud, f.content, i));
        let icon = icon.as_deref().unwrap_or(slot_icon(*s));
        place(p, wx + 5.0, y, z, Some((icon, c)), h.on);
        if item.is_none() {
            let side = z.cell - 4.0;
            p.fill(wx + 6.0, y + 1.0, side, side, PANEL, 0.72);
        }
        let known = item.as_ref().and_then(|i| describe(&f.content.loot, i));
        let tx = wx + z.cell + 8.0;
        let c = c.max(0x4a5468);
        p.text(
            Face::Small,
            tx,
            y + 10.0,
            bag::slot_name(*s),
            if h.on { BONE } else { DIM },
        );
        let base = item.as_ref().filter(|_| known.is_some()).and_then(|i| {
            let all = &f.content.loot.bases;
            all.iter().find(|b| b.id == i.base)
        });
        let below = base.map_or("nothing", |b| b.name.as_str());
        let (face, down) = if big {
            (Face::Head, 27.0)
        } else {
            (Face::Small, 21.0)
        };
        p.text(face, tx, y + down, below, c);
        if h.on
            && let Some(i) = item
        {
            shown = Some((i, None));
        }
        if h.hit {
            out.push(Do::TakeOff(*s));
        }
    }
    // carried
    let gx = wx + ww + 8.0;
    let gw = z.cell * ROW as f32 + 9.0;
    let gh = z.cell * (bag::ROOM / ROW) as f32 + 9.0;
    p.plate(gx, top, gw, gh, EDGE);
    let lies = crate::logic::trade::placed(&hero.save.pack, hero.laid());
    let to = match f.names.as_slice() {
        [] => None,
        [one] => Some(format!("Give to {}", one.1)),
        _ => Some("Give to ...".to_owned()),
    };
    for i in 0..bag::ROOM {
        let (cx, cy) = (
            gx + 5.0 + z.cell * (i % ROW) as f32,
            top + 5.0 + z.cell * (i / ROW) as f32,
        );
        let h = p.spot(cx, cy, z.cell - 2.0, z.cell - 2.0);
        let item = hero.save.pack.get(i);
        p.ui.names[h.index] = format!("bag {i}");
        let icon = item.map(|i| (item_icon(p.hud, f.content, i), rarity_color(i.rarity)));
        let icon = icon.as_ref().map(|i| (i.0.as_str(), i.1));
        place(p, cx, cy, z, icon, h.on);
        let Some(item) = item else { continue };
        let slot = describe(&f.content.loot, item).map(|d| d.slot);
        // (What is being given to somebody stays where it is until that is decided.)
        let away = lies.get(i).copied().unwrap_or(false);
        if away {
            p.fill(cx + 1.0, cy + 1.0, z.cell - 4.0, z.cell - 4.0, PANEL, 0.72);
        }
        if h.on {
            *at = i;
            shown = Some((
                item.clone(),
                slot.and_then(|s| bag::worn(f.content, hero, s)),
            ));
            if p.ui.other && !away {
                out.push(Do::Drop(i));
            }
            if p.ui.third && !away {
                match f.names.as_slice() {
                    [] => {}
                    [one] => out.push(Do::Give(one.0, i)),
                    _ => out.push(Do::Go(Screen::Friends { gift: Some(i) })),
                }
            }
        }
        if h.hit && !away {
            out.push(Do::PutOn(i));
        }
    }
    // who one is
    let sy = top + gh + 8.0;
    let st = &hero.stats;
    let sh = high - gh - 8.0;
    p.plate(gx, sy, gw, sh, EDGE);
    let left = [
        format!("Lv {}, {} gold", hero.save.sheet.level, hero.save.gold),
        format!("{:.0} health", st.hp),
        format!("{:.0} power", st.power),
    ];
    let right = [
        format!("{:.0}% guard", st.guard * 100.0),
        format!("{:.0}% critical", st.crit * 100.0),
        format!("{:.0}% haste", st.haste * 100.0),
    ];
    for (i, (l, r)) in left.iter().zip(&right).enumerate() {
        let face = if big { Face::Head } else { Face::Small };
        let y = sy + 16.0 + (sh / 3.4).min(22.0).floor() * i as f32;
        p.text(face, gx + 8.0, y, l, if i == 0 { GOLD } else { PALE });
        p.text(face, gx + (gw * 0.56).floor(), y, r, PALE);
    }
    // the thing looked at
    let dx = gx + gw + 8.0;
    let dw = x + w - dx;
    p.plate(dx, top, dw, high, EDGE);
    match &shown {
        Some((i, old)) => sheet(p, f, dx + 9.0, top + 6.0, dw - 16.0, i, old.as_ref()),
        None => {
            let t = if hero.save.pack.is_empty() {
                "Empty. Loot is marked by a column of light."
            } else {
                "Select an item to see its details."
            };
            p.lines(dx + 9.0, top + 18.0, dw - 18.0, t, DIM);
        }
    }
    if p.ui.back {
        out.push(Do::Play);
    }
    let k = set
        .keys
        .of(Action::Bag, p.ui.pad)
        .map_or(String::new(), name);
    let b = if p.ui.pad { "A" } else { "LMB" };
    let mut all = vec![(b, "Put on, take off"), ("X", "Drop")];
    if let Some(to) = &to {
        all.push((if p.ui.pad { "Y" } else { "G" }, to));
    }
    all.push((&k, "Close"));
    p.hints(&all);
    aside(p, f, hero, (x, top + high + 4.0, w), out);
}

/// Trades that were cut off in the middle: what we gave is neither here nor there until we meet again.
fn aside(p: &mut Pen, f: &Facts, hero: &Hero, (x, y, w): (f32, f32, f32), out: &mut Vec<Do>) {
    let now = f.mirror.and_then(|m| m.trade.as_ref());
    if now.is_some_and(|t| t.stage == knell_protocol::TradeStage::Settling) {
        return;
    }
    let Some(d) = hero.save.deals.first() else {
        return;
    };
    let what = crate::logic::trade::sum(&d.gives, |i| trade::thing(f.content, i));
    let more = match hero.save.deals.len() {
        1 => String::new(),
        n => format!(" ({} more)", n - 1),
    };
    p.plate(x, y, w, 23.0, HOT);
    let s = format!("Put aside for a trade with {}: {what}{more}", d.with);
    p.text(Face::Small, x + 8.0, y + 14.0, &s, BONE);
    if p.button(x + w - 134.0, y + 3.0, 130.0, "Settle without them") {
        out.push(Do::Go(Screen::Ask {
            question: format!("Settle without {}?", d.with),
            warning: "You keep both sides. Better: meet once more.".into(),
            yes: Box::new(Do::Settle(0)),
            back: Box::new(Screen::Bag { at: 0 }),
        }));
    }
}

fn invite(
    p: &mut Pen,
    f: &Facts,
    set: &mut Settings,
    shown: &mut bool,
    copied: &mut f32,
    out: &mut Vec<Do>,
) {
    let w = 330.0;
    let x = head(p, "Friends", w);
    let Some(h) = &f.hosting else {
        let n = p.lines(x, 58.0, w, "Up to three friends can join you while you play. They appear beside you and can leave at any time.", PALE);
        let y = 58.0 + n + 6.0;
        if p.tick(
            x,
            y,
            w,
            "Hide my IP address (slower)",
            &mut set.hide_hosting,
        ) {
            out.push(Do::Store);
        }
        p.text(
            Face::Small,
            x + 7.0,
            y + 25.0,
            "Your friends' addresses are hidden too.",
            DIM,
        );
        if p.button(x, y + 36.0, 160.0, "Open the world") {
            out.push(Do::Host);
        }
        if p.button(x + 170.0, y + 36.0, 160.0, "Back") || p.ui.back {
            out.push(Do::Go(Screen::Pause));
        }
        if !f.trouble.is_empty() {
            p.lines(x, y + 70.0, w, f.trouble, HOT);
        }
        return;
    };
    let (line, c) = match &h.line {
        Line::Starting => ("Opening ...".to_string(), DIM),
        Line::Online => (
            "Open. Share this code with your friends:".to_string(),
            GREEN,
        ),
        Line::Retrying(t) => (format!("Trying again: {}", t.0), HOT),
        Line::Failed(t) => (t.0.clone(), HOT),
    };
    let n = p.lines(x, 58.0, w, &line, c);
    let y = 58.0 + n;
    p.plate(x, y, w, 30.0, BRASS);
    match (&h.code, *shown) {
        (Some(code), true) => {
            p.centred(Face::Title, x + w / 2.0, y + 21.0, code, BONE);
        }
        (Some(_), false) => p.centred(
            Face::Small,
            x + w / 2.0,
            y + 18.0,
            "hidden, in case somebody watches your screen",
            DIM,
        ),
        (None, _) => p.centred(Face::Small, x + w / 2.0, y + 18.0, "...", DIM),
    }
    let by = y + 36.0;
    if p.button_if(
        x,
        by,
        104.0,
        if *shown { "Hide code" } else { "Show code" },
        h.code.is_some(),
    ) {
        *shown = !*shown;
    }
    *copied += 1.0 / 60.0;
    let word = if *copied < 2.0 { "Copied" } else { "Copy code" };
    if p.button_if(x + 113.0, by, 104.0, word, h.code.is_some())
        && let Some(code) = &h.code
    {
        *copied = 0.0;
        out.push(Do::Copy(code.clone()));
    }
    if p.button(x + 226.0, by, 104.0, "New code") {
        *shown = false;
        out.push(Do::NewCode);
    }
    let mut at = by + 28.0;
    if h.guests.is_empty() {
        p.text(Face::Small, x, at + 8.0, "Nobody has joined yet.", DIM);
        at += 18.0;
    }
    for (id, direct, ping) in &h.guests {
        let name = f
            .names
            .iter()
            .find(|n| n.0 == *id)
            .map_or("somebody", |n| n.1.as_str());
        p.text(Face::Small, x, at + 11.0, name, BONE);
        let mut way = if *direct {
            "direct"
        } else {
            "through the server"
        }
        .to_string();
        if let Some(t) = ping {
            way += &format!(", {} ms", t.as_millis());
        }
        p.text(Face::Small, x + 120.0, at + 11.0, &way, DIM);
        if p.button(x + w - 80.0, at, 80.0, "Send away") {
            out.push(Do::Go(Screen::Ask {
                question: format!("Remove {name}?"),
                warning: "They can't rejoin with the old code. You get a new one.".into(),
                yes: Box::new(Do::Kick(*id)),
                back: Box::new(Screen::Invite {
                    shown: false,
                    copied: 9.0,
                }),
            }));
        }
        at += 21.0;
    }
    if p.button(x, at + 6.0, 160.0, "Stop hosting") {
        out.push(Do::StopHosting);
    }
    if p.button(x + 170.0, at + 6.0, 160.0, "Back") || p.ui.back {
        out.push(Do::Go(Screen::Pause));
    }
    if !f.trouble.is_empty() {
        p.lines(x, at + 40.0, w, f.trouble, HOT);
    }
}

fn join(
    p: &mut Pen,
    f: &Facts,
    set: &mut Settings,
    typed: &mut String,
    from_title: bool,
    out: &mut Vec<Do>,
) {
    let w = 290.0;
    let x = head(p, "Join a friend", w);
    if !f.joining {
        write(p, f, typed, 24);
    }
    p.text(Face::Small, x, 58.0, "Your friend's code", DIM);
    field(p, x, 64.0, w, typed, "XXXX-XXXX");
    let mut y = 94.0;
    if p.ui.pad && !f.joining {
        y += letters(p, x, y, typed, true) + 4.0;
    }
    y += 22.0;
    if f.joining {
        let dots = ".".repeat(1 + (p.ui.t * 2.0) as usize % 3);
        p.text(
            Face::Small,
            x,
            y + 11.0,
            &format!("Connecting {dots}"),
            GREEN,
        );
        if p.button(x + 150.0, y, 140.0, "Stop") || p.ui.back {
            out.push(Do::CancelJoin);
        }
        return;
    }
    let code = tidy_code(typed);
    if p.button_if(x, y, 92.0, "Join", code.is_some())
        && let Some(c) = code
    {
        out.push(Do::Join(c));
    }
    if p.button(x + 99.0, y, 92.0, "Paste") {
        typed.clear();
        out.push(Do::Paste);
    }
    if p.button(x + 198.0, y, 92.0, "Back") || p.ui.back {
        out.push(Do::Go(if from_title {
            Screen::Title
        } else {
            Screen::Pause
        }));
    }
    if p.tick(
        x,
        y,
        w,
        "Hide my IP address (slower)",
        &mut set.hide_joining,
    ) {
        out.push(Do::Store);
    }
    if !f.trouble.is_empty() {
        p.lines(x, y + 34.0, w, f.trouble, HOT);
    }
    let _ = RED;
}
