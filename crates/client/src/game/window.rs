//! The one window with its tabs, the tab with the friends, and the short menu beside it. Which press leads where: `logic/tabs.rs`.

use knell_sim::Friend;

use super::cards::{self, Beside, Look};
use super::menus::{Do, Facts, Screen, head_of, size};
use super::ui::Pen;
use crate::logic::buttons::{Action, name};
use crate::logic::settings::Settings;
use crate::logic::tabs::{At, Tab};
use crate::net::State;
use crate::view::hud::{BONE, CLOAKS, DIM, EDGE, Face, GOLD, HOT, INK, PALE, RED};

/// Where one is, for whoever decides what a press means.
pub fn at(s: &Screen) -> At {
    let tab = |tab, part| At::Window { tab, part };
    match s {
        Screen::None => At::World,
        Screen::Pause => At::Start,
        Screen::Bag { .. } => tab(Tab::Bag, false),
        Screen::Skills { .. } => tab(Tab::Skills, false),
        Screen::Tree => tab(Tab::Tree, false),
        Screen::Map { all } => tab(Tab::Map, *all),
        Screen::Diary { .. } => tab(Tab::Diary, false),
        Screen::Party => tab(Tab::Friends, false),
        _ => At::Elsewhere,
    }
}

pub fn screen(t: Tab) -> Screen {
    match t {
        Tab::Bag => Screen::Bag { at: 0 },
        Tab::Skills => Screen::Skills { slot: 0, shown: 0 },
        Tab::Tree => Screen::Tree,
        Tab::Map => Screen::Map { all: false },
        Tab::Diary => Screen::Diary { page: 0 },
        Tab::Friends => Screen::Party,
    }
}

/// The window itself, always equally large, with the row of tabs. Gives the left edge and the width of what is in it.
pub fn frame(p: &mut Pen, now: Tab, out: &mut Vec<Do>) -> (f32, f32) {
    p.shade(0.5);
    let w = size(p.w, p.h).wide;
    let x = ((p.w - w) / 2.0).round();
    p.plate(x - 14.0, 12.0, w + 28.0, p.h - 36.0, EDGE);
    let each = if w > 600.0 { 62.0 } else { 46.0 };
    let names = Tab::ALL.map(Tab::name);
    let open = Tab::ALL.iter().position(|t| *t == now).unwrap_or(0);
    if let Some(i) = p.tabs((x - 6.0, 16.0, each), &names, open) {
        out.push(Do::Go(screen(Tab::ALL[i])));
    }
    (x, w)
}

/// What is told of somebody: by what one sees, and in words.
struct Person<'a> {
    name: &'a str,
    level: u8,
    cloak: u8,
    /// Now and at most, if it is known.
    health: Option<(f32, f32)>,
    down: bool,
    place: String,
}

fn card(p: &mut Pen, x: f32, y: f32, w: f32, who: &Person) {
    p.plate(x, y, w, 40.0, if who.down { HOT } else { EDGE });
    let c = CLOAKS[usize::from(who.cloak & 3)];
    p.fill(x + 8.0, y + 8.0, 14.0, 24.0, c, 1.0);
    p.fill(x + 12.0, y + 12.0, 6.0, 7.0, INK, 1.0);
    p.text(Face::Head, x + 30.0, y + 17.0, who.name, BONE);
    let nx = x + 30.0 + p.width(Face::Head, who.name) + 10.0;
    p.text(
        Face::Small,
        nx,
        y + 16.0,
        &format!("Level {}", who.level),
        GOLD,
    );
    let tx = x + 30.0;
    if let Some((hp, most)) = who.health {
        const LONG: f32 = 80.0;
        p.fill(tx, y + 25.0, LONG, 6.0, INK, 1.0);
        let part = (hp / most.max(1.0)).clamp(0.0, 1.0);
        p.fill(
            tx + 1.0,
            y + 26.0,
            ((LONG - 2.0) * part).round(),
            4.0,
            RED,
            1.0,
        );
        let s = if who.down {
            "is down".into()
        } else {
            format!("{hp:.0} of {most:.0} health")
        };
        let c = if who.down { HOT } else { PALE };
        p.text(Face::Small, tx + LONG + 6.0, y + 31.0, &s, c);
        p.text(Face::Small, tx + LONG + 100.0, y + 31.0, &who.place, DIM);
    } else {
        p.text(Face::Small, tx, y + 31.0, &who.place, DIM);
    }
}

/// Who is here, how they are, and what one can do together.
pub fn party(p: &mut Pen, f: &Facts, set: &Settings, out: &mut Vec<Do>) {
    let (Some(hero), Some(m)) = (f.hero, f.mirror) else {
        return out.push(Do::Play);
    };
    let (x, w) = frame(p, Tab::Friends, out);
    let area = |id: u8| f.content.area(id).map_or("", |a| a.def.name.as_str());
    let mut y = 46.0;
    let sheet = &hero.save.sheet;
    let own = Person {
        name: &sheet.name,
        level: sheet.level,
        cloak: sheet.look[0],
        health: Some((hero.hp.max(0.0).ceil(), hero.stats.hp.round())),
        down: hero.downed,
        place: format!("You, in {}", area(m.area.area)),
    };
    card(p, x, y, w, &own);
    y += 46.0;
    for fr in m.friends.values() {
        let Friend { info, state, .. } = fr;
        let far = fr.pos.dist(hero.pos);
        let place = match state {
            Some(_) => format!("{far:.0} m away"),
            None => format!("in {}", area(info.area)),
        };
        let who = Person {
            name: &info.sheet.name,
            level: info.sheet.level,
            cloak: info.sheet.look[0],
            health: state.map(|s| (f32::from(s.hp), f32::from(s.hp_max))),
            down: info.downed,
            place,
        };
        // (Below each other where it is narrow.)
        let wide = w > 600.0;
        card(p, x, y, w, &who);
        let (bw, bx) = (74.0, x + w - 82.0);
        let first = if wide {
            (bx - bw - 6.0, y + 12.0)
        } else {
            (bx, y + 3.0)
        };
        let n = p.ui.names.len();
        if p.button_if(first.0, first.1, bw, "Trade", m.trade.is_none()) {
            out.push(Do::Trade(info.id));
        }
        p.ui.names[n] = format!("Trade with {}", who.name);
        let second = if wide { y + 12.0 } else { y + 21.0 };
        if p.button_if(bx, second, bw, "Go to them", f.at_stone && !info.downed) {
            out.push(Do::Follow(info.id));
        }
        p.ui.names[n + 1] = format!("Go to {}", who.name);
        y += 46.0;
    }
    let key = |a| set.keys.of(a, p.ui.pad).map_or(String::new(), name);
    let (menu, take) = (key(Action::Menu), key(Action::Use));
    if m.friends.is_empty() {
        let s = if f.online {
            format!("Nobody else is here. Invite friends, or join one, in the menu ({menu}).")
        } else {
            "Nobody else is here.".into()
        };
        p.lines(x, y + 12.0, w, &s, PALE);
    } else {
        let s = format!(
            "Going to a friend begins at a waystone. A trade also begins beside them, with {take}; a gift in the bag."
        );
        p.lines(x, y + 12.0, w, &s, DIM);
    }
    p.hints(&[(p.accept(), "Choose"), (p.back(), "Close")]);
}

/// The short menu: going on, settings, inviting and joining, leaving. All else is in the window.
pub fn start(p: &mut Pen, f: &Facts, out: &mut Vec<Do>) {
    let w = 200.0;
    let alone = f.state == Some(State::Alone);
    let away = matches!(f.state, Some(State::Away { .. } | State::Reconnecting));
    let line = match &f.state {
        Some(State::Alone) => "The game is paused.",
        Some(State::Hosting) => "Your friends are still playing.",
        Some(State::Reconnecting) => "Connection lost. Reconnecting.",
        _ => "You are in a friend's world. The game goes on.",
    };
    let screens = [
        (
            "Settings",
            true,
            Screen::Settings {
                tab: 0,
                bind: None,
                from_title: false,
            },
        ),
        (
            if alone {
                "Invite friends"
            } else {
                "Friends here"
            },
            f.online && !away,
            Screen::Invite {
                shown: false,
                copied: 9.0,
            },
        ),
        (
            "Join a friend",
            f.online,
            Screen::Join {
                typed: String::new(),
                from_title: false,
            },
        ),
    ];
    let leave = [
        ("Leave this game", away, Do::Leave),
        ("To the title", true, Do::ToTitle),
        ("Quit", true, Do::Quit),
    ];
    let rows = 1 + screens.iter().filter(|s| s.1).count() + leave.iter().filter(|s| s.1).count();
    let high = 76.0 + 21.0 * rows as f32;
    let x = head_of(p, "Menu", w, high);
    let mut y = 52.0 + p.lines(x, 52.0, w, line, DIM) - 4.0;
    let line = |p: &mut Pen, y: &mut f32, s: &str| {
        *y += 21.0;
        p.button(x, *y - 21.0, w, s)
    };
    if line(p, &mut y, "Go on") || p.ui.back {
        out.push(Do::Play);
    }
    for (s, there, to) in screens {
        if there && line(p, &mut y, s) {
            out.push(Do::Go(to));
        }
    }
    y += 6.0;
    for (s, there, what) in leave {
        if there && line(p, &mut y, s) {
            out.push(what);
        }
    }
    p.lines(x, y + 8.0, w, "Your progress is saved automatically.", DIM);
    p.hints(&[(p.accept(), "Choose"), (p.back(), "Go on")]);
}

/// Before something that lies there, while there is time to look at it: what it is, beside what is worn.
pub fn ground(p: &mut Pen, f: &Facts) {
    let (Some(hero), Some(item)) = (f.hero, f.ground) else {
        return;
    };
    let old = cards::worn_instead(f.content, hero, item);
    let l = Look {
        item,
        beside: Beside::Worn(old.as_ref()),
        says: "On the ground",
        foot: None,
    };
    let at = cards::on_the_ground(p.w, p.h);
    cards::draw(p, f.content, &l, at, false);
}
