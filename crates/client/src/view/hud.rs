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

const INK: u32 = 0x06060e;
const PANEL: u32 = 0x0c0e1b;
const EDGE: u32 = 0x39455e;
const DIM: u32 = 0x74828f;
const PALE: u32 = 0xd6d7c6;
const BONE: u32 = 0xf6ecca;
const GOLD: u32 = 0xf9bb48;
const BRASS: u32 = 0x9a4719;
const RED: u32 = 0xc9242e;
const HOT: u32 = 0xff9168;
const GREEN: u32 = 0x92f4a4;

fn col(c: u32, a: f32) -> Color {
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

enum Op {
    Fill(Rect2, Color),
    Font(Rect2, Rect2, Color),
    Icon(Rect2, Rect2, Color),
    Picture(Rect2, Rect2),
}

/// The node that draws. Everything is set by `Hud`.
#[derive(GodotClass)]
#[class(init, base = Node2D)]
pub struct KnellCanvas {
    ops: Vec<Op>,
    font: Option<Gd<ImageTexture>>,
    icons: Option<Gd<ImageTexture>>,
    picture: Option<Gd<ViewportTexture>>,
    base: Base<Node2D>,
}
#[godot_api]
impl INode2D for KnellCanvas {
    fn draw(&mut self) {
        let ops = std::mem::take(&mut self.ops);
        let (font, icons, pic) = (self.font.clone(), self.icons.clone(), self.picture.clone());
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
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub icon: &'static str,
    /// 0 ready .. 1 just used
    pub cool: f32,
}

pub struct Tip {
    pub name: String,
    pub kind: String,
    /// colour of the name: 0 plain, 1 rare, 2 of the bells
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
                ("+9 Toll from each heavy blow".into(), true),
                ("Killing a shield bearer rings the bell".into(), true),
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
}

pub struct Hud {
    pub health: f32,
    /// 0..1; full = the bell can be rung
    pub toll: f32,
    pub slots: [Slot; 5],
    /// figure, name, health
    pub boss: Option<(Id, String, f32)>,
    /// introduction card: figure, name, line, seconds since it appeared
    pub card: Option<(Id, String, String, f32)>,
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
        }
        layer.add_child(&canvas);
        let icons: HashMap<String, [f32; 4]> = json(&format!("{GEN}icons.json"))?;
        Ok(Self {
            health: 1.0,
            toll: 0.0,
            slots: [Slot {
                icon: "slash",
                cool: 0.0,
            }; 5],
            boss: None,
            card: None,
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
    pub fn visible(&mut self, on: bool) {
        self.on = on;
        self.layer.set_visible(on);
    }
    /// A number that jumps off a blow. tier 1 = heavy, 2 = on you.
    pub fn number(&mut self, p: V3, text: &str, tier: u8) {
        let drift = ((self.numbers.len() * 37) % 11) as f32 / 5.0 - 1.0;
        self.numbers.push(Number {
            p,
            text: text.into(),
            tier,
            t: 0.0,
            drift,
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

    fn fill(&self, o: &mut Vec<Op>, x: f32, y: f32, w: f32, h: f32, c: Color) {
        o.push(Op::Fill(
            Rect2::new(Vector2::new(x, y) * self.k, Vector2::new(w, h) * self.k),
            c,
        ));
    }
    /// y is the line the letters stand on.
    fn text(&self, o: &mut Vec<Op>, f: Face, x: f32, y: f32, s: &str, c: Color, outline: bool) {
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
    fn centred(&self, o: &mut Vec<Op>, f: Face, x: f32, y: f32, s: &str, c: Color) {
        let w = self.width(f, s);
        self.text(o, f, (x - w / 2.0).round(), y, s, c, true);
    }
    /// part: how much of the icon from the bottom, 1 = all
    fn icon(&self, o: &mut Vec<Op>, n: &str, x: f32, y: f32, part: f32, c: Color) {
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
    fn plate(&self, o: &mut Vec<Op>, x: f32, y: f32, w: f32, h: f32, edge: u32) {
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
        self.t += dt;
        if !self.on {
            self.numbers.clear();
            return;
        }
        let (w, h, k) = view.grid();
        self.k = k as f32;
        let (w, h) = (w as f32, h as f32);
        let mut o = Vec::new();
        self.shown_health += (self.health - self.shown_health) * (1.0 - (-6.0 * dt).exp());
        // numbers over the heads, under everything else
        for n in &mut self.numbers {
            n.t += dt;
        }
        self.numbers.retain(|n| n.t < 0.85);
        for n in &self.numbers {
            let p = view.to_window(n.p) / self.k;
            let up = 16.0 * (1.0 - (1.0 - (n.t / 0.5).min(1.0)).powi(3));
            let c = match n.tier {
                0 => BONE,
                1 => GOLD,
                _ => HOT,
            };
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
        self.candle(&mut o, h);
        self.bell_and_skills(&mut o, w, h);
        if let Some((_, name, hp)) = self.boss.as_ref().filter(|_| self.card.is_none()) {
            let bw = 260.0;
            let x = ((w - bw) / 2.0).round();
            self.centred(&mut o, Face::Title, w / 2.0, 20.0, name, col(BONE, 1.0));
            self.plate(&mut o, x - 3.0, 25.0, bw + 6.0, 9.0, BRASS);
            let f = (bw * hp).round();
            self.fill(&mut o, x, 28.0, f, 3.0, col(RED, 1.0));
            self.fill(&mut o, x, 28.0, f, 1.0, col(HOT, 1.0));
            self.fill(&mut o, x + bw / 2.0, 26.0, 1.0, 7.0, col(BRASS, 1.0));
        }
        if let Some((id, name, line, t)) = &self.card {
            self.introduce(&mut o, view, *id, name, line, *t, w, h);
        }
        if let Some(t) = &self.tip {
            self.tooltip(&mut o, t);
        }
        let mut c = self.canvas.bind_mut();
        c.ops = o;
        drop(c);
        self.canvas.queue_redraw();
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
        let s = format!("{}", (self.shown_health * 240.0).round() as i32);
        self.text(o, Face::Small, x, y - 4.0, &s, col(BONE, 1.0), true);
        let w = self.width(Face::Small, &s);
        self.text(
            o,
            Face::Small,
            x + w + 2.0,
            y - 4.0,
            "/ 240",
            col(DIM, 1.0),
            true,
        );
    }

    fn bell_and_skills(&self, o: &mut Vec<Op>, w: f32, h: f32) {
        let n = self.slots.len() as f32;
        let x0 = (w / 2.0 - n * 13.0 - 16.0).round();
        let y = h - 34.0;
        const KEYS: [&str; 5] = ["LMB", "1", "2", "Spc", "Q"];
        for (i, s) in self.slots.iter().enumerate() {
            // the last place is the bell
            if i == 4 {
                break;
            }
            let x = x0 + 26.0 * i as f32;
            let ready = s.cool <= 0.0;
            self.plate(o, x, y, 24.0, 24.0, if ready { EDGE } else { 0x1a2038 });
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
                self.centred(
                    o,
                    Face::Small,
                    x + 12.0,
                    y + 16.0,
                    &format!("{:.1}", s.cool * 6.0),
                    col(PALE, 1.0),
                );
            }
            self.centred(o, Face::Small, x + 12.0, y + 32.0, KEYS[i], col(DIM, 1.0));
        }
        // the hand bell fills with sound
        let x = x0 + 26.0 * 4.0 + 6.0;
        let full = self.toll >= 0.995;
        let sway = if full {
            ((self.t * 9.0).sin() * 1.4).round()
        } else {
            0.0
        };
        self.icon(
            o,
            "bigbell_dark",
            x + sway,
            y - 5.0,
            1.0,
            col(0xffffff, 1.0),
        );
        self.icon(
            o,
            "bigbell",
            x + sway,
            y - 5.0,
            self.toll.clamp(0.0, 1.0),
            col(0xffffff, 1.0),
        );
        let c = if full { GREEN } else { DIM };
        self.centred(
            o,
            Face::Small,
            x + 16.0,
            y + 32.0,
            if full { "Q  Toll!" } else { KEYS[4] },
            col(c, 1.0),
        );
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
        let open = (t / 0.22).min(1.0) * ((3.0 - t) / 0.2).clamp(0.0, 1.0);
        let open = 1.0 - (1.0 - open) * (1.0 - open);
        let bh = (82.0 * open).round();
        if bh < 4.0 {
            return;
        }
        let y = (h * 0.70 - bh / 2.0).round();
        self.fill(o, 0.0, y - 2.0, w, bh + 4.0, col(INK, 1.0));
        self.fill(o, 0.0, y - 1.0, w, 1.0, col(BRASS, 1.0));
        self.fill(o, 0.0, y + bh, w, 1.0, col(BRASS, 1.0));
        let head =
            view.to_picture(f.bone(super::clips::Bone::Head).origin + V3::new(0.0, 0.16, 0.0));
        let (pw, zoom) = (252.0, 3.0);
        let src = Vector2::new(pw / zoom, bh / zoom);
        let at = (head - src * 0.5).floor();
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
            let slide = (12.0 * (1.0 - ((t - 0.22) / 0.3).clamp(0.0, 1.0)).powi(2)).round();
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
                (tw * ((t - 0.3) / 0.4).clamp(0.0, 1.0)).round(),
                1.0,
                col(BRASS, 1.0),
            );
            if t > 0.6 {
                self.text(o, Face::Small, x, y + 62.0, line, col(DIM, 1.0), false);
            }
        }
    }

    fn tooltip(&self, o: &mut Vec<Op>, t: &Tip) {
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
