//! What one does between fights: the tree of skills, and at a waystone travelling, stash, smith and harder nights.

use knell_protocol::{AreaState, EventState, Item};
use knell_sim::loot::describe;
use knell_sim::{Area, Content, FindKind, Hero, Place, V2, open_nodes, v2};

use super::menus::{Do, Facts, Screen, head, looks, rarity_color, sheet, slot_icon};
use super::ui::Pen;
use crate::logic::atlas::{self, Seen};
use crate::logic::bag;
use crate::logic::settings::Settings;
use crate::net::State;
use crate::view::hud::{BONE, BRASS, DIM, EDGE, Face, GOLD, GREEN, HOT, PALE, PANEL};

/// What a waystone offers.
pub const TABS: [&str; 5] = ["Travel", "Stash", "Smith", "Nights", "Mirror"];
/// Things on one page of the stash.
const PAGE: usize = 24;
const ROW: usize = 6;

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

pub fn tree(p: &mut Pen, f: &Facts, out: &mut Vec<Do>) {
    let Some(hero) = f.hero else {
        return out.push(Do::Play);
    };
    let w = 456.0;
    let x = head(p, "Skills", w);
    let (free, learned) = (hero.save.free_points(), &hero.save.learned);
    let s = match free {
        0 => "You get a point each level".to_string(),
        1 => "1 point to spend".to_string(),
        n => format!("{n} points to spend"),
    };
    let sw = p.width(Face::Small, &s);
    let c = if free > 0 { GREEN } else { DIM };
    p.text(Face::Small, x + w - sw, 32.0, &s, c);
    let open: Vec<u8> = open_nodes(f.content, learned).map(|n| n.id).collect();
    let at = |n: [u8; 2]| {
        (
            x + 4.0 + 36.0 * f32::from(n[0]),
            60.0 + 34.0 * f32::from(n[1]),
        )
    };
    for (i, name) in ["Blade", "Bell", "Rose"].iter().enumerate() {
        p.text(Face::Small, x + 4.0 + 108.0 * i as f32, 54.0, name, GOLD);
    }
    let nodes = &f.content.growth.tree;
    // The ways first, under the nodes.
    for n in nodes {
        let (x1, y1) = at(n.at);
        for before in nodes.iter().filter(|b| n.after.contains(&b.id)) {
            let (x0, y0) = at(before.at);
            let on = learned.contains(&before.id);
            let c = if on { GOLD } else { 0x55637f };
            // Down, across, down: never aslant.
            let (cx0, cx1, mid) = (x0 + 12.0, x1 + 12.0, y0 + 29.0);
            p.fill(cx0, y0 + 24.0, 1.0, mid - y0 - 23.0, c, 1.0);
            p.fill(cx0.min(cx1), mid, (cx0 - cx1).abs() + 1.0, 1.0, c, 1.0);
            p.fill(cx1, mid, 1.0, (y1 - mid).max(1.0), c, 1.0);
        }
    }
    let mut shown = None;
    for n in nodes {
        let (nx, ny) = at(n.at);
        let has = learned.contains(&n.id);
        let can = open.contains(&n.id) && free > 0;
        let h = p.spot(nx, ny, 24.0, 24.0);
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
    let (dx, dw) = (x + 294.0, w - 294.0);
    p.plate(dx, 46.0, dw, 150.0, EDGE);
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
        let (word, c) = match (has, open.contains(&n.id)) {
            (true, _) => ("Learned", GOLD),
            (_, true) if free > 0 => ("Available", GREEN),
            (_, true) => ("Needs a point", DIM),
            _ => ("Learn a skill above it first", DIM),
        };
        p.lines(dx + 9.0, y, dw - 18.0, word, c);
    }
    let price = hero.save.respec_price(f.content);
    let can = !learned.is_empty() && price <= hero.save.gold;
    if p.button_if(dx, 202.0, dw, &format!("Reset skills: {price} gold"), can) {
        let gold = hero.save.gold;
        out.push(Do::Go(Screen::Ask {
            question: "Reset all skills?".into(),
            warning: format!("You get all points back. It costs {price} of your {gold} gold."),
            yes: Box::new(Do::Forget),
            back: Box::new(Screen::Tree),
        }));
    }
    if p.ui.back {
        out.push(Do::Play);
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
    let w = 456.0;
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
    match *tab {
        0 => travel(p, f, x, out),
        1 => stash(p, f, hero, x, page, out),
        2 => smith(p, f, hero, x, pick, out),
        3 => nights(p, f, hero, x, out),
        _ => {
            let mut look = hero.save.sheet.look[0];
            if looks(p, f, set, (x + 60.0, 76.0), &mut look) {
                out.push(Do::Look(look));
            }
            p.hints(&[(p.accept(), "Choose"), (p.back(), "Close")]);
        }
    }
    if p.ui.back {
        out.push(Do::Play);
    }
}

fn travel(p: &mut Pen, f: &Facts, x: f32, out: &mut Vec<Do>) {
    let mut y = 74.0;
    for (area, way, name) in &f.stones {
        if p.button(x, y, 260.0, name) {
            out.push(Do::Travel(*area, *way));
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
    p.hints(&[(p.accept(), "Go there"), (p.back(), "Close")]);
}

/// The ground of an area as far as it has been seen, in strips of one height, ready to draw.
pub struct Chart {
    /// Pixels for a metre, and the place of the least corner.
    k: f32,
    lo: V2,
    size: (f32, f32),
    /// x, y, width; and whether it is water.
    strips: Vec<(f32, f32, f32, bool)>,
}

const CHART: (f32, f32) = (440.0, 208.0);
/// Height of a strip.
const STRIP: f32 = 2.0;

impl Chart {
    pub fn new(a: &Area, seen: &Seen) -> Self {
        let (lo, size) = atlas::bounds(a);
        let k = (CHART.0 / size.x).min(CHART.1 / size.z).min(5.0);
        let (w, h) = (size.x * k, size.z * k);
        let mut strips: Vec<(f32, f32, f32, bool)> = Vec::new();
        for y in 0..(h / STRIP) as i32 {
            let mut on: Option<(f32, bool)> = None;
            for x in 0..=(w / STRIP) as i32 {
                let (px, py) = (x as f32 * STRIP, y as f32 * STRIP);
                let p = v2(lo.x + (px + 1.0) / k, lo.z + (py + 1.0) / k);
                let ground = px < w
                    && atlas::has_seen(seen, a, p)
                    && a.def.walk.iter().any(|s| s.contains(p))
                    && !a.def.block.iter().any(|s| s.contains(p));
                let now = ground.then(|| a.def.water.iter().any(|s| s.contains(p)));
                if on.map(|o| o.1) != now {
                    if let Some((from, wet)) = on {
                        strips.push((from, py, px - from, wet));
                    }
                    on = now.map(|wet| (px, wet));
                }
            }
        }
        Self {
            k,
            lo,
            size: (w, h),
            strips,
        }
    }
}

/// Where one is, where one has been, and where it goes on.
pub fn map(p: &mut Pen, f: &Facts, out: &mut Vec<Do>) {
    let (Some(chart), Some(m), Some(hero)) = (f.chart, f.mirror, f.hero) else {
        return out.push(Do::Play);
    };
    let Some(a) = f.content.area(m.area.area) else {
        return out.push(Do::Play);
    };
    let x = head(p, &a.def.name, CHART.0);
    if let Some(n) = &f.next {
        p.lines(x, 54.0, CHART.0, &n.words, GOLD);
    }
    let (ox, oy) = (
        (x + (CHART.0 - chart.size.0) / 2.0).round(),
        (68.0 + (CHART.1 - chart.size.1) / 2.0).round(),
    );
    for (sx, sy, w, wet) in &chart.strips {
        p.fill(
            ox + sx,
            oy + sy,
            *w,
            STRIP,
            if *wet { 0x35556e } else { 0x4a4f63 },
            1.0,
        );
    }
    let at = |q: V2| {
        (
            (ox + (q.x - chart.lo.x) * chart.k).round(),
            (oy + (q.z - chart.lo.z) * chart.k).round(),
        )
    };
    let seen = |q: V2| {
        let (px, py) = ((q.x - chart.lo.x) * chart.k, (q.z - chart.lo.z) * chart.k);
        let near = |s: &(f32, f32, f32, bool)| {
            (s.1 - py).abs() < 6.0 && px > s.0 - 6.0 && px < s.0 + s.2 + 6.0
        };
        chart.strips.iter().any(near)
    };
    let dot = |p: &mut Pen, q: V2, r: f32, c: u32| {
        let (dx, dy) = at(q);
        p.fill(
            dx - r - 1.0,
            dy - r - 1.0,
            2.0 * r + 2.0,
            2.0 * r + 2.0,
            0x0c0e1b,
            1.0,
        );
        p.fill(dx - r, dy - r, 2.0 * r, 2.0 * r, c, 1.0);
    };
    for (i, w) in a.def.waypoints.iter().enumerate() {
        if seen(w.at) {
            dot(
                p,
                w.at,
                2.0,
                if m.area.ways >> i & 1 == 1 {
                    GREEN
                } else {
                    DIM
                },
            );
        }
    }
    for (i, e) in a.def.events.iter().enumerate() {
        let Some(q) = e.points.first().filter(|q| seen(**q)) else {
            continue;
        };
        let done = m.events.get(i).is_some_and(|e| e.0 == EventState::Done);
        dot(p, *q, 2.0, if done { DIM } else { GOLD });
    }
    for (i, d) in a.def.finds.iter().enumerate() {
        let lasting = matches!(d.kind, FindKind::Chest | FindKind::Shrine);
        if lasting && seen(d.at) && !m.found.contains(&(i as u8)) {
            dot(p, d.at, 1.0, BRASS);
        }
    }
    // (Told by the sentence above, so it may be shown before one has been there.)
    if let Some(q) = f.next.as_ref().and_then(|n| n.at) {
        dot(p, q, 3.0, GOLD);
    }
    for q in m.friends.values().filter(|f| f.state.is_some()) {
        dot(p, q.pos, 2.0, PALE);
    }
    dot(p, hero.pos, 3.0, BONE);
    dot(p, hero.pos, 1.0, HOT);
    // What the colours mean.
    let mut lx = x;
    for (c, s) in [
        (BONE, "You"),
        (PALE, "Friends"),
        (GOLD, "To do"),
        (GREEN, "Waystones"),
        (BRASS, "Chests, shrines"),
    ] {
        p.fill(lx, 288.0, 5.0, 5.0, c, 1.0);
        p.text(Face::Small, lx + 9.0, 295.0, s, DIM);
        lx += 24.0 + p.width(Face::Small, s);
    }
    if p.ui.back {
        out.push(Do::Play);
    }
    p.hints(&[(p.back(), "Close")]);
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
    let x = head(p, "Diary", WIDE);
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
    if p.ui.back {
        out.push(Do::Go(Screen::Pause));
    }
    p.hints(&[(p.back(), "Back")]);
}

/// Things in rows of six, beginning with number `from`. Gives the one with the focus and whether it was chosen.
fn grid(
    p: &mut Pen,
    f: &Facts,
    (x, y): (f32, f32),
    items: &[Item],
    from: usize,
    rows: usize,
) -> Option<(usize, bool)> {
    let mut on = None;
    for i in 0..rows * ROW {
        let cx = x + 27.0 * (i % ROW) as f32;
        let cy = y + 27.0 * (i / ROW) as f32;
        let h = p.spot(cx, cy, 25.0, 25.0);
        let item = items.get(from + i);
        let c = item.map_or(0x1a2038, |i| rarity_color(i.rarity));
        if h.on {
            p.fill(cx - 1.0, cy - 1.0, 27.0, 27.0, BONE, 1.0);
        }
        p.plate(cx, cy, 25.0, 25.0, if h.on { BONE } else { c });
        let Some(item) = item else { continue };
        let slot = describe(&f.content.loot, item).map(|d| d.slot);
        p.icon(slot.map_or("item", slot_icon), cx + 2.0, cy + 2.0);
        p.fill(cx + 2.0, cy + 21.0, 21.0, 2.0, c, 1.0);
        if h.on {
            on = Some((from + i, h.hit));
        }
    }
    on
}

fn stash(p: &mut Pen, f: &Facts, hero: &Hero, x: f32, page: &mut usize, out: &mut Vec<Do>) {
    let y = 84.0;
    let s = &hero.save;
    p.text(Face::Small, x, 78.0, "You carry", DIM);
    let mine = grid(p, f, (x, y), &s.pack, 0, 4);
    let pages = f.content.growth.prices.stash.div_ceil(PAGE);
    let title = format!("Chest {} of {pages}", *page + 1);
    p.text(Face::Small, x + 172.0, 78.0, &title, DIM);
    let kept = grid(p, f, (x + 172.0, y), &s.stash, *page * PAGE, 4);
    if p.button(x + 172.0, y + 112.0, 78.0, "Before") {
        *page = (*page + pages - 1) % pages;
    }
    if p.button(x + 254.0, y + 112.0, 78.0, "Next") {
        *page = (*page + 1) % pages;
    }
    let mine = mine.map(|(i, hit)| (Place::Pack(i), hit));
    let looked = mine.or(kept.map(|(i, hit)| (Place::Stash(i), hit)));
    if let Some((at, hit)) = looked
        && let Some(item) = s.item(at)
    {
        if hit {
            out.push(Do::Stow(at));
        }
        if p.ui.other {
            out.push(Do::Sell(at));
        }
        let dx = x + 344.0;
        p.plate(dx - 6.0, y - 14.0, 118.0, 176.0, EDGE);
        sheet(p, f, dx, y - 10.0, 106.0, item, None);
        let worth = format!("Sells for {} gold", s.worth(f.content, item));
        p.text(Face::Small, dx, y + 154.0, &worth, GOLD);
    }
    p.hints(&[(p.accept(), "Move"), ("X", "Sell"), (p.back(), "Close")]);
}

fn smith(p: &mut Pen, f: &Facts, hero: &Hero, x: f32, pick: &mut Option<Place>, out: &mut Vec<Do>) {
    let y = 84.0;
    let s = &hero.save;
    p.text(Face::Small, x, 78.0, "Worn", DIM);
    if let Some((i, true)) = grid(p, f, (x, y), &s.worn, 0, 1) {
        *pick = Some(Place::Worn(i));
    }
    p.text(Face::Small, x, y + 38.0, "Carried", DIM);
    if let Some((i, true)) = grid(p, f, (x, y + 43.0), &s.pack, 0, 4) {
        *pick = Some(Place::Pack(i));
    }
    let dx = x + 176.0;
    p.plate(dx, y - 14.0, 280.0, 166.0, EDGE);
    p.hints(&[(p.accept(), "Choose"), (p.back(), "Close")]);
    let Some((at, item)) = pick.and_then(|at| Some((at, s.item(at)?))) else {
        let t = "The smith replaces one property of an item with a random new one. Choose an item.";
        p.lines(dx + 9.0, y + 2.0, 262.0, t, DIM);
        return;
    };
    let name = describe(&f.content.loot, item).map_or(String::new(), |d| d.name);
    p.text(
        Face::Head,
        dx + 9.0,
        y + 4.0,
        &name,
        rarity_color(item.rarity),
    );
    let Some(price) = s.reroll_price(f.content, at) else {
        let t = "This item has no properties to replace.";
        p.lines(dx + 9.0, y + 20.0, 262.0, t, DIM);
        return;
    };
    let can = price <= s.gold;
    let line = format!("Each try costs {price} gold");
    p.text(
        Face::Small,
        dx + 9.0,
        y + 17.0,
        &line,
        if can { GOLD } else { HOT },
    );
    for (i, a) in item.affixes.iter().enumerate() {
        let ay = y + 26.0 + 19.0 * i as f32;
        let def = f.content.loot.affixes.iter().find(|d| d.id == a.id);
        let line = def.map_or("?".into(), |d| bag::stat_line(d.stat, f32::from(a.value)));
        p.text(Face::Small, dx + 9.0, ay + 11.0, &line, PALE);
        if p.button_if(dx + 188.0, ay, 82.0, "Replace", can) {
            out.push(Do::Reroll(at, i));
        }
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
    p.hints(&[(p.accept(), "Choose"), (p.back(), "Close")]);
}

#[cfg(test)]
mod tests {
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
}
