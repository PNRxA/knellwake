//! The screens. Each draws itself and says what is wanted; `Game` does it.

use knell_protocol::{Item, PlayerId};
use knell_sim::loot::describe;
use knell_sim::{Content, Hero, Place as Slotted, Slot};

use super::between;
use super::rules;
use super::shelves::{self, BAR, Board, Which, head_high};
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
    /// The rules for selling at once; which one is being changed.
    Rules {
        at: Option<usize>,
        from_bag: bool,
    },
    /// Both sides of a trade, and which page of each and of the bag is open.
    Trade {
        pages: [usize; 2],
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
    /// Whether the other window has been closed.
    TryAgain,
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
    /// All of one rarity that is neither worn, a relic, a charm nor being traded.
    SellAll(u8, Option<Slot>),
    /// The rules are these from now on.
    Rules(Vec<knell_sim::SellRule>),
    /// This sale is taken back.
    BuyBack(usize),
    DropAll(u8, Option<Slot>),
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
    /// The point of their weapon in the picture.
    pub point: Option<godot::prelude::Vector2>,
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
    /// Another window of the game has the characters.
    pub shut: bool,
    pub typed: &'a [char],
    pub version: &'a str,
}

pub fn draw(p: &mut Pen, s: &mut Screen, f: &Facts, set: &mut Settings) -> Vec<Do> {
    let mut out = Vec::new();
    match s {
        Screen::None => trade::request(p, f, set),
        Screen::Friends { gift } => trade::friends(p, f, *gift, &mut out),
        Screen::Trade { pages } => trade::table(p, f, set, pages, &mut out),
        Screen::Rules { at, from_bag } => rules::screen(p, f, set, at, *from_bag, &mut out),
        Screen::Title => title(p, f, &mut out),
        Screen::Wardens => wardens(p, f, &mut out),
        Screen::NewWarden { slot, name, look } => {
            new_warden(p, f, set, *slot, name, look, &mut out);
        }
        Screen::Settings {
            tab,
            bind,
            from_title,
        } => settings(p, f, set, tab, bind, *from_title, &mut out),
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
    if f.shut {
        if line(p, "Try again") {
            out.push(Do::TryAgain);
        }
    } else if line(p, "Play") {
        out.push(Do::Go(Screen::Wardens));
    }
    if !f.shut && f.online && line(p, "Join a friend") {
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
    let trouble = if f.shut {
        crate::logic::saves::RUNNING
    } else {
        f.trouble
    };
    if !trouble.is_empty() {
        p.lines(x, y + 8.0, 230.0, trouble, HOT);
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
    f: &Facts,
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
            let mut c = usize::from(set.camera);
            changed |= p.choice(
                x,
                y + step * 2.0,
                w,
                "Camera distance",
                &["near", "middle", "far"],
                &mut c,
            );
            set.camera = c as u8;
            let mut u = (set.ui + 1) as usize;
            changed |= p.choice(
                x,
                y + step * 3.0,
                w,
                "Size of texts",
                &["smaller", "normal", "larger"],
                &mut u,
            );
            set.ui = u as i8 - 1;
            changed |= p.tick(x, y + step * 4.0, w, "Vertical sync", &mut set.vsync);
            changed |= p.tick(
                x,
                y + step * 5.0,
                w,
                "Reduce flashing lights",
                &mut set.reduced_flash,
            );
            changed |= p.slider(x, y + step * 6.0, w, "Screen shake", &mut set.shake);
            changed |= p.tick(
                x,
                y + step * 7.0,
                w,
                "Outline your warden",
                &mut set.outline,
            );
            p.text(
                Face::Small,
                x + 7.0,
                y + step * 8.0 + 14.0,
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
            y += step;
            let line = "Show an arrow to the next step";
            changed |= p.tick(x, y, w, line, &mut set.arrow);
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
            let mut below = y + step * 4.0;
            if f.hero.is_some() {
                if p.button(x + 5.0, below + 2.0, 150.0, "Auto-sell rules ...") {
                    out.push(Do::Go(Screen::Rules {
                        at: None,
                        from_bag: false,
                    }));
                }
                below += 20.0;
            }
            p.lines(x + 7.0, below + 14.0, w - 14.0, "While you host, your friends' addresses are hidden too. The connection server always sees everyone's address. In a shared game the host's difficulty applies.", DIM);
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

/// A name in at most two lines of small letters: without its article, if it has to be.
fn short<'a>(wide: &dyn Fn(Face, &str) -> f32, name: &'a str, w: f32) -> &'a str {
    let long = wrapped(wide, Face::Small, name, w).len() > 2;
    name.strip_prefix("The ").filter(|_| long).unwrap_or(name)
}

/// One line of what is said about a thing.
struct Row {
    face: Face,
    /// How far below the line before.
    down: f32,
    right: f32,
    text: String,
    color: u32,
    mark: Mark,
}

#[derive(PartialEq)]
enum Mark {
    None,
    /// What a thing of this kind always has.
    Own,
    /// A line across, below.
    Rule,
}

/// Lines no wider than `w`.
fn wrapped(wide: &dyn Fn(Face, &str) -> f32, face: Face, s: &str, w: f32) -> Vec<String> {
    let mut all = vec![String::new()];
    for word in s.split(' ') {
        let last = all.last_mut().expect("never empty");
        let more = if last.is_empty() {
            word.to_owned()
        } else {
            format!("{last} {word}")
        };
        if last.is_empty() || wide(face, &more) <= w {
            *last = more;
        } else {
            all.push(word.to_owned());
        }
    }
    all
}

/// All that is said about a thing in a column of this width, from the top; `large`: in larger letters.
fn rows(
    wide: &dyn Fn(Face, &str) -> f32,
    c: &Content,
    item: &Item,
    old: Option<&Item>,
    (w, large): (f32, bool),
) -> Vec<Row> {
    let loot = &c.loot;
    let mut all = Vec::new();
    let mut say =
        |(face, down, step): (Face, f32, f32), right: f32, text: &str, color: u32, mark: Mark| {
            let lines = wrapped(wide, face, text, w - right);
            let n = lines.len();
            let mut mark = Some(mark);
            for (i, text) in lines.into_iter().enumerate() {
                // (A mark stands at the first line, the rule below the last.)
                let mine = match &mark {
                    Some(Mark::Rule) if i + 1 < n => Mark::None,
                    _ => mark.take().unwrap_or(Mark::None),
                };
                let down = if i == 0 { down } else { step };
                all.push(Row {
                    face,
                    down,
                    right,
                    text,
                    color,
                    mark: mine,
                });
            }
        };
    let Some(d) = describe(loot, item) else {
        say(
            (Face::Small, 10.0, 11.0),
            0.0,
            "From another version of the game",
            DIM,
            Mark::None,
        );
        return all;
    };
    let (face, step) = if large {
        (Face::Head, 16.0)
    } else {
        (Face::Small, 11.0)
    };
    let rarity = loot
        .rarities
        .get(usize::from(item.rarity))
        .map_or("", |r| r.name.as_str());
    let color = rarity_color(item.rarity);
    say((Face::Head, 12.0, 14.0), 0.0, &d.name, color, Mark::None);
    let kind = format!(
        "{rarity} {}, level {}",
        bag::slot_name(d.slot).to_lowercase(),
        item.level
    );
    say((face, 12.0, step), 0.0, &kind, DIM, Mark::Rule);
    // The sum of each, as in the comparison below; what a thing of this kind always has comes first and has a mark.
    for (i, (s, v)) in bag::sums(&d).into_iter().enumerate() {
        let (down, c, mark) = if i == 0 {
            (19.0, BONE, Mark::Own)
        } else {
            (step, PALE, Mark::None)
        };
        say((face, down, step), 6.0, &bag::stat_line(s, v), c, mark);
    }
    if let Some(t) = &d.text {
        say((face, step + 2.0, step), 0.0, t, color, Mark::None);
    }
    if let Some(o) = old.and_then(|i| describe(loot, i)) {
        say(
            (face, step + 4.0, step),
            0.0,
            &format!("Instead of {}", o.name),
            DIM,
            Mark::None,
        );
        let changes = bag::compare(&d, Some(&o));
        if changes.is_empty() {
            say((face, step, step), 6.0, "just the same", DIM, Mark::None);
        }
        for (s, v) in changes {
            let c = if v > 0.0 { GREEN } else { HOT };
            say(
                (face, step, step),
                6.0,
                &bag::change_line(s, v),
                c,
                Mark::None,
            );
        }
    }
    all
}

/// The same in as few lines as it needs, for where there is little room.
fn close(
    wide: &dyn Fn(Face, &str) -> f32,
    c: &Content,
    item: &Item,
    old: Option<&Item>,
    w: f32,
) -> Vec<Row> {
    let Some(d) = describe(&c.loot, item) else {
        return rows(wide, c, item, None, (w, false));
    };
    let mut all: Vec<Row> = Vec::new();
    let mut line = |right: f32, text: &str, color, mark| {
        let mut mark = Some(mark);
        for text in wrapped(wide, Face::Small, text, w - right) {
            all.push(Row {
                face: Face::Small,
                down: 9.0,
                right,
                text,
                color,
                mark: mark.take().unwrap_or(Mark::None),
            });
        }
    };
    let color = rarity_color(item.rarity);
    line(0.0, &d.name, color, Mark::None);
    let kind = format!("{}, level {}", bag::slot_name(d.slot), item.level);
    line(0.0, &kind, DIM, Mark::None);
    let has: Vec<_> = bag::sums(&d)
        .into_iter()
        .map(|(s, v)| bag::stat_line(s, v))
        .collect();
    line(6.0, &has.join(", "), PALE, Mark::Own);
    if let Some(t) = &d.text {
        line(0.0, t, color, Mark::None);
    }
    let Some(o) = old.and_then(|i| describe(&c.loot, i)) else {
        return all;
    };
    line(0.0, "Against yours:", DIM, Mark::None);
    let changes = bag::compare(&d, Some(&o));
    if changes.is_empty() {
        line(6.0, "just the same", DIM, Mark::None);
    }
    for (gain, color) in [(true, GREEN), (false, HOT)] {
        let mine = changes.iter().filter(|x| (x.1 > 0.0) == gain);
        let mine: Vec<_> = mine.map(|(s, v)| bag::change_line(*s, *v)).collect();
        if !mine.is_empty() {
            line(6.0, &mine.join(", "), color, Mark::None);
        }
    }
    all
}

/// What there is room for in a column so wide and high: in large letters if one sits far away, in small ones, or close together.
fn told(
    wide: &dyn Fn(Face, &str) -> f32,
    c: &Content,
    item: &Item,
    old: Option<&Item>,
    (w, high, far): (f32, f32, bool),
) -> Vec<Row> {
    let fits = |all: &Vec<Row>| all.iter().map(|r| r.down).sum::<f32>() <= high;
    let large = (far && w > 170.0).then(|| rows(wide, c, item, old, (w, true)));
    let plain = || Some(rows(wide, c, item, old, (w, false))).filter(fits);
    large
        .filter(fits)
        .or_else(plain)
        // (In the smallest window the comparison is left to the bag, where there is more room.)
        .or_else(|| Some(close(wide, c, item, old, w)).filter(fits))
        .unwrap_or_else(|| close(wide, c, item, None, w))
}

/// Name, kind and values of a thing; against what is worn, if that is another one.
pub fn sheet(
    p: &mut Pen,
    f: &Facts,
    x: f32,
    y: f32,
    (w, high): (f32, f32),
    item: &knell_protocol::Item,
    against: Option<&knell_protocol::Item>,
) {
    let how = (w, high, p.w >= 900.0);
    let all = told(&|f, s| p.width(f, s), f.content, item, against, how);
    let mut at = y;
    for r in all {
        at += r.down;
        p.text(r.face, x + r.right, at, &r.text, r.color);
        match r.mark {
            Mark::Own => p.fill(x, at - 5.0, 3.0, 3.0, GOLD, 1.0),
            Mark::Rule => p.fill(x, at + 6.0, w, 1.0, BRASS, 1.0),
            Mark::None => {}
        }
    }
}

/// A button for each rarity of which there is a heap in the bag, `wide` apart and so many in a row. Asks before it does anything.
pub fn heaps(
    p: &mut Pen,
    f: &Facts,
    hero: &Hero,
    (x, y): (f32, f32),
    (row, step): (usize, f32),
    set: &Settings,
    sell: bool,
) -> Option<Do> {
    let all = p.ui.shelves.heaps(f, hero, set);
    let mut chosen = None;
    let mut n = 0;
    for (r, def) in f.content.loot.rarities.iter().enumerate() {
        let r = r as u8;
        let (count, gold) = all[usize::from(r)];
        if count < 2 {
            continue;
        }
        let at = (x + step * (n % row) as f32, y + 20.0 * (n / row) as f32);
        n += 1;
        let s = format!("{} {count}", def.name);
        if !p.button(at.0, at.1, step - 4.0, &s) {
            continue;
        }
        let only = p.ui.shelves.only();
        let kind = only.map_or("things".into(), |s| {
            match bag::slot_name(s).to_lowercase() {
                n if n.ends_with('s') => n,
                n => n + "s",
            }
        });
        let what = format!("{count} {} {kind}", def.name);
        chosen = Some(Do::Go(if sell {
            Screen::Ask {
                question: format!("Sell {what} for {gold} gold?"),
                warning: "Only the last 20 sales can be bought back.".into(),
                yes: Box::new(Do::SellAll(r, only)),
                back: Box::new(STASH),
            }
        } else {
            Screen::Ask {
                question: if count > bag::DROPS {
                    format!("Drop {} of {what}?", bag::DROPS)
                } else {
                    format!("Drop {what}?")
                },
                warning: "They lie around you, and are gone when you leave.".into(),
                yes: Box::new(Do::DropAll(r, only)),
                back: Box::new(Screen::Bag { at: 0 }),
            }
        }));
    }
    chosen
}

/// The waystone, open at what one carries and keeps.
pub const STASH: Screen = Screen::Stone {
    tab: 1,
    page: 0,
    pick: None,
};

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

/// How the bag is laid out: who wears it, what they wear, what they carry; what is left is for the thing looked at.
pub struct Plan {
    pub figure: f32,
    pub worn: f32,
    pub carried: f32,
    pub high: f32,
    /// The things and the line above them.
    pub things: f32,
    pub size: Size,
    pub cols: usize,
    pub rows: usize,
}

pub fn bag_plan(w: f32, h: f32) -> Plan {
    let z = size(w, h);
    let (figure, worn, cell, cols, high) = match (z.zoom > 1.0, z.wide > 600.0) {
        (true, _) => (222.0, 172.0, 46.0, 6, 424.0),
        (_, true) => (138.0, 108.0, 24.0, 8, 262.0),
        _ => (0.0, 118.0, 24.0, 6, 184.0),
    };
    let head = head_high(cell * cols as f32 - 2.0);
    // (Below them there is always room for a line or three about oneself.)
    let mine = if z.wide > 600.0 { 42.0 } else { 20.0 };
    let rows = ((high - mine - 9.0 - head) / cell).floor();
    Plan {
        figure,
        worn,
        carried: cell * cols as f32 + 8.0 + BAR,
        high,
        things: rows * cell + 9.0 + head,
        size: Size { cell, ..z },
        cols,
        rows: rows as usize,
    }
}

/// How the stash is laid out: what one carries and what one keeps, and beside them the thing looked at.
pub struct Store {
    pub wide: f32,
    pub size: Size,
    pub cols: usize,
    pub rows: usize,
    /// From the one to the other.
    pub apart: f32,
    pub told: f32,
}

pub fn store_plan(w: f32, h: f32) -> Store {
    let z = size(w, h);
    let (wide, cell, cols) = match (z.zoom > 1.0, z.wide > 600.0) {
        (true, _) => ((w - 40.0).min(1000.0), 46.0, 8),
        (_, true) => ((w - 40.0).min(700.0), 24.0, 8),
        _ => (452.0, 24.0, 6),
    };
    let grid = cell * cols as f32 - 2.0;
    let apart = grid + BAR + 8.0;
    // (Above: title, pages, order. Below: selling all, and the edge.)
    let rows = ((h - 22.0 - 24.0 - 84.0 - head_high(grid)) / cell).floor();
    Store {
        wide,
        size: Size { cell, ..z },
        cols,
        rows: rows.max(3.0) as usize,
        apart,
        told: wide - 2.0 * apart,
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

fn bag_screen(p: &mut Pen, f: &Facts, at: &mut usize, set: &mut Settings, out: &mut Vec<Do>) {
    let Some(hero) = f.hero else {
        out.push(Do::Play);
        return;
    };
    let z = size(p.w, p.h);
    let big = z.zoom > 1.0;
    // Who wears all this, what they wear, what they carry, and the thing looked at.
    let plan = bag_plan(p.w, p.h);
    let (fw, ww, high) = (plan.figure, plan.worn, plan.high);
    let w = z.wide;
    let top = 48.0;
    let x = head_of(p, "Bag", w, (top + high + 22.0).min(p.h - 36.0));
    if p.button(x + 46.0, 21.0, 70.0, "Auto-sell") {
        out.push(Do::Go(Screen::Rules {
            at: None,
            from_bag: true,
        }));
    }
    let heaped = p.ui.shelves.heaps(f, hero, set);
    let n = heaped.iter().filter(|h| h.0 > 1).count();
    if n > 0 {
        let step = if z.wide > 600.0 { 82.0 } else { 66.0 };
        let hx = x + w - step * n as f32 + 4.0;
        let s = "Drop all";
        let sw = p.width(Face::Small, s);
        p.text(Face::Small, hx - sw - 8.0, 32.0, s, DIM);
        out.extend(heaps(p, f, hero, (hx, 21.0), (9, step), set, false));
    }
    let gap = if fw > 0.0 { 8.0 } else { 0.0 };
    if let Some(at) = f.figure.filter(|_| fw > 0.0) {
        p.plate(x, top, fw, high, EDGE);
        // (The whole of them, from the horns to the feet.)
        let zoom = if big { 3.0 } else { 2.0 };
        // (And the whole weapon, wherever it points: they make room for it.)
        let room = (fw - 2.0) / zoom / 2.0 - 5.0;
        let past = f.point.map_or(0.0, |t| t.x - at.x);
        let at =
            godot::prelude::Vector2::new(at.x + (past.abs() - room).max(0.0) * past.signum(), at.y);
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
        // (A relic has a name of its own.)
        let own = known
            .as_ref()
            .filter(|_| item.as_ref().is_some_and(|i| i.relic > 0));
        let below = own
            .map(|d| d.name.as_str())
            .or(base.map(|b| b.name.as_str()))
            .unwrap_or("nothing");
        let (face, down) = if big {
            (Face::Head, 27.0)
        } else {
            (Face::Small, 21.0)
        };
        // (A long name in smaller letters, and in two lines if it has to be.)
        let wide = wx + ww - 4.0 - tx;
        let below = short(&|f, s| p.width(f, s), below, wide);
        if p.width(face, below) <= wide {
            p.text(face, tx, y + down, below, c);
        } else {
            p.lines_of((Face::Small, 9.0), (tx, y + down - 3.0, wide), below, c);
        }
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
    let (gw, gh) = (plan.carried, plan.things);
    p.plate(gx, top, gw, gh, EDGE);
    let lies = crate::logic::trade::placed(&hero.save.pack, hero.laid());
    let to = match f.names.as_slice() {
        [] => None,
        [one] => Some(format!("Give to {}", one.1)),
        _ => Some("Give to ...".to_owned()),
    };
    let board = Board {
        which: Which::Bag,
        name: "bag",
        x: gx + 5.0,
        y: top + 5.0,
        size: plan.size,
        cols: plan.cols,
        rows: plan.rows,
        // (What is being given to somebody stays where it is until that is decided.)
        away: &lies,
        hides: false,
    };
    let chosen = board.draw(p, f, hero, set);
    if let Some(i) = chosen.on
        && let Some(item) = hero.save.pack.get(i)
    {
        let slot = describe(&f.content.loot, item).map(|d| d.slot);
        let away = lies.get(i).copied().unwrap_or(false);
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
        if chosen.hit && !away {
            out.push(Do::PutOn(i));
        }
    }
    // who one is
    let sy = top + gh + 4.0;
    let st = &hero.stats;
    let sh = high - gh - 4.0;
    p.plate(gx, sy, gw, sh, EDGE);
    let first = format!("{} things, {} gold", hero.save.pack.len(), hero.save.gold);
    let parts = [
        format!("{:.0} health", st.hp),
        format!("{:.0} power", st.power),
        format!("{:.0}% guard", st.guard * 100.0),
        format!("{:.0}% critical", st.crit * 100.0),
        format!("{:.0}% haste", st.haste * 100.0),
    ];
    p.text(Face::Small, gx + 6.0, sy + 11.0, &first, GOLD);
    // (As many beside each other as there is room for.)
    let third = ((gw - 8.0) / 3.0).floor();
    for (i, s) in parts.iter().enumerate() {
        let (x, y) = (
            gx + 6.0 + third * (i % 3) as f32,
            sy + 23.0 + 12.0 * (i / 3) as f32,
        );
        if y < sy + sh {
            p.text(Face::Small, x, y, s, PALE);
        }
    }
    // the thing looked at
    let dx = gx + gw + 8.0;
    let dw = x + w - dx;
    p.plate(dx, top, dw, high, EDGE);
    match &shown {
        Some((i, old)) => sheet(
            p,
            f,
            dx + 9.0,
            top + 6.0,
            (dw - 16.0, high - 10.0),
            i,
            old.as_ref(),
        ),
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
    all.extend(shelves::hints(p.ui.pad));
    all.push((&k, "Close"));
    p.hints(&all);
    aside(p, f, hero, (x, top + high + 2.0, w), out);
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

#[cfg(test)]
mod tests {
    use super::*;
    use knell_protocol::Affix;

    /// How wide the letters of the game are.
    fn letters() -> impl Fn(Face, &str) -> f32 {
        let all = include_str!("../../../../godot/assets/gen/font.json");
        let all: serde_json::Value = serde_json::from_str(all).unwrap();
        move |f, s| {
            let f = &all[match f {
                Face::Small => "small",
                Face::Head => "head",
                Face::Title => "title",
            }]["g"];
            let one = |c: char| f[c.to_string().as_str()][5].as_f64().unwrap_or(4.0) as f32;
            s.chars().map(one).sum()
        }
    }

    /// Of every kind and rarity one with as many properties and as high numbers as there can be, and every relic.
    fn things(c: &Content) -> Vec<Item> {
        let mut all = Vec::new();
        for b in &c.loot.bases {
            let of = |rarity: u8, relic: u8, n: usize| {
                let mut i = Item {
                    base: b.id,
                    rarity,
                    level: 30,
                    affixes: Default::default(),
                    relic,
                };
                let mut fit: Vec<_> = c
                    .loot
                    .affixes
                    .iter()
                    .filter(|a| a.slots.is_empty() || a.slots.contains(&b.slot))
                    .collect();
                fit.sort_by_key(|a| std::cmp::Reverse(a.name.len()));
                for a in fit.into_iter().take(n) {
                    let _ = i.affixes.push(Affix {
                        id: a.id,
                        value: 88,
                    });
                }
                i
            };
            for (r, d) in c.loot.rarities.iter().enumerate() {
                all.push(of(r as u8, 0, usize::from(d.affixes[1])));
            }
            let mine = c.loot.relics.iter().filter(|r| r.slot == b.slot);
            all.extend(mine.map(|r| of(4, r.id, 3)));
        }
        all
    }

    #[test]
    fn all_that_is_said_about_a_thing_has_room() {
        let c = Content::game().unwrap();
        let wide = letters();
        let all = things(&c);
        // The columns there are, how high they are, and whether something is compared there.
        let mut places = Vec::new();
        for (w, h) in [
            (480.0, 270.0),
            (640.0, 360.0),
            (800.0, 450.0),
            (960.0, 540.0),
        ] {
            let (bag, store, z) = (bag_plan(w, h), store_plan(w, h), size(w, h));
            let gap = if bag.figure > 0.0 { 8.0 } else { 0.0 };
            let left = z.wide - bag.figure - gap - bag.worn - bag.carried - 16.0;
            let big = w >= 900.0;
            places.push(("bag", left - 16.0, bag.high - 10.0, big));
            let below =
                80.0 + head_high(store.apart - BAR - 8.0) + store.rows as f32 * store.size.cell;
            places.push((
                "stash",
                store.told - 14.0,
                (h - 30.0).max(below) - 92.0,
                big,
            ));
            // As many as there is room for.
            let shown = (bag.cols * bag.rows, store.cols * store.rows);
            let least = if w < 600.0 { (24, 18) } else { (42, 48) };
            assert!(shown.0 >= least.0 && shown.1 >= least.1, "{w}: {shown:?}");
        }
        let mut bad = std::collections::BTreeMap::new();
        for (name, w, high, large) in places {
            for i in &all {
                let slot = describe(&c.loot, i).unwrap().slot;
                let other = |o: &&Item| describe(&c.loot, o).unwrap().slot == slot;
                let old = all.iter().rfind(other);
                let rows = told(&wide, &c, i, old, (w, high, large));
                for r in &rows {
                    assert!(wide(r.face, &r.text) + r.right <= w, "{name}: {}", r.text);
                }
                let tall: f32 = rows.iter().map(|r| r.down).sum();
                if tall > high {
                    let n = describe(&c.loot, i).unwrap().name;
                    let e = bad.entry(name).or_insert((0, 0.0, String::new()));
                    e.0 += 1;
                    if tall > e.1 {
                        (e.1, e.2) = (tall, n);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "too tall: {bad:?} of {}", all.len());
    }

    #[test]
    fn a_name_has_room_beside_its_picture() {
        let c = Content::game().unwrap();
        let wide = letters();
        let relics = c.loot.relics.iter().map(|r| &r.name);
        for n in c.loot.bases.iter().map(|b| &b.name).chain(relics) {
            // (What is left of the box of what is worn, in each of the three sizes.)
            for w in [
                118.0 - 24.0 - 12.0,
                108.0 - 32.0 - 12.0,
                172.0 - 46.0 - 12.0,
            ] {
                let lines = wrapped(&wide, Face::Small, short(&wide, n, w), w);
                let fits = lines.iter().all(|l| wide(Face::Small, l) <= w);
                assert!(fits && lines.len() < 3, "{n} in {w}: {lines:?}");
            }
        }
    }
    #[test]
    fn the_line_above_the_things_has_room_for_every_order() {
        use crate::logic::shelf::{ORDERS, Sorting};
        let c = Content::game().unwrap();
        let wide = letters();
        let small = |s: &str| wide(Face::Small, s);
        for (w, h) in [(480.0, 270.0), (640.0, 360.0), (960.0, 540.0)] {
            let plans = [bag_plan(w, h).size.cell * bag_plan(w, h).cols as f32];
            let store = store_plan(w, h);
            let trade = size(w, h).cell * 6.0;
            for wide in [
                plans[0],
                store.size.cell * store.cols as f32,
                trade,
                27.0 * 6.0,
            ] {
                let [sort, slot, quality] = shelves::parts(wide - 2.0);
                for by in ORDERS {
                    for turned in [false, true] {
                        let s = Sorting { by, turned }.told();
                        let s = shelves::label(&small, "Sort", s, sort);
                        assert!(small(&s) + 4.0 <= sort, "{s} in {sort}");
                    }
                }
                let fits = |what: &str, s: &str, w: f32| {
                    let s = shelves::label(&small, what, s, w);
                    assert!(small(&s) + 4.0 <= w, "{s} in {w}");
                };
                let slots = bag::SLOTS.iter().map(|s| bag::slot_name(*s));
                slots.for_each(|s| fits("Type", s, slot));
                let all = c.loot.rarities.iter();
                all.for_each(|r| fits("Quality", &r.name, quality));
                assert_eq!(shelves::label(&small, "Type", "all", slot), "Type: all");
                let s = shelves::label(&small, "Quality", "all", quality);
                assert_eq!(s, "Quality: all");
            }
        }
    }
}
