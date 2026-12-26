//! Things in rows, without end: the bag and the chest, wherever they are looked at. Above them always stands in which order they are
//! and which of them are shown. Only what is seen is drawn.

use knell_sim::{Hero, SellRule};

use super::menus::{Facts, Size, item_icon, place, rarity_color};
use super::ui::Pen;
use crate::logic::bag;
use crate::logic::settings::Settings;
use crate::logic::shelf::{Filter, Shelf, Sorting};
use crate::view::hud::{DIM, EDGE, Face, GOLD, GREEN, PANEL};

pub const ROW: usize = 6;
/// How high the line above the things is.
pub const HEAD: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Bag,
    Chest,
}

/// What is remembered of both while the game runs. (The order itself is a setting, and stays.)
#[derive(Default)]
pub struct Shelves {
    bag: Shelf,
    chest: Shelf,
    only: [Filter; 2],
    meant: Option<Meant>,
}

struct Meant {
    version: u64,
    rule: SellRule,
    all: (Vec<usize>, u32),
}

impl Shelves {
    /// The bag as it is now: how many of each rarity can go at once, and for how much.
    pub fn heaps(&mut self, f: &Facts, hero: &Hero, set: &Settings) -> Vec<(usize, u32)> {
        let away = crate::logic::trade::placed(&hero.save.pack, hero.laid());
        let how = (set.bag_order, self.only[0]);
        self.bag.update(f.content, hero, &hero.save.pack, how);
        let all = 0..f.content.loot.rarities.len() as u8;
        all.map(|r| self.bag.heap(r, &away)).collect()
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

    /// Whoever has closed the bag has seen what is new.
    pub fn all_seen(&mut self) {
        self.bag.all_seen();
        self.chest.all_seen();
    }
}

/// Where things stand that can be scrolled: what the cross and the wheel need to know.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region {
    pub name: &'static str,
    /// The first spot, and how many there are.
    pub first: usize,
    pub count: usize,
    pub above: bool,
    pub below: bool,
    /// x, y, wide, high
    pub at: [f32; 4],
}

/// One of these, by its number in the bag or the chest.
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
    pub rows: usize,
    /// What is spoken for already, by number.
    pub away: &'a [bool],
    /// That is not shown at all.
    pub hides: bool,
}

/// How wide the three buttons above the things are: the order, for which slot, of which rarity.
pub fn parts(wide: f32) -> [f32; 3] {
    let slot = (wide * 0.24).floor().max(39.0);
    let rarity = (wide * 0.26).floor().max(45.0);
    [wide - slot - rarity, slot, rarity]
}

/// What stands on the button for the order.
pub fn sort_word(width: &dyn Fn(&str) -> f32, order: Sorting, wide: f32) -> String {
    let long = format!("Sort: {}", order.told());
    if width(&long) + 8.0 <= wide {
        long
    } else {
        order.told().into()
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
            Which::Chest => (1, &hero.save.stash),
        };
        let mut all = std::mem::take(&mut p.ui.shelves);
        let shelf = [&mut all.bag, &mut all.chest]
            .into_iter()
            .nth(n)
            .expect("two");
        let wide = self.size.cell * ROW as f32 - 2.0;
        let last = |s: &Shelf| s.order.len().saturating_sub(1);

        // Which of them had the focus: it keeps it, wherever it stands after this.
        let old = p.ui.regions_before.iter().find(|r| r.name == self.name);
        let spot = old.and_then(|r| p.ui.focus.checked_sub(r.first).filter(|k| *k < r.count));
        if let Some(k) = spot {
            shelf.at = (shelf.top * ROW + k).min(last(shelf));
        }

        // In which order, and which of them.
        let order = if n == 0 {
            &mut set.bag_order
        } else {
            &mut set.chest_order
        };
        let mine = spot.is_some() || n == 0 && !p.ui.in_region();
        let before = *order;
        let [half, quarter, rest] = parts(wide);
        let word = sort_word(&|s| p.width(Face::Small, s), *order, half);
        if p.button(self.x, self.y, half - 2.0, &word) || mine && p.ui.sort {
            *order = order.next();
        }
        order.turned ^= mine && p.ui.turn;
        p.ui.settings_changed |= before != *order;
        let only = &mut all.only[n];
        let x = self.x + half;
        let word = only.slot.map_or("All", bag::slot_name);
        if p.button(x, self.y, quarter - 2.0, word) {
            only.slot = after(only.slot, &bag::SLOTS);
        }
        let rarities = &f.content.loot.rarities;
        let word = only.rarity.and_then(|r| rarities.get(usize::from(r)));
        let word = word.map_or("Any", |r| r.name.as_str());
        if p.button(x + quarter, self.y, rest, word) {
            let every: Vec<u8> = (0..rarities.len() as u8).collect();
            only.rarity = after(only.rarity, &every);
        }
        shelf.hide(if self.hides { self.away } else { &[] });
        shelf.update(f.content, hero, things, (*order, *only));

        // What is seen of them.
        let by = |s: Option<(&str, i32)>| s.filter(|s| s.0 == self.name).map(|s| s.1);
        if let Some(by) = by(p.ui.scrolled) {
            let to = shelf.at.saturating_add_signed(by as isize * ROW as isize);
            shelf.at = to.min(last(shelf));
            shelf.scroll(by, ROW, self.rows);
        }
        if let Some(by) = by(p.ui.wheeled) {
            shelf.scroll(by, ROW, self.rows);
            if let Some(k) = spot {
                shelf.at = (shelf.top * ROW + k).min(last(shelf));
            }
        }
        if spot.is_some() {
            shelf.show(ROW, self.rows);
        }
        shelf.scroll(0, ROW, self.rows);
        let first = p.ui.spots();
        let page = shelf.page(ROW, self.rows).to_vec();
        if spot.is_some() && !page.is_empty() {
            p.ui.focus = first + shelf.at - shelf.top * ROW;
        }

        let (gy, cell) = (self.y + HEAD, self.size.cell);
        let mut chosen = Chosen::default();
        for k in 0..self.rows * ROW {
            let (cx, cy) = (
                self.x + cell * (k % ROW) as f32,
                gy + cell * (k / ROW) as f32,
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
        let rows = shelf.order.len().div_ceil(ROW);
        let high = cell * self.rows as f32 - 2.0;
        if rows > self.rows {
            let part = (high * self.rows as f32 / rows as f32).max(8.0).round();
            let from = (high - part) * shelf.top as f32 / (rows - self.rows) as f32;
            let x = self.x + wide + 1.0;
            p.fill(x, gy, 2.0, high, EDGE, 1.0);
            p.fill(x, gy + from.round(), 2.0, part, GOLD, 1.0);
        }
        p.ui.regions.push(Region {
            name: self.name,
            first,
            count: page.len(),
            above: shelf.top > 0,
            below: shelf.top + self.rows < rows,
            at: [self.x, gy, wide, high],
        });
        p.ui.shelves = all;
        chosen
    }
}

/// What the keys for the order are called.
pub fn hints(pad: bool) -> [(&'static str, &'static str); 2] {
    if pad {
        [("RB", "Sort"), ("LB", "Turn round")]
    } else {
        [("R", "Sort"), ("F", "Turn round")]
    }
}
