//! Menus in the pixels of the game: drawn anew every frame, for mouse, keys and pad alike.

use godot::prelude::*;

use super::keys::Writing;
use super::shelves::{BAR, Region, Shelves};
use crate::logic::buttons::{Button, Buttons, key};
use crate::logic::tabs;
use crate::view::hud::{BONE, BRASS, DIM, EDGE, Face, GOLD, GREEN, Hud, INK, Op, PALE, PANEL, col};

#[derive(Default)]
pub struct Ui {
    /// Number of the thing that has the focus.
    pub focus: usize,
    rects: Vec<Rect2>,
    /// What the things are called, in the same order. (For the smoke run, which reads the screen.)
    pub names: Vec<String>,
    last: Vec<Rect2>,
    /// Which of them left and right change instead of leading away from them; in this picture and in the one before.
    slides: Vec<usize>,
    slid: Vec<usize>,
    mouse: Vector2,
    moved: bool,
    click: bool,
    held: bool,
    accept: bool,
    pub back: bool,
    pub other: bool,
    /// Giving something away: Y, or G.
    pub third: bool,
    go: (i32, i32),
    /// Which thing is being dragged.
    drag: Option<usize>,
    repeat: f32,
    dir: (i32, i32),
    /// A text field has the focus: letters are letters.
    pub writing: bool,
    /// The keyboard on the screen, and where in the line one writes.
    pub writing_on: Writing,
    /// So many tabs or pages on.
    pub pages: i32,
    /// This screen has just been opened, and nobody has moved in it yet.
    pub fresh: bool,
    /// The next order of the things looked at; the other way round.
    pub sort: bool,
    pub turn: bool,
    /// What can be scrolled, in this picture and in the one before.
    pub regions: Vec<Region>,
    pub regions_before: Vec<Region>,
    /// So many rows by the cross, or by the wheel.
    pub scrolled: Option<(&'static str, i32)>,
    pub wheeled: Option<(&'static str, i32)>,
    /// The bar at the side is being held; how far down, from 0 to 1.
    pub dragged: Option<(&'static str, f32)>,
    holds: Option<&'static str>,
    pub shelves: Shelves,
    /// Something was set that is to be kept.
    pub settings_changed: bool,
    pub sounds: Vec<&'static str>,
    pub t: f32,
    pub pad: bool,
    /// The mouse was moved last, not the focus.
    hand: bool,
    /// Tabs in which there is something new.
    pub news: Vec<crate::logic::tabs::Tab>,
}

pub struct Pen<'a> {
    pub ui: &'a mut Ui,
    pub hud: &'a Hud,
    pub o: Vec<Op>,
    pub w: f32,
    pub h: f32,
}

impl Ui {
    /// A new screen: nothing of the old one counts.
    pub fn reset(&mut self) {
        (self.focus, self.drag, self.writing) = (0, None, false);
        self.writing_on.reset();
        self.last.clear();
        self.rects.clear();
        self.slides.clear();
        self.regions.clear();
        // (The press that opened it neither chooses anything in it nor closes it again.)
        (self.accept, self.back, self.click) = (false, false, false);
        (self.other, self.third, self.sort, self.turn) = (false, false, false, false);
        self.go = (0, 0);
        (self.pages, self.fresh) = (0, true);
    }

    pub fn begin(&mut self, b: &Buttons, pixel: f32, dt: f32) {
        self.t += dt;
        self.pad = b.pad;
        self.last = std::mem::take(&mut self.rects);
        self.slid = std::mem::take(&mut self.slides);
        self.names.clear();
        self.regions_before = std::mem::take(&mut self.regions);
        (self.scrolled, self.wheeled) = (None, None);
        self.mouse = Vector2::new(b.mouse.0, b.mouse.1) / pixel;
        self.moved = b.mouse_moved;
        self.click = b.was(Button::Mouse(1));
        self.held = b.is(Button::Mouse(1));
        self.hand = (self.hand || self.moved) && !self.pad;
        if !self.held {
            self.drag = None;
        }
        let letters = !self.writing;
        let k = |c: i32| b.is(Button::Key(c)) || b.was(Button::Key(c));
        let l = |c: char| letters && k(c as i32);
        let on = |b: bool| i32::from(b);
        let p = |n: u8| b.is(Button::Pad(n)) || b.was(Button::Pad(n));
        let x = on(k(key::RIGHT) || l('D') || p(14) || b.is(Button::Axis(0, false)))
            - on(k(key::LEFT) || l('A') || p(13) || b.is(Button::Axis(0, true)));
        let y = on(k(key::DOWN) || l('S') || p(12) || b.is(Button::Axis(1, false)))
            - on(k(key::UP) || l('W') || p(11) || b.is(Button::Axis(1, true)));
        let dir = (x, y);
        self.go = (0, 0);
        if dir != self.dir {
            (self.dir, self.repeat) = (dir, 0.38);
            self.go = dir;
        } else if dir != (0, 0) {
            self.repeat -= dt;
            if self.repeat <= 0.0 {
                self.repeat = 0.09;
                self.go = dir;
            }
        }
        self.hand &= self.go == (0, 0);
        self.accept = b.was(Button::Key(key::ENTER))
            || letters && b.was(Button::Key(key::SPACE))
            || b.was(Button::Pad(0));
        self.back = b.was(Button::Key(key::ESCAPE)) || b.was(Button::Pad(1));
        self.other = b.was(Button::Pad(2))
            || b.was(Button::Key(key::SPECIAL | 8))
            || letters && b.was(Button::Key('X' as i32));
        self.third = b.was(Button::Pad(3)) || letters && b.was(Button::Key('G' as i32));
        // (Pressing the sticks: the shoulders turn the tabs.)
        self.sort = b.was(Button::Pad(8)) || letters && b.was(Button::Key('R' as i32));
        self.turn = b.was(Button::Pad(7)) || letters && b.was(Button::Key('F' as i32));
        self.pages = if letters { tabs::turns(b) } else { 0 };
        if self.writing_on.begin(b, self.go, dt) {
            // (Nothing of it is for what lies below.)
            if self.go != (0, 0) {
                self.sounds.push("ui/move");
            }
            (self.accept, self.back, self.click, self.moved) = (false, false, false, false);
            (self.other, self.third, self.sort, self.turn) = (false, false, false, false);
            (self.go, self.pages) = ((0, 0), 0);
            return;
        }
        self.wheel(b);
        if self.go.1 != 0 && self.scrolls() {
            // (The row below, or above, comes to where one is.)
            self.sounds.push("ui/move");
        } else if self.go != (0, 0) && !self.last.is_empty() {
            let before = self.focus;
            self.walk();
            if self.focus != before {
                self.sounds.push("ui/move");
            }
        }
    }

    /// The region with the focus, and which of its spots that is.
    fn region(&self) -> Option<(Region, usize)> {
        let of = |r: &Region| {
            Some((
                *r,
                self.focus.checked_sub(r.first).filter(|k| *k < r.count)?,
            ))
        };
        self.regions_before.iter().find_map(of)
    }

    pub fn in_region(&self) -> bool {
        self.region().is_some()
    }

    /// The focus is where somebody has led it by pad or keys. (Under a mouse it only passes by.)
    pub fn leads(&self) -> bool {
        !self.hand
    }

    /// To another thing of this picture that may not have been drawn yet: this press does not count for it as well.
    pub fn leads_on(&mut self, to: usize) {
        (self.focus, self.accept) = (to, false);
    }

    /// How many things that can have the focus there are so far.
    pub fn spots(&self) -> usize {
        self.rects.len()
    }

    /// At the edge of what can be scrolled it is that which moves, not the focus.
    fn scrolls(&mut self) -> bool {
        let Some((r, k)) = self.region() else {
            return false;
        };
        let last = (r.count.max(1) - 1) / r.cols;
        let way = match self.go.1 {
            1 if r.below && k / r.cols == last => 1,
            -1 if r.above && k / r.cols == 0 => -1,
            _ => return false,
        };
        self.scrolled = Some((r.name, way));
        true
    }

    /// The wheel moves what the pointer is on; whole pages go by keys and by the triggers.
    fn wheel(&mut self, b: &Buttons) {
        let by = i32::from(b.was(Button::Mouse(5))) - i32::from(b.was(Button::Mouse(4)));
        let m = self.mouse;
        let under = |r: &&Region| {
            let [x, y, w, h] = r.at;
            (x..x + w).contains(&m.x) && (y..y + h).contains(&m.y)
        };
        if by != 0 {
            let on = self.regions_before.iter().find(under);
            self.wheeled = on.map(|r| (r.name, by));
        }
        // The bar at the side, by the hand.
        let bar = |r: &&Region| {
            let [x, y, w, h] = r.at;
            (x + w - BAR..x + w + 2.0).contains(&m.x) && (y..y + h).contains(&m.y)
        };
        if self.click {
            self.holds = self.regions_before.iter().find(bar).map(|r| r.name);
        }
        self.holds = self.holds.filter(|_| self.held);
        let held = self
            .regions_before
            .iter()
            .find(|r| Some(r.name) == self.holds);
        self.dragged = held.map(|r| {
            let part =
                (r.at[3] * (r.count.div_ceil(r.cols)) as f32 / r.all.max(1) as f32).max(14.0);
            let room = (r.at[3] - part).max(1.0);
            (
                r.name,
                ((m.y - r.at[1] - part / 2.0) / room).clamp(0.0, 1.0),
            )
        });
        let on = |k: i32, a: u8| i32::from(b.was(Button::Key(k)) || b.was(Button::Axis(a, false)));
        let pages = on(key::PAGE_DOWN, 5) - on(key::PAGE_UP, 4);
        if pages != 0 {
            let with = self.region().map(|r| r.0);
            let r = with.or(self.regions_before.first().copied());
            self.scrolled = r.map(|r| (r.name, pages * (r.count.div_ceil(r.cols) as i32)));
        }
    }

    /// The nearest thing in the direction of the press. (Sideways steps are for sliders, too.)
    fn walk(&mut self) {
        self.focus = self.beyond(self.focus, self.go);
    }

    /// Where a press on the cross leads from there.
    fn beyond(&self, focus: usize, go: (i32, i32)) -> usize {
        Self::leads_to((&self.last, &self.slid), focus, go)
    }

    /// The same among these things, of which some are changed by left and right.
    pub(super) fn leads_to(
        (all, slid): (&[Rect2], &[usize]),
        focus: usize,
        go: (i32, i32),
    ) -> usize {
        let Some(from) = all.get(focus).copied() else {
            return 0;
        };
        if go.1 == 0 && slid.contains(&focus) {
            return focus;
        }
        let (dx, dy) = (go.0 as f32, go.1 as f32);
        let c = from.center();
        let others = all.iter().enumerate().filter(|(i, _)| *i != focus);
        let best = others.filter_map(|(i, r)| {
            let d = r.center() - c;
            let along = d.x * dx + d.y * dy;
            // Things in the same row are not above each other.
            let over = if dy != 0.0 {
                (d.x.abs() - (r.size.x + from.size.x) / 2.0).max(0.0)
            } else {
                (d.y.abs() - (r.size.y + from.size.y) / 2.0).max(0.0) * 6.0
            };
            let side = if dy != 0.0 { d.x.abs() } else { d.y.abs() };
            (along > 2.0).then_some((i, along + over * 2.5 + side * 0.3))
        });
        if let Some((i, _)) = best.min_by(|a, b| a.1.total_cmp(&b.1)) {
            return i;
        }
        if dx == 0.0 {
            // From the last to the first, and back.
            let edge = all.iter().enumerate();
            let far = edge.min_by(|a, b| (a.1.center().y * dy).total_cmp(&(b.1.center().y * dy)));
            if let Some((i, r)) = far
                && (r.center().y - c.y).abs() > 2.0
            {
                return i;
            }
        }
        focus
    }

    /// The first thing in the present picture to which no way leads by the cross alone, if there is one.
    pub fn lost(&self) -> Option<usize> {
        let (mut seen, mut i) = (vec![self.focus], 0);
        while let Some(at) = seen.get(i).copied() {
            for go in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let next = Self::leads_to((&self.rects, &self.slides), at, go);
                if !seen.contains(&next) {
                    seen.push(next);
                }
            }
            i += 1;
        }
        (0..self.rects.len()).find(|i| !seen.contains(i))
    }

    /// The first press on the shortest way to that thing by the cross alone; (0, 0): there. `None`: no way leads to it.
    pub fn way_to(&self, to: usize) -> Option<(i32, i32)> {
        if self.focus == to {
            return Some((0, 0));
        }
        let mut seen = vec![self.focus];
        let mut open = std::collections::VecDeque::from([(self.focus, None)]);
        while let Some((at, first)) = open.pop_front() {
            for go in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let next = self.beyond(at, go);
                let first = first.or(Some(go));
                if next == to {
                    return first;
                }
                if !seen.contains(&next) {
                    seen.push(next);
                    open.push_back((next, first));
                }
            }
        }
        None
    }
}

pub struct Hot {
    pub on: bool,
    pub hit: bool,
    pub index: usize,
}

impl Pen<'_> {
    pub fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        self.hud.fill(&mut self.o, x, y, w, h, col(c, a));
    }
    pub fn shade(&mut self, a: f32) {
        self.fill(0.0, 0.0, self.w, self.h, INK, a);
    }
    pub fn text(&mut self, f: Face, x: f32, y: f32, s: &str, c: u32) {
        self.hud
            .text(&mut self.o, f, x.round(), y.round(), s, col(c, 1.0), false);
    }
    pub fn centred(&mut self, f: Face, x: f32, y: f32, s: &str, c: u32) {
        self.hud
            .centred(&mut self.o, f, x.round(), y.round(), s, col(c, 1.0));
    }
    /// Plain letters twice as large, around this middle: for codes, in which every sign has to be told from every other.
    pub fn large(&mut self, mid: f32, y: f32, s: &str, c: u32) {
        let from = self.o.len();
        let x = mid - self.width(Face::Head, s);
        self.text(Face::Head, 0.0, 0.0, s, c);
        let at = Vector2::new(x.round(), y.round()) * self.hud.pixel_now();
        for o in &mut self.o[from..] {
            if let Op::Font(to, ..) = o {
                to.position = to.position * 2.0 + at;
                to.size *= 2.0;
            }
        }
    }
    pub fn width(&self, f: Face, s: &str) -> f32 {
        self.hud.width(f, s)
    }
    pub fn plate(&mut self, x: f32, y: f32, w: f32, h: f32, edge: u32) {
        self.hud.plate(
            &mut self.o,
            x.round(),
            y.round(),
            w.round(),
            h.round(),
            edge,
        );
    }
    /// A piece of the living picture around `mid`, so many times as large.
    pub fn picture(&mut self, x: f32, y: f32, w: f32, h: f32, mid: Vector2, zoom: f32) {
        let src = Vector2::new(w, h) / zoom;
        let to = Rect2::new(Vector2::new(x, y), Vector2::new(w, h));
        let from = Rect2::new((mid - src * 0.5).floor(), src);
        self.o.push(Op::Picture(self.hud.scaled(to), from));
    }
    pub fn icon(&mut self, n: &str, x: f32, y: f32) {
        self.hud.icon(&mut self.o, n, x, y, 1.0, col(0xffffff, 1.0));
    }
    /// The same, so many times as large.
    pub fn icon_of(&mut self, n: &str, x: f32, y: f32, zoom: f32) {
        let from = self.o.len();
        self.icon(n, x, y);
        for o in &mut self.o[from..] {
            if let Op::Icon(to, ..) = o {
                to.size *= zoom;
            }
        }
    }
    /// Text in lines of at most so many pixels. Returns the height.
    pub fn lines(&mut self, x: f32, y: f32, w: f32, s: &str, c: u32) -> f32 {
        self.lines_of((Face::Small, 11.0), (x, y, w), s, c)
    }

    /// The same in letters of this kind, with so much from line to line.
    pub fn lines_of(
        &mut self,
        (face, step): (Face, f32),
        (x, y, w): (f32, f32, f32),
        s: &str,
        c: u32,
    ) -> f32 {
        let mut at = y;
        let mut line = String::new();
        for word in s.split(' ') {
            let more = format!("{line}{}{word}", if line.is_empty() { "" } else { " " });
            if self.width(face, &more) > w && !line.is_empty() {
                self.text(face, x, at, &line, c);
                at += step;
                line = word.into();
            } else {
                line = more;
            }
        }
        self.text(face, x, at, &line, c);
        at + step - y
    }

    /// Something that can have the focus.
    pub fn spot(&mut self, x: f32, y: f32, w: f32, h: f32) -> Hot {
        let r = Rect2::new(Vector2::new(x, y), Vector2::new(w, h));
        let i = self.ui.rects.len();
        self.ui.rects.push(r);
        self.ui.names.push(String::new());
        let over = r.contains_point(self.ui.mouse) && !self.ui.pad;
        if over && self.ui.moved && self.ui.focus != i {
            self.ui.focus = i;
            self.ui.sounds.push("ui/move");
        }
        let on = self.ui.focus == i;
        let hit = on && self.ui.accept || over && self.ui.click;
        if hit {
            self.ui.focus = i;
        }
        Hot { on, hit, index: i }
    }

    pub fn button(&mut self, x: f32, y: f32, w: f32, s: &str) -> bool {
        self.button_if(x, y, w, s, true)
    }
    pub fn button_if(&mut self, x: f32, y: f32, w: f32, s: &str, can: bool) -> bool {
        let h = self.spot(x, y, w, 17.0);
        self.ui.names[h.index] = s.into();
        self.plate(x, y, w, 17.0, if h.on && can { GOLD } else { EDGE });
        if h.on && can {
            self.fill(x + 2.0, y + 2.0, w - 4.0, 13.0, BRASS, 0.55);
        }
        let c = match (can, h.on) {
            (false, _) => 0x4a5468,
            (_, true) => BONE,
            _ => PALE,
        };
        let tw = self.width(Face::Small, s);
        self.text(Face::Small, x + (w - tw) / 2.0, y + 11.0, s, c);
        if h.hit {
            self.ui
                .sounds
                .push(if can { "ui/confirm" } else { "ui/error" });
        }
        h.hit && can
    }

    /// A line of a list without a frame, for the title.
    pub fn entry(&mut self, x: f32, y: f32, s: &str) -> bool {
        let w = self.width(Face::Head, s);
        let h = self.spot(x - 8.0, y - 13.0, w + 16.0, 18.0);
        self.ui.names[h.index] = s.into();
        if h.on {
            self.fill(x - 10.0, y - 12.0, w + 20.0, 16.0, INK, 0.45);
            self.fill(x - 10.0, y - 12.0, 2.0, 16.0, GOLD, 1.0);
        }
        self.hud.text(
            &mut self.o,
            Face::Head,
            x,
            y,
            s,
            col(if h.on { BONE } else { DIM }, 1.0),
            true,
        );
        if h.hit {
            self.ui.sounds.push("ui/confirm");
        }
        h.hit
    }

    fn row(&mut self, x: f32, y: f32, w: f32, s: &str) -> Hot {
        let h = self.spot(x, y, w, 15.0);
        self.ui.names[h.index] = s.into();
        if h.on {
            self.fill(x, y, w, 15.0, BRASS, 0.35);
            self.fill(x, y, 2.0, 15.0, GOLD, 1.0);
        }
        self.text(
            Face::Small,
            x + 7.0,
            y + 10.0,
            s,
            if h.on { BONE } else { PALE },
        );
        h
    }

    pub fn tick(&mut self, x: f32, y: f32, w: f32, s: &str, v: &mut bool) -> bool {
        let h = self.row(x, y, w, s);
        let bx = x + w - 18.0;
        self.fill(bx, y + 3.0, 10.0, 10.0, EDGE, 1.0);
        self.fill(bx + 1.0, y + 4.0, 8.0, 8.0, PANEL, 1.0);
        if *v {
            self.fill(bx + 2.0, y + 5.0, 6.0, 6.0, GOLD, 1.0);
        }
        if h.hit {
            *v = !*v;
            self.ui.sounds.push("ui/confirm");
        }
        h.hit
    }

    /// 0 to 1, in steps of a twentieth.
    pub fn slider(&mut self, x: f32, y: f32, w: f32, s: &str, v: &mut f32) -> bool {
        let h = self.row(x, y, w, s);
        self.ui.slides.push(h.index);
        let (bx, bw) = (x + w - 132.0, 100.0);
        let old = *v;
        if h.hit && !self.ui.pad && self.ui.click {
            self.ui.drag = Some(h.index);
        }
        if self.ui.drag == Some(h.index) {
            *v = ((self.ui.mouse.x - bx) / bw).clamp(0.0, 1.0);
        } else if h.on && self.ui.go.0 != 0 {
            *v += 0.05 * self.ui.go.0 as f32;
        }
        *v = (v.clamp(0.0, 1.0) * 20.0).round() / 20.0;
        self.fill(bx, y + 6.0, bw, 4.0, EDGE, 1.0);
        self.fill(bx, y + 6.0, (bw * *v).round(), 4.0, GOLD, 1.0);
        self.fill(bx + (bw * *v).round() - 2.0, y + 3.0, 4.0, 10.0, BONE, 1.0);
        let n = format!("{:.0}", *v * 100.0);
        self.text(Face::Small, bx + bw + 8.0, y + 10.0, &n, DIM);
        old != *v
    }

    /// One of several words.
    pub fn choice(&mut self, x: f32, y: f32, w: f32, s: &str, all: &[&str], i: &mut usize) -> bool {
        let h = self.row(x, y, w, s);
        self.ui.slides.push(h.index);
        let n = all.len();
        let old = *i;
        if h.hit {
            *i = (*i + 1) % n;
            self.ui.sounds.push("ui/confirm");
        } else if h.on && self.ui.go.0 != 0 {
            *i = (*i + n).saturating_add_signed(self.ui.go.0 as isize) % n;
            self.ui.sounds.push("ui/move");
        }
        let t = all[(*i).min(n - 1)];
        let tw = self.width(Face::Small, t);
        self.text(Face::Small, x + w - 74.0 - tw / 2.0, y + 10.0, t, GOLD);
        if h.on {
            self.text(Face::Small, x + w - 128.0, y + 10.0, "<", DIM);
            self.text(Face::Small, x + w - 22.0, y + 10.0, ">", DIM);
        }
        old != *i
    }

    /// One of the pages of a screen. The open one is filled, the one with the focus has a bright frame.
    pub fn tab(&mut self, x: f32, y: f32, w: f32, s: &str, open: bool) -> bool {
        let h = self.spot(x, y, w, 18.0);
        self.ui.names[h.index] = s.into();
        self.plate(x, y, w, 18.0, if h.on { BONE } else { EDGE });
        if open {
            self.fill(x + 1.0, y + 1.0, w - 2.0, 16.0, BRASS, 0.75);
        }
        let c = if open || h.on { BONE } else { DIM };
        self.centred(Face::Small, x + w / 2.0, y + 12.0, s, c);
        if h.hit {
            self.ui.sounds.push("ui/confirm");
        }
        h.hit
    }

    /// The tabs of the window, between the two buttons that turn them. Not for the cross: they have buttons of their own, and the mouse.
    pub fn tabs(
        &mut self,
        (x, y, each): (f32, f32, f32),
        all: &[&str],
        open: usize,
    ) -> Option<usize> {
        let [back, on] = tabs::turn_names(self.ui.pad);
        let wide = |p: &Self, s: &str| p.width(Face::Small, s) + 8.0;
        // (As wide as with the pad, so that nothing moves when somebody takes the mouse.)
        let key = wide(self, "LB").max(wide(self, "RB"));
        let left = x + key - wide(self, back);
        self.hud.key(&mut self.o, left, y + 4.0, back);
        let from = x + key + 4.0;
        let mut chosen = None;
        for (i, s) in all.iter().enumerate() {
            let r = Rect2::new(
                Vector2::new(from + each * i as f32, y),
                Vector2::new(each - 2.0, 18.0),
            );
            let over = !self.ui.pad && r.contains_point(self.ui.mouse);
            if over && self.ui.click && i != open {
                chosen = Some(i);
            }
            let (x, w) = (r.position.x, r.size.x);
            let edge = if i == open { GOLD } else { EDGE };
            self.plate(x, y, w, 18.0, if over { BONE } else { edge });
            if i == open {
                self.fill(x + 2.0, y + 2.0, w - 4.0, 14.0, BRASS, 0.75);
            }
            let c = if i == open || over { BONE } else { DIM };
            self.centred(Face::Small, x + w / 2.0, y + 12.0, s, c);
            if self.ui.news.iter().any(|t| t.name() == *s) {
                self.fill(x + w - 8.0, y + 3.0, 5.0, 5.0, INK, 1.0);
                self.fill(x + w - 7.0, y + 4.0, 3.0, 3.0, GREEN, 1.0);
            }
        }
        self.hud.key(
            &mut self.o,
            from + each * all.len() as f32 + 2.0,
            y + 4.0,
            on,
        );
        chosen
    }

    /// Names of buttons and what they do, along the lower edge.
    pub fn hints(&mut self, all: &[(&str, &str)]) {
        let mut x = 12.0;
        let y = self.h - 18.0;
        for (k, s) in all {
            self.hud.key(&mut self.o, x, y, k);
            x += self.width(Face::Small, k) + 12.0;
            if s.is_empty() {
                // (Two buttons for one thing.)
                x -= 2.0;
                continue;
            }
            self.hud
                .text(&mut self.o, Face::Small, x, y + 8.0, s, col(DIM, 1.0), true);
            x += self.width(Face::Small, s) + 14.0;
        }
    }

    pub fn accept(&self) -> &'static str {
        if self.ui.pad { "A" } else { "Enter" }
    }
    pub fn back(&self) -> &'static str {
        if self.ui.pad { "B" } else { "Esc" }
    }

    pub fn title(&mut self, x: f32, y: f32, s: &str) {
        self.text(Face::Title, x, y, s, BONE);
        let w = self.width(Face::Title, s);
        self.fill(x, y + 5.0, w + 24.0, 1.0, BRASS, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::buttons::{Action, Bindings};

    /// B opens a window: it stays open until B is pressed again, and that press does nothing in the world. (E likewise.)
    #[test]
    fn the_press_that_opens_a_window_does_not_close_it() {
        let keys = Bindings::default();
        for b1 in [
            Button::Pad(1),
            Button::Pad(0),
            Button::Key('E' as i32),
            Button::Mouse(1),
        ] {
            for (dt, held) in [(0.004, 40), (0.016, 8), (0.05, 2), (0.4, 0)] {
                let (mut ui, mut b) = (Ui::default(), Buttons::default());
                // (As `Game` does it: the frame begins, the world is played, the window that opens is drawn at once.)
                b.down(b1);
                if held == 0 {
                    b.up(b1);
                }
                ui.begin(&b, 1.0, dt);
                for closes in [false, true] {
                    // It opens, or closes: `Game::go`.
                    ui.reset();
                    b.eat();
                    for f in 0..held + 3 {
                        let any = ui.back || ui.accept || ui.click || ui.other || ui.third;
                        assert!(!any, "{b1:?}, {dt} s, frame {f}, {closes}");
                        assert!(!b.holds(&keys, Action::Use) && !b.holds(&keys, Action::Attack));
                        b.next();
                        if f == held {
                            b.up(b1);
                        }
                        ui.begin(&b, 1.0, dt);
                    }
                    b.down(b1);
                    ui.begin(&b, 1.0, dt);
                    let closed = ui.back || ui.accept || ui.click;
                    assert!(closed || b1 == Button::Key('E' as i32));
                }
            }
        }
    }

    /// Left and right change a slider or a choice; they do not lead to the pages above it, which lie a little further to the side.
    #[test]
    fn sideways_steps_stay_on_what_they_change() {
        let at = |x: f32, y: f32, w: f32| Rect2::new(Vector2::new(x, y), Vector2::new(w, 15.0));
        let mut ui = Ui::default();
        let mut b = Buttons::default();
        for (focus, slides, to) in [(2, true, 2), (2, false, 1)] {
            ui.rects = vec![
                at(0.0, 0.0, 90.0),
                at(300.0, 0.0, 90.0),
                at(40.0, 30.0, 300.0),
            ];
            ui.slides = if slides { vec![2] } else { vec![] };
            ui.focus = focus;
            b.down(Button::Pad(14));
            ui.begin(&b, 1.0, 0.016);
            assert_eq!((ui.focus, ui.go), (to, (1, 0)));
            b.up(Button::Pad(14));
            b.next();
            ui.begin(&b, 1.0, 0.016);
        }
    }

    #[test]
    fn the_bar_at_the_side_follows_the_hand_until_it_is_let_go() {
        let (mut ui, mut b) = (Ui::default(), Buttons::default());
        let region = Region {
            name: "bag",
            first: 0,
            count: 56,
            cols: 8,
            all: 100,
            above: false,
            below: true,
            at: [10.0, 20.0, 200.0, 160.0],
        };
        let mut frame = |b: &mut Buttons| {
            ui.regions = vec![region];
            ui.begin(b, 2.0, 0.016);
            b.next();
            (ui.dragged, ui.wheeled)
        };
        // (In pixels of the window, of which one of ours is two.)
        let bar = |y: f32| (2.0 * 207.0, 2.0 * y);
        b.point(bar(21.0).0, bar(21.0).1);
        b.down(Button::Mouse(1));
        assert_eq!(frame(&mut b).0, Some(("bag", 0.0)));
        b.point(bar(100.0).0, bar(100.0).1);
        assert_eq!(frame(&mut b).0, Some(("bag", 0.5)));
        // Beside it, too, for as long as it is held.
        b.point(0.0, 2.0 * 400.0);
        assert_eq!(frame(&mut b).0, Some(("bag", 1.0)));
        b.up(Button::Mouse(1));
        assert_eq!(frame(&mut b).0, None);
        b.point(2.0 * 50.0, 2.0 * 50.0);
        b.down(Button::Mouse(5));
        assert_eq!(frame(&mut b).1, Some(("bag", 1)));
    }
}
