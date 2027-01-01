//! Things in rows, without end: the bag and the stash, wherever they are looked at. Above them always stands in which order they are
//! and which of them are shown. Only what is seen is drawn.

use knell_sim::{Hero, SellRule};

use super::menus::{Facts, Size, item_icon, place, rarity_color};
use super::ui::Pen;
use crate::logic::bag;
use crate::logic::settings::Settings;
use crate::logic::shelf::{Filter, Shelf};
use crate::view::hud::{DIM, EDGE, Face, GOLD, GREEN, PANEL};

/// How high what stands above things in rows so wide is: the order and the filters in one line, or in two.
pub fn head_high(wide: f32) -> f32 {
    if wide < ONE_LINE { 39.0 } else { 20.0 }
}

const ONE_LINE: f32 = 250.0;
/// How wide the bar at the side is that shows how far down one is, with the gap before it.
pub const BAR: f32 = 9.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Bag,
    Stash,
}

/// What is remembered of both while the game runs. (The order itself is a setting, and stays.)
#[derive(Default)]
pub struct Shelves {
    bag: Shelf,
    stash: Shelf,
    only: [Filter; 2],
    meant: Option<Meant>,
}

struct Meant {
    version: u64,
    rule: SellRule,
    all: (Vec<usize>, u32),
}

impl Shelves {
    /// For which slot only, in the bag.
    pub fn only(&self) -> Option<knell_sim::Slot> {
        self.only[0].slot
    }

    /// Knows a few more things already, so that the bag opens at once.
    pub fn look_ahead(&mut self, c: &knell_sim::Content, hero: &Hero) {
        self.bag.look_ahead(c, hero, &hero.save.pack, 60);
        self.stash.look_ahead(c, hero, &hero.save.stash, 60);
    }

    /// The bag as it is now: how many of each rarity can go at once, and for how much. (Of those that are shown.)
    pub fn heaps(&mut self, f: &Facts, hero: &Hero, set: &Settings) -> Vec<(usize, u32)> {
        let away = crate::logic::trade::placed(&hero.save.pack, hero.laid());
        let how = (set.bag_order, self.only[0]);
        self.bag.update(f.content, hero, &hero.save.pack, how);
        let only = self.only[0];
        let all = 0..f.content.loot.rarities.len() as u8;
        let shown = |r: &u8| only.rarity.is_none_or(|o| o == *r);
        let heap = |r: u8| self.bag.heap(r, only.slot, &away);
        all.map(|r| if shown(&r) { heap(r) } else { (0, 0) })
            .collect()
    }

    /// What this rule means of the bag, and for how much. (Looked up only when something has changed.)
    pub fn meant(
        &mut self,
        f: &Facts,
        hero: &Hero,
        set: &Settings,
        rule: &SellRule,
    ) -> (Vec<usize>, u32) {
        let how = (set.bag_order, self.only[0]);
        self.bag.update(f.content, hero, &hero.save.pack, how);
        let same = |m: &&Meant| m.version == self.bag.version && m.rule == *rule;
        if let Some(m) = self.meant.as_ref().filter(same) {
            return m.all.clone();
        }
        let save = &hero.save;
        let all = crate::logic::rules::means(f.content, save, rule);
        let gold = all
            .iter()
            .map(|i| save.worth(f.content, &save.pack[*i]))
            .sum();
        self.meant = Some(Meant {
            version: self.bag.version,
            rule: rule.clone(),
            all: (all.clone(), gold),
        });
        (all, gold)
    }

    /// The first row of the bag that is seen, and how many things are shown in all.
    pub fn bag_at(&self) -> (usize, usize) {
        (self.bag.top, self.bag.order.len())
    }

    /// Whoever has closed the bag has seen what is new.
    pub fn all_seen(&mut self) {
        self.bag.all_seen();
        self.stash.all_seen();
    }
}

/// Where things stand that can be scrolled: what the cross and the wheel need to know.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region {
    pub name: &'static str,
    /// The first spot, and how many there are.
    pub first: usize,
    pub count: usize,
    pub cols: usize,
    /// How many rows there are in all.
    pub all: usize,
    pub above: bool,
    pub below: bool,
    /// x, y, wide, high
    pub at: [f32; 4],
}

/// One of these, by its number in the bag or the stash.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Chosen {
    pub on: Option<usize>,
    pub hit: bool,
}

pub struct Board<'a> {
    pub which: Which,
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub size: Size,
    pub cols: usize,
    pub rows: usize,
    /// What is spoken for already, by number.
    pub away: &'a [bool],
    /// That is not shown at all.
    pub hides: bool,
}

/// How wide the three buttons above the things are: the order, for which slot, of which quality. (In two lines the first has one of
/// its own.)
pub fn parts(wide: f32) -> [f32; 3] {
    if wide < ONE_LINE {
        let half = (wide / 2.0).floor();
        return [wide, half, wide - half];
    }
    let (slot, quality) = ((wide * 0.29).floor(), (wide * 0.33).floor());
    [wide - slot - quality, slot, quality]
}

/// "Sort: rarest", or only "rarest" where there is no room for more.
pub fn label(width: &dyn Fn(&str) -> f32, what: &str, value: &str, wide: f32) -> String {
    let long = format!("{what}: {value}");
    if width(&long) + 6.0 <= wide {
        long
    } else {
        value.into()
    }
}

/// The one after this in a list that begins with everything.
fn after<T: PartialEq + Copy>(now: Option<T>, all: &[T]) -> Option<T> {
    let Some(x) = now else {
        return all.first().copied();
    };
    let i = all.iter().position(|y| *y == x)?;
    all.get(i + 1).copied()
}

impl Board<'_> {
    /// Draws it, with the line above. A change of the order is kept.
    pub fn draw(&self, p: &mut Pen, f: &Facts, hero: &Hero, set: &mut Settings) -> Chosen {
        let (n, things) = match self.which {
            Which::Bag => (0, &hero.save.pack),
            Which::Stash => (1, &hero.save.stash),
        };
        let mut all = std::mem::take(&mut p.ui.shelves);
        let shelf = [&mut all.bag, &mut all.stash]
            .into_iter()
            .nth(n)
            .expect("two");
        let wide = self.size.cell * self.cols as f32 - 2.0;
        let last = |s: &Shelf| s.order.len().saturating_sub(1);

        // Which of them had the focus: it keeps it, wherever it stands after this.
        let old = p.ui.regions_before.iter().find(|r| r.name == self.name);
        let spot = old.and_then(|r| p.ui.focus.checked_sub(r.first).filter(|k| *k < r.count));
        if let Some(k) = spot {
            shelf.at = (shelf.top * self.cols + k).min(last(shelf));
        }

        // In which order, and which of them.
        let order = if n == 0 {
            &mut set.bag_order
        } else {
            &mut set.stash_order
        };
        let mine = spot.is_some() || n == 0 && !p.ui.in_region();
        let before = *order;
        let [first, slot, quality] = parts(wide);
        let two = wide < ONE_LINE;
        let width = |p: &Pen, s: &str| p.width(Face::Small, s);
        let word = label(&|s| width(p, s), "Sort", order.told(), first);
        if p.button(self.x, self.y, first - if two { 0.0 } else { 2.0 }, &word) || mine && p.ui.sort
        {
            *order = order.next();
        }
        order.turned ^= mine && p.ui.turn;
        p.ui.settings_changed |= before != *order;
        let only = &mut all.only[n];
        let (x, y) = if two {
            (self.x, self.y + 19.0)
        } else {
            (self.x + first, self.y)
        };
        let value = only.slot.map_or("all", bag::slot_name);
        let word = label(&|s| width(p, s), "Type", value, slot);
        if p.button(x, y, slot - 2.0, &word) {
            only.slot = after(only.slot, &bag::SLOTS);
        }
        let rarities = &f.content.loot.rarities;
        let value = only.rarity.and_then(|r| rarities.get(usize::from(r)));
        let value = value.map_or("all", |r| r.name.as_str());
        let word = label(&|s| width(p, s), "Quality", value, quality);
        if p.button(x + slot, y, quality, &word) {
            let every: Vec<u8> = (0..rarities.len() as u8).collect();
            only.rarity = after(only.rarity, &every);
        }
        shelf.hide(if self.hides { self.away } else { &[] });
        shelf.update(f.content, hero, things, (*order, *only));

        // What is seen of them.
        let by = |s: Option<(&str, i32)>| s.filter(|s| s.0 == self.name).map(|s| s.1);
        if let Some(by) = by(p.ui.scrolled) {
            let to = shelf
                .at
                .saturating_add_signed(by as isize * self.cols as isize);
            shelf.at = to.min(last(shelf));
            shelf.scroll(by, self.cols, self.rows);
        }
        if let Some(by) = by(p.ui.wheeled) {
            shelf.scroll(by, self.cols, self.rows);
            if let Some(k) = spot {
                shelf.at = (shelf.top * self.cols + k).min(last(shelf));
            }
        }
        let rows = shelf.order.len().div_ceil(self.cols);
        let high = self.size.cell * self.rows as f32 - 2.0;
        if let Some((_, part)) = p.ui.dragged.filter(|d| d.0 == self.name) {
            // (The bar follows the hand; what has the focus stays in sight.)
            shelf.top = (part * rows.saturating_sub(self.rows) as f32).round() as usize;
            if let Some(k) = spot {
                shelf.at = (shelf.top * self.cols + k).min(last(shelf));
            }
        }
        if spot.is_some() {
            shelf.show(self.cols, self.rows);
        }
        shelf.scroll(0, self.cols, self.rows);
        let first = p.ui.spots();
        let page = shelf.page(self.cols, self.rows).to_vec();
        if spot.is_some() && !page.is_empty() {
            p.ui.focus = first + shelf.at - shelf.top * self.cols;
        }

        let (gy, cell) = (self.y + head_high(wide), self.size.cell);
        let mut chosen = Chosen::default();
        for k in 0..self.rows * self.cols {
            let (cx, cy) = (
                self.x + cell * (k % self.cols) as f32,
                gy + cell * (k / self.cols) as f32,
            );
            let Some(i) = page.get(k).copied() else {
                place(p, cx, cy, self.size, None, false);
                continue;
            };
            let item = &things[i];
            let h = p.spot(cx, cy, cell - 2.0, cell - 2.0);
            p.ui.names[h.index] = format!("{} {k}", self.name);
            let icon = item_icon(p.hud, f.content, item);
            let icon = (icon.as_str(), rarity_color(item.rarity));
            place(p, cx, cy, self.size, Some(icon), h.on);
            if shelf.is_new(i) {
                p.fill(cx + cell - 8.0, cy + 2.0, 4.0, 4.0, GREEN, 1.0);
            }
            if self.away.get(i).copied().unwrap_or(false) {
                p.fill(cx + 1.0, cy + 1.0, cell - 4.0, cell - 4.0, PANEL, 0.72);
            }
            if h.on {
                chosen = Chosen {
                    on: Some(i),
                    hit: h.hit,
                };
                shelf.seen(i);
            }
        }
        if page.is_empty() && !things.is_empty() {
            let mid = self.x + wide / 2.0;
            p.centred(Face::Small, mid, gy + 16.0, "Nothing like that here", DIM);
        }
        // How far down one is.
        if rows > self.rows {
            let part = (high * self.rows as f32 / rows as f32).max(14.0).round();
            let from = (high - part) * shelf.top as f32 / (rows - self.rows) as f32;
            let x = self.x + wide + 3.0;
            p.fill(x, gy, BAR - 3.0, high, EDGE, 1.0);
            p.fill(x + 1.0, gy + from.round(), BAR - 5.0, part, GOLD, 1.0);
        }
        p.ui.regions.push(Region {
            name: self.name,
            first,
            count: page.len(),
            cols: self.cols,
            all: rows,
            above: shelf.top > 0,
            below: shelf.top + self.rows < rows,
            at: [self.x, gy, wide + BAR, high],
        });
        p.ui.shelves = all;
        // (Whoever opens a window begins among the things.)
        if !page.is_empty() && std::mem::take(&mut p.ui.fresh) {
            p.ui.focus = first;
        }
        chosen
    }
}

/// What the keys for the order are called.
pub fn hints(pad: bool) -> [(&'static str, &'static str); 2] {
    if pad {
        [("RS", "Sort"), ("LS", "Turn round")]
    } else {
        [("R", "Sort"), ("F", "Turn round")]
    }
}
