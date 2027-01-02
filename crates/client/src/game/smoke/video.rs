//! For films of the game (scripts/video.sh), with the engine's own `--write-movie`: `--video=12-20,45-50` draws only these seconds
//! of what the bot plays, and black for the rest; `f4-60`: counted from when a friend is there, `b0-30`: from when the boss gets up;
//! `m0-20`: from when the barn burns.
//! With an empty list nothing is drawn, and the log says second by second what happens: whoever plays alone plays the same again.
//! `--walk=32,120;36,106`: when the packs near these places are done, whoever plays only walks from one to the next, for a look at a place.
//! `--smash=1`: and strikes everything that breaks on this walk.
//! `--slots=7:0,5:0,6:0,8:0`: these skills are in the slots, each in this way; `--learned=39,40`: this of the tree first.
//! `--pair=1`: a second candle goes to the other side of whoever is near, so that they stand in the fire between the two.
//! `--crowd=4`: a full bowl is poured as soon as so many stand around, as people do.
//! Whoever opens their world with `--name=` shows its code for a moment (on the server of the test only: scripts/video.sh).
//! `--show=<what>`: goes through screens at a pace one can follow. `--with=<folder>/<name>:<how many>`: several clients that are all
//! slower than the clock wait for each other after each frame, so that the world has one time for all of them.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use godot::classes::{CanvasLayer, ColorRect, Engine, Node, RenderingServer};
use godot::prelude::*;
use knell_protocol::Item;
use knell_sim::{Content, Hero, Input, Mirror, Out, SellRule, Slot, V2, v2};

use super::super::menus::{Do, Screen};
use super::super::{Game, HashMap};
use super::{ENTER, Smoke};
use crate::logic::buttons::{Button, key};
use crate::view::outfit::Outfit;

/// The Grave Candle.
const CANDLE: u8 = 7;

#[derive(Default)]
pub struct Video {
    /// From what it counts (0: the start), from, to.
    windows: Vec<(char, f32, f32)>,
    pub show: String,
    /// Where one only walks, and the place that comes next.
    walk: Vec<V2>,
    at: usize,
    smash: bool,
    /// Skills in the slots, with their ways; and what is learned first.
    slots: Vec<(u8, u8)>,
    learned: Vec<u8>,
    /// So many have to stand around for the bowl to be poured; 0: as the bot likes.
    crowd: usize,
    pouring: bool,
    /// Two candles stand so that there is somebody between them.
    pair: bool,
    linked: bool,
    /// On the way through a door.
    goes: bool,
    /// A friend is down.
    fallen: bool,
    /// The code of the world has been shown.
    code: bool,
    /// Which ways are open.
    open: u32,
    n: usize,
    wait: f32,
    /// When a friend was there, and when the boss got up.
    friend: Option<f32>,
    boss: Option<f32>,
    /// When the way out of the burning barn began.
    flight: Option<f32>,
    drawn: bool,
    second: u32,
    /// Of this second: blows that hit, damage taken, dodges that saved, blows and skills begun.
    did: (u32, f32, u32, String),
    phase: u8,
}

impl Video {
    pub fn new(args: &HashMap<String, String>) -> Option<Self> {
        let list = args.get("video")?;
        let one = |s: &str| {
            let from = s.chars().next().filter(char::is_ascii_alphabetic);
            let (a, b) = s.trim_start_matches(char::is_alphabetic).split_once('-')?;
            Some((from.unwrap_or('0'), a.parse().ok()?, b.parse().ok()?))
        };
        let place = |s: &str| {
            let (x, z) = s.split_once(',')?;
            Some(v2(x.parse().ok()?, z.parse().ok()?))
        };
        let walk = args.get("walk").map_or("", String::as_str);
        let slots = args.get("slots").map_or("", String::as_str);
        let learned = args.get("learned").map_or("", String::as_str);
        let craft = |s: &str| {
            let (a, b) = s.split_once(':').unwrap_or((s, "0"));
            Some((a.parse().ok()?, b.parse().ok()?))
        };
        Some(Self {
            walk: walk.split(';').filter_map(place).collect(),
            windows: list.split(',').filter_map(one).collect(),
            slots: slots.split(',').filter_map(craft).collect(),
            learned: learned.split(',').filter_map(|n| n.parse().ok()).collect(),
            crowd: args.get("crowd").and_then(|n| n.parse().ok()).unwrap_or(0),
            pair: args.contains_key("pair"),
            smash: args.contains_key("smash"),
            show: args.get("show").cloned().unwrap_or_default(),
            ..Default::default()
        })
    }

    fn at(&self, w: &(char, f32, f32)) -> Option<(f32, f32)> {
        let zero = match w.0 {
            'f' => self.friend?,
            'b' => self.boss?,
            'm' => self.flight?,
            _ => 0.0,
        };
        Some((zero + w.1, zero + w.2))
    }

    /// Instead of what the bot means to do.
    pub fn walks(&mut self, t: f32, c: &Content, h: &Hero, m: &Mirror) -> Option<Input> {
        let close = |f: &&knell_sim::FoeView| f.can_be_hit() && f.pos.dist(h.pos) < 4.5;
        let many = m.foes.values().filter(close).count();
        if self.crowd > 0 && h.bowl >= 100.0 && many >= self.crowd && h.busy() <= 0.0 {
            return Some(Input {
                aim: h.pos + V2::from_angle(h.face),
                pour: true,
                ..Default::default()
            });
        }
        let one = h.standing.iter().find(|s| s.def.links > 0.0);
        let free = (0..4).find(|s| h.save.skills.slots[*s] == CANDLE && h.ready(*s));
        if let (true, Some(one), Some(slot), None) = (self.pair, one, free, h.linked())
            && h.busy() <= 0.0
        {
            let awake = |f: &&knell_sim::FoeView| f.can_be_hit() && !f.is_calm();
            let all = m.foes.values().filter(awake);
            let all = all.filter(|f| (1.0..5.0).contains(&f.pos.dist(one.pos)));
            let by = all.min_by(|a, b| a.pos.dist(h.pos).total_cmp(&b.pos.dist(h.pos)));
            if let Some(f) = by {
                let aim = f.pos + (f.pos - one.pos).unit() * 2.0;
                let mut i = Input {
                    aim,
                    skill: Some(slot),
                    ..Default::default()
                };
                i.keep[slot] = true;
                return Some(i);
            }
        }
        let first = self.walk.first()?;
        let a = c.area(m.area.area)?;
        let near = |g: &knell_sim::GroupDef| {
            let zone = v2(g.zone[0], g.zone[1]);
            self.walk.iter().any(|p| p.dist(zone) < 14.0)
        };
        let all = a.def.groups.iter().enumerate();
        let done = all
            .filter(|(_, g)| near(g))
            .all(|(i, _)| m.area.cleared >> i & 1 == 1);
        if self.at == 0 && !(done && h.pos.dist(*first) < 30.0) {
            return None;
        }
        let to = *self.walk.get(self.at).or(self.walk.last())?;
        if h.pos.dist(to) < 0.8 && self.at < self.walk.len() {
            self.at += 1;
            godot_print!("VIDEO {t:.1}: walked to {}, {}", to.x, to.z);
        }
        if self.smash {
            let ways = h.ways(m);
            let whole = a.things.iter().enumerate();
            let near = whole
                .filter(|(i, _)| !ways.broken.has(*i as u8))
                .map(|(_, t)| (t.body.off(h.pos), t.body.middle()))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((off, at)) = near.filter(|n| n.0 < 3.0) {
                return Some(Input {
                    go: if off > 1.2 {
                        (at - h.pos).unit()
                    } else {
                        V2::ZERO
                    },
                    aim: at,
                    attack: off < 1.7,
                    ..Default::default()
                });
            }
        }
        // (Around the houses, not into them.)
        let straight = (to - h.pos).unit();
        let go = if h.pos.dist(to) < 0.4 {
            V2::ZERO
        } else if a.ground.clear(h.pos, to, 0.5, u32::MAX) {
            straight
        } else {
            let flow = a.ground.flow(to, u32::MAX, 60.0);
            flow.next(h.pos).unwrap_or(straight)
        };
        Some(Input {
            go,
            aim: h.pos + go * 3.0,
            ..Default::default()
        })
    }

    pub fn over(&self, t: f32) -> bool {
        let gone = |w| self.at(w).is_some_and(|w| t > w.1 + 0.1);
        !self.windows.is_empty() && self.windows.iter().all(gone)
    }

    /// Whether this moment is wanted; a little before it already, so that everything is there.
    pub fn draws(&self, t: f32) -> bool {
        let on = |w| self.at(w).is_some_and(|w| t > w.0 - 0.6 && t < w.1);
        self.windows.iter().any(on)
    }

    pub fn own(&mut self, o: &Out) {
        match o {
            Out::Struck { .. } => self.did.0 += 1,
            Out::Hurt { amount } => self.did.1 += amount,
            Out::Evaded => self.did.2 += 1,
            Out::Swing(n) => self.did.3 += &n.to_string(),
            Out::Send(knell_protocol::ClientMsg::Pour { .. }) => self.did.3.push('T'),
            Out::Skill(n) => self.did.3.push(['M', 'N', 'H', 'L'][n % 4]),
            _ => {}
        }
    }
}

/// Black over everything that is not wanted; and once that is on the screen, nothing is drawn at all. `n`: for how many frames.
pub fn cover(root: &mut Node, on: bool, n: &mut u32) {
    *n = if on { *n + 1 } else { 0 };
    RenderingServer::singleton().set_render_loop_enabled(*n < 4);
    if let Some(mut l) = root.try_get_node_as::<CanvasLayer>("Cover") {
        return l.set_visible(on);
    }
    let mut l = CanvasLayer::new_alloc();
    l.set_name("Cover");
    l.set_layer(100);
    l.set_visible(on);
    let mut c = ColorRect::new_alloc();
    c.set_color(Color::BLACK);
    c.set_size(Vector2::new(8000.0, 8000.0));
    l.add_child(&c);
    root.add_child(&l);
}

/// Everybody writes how far they are, and waits for the others.
pub struct Pace {
    dir: PathBuf,
    me: String,
    many: usize,
    n: u64,
    alone: bool,
}

impl Pace {
    pub fn new(args: &HashMap<String, String>) -> Option<Self> {
        let (path, many) = args.get("with")?.rsplit_once(':')?;
        let path = PathBuf::from(path);
        knell_server::FILMED.store(0, Ordering::Relaxed);
        Some(Self {
            dir: path.parent()?.to_owned(),
            me: path.file_name()?.to_str()?.to_owned(),
            many: many.parse().ok()?,
            n: 0,
            alone: false,
        })
    }

    pub fn wait(&mut self) {
        // (The world goes with us, not with the clock.)
        knell_server::FILMED.fetch_add(1_000_000 / 60, Ordering::Relaxed);
        if self.alone {
            return;
        }
        self.n += 1;
        let _ = std::fs::write(self.dir.join(&self.me), self.n.to_le_bytes());
        let far = |e: std::io::Result<std::fs::DirEntry>| {
            let b = std::fs::read(e.ok()?.path()).ok()?;
            // (Just being written: not yet.)
            Some(b.try_into().map_or(0, u64::from_le_bytes))
        };
        let since = Instant::now();
        loop {
            let all: Vec<u64> = std::fs::read_dir(&self.dir)
                .map(|d| d.filter_map(far).collect())
                .unwrap_or_default();
            if all.len() >= self.many && all.iter().all(|n| *n >= self.n) {
                return;
            }
            if since.elapsed() > Duration::from_secs(120) {
                godot_print!("SMOKE: the others are gone");
                self.alone = true;
                return;
            }
            std::thread::sleep(Duration::from_micros(300));
        }
    }
}

impl Drop for Pace {
    fn drop(&mut self) {
        let _ = std::fs::write(self.dir.join(&self.me), u64::MAX.to_le_bytes());
    }
}

/// `3:4,11:2`: things by their number in `loot.json`, each at least so rare; as they are found, only looked for until they come.
fn things(g: &Game, list: &str, level: u8) -> Vec<Item> {
    let mut rng = knell_sim::geom::Rng::new(77);
    let loot = &g.content.loot;
    let mut one = |s: &str| {
        let (base, rarity) = s.split_once(':')?;
        let (base, rarity): (u8, u8) = (base.parse().ok()?, rarity.parse().ok()?);
        (0..200_000)
            .filter_map(|_| {
                knell_sim::loot::roll(loot, level, (rarity.min(3).into(), 3.0), &mut rng)
            })
            .find(|i| i.base == base && i.rarity == rarity)
    };
    list.split(',').filter_map(&mut one).collect()
}

impl Smoke {
    /// Who it is, how they look and what they wear: `--name=`, `--looks=<body>:<hair>:<skin>`, `--gear=`.
    pub(super) fn guise(&self, g: &mut Game, args: &[String; 3]) -> Result<(), String> {
        let Ok(mut c) = (match g.saves.load(0) {
            super::Place::Taken(c) => Ok(*c),
            _ => Err(()),
        }) else {
            return Err("nobody to dress".into());
        };
        let [name, looks, gear] = args;
        if !name.is_empty() {
            c.save.sheet.name = crate::logic::saves::Character::new(name, 0).save.sheet.name;
        }
        let n: Vec<u8> = looks.split(':').filter_map(|n| n.parse().ok()).collect();
        if let [body, hair, skin] = n[..] {
            let o = Outfit::plain(self.cloak).on(body, hair, skin);
            c.save.sheet.look[0] = o.first();
        }
        if self.is_show() {
            // (Whoever is that far has been at all the stones on the way.)
            let on_the_way = g.content.areas.iter().take_while(|a| a.def.id != 2);
            let stony = on_the_way.filter(|a| !a.def.waypoints.is_empty());
            c.save.ways = stony.map(|a| (a.def.id, 1)).collect();
            c.save.gold = 640;
        }
        let level = c.save.sheet.level;
        let mut h = knell_sim::Hero::new(g.content.clone(), c.save.clone(), 5);
        for item in things(g, gear, level) {
            h.wear(item);
        }
        if let Some(v) = self.video.as_ref().filter(|v| !v.learned.is_empty()) {
            h.save.learned.clear();
            for n in &v.learned {
                if !h.learn(*n) {
                    return Err(format!("{n} of the tree can't be learned yet"));
                }
            }
        }
        if let Some(v) = self.video.as_ref().filter(|v| !v.slots.is_empty()) {
            let s = &mut h.save.skills;
            s.slots = [0; 4];
            for (to, (id, way)) in s.slots.iter_mut().zip(&v.slots) {
                *to = *id;
                s.ways.retain(|w| w.0 != *id);
                s.ways.push((*id, *way));
            }
            h.dress();
        }
        c.save = h.save.clone();
        g.saves.store(0, &c)?;
        g.places = g.saves.all();
        Ok(())
    }

    pub fn own(&mut self, o: &Out) {
        if let Some(v) = &mut self.video {
            v.own(o);
        }
    }

    /// Once a frame: is it drawn, is it over; and once a second a line for whoever chooses the moments.
    pub fn filmed(&mut self, g: &mut Game) -> Option<bool> {
        let t = self.t;
        let v = self.video.as_mut()?;
        if let Some(r) = &g.run {
            let (h, m) = (&r.hero, &r.session.mirror);
            if m.friends.values().any(|f| f.state.is_some()) {
                v.friend.get_or_insert(t);
            }
            if g.stage.flight {
                v.flight.get_or_insert(t);
            }
            if v.open != m.area.open {
                godot_print!(
                    "VIDEO {t:.1}: ways open {:b}, at {:.0} {:.0}",
                    m.area.open,
                    h.pos.x,
                    h.pos.z
                );
                v.open = m.area.open;
            }
            let pours = h.act == knell_protocol::HeroAct::Pour;
            if pours && !v.pouring {
                let all = m.foes.values().filter(|f| f.can_be_hit());
                let many = all.filter(|f| f.pos.dist(h.pos) < 4.5).count();
                godot_print!("VIDEO {t:.1}: pours, {many} around");
            }
            v.pouring = pours;
            if h.linked().is_some() != v.linked {
                v.linked = !v.linked;
                let (a, b) = h.linked().unwrap_or_default();
                godot_print!(
                    "VIDEO {t:.1}: fire between two candles {:.1} m apart",
                    a.dist(b)
                );
            }
            if g.going.is_some() != v.goes {
                v.goes = g.going.is_some();
                let how = if v.goes { "opens" } else { "is behind us" };
                godot_print!("VIDEO {t:.1}: a door {how}");
            }
            let fallen = m.friends.values().any(|f| f.info.downed);
            if fallen != v.fallen {
                let how = if fallen { "down" } else { "up again" };
                godot_print!("VIDEO {t:.1}: a friend is {how}");
                v.fallen = fallen;
            }
            // (The next step waits, too.)
            let code = r.session.hosting().is_some_and(|h| h.code.is_some());
            if code
                && !v.code
                && let Screen::Invite { shown, .. } = &mut g.screen
            {
                godot_print!("VIDEO {t:.1}: shows the code");
                (*shown, v.code, self.wait) = (true, true, 2.6);
            }
            if let Some(b) = m.area.boss {
                if v.boss.is_none() || v.phase != b.phase {
                    let key = g.content.foe(b.kind).map_or("", |f| f.key.as_str());
                    godot_print!("VIDEO {t:.1}: {key} phase {}", b.phase);
                }
                v.phase = b.phase;
                v.boss.get_or_insert(t);
            }
            if t as u32 > v.second {
                v.second = t as u32;
                let near = |d| {
                    let all = m.foes.values().filter(|f| f.can_be_hit());
                    all.filter(|f| f.pos.dist(h.pos) < d).count()
                };
                let (hits, hurt, dodged, did) = std::mem::take(&mut v.did);
                if near(9.0) + hits as usize > 0 {
                    let area = g.content.area(m.area.area).map_or("", |a| &a.def.key);
                    godot_print!(
                        "VIDEO {} {area} near {} hits {hits} hurt {hurt:.0} dodged {dodged} did {did} at {:.0},{:.0} hp {:.0} bowl {:.0} broken {}{}",
                        v.second,
                        near(6.0),
                        h.pos.x,
                        h.pos.z,
                        100.0 * h.hp / h.stats.hp,
                        h.bowl,
                        m.broken.count(),
                        if h.downed { " DOWN" } else { "" }
                    );
                }
            }
        }
        let near = self.bout.as_ref().is_some_and(|b| b.near);
        let on = v.draws(t) || near && !self.out.is_empty();
        if on != v.drawn {
            v.drawn = on;
            let frame = Engine::singleton().get_process_frames();
            godot_print!(
                "VIDEO {} {t:.3} frame {frame}",
                if on { "on" } else { "off" }
            );
        }
        if v.over(t) && self.done.is_none() {
            self.end(g, Ok("filmed".into()));
        }
        Some(on)
    }

    pub(super) fn filming(&self) -> bool {
        self.video
            .as_ref()
            .is_some_and(|v| !v.windows.is_empty() && !v.over(self.t))
    }

    /// The screens, one after the other. `true` as long as it has the hands of whoever plays.
    pub(super) fn shows(&mut self, g: &mut Game, dt: f32) -> bool {
        let Some(mut v) = self.video.take() else {
            return false;
        };
        let what = v.show.clone();
        v.wait -= dt;
        // (Before anybody is made, only what needs nobody.)
        let on = !what.is_empty() && (self.playing || matches!(what.as_str(), "mood" | "new"));
        if on && v.wait <= 0.0 {
            let wait = self.scene(g, &what, v.n);
            godot_print!("VIDEO {:.1}: {what} {}", self.t, v.n);
            (v.wait, v.n) = (wait.unwrap_or(1e9), v.n + 1);
        }
        self.video = Some(v);
        on
    }

    /// Whoever goes through screens does not play meanwhile.
    pub(super) fn is_show(&self) -> bool {
        self.video.as_ref().is_some_and(|v| !v.show.is_empty())
    }

    fn scene(&mut self, g: &mut Game, what: &str, n: usize) -> Option<f32> {
        // (The first call only sets the clock.)
        match (what, n) {
            (_, 0) => return Some(if self.playing { 0.3 } else { 1.5 }),
            ("mood", 1) => g.go(Screen::None),
            ("new", 1) => g.go(Screen::NewWarden {
                slot: 0,
                name: String::new(),
                look: 0,
            }),
            ("new", _) => {
                let looks = [
                    (0, 0, 0, 1),
                    (1, 0, 0, 1),
                    (1, 2, 1, 1),
                    (1, 2, 1, 2),
                    (1, 1, 3, 0),
                    (0, 1, 3, 0),
                    (0, 5, 2, 3),
                    (1, 4, 0, 2),
                ];
                let i = n - 2;
                if let Some(c) = "Bryn".chars().nth(i) {
                    g.buttons.typed.push(c);
                }
                let (body, hair, skin, cloak) = *looks.get(i / 2)?;
                if let Screen::NewWarden { look, .. } = &mut g.screen {
                    *look = Outfit::plain(cloak).on(body, hair, skin).first();
                }
                return Some(0.35);
            }
            ("bag", 1) => {
                let level = g.run.as_ref()?.hero.save.sheet.level;
                let mut rng = knell_sim::geom::Rng::new(12);
                let loot = g.content.loot.clone();
                let mut roll = |i: u8| {
                    let luck = (
                        usize::from(i.is_multiple_of(3)) + usize::from(i.is_multiple_of(7)) * 2,
                        2.0,
                    );
                    knell_sim::loot::roll(&loot, level - i % 4, luck, &mut rng)
                };
                let more: Vec<Item> = (0..64).filter_map(&mut roll).collect();
                let wear = things(g, "1:0,10:0,20:0,30:0,40:0", level);
                let new = things(g, "3:3,11:2,21:3,31:2,41:3", level);
                let h = &mut g.run.as_mut()?.hero;
                h.save.worn.clear();
                for i in wear {
                    h.wear(i);
                }
                h.save.pack = new.into_iter().chain(more).collect();
                h.save.gold = 640;
                h.dress();
                g.settings.bag_order = Default::default();
                g.go(Screen::Bag { at: 0 });
                return Some(1.2);
            }
            ("bag", 2..=6) => {
                // (The long weapon last: the picture makes room for it, and the warden is half out of it.)
                let base = [11, 21, 31, 41, 3][n - 2];
                let all = &g.run.as_ref()?.hero.save.pack;
                let of = all.iter().enumerate().filter(|(_, i)| i.base == base);
                let best = of.max_by_key(|(_, i)| i.rarity)?.0;
                g.act(Do::PutOn(best));
                return Some(0.75);
            }
            ("bag", 7 | 8) => {
                g.ui.focus = g.ui.names.iter().position(|n| n == "bag 0")?;
                self.press(g, Button::Key('R' as i32));
                return Some(1.1);
            }
            ("bag", 9) => {
                self.press_named(g, "type: all")?;
            }
            ("bag", 10 | 11) => {
                self.press(g, ENTER);
                return Some(0.9);
            }
            // (As if one had put things away for a long time.)
            ("stash", 1) => {
                let h = &mut g.run.as_mut()?.hero;
                let level = h.save.sheet.level;
                let mut rng = knell_sim::geom::Rng::new(31);
                let mut roll = |i: u8| {
                    let luck = (usize::from(i % 4), 1.5);
                    knell_sim::loot::roll(&g.content.loot, level - i % 4, luck, &mut rng)
                };
                h.save.stash = (0..90).filter_map(&mut roll).collect();
                h.save.pack = (0..24).filter_map(&mut roll).collect();
                h.save.gold = 640;
                g.go(super::super::menus::STASH);
                return Some(1.0);
            }
            ("stash", 2..=5) => {
                g.ui.focus = g.ui.names.iter().position(|n| n == "bag 0")?;
                self.press(g, ENTER);
                return Some(0.45);
            }
            ("rules", 1) => {
                let h = &mut g.run.as_mut()?.hero;
                let mut rng = knell_sim::geom::Rng::new(3);
                let level = h.save.sheet.level;
                let one = |i: u8| {
                    knell_sim::loot::roll(&g.content.loot, level - i % 8, (0, 1.0), &mut rng)
                };
                h.save.pack = (0..50).filter_map(one).collect();
                let rule = SellRule {
                    on: true,
                    rarities: vec![0],
                    ..Default::default()
                };
                h.save.rules = vec![rule];
                g.go(Screen::Rules {
                    at: Some(0),
                    from_bag: true,
                });
                return Some(1.3);
            }
            ("rules", 2..=4) => {
                let h = &mut g.run.as_mut()?.hero;
                let mut all = h.save.rules.clone();
                match n {
                    2 => all[0].rarities.push(1),
                    3 => all[0].slots = vec![Slot::Gloves, Slot::Boots],
                    _ => all[0].below = Some(3),
                }
                g.act(Do::Rules(all));
                return Some(1.0);
            }
            ("rules", 5) => g.go(Screen::Rules {
                at: None,
                from_bag: true,
            }),
            // (Two old skills make room for two new ones, and one of them gets another way.)
            ("skills", 1) => {
                let h = &mut g.run.as_mut()?.hero;
                h.save.skills.slots = [1, 2, 3, 4];
                let all = (1..=9).flat_map(|s| (0..=3).map(move |w| (s, w)));
                h.save.skills.seen = all.collect();
                h.dress();
                g.go(Screen::Skills { slot: 0, shown: 0 });
            }
            ("skills", 2..=9) => {
                let way = [
                    "slot 2",
                    "coffin lid",
                    "slot 3",
                    "winding sheet",
                    "slot 4",
                    "grave candle",
                    "three stubs",
                    "slot 1",
                ];
                self.press_named(g, way[n - 2])?;
                return Some(0.7);
            }
            ("tree", 1) => {
                let h = &mut g.run.as_mut()?.hero;
                h.save.learned.clear();
                h.save.skills.slots = [5, 6, 7, 8];
                h.dress();
                g.go(Screen::Tree);
            }
            ("tree", _) => {
                let node = *[39, 40, 41, 42, 31, 32, 35, 36, 1, 3, 11, 12].get(n - 2)?;
                let name = &g.content.growth.tree.iter().find(|x| x.id == node)?.name;
                g.ui.focus = g.ui.names.iter().position(|n| n == name)?;
                g.act(Do::Learn(node));
                // (One reads the first two.)
                return Some(if n < 4 { 1.3 } else { 0.35 });
            }
            ("travel", 1) => {
                let r = g.run.as_mut()?;
                for a in g.content.areas.iter().take_while(|a| a.def.id != 2) {
                    crate::logic::atlas::look_around(&mut r.seen, a, a.def.start);
                }
                g.go(Screen::Map { all: true });
            }
            ("travel", 2) => g.go(Screen::Stone {
                tab: 0,
                page: 0,
                pick: None,
            }),
            ("travel", 3) => {
                let to = g.content.area_by_key("cloister")?.def.id;
                g.act(Do::Travel(to, 0));
                return Some(6.0);
            }
            _ => return None,
        }
        Some(1.5)
    }

    /// Puts the focus on the first button that has this in its name.
    fn press_named(&mut self, g: &mut Game, part: &str) -> Option<()> {
        g.ui.focus =
            g.ui.names
                .iter()
                .position(|n| n.to_lowercase().contains(part))?;
        self.press(g, Button::Key(key::ENTER));
        Some(())
    }
}
