//! The rules for selling at once what one picks up: a sentence for each, and what it would mean for what is carried now.

use knell_sim::loot::describe;
use knell_sim::{Hero, SellRule};

use super::menus::{Do, Facts, Screen, head_of, rarity_color};
use super::ui::Pen;
use crate::logic::settings::Settings;
use crate::logic::{bag, rules};
use crate::view::hud::{BONE, DIM, EDGE, Face, GOLD, GREEN, PALE};

/// So many rules there may be.
const MOST: usize = 6;

pub fn screen(
    p: &mut Pen,
    f: &Facts,
    set: &Settings,
    at: &mut Option<usize>,
    from_bag: bool,
    out: &mut Vec<Do>,
) {
    let Some(hero) = f.hero else {
        return out.push(Do::Play);
    };
    let w = (p.w - 40.0).min(560.0);
    match at.filter(|i| *i < hero.save.rules.len()) {
        Some(i) => one(p, f, (hero, set), (w, i), at, out),
        None => all(p, f, hero, w, at, from_bag, out),
    }
}

/// With rule `i` changed like this.
fn with(hero: &Hero, i: usize, r: SellRule) -> Do {
    let mut all = hero.save.rules.clone();
    all[i] = r;
    Do::Rules(all)
}

fn all(
    p: &mut Pen,
    f: &Facts,
    hero: &Hero,
    w: f32,
    at: &mut Option<usize>,
    from_bag: bool,
    out: &mut Vec<Do>,
) {
    let x = head_of(p, "Auto-sell", w, 310.0);
    let s = "Anything that matches a rule is sold the moment you pick it up. Never sold: what you wear, rewards, gifts, trades, what you have dropped yourself, and relics unless a rule names them.";
    p.lines(x, 52.0, w, s, DIM);
    let mut y = 80.0;
    let list = &hero.save.rules;
    if list.is_empty() {
        p.text(
            Face::Small,
            x,
            y + 8.0,
            "There are no rules: you keep everything.",
            PALE,
        );
        y += 20.0;
    }
    for (i, r) in list.iter().enumerate() {
        let h = p.spot(x, y, w - 144.0, 27.0);
        p.ui.names[h.index] = format!("rule {i}");
        p.plate(x, y, w - 144.0, 27.0, if h.on { BONE } else { EDGE });
        p.fill(x + 6.0, y + 8.0, 10.0, 10.0, EDGE, 1.0);
        if r.on {
            p.fill(x + 8.0, y + 10.0, 6.0, 6.0, GOLD, 1.0);
        }
        let c = if r.on { BONE } else { DIM };
        let s = rules::told(f.content, r);
        let one = p.width(Face::Small, &s) <= w - 176.0;
        let sy = if one { y + 17.0 } else { y + 11.0 };
        p.lines_of((Face::Small, 11.0), (x + 24.0, sy, w - 176.0), &s, c);
        if h.hit {
            let mut r = r.clone();
            r.on = !r.on;
            p.ui.sounds.push("ui/confirm");
            out.push(with(hero, i, r));
        }
        if p.button(x + w - 138.0, y + 5.0, 66.0, "Change") {
            *at = Some(i);
        }
        if p.button(x + w - 68.0, y + 5.0, 68.0, "Remove") {
            let mut all = list.clone();
            all.remove(i);
            out.push(Do::Rules(all));
        }
        y += 31.0;
    }
    if p.button_if(x, y + 4.0, 110.0, "Add a rule", list.len() < MOST) {
        let mut all = list.clone();
        // (Off, until somebody has seen what it would mean.)
        all.push(SellRule {
            rarities: vec![0],
            ..Default::default()
        });
        *at = Some(all.len() - 1);
        out.push(Do::Rules(all));
    }
    let on = list.iter().filter(|r| r.on).count();
    let s = match on {
        0 => "All rules are off".into(),
        1 => "1 rule is on".into(),
        n => format!("{n} rules are on"),
    };
    p.text(
        Face::Small,
        x + 122.0,
        y + 15.0,
        &s,
        if on > 0 { GREEN } else { DIM },
    );
    if p.ui.back {
        out.push(Do::Go(if from_bag {
            Screen::Bag { at: 0 }
        } else {
            Screen::Settings {
                tab: 2,
                bind: None,
                from_title: false,
            }
        }));
    }
    p.hints(&[(p.accept(), "On, off"), (p.back(), "Back")]);
}

fn one(
    p: &mut Pen,
    f: &Facts,
    (hero, set): (&Hero, &Settings),
    (w, i): (f32, usize),
    at: &mut Option<usize>,
    out: &mut Vec<Do>,
) {
    let x = head_of(p, "Change a rule", w, 310.0);
    let old = &hero.save.rules[i];
    let mut r = old.clone();
    p.lines(x, 54.0, w, &rules::told(f.content, &r), GOLD);
    let left = (w * 0.56).floor();
    let mut y = 82.0;
    let small = ((left - 8.0) / 3.0).floor();

    p.text(Face::Small, x, y, "Of which quality", DIM);
    let names = &f.content.loot.rarities;
    let every: Vec<u8> = (0..names.len() as u8).collect();
    for n in &every {
        let (bx, by) = (
            x + (small + 4.0) * f32::from(n % 3),
            y + 5.0 + 20.0 * f32::from(n / 3),
        );
        if p.tab(
            bx,
            by,
            small,
            &names[usize::from(*n)].name,
            r.rarities.contains(n),
        ) {
            r.rarities = rules::turned(&r.rarities, &every, *n);
        }
    }
    y += 62.0;
    let s = if r.slots.is_empty() {
        "What: everything"
    } else {
        "What: only"
    };
    p.text(Face::Small, x, y, s, DIM);
    for (n, s) in bag::SLOTS.into_iter().enumerate() {
        let (bx, by) = (
            x + (small + 4.0) * (n % 3) as f32,
            y + 5.0 + 20.0 * (n / 3) as f32,
        );
        if p.tab(bx, by, small, bag::slot_name(s), r.slots.contains(&s)) {
            r.slots = rules::turned(&r.slots, &bag::SLOTS, s);
        }
    }
    y += 56.0;
    let mut n = rules::BELOW.iter().position(|b| *b == r.below).unwrap_or(0);
    let words = [
        "any level",
        "1 below you",
        "3 below you",
        "5 below you",
        "8 below you",
        "12 below you",
    ];
    if p.choice(x, y, left, "Level", &words, &mut n) {
        r.below = rules::BELOW[n];
    }
    p.tick(
        x,
        y + 17.0,
        left,
        "Only if no better than what I wear",
        &mut r.worse,
    );
    p.tick(x, y + 34.0, left, "This rule is on", &mut r.on);
    if p.button(x, y + 58.0, 90.0, "Done") || p.ui.back {
        *at = None;
    }

    // What it would mean now.
    let dx = x + left + 12.0;
    let dw = w - left - 12.0;
    p.plate(dx, 72.0, dw, 226.0, EDGE);
    let (all, gold) = p.ui.shelves.meant(f, hero, set, &r);
    let s = match all.len() {
        0 => "Nothing you carry now matches.".into(),
        n => format!(
            "{n} of the {} things you carry match, worth {gold} gold:",
            hero.save.pack.len()
        ),
    };
    let mut ty = 88.0 + p.lines(dx + 8.0, 88.0, dw - 16.0, &s, PALE) + 3.0;
    const LINES: usize = 11;
    let shown = if all.len() > LINES {
        LINES - 1
    } else {
        all.len()
    };
    for i in &all[..shown] {
        let item = &hero.save.pack[*i];
        if let Some(d) = describe(&f.content.loot, item) {
            let mut name = d.name;
            while p.width(Face::Small, &name) > dw - 16.0 {
                name.pop();
            }
            p.text(Face::Small, dx + 8.0, ty, &name, rarity_color(item.rarity));
        }
        ty += 12.0;
    }
    if all.len() > shown {
        p.text(
            Face::Small,
            dx + 8.0,
            ty,
            &format!("and {} more", all.len() - shown),
            DIM,
        );
    }
    p.text(
        Face::Small,
        dx + 8.0,
        290.0,
        "These stay: only what you pick up is sold.",
        DIM,
    );
    if r != *old {
        out.push(with(hero, i, r));
    }
    p.hints(&[(p.accept(), "Choose"), (p.back(), "Done")]);
}
