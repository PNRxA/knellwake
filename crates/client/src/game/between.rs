//! What one does between fights: the tree of skills, and at a waystone travelling, stash, smith and harder nights.

use godot::prelude::{Rect2, Vector2};
use knell_protocol::{AreaState, EventState, Item};
use knell_sim::loot::describe;
use knell_sim::{Content, FindKind, Hero, Mirror, Place, V2, open_nodes, v2};

use super::cards::{self, Beside, Look};
use super::menus::{
    Do, Facts, Screen, Size, head, item_icon, looks, place, rarity_color, smith_plan, store_plan,
};
use super::shelves::{Board, Which, head_high};
use super::ui::Pen;
use super::window;
use crate::logic::atlas::{self, Next, Seen};
use crate::logic::bag;
use crate::logic::chart::Sheet;
use crate::logic::settings::Settings;
use crate::logic::signpost;
use crate::logic::skills;
use crate::logic::tabs::{Tab, turn_names, turned};
use crate::net::State;
use crate::view::hud::{BONE, BRASS, DIM, EDGE, Face, GOLD, GREEN, HOT, Hud, Op, PALE, PANEL, col};

/// What a waystone offers.
pub const TABS: [&str; 5] = ["Travel", "Stash", "Smith", "Nights", "Mirror"];

/// Where one can go: area, stone, and what it is called.
pub fn stones(
    c: &Content,
    hero: &Hero,
    realm: &[AreaState],
    built: &[String],
) -> Vec<(u8, u8, String)> {
    let mut all = Vec::new();
    for a in c.areas.iter().filter(|a| built.contains(&a.def.key)) {
        let id = a.def.id;
        let here = realm.iter().find(|r| r.area == id).map_or(0, |r| r.ways);
        let been = hero.save.ways.iter().find(|w| w.0 == id).map_or(0, |w| w.1);
        for (i, w) in a.def.waypoints.iter().enumerate() {
            if (here | been) >> i & 1 == 1 {
                let name = w.key.replace('_', " ");
                all.push((id, i as u8, format!("{}: {name}", a.def.name)));
            }
        }
    }
    all
}

/// How the tree lies: how far one column is from the next, how far its branches are apart, where the text begins, how wide all is.
struct Grove {
    col: f32,
    gap: f32,
    text: f32,
    wide: f32,
}

/// From one row to the next, the size of a node, and how high the plate with the text is.
const ROW: f32 = 34.0;
const NODE: f32 = 24.0;
const TOLD: f32 = 164.0;

fn grove(wide: f32) -> Grove {
    if wide >= 600.0 {
        Grove {
            col: 36.0,
            gap: 16.0,
            text: 368.0,
            wide: 612.0,
        }
    } else {
        Grove {
            col: 27.0,
            gap: 10.0,
            text: 272.0,
            wide: 452.0,
        }
    }
}

impl Grove {
    /// Where a node lies, from the left edge of all. (Three columns are one branch.)
    fn at(&self, n: [u8; 2]) -> (f32, f32) {
        let branch = f32::from(n[0] / 3);
        let x = self.col * f32::from(n[0]) + self.gap * branch;
        (x, 60.0 + ROW * f32::from(n[1]))
    }
}

/// What is said under its text: whether it can be learned.
fn standing(has: bool, open: bool, free: usize, at_ease: bool) -> (&'static str, u32) {
    match (has, open) {
        (true, _) => ("Learned", GOLD),
        (_, true) if free > 0 => ("Available", GREEN),
        (_, true) if !at_ease => ("Not while enemies are near", DIM),
        (_, true) => ("Needs a point", DIM),
        _ => ("Learn what is above it first", DIM),
    }
}

pub fn tree(p: &mut Pen, f: &Facts, out: &mut Vec<Do>) {
    let Some(hero) = f.hero else {
        return out.push(Do::Play);
    };
    let (fx, fw) = window::frame(p, Tab::Tree, out);
    let g = grove(fw);
    let x = (fx + (fw - g.wide) / 2.0).round();
    let (free, learned) = (hero.save.free_points(), &hero.save.learned);
    // (Points that are left when everything is learned are for nothing.)
    let all = open_nodes(f.content, learned).next().is_none();
    let free = if all { 0 } else { free };
    let s = match free {
        _ if !f.at_ease => "Not while enemies are near".to_string(),
        0 if all => "Everything is learned".to_string(),
        0 => "You get a point each level".to_string(),
        1 => "1 point to spend".to_string(),
        n => format!("{n} points to spend"),
    };
    let sw = p.width(Face::Small, &s);
    let c = match (f.at_ease, free > 0) {
        (false, _) => HOT,
        (_, true) => GREEN,
        _ => DIM,
    };
    p.text(Face::Small, fx + fw - sw, 29.0, &s, c);
    let free = if f.at_ease { free } else { 0 };
    let open: Vec<u8> = open_nodes(f.content, learned).map(|n| n.id).collect();
    let at = |n: [u8; 2]| {
        let (nx, ny) = g.at(n);
        (x + nx, ny)
    };
    for (i, name) in ["Blade", "Bowl", "Rose"].iter().enumerate() {
        p.text(Face::Small, at([3 * i as u8, 0]).0, 54.0, name, GOLD);
    }
    let nodes = &f.content.growth.tree;
    // The ways first, under the nodes; those that are open over those that are not.
    for open in [false, true] {
        let c = if open { GOLD } else { 0x55637f };
        for n in nodes {
            let (x1, y1) = at(n.at);
            let before = nodes.iter().filter(|b| n.after.contains(&b.id));
            for before in before.filter(|b| learned.contains(&b.id) == open) {
                let (x0, y0) = at(before.at);
                // Down, across, down: never aslant.
                let (cx0, cx1, mid) = (x0 + 12.0, x1 + 12.0, y0 + 29.0);
                p.fill(cx0, y0 + 24.0, 1.0, mid - y0 - 23.0, c, 1.0);
                p.fill(cx0.min(cx1), mid, (cx0 - cx1).abs() + 1.0, 1.0, c, 1.0);
                p.fill(cx1, mid, 1.0, (y1 - mid).max(1.0), c, 1.0);
            }
        }
    }
    let mut shown = None;
    for n in nodes {
        let (nx, ny) = at(n.at);
        let has = learned.contains(&n.id);
        let can = open.contains(&n.id) && free > 0;
        let h = p.spot(nx, ny, NODE, NODE);
        p.ui.names[h.index] = n.name.clone();
        if h.on {
            p.fill(nx - 1.0, ny - 1.0, 26.0, 26.0, BONE, 1.0);
            shown = Some(n);
        }
        let edge = match (has, can) {
            (true, _) => GOLD,
            (_, true) => GREEN,
            _ => 0x5a6a88,
        };
        p.plate(nx, ny, 24.0, 24.0, edge);
        p.icon(&format!("n_{}", n.key), nx + 2.0, ny + 2.0);
        if !has {
            let veil = if can { 0.12 } else { 0.42 };
            p.fill(nx + 2.0, ny + 2.0, 20.0, 20.0, PANEL, veil);
        }
        if h.hit {
            if can {
                out.push(Do::Learn(n.id));
            } else if !has {
                p.ui.sounds.push("ui/error");
            }
        }
    }
    let (dx, dw) = (x + g.text, g.wide - g.text);
    p.plate(dx, 46.0, dw, TOLD, EDGE);
    if let Some(n) = shown {
        let has = learned.contains(&n.id);
        let mut y = 62.0;
        p.text(
            Face::Head,
            dx + 9.0,
            y,
            &n.name,
            if has { GOLD } else { BONE },
        );
        y += 6.0;
        p.fill(dx + 9.0, y, dw - 18.0, 1.0, BRASS, 1.0);
        y += 14.0;
        y += p.lines(dx + 9.0, y, dw - 18.0, &n.text, PALE) + 6.0;
        // (What is about a skill does nothing while that is in no slot.)
        if let Some(s) = skills::idle(f.content, &hero.save, &n.effects) {
            y += p.lines(dx + 9.0, y, dw - 18.0, &s, DIM) + 6.0;
        }
        let (word, c) = standing(has, open.contains(&n.id), free, f.at_ease);
        p.lines(dx + 9.0, y, dw - 18.0, word, c);
    }
    let price = hero.save.respec_price(f.content);
    let can = !learned.is_empty() && price <= hero.save.gold && f.at_ease;
    if p.button_if(
        dx,
        46.0 + TOLD + 8.0,
        dw,
        &format!("Reset the tree: {price} gold"),
        can,
    ) {
        let gold = hero.save.gold;
        out.push(Do::Go(Screen::Ask {
            question: "Reset the tree?".into(),
            warning: format!("You get all points back. It costs {price} of your {gold} gold."),
            yes: Box::new(Do::Forget),
            back: Box::new(Screen::Tree),
        }));
    }
    p.hints(&[(p.accept(), "Learn"), (p.back(), "Close")]);
}

pub fn stone(
    p: &mut Pen,
    f: &Facts,
    set: &mut Settings,
    tab: &mut usize,
    page: &mut usize,
    pick: &mut Option<Place>,
    out: &mut Vec<Do>,
) {
    let Some(hero) = f.hero else {
        return out.push(Do::Play);
    };
    // (Wide enough for all that is said about a thing.)
    let w = store_plan(p.w, p.h).wide.max(456.0);
    let x = head(p, "Waystone", w);
    let gold = format!("{} gold", hero.save.gold);
    let gw = p.width(Face::Small, &gold);
    p.text(Face::Small, x + w - gw, 32.0, &gold, GOLD);
    for (i, t) in TABS.iter().enumerate() {
        let bx = x + 92.0 * i as f32;
        if p.tab(bx, 44.0, 88.0, t, *tab == i) {
            (*tab, *page, *pick) = (i, 0, None);
        }
    }
    if p.ui.pages != 0 {
        (*tab, *page, *pick) = (turned(*tab, p.ui.pages, TABS.len()), 0, None);
        p.ui.fresh = true;
    }
    // (Whoever opens a page begins on its tab, or among the things if there are any.)
    if p.ui.fresh {
        p.ui.focus = *tab;
    }
    match *tab {
        0 => travel(p, f, x, out),
        1 => stash(p, f, set, hero, x, page, out),
        2 => smith(p, f, set, hero, x, pick, out),
        3 => nights(p, f, hero, x, out),
        _ => {
            let mut look = hero.save.sheet.look[0];
            if looks(p, f, set, (x + 36.0, 76.0), &mut look) {
                out.push(Do::Look(look));
            }
            pages(p, "Choose");
        }
    }
    p.ui.fresh = false;
    if p.ui.back {
        out.push(Do::Play);
    }
}

/// What the buttons do at a stone.
fn pages(p: &mut Pen, accept: &str) {
    let [l, r] = turn_names(p.ui.pad);
    p.hints(&[
        (p.accept(), accept),
        (l, ""),
        (r, "Page"),
        (p.back(), "Close"),
    ]);
}

fn travel(p: &mut Pen, f: &Facts, x: f32, out: &mut Vec<Do>) {
    let mut y = 74.0;
    for (area, way, name) in &f.stones {
        let nth = p.ui.names.len();
        if p.button(x, y, 260.0, name) {
            out.push(Do::Travel(*area, *way));
        }
        // (Whoever looks at a place is likely to go there.)
        if p.ui.focus == nth {
            out.push(Do::Ahead(*area, *way));
        }
        y += 19.0;
    }
    let mut y = 74.0;
    for (id, name) in &f.names {
        if p.button(x + 276.0, y, 180.0, &format!("To {name}")) {
            out.push(Do::Follow(*id));
        }
        y += 19.0;
    }
    if f.names.is_empty() {
        let s = "You can travel to any waystone you have found.";
        p.lines(x + 276.0, y + 10.0, 180.0, s, DIM);
    }
    pages(p, "Go there");
}

/// Something to write on the map.
struct Mark {
    at: V2,
    kind: Sign,
    name: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Stone,
    Dark,
    Chest,
    Shrine,
    Task,
    Exit,
    Friend,
    Goal,
    /// The present step is to be looked for within so many metres.
    Search(f32),
    Me,
}

const RED: u32 = 0xb8322c;
const DARK: u32 = 0x352726;

/// Each kind of sign has a shape of its own, not only a colour.
fn sign(hud: &Hud, o: &mut Vec<Op>, x: f32, y: f32, kind: Sign) {
    let mut rows = |rows: &[(f32, f32)], top: f32, c: u32| {
        for (i, (from, wide)) in rows.iter().enumerate() {
            hud.fill(o, x + from, y + top + i as f32, *wide, 1.0, col(c, 1.0));
        }
    };
    // A diamond, larger in dark below it.
    let diamond = |r: i32| -> Vec<(f32, f32)> {
        let row = |i: i32| (-(r - i.abs()) as f32, 2.0 * (r - i.abs()) as f32 + 1.0);
        (-r..=r).map(row).collect()
    };
    match kind {
        // (See `ring`: how large it is depends on the map.)
        Sign::Search(_) => {}
        Sign::Goal => {
            rows(&diamond(6), -6.0, DARK);
            rows(&diamond(5), -5.0, RED);
            rows(&diamond(2), -2.0, BONE);
        }
        Sign::Task => {
            rows(&diamond(4), -4.0, DARK);
            rows(&diamond(3), -3.0, GOLD);
        }
        // A flame on a stone.
        Sign::Stone | Sign::Dark => {
            let c = if kind == Sign::Stone {
                0x2f8f63
            } else {
                0x7a7266
            };
            rows(
                &[
                    (-1.0, 3.0),
                    (-2.0, 5.0),
                    (-2.0, 5.0),
                    (-3.0, 7.0),
                    (-3.0, 7.0),
                ],
                -5.0,
                DARK,
            );
            rows(&[(0.0, 1.0), (-1.0, 3.0), (-1.0, 3.0)], -4.0, c);
            rows(&[(-3.0, 7.0), (-3.0, 7.0)], 0.0, DARK);
        }
        Sign::Chest => {
            rows(&[(-3.0, 7.0); 5], -2.0, DARK);
            rows(&[(-2.0, 5.0)], -1.0, 0xa6683c);
            rows(&[(-2.0, 5.0)], 1.0, 0xa6683c);
        }
        Sign::Shrine => {
            rows(
                &[
                    (0.0, 1.0),
                    (-1.0, 3.0),
                    (-2.0, 5.0),
                    (-1.0, 3.0),
                    (-1.0, 3.0),
                    (-2.0, 5.0),
                ],
                -3.0,
                DARK,
            );
        }
        // An arch.
        Sign::Exit => {
            rows(
                &[
                    (-1.0, 3.0),
                    (-3.0, 7.0),
                    (-3.0, 7.0),
                    (-3.0, 7.0),
                    (-3.0, 7.0),
                    (-3.0, 7.0),
                ],
                -4.0,
                DARK,
            );
            rows(
                &[(-1.0, 3.0), (-1.0, 3.0), (-1.0, 3.0), (-1.0, 3.0)],
                -2.0,
                BONE,
            );
        }
        Sign::Friend => {
            rows(&diamond(3), -3.0, DARK);
            rows(&diamond(2), -2.0, 0x8fc4e8);
        }
        Sign::Me => {
            rows(&diamond(4), -4.0, DARK);
            rows(&diamond(3), -3.0, BONE);
            rows(&diamond(1), -1.0, RED);
        }
    }
}

/// Round the part in which something is to be looked for: dots, as far as there is paper.
fn ring(
    hud: &Hud,
    o: &mut Vec<Op>,
    at: (f32, f32),
    r: f32,
    (l, t, right, b): (f32, f32, f32, f32),
) {
    for i in 0..20 {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 20.0).sin_cos();
        let (x, y) = ((at.0 + c * r).round(), (at.1 + s * r).round());
        if x > l + 1.0 && y > t + 1.0 && x < right - 3.0 && y < b - 3.0 {
            hud.fill(o, x - 1.0, y - 1.0, 3.0, 3.0, col(DARK, 1.0));
            hud.fill(o, x, y, 2.0, 2.0, col(RED, 1.0));
        }
    }
}

/// What is to be written on it: whatever has been seen, the friends, and where it goes on.
fn marks(c: &Content, m: &Mirror, seen: &Seen, built: &[String], next: Option<&Next>) -> Vec<Mark> {
    let Some(a) = c.area(m.area.area) else {
        return Vec::new();
    };
    let known = |p: V2| atlas::has_seen(seen, a, p);
    let mut all = Vec::new();
    let mut put = |at, kind, name: String| all.push(Mark { at, kind, name });
    for (i, d) in a.def.finds.iter().enumerate() {
        if known(d.at) && !m.found.contains(&(i as u8)) {
            match d.kind {
                FindKind::Chest => put(d.at, Sign::Chest, String::new()),
                FindKind::Shrine => put(d.at, Sign::Shrine, String::new()),
                _ => {}
            }
        }
    }
    for (i, w) in a.def.waypoints.iter().enumerate() {
        if known(w.at) {
            let burns = m.area.ways >> i & 1 == 1;
            let kind = if burns { Sign::Stone } else { Sign::Dark };
            put(w.at, kind, stone_name(&w.key));
        }
    }
    for (i, e) in a.def.events.iter().enumerate() {
        // (What is to be looked for is not given away.)
        if signpost::is_search(c, e) {
            continue;
        }
        let done = m.events.get(i).is_some_and(|e| e.0 == EventState::Done);
        // (What somebody carries is no longer where it was.)
        let held = m.errands.get(&(i as u8)).is_some_and(|x| x.by.is_some());
        let gone = done || held && e.carry.is_some();
        for q in e.points.iter().filter(|q| known(**q) && !gone) {
            put(*q, Sign::Task, c.words(&e.name).to_owned());
        }
    }
    for e in &a.def.exits {
        let at = v2(e.at[0], e.at[1]);
        if known(at) && built.contains(&e.to) {
            let to = c.area_by_key(&e.to).map_or("", |b| b.def.name.as_str());
            put(at, Sign::Exit, format!("To {to}"));
        }
    }
    // (Told in words above the map, so it may be shown before one has been there.)
    if let Some(at) = next.and_then(|n| n.at) {
        let search = next.and_then(|n| n.place?.search);
        put(at, search.map_or(Sign::Goal, Sign::Search), String::new());
    }
    for f in m.friends.values().filter(|f| f.state.is_some()) {
        put(f.pos, Sign::Friend, f.info.sheet.name.to_string());
    }
    all
}

fn stone_name(key: &str) -> String {
    let s = key.replace('_', " ");
    let mut c = s.chars();
    let first = c.next().map(|f| f.to_ascii_uppercase());
    first.into_iter().chain(c).collect()
}

const MAP: (f32, f32) = (470.0, 226.0);

/// Where the places of the vale lie on its map, as parts of the paper, and which way leads to them.
const VALE: [(&str, f32, f32, &str); 18] = [
    ("lych_lane", 0.07, 0.86, ""),
    ("gatehouse", 0.19, 0.72, "lych_lane"),
    ("almonry", 0.36, 0.87, "gatehouse"),
    ("graveyard", 0.55, 0.87, "almonry"),
    ("cloister", 0.53, 0.66, "graveyard"),
    ("scriptorium", 0.69, 0.71, "cloister"),
    ("undercroft", 0.88, 0.66, "scriptorium"),
    ("high_table", 0.77, 0.43, "undercroft"),
    ("drove_road", 0.57, 0.39, "high_table"),
    ("rowan_inn", 0.37, 0.50, "drove_road"),
    ("orchards", 0.20, 0.47, "rowan_inn"),
    ("root_cellar", 0.07, 0.545, "orchards"),
    ("mill_brook", 0.08, 0.30, "orchards"),
    ("rowanfall", 0.21, 0.17, "mill_brook"),
    ("rookery", 0.39, 0.14, "rowanfall"),
    ("hollow_elm", 0.38, 0.33, "rookery"),
    ("tithe_barn", 0.58, 0.14, "rookery"),
    ("threshing_hill", 0.78, 0.17, "tithe_barn"),
];

/// What stands there, small: `#` ink, `+` wood, `o` light, `r` red, `g` green, `w` water.
fn drawing(key: &str) -> &'static [&'static str] {
    match key {
        // A coach without horses.
        "lych_lane" => &[
            "   #########   ",
            "  #+++++++++#  ",
            "  #+oo+++oo+#  ",
            "  #+oo+++oo+###",
            "  #+++++++++#  ",
            "   #########   ",
            "  #o#     #o#  ",
            "   #       #   ",
        ],
        "gatehouse" => &[
            " # # #   # # # ",
            " #####   ##### ",
            " #+++#####+++# ",
            " #+o+#+++#+o+# ",
            " #+++#+###+++# ",
            " #+++##ooo#++# ",
            " #+++##ooo#++# ",
            " #####ooooo### ",
        ],
        // The bakehouse, with smoke.
        "almonry" => &[
            "         oo    ",
            "        o      ",
            "    #   ##     ",
            "   #+#####     ",
            "  #+++++++#    ",
            " ###########   ",
            "  #oo#+++#     ",
            "  #oo#+++#     ",
        ],
        "graveyard" => &[
            "      #        ",
            "  ## ###   ##  ",
            " #oo# #   #oo# ",
            " #oo# #   #oo# ",
            " #oo#   ##oo## ",
            " #oo#  #oo#o#  ",
            " #oo#  #oo#    ",
            "gggggggggggggg ",
        ],
        // Arches round a court.
        "cloister" => &[
            "###############",
            "#+++++++++++++#",
            "###############",
            "#oo#oo#oo#oo#o#",
            "#oo#oo#oo#oo#o#",
            "#oo#oo#oo#oo#o#",
            "ggggggggggggggg",
        ],
        // An open book.
        "scriptorium" => &[
            "  ####   ####  ",
            " #oooo# #oooo# ",
            "#o##oo###oo##o#",
            "#oooooo#oooooo#",
            "#o###oo#oo###o#",
            "#oooooo#oooooo#",
            " ####oo#oo#### ",
            "     #####     ",
        ],
        // Steps down into the dark.
        "undercroft" => &[
            "    #######    ",
            "  ##+++++++##  ",
            " #++#######++# ",
            " #+#ooooooo#+# ",
            " #+####ooo##+# ",
            " #+#######o#+# ",
            " #+#########+# ",
        ],
        "high_table" => &[
            "       #       ",
            "      ###      ",
            "     #+++#     ",
            "    #######    ",
            "    #o#o#o#    ",
            "    #oo#oo#    ",
            "    #######    ",
            "    #+++++#    ",
            "    #++#++#    ",
            "    #++#++#    ",
        ],
        // A signpost, and a road.
        "drove_road" => &[
            "      #        ",
            "  #######      ",
            " #+++++++#     ",
            "  #########    ",
            "      #+++##   ",
            "      ####     ",
            "      #        ",
            "gg ooo#ooo ggg ",
        ],
        "rowan_inn" => &[
            "      rr       ",
            "     rrrr   #  ",
            "   #####r  ##  ",
            "  #+++++#####  ",
            " #+++++++++++# ",
            "  #o#+###+o##  ",
            "  #o#+#o#+o#   ",
            "  ####o####    ",
        ],
        "orchards" => &[
            "  ggg    ggg   ",
            " grggg  gggrg  ",
            " gggrg  grggg  ",
            "  ggg    ggg   ",
            "   #      #    ",
            "   #  r   #  r ",
            "ggggggggggggggg",
        ],
        "root_cellar" => &[
            "    ggggggg    ",
            "  gggggggggg   ",
            " ggg#####gggg  ",
            "ggg#+#+#+#gggg ",
            "ggg#+#+#+#gggg ",
            "ggg#+#+#+#ggggg",
        ],
        "mill_brook" => &[
            "     ##        ",
            "   ##++##      ",
            "  #++++++#  #  ",
            "   #+oo+# ###+ ",
            "   #+oo+##+#+# ",
            "   #++++###### ",
            "   #++++##+#+# ",
            " wwwwwwwww###w ",
            "  ww wwww www  ",
        ],
        // Sheaves on the field.
        "rowanfall" => &[
            "  o o    o o   ",
            "  ooo    ooo   ",
            "   #      #    ",
            "  ooo #  ooo   ",
            " ooooo##ooooo  ",
            " o o o  o o o  ",
            "+ + + + + + + +",
        ],
        // A bare tree full of nests.
        "rookery" => &[
            " ##  #   ## #  ",
            "  #o##  #o##   ",
            "   ##  # #  ## ",
            " ## ## ## ##o# ",
            " #o# ###### ## ",
            "  ##  ###      ",
            "      ##       ",
            "      ##       ",
            "  gggg##ggggg  ",
        ],
        "hollow_elm" => &[
            "    ggggggg    ",
            "  gggggggggg   ",
            " ggggggggggggg ",
            "  gggg##ggggg  ",
            "     #++#      ",
            "     #oo#      ",
            "     #oo#      ",
            "    ##oo##     ",
            "  ggggggggggg  ",
        ],
        "tithe_barn" => &[
            "     ######    ",
            "   ##++++++##  ",
            "  #++++++++++# ",
            " ##############",
            "  #+#+####+#+# ",
            "  #+#+#oo#+#+# ",
            "  #+#+#oo#+#+# ",
            "  ####oooo#### ",
        ],
        // A bowl between two posts, on a hill.
        "threshing_hill" => &[
            "    #######    ",
            "    # +#+ #    ",
            "    # ### #    ",
            "    # +++ #    ",
            "    #     #    ",
            "   ggggggggg   ",
            " ggg o o o ggg ",
            "gg o o o o o gg",
        ],
        _ => &["  ##  ", " #++# ", " #### "],
    }
}

/// What one knows of a place of the vale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Known {
    pub been: bool,
    /// Every step of the story that has to be done there.
    pub done: bool,
    /// Side stories: done, and all of them.
    pub side: (usize, usize),
}

pub fn known(c: &Content, hero: &Hero, m: &Mirror, seen: &Seen, key: &str) -> Known {
    let Some(a) = c.area_by_key(key) else {
        return Known {
            been: false,
            done: false,
            side: (0, 0),
        };
    };
    // (Of the night one is in: each has a story of its own.)
    let story = knell_sim::of_tier(&hero.save.story, m.tier);
    let has = |e: &knell_sim::EventDef| story.contains_key(&format!("{key}/{}", e.key));
    let steps = || a.def.events.iter().filter(|e| e.story && !e.side);
    let side = || a.def.events.iter().filter(|e| e.story && e.side);
    // (Where the story has no step the way on tells: somebody has been where it leads.)
    let on = VALE.iter().filter(|v| v.3 == key);
    let beyond = on.into_iter().any(|v| seen.contains_key(v.0));
    Known {
        been: seen.contains_key(key),
        // (Where nobody fights nothing is ever done.)
        done: !a.def.groups.is_empty()
            && seen.contains_key(key)
            && steps().all(has)
            && (steps().count() > 0 || beyond),
        side: (side().filter(|e| has(e)).count(), side().count()),
    }
}

/// How it is there, in words.
fn told(k: &Known) -> String {
    let mut all = Vec::new();
    if !k.been {
        return "nobody of you has been there".into();
    }
    if k.done {
        all.push("story done".to_owned());
    }
    if k.side.1 > 0 {
        all.push(format!("side stories {} of {}", k.side.0, k.side.1));
    }
    if all.is_empty() {
        "something is still to be done".into()
    } else {
        all.join(", ")
    }
}

/// From where, and how much, of the paper is unfolded in an act: the first below, the second above, with what lies between them on both.
fn window(act: u8) -> (f32, f32) {
    match act {
        1 => (0.33, 0.6),
        _ => (0.06, 0.6),
    }
}

/// The places of an act, and the ways between them.
fn vale(p: &mut Pen, f: &Facts, (m, hero, seen): (&Mirror, &Hero, &Seen), out: &mut Vec<Do>) {
    const HIGH: f32 = 240.0;
    const BLANK: u32 = 0xdccca6;
    const PAPER: u32 = 0xc2ab7c;
    const FAINT: u32 = 0x8d7a58;
    let (x, wide) = window::frame(p, Tab::Map, out);
    let (x, wide) = (
        x + ((wide - wide.min(600.0)) / 2.0).round(),
        wide.min(600.0),
    );
    let title = p.width(Face::Head, "The Vale");
    p.text(Face::Head, x + wide - title, 30.0, "The Vale", BONE);
    let y = 44.0;
    // The part of the paper that belongs to the act one plays in.
    let act = f.content.area(m.area.area).map_or(1, |a| a.def.act);
    let (from, part) = window(act);
    let down = |v: f32| y + 6.0 + (v - from) / part * (HIGH - 24.0);
    let places: Vec<_> = VALE
        .iter()
        .filter(|v| f.built.iter().any(|b| b == v.0))
        .filter(|v| (from + 0.03..from + part).contains(&v.2))
        .collect();
    let what = |key: &str| known(f.content, hero, m, seen, key);
    // (What is known, and one step further, has the whole width: the rest of the paper is still folded.)
    let step = |v: &&&(&str, f32, f32, &str)| what(v.0).been || !v.3.is_empty() && what(v.3).been;
    let far = places.iter().filter(step).map(|v| v.1).fold(0.0, f32::max);
    let whole = (far + 0.12).clamp(0.5, 1.0);
    let across = |u: f32| x + u / whole * wide;
    let at = |v: &(&str, f32, f32, &str)| (across(v.1).round(), down(v.2).round());
    let been: Vec<(f32, f32)> = places
        .iter()
        .filter(|v| what(v.0).been)
        .map(|v| at(v))
        .collect();
    // Land that nobody has seen is blank paper; the edge between them is torn, always the same way.
    p.fill(x, y, wide, HIGH, BLANK, 1.0);
    let rough = |a: f32, b: f32| 7.0 * (a * 0.13).sin() + 5.0 * (b * 0.21 + a * 0.05).sin();
    let drawn = |q: (f32, f32)| {
        let far = |b: &(f32, f32)| ((q.0 - b.0) * 0.82).hypot(q.1 - b.1);
        let near = been.iter().map(far).fold(f32::MAX, f32::min);
        near + rough(q.0, q.1) < 78.0
    };
    const ROW: f32 = 2.0;
    const STEP: f32 = 4.0;
    for i in 0..(HIGH / ROW) as i32 {
        let qy = y + i as f32 * ROW;
        let mut from = None;
        for k in 0..=(wide / STEP) as i32 {
            let qx = x + k as f32 * STEP;
            let on = qx < x + wide && drawn((qx, qy));
            match (from, on) {
                (None, true) => from = Some(qx),
                (Some(a), false) => {
                    let to = qx.min(x + wide);
                    p.fill(a, qy, to - a, ROW, PAPER, 1.0);
                    p.fill(a, qy, 1.0, ROW, FAINT, 1.0);
                    p.fill(to - 1.0, qy, 1.0, ROW, FAINT, 1.0);
                    from = None;
                }
                _ => {}
            }
        }
    }
    // Land between them, always the same: woods, hills and the river that comes from the mill.
    let mut rng = knell_sim::geom::Rng::new(11);
    let free = |q: (f32, f32)| {
        let clear = |v: &(&str, f32, f32, &str)| {
            let to = at(v);
            let (dx, dy) = (q.0 - to.0, q.1 - to.1);
            dx.abs() > 44.0 || !(-24.0..22.0).contains(&dy)
        };
        VALE.iter().all(clear)
    };
    for i in 0..120 {
        let u = i as f32 / 120.0;
        let q = (
            across(0.288 + 0.008 * (u * 11.0).sin()).round(),
            (y + (HIGH - 2.0) * u).round(),
        );
        if drawn(q) {
            p.fill(q.0, q.1, 5.0, 2.0, 0x7d9a9c, 1.0);
        }
    }
    const HILL: [(f32, f32); 8] = [
        (0.0, 3.0),
        (1.0, 2.0),
        (2.0, 1.0),
        (4.0, 0.0),
        (6.0, 0.0),
        (8.0, 1.0),
        (9.0, 2.0),
        (10.0, 3.0),
    ];
    for i in 0..360 {
        let q = (
            (x + rng.range(6.0, wide - 14.0)).round(),
            (y + rng.range(6.0, HIGH - 8.0)).round(),
        );
        let river = (q.0 - across(0.293)).abs() < 12.0;
        if river || !free(q) || !drawn(q) || !drawn((q.0 + 10.0, q.1)) {
            continue;
        }
        if i % 7 == 0 {
            for (dx, dy) in HILL {
                p.fill(q.0 + dx, q.1 + dy, 2.0, 1.0, FAINT, 1.0);
            }
        } else {
            p.fill(q.0, q.1, 3.0, 1.0, 0x7f8a55, 1.0);
            p.fill(q.0 - 1.0, q.1 + 1.0, 5.0, 2.0, 0x6d7a49, 1.0);
            p.fill(q.0 + 1.0, q.1 + 3.0, 1.0, 2.0, DARK, 1.0);
        }
    }
    // The ways: dashes, only to where one has been, and one step further.
    for v in &places {
        let Some(from) = places
            .iter()
            .find(|w| w.0 == v.3)
            .filter(|w| what(w.0).been)
        else {
            continue;
        };
        let (a, b) = (at(from), at(v));
        let n = ((a.0 - b.0).hypot(a.1 - b.1) / 7.0) as i32;
        for i in 2..(n - 1).max(2) {
            let u = i as f32 / n as f32;
            let bend = (u * std::f32::consts::PI).sin() * 6.0;
            let (dx, dy) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u + bend);
            let c = if what(v.0).been { DARK } else { FAINT };
            p.fill(dx.round(), dy.round(), 3.0, 1.0, c, 1.0);
        }
    }
    let here = f
        .content
        .area(m.area.area)
        .map_or("", |a| a.def.key.as_str());
    let of = |key: &str| {
        let a = f.content.area_by_key(key);
        a.map_or("", |a| a.def.name.as_str())
    };
    // (The place one is at comes first: it is the one that is told of when the paper is unfolded.)
    let mut known: Vec<_> = places
        .iter()
        .filter(|v| what(v.0).been || places.iter().any(|w| w.0 == v.3 && what(w.0).been))
        .collect();
    known.sort_by_key(|v| v.0 != here);
    let mut line = String::new();
    for v in known {
        let (px, py) = at(v);
        let k = what(v.0);
        let art = drawing(v.0);
        let h = p.spot(px - 30.0, py - 14.0, 60.0, 34.0);
        if h.on {
            let name = if k.been { of(v.0) } else { "Unknown" };
            line = format!("{name}: {}", told(&k));
        }
        if h.hit && v.0 == here {
            out.push(Do::Go(Screen::Map { all: false }));
        }
        if k.been {
            let left = px - art[0].len() as f32;
            let top = py + 6.0 - 2.0 * art.len() as f32;
            for (j, row) in art.iter().enumerate() {
                for (i, ch) in row.chars().enumerate() {
                    let c = match ch {
                        '#' => DARK,
                        '+' => 0xa6683c,
                        'o' => 0xf0e2bc,
                        'r' => RED,
                        'g' => 0x6d7a49,
                        'w' => 0x7d9a9c,
                        _ => continue,
                    };
                    let (ax, ay) = (left + 2.0 * i as f32, top + 2.0 * j as f32);
                    p.fill(ax, ay, 2.0, 2.0, c, 1.0);
                }
            }
        } else {
            sign(p.hud, &mut p.o, px, py, Sign::Dark);
        }
        if v.0 == here {
            let above = py - 2.0 * art.len() as f32;
            sign(p.hud, &mut p.o, px, above, Sign::Me);
        }
        let name = if k.been { of(v.0) } else { "?" };
        let long = p.width(Face::Small, name);
        let ground = if drawn((px, py + 12.0)) { PAPER } else { BLANK };
        p.fill(
            (px - long / 2.0 - 2.0).round(),
            py + 7.0,
            long + 4.0,
            10.0,
            ground,
            1.0,
        );
        if h.on {
            let c = if k.done { 0x2f8f63 } else { RED };
            p.fill((px - long / 2.0).round(), py + 17.0, long, 1.0, c, 1.0);
        }
        p.text(Face::Small, px - long / 2.0, py + 14.0, name, DARK);
        // Done: a tick; and a dot for each side story, full when it is done.
        let mut dx = (px - (k.side.1 as f32 * 5.0 + if k.done { 7.0 } else { 0.0 }) / 2.0).round();
        if k.done {
            for (i, d) in [2.0, 3.0, 2.0, 1.0, 0.0].into_iter().enumerate() {
                p.fill(dx + i as f32, py + 19.0 + d, 1.0, 2.0, 0x2f8f63, 1.0);
            }
            dx += 8.0;
        }
        for i in 0..if k.been { k.side.1 } else { 0 } {
            p.fill(dx, py + 20.0, 3.0, 3.0, DARK, 1.0);
            if i >= k.side.0 {
                p.fill(dx + 1.0, py + 21.0, 1.0, 1.0, ground, 1.0);
            }
            dx += 5.0;
        }
    }
    // Friends stand beside the place they are at.
    for (i, fr) in m.friends.values().enumerate() {
        let key = f.content.area(fr.info.area).map(|a| a.def.key.clone());
        if let Some(v) = places.iter().find(|v| Some(v.0) == key.as_deref()) {
            let (px, py) = at(v);
            let dx = 14.0 + 10.0 * i as f32;
            sign(p.hud, &mut p.o, px + dx, py - 4.0, Sign::Friend);
        }
    }
    if p.button(x, 292.0, 100.0, "This place") {
        out.push(Do::Go(Screen::Map { all: false }));
    }
    p.text(Face::Small, x + 112.0, 303.0, &line, PALE);
    p.hints(&[(p.accept(), "This place"), (p.back(), "Back")]);
}

/// Where one is, where one has been, and where it goes on. `Facts::pan`: how far the paper has been moved.
pub fn map(p: &mut Pen, f: &Facts, all: bool, out: &mut Vec<Do>) {
    let (Some(m), Some(hero), Some(seen)) = (f.mirror, f.hero, f.seen) else {
        return out.push(Do::Play);
    };
    if all {
        return vale(p, f, (m, hero, seen), out);
    }
    let Some(a) = f.content.area(m.area.area) else {
        return out.push(Do::Play);
    };
    let (fx, fw) = window::frame(p, Tab::Map, out);
    let x = (fx + (fw - MAP.0) / 2.0).round();
    if p.button(fx + fw - 86.0, 17.0, 86.0, "All places") {
        out.push(Do::Go(Screen::Map { all: true }));
    }
    p.text(Face::Head, x, 50.0, &a.def.name, BONE);
    if let Some(n) = &f.next {
        // (Beside the name, if there is room for it.)
        let from = p.width(Face::Head, &a.def.name) + 10.0;
        p.lines(x + from, 50.0, MAP.0 - from, &n.words, GOLD);
    }
    let y = 64.0;
    // (In the smallest window less of it.)
    let tall = MAP.1.min(p.h - 134.0);
    p.hints(&[
        (p.back(), "Close"),
        (if p.ui.pad { "Stick" } else { "WASD" }, "Move the map"),
    ]);
    let Some(s) = f.chart else {
        p.centred(
            Face::Small,
            x + MAP.0 / 2.0,
            y + 100.0,
            "The map is being drawn ...",
            DIM,
        );
        return;
    };
    // The part of the paper that is on the table. A small area lies in the middle.
    let mid = s.pixel(hero.pos + f.pan);
    let part = |mid: f32, whole: usize, room: f32| {
        let whole = whole as f32;
        if whole <= room {
            (0.0, whole, ((room - whole) / 2.0).round())
        } else {
            (
                (mid - room / 2.0).clamp(0.0, whole - room).round(),
                room,
                0.0,
            )
        }
    };
    let (sx, w, dx) = part(mid.0, s.w, MAP.0);
    let (sy, h, dy) = part(mid.1, s.h, tall);
    let to = Rect2::new(Vector2::new(x + dx, y + dy), Vector2::new(w, h));
    let from = Rect2::new(Vector2::new(sx, sy), Vector2::new(w, h));
    p.hud.chart(&mut p.o, to, from);
    let at = |q: V2| {
        let (px, py) = s.pixel(q);
        ((x + dx + px - sx).round(), (y + dy + py - sy).round())
    };
    let inside = |(px, py): (f32, f32)| {
        px > x + dx + 4.0 && py > y + dy + 6.0 && px < x + dx + w - 4.0 && py < y + dy + h - 4.0
    };
    let mut written: Vec<(f32, f32, f32)> = Vec::new();
    for k in marks(f.content, m, seen, f.built, f.next.as_ref()) {
        let (mut px, mut py) = at(k.at);
        if !inside((px, py)) {
            // (Where it goes on is shown at the edge, too.)
            if !matches!(k.kind, Sign::Goal | Sign::Search(_)) {
                continue;
            }
            px = px.clamp(x + dx + 8.0, x + dx + w - 8.0);
            py = py.clamp(y + dy + 8.0, y + dy + h - 8.0);
            sign(p.hud, &mut p.o, px, py, Sign::Goal);
            continue;
        }
        if let Sign::Search(r) = k.kind {
            let all = (x + dx, y + dy, x + dx + w, y + dy + h);
            ring(
                p.hud,
                &mut p.o,
                (px, py),
                s.pixel(v2(r, 0.0)).0 - s.pixel(V2::ZERO).0,
                all,
            );
        }
        sign(p.hud, &mut p.o, px, py, k.kind);
        if k.name.is_empty() {
            continue;
        }
        // The name beside it, or on the other side, or a line lower: never over another.
        let wide = p.width(Face::Small, &k.name);
        let right = x + dx + w - 4.0;
        let tries = [
            (px + 7.0, py + 4.0),
            (px - 7.0 - wide, py + 4.0),
            (px + 7.0, py + 14.0),
            (px - wide / 2.0, py - 7.0),
        ];
        let free = |t: &&(f32, f32)| {
            let over = |o: &(f32, f32, f32)| {
                (o.1 - t.1).abs() < 10.0 && o.0 < t.0 + wide + 3.0 && t.0 < o.0 + o.2 + 3.0
            };
            t.0 > x + dx && t.0 + wide < right && !written.iter().any(over)
        };
        if let Some(t) = tries.iter().find(free) {
            p.text(Face::Small, t.0, t.1, &k.name, BONE);
            written.push((t.0, t.1, wide));
        }
    }
    let me = at(hero.pos);
    if inside(me) {
        sign(p.hud, &mut p.o, me.0, me.1, Sign::Me);
    }
    // What the signs mean.
    let mut lx = x;
    for (k, s) in [
        (Sign::Me, "You"),
        (Sign::Goal, "Next step"),
        (Sign::Task, "To do"),
        (Sign::Stone, "Waystone"),
        (Sign::Exit, "Way out"),
        (Sign::Chest, "Chest"),
        (Sign::Shrine, "Shrine"),
    ] {
        sign(p.hud, &mut p.o, lx + 6.0, y + tall + 12.0, k);
        p.text(Face::Small, lx + 15.0, y + tall + 16.0, s, DIM);
        lx += 25.0 + p.width(Face::Small, s);
    }
}

/// The small one in the corner.
pub fn corner_map(
    hud: &Hud,
    o: &mut Vec<Op>,
    s: &Sheet,
    (c, m, seen): (&Content, &Mirror, &Seen),
    (built, next): (&[String], Option<&Next>),
    (me, right): (V2, f32),
) {
    const SIZE: (f32, f32) = (104.0, 78.0);
    let (x, y) = (right - SIZE.0 - 8.0, 8.0);
    hud.fill(
        o,
        x - 2.0,
        y - 2.0,
        SIZE.0 + 4.0,
        SIZE.1 + 4.0,
        col(DARK, 1.0),
    );
    hud.fill(o, x, y, SIZE.0, SIZE.1, col(0x5d5240, 1.0));
    let mid = s.pixel(me);
    let (sx, sy) = (
        (mid.0 - SIZE.0 / 2.0).round(),
        (mid.1 - SIZE.1 / 2.0).round(),
    );
    // (What is beyond the paper stays blank.)
    let (l, t) = (sx.max(0.0), sy.max(0.0));
    let (r, b) = ((sx + SIZE.0).min(s.w as f32), (sy + SIZE.1).min(s.h as f32));
    if r > l && b > t {
        let size = Vector2::new(r - l, b - t);
        let to = Rect2::new(Vector2::new(x + l - sx, y + t - sy), size);
        hud.chart(o, to, Rect2::new(Vector2::new(l, t), size));
    }
    for k in marks(c, m, seen, built, next) {
        let q = s.pixel(k.at);
        let (px, py) = ((x + q.0 - sx).round(), (y + q.1 - sy).round());
        let within =
            |m: f32| px > x + m && py > y + m && px < x + SIZE.0 - m && py < y + SIZE.1 - m;
        if let Sign::Search(r) = k.kind {
            let r = s.pixel(v2(r, 0.0)).0 - s.pixel(V2::ZERO).0;
            ring(hud, o, (px, py), r, (x, y, x + SIZE.0, y + SIZE.1));
        }
        if within(6.0) {
            sign(hud, o, px, py, k.kind);
        } else if matches!(k.kind, Sign::Goal | Sign::Search(_)) {
            let (px, py) = (
                px.clamp(x + 7.0, x + SIZE.0 - 7.0),
                py.clamp(y + 7.0, y + SIZE.1 - 7.0),
            );
            sign(hud, o, px, py, Sign::Goal);
        }
    }
    sign(hud, o, x + SIZE.0 / 2.0, y + SIZE.1 / 2.0, Sign::Me);
}

/// The story asks. (With friends the world goes on meanwhile, and the first answer counts.)
pub fn choice(p: &mut Pen, f: &Facts, event: usize, out: &mut Vec<Do>) {
    let area = f.mirror.and_then(|m| f.content.area(m.area.area));
    let Some(e) = area.and_then(|a| a.def.events.get(event)) else {
        return out.push(Do::Play);
    };
    if !f.mirror.is_some_and(|m| m.ready(f.content, event)) {
        return out.push(Do::Play);
    }
    const WIDE: f32 = 300.0;
    let x = head(p, f.content.words(&e.name), WIDE);
    p.lines(x, 58.0, WIDE, f.content.words(&e.text), PALE);
    for i in 0..e.choose {
        let words = e.options.get(usize::from(i));
        let words = words.map_or("...", |k| f.content.words(k));
        if p.button(x, 78.0 + 24.0 * f32::from(i), WIDE, words) {
            out.push(Do::Answer(event as u8, i));
        }
    }
    let y = 90.0 + 24.0 * f32::from(e.choose);
    if p.button(x, y, WIDE, "Not yet") || p.ui.back {
        out.push(Do::Play);
    }
    p.lines(x, y + 34.0, WIDE, "This can't be undone.", DIM);
    p.hints(&[(p.accept(), "Choose"), (p.back(), "Not yet")]);
}

/// What was said and read: the newest first, as many as fit on a page.
pub fn diary(p: &mut Pen, f: &Facts, page: &mut usize, out: &mut Vec<Do>) {
    const WIDE: f32 = 400.0;
    const TALL: f32 = 204.0;
    let (fx, fw) = window::frame(p, Tab::Diary, out);
    let x = (fx + (fw - WIDE) / 2.0).round();
    if let Some(n) = &f.next {
        let s = format!("Next: {}", n.words);
        p.lines(x, 54.0, WIDE, &s, GOLD);
    }
    let row = |p: &Pen, (who, text): &(String, String)| {
        let lines = p.hud.wrap(Face::Small, text, WIDE).len() as f32;
        lines * 11.0 + if who.is_empty() { 0.0 } else { 12.0 } + 7.0
    };
    // The pages: each begins where the one before was full.
    let mut starts = vec![0];
    let mut used = 0.0;
    for (i, e) in f.diary.iter().rev().enumerate() {
        let tall = row(p, e);
        if used + tall > TALL && used > 0.0 {
            starts.push(i);
            used = 0.0;
        }
        used += tall;
    }
    *page = (*page).min(starts.len() - 1);
    let end = starts.get(*page + 1).copied().unwrap_or(f.diary.len());
    let mut y = 74.0;
    for (who, text) in f.diary.iter().rev().take(end).skip(starts[*page]) {
        if !who.is_empty() {
            p.text(Face::Small, x, y, who, GOLD);
            y += 12.0;
        }
        y += p.lines(x, y, WIDE, text, PALE) + 7.0;
    }
    if f.diary.is_empty() {
        p.lines(
            x,
            y,
            WIDE,
            "What people tell you, and what you read, is kept here.",
            DIM,
        );
    }
    if starts.len() > 1 {
        let y = 70.0 + TALL + 6.0;
        if p.button_if(x, y, 90.0, "Newer", *page > 0) {
            *page -= 1;
        }
        let s = format!("Page {} of {}", *page + 1, starts.len());
        p.centred(Face::Small, x + WIDE / 2.0, y + 11.0, &s, DIM);
        if p.button_if(x + WIDE - 90.0, y, 90.0, "Older", *page + 1 < starts.len()) {
            *page += 1;
        }
    }
    p.hints(&[(p.back(), "Close")]);
}

/// Things in so many rows and columns. Gives the one with the focus and whether it was chosen.
fn grid(
    p: &mut Pen,
    f: &Facts,
    (x, y): (f32, f32),
    items: &[Item],
    (cols, rows): (usize, usize),
    size: Size,
) -> Option<(usize, bool)> {
    let mut on = None;
    for i in 0..rows * cols {
        let cx = x + size.cell * (i % cols) as f32;
        let cy = y + size.cell * (i / cols) as f32;
        let Some(item) = items.get(i) else {
            place(p, cx, cy, size, None, false);
            continue;
        };
        let h = p.spot(cx, cy, size.cell - 2.0, size.cell - 2.0);
        let icon = item_icon(p.hud, f.content, item);
        let icon = (icon.as_str(), rarity_color(item.rarity));
        place(p, cx, cy, size, Some(icon), h.on);
        if h.on {
            on = Some((i, h.hit));
        }
    }
    on
}

fn stash(
    p: &mut Pen,
    f: &Facts,
    set: &mut Settings,
    hero: &Hero,
    x: f32,
    sold: &mut usize,
    out: &mut Vec<Do>,
) {
    let plan = store_plan(p.w, p.h);
    let y = 80.0;
    let s = &hero.save;
    let lies = crate::logic::trade::placed(&s.pack, hero.laid());
    let board = |which, name, x, away| Board {
        which,
        name,
        x,
        y,
        size: plan.size,
        cols: plan.cols,
        rows: plan.rows,
        away,
        hides: false,
    };
    let rx = x + plan.apart;
    let grid_wide = plan.size.cell * plan.cols as f32 - 2.0;
    let gy = y + head_high(grid_wide);
    p.text(
        Face::Small,
        x,
        75.0,
        &format!("You carry {}", s.pack.len()),
        DIM,
    );
    let mine = board(Which::Bag, "bag", x, &lies).draw(p, f, hero, set);
    let mine = mine.on.map(|i| (Place::Pack(i), mine.hit));
    let below = gy + plan.rows as f32 * plan.size.cell + 4.0;

    // Beside it the stash, or what was sold last.
    let mut looked = mine;
    let mut worth = None;
    if *sold == 0 {
        let head = format!("In the stash {}", s.stash.len());
        p.text(Face::Small, rx, 75.0, &head, DIM);
        let kept = board(Which::Stash, "stash", rx, &[]).draw(p, f, hero, set);
        looked = looked.or(kept.on.map(|i| (Place::Stash(i), kept.hit)));
    } else {
        p.text(Face::Small, rx, 75.0, "Sold last, newest first", DIM);
        let items: Vec<Item> = s.sold.iter().rev().map(|s| s.item.clone()).collect();
        if items.is_empty() {
            p.lines(rx, gy + 12.0, grid_wide, "Nothing has been sold.", DIM);
        }
        let rows = items.len().div_ceil(plan.cols);
        if let Some((n, hit)) = grid(p, f, (rx, gy), &items, (plan.cols, rows), plan.size) {
            let i = s.sold.len() - 1 - n;
            worth = Some((items[n].clone(), s.sold[i].gold));
            if hit {
                out.push(Do::BuyBack(i));
            }
        }
    }
    // (In the smallest window without a word before them: the question that follows says what they do.)
    let small = plan.wide < 500.0;
    let (sell, step, wide) = if small {
        ("", 49.0, 54.0)
    } else {
        ("Sell all", 68.0, 82.0)
    };
    let word = match (*sold == 0, small) {
        (true, false) => "Buy back ...",
        (true, true) => "Buy back",
        (false, false) => "Back to the stash",
        (false, true) => "Stash",
    };
    // (At the right end, so that there is room for every quality that can be sold.)
    let bx = rx + grid_wide - wide;
    if p.button(bx, below, wide, word) {
        *sold = 1 - (*sold).min(1);
    }
    p.text(Face::Small, x, below + 11.0, sell, DIM);
    let from = if small {
        0.0
    } else {
        p.width(Face::Small, sell) + 6.0
    };
    // (Beside each other as far as there is room before the next button.)
    let row = (((bx - x - from) / step).floor() as usize).max(1);
    let all = super::menus::heaps(p, f, hero, (x + from, below), (row, step), set, true);
    out.extend(all);

    let [dx, dy, dw, high] = plan.cards;
    let dx = x + dx;
    let told = |p: &mut Pen, item: &Item, says: &str, line: String, c| {
        let old = cards::worn_instead(f.content, hero, item);
        let l = Look {
            item,
            beside: Beside::Worn(old.as_ref()),
            says,
            foot: Some((line, c)),
        };
        cards::draw(p, f.content, &l, [dx, dy, dw, high], true);
    };
    let mut act = "Move";
    if let Some((item, gold)) = worth {
        act = "Buy back";
        let c = if gold <= s.gold { GOLD } else { HOT };
        told(p, &item, "Sold", format!("Back for {gold} gold"), c);
    } else if let Some((at, hit)) = looked
        && let Some(item) = s.item(at)
    {
        let away = matches!(at, Place::Pack(i) if lies.get(i) == Some(&true));
        if hit && !away {
            out.push(Do::Stow(at));
        }
        if p.ui.other && !away {
            out.push(Do::Sell(at));
        }
        let line = format!("Sells for {} gold", s.worth(f.content, item));
        let says = match at {
            Place::Pack(_) => "In the bag",
            _ => "In the stash",
        };
        told(p, item, says, line, GOLD);
    } else {
        p.plate(dx, dy, dw, high, EDGE);
        let s = "Select an item to see its details.";
        p.lines(dx + 7.0, 86.0, dw - 14.0, s, DIM);
    }
    let [l, r] = turn_names(p.ui.pad);
    let mut all = vec![(p.accept(), act), ("X", "Sell"), (l, ""), (r, "Page")];
    all.extend(super::shelves::hints(p.ui.pad));
    all.push((p.back(), "Close"));
    p.hints(&all);
}

fn smith(
    p: &mut Pen,
    f: &Facts,
    set: &mut Settings,
    hero: &Hero,
    x: f32,
    pick: &mut Option<Place>,
    out: &mut Vec<Do>,
) {
    let y = 84.0;
    let s = &hero.save;
    let size = Size {
        wide: 0.0,
        cell: 27.0,
        zoom: 1.0,
    };
    p.text(Face::Small, x, 78.0, "Worn", DIM);
    let on = grid(p, f, (x, y), &s.worn, (6, 1), size);
    let mut on = on.map(|(i, hit)| (Place::Worn(i), hit));
    p.text(Face::Small, x, y + 38.0, "Carried", DIM);
    let board = Board {
        which: Which::Bag,
        name: "bag",
        x,
        y: y + 43.0,
        size,
        cols: 6,
        // (As many as there is room for.)
        rows: (((p.h - 194.0) / size.cell) as usize).min(5),
        away: &[],
        hides: false,
    };
    let mine = board.draw(p, f, hero, set);
    on = on.or(mine.on.map(|i| (Place::Pack(i), mine.hit)));
    if let Some((at, true)) = on {
        *pick = Some(at);
    }
    let plan = smith_plan(p.w, p.h);
    let of = |[a, b, c, d]: [f32; 4]| [x + a, b, c, d];
    // (What one looks at; else what has been chosen.)
    let looked = on.map(|o| o.0).or(pick.filter(|_| !plan.over));
    let covered = plan.over && looked.is_some() && looked != *pick;
    if !covered {
        work(p, f, hero, of(plan.panel), *pick, out);
    }
    if !plan.over || covered {
        match looked.and_then(|at| Some((at, s.item(at)?))) {
            Some((at, item)) => {
                let old = cards::worn_instead(f.content, hero, item);
                let (says, beside) = match at {
                    Place::Worn(_) => ("At the smith", Beside::Itself),
                    _ => ("In the bag", Beside::Worn(old.as_ref())),
                };
                let l = Look {
                    item,
                    beside,
                    says,
                    foot: None,
                };
                cards::draw(p, f.content, &l, of(plan.cards), true);
            }
            None => {
                let [dx, dy, dw, dh] = of(plan.cards);
                p.plate(dx, dy, dw, dh, EDGE);
                let s = "Select an item to see its details.";
                p.lines(dx + 9.0, dy + 18.0, dw - 18.0, s, DIM);
            }
        }
    }
    pages(p, "Choose");
}

/// What the smith can do with the thing that was chosen.
fn work(
    p: &mut Pen,
    f: &Facts,
    hero: &Hero,
    [x, y, w, h]: [f32; 4],
    pick: Option<Place>,
    out: &mut Vec<Do>,
) {
    let s = &hero.save;
    p.plate(x, y, w, h, EDGE);
    let (tx, tw) = (x + 9.0, w - 18.0);
    let Some((at, item)) = pick.and_then(|at| Some((at, s.item(at)?))) else {
        let t = "The smith replaces one property of an item with a random new one. Choose an item.";
        p.lines(tx, y + 16.0, tw, t, DIM);
        return;
    };
    let name = describe(&f.content.loot, item).map_or(String::new(), |d| d.name);
    let color = rarity_color(item.rarity);
    let mut y = y + 18.0;
    y += p.lines_of((Face::Head, 14.0), (tx, y, tw), &name, color);
    let Some(price) = s.reroll_price(f.content, at) else {
        let t = "This item has no properties to replace.";
        p.lines(tx, y, tw, t, DIM);
        return;
    };
    let can = price <= s.gold;
    let line = format!("Each try costs {price} gold");
    y += p.lines(tx, y, tw, &line, if can { GOLD } else { HOT });
    const WIDE: f32 = 54.0;
    for (i, a) in item.affixes.iter().enumerate() {
        let def = f.content.loot.affixes.iter().find(|d| d.id == a.id);
        let line = def.map_or("?".into(), |d| bag::stat_line(d.stat, f32::from(a.value)));
        // (In two lines beside its button, if it has to be.)
        let lines = p.hud.wrap(Face::Small, &line, tw - WIDE - 4.0).len() as f32;
        p.lines(tx, y + 5.0, tw - WIDE - 4.0, &line, PALE);
        if p.button_if(tx + tw - WIDE, y - 6.0, WIDE, "Replace", can) {
            out.push(Do::Reroll(at, i));
        }
        y += (11.0 * lines + 8.0).max(21.0);
    }
}

fn nights(p: &mut Pen, f: &Facts, hero: &Hero, x: f32, out: &mut Vec<Do>) {
    let own = matches!(f.state, Some(State::Alone | State::Hosting));
    let mut y = 74.0;
    for (i, t) in f.content.growth.tiers.iter().enumerate() {
        let i = i as u8;
        let (open, now) = (i <= hero.save.tier, i == f.tier);
        let word = if now {
            format!("{}  (now)", t.name)
        } else {
            t.name.clone()
        };
        if p.button_if(x, y, 200.0, &word, open && own && !now) {
            out.push(Do::Go(Screen::Ask {
                question: format!("Begin {}?", t.name),
                warning: "The world starts over for everyone in it.".into(),
                yes: Box::new(Do::Night(i)),
                back: Box::new(Screen::Stone {
                    tab: 3,
                    page: 0,
                    pick: None,
                }),
            }));
        }
        let s = match (i, open) {
            (0, _) => "where everyone starts".to_string(),
            (_, true) => format!("enemies {} levels higher, better loot", t.levels),
            _ => "unlocked by the final boss of the night before".to_string(),
        };
        p.text(
            Face::Small,
            x + 210.0,
            y + 11.0,
            &s,
            if open { PALE } else { DIM },
        );
        y += 21.0;
    }
    if !own {
        p.lines(x, y + 12.0, 440.0, "Only the host can choose this.", DIM);
    }
    pages(p, "Choose");
}

#[cfg(test)]
mod tests {
    use super::super::menus::{size, tests::letters};
    use super::super::ui::Ui;
    use super::*;

    #[test]
    fn every_node_has_a_picture_of_its_own() {
        let c = knell_sim::Content::game().unwrap();
        let all = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../godot/assets/gen/icons.json"
        );
        let all = std::fs::read_to_string(all).unwrap();
        let all: serde_json::Value = serde_json::from_str(&all).unwrap();
        for n in &c.growth.tree {
            assert!(all.get(format!("n_{}", n.key)).is_some(), "{}", n.key);
        }
    }

    /// On every size of window: no node lies over another, each is its own column's, and the cross alone leads to all of them, from
    /// one to its neighbour with a single press.
    #[test]
    fn the_tree_is_walked_with_the_cross() {
        let c = Content::game().unwrap();
        let nodes = &c.growth.tree;
        let (up, down, left, right) = ((0, -1), (0, 1), (-1, 0), (1, 0));
        for (w, h) in [
            (480.0, 270.0),
            (640.0, 360.0),
            (800.0, 450.0),
            (960.0, 540.0),
        ] {
            let g = grove(size(w, h).wide);
            let rect = |x, y, w, h| Rect2::new(Vector2::new(x, y), Vector2::new(w, h));
            let mut all: Vec<Rect2> = nodes
                .iter()
                .map(|n| rect(g.at(n.at).0, g.at(n.at).1, NODE, NODE))
                .collect();
            let reset = rect(g.text, 46.0 + TOLD + 8.0, g.wide - g.text, 17.0);
            assert!(reset.end().y < h - 24.0 && g.wide <= size(w, h).wide);
            all.push(reset);
            for (i, a) in all.iter().enumerate() {
                assert!(a.end().y < h - 24.0, "{w}: below the window");
                for b in &all[i + 1..] {
                    assert!(!a.grow(1.0).intersects(*b), "{w}: {a:?} {b:?}");
                }
            }
            let press = |from: usize, go| Ui::leads_to((&all, &[]), from, go);
            let is = |at: [u8; 2]| nodes.iter().position(|n| n.at == at);
            for (i, n) in nodes.iter().enumerate() {
                let [col, row] = n.at;
                let beside = (col + 1..9).find_map(|c| is([c, row]));
                if let Some(to) = beside {
                    assert_eq!((press(i, right), press(to, left)), (to, i), "{}", n.name);
                }
                if let Some(to) = is([col, row + 1]) {
                    assert_eq!((press(i, down), press(to, up)), (to, i), "{}", n.name);
                }
            }
            let mut seen = vec![0];
            let mut at = 0;
            while let Some(i) = seen.get(at).copied() {
                for go in [up, down, left, right] {
                    let to = press(i, go);
                    if !seen.contains(&to) {
                        seen.push(to);
                    }
                }
                at += 1;
            }
            assert_eq!(seen.len(), all.len(), "{w}");
        }
    }

    /// Name, text and everything that is said below it has room on the plate beside the tree.
    #[test]
    fn what_a_node_says_fits_beside_the_tree() {
        let c = Content::game().unwrap();
        let wide = letters();
        let lines = |s: &str, w: f32| {
            let (mut n, mut line) = (1, String::new());
            for word in s.split(' ') {
                let more = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if wide(Face::Small, &more) > w && !line.is_empty() {
                    (n, line) = (n + 1, word.to_owned());
                } else {
                    line = more;
                }
            }
            n as f32 * 11.0
        };
        let mut save = knell_sim::Save::default();
        for (w, h) in [(480.0, 270.0), (640.0, 360.0), (960.0, 540.0)] {
            let g = grove(size(w, h).wide);
            let room = g.wide - g.text - 18.0;
            for n in &c.growth.tree {
                assert!(wide(Face::Head, &n.name) <= room, "{w}: {}", n.name);
                let mut high = 14.0 + 20.0 + lines(&n.text, room) + 6.0;
                for slots in [[1, 2, 3, 4], [5, 6, 7, 8], [6, 7, 8, 9]] {
                    save.skills.slots = slots;
                    let idle = skills::idle(&c, &save, &n.effects);
                    let more = idle.map_or(0.0, |s| lines(&s, room) + 6.0);
                    high = high.max(14.0 + 20.0 + lines(&n.text, room) + 6.0 + more);
                }
                let (word, _) = standing(false, false, 0, true);
                let (long, _) = standing(false, true, 0, false);
                high += lines(word, room).max(lines(long, room));
                assert!(high <= TOLD, "{w}: {} needs {high}", n.name);
            }
        }
    }
}

#[cfg(test)]
mod vale_tests {
    use super::*;

    /// Whoever adds an area puts it on the map, with a drawing, and where no name lies over another.
    #[test]
    fn every_place_of_both_acts_is_on_the_map_of_the_vale() {
        let c = Content::everything().unwrap();
        for a in c.areas.iter().filter(|a| a.def.act <= 2) {
            let k = &a.def.key;
            let v = VALE.iter().find(|v| v.0 == *k);
            let v = v.unwrap_or_else(|| panic!("{k} is not on the map"));
            assert!(drawing(k).len() > 4, "{k} has no drawing");
            assert!(v.3.is_empty() || VALE.iter().any(|w| w.0 == v.3), "{k}");
        }
        // (Letters are about five wide; drawing and marks belong to the name.)
        let half = |key: &str| {
            let a = c.area_by_key(key);
            a.map_or(0, |a| a.def.name.len()) as f32 * 2.7
        };
        // In each act its own places are all on the part that is unfolded.
        for v in &VALE {
            let act = c.area_by_key(v.0).unwrap().def.act;
            let (from, part) = window(act);
            assert!(
                (from + 0.03..from + part).contains(&v.2),
                "{}: not on it",
                v.0
            );
        }
        for (i, v) in VALE.iter().enumerate() {
            let x = v.1 * 600.0;
            assert!(
                x > half(v.0) && x + half(v.0) < 600.0,
                "{}: over the edge",
                v.0
            );
            for w in &VALE[i + 1..] {
                let (dx, dy) = ((v.1 - w.1).abs() * 600.0, (v.2 - w.2).abs() / 0.6 * 216.0);
                let apart = dx > half(v.0) + half(w.0) || dy > 34.0;
                assert!(apart, "{} and {}", v.0, w.0);
            }
        }
    }

    #[test]
    fn every_place_of_this_release_is_on_the_map_of_the_vale() {
        let c = Content::game().unwrap();
        for a in c.areas.iter().filter(|a| c.released(a.def.act)) {
            let v = VALE.iter().find(|v| v.0 == a.def.key);
            let v = v.unwrap_or_else(|| panic!("{} is missing", a.def.key));
            // The way on the map is one that exists.
            let from = c.area_by_key(v.3);
            let leads = from.is_none_or(|b| b.def.exits.iter().any(|e| e.to == a.def.key));
            assert!(leads, "no way from {} to {}", v.3, v.0);
        }
    }

    #[test]
    fn what_was_done_in_a_place_is_seen_on_it() {
        let c = Content::game().unwrap();
        let mut save = knell_sim::Save::default();
        save.sheet.level = 2;
        let mut seen = Seen::new();
        let m = Mirror::default();
        let what = |save: &knell_sim::Save, seen: &Seen, key: &str| {
            known(&c, &Hero::new(c.clone(), save.clone(), 1), &m, seen, key)
        };
        assert!(!what(&save, &seen, "lych_lane").been);
        seen.insert("lych_lane".into(), vec![1]);
        assert!(!what(&save, &seen, "lych_lane").done);
        let lane = c.area_by_key("lych_lane").unwrap();
        for e in lane.def.events.iter().filter(|e| e.story) {
            save.story.insert(format!("lych_lane/{}", e.key), 1);
        }
        let k = what(&save, &seen, "lych_lane");
        assert!(k.been && k.done && k.side.0 == k.side.1);
    }
}
