//! The tab with the skills: which are in the four slots, which there are, and how each of them can be. (Its words and numbers:
//! `logic/skills.rs`; what may be changed when: `knell_sim::Hero`.)

use knell_sim::{Content, Hero, SLOTS, SkillDef, WAYS, forged};

use super::menus::{Do, Facts, Size, size};
use super::poses;
use super::ui::Pen;
use super::window;
use crate::logic::buttons::{Action, name};
use crate::logic::settings::Settings;
use crate::logic::skills::numbers;
use crate::logic::tabs::Tab;
use crate::view::hud::{BONE, BRASS, DIM, EDGE, Face, GOLD, GREEN, HOT, INK, PALE, PANEL};

pub const BUTTONS: [Action; SLOTS] = [
    Action::Skill1,
    Action::Skill2,
    Action::Skill3,
    Action::Skill4,
];

/// Skills beside each other.
const COLS: usize = 5;
const GAP: f32 = 6.0;
const ROW: f32 = 17.0;

/// Where everything is, by how much room there is.
struct Plan {
    cell: f32,
    zoom: f32,
    /// Width of the left side, and x of the right one.
    left: f32,
    slots: f32,
    pool: f32,
    ways: f32,
}

fn plan(z: Size) -> Plan {
    // (In the smallest one the letters are large and there is little room: everything close together.)
    let (cell, zoom, air) = match z.wide {
        w if w > 800.0 => (46.0, 2.0, 16.0),
        w if w > 600.0 => (32.0, 1.0, 10.0),
        _ => (24.0, 1.0, 0.0),
    };
    // (The names of the buttons are not to touch the heading below them.)
    let tight = if air == 0.0 { 4.0 } else { 0.0 };
    let slots = 53.0 + air - tight;
    let pool = slots + cell + 23.0 + air + tight;
    Plan {
        cell,
        zoom,
        left: (cell + GAP) * COLS as f32 + 34.0,
        slots,
        pool,
        ways: pool + 2.0 * (cell + GAP) + 12.0 + air,
    }
}

/// Something new: a small mark in the corner.
fn mark(p: &mut Pen, x: f32, y: f32) {
    p.fill(x - 1.0, y - 1.0, 6.0, 6.0, INK, 1.0);
    p.fill(x, y, 4.0, 4.0, GREEN, 1.0);
}

/// Its picture in a cell.
fn cell(p: &mut Pen, (x, y): (f32, f32), l: &Plan, key: &str, edge: u32) {
    p.plate(x, y, l.cell, l.cell, edge);
    let off = ((l.cell - 20.0 * l.zoom) / 2.0).round();
    if !key.is_empty() {
        p.icon_of(poses::skill_icon(key), x + off, y + off, l.zoom);
    }
}

/// `slot`: the one that is being filled. `shown`: the skill whose variants are listed, 0: the one in that slot.
pub fn screen(
    p: &mut Pen,
    f: &Facts,
    set: &Settings,
    slot: &mut usize,
    shown: &mut u8,
    out: &mut Vec<Do>,
) {
    let (Some(hero), Some(m)) = (f.hero, f.mirror) else {
        return out.push(Do::Play);
    };
    let (x, w) = window::frame(p, Tab::Skills, out);
    let c = f.content;
    let l = plan(size(p.w, p.h));
    let may = hero.may_change(m);
    let s = if may {
        "Changed freely while no enemy is near"
    } else {
        "Not while enemies are near"
    };
    // (Beside the tabs, where there is room for it.)
    let sw = p.width(Face::Small, s);
    if w > 600.0 {
        p.text(
            Face::Small,
            x + w - sw,
            29.0,
            s,
            if may { DIM } else { HOT },
        );
    }
    let slots = hero.save.skills.slots;
    if *shown == 0 {
        *shown = slots[*slot].max(1);
    }
    if p.ui.fresh {
        p.ui.focus = *slot;
        p.ui.fresh = false;
    }
    // What is told on the right: a skill, and which variant of it.
    let mut told = (*shown, hero.save.way_of(c, *shown));
    let mut hint = "Choose";

    p.text(Face::Small, x, l.slots - 5.0, "In your slots", GOLD);
    for (i, id) in slots.iter().enumerate() {
        let at = x + (l.cell + GAP + 8.0) * i as f32;
        let h = p.spot(at, l.slots, l.cell, l.cell);
        p.ui.names[h.index] = format!("Slot {}", i + 1);
        if h.hit {
            (*slot, *shown) = (i, (*id).max(1));
            // (On to what could be in it.)
            if p.ui.leads() {
                p.ui.leads_on(SLOTS + place(c, *shown));
            }
            p.ui.sounds.push("ui/move");
        }
        if h.on {
            p.fill(
                at - 1.0,
                l.slots - 1.0,
                l.cell + 2.0,
                l.cell + 2.0,
                BONE,
                1.0,
            );
            hint = "Fill this slot";
            if *id != 0 {
                told = (*id, hero.save.way_of(c, *id));
                if p.ui.leads() {
                    *shown = *id;
                }
            }
        }
        let key = c.hero.skill(*id).map_or("", |s| s.key());
        cell(
            p,
            (at, l.slots),
            &l,
            key,
            if i == *slot { GOLD } else { EDGE },
        );
        let b = set
            .keys
            .of(BUTTONS[i], p.ui.pad)
            .map_or(String::new(), name);
        let color = if i == *slot { GOLD } else { DIM };
        p.centred(
            Face::Small,
            at + l.cell / 2.0,
            l.slots + l.cell + 10.0,
            &b,
            color,
        );
    }

    p.text(Face::Small, x, l.pool - 5.0, "All skills", GOLD);
    for (i, s) in c.hero.pool.iter().enumerate() {
        let at = (
            x + (l.cell + GAP) * (i % COLS) as f32,
            l.pool + (l.cell + GAP) * (i / COLS) as f32,
        );
        let h = p.spot(at.0, at.1, l.cell, l.cell);
        p.ui.names[h.index] = s.name().into();
        let knows = hero.save.knows(c, s.id, 0);
        if h.on {
            let r = l.cell + 2.0;
            p.fill(at.0 - 1.0, at.1 - 1.0, r, r, BONE, 1.0);
            told = (s.id, hero.save.way_of(c, s.id));
            if p.ui.leads() {
                *shown = s.id;
            }
            hint = match () {
                () if !knows => "",
                () if slots[*slot] == s.id => "Variants",
                () => "Put into the slot",
            };
        }
        if h.hit {
            if *shown != s.id {
                // (By hand: looked at with the first click, taken with the second.)
                *shown = s.id;
                p.ui.sounds.push("ui/move");
            } else if !knows {
                p.ui.sounds.push("ui/error");
            } else if slots[*slot] == s.id {
                if p.ui.leads() {
                    let way = hero.save.way_of(c, s.id);
                    p.ui.leads_on(SLOTS + c.hero.pool.len() + usize::from(way));
                }
                p.ui.sounds.push("ui/move");
            } else {
                out.push(Do::PutSkill(*slot, s.id));
            }
        }
        let edge = match () {
            () if slots.contains(&s.id) => GOLD,
            () if *shown == s.id => BONE,
            () => EDGE,
        };
        cell(p, at, &l, s.key(), edge);
        if !knows {
            let inner = l.cell - 4.0;
            p.fill(at.0 + 2.0, at.1 + 2.0, inner, inner, PANEL, 0.72);
            let level = s.level.to_string();
            let mid = (at.0 + l.cell / 2.0, at.1 + l.cell / 2.0 + 4.0);
            p.centred(Face::Small, mid.0, mid.1, &level, PALE);
        }
        if hero.save.unseen(c).any(|u| u.0 == s.id) {
            mark(p, at.0 + l.cell - 5.0, at.1 + 1.0);
        }
    }

    let Some(def) = c.hero.skill(*shown) else {
        return;
    };
    p.text(
        Face::Small,
        x,
        l.ways - 5.0,
        &format!("{}, in one of these ways", def.name()),
        GOLD,
    );
    let chosen = hero.save.way_of(c, def.id);
    for way in 0..=WAYS as u8 {
        let y = l.ways + ROW * f32::from(way);
        let wide = l.left - 14.0;
        let h = p.spot(x, y, wide, ROW - 1.0);
        let title = way_name(def, way);
        p.ui.names[h.index] = title.into();
        let knows = hero.save.knows(c, def.id, way);
        if h.on {
            p.fill(x, y, wide, ROW - 1.0, BRASS, 0.35);
            p.fill(x, y, 2.0, ROW - 1.0, GOLD, 1.0);
            told = (def.id, way);
            hint = if knows && way != chosen {
                "Take this one"
            } else {
                ""
            };
        }
        if h.hit {
            if !knows {
                p.ui.sounds.push("ui/error");
            } else if way != chosen {
                out.push(Do::ChooseWay(def.id, way));
            }
        }
        p.fill(x + 6.0, y + 4.0, 8.0, 8.0, EDGE, 1.0);
        p.fill(x + 7.0, y + 5.0, 6.0, 6.0, PANEL, 1.0);
        if way == chosen && hero.save.knows(c, def.id, 0) {
            p.fill(x + 8.0, y + 6.0, 4.0, 4.0, GOLD, 1.0);
        }
        let color = match () {
            () if !knows => DIM,
            () if h.on || way == chosen => BONE,
            () => PALE,
        };
        p.text(Face::Small, x + 19.0, y + 11.0, title, color);
        if !knows {
            let s = format!("Level {}", level_of(def, way));
            let sw = p.width(Face::Small, &s);
            p.text(Face::Small, x + wide - sw - 4.0, y + 11.0, &s, DIM);
        } else if hero.save.unseen(c).any(|u| u == (def.id, way)) {
            mark(p, x + wide - 9.0, y + 5.0);
        }
    }

    let right = (x + l.left, w - l.left);
    describe(p, c, hero, told, right, may);
    if hero.save.unseen(c).any(|u| u == told) {
        out.push(Do::Looked(told.0, told.1));
    }
    let take = (p.accept(), hint);
    let close = (p.back(), "Close");
    if hint.is_empty() {
        p.hints(&[close]);
    } else {
        p.hints(&[take, close]);
    }
}

/// Which one in the list this is.
fn place(c: &Content, id: u8) -> usize {
    c.hero.pool.iter().position(|s| s.id == id).unwrap_or(0)
}

fn way_name(s: &SkillDef, way: u8) -> &str {
    let w = usize::from(way).checked_sub(1);
    w.and_then(|w| s.ways.get(w)).map_or("Plain", |w| &w.name)
}

fn level_of(s: &SkillDef, way: u8) -> u8 {
    let w = usize::from(way).checked_sub(1);
    w.and_then(|w| s.ways.get(w)).map_or(s.level, |w| w.level)
}

/// What it is called, for whoever says that there is something new.
pub fn title(c: &Content, id: u8, way: u8) -> String {
    let Some(s) = c.hero.skill(id) else {
        return String::new();
    };
    if way == 0 {
        s.name().into()
    } else {
        format!("{}, {}", s.name(), way_name(s, way))
    }
}

/// Everything about one of them: what it does, its numbers, and where it is.
fn describe(
    p: &mut Pen,
    c: &Content,
    hero: &Hero,
    (id, way): (u8, u8),
    (x, w): (f32, f32),
    may: bool,
) {
    let Some(s) = c.hero.skill(id) else { return };
    let high = p.h - 76.0;
    p.plate(x, 40.0, w, high, EDGE);
    let (tx, tw) = (x + 9.0, w - 18.0);
    let knows = hero.save.knows(c, id, way);
    let mut y = 55.0;
    let head = if way == 0 { s.name() } else { way_name(s, way) };
    p.text(Face::Head, tx, y, head, if knows { GOLD } else { BONE });
    if way > 0 {
        let sw = p.width(Face::Small, s.name());
        p.text(Face::Small, x + w - 9.0 - sw, y, s.name(), DIM);
    }
    p.fill(tx, y + 5.0, tw, 1.0, BRASS, 1.0);
    y += 18.0;
    let text = usize::from(way).checked_sub(1).and_then(|w| s.ways.get(w));
    let text = text.map_or(&s.text, |w| &w.text);
    y += p.lines(tx, y, tw, text, PALE) + 5.0;
    if let Some(d) = forged(c, &hero.save, id, way) {
        let all = numbers(&d, hero.stats.power, hero.stats.haste);
        let wide = all.iter().map(|l| p.width(Face::Small, l.0));
        let wide = wide.fold(0.0, f32::max) + 10.0;
        for (what, much) in all {
            p.text(Face::Small, tx, y, what, DIM);
            y += p.lines(tx + wide, y, tw - wide, &much, BONE);
        }
    }
    y += 5.0;
    let slot = hero.save.skills.slots.iter().position(|i| *i == id);
    let used = slot.is_some() && hero.save.way_of(c, id) == way;
    let (line, color) = match slot {
        _ if !hero.save.knows(c, id, 0) => (format!("Learned at level {}", s.level), DIM),
        _ if !knows => (format!("Learned at level {}", level_of(s, way)), DIM),
        _ if !may => ("Not while enemies are near".into(), HOT),
        Some(i) if used => (format!("In slot {}", i + 1), GREEN),
        _ => ("What is changed has to recover first".into(), DIM),
    };
    y += p.lines(tx, y, tw, &line, color) + 12.0;
    // (Where there is room: the ways it can be learned in, so that one can compare them at a glance.)
    if way > 0 || p.h < 340.0 {
        return;
    }
    for (i, v) in s.ways.iter().enumerate() {
        let knows = hero.save.knows(c, id, i as u8 + 1);
        p.text(Face::Small, tx, y, &v.name, if knows { GOLD } else { DIM });
        if !knows {
            let s = format!("Level {}", v.level);
            let sw = p.width(Face::Small, &s);
            p.text(Face::Small, x + w - 9.0 - sw, y, &s, DIM);
        }
        y += 11.0;
        y += p.lines(tx, y, tw, &v.text, DIM) + 5.0;
    }
}
