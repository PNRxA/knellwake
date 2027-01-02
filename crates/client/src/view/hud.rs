//! Text and gauges over the picture, drawn on the same pixel grid as the world: one unit is one low-resolution pixel, at every window size.
//! Bitmap fonts: `small` (made here), `head` (Jersey 10) and `title` (Jacquard 12), both OFL.

use std::collections::HashMap;

use godot::classes::{CanvasLayer, INode2D, ImageTexture, Node2D, ViewportTexture, canvas_item};
use godot::obj::NewAlloc;
use godot::prelude::*;
use serde::Deserialize;

use super::assets::{GEN, json, texture};
use super::{Id, View};

type V3 = Vector3;

pub const INK: u32 = 0x06060e;
pub const PANEL: u32 = 0x0c0e1b;
pub const EDGE: u32 = 0x39455e;
pub const DIM: u32 = 0x74828f;
pub const PALE: u32 = 0xd6d7c6;
pub const BONE: u32 = 0xf6ecca;
pub const GOLD: u32 = 0xf9bb48;
pub const BRASS: u32 = 0x9a4719;
pub const RED: u32 = 0xc9242e;
pub const HOT: u32 = 0xff9168;
pub const GREEN: u32 = 0x92f4a4;
/// The wardens' cloaks.
pub const CLOAKS: [u32; 4] = [0xc9242e, 0xf9bb48, 0x8fc4e8, 0xdac79e];

/// The same, light enough for small numbers.
pub const STRIKES: [u32; 4] = [0xff6f7c, 0xf9bb48, 0x9fd4f4, 0xf6ecca];

/// The colour of a cloak as words over the floor have it.
fn light(c: u32) -> u32 {
    let i = CLOAKS.iter().position(|x| *x == c);
    i.map_or(c, |i| STRIKES[i])
}

pub fn col(c: u32, a: f32) -> Color {
    let f = |s: u32| ((c >> s) & 255) as f32 / 255.0;
    Color::from_rgba(f(16), f(8), f(0), a)
}

#[derive(Deserialize)]
struct Font {
    asc: i32,
    line: i32,
    /// x y w h offset advance; the grown copy for outlines lies one pixel to the right of the glyph
    g: HashMap<String, [i32; 6]>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    Small,
    Head,
    Title,
}

pub enum Op {
    Fill(Rect2, Color),
    Font(Rect2, Rect2, Color),
    Icon(Rect2, Rect2, Color),
    Picture(Rect2, Rect2),
    Chart(Rect2, Rect2),
    /// Of those in `talk::PORTRAITS`: to here, from there.
    Portrait(usize, Rect2, Rect2),
}

/// Seconds that a task is explained after each change.
const TOLD: f32 = 7.0;

/// Seconds until something can be used again, never less than a tenth: at none it is ready.
fn seconds(left: f32) -> String {
    if left >= 9.95 {
        format!("{left:.0}")
    } else {
        format!("{:.1}", left.max(0.1))
    }
}

/// The node that draws. Everything is set by `Hud`.
#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct KnellCanvas {
    ops: Vec<Op>,
    font: Option<Gd<ImageTexture>>,
    icons: Option<Gd<ImageTexture>>,
    picture: Option<Gd<ViewportTexture>>,
    chart: Option<Gd<ImageTexture>>,
    portraits: Vec<Gd<ImageTexture>>,
    base: Base<Node2D>,
}
#[godot_api]
impl INode2D for KnellCanvas {
    fn draw(&mut self) {
        let ops = std::mem::take(&mut self.ops);
        let (font, icons, pic) = (self.font.clone(), self.icons.clone(), self.picture.clone());
        let (chart, portraits) = (self.chart.clone(), self.portraits.clone());
        let mut b = self.base_mut();
        for o in ops {
            match o {
                Op::Fill(r, c) => b.draw_rect(r, c),
                Op::Font(d, s, c) => {
                    if let Some(t) = &font {
                        b.draw_texture_rect_region_ex(t, d, s).modulate(c).done();
                    }
                }
                Op::Icon(d, s, c) => {
                    if let Some(t) = &icons {
                        b.draw_texture_rect_region_ex(t, d, s).modulate(c).done();
                    }
                }
                Op::Picture(d, s) => {
                    if let Some(t) = &pic {
                        b.draw_texture_rect_region(t, d, s);
                    }
                }
                Op::Chart(d, s) => {
                    if let Some(t) = &chart {
                        b.draw_texture_rect_region(t, d, s);
                    }
                }
                Op::Portrait(i, d, s) => {
                    if let Some(t) = portraits.get(i) {
                        b.draw_texture_rect_region(t, d, s);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Slot {
    pub icon: &'static str,
    /// 0 ready .. 1 just used
    pub cool: f32,
    /// Seconds left.
    pub secs: f32,
    /// What the button is called.
    pub key: String,
    /// It does something else meanwhile: a ribbon is pulled open.
    pub again: bool,
    /// It counts already for something that wants several different ones in a row.
    pub counts: bool,
}

/// A friend, or their place.
#[derive(Clone, Debug)]
pub struct Mate {
    pub name: String,
    pub level: u8,
    pub cloak: u8,
    pub health: f32,
    pub down: bool,
    /// In another area, or not heard of yet.
    pub away: bool,
    pub bowl: bool,
}

/// A word in the world, at a place.
#[derive(Clone, Debug)]
pub struct Label {
    pub at: V3,
    /// Several lines stand below each other, the last one at the place.
    pub text: String,
    pub color: u32,
    /// Below the text: 0 to 1.
    pub bar: Option<f32>,
    pub plate: bool,
}

pub struct Tip {
    pub name: String,
    pub kind: String,
    /// colour of the name: 0 plain, 1 rare, 2 brimming
    pub tier: u8,
    pub lines: Vec<(String, bool)>,
    pub flavour: String,
    pub at: Vector2,
}
impl Tip {
    pub fn sample() -> Self {
        Self {
            name: "Sexton's Lament".into(),
            kind: "Two-handed blade".into(),
            tier: 1,
            lines: vec![
                ("38-52 damage".into(), false),
                ("+14% stagger".into(), true),
                ("+9 to the bowl from each heavy blow".into(), true),
                ("Killing a shield bearer fills the bowl".into(), true),
            ],
            flavour: "It was made to cut ropes.".into(),
            at: Vector2::new(400.0, 60.0),
        }
    }
}

struct Number {
    p: V3,
    text: String,
    tier: u8,
    t: f32,
    drift: f32,
    color: u32,
}

pub struct Hud {
    pub health: f32,
    /// 0..1; full = the bowl can be emptied
    pub pour: f32,
    /// Health and its most, as numbers.
    pub hp: (i32, i32),
    pub slots: Vec<Slot>,
    pub bowl_key: String,
    pub flask: Option<super::hud_flask::Shown>,
    pub mates: Vec<Mate>,
    pub labels: Vec<Label>,
    /// Somebody or something beyond the edge of the picture: place, colour, name.
    pub arrows: Vec<(V3, u32, String)>,
    /// The present step of what is followed.
    pub lead: Option<super::signpost::Lead>,
    /// Where its arrow was drawn last, and when: it slides from place to place.
    pub(super) led: std::cell::Cell<Option<((f32, f32), f32)>>,
    /// How much of the upper right corner the small map takes.
    pub map: (f32, f32),
    /// Lines that come and go at the side: text, colour, seconds since.
    pub news: Vec<(String, u32, f32)>,
    /// Large words in the middle: text, line below, seconds since.
    pub banner: Option<(String, String, f32)>,
    /// What one can do here.
    pub prompt: Option<(String, String)>,
    /// The picture and the colour of the thing it speaks of.
    pub prompt_of: Option<(String, u32)>,
    /// Something to do nearby: its name, what to do, how far it is (0 to 1).
    pub task: Option<(String, String, f32)>,
    /// Level, and the part of the way to the next.
    pub level: (u8, f32),
    /// 0 to 1: red at the edges.
    pub alarm: f32,
    pub armour: f32,
    /// Size of a pixel here, 0: the same as the world's.
    pub pixel: i32,
    /// Drawn last, over everything: the menus.
    pub over: Vec<Op>,
    /// What the task said last, and seconds since that changed.
    task_was: String,
    task_since: f32,
    /// 0 to 1: how far the picture has gone dark, between two maps.
    pub dark: f32,
    /// Whether the gauges are drawn at all.
    pub gauges: bool,
    /// figure, name, health
    pub boss: Option<(Id, String, f32)>,
    /// introduction card: figure, name, line, seconds since it appeared
    pub card: Option<(Id, String, String, f32)>,
    /// what somebody says now
    pub talk: Option<super::talk::Talk>,
    /// figure under the cursor: name and health
    pub plate: Option<(Id, String, f32)>,
    pub tip: Option<Tip>,
    pub kills: u32,
    fonts: HashMap<String, Font>,
    icons: HashMap<String, [f32; 4]>,
    canvas: Gd<KnellCanvas>,
    layer: Gd<CanvasLayer>,
    numbers: Vec<Number>,
    shown_health: f32,
    t: f32,
    k: f32,
    on: bool,
}

/// From one line of a label to the next.
const LINE: f32 = 12.0;

/// Names on the same spot stand above each other, and what belongs to one of them stays together: how high the last of so many lines
/// stands that are at most `wide` and want to be at `(x, y)`.
fn above(taken: &mut Vec<Rect2>, (x, y): (f32, f32), wide: f32, lines: usize, below: f32) -> f32 {
    let high = 9.0 + LINE * (lines.max(1) - 1) as f32;
    let size = Vector2::new(wide, high + below);
    let place = |y: f32| Rect2::new(Vector2::new(x - wide / 2.0, y - high), size);
    let mut y = y;
    // (Each time above another one of them, and never down again. Those that only touch are free: else it would stop at the first.)
    for _ in 0..taken.len() {
        let Some(t) = taken
            .iter()
            .find(|t| t.intersects_exclude_borders(place(y)))
        else {
            break;
        };
        y = t.position.y - below;
    }
    taken.push(place(y));
    y
}

/// How much of the upper edge the small map takes, with a little air.
const MAP: f32 = 104.0 + 8.0 + 10.0;

/// What there is to do, in lines that leave the small map free in a window so wide.
fn task_lines(wide: &dyn Fn(&str) -> f32, what: &str, w: f32) -> Vec<String> {
    let most = (w - 2.0 * MAP - 20.0).max(120.0);
    let mut lines = vec![String::new()];
    for word in what.split_whitespace() {
        let last = lines.last_mut().expect("never empty");
        let more = format!("{last}{}{word}", if last.is_empty() { "" } else { " " });
        if last.is_empty() || wide(&more) <= most {
            *last = more;
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

impl Hud {
    pub fn new(parent: &Gd<Node>, view: &View) -> Result<Self, String> {
        let mut layer = CanvasLayer::new_alloc();
        layer.set_layer(1);
        parent.clone().add_child(&layer);
        let mut canvas = KnellCanvas::new_alloc();
        canvas.set_texture_filter(canvas_item::TextureFilter::NEAREST);
        {
            let mut c = canvas.bind_mut();
            c.font = Some(texture(&format!("{GEN}tex/font.kpng")));
            c.icons = Some(texture(&format!("{GEN}tex/icons.kpng")));
            c.picture = view.picture();
            let one = |who| texture(&format!("{GEN}portrait/{who}.kpng"));
            c.portraits = super::talk::PORTRAITS.into_iter().map(one).collect();
        }
        layer.add_child(&canvas);
        let icons: HashMap<String, [f32; 4]> = json(&format!("{GEN}icons.json"))?;
        Ok(Self {
            health: 1.0,
            pour: 0.0,
            hp: (100, 100),
            slots: Vec::new(),
            bowl_key: "Q".into(),
            flask: None,
            mates: Vec::new(),
            labels: Vec::new(),
            arrows: Vec::new(),
            lead: None,
            led: std::cell::Cell::default(),
            map: (0.0, 0.0),
            news: Vec::new(),
            banner: None,
            prompt: None,
            prompt_of: None,
            task: None,
            level: (1, 0.0),
            alarm: 0.0,
            armour: 0.0,
            pixel: 0,
            over: Vec::new(),
            task_was: String::new(),
            task_since: 0.0,
            dark: 0.0,
            gauges: true,
            boss: None,
            card: None,
            talk: None,
            plate: None,
            tip: None,
            kills: 0,
            fonts: json(&format!("{GEN}font.json"))?,
            icons,
            canvas,
            layer,
            numbers: vec![],
            shown_health: 1.0,
            t: 0.0,
            k: 1.0,
            on: true,
        })
    }
    pub(super) fn time(&self) -> f32 {
        self.t
    }
    /// The map of the area: three bytes for each pixel.
    pub fn set_chart(&mut self, w: usize, h: usize, rgb: &[u8]) {
        use godot::classes::{Image, image::Format};
        let rgb = PackedByteArray::from(rgb);
        let img = Image::create_from_data(w as i32, h as i32, false, Format::RGB8, &rgb);
        let Some(img) = img else { return };
        let mut c = self.canvas.bind_mut();
        match &mut c.chart {
            Some(t) if t.get_width() == w as i32 && t.get_height() == h as i32 => t.update(&img),
            t => *t = ImageTexture::create_from_image(&img),
        }
    }
    /// A part of it: to here, from there, in its own pixels.
    pub fn chart(&self, o: &mut Vec<Op>, to: Rect2, from: Rect2) {
        o.push(Op::Chart(self.scaled(to), from));
    }
    pub fn visible(&mut self, on: bool) {
        self.on = on;
        self.layer.set_visible(on);
    }
    /// A number that jumps off a blow. tier 1 = heavy, 2 = on you.
    pub fn number(&mut self, p: V3, text: &str, tier: u8) {
        let color = [BONE, GOLD, HOT][usize::from(tier.min(2))];
        self.number_in(p, text, tier, color);
    }
    /// The same in the colour of whoever struck.
    pub fn number_in(&mut self, p: V3, text: &str, tier: u8, color: u32) {
        let drift = ((self.numbers.len() * 37) % 11) as f32 / 5.0 - 1.0;
        // What hits the same body within a moment is one sum, not a stack.
        let same =
            |n: &&mut Number| n.t < 0.5 && n.color == color && (n.p - p).length() < 0.5 && tier < 2;
        if let (Some(n), Ok(more)) = (self.numbers.iter_mut().find(same), text.parse::<u32>())
            && let Ok(sum) = n.text.parse::<u32>()
        {
            n.text = (sum + more).to_string();
            n.tier = n.tier.max(tier);
            return;
        }
        // Two at the same place stand above each other.
        let mut p = p;
        while self
            .numbers
            .iter()
            .any(|n| n.t < 0.35 && (n.p - p).length() < 0.3)
        {
            p.y += 0.34;
        }
        self.numbers.push(Number {
            p,
            text: text.into(),
            tier,
            t: 0.0,
            drift,
            color,
        });
    }

    fn face(&self, f: Face) -> &Font {
        &self.fonts[match f {
            Face::Small => "small",
            Face::Head => "head",
            Face::Title => "title",
        }]
    }
    pub fn width(&self, f: Face, s: &str) -> f32 {
        let f = self.face(f);
        let mut b = [0u8; 4];
        s.chars()
            .map(|c| f.g.get(&*c.encode_utf8(&mut b)).map_or(4, |g| g[5]))
            .sum::<i32>() as f32
    }

    pub fn fill(&self, o: &mut Vec<Op>, x: f32, y: f32, w: f32, h: f32, c: Color) {
        o.push(Op::Fill(
            Rect2::new(Vector2::new(x, y) * self.k, Vector2::new(w, h) * self.k),
            c,
        ));
    }
    /// y is the line the letters stand on.
    pub fn text(&self, o: &mut Vec<Op>, f: Face, x: f32, y: f32, s: &str, c: Color, outline: bool) {
        let font = self.face(f);
        for pass in 0..2 {
            if pass == 0 && !outline {
                continue;
            }
            let mut at = x;
            let mut b = [0u8; 4];
            for ch in s.chars() {
                let Some(g) = font.g.get(&*ch.encode_utf8(&mut b)) else {
                    at += 4.0;
                    continue;
                };
                let size = Vector2::new(g[2] as f32, g[3] as f32);
                let shift = if pass == 0 { g[2] + 1 } else { 0 };
                let src = Rect2::new(Vector2::new((g[0] + shift) as f32, g[1] as f32), size);
                let dst = Vector2::new(at + g[4] as f32, y - font.asc as f32 - 1.0);
                let c = if pass == 0 { col(INK, c.a) } else { c };
                o.push(Op::Font(Rect2::new(dst * self.k, size * self.k), src, c));
                at += g[5] as f32;
            }
        }
    }
    pub fn centred(&self, o: &mut Vec<Op>, f: Face, x: f32, y: f32, s: &str, c: Color) {
        let w = self.width(f, s);
        self.text(o, f, (x - w / 2.0).round(), y, s, c, true);
    }
    /// part: how much of the icon from the bottom, 1 = all
    pub fn has_icon(&self, n: &str) -> bool {
        self.icons.contains_key(n)
    }
    pub fn icon(&self, o: &mut Vec<Op>, n: &str, x: f32, y: f32, part: f32, c: Color) {
        if let Some(i) = self.icons.get(n) {
            let cut = (i[3] * (1.0 - part)).round();
            let size = Vector2::new(i[2], i[3] - cut);
            o.push(Op::Icon(
                Rect2::new(Vector2::new(x, y + cut) * self.k, size * self.k),
                Rect2::new(Vector2::new(i[0], i[1] + cut), size),
                c,
            ));
        }
    }

    /// Dark plate with a one-pixel frame and cut corners.
    pub fn plate(&self, o: &mut Vec<Op>, x: f32, y: f32, w: f32, h: f32, edge: u32) {
        self.fill(o, x + 1.0, y, w - 2.0, h, col(INK, 1.0));
        self.fill(o, x, y + 1.0, w, h - 2.0, col(INK, 1.0));
        self.fill(o, x + 1.0, y + 1.0, w - 2.0, h - 2.0, col(edge, 1.0));
        self.fill(o, x + 2.0, y + 2.0, w - 4.0, h - 4.0, col(PANEL, 1.0));
        for (cx, cy) in [
            (x + 1.0, y + 1.0),
            (x + w - 2.0, y + 1.0),
            (x + 1.0, y + h - 2.0),
            (x + w - 2.0, y + h - 2.0),
        ] {
            self.fill(o, cx, cy, 1.0, 1.0, col(INK, 1.0));
        }
    }

    pub fn advance(&mut self, view: &View, dt: f32) {
        // (Numbers that run down are no news.)
        let now = self.task.as_ref().map_or(String::new(), |t| {
            let words = |s: &str| {
                s.chars()
                    .filter(|c| !c.is_ascii_digit())
                    .collect::<String>()
            };
            t.0.clone() + &words(&t.1)
        });
        self.task_since += dt;
        if now != self.task_was {
            (self.task_was, self.task_since) = (now, 0.0);
        }
        self.t += dt;
        if !self.on {
            self.numbers.clear();
            return;
        }
        let whole = view.window();
        self.k = self.pixel_in(view);
        let (w, h) = ((whole.x / self.k).floor(), (whole.y / self.k).floor());
        let mut o = Vec::new();
        let mut taken: Vec<Rect2> = Vec::new();
        for l in &self.labels {
            let p = view.to_window(l.at) / self.k;
            let lines: Vec<_> = l.text.split('\n').collect();
            let wide = |s: &&str| self.width(Face::Small, s);
            let lw = lines.iter().map(wide).fold(0.0, f32::max) + 6.0;
            let below = if l.bar.is_some() { 10.0 } else { 3.0 };
            let x = p.x.round();
            let y = above(&mut taken, (x, p.y.round()), lw, lines.len(), below);
            for (i, text) in lines.iter().enumerate() {
                let y = y - LINE * (lines.len() - 1 - i) as f32;
                if l.plate {
                    let tw = self.width(Face::Small, text) + 8.0;
                    let left = (x - tw / 2.0).round();
                    self.fill(&mut o, left, y - 9.0, tw, LINE, col(INK, 0.72));
                    self.fill(&mut o, left, y + 2.0, tw, 1.0, col(l.color, 0.8));
                }
                self.centred(&mut o, Face::Small, x, y, text, col(light(l.color), 1.0));
            }
            if let Some(b) = l.bar {
                self.fill(&mut o, x - 17.0, y + 3.0, 34.0, 4.0, col(INK, 1.0));
                let bw = (32.0 * b.clamp(0.0, 1.0)).round();
                self.fill(&mut o, x - 16.0, y + 4.0, bw, 2.0, col(l.color, 1.0));
            }
        }
        self.shown_health += (self.health - self.shown_health) * (1.0 - (-6.0 * dt).exp());
        // numbers over the heads, under everything else
        for n in &mut self.numbers {
            n.t += dt;
        }
        self.numbers.retain(|n| n.t < 0.85);
        for n in &self.numbers {
            let p = view.to_window(n.p) / self.k;
            let up = 16.0 * (1.0 - (1.0 - (n.t / 0.5).min(1.0)).powi(3));
            let c = n.color;
            let a = if n.t > 0.62 && (self.t * 24.0) as i32 % 2 == 0 {
                0.0
            } else {
                1.0
            };
            let f = if n.tier == 0 { Face::Small } else { Face::Head };
            self.centred(
                &mut o,
                f,
                (p.x + n.drift * 9.0 * n.t).round(),
                (p.y - up).round(),
                &n.text,
                col(c, a),
            );
        }
        if let Some((id, name, hp)) = &self.plate
            && let Some(f) = view.figure(*id)
        {
            let p = view.to_window(f.shown.origin + V3::new(0.0, 2.15 * f.scale(), 0.0)) / self.k;
            let (x, y) = (p.x.round(), p.y.round());
            self.centred(&mut o, Face::Small, x, y, name, col(PALE, 1.0));
            self.fill(&mut o, x - 17.0, y + 3.0, 34.0, 4.0, col(INK, 1.0));
            self.fill(
                &mut o,
                x - 16.0,
                y + 4.0,
                (32.0 * hp).round(),
                2.0,
                col(RED, 1.0),
            );
        }
        if self.gauges {
            self.edges(&mut o, w, h);
            self.pointers(&mut o, view, w, h);
            self.candle(&mut o, h);
            self.bowl_and_skills(&mut o, w, h);
            self.friends(&mut o);
            self.words(&mut o, w, h);
        }
        if let Some((_, name, hp)) = self.boss.as_ref().filter(|_| self.card.is_none()) {
            let bw = 260.0;
            let x = ((w - bw) / 2.0).round();
            self.centred(&mut o, Face::Title, w / 2.0, 20.0, name, col(BONE, 1.0));
            self.plate(&mut o, x - 3.0, 25.0, bw + 6.0, 9.0, BRASS);
            let f = (bw * hp).round();
            self.fill(&mut o, x, 28.0, f, 3.0, col(RED, 1.0));
            self.fill(&mut o, x, 28.0, f, 1.0, col(HOT, 1.0));
            self.fill(&mut o, x + bw / 2.0, 26.0, 1.0, 7.0, col(BRASS, 1.0));
            if self.armour > 0.0 {
                let a = (bw * self.armour).round();
                self.fill(&mut o, x, 31.0, a, 1.0, col(0xa1aba7, 1.0));
            }
        }
        if let Some((id, name, line, t)) = &self.card {
            self.introduce(&mut o, view, *id, name, line, *t, w, h);
        }
        if let Some(s) = &mut self.talk {
            s.t += dt;
        }
        if let Some(s) = &self.talk {
            self.say(&mut o, view, s, w, h);
        }
        if let Some(t) = &self.tip {
            self.tooltip(&mut o, t);
        }
        o.append(&mut self.over);
        if self.dark > 0.0 {
            self.fill(&mut o, 0.0, 0.0, w, h, col(0x07080b, self.dark));
        }
        let mut c = self.canvas.bind_mut();
        c.ops = o;
        drop(c);
        self.canvas.queue_redraw();
    }

    /// Little life left: the picture closes in from the sides. Steady, not flashing.
    fn edges(&self, o: &mut Vec<Op>, w: f32, h: f32) {
        if self.alarm <= 0.02 {
            return;
        }
        for i in 0..6 {
            let a = self.alarm * 0.30 * (1.0 - i as f32 / 6.0);
            let (d, t) = (i as f32 * 5.0, 5.0);
            let c = col(0x7a0f1c, a);
            self.fill(o, 0.0, d, w, t, c);
            self.fill(o, 0.0, h - d - t, w, t, c);
            self.fill(o, d, 0.0, t, h, c);
            self.fill(o, w - d - t, 0.0, t, h, c);
        }
    }

    /// Arrows at the edge towards whatever is outside of the picture.
    fn pointers(&self, o: &mut Vec<Op>, view: &View, w: f32, h: f32) {
        let mut boxes = self.boxes(w, h);
        for (at, c, name) in &self.arrows {
            let p = view.to_window(*at) / self.k;
            let (l, t, r, b) = (20.0, 30.0, w - 20.0, h - 52.0);
            if p.x > l && p.x < r && p.y > t && p.y < b {
                continue;
            }
            let mid = Vector2::new(w / 2.0, h / 2.0);
            let d = p - mid;
            let k = ((r - mid.x) / d.x.abs().max(0.01)).min((b - mid.y) / d.y.abs().max(0.01));
            let q = mid + d * k.min(1.0);
            let way = d.normalized_or_zero();
            let side = way.orthogonal();
            for i in 0..7 {
                let i = i as f32;
                let half = i * 0.75;
                for j in [-1.0f32, 0.0, 1.0] {
                    let s = (q - way * i + side * (half * j)).round();
                    self.fill(o, s.x - 1.0, s.y - 1.0, 3.0, 3.0, col(INK, 1.0));
                }
            }
            for i in 0..7 {
                let i = i as f32;
                let half = i * 0.75;
                for j in -2..=2 {
                    let s = (q - way * i + side * (half * j as f32 / 2.0)).round();
                    self.fill(o, s.x, s.y, 1.0, 1.0, col(*c, 1.0));
                }
            }
            let at = q - way * 16.0;
            let wide = self.width(Face::Small, name) / 2.0;
            boxes.push((at.x - wide, at.y - 6.0, at.x + wide, at.y + 6.0));
            boxes.push((q.x - 6.0, q.y - 6.0, q.x + 6.0, q.y + 6.0));
            self.centred(
                o,
                Face::Small,
                at.x.round(),
                at.y.round() + 3.0,
                name,
                col(light(*c), 1.0),
            );
        }
        if let Some(l) = &self.lead {
            self.signpost(o, view, l, (w, h), &boxes, self.t);
        }
    }

    /// What is written or drawn at the edges just now: nothing else goes there.
    fn boxes(&self, w: f32, h: f32) -> Vec<(f32, f32, f32, f32)> {
        let n = self.slots.len() as f32;
        let wide = |s: &str| self.width(Face::Small, s);
        let mid = |half: f32, t: f32, b: f32| (w / 2.0 - half, t, w / 2.0 + half, b);
        let mut all = vec![
            (0.0, h - 42.0, 144.0, h),
            mid(n * 13.0 + 20.0, h - 42.0, h),
            (w - self.map.0, 0.0, w, self.map.1),
        ];
        if !self.mates.is_empty() {
            all.push((0.0, 0.0, 140.0, 12.0 + 25.0 * self.mates.len() as f32));
        }
        let mut under = 0.0;
        if let Some((name, what, _)) = &self.task {
            let lines = task_lines(&wide, what, w);
            let told = self.task_since < TOLD;
            let lines = if told { &lines[..] } else { &[] };
            let half = lines.iter().map(|l| wide(l)).fold(120.0, f32::max);
            under = 34.0 + 12.0 * lines.len() as f32;
            all.push(mid(half.max(wide(name)) / 2.0 + 10.0, 0.0, under));
        }
        if let Some((key, what)) = &self.prompt {
            all.push(mid(
                (wide(key) + wide(what)) / 2.0 + 24.0,
                h - 72.0,
                h - 42.0,
            ));
        }
        if let Some((s, line, _)) = &self.banner {
            let half = self.width(Face::Title, s).max(wide(line)) / 2.0 + 14.0;
            let y = (h * 0.15).round().max(under + 20.0);
            all.push(mid(half, y - 15.0, y + 26.0));
        }
        for (i, (s, _, _)) in self.news.iter().rev().take(7).enumerate() {
            let y = h - 60.0 - 12.0 * i as f32;
            all.push((w - 14.0 - wide(s), y - 9.0, w, y + 3.0));
        }
        all
    }

    fn friends(&self, o: &mut Vec<Op>) {
        for (i, m) in self.mates.iter().enumerate() {
            let (x, y) = (12.0, 12.0 + 25.0 * i as f32);
            let c = CLOAKS[usize::from(m.cloak & 3)];
            self.plate(o, x, y, 104.0, 21.0, if m.down { RED } else { EDGE });
            self.fill(o, x + 3.0, y + 3.0, 3.0, 15.0, col(c, 1.0));
            let ink = if m.away { DIM } else { BONE };
            self.text(
                o,
                Face::Small,
                x + 9.0,
                y + 10.0,
                &m.name,
                col(ink, 1.0),
                false,
            );
            let right = if m.down {
                "down!".to_string()
            } else if m.away {
                "far away".to_string()
            } else {
                format!("Lv {}", m.level)
            };
            let rw = self.width(Face::Small, &right);
            let rc = if m.down { HOT } else { DIM };
            self.text(
                o,
                Face::Small,
                x + 100.0 - rw,
                y + 10.0,
                &right,
                col(rc, 1.0),
                false,
            );
            self.fill(o, x + 9.0, y + 13.0, 91.0, 4.0, col(INK, 1.0));
            let hp = (89.0 * m.health.clamp(0.0, 1.0)).round();
            if !m.away {
                self.fill(o, x + 10.0, y + 14.0, hp, 2.0, col(RED, 1.0));
            }
            if m.bowl {
                self.icon(o, "bowl_small", x + 108.0, y + 2.0, 1.0, col(0xffffff, 1.0));
            }
        }
    }

    fn words(&self, o: &mut Vec<Op>, w: f32, h: f32) {
        // (They wait until nobody talks any more.)
        let shown = if self.talk.is_some() { 0 } else { 7 };
        for (i, (s, c, t)) in self.news.iter().rev().take(shown).enumerate() {
            let a = ((6.0 - t) / 1.0).clamp(0.0, 1.0);
            let x = w - 12.0 - self.width(Face::Small, s);
            let y = h - 60.0 - 12.0 * i as f32;
            self.text(o, Face::Small, x, y, s, col(*c, a), true);
        }
        // (How far down what stands above in the middle reaches.)
        let mut under = 0.0f32;
        if let Some((name, what, part)) = &self.task {
            // After a few seconds without a change only the name and how far it is.
            let a = (TOLD - self.task_since).clamp(0.0, 1.0);
            // (In as many lines as it needs beside the small map.)
            let lines = task_lines(&|s| self.width(Face::Small, s), what, w);
            let lines = if a > 0.0 { &lines[..] } else { &[] };
            let wide = lines.iter().map(|l| self.width(Face::Small, l));
            let wide = wide.fold(120.0f32, f32::max);
            let all = wide.max(self.width(Face::Small, name)) + 20.0;
            let x = ((w - all) / 2.0).round();
            let bar = 24.0 + 12.0 * lines.len() as f32 + lines.len().min(1) as f32;
            self.fill(o, x, 8.0, all, bar + 1.0, col(INK, 0.4 + 0.26 * a));
            self.centred(o, Face::Small, w / 2.0, 19.0, name, col(GOLD, 1.0));
            for (i, l) in lines.iter().enumerate() {
                let y = 31.0 + 12.0 * i as f32;
                self.centred(o, Face::Small, w / 2.0, y, l, col(PALE, a));
            }
            under = 8.0 + bar + 1.0;
            let (bx, bw) = ((w / 2.0 - 60.0).round(), 120.0);
            self.fill(o, bx, bar, bw, 4.0, col(EDGE, 1.0));
            self.fill(
                o,
                bx,
                bar,
                (bw * part.clamp(0.0, 1.0)).round(),
                4.0,
                col(GOLD, 1.0),
            );
        }
        if let Some((key, what)) = &self.prompt {
            let kw = self.width(Face::Small, key) + 8.0;
            // (A thing on the ground: what it is, and how rare.)
            let icon = self.prompt_of.as_ref();
            let kw = kw + if icon.is_some() { 24.0 } else { 0.0 };
            let all = kw + 5.0 + self.width(Face::Small, what);
            let (x, y) = (((w - all) / 2.0).round(), h - 62.0);
            if let Some((n, c)) = icon {
                let side = x + kw - 22.0;
                self.plate(o, side - 1.0, y - 7.0, 23.0, 23.0, *c);
                self.icon(o, n, side, y - 6.0, 1.0, col(0xffffff, 1.0));
            }
            self.fill(o, x - 6.0, y - 4.0, all + 12.0, 19.0, col(INK, 0.6));
            self.key(o, x, y, key);
            self.text(
                o,
                Face::Small,
                x + kw + 5.0,
                y + 8.0,
                what,
                col(icon.map_or(PALE, |i| i.1), 1.0),
                true,
            );
        }
        if let Some((s, line, t)) = self.banner.as_ref().filter(|_| self.card.is_none()) {
            let a = (t / 0.35).min(1.0).min((4.2 - t) / 0.7).clamp(0.0, 1.0);
            // (Below what there is to do, if that is told just now.)
            let y = (h * 0.15).round().max(under + 20.0);
            // (On a ground of its own: it has to be read on pale stubble, too.)
            let wide = self
                .width(Face::Title, s)
                .max(self.width(Face::Small, line))
                + 28.0;
            let left = ((w - wide) / 2.0).round();
            self.fill(o, left, y - 15.0, wide, 41.0, col(INK, 0.62 * a));
            self.centred(o, Face::Title, w / 2.0, y, s, col(BONE, a));
            let tw = (self.width(Face::Title, s) + 30.0) * (t / 0.8).min(1.0);
            self.fill(
                o,
                ((w - tw) / 2.0).round(),
                y + 6.0,
                tw.round(),
                1.0,
                col(BRASS, a),
            );
            self.centred(o, Face::Small, w / 2.0, y + 19.0, line, col(PALE, a));
        }
    }
    /// A button's name in a frame.
    pub fn key(&self, o: &mut Vec<Op>, x: f32, y: f32, name: &str) {
        let w = self.width(Face::Small, name) + 8.0;
        self.plate(o, x, y - 1.0, w, 13.0, EDGE);
        self.text(
            o,
            Face::Small,
            x + 4.0,
            y + 8.0,
            name,
            col(BONE, 1.0),
            false,
        );
    }
    pub fn pixel_now(&self) -> f32 {
        self.k
    }
    /// Width and height of the picture in the pixels used here.
    /// So many pixels of the window one of ours is.
    pub fn scale(&self) -> f32 {
        self.k
    }
    pub fn room(&self, view: &View) -> (f32, f32) {
        let (all, u) = (view.window(), self.pixel_in(view));
        ((all.x / u).floor(), (all.y / u).floor())
    }
    fn pixel_in(&self, view: &View) -> f32 {
        if self.pixel > 0 {
            self.pixel as f32
        } else {
            view.plain() as f32
        }
    }

    /// Health is a candle that burns down.
    fn candle(&self, o: &mut Vec<Op>, h: f32) {
        let (x, y, full) = (14.0, h - 26.0, 118.0);
        let len = (full * self.shown_health.clamp(0.0, 1.0)).round();
        self.fill(o, x - 4.0, y - 1.0, full + 9.0, 12.0, col(INK, 0.55));
        self.fill(o, x - 5.0, y + 10.0, full + 12.0, 3.0, col(INK, 1.0));
        self.fill(o, x - 4.0, y + 10.0, full + 10.0, 1.0, col(GOLD, 1.0));
        self.fill(o, x - 4.0, y + 11.0, full + 10.0, 1.0, col(BRASS, 1.0));
        for q in 1..4 {
            self.fill(
                o,
                x + (full / 4.0 * q as f32).round(),
                y + 9.0,
                1.0,
                4.0,
                col(BRASS, 1.0),
            );
        }
        if len > 6.0 {
            self.icon(o, "wax_l", x, y, 1.0, col(0xffffff, 1.0));
            let i = self.icons["wax"];
            o.push(Op::Icon(
                Rect2::new(
                    Vector2::new(x + 6.0, y) * self.k,
                    Vector2::new(len - 9.0, 10.0) * self.k,
                ),
                Rect2::new(Vector2::new(i[0], i[1]), Vector2::new(1.0, 10.0)),
                col(0xffffff, 1.0),
            ));
            // old drips
            for d in [21.0, 34.0, 59.0, 83.0, 104.0] {
                if d < len - 6.0 {
                    self.fill(o, x + d, y + 9.0, 2.0, 2.0 + d % 3.0, col(0xdac79e, 1.0));
                }
            }
            self.icon(o, "wax_r", x + len - 3.0, y, 1.0, col(0xffffff, 1.0));
        }
        let f = (self.t * 10.0) as usize % 4;
        self.icon(
            o,
            &format!("flame{f}"),
            x + len + 1.0,
            y - 2.0,
            1.0,
            col(0xffffff, 1.0),
        );
        let s = self.hp.0.to_string();
        self.text(o, Face::Small, x, y - 4.0, &s, col(BONE, 1.0), true);
        let w = self.width(Face::Small, &s);
        self.text(
            o,
            Face::Small,
            x + w + 2.0,
            y - 4.0,
            &format!("/ {}", self.hp.1),
            col(DIM, 1.0),
            true,
        );
        let lv = format!("Lv {}", self.level.0);
        let lx = x + full - self.width(Face::Small, &lv);
        self.text(o, Face::Small, lx, y - 4.0, &lv, col(GOLD, 1.0), true);
        // the way to the next level: a thin line under the candle
        self.fill(o, x - 4.0, y + 15.0, full + 10.0, 3.0, col(INK, 1.0));
        let part = ((full + 8.0) * self.level.1.clamp(0.0, 1.0)).round();
        self.fill(o, x - 3.0, y + 16.0, part, 1.0, col(GOLD, 1.0));
    }

    fn bowl_and_skills(&self, o: &mut Vec<Op>, w: f32, h: f32) {
        let n = self.slots.len() as f32;
        let x0 = (w / 2.0 - n * 13.0 - 16.0).round();
        let y = h - 34.0;
        self.flask(o, x0 - 36.0, y);
        for (i, s) in self.slots.iter().enumerate() {
            let x = x0 + 26.0 * i as f32;
            let ready = s.cool <= 0.0;
            let edge = match (s.again, ready) {
                (true, _) => GOLD,
                (_, true) => EDGE,
                _ => 0x1a2038,
            };
            self.plate(o, x, y, 24.0, 24.0, edge);
            self.icon(
                o,
                s.icon,
                x + 2.0,
                y + 2.0,
                1.0,
                col(if ready { 0xffffff } else { 0x707890 }, 1.0),
            );
            if !ready {
                let c = (20.0 * s.cool).ceil();
                self.fill(o, x + 2.0, y + 2.0, 20.0, c, col(INK, 0.72));
                self.fill(o, x + 2.0, y + 1.0 + c, 20.0, 1.0, col(EDGE, 1.0));
                // (On a ground of its own: a line of the picture beside it was read as a minus.)
                let left = seconds(s.secs);
                let wide = self.width(Face::Small, &left) + 4.0;
                let from = (x + 12.0 - wide / 2.0).round().max(x + 2.0);
                self.fill(o, from, y + 7.0, wide.min(20.0), 11.0, col(INK, 1.0));
                self.centred(o, Face::Small, x + 12.0, y + 16.0, &left, col(PALE, 1.0));
            }
            if s.counts {
                self.fill(o, x + 8.0, y - 5.0, 8.0, 3.0, col(INK, 1.0));
                self.fill(o, x + 9.0, y - 4.0, 6.0, 1.0, col(GOLD, 1.0));
            }
            self.centred(o, Face::Small, x + 12.0, y + 32.0, &s.key, col(DIM, 1.0));
        }
        // the bowl fills
        let x = x0 + 26.0 * n + 6.0;
        let full = self.pour >= 0.995;
        let name = if full {
            format!("bowl_over{}", (self.t * 3.0) as usize % 2)
        } else {
            format!("bowl{}", (self.pour.clamp(0.0, 1.0) * 8.0) as usize)
        };
        self.icon(o, &name, x, y - 5.0, 1.0, col(0xffffff, 1.0));
        let c = if full { GOLD } else { DIM };
        self.centred(
            o,
            Face::Small,
            x + 16.0,
            y + 32.0,
            &if full {
                format!("{}  Pour!", self.bowl_key)
            } else {
                self.bowl_key.clone()
            },
            col(c, 1.0),
        );
    }

    /// From the pixels of the interface to those of the window.
    pub fn scaled(&self, r: Rect2) -> Rect2 {
        Rect2::new(r.position * self.k, r.size * self.k)
    }
    /// The boss looks at you: a strip of the living picture, three times as large, beside its name.
    #[allow(clippy::too_many_arguments)]
    fn introduce(
        &self,
        o: &mut Vec<Op>,
        view: &View,
        id: Id,
        name: &str,
        line: &str,
        t: f32,
        w: f32,
        h: f32,
    ) {
        let Some(f) = view.figure(id) else { return };
        // (reduced flash: a quarter of the picture must not go dark at once)
        let still = view.opts.reduced_flash;
        let (up, down) = if still { (0.7, 0.6) } else { (0.22, 0.2) };
        let open = (t / up).min(1.0) * ((3.0 - t) / down).clamp(0.0, 1.0);
        let open = if still {
            open
        } else {
            1.0 - (1.0 - open) * (1.0 - open)
        };
        let bh = (82.0 * open).round();
        if bh < 4.0 {
            return;
        }
        let y = (h * 0.70 - bh / 2.0).round();
        self.fill(o, 0.0, y - 2.0, w, bh + 4.0, col(INK, 1.0));
        self.fill(o, 0.0, y - 1.0, w, 1.0, col(BRASS, 1.0));
        self.fill(o, 0.0, y + bh, w, 1.0, col(BRASS, 1.0));
        let head =
            view.to_picture(f.bone(super::clips::Bone::Head).origin + V3::new(0.0, 0.02, 0.0));
        let (pw, zoom) = (252.0, 3.0);
        let src = Vector2::new(pw / zoom, bh / zoom);
        // Never beyond the edge of the picture, however far up they stand: there is nothing there but stripes.
        let all = view.picture_size() - src;
        let at = (head - src * 0.5).floor();
        let at = Vector2::new(at.x.clamp(0.0, all.x), at.y.clamp(0.0, all.y));
        o.push(Op::Picture(
            Rect2::new(
                Vector2::new(40.0, y) * self.k,
                Vector2::new(pw, bh) * self.k,
            ),
            Rect2::new(at, src),
        ));
        self.fill(o, 39.0, y, 1.0, bh, col(BRASS, 1.0));
        self.fill(o, 40.0 + pw, y, 1.0, bh, col(BRASS, 1.0));
        if open >= 1.0 {
            let x = 40.0 + pw + 18.0;
            let slide = (12.0 * (1.0 - ((t - up) / 0.3).clamp(0.0, 1.0)).powi(2)).round();
            self.text(
                o,
                Face::Title,
                x + slide,
                y + 42.0,
                name,
                col(BONE, 1.0),
                false,
            );
            let tw = self.width(Face::Title, name);
            self.fill(
                o,
                x,
                y + 49.0,
                (tw * ((t - up - 0.08) / 0.4).clamp(0.0, 1.0)).round(),
                1.0,
                col(BRASS, 1.0),
            );
            if t > up + 0.38 {
                self.text(o, Face::Small, x, y + 62.0, line, col(DIM, 1.0), false);
            }
        }
    }

    /// Lines no wider than this.
    pub fn wrap(&self, f: Face, s: &str, wide: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in s.split_whitespace() {
            let last = lines.last_mut().expect("never empty");
            let longer = if last.is_empty() {
                word.to_owned()
            } else {
                format!("{last} {word}")
            };
            if last.is_empty() || self.width(f, &longer) <= wide {
                *last = longer;
            } else {
                lines.push(word.to_owned());
            }
        }
        lines
    }

    pub fn tooltip(&self, o: &mut Vec<Op>, t: &Tip) {
        let c = [PALE, GOLD, GREEN][usize::from(t.tier.min(2))];
        let mut w = self
            .width(Face::Head, &t.name)
            .max(self.width(Face::Small, &t.flavour));
        for (l, _) in &t.lines {
            w = w.max(self.width(Face::Small, l) + 8.0);
        }
        let w = (w + 44.0).ceil();
        let h = 48.0 + 12.0 * t.lines.len() as f32 + 18.0;
        let (x, y) = (t.at.x.round(), t.at.y.round());
        self.plate(
            o,
            x,
            y,
            w,
            h,
            [EDGE, BRASS, 0x0f8564][usize::from(t.tier.min(2))],
        );
        self.fill(o, x + 2.0, y + 2.0, w - 4.0, 34.0, col(0x111529, 1.0));
        self.text(
            o,
            Face::Head,
            x + 9.0,
            y + 18.0,
            &t.name,
            col(c, 1.0),
            false,
        );
        self.text(
            o,
            Face::Small,
            x + 9.0,
            y + 30.0,
            &t.kind,
            col(DIM, 1.0),
            false,
        );
        self.icon(o, "item", x + w - 27.0, y + 4.0, 1.0, col(0xffffff, 1.0));
        self.fill(o, x + 2.0, y + 36.0, w - 4.0, 1.0, col(BRASS, 1.0));
        let mut ly = y + 50.0;
        for (l, bonus) in &t.lines {
            if *bonus {
                self.text(
                    o,
                    Face::Small,
                    x + 9.0,
                    ly,
                    "\u{25c6}",
                    col(GOLD, 1.0),
                    false,
                );
                self.text(o, Face::Small, x + 18.0, ly, l, col(0xa1aba7, 1.0), false);
            } else {
                self.text(o, Face::Small, x + 9.0, ly, l, col(PALE, 1.0), false);
            }
            ly += 12.0;
        }
        self.fill(o, x + 9.0, ly - 5.0, w - 18.0, 1.0, col(EDGE, 1.0));
        self.text(
            o,
            Face::Small,
            x + 9.0,
            ly + 7.0,
            &t.flavour,
            col(0x816b67, 1.0),
            false,
        );
    }
    pub fn line_height(&self, f: Face) -> i32 {
        self.face(f).line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_have_every_letter_the_game_needs() {
        let p = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../godot/assets/gen/font.json"
        );
        let f: HashMap<String, Font> = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
        for (n, f) in &f {
            for c in ('A'..='Z')
                .chain('a'..='z')
                .chain('0'..='9')
                .chain(" .,:;!?'\"-+()%/".chars())
            {
                assert!(f.g.contains_key(&c.to_string()), "{n} has no {c:?}");
            }
        }
    }
}

#[cfg(test)]
mod cooldown {
    #[test]
    fn a_cooldown_is_never_below_zero() {
        for (left, words) in [
            (-3.0, "0.1"),
            (-0.0, "0.1"),
            (0.3, "0.3"),
            (9.94, "9.9"),
            (9.96, "10"),
            (12.4, "12"),
        ] {
            assert_eq!(super::seconds(left), words);
        }
    }
}

#[cfg(test)]
mod upper_edge {
    use super::*;

    #[test]
    fn what_there_is_to_do_leaves_the_small_map_free() {
        let all = include_str!("../../../../godot/assets/gen/font.json");
        let all: serde_json::Value = serde_json::from_str(all).unwrap();
        let one = |c: char| all["small"]["g"][c.to_string().as_str()][5].as_f64();
        let wide = |s: &str| s.chars().map(|c| one(c).unwrap_or(4.0) as f32).sum();
        let c = knell_sim::Content::everything().unwrap();
        for e in c.areas.iter().flat_map(|a| &a.def.events) {
            let what = format!("{}. 88:88 left", c.words(&e.text));
            for w in [480.0, 640.0, 960.0] {
                let lines = task_lines(&wide, &what, w);
                let long = lines.iter().map(|l| wide(l)).fold(0.0, f32::max);
                assert!((w + long) / 2.0 + 10.0 <= w - MAP + 1.0, "{what} at {w}");
                assert!(lines.len() < 5, "{what} at {w}: {lines:?}");
            }
        }
    }
}

#[cfg(test)]
mod labels {
    use super::*;

    #[test]
    fn what_is_said_stays_together_and_what_else_stands_there_goes_above_it() {
        // (Wherever they want to be: the camera and the size of the letters only change how far they are from each other.)
        for apart in 0..80 {
            let mut taken = Vec::new();
            let all = [(3, 3.0), (2, 3.0), (1, 10.0), (4, 3.0), (1, 3.0)];
            for (i, (lines, below)) in all.into_iter().enumerate() {
                let want = 300.0 - (i * apart) as f32 / 4.0;
                let y = above(&mut taken, (100.0, want.round()), 90.0, lines, below);
                assert!(y <= want.round(), "never down");
                let r = taken[i];
                assert_eq!(r.position.y, y - 9.0 - LINE * (lines - 1) as f32);
                assert_eq!(r.end().y, y + below);
            }
            for (i, a) in taken.iter().enumerate() {
                assert!(
                    !taken[..i].iter().any(|b| b.intersects_exclude_borders(*a)),
                    "{apart}"
                );
            }
        }
        // Who stands beside them stays where they are; and there may be many.
        let mut taken = Vec::new();
        above(&mut taken, (100.0, 300.0), 90.0, 3, 3.0);
        assert_eq!(above(&mut taken, (200.0, 300.0), 90.0, 3, 3.0), 300.0);
        for _ in 0..20 {
            above(&mut taken, (100.0, 300.0), 90.0, 1, 3.0);
        }
        assert_eq!(taken.last().unwrap().end().y, 303.0 - 36.0 - 19.0 * LINE);
    }
}
