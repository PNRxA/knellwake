//! In which order the things of the bag and the stash stand, which of them are shown, and which one is chosen. There may be thousands:
//! what is known of a thing is looked up once, and only what has changed is looked at anew.

use std::cmp::Ordering;

use knell_protocol::Item;
use knell_sim::loot::{Described, describe};
use knell_sim::{Content, Hero, Slot, Stat};
use serde::{Deserialize, Serialize};

use super::bag;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    #[default]
    Newest,
    Rarity,
    Type,
    Level,
    Name,
    Price,
    Better,
}

pub const ORDERS: [By; 7] = [
    By::Newest,
    By::Rarity,
    By::Type,
    By::Level,
    By::Name,
    By::Price,
    By::Better,
];

/// The order, and whether it is the other way round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Sorting {
    pub by: By,
    pub turned: bool,
}

impl Sorting {
    /// In plain words, both ways.
    pub fn told(self) -> &'static str {
        match (self.by, self.turned) {
            (By::Newest, false) => "newest",
            (By::Newest, true) => "oldest",
            (By::Rarity, false) => "rarest",
            (By::Rarity, true) => "plainest",
            (By::Type, false) => "type",
            (By::Type, true) => "type, back",
            (By::Level, false) => "high level",
            (By::Level, true) => "low level",
            (By::Name, false) => "A to Z",
            (By::Name, true) => "Z to A",
            (By::Price, false) => "dearest",
            (By::Price, true) => "cheapest",
            (By::Better, false) => "better first",
            (By::Better, true) => "worse first",
        }
    }

    /// The next one, which begins the usual way round.
    pub fn next(self) -> Self {
        let i = ORDERS.iter().position(|b| *b == self.by).unwrap_or(0);
        Self {
            by: ORDERS[(i + 1) % ORDERS.len()],
            turned: false,
        }
    }
}

/// Only things for this place, only of this rarity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Filter {
    pub slot: Option<Slot>,
    pub rarity: Option<u8>,
}

#[derive(Debug, Clone)]
struct Known {
    name: String,
    /// Its place in `bag::SLOTS`; behind them what this version does not know.
    slot: usize,
    price: u32,
    better: f32,
}

#[derive(Debug, Default)]
pub struct Shelf {
    things: Vec<Item>,
    known: Vec<Known>,
    worn: Vec<Item>,
    fresh: Vec<bool>,
    how: (Sorting, Filter),
    /// What is not shown here, because it lies somewhere else. (By number; may be shorter.)
    hidden: Vec<bool>,
    /// The numbers of the things, in the order in which they stand.
    pub order: Vec<usize>,
    /// Which of these is chosen.
    pub at: usize,
    /// The first row that is seen.
    pub top: usize,
    opened: bool,
    /// Counts the changes of the things and of what is worn.
    pub version: u64,
    /// Whether there was anything to compare with.
    begun: bool,
}

/// How much better a thing makes this warden, all in all: parts of their power and of their health.
fn better(hero: &Hero, d: &Described, old: Option<&Described>) -> f32 {
    let part = |(s, v): (Stat, f32)| match s {
        Stat::Power => v / hero.stats.power.max(1.0),
        Stat::Health => v / hero.stats.hp.max(1.0),
        Stat::Leech => v / 20.0,
        Stat::Greed => v / 1000.0,
        Stat::Crit => v / 150.0,
        Stat::Bell | Stat::Throat => v / 300.0,
        _ => v / 100.0,
    };
    bag::compare(d, old).into_iter().map(part).sum()
}

impl Shelf {
    /// These are not shown.
    pub fn hide(&mut self, which: &[bool]) {
        if self.hidden != which {
            self.hidden = which.to_vec();
            // (Sorted anew at the next look.)
            self.opened = false;
        }
    }

    /// Looks at up to so many things that it does not know yet, while nobody looks at them. (Whatever is not in order is left for
    /// `update`.)
    pub fn look_ahead(&mut self, c: &Content, hero: &Hero, now: &[Item], most: usize) {
        let from = self.things.len();
        // (What stands before them is compared only at the beginning and the end: `update` looks at all of it.)
        let ends = self.things.first() == now.first()
            && self.things.last() == now[..from.min(now.len())].last();
        if from >= now.len() || from > 0 && !ends || self.begun && self.worn != hero.save.worn {
            return;
        }
        let worn = bag::SLOTS.map(|s| bag::worn(c, hero, s).and_then(|i| describe(&c.loot, &i)));
        if !self.begun {
            self.worn.clone_from(&hero.save.worn);
        }
        for i in &now[from..(from + most).min(now.len())] {
            self.known.push(Self::look(c, hero, &worn, i));
            self.fresh.push(self.begun);
            self.things.push(i.clone());
        }
        self.version += 1;
        self.opened = false;
    }

    /// Brings it up to date with what there is. Cheap if nothing has changed.
    pub fn update(&mut self, c: &Content, hero: &Hero, now: &[Item], how: (Sorting, Filter)) {
        let same = self.things == now;
        let dressed = self.worn != hero.save.worn;
        if same && self.how == how && !(dressed && how.0.by == By::Better) && self.opened {
            return;
        }
        let chosen = self.order.get(self.at).copied();
        let mut to = chosen;
        let worn = bag::SLOTS.map(|s| bag::worn(c, hero, s).and_then(|i| describe(&c.loot, &i)));
        if !same {
            // What stands before and behind the change is as it was.
            let old = self.things.len();
            let pairs = self.things.iter().zip(now);
            let head = pairs.take_while(|(a, b)| a == b).count();
            let rest = old.min(now.len()) - head;
            let back = self.things.iter().rev().zip(now.iter().rev());
            let tail = back.take(rest).take_while(|(a, b)| a == b).count();
            let new = &now[head..now.len() - tail];
            let look = |i: &Item| Self::look(c, hero, &worn, i);
            // (What one has just taken off, or what only changes its place, is nothing new.)
            let was: Vec<&Item> = self.things[head..old - tail]
                .iter()
                .chain(&self.worn)
                .collect();
            let opened = self.begun;
            let marks: Vec<bool> = new.iter().map(|i| opened && !was.contains(&i)).collect();
            to = chosen.and_then(|i| match i {
                i if i < head => Some(i),
                i if i >= old - tail => Some(i + now.len() - old),
                i => new
                    .iter()
                    .position(|n| *n == self.things[i])
                    .map(|k| head + k),
            });
            self.known.splice(head..old - tail, new.iter().map(look));
            self.fresh.splice(head..old - tail, marks);
            self.things.splice(head..old - tail, new.iter().cloned());
        }
        if dressed {
            for (k, i) in self.known.iter_mut().zip(&self.things) {
                *k = Self::look(c, hero, &worn, i);
            }
            self.worn.clone_from(&hero.save.worn);
        }
        if !same || dressed {
            self.version += 1;
        }
        (self.how, self.opened, self.begun) = (how, true, true);
        self.sort();
        // The same thing stays chosen, wherever it stands now; if it is gone, whatever stands there.
        let there = to.and_then(|i| self.order.iter().position(|o| *o == i));
        self.at = there
            .unwrap_or(self.at)
            .min(self.order.len().saturating_sub(1));
    }

    fn look(c: &Content, hero: &Hero, worn: &[Option<Described>; 6], i: &Item) -> Known {
        let price = hero.save.worth(c, i);
        let Some(d) = describe(&c.loot, i) else {
            return Known {
                name: String::new(),
                slot: bag::SLOTS.len(),
                price,
                better: f32::MIN,
            };
        };
        let slot = bag::SLOTS.iter().position(|s| *s == d.slot).unwrap_or(0);
        Known {
            slot,
            price,
            better: better(hero, &d, worn[slot].as_ref()),
            name: d.name,
        }
    }

    fn sort(&mut self) {
        let (sorting, filter) = self.how;
        let slot = filter
            .slot
            .and_then(|s| bag::SLOTS.iter().position(|x| *x == s));
        let shown = |i: &usize| {
            !self.hidden.get(*i).copied().unwrap_or(false)
                && slot.is_none_or(|s| self.known[*i].slot == s)
                && filter.rarity.is_none_or(|r| self.things[*i].rarity == r)
        };
        let mut order: Vec<usize> = (0..self.things.len()).filter(shown).collect();
        let (t, k) = (&self.things, &self.known);
        let way = |a: usize, b: usize| match sorting.by {
            By::Newest => b.cmp(&a),
            By::Rarity => t[b].rarity.cmp(&t[a].rarity),
            By::Type => k[a].slot.cmp(&k[b].slot),
            By::Level => t[b].level.cmp(&t[a].level),
            By::Name => k[a].name.cmp(&k[b].name),
            By::Price => k[b].price.cmp(&k[a].price),
            By::Better => k[b].better.total_cmp(&k[a].better),
        };
        // (Equal things: the newest first, whichever way the order goes, so that none of them jumps.)
        order.sort_unstable_by(|a, b| {
            let o = way(*a, *b);
            let o = if sorting.turned { o.reverse() } else { o };
            if o == Ordering::Equal { b.cmp(a) } else { o }
        });
        self.order = order;
    }

    /// How many of this rarity can go all at once, and for how much: as `bag::heap`, but nothing is looked up anew.
    pub fn heap(&self, rarity: u8, only: Option<Slot>, away: &[bool]) -> (usize, u32) {
        let only = only.and_then(|s| bag::SLOTS.iter().position(|x| *x == s));
        let charm = bag::SLOTS.iter().position(|s| *s == Slot::Charm);
        let all = self.things.iter().zip(&self.known).enumerate();
        let goes = all.filter(|(n, (i, k))| {
            let plain = i.rarity == rarity && i.relic == 0 && only.is_none_or(|s| s == k.slot);
            let known = k.slot < bag::SLOTS.len() && Some(k.slot) != charm;
            plain && known && !away.get(*n).copied().unwrap_or(false)
        });
        goes.fold((0, 0), |s, (_, (_, k))| (s.0 + 1, s.1 + k.price))
    }

    /// Whether this thing has come since one has looked last.
    pub fn is_new(&self, i: usize) -> bool {
        self.fresh.get(i).copied().unwrap_or(false)
    }

    /// It has been looked at.
    pub fn seen(&mut self, i: usize) {
        if let Some(f) = self.fresh.get_mut(i) {
            *f = false;
        }
    }

    /// All has been looked at; the next time one begins at the top again.
    pub fn all_seen(&mut self) {
        self.fresh.fill(false);
        (self.at, self.top) = (0, 0);
    }

    /// The numbers of the things that are seen in so many rows.
    pub fn page(&self, wide: usize, rows: usize) -> &[usize] {
        let from = (self.top * wide).min(self.order.len());
        &self.order[from..(from + wide * rows).min(self.order.len())]
    }

    /// Moves what is seen by so many rows.
    pub fn scroll(&mut self, by: i32, wide: usize, rows: usize) {
        let last = self.order.len().div_ceil(wide).saturating_sub(rows);
        self.top = self.top.saturating_add_signed(by as isize).min(last);
    }

    /// The chosen thing is in sight.
    pub fn show(&mut self, wide: usize, rows: usize) {
        let row = self.at / wide;
        self.top = self.top.clamp((row + 1).saturating_sub(rows), row);
        self.scroll(0, wide, rows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::Save;

    fn thing(base: u8, rarity: u8, level: u8) -> Item {
        Item {
            base,
            rarity,
            level,
            affixes: Default::default(),
            relic: 0,
        }
    }

    fn hero(pack: Vec<Item>) -> Hero {
        let c = Content::game().unwrap();
        let mut h = Hero::new(c, Save::default(), 1);
        h.save.pack = pack;
        h
    }

    fn sorted(h: &Hero, by: By, turned: bool) -> Vec<usize> {
        let mut s = Shelf::default();
        let how = (Sorting { by, turned }, Filter::default());
        s.update(h.content(), h, &h.save.pack, how);
        s.order
    }

    #[test]
    fn each_order_goes_both_ways_and_equal_things_stay_as_they_were() {
        // 0: gloves, 1: a sword, 2: the same gloves, 3: a kept hood, 4: a high sword, 5: unknown
        let h = hero(vec![
            thing(30, 0, 5),
            thing(1, 0, 3),
            thing(30, 0, 5),
            thing(10, 1, 2),
            thing(1, 0, 20),
            thing(99, 0, 1),
        ]);
        let of = |by| (sorted(&h, by, false), sorted(&h, by, true));
        let all = |a: [usize; 6], b: [usize; 6]| (a.to_vec(), b.to_vec());
        assert_eq!(of(By::Newest), all([5, 4, 3, 2, 1, 0], [0, 1, 2, 3, 4, 5]));
        assert_eq!(of(By::Rarity), all([3, 5, 4, 2, 1, 0], [5, 4, 2, 1, 0, 3]));
        assert_eq!(of(By::Type), all([4, 1, 3, 2, 0, 5], [5, 2, 0, 3, 4, 1]));
        assert_eq!(of(By::Level), all([4, 2, 0, 1, 3, 5], [5, 3, 1, 2, 0, 4]));
        // Rope Gloves, Sexton's Blade, Wool Hood; what has no name stands before them.
        assert_eq!(of(By::Name), all([5, 2, 0, 4, 1, 3], [3, 4, 1, 2, 0, 5]));
        let price = |i: usize| h.save.worth(h.content(), &h.save.pack[i]);
        for turned in [false, true] {
            let o = sorted(&h, By::Price, turned);
            let ok = |w: &[usize]| match price(w[0]).cmp(&price(w[1])) {
                Ordering::Equal => w[0] > w[1],
                o => (o == Ordering::Less) == turned,
            };
            assert!(o.windows(2).all(ok), "{o:?}");
        }
        let better = sorted(&h, By::Better, false);
        let place = |i: usize| better.iter().position(|x| *x == i).unwrap();
        assert!(place(4) < place(1) && place(2) + 1 == place(0) && place(5) == 5);
        assert_eq!(sorted(&h, By::Better, true)[0], 5);
    }

    #[test]
    fn every_order_has_its_words_and_the_button_goes_through_all_of_them() {
        let mut s = Sorting::default();
        let mut words = std::collections::BTreeSet::new();
        for _ in ORDERS {
            let round = Sorting { turned: true, ..s };
            assert!(words.insert(s.told()) && words.insert(round.told()));
            s = s.next();
        }
        assert_eq!(s, Sorting::default());
        let kept = serde_json::to_string(&Sorting {
            by: By::Better,
            turned: true,
        })
        .unwrap();
        assert_eq!(kept, r#"{"by":"better","turned":true}"#);
    }

    #[test]
    fn what_is_chosen_stays_chosen() {
        let mut h = hero((0..30).map(|i| thing(1, 0, 30 - i)).collect());
        let c = h.content().clone();
        let mut s = Shelf::default();
        let by = |by| (Sorting { by, turned: false }, Filter::default());
        s.update(&c, &h, &h.save.pack, by(By::Level));
        s.at = 12;
        s.update(&c, &h, &h.save.pack, by(By::Newest));
        assert_eq!((s.order[s.at], s.at), (12, 17));
        // Something before it is sold, something new comes.
        h.save.pack.remove(3);
        h.save.pack.push(thing(10, 2, 9));
        s.update(&c, &h, &h.save.pack, by(By::Newest));
        assert_eq!(h.save.pack[s.order[s.at]].level, 18);
        assert!(s.is_new(29) && (0..29).all(|i| !s.is_new(i)), "one is new");
        // It is sold itself: the next one takes its place, and nothing else moves.
        let (at, next) = (s.at, h.save.pack[s.order[s.at + 1]].clone());
        h.save.pack.remove(s.order[at]);
        s.update(&c, &h, &h.save.pack, by(By::Newest));
        assert_eq!((s.at, &h.save.pack[s.order[at]]), (at, &next));
        // What is put on changes places with what was worn, which is no news.
        assert!(bag::put_on(&mut h, 0) && bag::put_on(&mut h, 0));
        s.update(&c, &h, &h.save.pack, by(By::Newest));
        assert_eq!((0..h.save.pack.len()).filter(|i| s.is_new(*i)).count(), 1);
        for r in 0..5 {
            let all = bag::heap(&h, r, None);
            let gold = all.iter().map(|i| h.save.worth(&c, &h.save.pack[*i])).sum();
            assert_eq!(
                s.heap(r, None, &[]),
                (all.len(), gold),
                "the same as is sold"
            );
        }
        // Only gloves: none; and nothing breaks.
        let gloves = Filter {
            slot: Some(Slot::Gloves),
            rarity: None,
        };
        s.update(&c, &h, &h.save.pack, (Sorting::default(), gloves));
        assert!(s.order.is_empty() && s.at == 0 && s.page(6, 4).is_empty());
    }

    #[test]
    fn what_was_looked_at_ahead_is_as_if_it_had_been_looked_at_now() {
        let mut h = hero((0..100).map(|i| thing(1, i % 3, i)).collect());
        let c = h.content().clone();
        let (mut ahead, mut now) = (Shelf::default(), Shelf::default());
        for _ in 0..3 {
            ahead.look_ahead(&c, &h, &h.save.pack, 30);
        }
        assert_eq!(ahead.things.len(), 90);
        let how = (
            Sorting {
                by: By::Better,
                turned: false,
            },
            Filter::default(),
        );
        for _ in 0..2 {
            ahead.update(&c, &h, &h.save.pack, how);
            now.update(&c, &h, &h.save.pack, how);
            assert_eq!((&ahead.order, &ahead.fresh), (&now.order, &now.fresh));
            // Something new comes, and is known before the bag is opened.
            h.save.pack.push(thing(10, 2, 9));
            ahead.look_ahead(&c, &h, &h.save.pack, 30);
            assert!(ahead.is_new(100));
        }
    }

    #[test]
    fn one_sees_a_few_rows_of_many() {
        let h = hero((0..5000).map(|i| thing(1, 0, (i % 30) as u8)).collect());
        let mut s = Shelf::default();
        s.update(h.content(), &h, &h.save.pack, Default::default());
        assert_eq!(s.page(6, 4).len(), 24);
        s.scroll(9999, 6, 4);
        assert_eq!((s.top, s.page(6, 4).last()), (830, Some(&0)));
        s.at = 60;
        s.show(6, 4);
        assert_eq!(s.top, 10);
        s.at = 0;
        s.show(6, 4);
        assert_eq!(s.top, 0);
    }
    #[test]
    fn thousands_of_things_cost_little() {
        let c = Content::game().unwrap();
        let mut rng = knell_sim::geom::Rng::new(7);
        let many = |n: usize, rng: &mut knell_sim::geom::Rng| -> Vec<Item> {
            let one = |i| knell_sim::loot::roll(&c.loot, 9, (i % 4, 1.0), rng);
            (0..n).filter_map(one).collect()
        };
        let mut h = hero(many(5000, &mut rng));
        let mut s = Shelf::default();
        let time = std::time::Instant::now;
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
        for by in ORDERS {
            let how = (Sorting { by, turned: false }, Filter::default());
            let t = time();
            s.update(&c, &h, &h.save.pack, how);
            let open = ms(t);
            let t = time();
            s.update(&c, &h, &h.save.pack, how);
            let still = ms(t);
            h.save.pack.extend(many(1, &mut rng));
            let t = time();
            s.update(&c, &h, &h.save.pack, how);
            let more = ms(t);
            println!(
                "{by:?}: sorted in {open:.2} ms, a frame {still:.3} ms, one more {more:.2} ms"
            );
            // (Far above what it takes, for slow machines: this is about not growing with the square.)
            assert!(open < 400.0 && still < 20.0 && more < 200.0);
        }
    }
}
