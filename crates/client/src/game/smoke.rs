//! The game plays itself, through its own buttons and screens, and says whether it worked. Also takes pictures of chosen moments.
//!
//! `--smoke=solo`: a new warden clears the area. `--smoke=host --code-file=F`: opens the world, writes the code to F (never to
//! the log), expects a friend who comes, is lost, and comes back. `--smoke=join --code-file=F`: joins. `--smoke=look`: pictures of
//! the screens. `--smoke=pad`: from the first start to joining a friend by pad alone (`smoke/pad.rs`). Fixed steps and a fixed seed give the same pictures every time, as long as one plays alone.

mod crafts;
mod dealers;
mod doors;
mod pad;
mod tour;
pub mod video;

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use godot::classes::image::{Format, Interpolation};
use godot::classes::{
    Image, InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventMouseButton,
    InputEventMouseMotion, RenderingServer,
};
use godot::global::{JoyAxis, JoyButton, MouseButton};
use godot::prelude::*;
use knell_protocol::{Act as Does, HeroAct};
use knell_sim::V2;
use knell_sim::{Bot, Content, FoeDef, Hero, Input, Mirror};

use super::Game;
use super::broken::Broken;
use super::menus::Screen;
use super::players::{Player, Report, Who};
use crate::logic::atlas;
use crate::logic::buttons::{Button, key};
use crate::logic::readable::{self, Pixels};
use crate::logic::saves::Place;
use crate::net::State;
use crate::net::tape::Tape;
use crate::view::hud::GOLD;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Role {
    Solo,
    Host,
    Join,
    Look,
    /// Goes through all screens with nothing but a pad.
    Pad,
    /// Plays recorded fights and measures how much one sees.
    Tapes,
    /// Loads each map twice: how long, and how much memory.
    Maps,
}

pub struct Smoke {
    pub steps: usize,
    /// Plays at the speed of the clock and draws only now and then.
    pub live: bool,
    role: Role,
    bot: Bot,
    out: String,
    code_file: String,
    /// Which pictures are wanted. Empty with `out`: all.
    wanted: HashSet<String>,
    taken: HashSet<String>,
    picture: Option<String>,
    limit: f32,
    t: f32,
    step: usize,
    wait: f32,
    playing: bool,
    /// Friend seen, lost, seen again.
    friend: [bool; 3],
    together: f32,
    /// With `--until=<area/step>,...`: friends play the story until these steps are done. Each with when that was, and whether the
    /// friend was there.
    until: Vec<(String, Option<(f32, bool)>)>,
    done: Option<Result<String, String>>,
    release: Vec<Button>,
    kinds: HashSet<u8>,
    attacks: HashSet<(u8, u8)>,
    picked: usize,
    downs: u32,
    was_down: bool,
    most: usize,
    pad: bool,
    /// Of the fight that goes on, and of all: damage taken; least health, as a part.
    hurt: (f32, f32),
    least: f32,
    groups: u32,
    /// Together with a friend: when the bowl is emptied next, and what has been seen of each other.
    pour_in: f32,
    /// For a film: the bowl is full and emptied in these seconds (`--pour=12.5,30`).
    pours: Vec<f32>,
    /// Friends do it together every ten seconds (`--pour=again`), not only once.
    again: bool,
    /// The world's clock and ours when that was last looked at, in seconds; and how long nothing else is begun before it.
    poured: (f64, f32),
    hush: f32,
    cloak: u8,
    /// A dodge has been pressed in this frame.
    pressed: bool,
    /// And it has to go this way.
    turned: Option<(f32, f32)>,
    player: Player,
    report: Report,
    /// When this fight began.
    since: f32,
    /// What a good player would do now.
    meant: Option<Input>,
    seen: BTreeSet<&'static str>,
    /// Seconds until it may ask to go through a door again.
    onward: f32,
    door: Option<knell_protocol::ClientMsg>,
    /// Seconds until the picture is looked at again; whether it is to be, now.
    probe_in: f32,
    probe: bool,
    /// Every moment looked at.
    sights: Vec<Moment>,
    naked: Option<crate::view::outfit::Outfit>,
    /// Has left once while joining.
    fled: bool,
    /// Most particles and loose pieces at once.
    air: (usize, usize),
    /// Where tapes are, or are to go; those that are still to be played, or have been recorded; the inputs of the one that is on.
    tapes: String,
    /// Shows all skills, one after the other.
    bout: Option<crafts::Bout>,
    reels: Vec<String>,
    inputs: VecDeque<Input>,
    broken: Broken,
    /// Together, and the host is taken away: seconds alone since, and the experience at that moment.
    left: Option<(f32, f32)>,
    waits_for_end: bool,
    /// `--begin=cloister:4`: somebody of this level who stands at the first fire of that area; with `--only` it is over
    /// when they leave it.
    begin: Option<(String, u8)>,
    only: bool,
    /// What there still is in this area; whoever leaves nothing out goes there: place, seconds, and what was given up.
    leaves: String,
    /// Music and ambience of this area that has really played.
    heard: BTreeSet<String>,
    /// The boss who is up: its key, when it was last seen up, and all that was shown and played, each once and in order.
    boss: Option<(String, f32, Vec<String>)>,
    /// Trades instead of fighting.
    dealer: Option<dealers::Dealer>,
    /// Travels from waystone to waystone instead.
    tour: Option<tour::Tour>,
    gates: Option<tour::Gates>,
    pub doors: Option<doors::Doors>,
    /// After so many seconds together the guest goes, by the menu.
    parts: Option<f32>,
    /// When the boss got up.
    rose: f32,
    /// Between two maps: when this frame began, and of each frame how long all of it was, our own part up to the figures, and all of our own part, in ms.
    frame: std::time::Instant,
    frames: Vec<(u128, u128, u128)>,
    look_in: f32,
    goes: Option<(knell_sim::V2, f32)>,
    gave_up: Vec<knell_sim::V2>,
    /// Seconds one has knelt beside a friend, and the damage taken until then.
    lifts: Option<f32>,
    hurt_then: f32,
    fled_for: f32,
    /// Milliseconds of our own in the slowest frame since a certain moment.
    slowest: f64,
    /// The number of the last picture of a film, and how many still belong to it.
    film: Option<usize>,
    films: u8,
    /// In which area it has put on something for its sound, and how many times.
    wears: Option<(Option<u8>, usize)>,
    /// Events of the engine count: they are ours.
    pub by_hand: bool,
    pads: Option<pad::Pad>,
    kept: usize,
    tries: u8,
    frames_to_go: u8,
    /// An enemy was too near for a skill to be changed.
    beset: bool,
    /// The last seconds: when, how much was lost, and where one was.
    recent: VecDeque<(f32, f32, V2)>,
    gaps: VecDeque<(f32, f32)>,
    placed: f32,
    /// Milliseconds this thread has run, and has waited for a processor.
    ran: [f64; 2],
    /// Looks now and then whether one sees what one has to.
    looks: bool,
    seen_at: std::time::Instant,
    /// So many things in the bag and in the stash, for the pictures.
    things: usize,
    /// Seconds without music: now, and the longest.
    silent: (f32, f32, f32),
    all_heard: BTreeSet<String>,
    asked: f32,
    to_friend: V2,
    /// When it was last told how things stand, while friends play a part of the story.
    told: f32,
    /// Of which rarity it is about to sell all.
    sells: Option<u8>,
    /// For how long all that can be done on the way has been done.
    over: f32,
    /// When the guest was last made to fall.
    fell: f32,
    /// The area one is in, and since when.
    stay: Option<(String, f32)>,
    /// Memory for pictures after a map, the first time.
    pub video: Option<video::Video>,
    /// `--name=`, `--looks=`, `--gear=`
    guise: [String; 3],
    first: HashMap<String, f64>,
}

/// How well one could see: parts of the warden's edge and of the warnings, and the picture if that was not well.
struct Moment {
    t: f32,
    hero: f32,
    /// (None in this moment.)
    rims: Option<f32>,
    what: String,
    picture: Option<Gd<Image>>,
}

impl Moment {
    fn worse(&self) -> f32 {
        self.hero.min(self.rims.unwrap_or(1.0))
    }
}

const ENTER: Button = Button::Key(key::ENTER);
const DOWN: Button = Button::Key(key::DOWN);
const ESC: Button = Button::Key(key::ESCAPE);
/// The steps in which a guest goes.
const PARTS: usize = 2000;

impl Smoke {
    /// For the table of bosses: what each one is announced and accompanied with, as it really came.
    fn boss(&mut self, g: &Game) {
        let Some(r) = &g.run else {
            return;
        };
        let up = r.session.mirror.foes.values().find_map(|f| {
            let d = g.content.foe(f.snap.kind).filter(|d| d.is_boss())?;
            (!matches!(f.snap.act, Does::Idle | Does::Hidden)).then(|| d.key.clone())
        });
        // (Its end is told in the seconds after it.)
        let over = self.boss.as_ref().is_some_and(|b| match &up {
            Some(k) => *k != b.0,
            None => self.t - b.1 > 8.0,
        });
        if over && let Some((key, _, told)) = self.boss.take() {
            godot_print!("SMOKE: boss {key}: {}", told.join(" | "));
        }
        if let Some(key) = up {
            if self.boss.is_none() {
                self.rose = self.t;
            }
            self.boss.get_or_insert((key, 0.0, Vec::new())).1 = self.t;
        }
        let Some((key, _, told)) = &mut self.boss else {
            return;
        };
        // (Only as fast as the clock on the wall: a world that runs ahead leaves its music behind.)
        if self.steps == 1
            && let Some((off, held)) = g.audio.off.filter(|o| o.1 > 1.0)
        {
            let at = format!("ms after {} s", (held / 10.0) as u32 * 10);
            if !told.iter().any(|t| t.ends_with(&at)) {
                told.push(format!("music off the beat by {:.0} {at}", off * 1000.0));
            }
        }
        let mut now: Vec<String> = g.audio.loops().map(str::to_owned).collect();
        now.retain(|n| n.starts_with("music/"));
        let own = |n: &&String| n.split('/').next() == Some(key.as_str());
        let mut own: Vec<String> = g.audio.played.keys().filter(own).cloned().collect();
        own.sort();
        now.extend(own.into_iter().map(|n| format!("sound {n}")));
        if let Some((_, name, line, _)) = &g.hud.card {
            now.push(format!("card \"{name}\", \"{line}\""));
        }
        if let Some((name, line, _)) = &g.hud.banner {
            now.push(format!("banner \"{name}\", \"{line}\""));
        }
        let gold = g.hud.news.iter().filter(|n| n.1 == GOLD);
        now.extend(gold.map(|n| format!("line \"{}\"", n.0)));
        for n in now {
            // (Each with the seconds since the boss got up.)
            if !told.iter().any(|t| t.starts_with(&format!("{n} @"))) {
                told.push(format!("{n} @{:.1}", self.t - self.rose));
            }
        }
    }

    pub fn new(role: &str, args: &HashMap<String, String>) -> Self {
        let num = |k: &str, or: f32| args.get(k).and_then(|v| v.parse().ok()).unwrap_or(or);
        let role = match role {
            "host" => Role::Host,
            "join" => Role::Join,
            "look" => Role::Look,
            "pad" => Role::Pad,
            "tapes" => Role::Tapes,
            "maps" => Role::Maps,
            _ => Role::Solo,
        };
        let who = Who::by_name(args.get("player").map_or("", String::as_str));
        let mut bot = Bot::new(num("seed", 1.0) as u64);
        // (0: takes every blow.)
        bot.reaction = f64::from(num("reaction", 420.0));
        bot.careless = who == Who::Careless;
        // (Plays well, but does not see everything: as in crates/sim/tests/play.rs.)
        bot.lapse = num("lapse", 0.25);
        bot.branch = Some(match args.get("branch").map(String::as_str) {
            Some("bowl") => knell_sim::Branch::Bowl,
            Some("rose") => knell_sim::Branch::Rose,
            _ => knell_sim::Branch::Blade,
        });
        if who == Who::Thorough {
            (bot.explore, bot.thorough) = (true, true);
        }
        if who == Who::Weak {
            (bot.reaction, bot.lapse) = (650.0, 0.55);
        }
        Self {
            steps: num("steps", 1.0) as usize,
            live: args.contains_key("until") && !args.contains_key("video"),
            role,
            bot,
            out: args.get("out").cloned().unwrap_or_default(),
            code_file: args.get("code-file").cloned().unwrap_or_default(),
            wanted: args
                .get("shots")
                .map(|s| s.split(',').map(str::to_owned).collect())
                .unwrap_or_default(),
            taken: HashSet::new(),
            picture: None,
            limit: num("limit", 900.0),
            t: 0.0,
            step: 0,
            wait: 0.0,
            playing: false,
            friend: [false; 3],
            together: 0.0,
            done: None,
            release: Vec::new(),
            kinds: HashSet::new(),
            attacks: HashSet::new(),
            picked: 0,
            downs: 0,
            was_down: false,
            most: 0,
            // (Dealers take the pad into their hands when they have met: the code is typed.)
            pad: args.contains_key("pad") && !args.contains_key("trade"),
            hurt: (0.0, 0.0),
            least: 1.0,
            groups: 0,
            pour_in: f32::MAX,
            again: args.get("pour").is_some_and(|l| l == "again"),
            pours: args.get("pour").map_or(vec![], |l| {
                l.split(',').filter_map(|s| s.parse().ok()).collect()
            }),
            poured: (0.0, 0.0),
            hush: 1.2,
            cloak: num("cloak", 0.0) as u8,
            pressed: false,
            turned: None,
            player: Player::new(who, num("seed", 1.0) as u64),
            report: Report {
                player: who.name(),
                ..Default::default()
            },
            since: 0.0,
            meant: None,
            seen: BTreeSet::new(),
            onward: 0.0,
            door: None,
            probe_in: 0.0,
            probe: false,
            sights: Vec::new(),
            naked: None,
            fled: false,
            air: (0, 0),
            bout: args
                .get("crafts")
                .map(|l| crafts::Bout::new(l, args.get("nodes").map_or("", |n| n))),
            tapes: args.get("tapes").cloned().unwrap_or_default(),
            reels: Vec::new(),
            inputs: VecDeque::new(),
            broken: Broken::new(args.get("break"), args.get("die")),
            left: None,
            stay: None,
            begin: args.get("begin").map(|b| {
                let (key, level) = b.split_once(':').unwrap_or((b, "1"));
                (key.to_owned(), level.parse().unwrap_or(1))
            }),
            only: args.contains_key("only"),
            until: args.get("until").map_or(Vec::new(), |u| {
                u.split(',').map(|s| (s.to_owned(), None)).collect()
            }),
            leaves: String::new(),
            heard: BTreeSet::new(),
            boss: None,
            tour: args.contains_key("tour").then(tour::Tour::default),
            doors: args.contains_key("doors").then(doors::Doors::default),
            gates: args.contains_key("gates").then(tour::Gates::default),
            parts: args.get("parts").and_then(|s| s.parse().ok()),
            dealer: args.get("trade").map(|t| {
                let (name, friend) = (args.get("name"), args.get("friend"));
                dealers::Dealer::new(t, role == Role::Host, name, friend)
                    .with(args.contains_key("pad"))
            }),
            rose: 0.0,
            frame: std::time::Instant::now(),
            frames: Vec::new(),
            look_in: 0.0,
            goes: None,
            gave_up: Vec::new(),
            lifts: None,
            hurt_then: 0.0,
            fled_for: 0.0,
            slowest: 0.0,
            film: args.contains_key("film").then_some(0),
            films: 0,
            wears: args.contains_key("wears").then_some((None, 0)),
            by_hand: false,
            pads: (role == Role::Pad).then(pad::Pad::new),
            kept: 0,
            tries: 0,
            frames_to_go: 0,
            beset: false,
            recent: VecDeque::new(),
            gaps: VecDeque::new(),
            placed: 0.0,
            ran: [0.0; 2],
            looks: !["until", "blind", "video"]
                .iter()
                .any(|k| args.contains_key(*k)),
            seen_at: std::time::Instant::now(),
            things: num("things", 5000.0) as usize,
            silent: (0.0, 0.0, 0.0),
            all_heard: BTreeSet::new(),
            asked: 0.0,
            to_friend: V2::ZERO,
            told: 0.0,
            sells: None,
            over: 0.0,
            fell: -99.0,
            waits_for_end: args.contains_key("orphan"),
            video: video::Video::new(args),
            guise: ["name", "looks", "gear"].map(|k| args.get(k).cloned().unwrap_or_default()),
            first: HashMap::new(),
        }
    }

    /// The program is not to end yet, though somebody has said so.
    pub fn plays_on(&self) -> bool {
        self.playing && self.done.is_none() && self.player.who == Who::Masher
    }

    pub fn picture(&mut self) -> Option<String> {
        self.picture.take()
    }

    pub fn verdict(&self) -> i32 {
        i32::from(!matches!(self.done, Some(Ok(_))))
    }

    pub fn input(&mut self, c: &Content, h: &Hero, m: &Mirror) -> Option<Input> {
        if self.role == Role::Tapes {
            return Some(self.inputs.pop_front().unwrap_or_default());
        }
        if let Some(x) = self.gates.as_mut().filter(|_| self.playing) {
            return x.input(c, h, m);
        }
        if self.is_show() {
            return None;
        }
        if let Some(b) = self.bout.as_ref().filter(|_| self.playing) {
            let i = self.bot.think(1.0 / 60.0, c, h, m);
            return Some(b.input(c, h, m, i));
        }
        if self.tour.is_some()
            || self.doors.is_some()
            || self.dealer.as_ref().is_some_and(|d| !d.walks())
        {
            return None;
        }
        let mut i = self.playing.then(|| self.bot.think(1.0 / 60.0, c, h, m))?;
        let t = self.t;
        if let Some(w) = self.video.as_mut().and_then(|v| v.walks(t, c, h, m)) {
            return Some(w);
        }
        if self.pour_in < self.hush {
            // (Nothing else in hand just before.)
            let now = h.bowl >= 100.0 && (-0.05..=0.0).contains(&self.pour_in);
            if now && (self.again || !self.pours.is_empty()) {
                godot_print!("VIDEO {t:.1}: pours");
            }
            (i.attack, i.skill, i.pour) = (false, None, now);
            i.dodge = false;
        }
        // (For a film they stand apart, so that one sees what lies between them.)
        let other = m.friends.values().find(|f| f.state.is_some());
        if let Some(f) = other.filter(|_| self.again && (-1.0..2.6).contains(&self.pour_in)) {
            let apart = h.pos - f.pos;
            i.go = if apart.len() < 7.5 && self.pour_in > 0.0 {
                knell_sim::V2 {
                    x: if apart.x < 0.0 { -1.0 } else { 1.0 },
                    z: 0.15,
                }
            } else {
                knell_sim::V2::ZERO
            };
            (i.attack, i.skill) = (false, None);
        }
        let down = m
            .friends
            .values()
            .find(|f| f.info.downed && f.state.is_some());
        if let Some(f) = down.filter(|_| self.role == Role::Host || !self.until.is_empty()) {
            (i.attack, i.skill) = (false, None);
            i.help = f.pos.dist(h.pos) < 1.6;
            // (Round what stands between them. Looked for four times a second.)
            let area = c
                .area(m.area.area)
                .filter(|_| (self.t * 60.0) as i32 % 15 == 0);
            if let Some(a) = area {
                let way = a.ground.flow(f.pos, m.area.open, 80.0).next(h.pos);
                self.to_friend = way.unwrap_or((f.pos - h.pos).unit());
            }
            i.go = if i.help {
                knell_sim::V2::ZERO
            } else {
                self.to_friend
            };
        }
        if self.player.gives_in() {
            // (Goes up to them and does nothing else.)
            i = Input {
                go: i.go,
                aim: i.aim,
                ..Input::default()
            };
        }
        // (Those who play by hand get this through the buttons.)
        self.meant = Some(i);
        (!self.player.by_hand()).then_some(i)
    }

    pub fn hurts(&mut self, amount: f32) {
        if self.broken.is("unhurt") {
            return;
        }
        self.report.first_fight.get_or_insert(self.t);
        self.hurt.0 += amount;
        self.recent.push_back((self.t, amount, V2::ZERO));
        self.hurt.1 += amount;
    }

    /// Whether it wants to take up what lies there.
    pub fn takes(&self) -> bool {
        self.playing
            && self.dealer.is_none()
            && self.doors.is_none()
            && !self.player.by_hand()
            && (self.t * 4.0) as i32 % 2 == 0
    }

    /// Takes the picture of this moment, if it is wanted and has not been taken.
    fn shot(&mut self, name: &str) {
        if self.out.is_empty() || self.taken.contains(name) {
            return;
        }
        if self.wanted.is_empty() || self.wanted.contains(name) {
            self.picture = Some(format!("{}/{name}.png", self.out));
        }
        self.taken.insert(name.into());
    }

    fn press(&mut self, g: &mut Game, b: Button) {
        // (The same way, by the pad.)
        let b = match b {
            ENTER if self.pad => Button::Pad(0),
            DOWN if self.pad => Button::Pad(12),
            ESC if self.pad => Button::Pad(1),
            Button::Key(key::TAB) if self.pad => Button::Pad(4),
            Button::Key(k) if self.pad => match u8::try_from(k).map(char::from) {
                Ok('E') => Button::Pad(1),
                Ok('T') => Button::Pad(14),
                Ok('N') => Button::Pad(13),
                Ok('G') => Button::Pad(3),
                _ => b,
            },
            b => b,
        };
        g.buttons.down(b);
        self.release.push(b);
    }

    fn end(&mut self, g: &mut Game, how: Result<String, String>) {
        // (What is to be filmed is not over yet.)
        if how.is_ok() && self.filming() {
            return;
        }
        if let Some((key, _, told)) = self.boss.take() {
            godot_print!("SMOKE: boss {key}: {}", told.join(" | "));
        }
        if self.done.is_none() {
            self.sight();
        }
        match &how {
            Ok(s) => godot_print!("SMOKE ok: {s}"),
            Err(s) => godot_print!("SMOKE FAILED: {s}"),
        }
        self.report.result = match &how {
            Ok(_) => "ok".into(),
            Err(s) => s.clone(),
        };
        self.report.seconds = self.t;
        self.all_heard.extend(g.audio.played.keys().cloned());
        let all: Vec<_> = self.all_heard.iter().map(String::as_str).collect();
        godot_print!("SMOKE: longest without music: {:.1} s", self.silent.1);
        godot_print!("SMOKE: all that was heard: {}", all.join(" "));
        let felt = g.shaker.hands.told.iter();
        let felt: Vec<_> = felt.map(|(what, n)| format!("{what} {n}")).collect();
        if !felt.is_empty() {
            godot_print!("SMOKE: felt with the pad: {}", felt.join(", "));
        }
        if let Some(r) = &g.run {
            let s = &r.hero.save;
            self.report.level = s.sheet.level;
            self.report.gold = s.gold;
            self.report.things = s.pack.len() + s.worn.len() + s.stash.len();
        }
        if !self.out.is_empty() {
            let path = format!("{}/report-{}.json", self.out, self.report.player);
            let text = serde_json::to_string_pretty(&self.report).unwrap_or_default();
            if std::fs::write(&path, text).is_err() {
                godot_error!("the report could not be written");
            }
        }
        self.done = Some(how);
        g.quit = true;
    }

    /// With `--tapes=<folder>`: writes down twelve seconds of each of three fights that are hard to read.
    fn record(&mut self, g: &mut Game) {
        const STEPS: usize = 12 * 60;
        let Some(r) = g.run.as_mut().filter(|_| !self.tapes.is_empty()) else {
            return;
        };
        let m = &r.session.mirror;
        if let Some(t) = r.session.tape.take_if(|t| t.len() > STEPS) {
            let name = self.reels.last().cloned().unwrap_or_default();
            let how = t.bytes().and_then(|b| {
                std::fs::write(format!("{}/{name}.tape", self.tapes), &b).map_err(|e| e.to_string())
            });
            match how {
                Ok(()) => godot_print!("SMOKE: recorded {name}"),
                Err(e) => godot_error!("{name}: {e}"),
            }
            return;
        }
        let near = m.foes.values().filter(|f| f.pos.dist(r.hero.pos) < 6.0);
        let near = near.filter(|f| f.can_be_hit()).count();
        let stubble = g.content.area(m.area.area).map(|a| &a.stubble);
        let fire = |c: &&u16| stubble.is_some_and(|s| s.at(**c).dist(r.hero.pos) < 5.0);
        let hot = m.fires.keys().filter(fire).count();
        let area = m.area.area;
        let phase = m.area.boss.map_or(0, |b| b.phase);
        let key = g.content.area(area).map_or("", |a| a.def.key.as_str());
        let name = match (key, phase) {
            ("cloister", 0) if near >= 5 && m.area.cleared != 0 => "garth",
            ("high_table", 1..) => "wheelbearer",
            // (In the middle of it.)
            ("rowanfall" | "threshing_hill", _) if near >= 4 && hot > 8 => "stubble",
            ("threshing_hill", 2..) => "old_harrow",
            _ => return,
        };
        if r.session.tape.is_none() && !r.hero.downed && !self.reels.iter().any(|n| n == name) {
            match Tape::begin(&r.hero, m) {
                Ok(t) => {
                    r.session.tape = Some(t);
                    self.reels.push(name.into());
                }
                Err(e) => godot_error!("{name}: {e}"),
            }
        }
    }

    fn load_maps(&mut self, g: &mut Game) {
        // (Half a second between them, so that everything has been drawn and freed.)
        if self.t < 0.5 * (self.step as f32 + 2.0) {
            return;
        }
        let all = g.built.clone();
        let memory = || {
            // Of the whole program, as the system sees it (Linux only); with a renderer in software that is also
            // the pictures. What is mapped from files (the program itself) can be thrown out at any time.
            let all = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
            let of = |what: &str| -> f64 {
                let line = all.lines().find(|l| l.starts_with(what));
                let kb = line.and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok());
                kb.unwrap_or(0.0) * 1024.0 / 1e6
            };
            use godot::classes::performance::Monitor;
            use godot::classes::rendering_server::RenderingInfo as I;
            let info = |i| RenderingServer::singleton().get_rendering_info(i) as f64 / 1e6;
            let perf = godot::classes::Performance::singleton();
            format!(
                "{:.0} MB and {:.0} MB of files; pictures {:.0} MB, meshes {:.0} MB; the engine's own {:.0} MB in {} objects",
                of("RssAnon"),
                of("RssFile"),
                info(I::TEXTURE_MEM_USED),
                info(I::BUFFER_MEM_USED),
                perf.get_monitor(Monitor::MEMORY_STATIC) / 1e6,
                perf.get_monitor(Monitor::OBJECT_COUNT),
            )
        };
        if self.step > 0 {
            godot_print!("SMOKE:   afterwards {}", memory());
            // What one map needs is the same each time.
            use godot::classes::rendering_server::RenderingInfo as I;
            let now = RenderingServer::singleton().get_rendering_info(I::TEXTURE_MEM_USED) as f64;
            let key = &all[(self.step - 1) % all.len()];
            let before = *self.first.entry(key.clone()).or_insert(now);
            if now > before * 1.2 {
                let s = format!("{key} needs {:.1} times as much as before", now / before);
                return self.end(g, Err(s));
            }
        }
        if self.step >= all.len() * 3 {
            return self.end(g, Ok(format!("{} maps loaded three times", all.len())));
        }
        let key = &all[self.step % all.len()];
        let from = std::time::Instant::now();
        let how = g.view.load_area(key);
        if self.broken.is("leak") {
            // (Something that nobody gives back.)
            let n = 1024 + 256 * self.step as i32;
            let img = Image::create(n, n, false, Format::RGBA8);
            let t = img.and_then(|i| godot::classes::ImageTexture::create_from_image(&i));
            std::mem::forget(t);
        }
        let ms = from.elapsed().as_millis();
        self.step += 1;
        match how {
            Ok(()) => godot_print!("SMOKE: {key}: {ms} ms"),
            Err(e) => self.end(g, Err(e)),
        }
    }

    /// One recorded fight after the other.
    fn play_tapes(&mut self, g: &mut Game, dt: f32) {
        if self.step == 0 {
            if self.t < 1.0 {
                return;
            }
            self.step = 1;
            let all = std::fs::read_dir(&self.tapes)
                .into_iter()
                .flatten()
                .flatten();
            let all = all.map(|f| f.path().to_string_lossy().into_owned());
            self.reels = all.filter(|p| p.ends_with(".tape")).collect();
            self.reels.sort();
            self.reels.reverse();
            if self.reels.len() < 3 {
                return self.end(g, Err(format!("no tapes in {}", self.tapes)));
            }
        }
        if !self.inputs.is_empty() {
            return self.watch(g, dt);
        }
        let Some(path) = self.reels.pop() else {
            let bad = self.blind();
            // (Not what the view thinks it may: what was agreed for low, medium and high.)
            let most = [350, 650, 900][usize::from(g.settings.quality).min(2)];
            if !bad && (self.air.0 > most || self.air.1 > most / 5) {
                return self.end(
                    g,
                    Err(format!("more in the air than {most}: {:?}", self.air)),
                );
            }
            let s = format!("{} moments of recorded fights looked at", self.sights.len());
            return self.end(
                g,
                if bad {
                    Err(format!("one can't see enough; {s}"))
                } else {
                    Ok(s)
                },
            );
        };
        let tape = std::fs::read(&path).map_err(|e| e.to_string());
        let tape = tape.and_then(|b| Tape::read(&b));
        let tape = tape.and_then(|t| Ok((t.save()?, t)));
        let (save, tape) = match tape {
            Ok(t) => t,
            Err(e) => return self.end(g, Err(format!("{path}: {e}"))),
        };
        let mut hero = Hero::new(g.content.clone(), save, 1);
        tape.dress(&mut hero);
        let (inputs, said) = tape.split();
        self.inputs = inputs;
        let session = crate::net::Session::replay(g.content.clone(), said, &hero);
        g.stage.clear(&mut g.view, true);
        g.begin(0, hero, session, (0.0, vec![], vec![], Default::default()));
    }

    pub fn is_broken(&self, what: &str) -> bool {
        self.broken.is(what)
    }

    pub fn wants_probe(&mut self) -> bool {
        std::mem::take(&mut self.probe)
    }

    /// How much of the own warden and of the warnings can be seen in this moment.
    pub fn probed(&mut self, g: &Game, seen: Gd<Image>, mask: Gd<Image>) {
        let pixels = |i: &Gd<Image>| {
            let mut i = i.duplicate_resource();
            i.convert(Format::RGB8);
            Pixels {
                w: i.get_width(),
                h: i.get_height(),
                rgb: i.get_data().to_vec(),
            }
        };
        let (a, b) = (pixels(&seen), pixels(&mask));
        let (all, told) = readable::hero(&a, &b);
        let Some(r) = g.run.as_ref().filter(|_| all > 40) else {
            return;
        };
        let hero = told as f32 / all as f32;
        let rims: Vec<_> = g.view.rims().iter().map(|r| readable::rim(&b, r)).collect();
        let rims = rims
            .iter()
            .filter(|r| r.all > 30 && r.seen + r.effects > 12);
        let rim = rims.map(readable::Rim::share).min_by(f32::total_cmp);
        let m = &r.session.mirror;
        let foes = m.threats.iter().filter_map(|t| {
            let a = knell_sim::attack_def(&g.content, t.kind, t.attack)?;
            Some(format!("{} {}", g.content.foe(t.kind)?.key, a.key))
        });
        let foes: BTreeSet<_> = foes.collect();
        let what = format!("{:?} {:.1} s; {foes:?}", r.hero.act, r.hero.since);
        let bad = hero < 0.75 || rim.is_some_and(|r| r < 0.75);
        self.sights.push(Moment {
            t: self.t,
            hero,
            rims: rim,
            what,
            picture: bad.then_some(seen),
        });
        // Only the worst pictures are kept.
        if self.sights.iter().filter(|s| s.picture.is_some()).count() > 24 {
            let best = self.sights.iter_mut().filter(|s| s.picture.is_some());
            let best = best.max_by(|a, b| a.worse().total_cmp(&b.worse()));
            if let Some(s) = best {
                s.picture = None;
            }
        }
    }

    /// Whether effects hide too much. (The average of all moments; single ones are in the report.)
    fn blind(&self) -> bool {
        let n = self.sights.len();
        let rims: Vec<f32> = self.sights.iter().filter_map(|s| s.rims).collect();
        // (Whoever has hardly looked has seen nothing: that is no proof.)
        if n < 30 || rims.len() < 15 {
            godot_print!("SMOKE: only {n} moments, {} with a warning", rims.len());
            return true;
        }
        let mean = |all: &[f32]| all.iter().sum::<f32>() / all.len() as f32;
        let hero: Vec<f32> = self.sights.iter().map(|s| s.hero).collect();
        let mut bad = mean(&hero) < 0.85 || mean(&rims) < 0.92;
        // It is the single moment that counts: whoever is struck has not seen that one.
        let mut worst: Vec<&Moment> = self.sights.iter().filter(|s| s.rims.is_some()).collect();
        worst.sort_by(|a, b| a.rims.unwrap_or(1.0).total_cmp(&b.rims.unwrap_or(1.0)));
        let limit = worst[worst.len() / 20].rims.unwrap_or(1.0);
        // (In a long run by chance; in the recorded fights it has to hold.)
        if limit < 0.90 && self.role == Role::Tapes {
            let x = worst[0];
            godot_print!(
                "SMOKE: in the worst twentieth only {:.0} % of the warnings are left (90 % is the limit); the worst: {:.0} % at {:.1} s, {}",
                limit * 100.0,
                x.rims.unwrap_or(1.0) * 100.0,
                x.t,
                x.what
            );
            bad = true;
        }
        bad
    }

    /// Sums up what has been seen, and writes the worst pictures.
    fn sight(&mut self) {
        let n = self.sights.len();
        if n == 0 {
            return;
        }
        let of = |mut all: Vec<f32>| {
            all.sort_by(f32::total_cmp);
            let n = all.len();
            let worst = all.get(n / 20).copied().unwrap_or(1.0);
            (all.iter().sum::<f32>() / n.max(1) as f32, worst)
        };
        let hero = of(self.sights.iter().map(|s| s.hero).collect());
        let warned: Vec<f32> = self.sights.iter().filter_map(|s| s.rims).collect();
        let with = warned.len();
        let rims = of(warned);
        godot_print!(
            "SMOKE: looked at {n} moments, {with} with a warning: {:.0} % of the warden's edge stands out ({:.0} % in the worst twentieth), effects leave {:.0} % of the warnings ({:.0} %)",
            hero.0 * 100.0,
            hero.1 * 100.0,
            rims.0 * 100.0,
            rims.1 * 100.0
        );
        self.sights.sort_by(|a, b| a.worse().total_cmp(&b.worse()));
        godot_print!(
            "SMOKE: at most {} particles and {} loose pieces at once",
            self.air.0,
            self.air.1
        );
        let s = &mut self.report.seen;
        (s.moments, s.hero, s.hero_worst) = (n as u32, hero.0, hero.1);
        (s.warnings, s.warnings_worst) = rims;
        for (i, x) in self.sights.iter().take(12).enumerate() {
            s.worst
                .push((x.t, x.hero, x.rims.unwrap_or(1.0), x.what.clone()));
            if let Some(img) = x.picture.as_ref().filter(|_| !self.out.is_empty()) {
                let mut img = img.duplicate_resource();
                let (w, h) = (img.get_width() * 2, img.get_height() * 2);
                img.resize_ex(w, h)
                    .interpolation(Interpolation::NEAREST)
                    .done();
                let path = format!("{}/worst_{}_{:02}.png", self.out, self.report.player, i + 1);
                if img.save_png(&path) != godot::global::Error::OK {
                    godot_error!("no picture at {path}");
                }
            }
        }
    }

    /// A press has to change something in the frame it comes in.
    pub fn after(&mut self, g: &mut Game) {
        // With `--film=1`: every picture while one map goes and the next one comes, for scripts/measure.py.
        if let Some(n) = &mut self.film {
            g.settings.reduced_flash = true;
            let changes = g.going.is_some() || g.hud.dark > 0.0;
            // (A number is left out between one film and the next: these two pictures don't follow each other.)
            if changes && self.films == 0 {
                *n += 1;
            }
            self.films = if changes {
                6
            } else {
                self.films.saturating_sub(1)
            };
            if self.films > 0 && self.playing {
                *n += 1;
                self.picture = Some(format!("{}/f{n:06}.png", self.out));
            }
        }
        let own = g.own.as_secs_f64() * 1000.0;
        if self.role == Role::Look && self.step > 18 + 53 {
            godot_print!(
                "SMOKE: before step {}: {own:.1} ms of our own",
                self.step - 18
            );
        }
        self.slowest = self.slowest.max(own);
        // (How long there is no music at all while somebody plays.)
        let music = g.audio.loops().any(|n| n.starts_with("music/"));
        self.silent.0 = if music || g.run.is_none() {
            0.0
        } else {
            self.silent.0 + self.t - self.silent.2
        };
        self.silent.2 = self.t;
        // (Where one was, twice a second, and how long this client stood still by the clock of the wall.)
        let now = std::time::Instant::now();
        let gap = now.duration_since(self.seen_at).as_secs_f32();
        self.seen_at = now;
        if gap > 0.05 {
            self.gaps.push_back((self.t, gap));
        }
        // What a long frame was made of. (How long this thread ran, and how long it waited for a processor, the system tells.)
        let ran = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
        let ran: Vec<f64> = ran
            .split(' ')
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        let ran = [ran.first(), ran.get(1)].map(|n| n.copied().unwrap_or(0.0) / 1e6);
        let since = [ran[0] - self.ran[0], ran[1] - self.ran[1]];
        self.ran = ran;
        if gap > 0.1 && self.playing && g.hud.dark <= 0.0 && g.run.is_some() {
            let fights = g.run.as_ref().is_some_and(|r| r.calm < 1.0);
            let p = g.parts.map(|x| x.round());
            godot_print!(
                "SMOKE: long frame at {:.1} s, fighting {fights}: {:.0} ms by the wall; this thread ran {:.0} ms and waited {:.0} ms for a processor; our last step {own:.0} ms: test {}, world {}, saving {}, picture {}, writing {}, sounds {}",
                self.t,
                gap * 1000.0,
                since[0],
                since[1],
                p[0],
                p[1],
                p[2],
                p[3],
                p[4],
                p[5]
            );
        }
        if let Some(r) = g.run.as_ref().filter(|_| self.t > self.placed + 0.5) {
            self.placed = self.t;
            self.recent.push_back((self.t, 0.0, r.hero.pos));
        }
        let old = self.t - 12.0;
        self.recent.retain(|x| x.0 > old);
        self.gaps.retain(|x| x.0 > old);
        if self.silent.0 > self.silent.1 {
            self.silent.1 = self.silent.0;
        }
        self.all_heard.extend(g.audio.loops().map(str::to_owned));
        if g.loaded.is_some_and(|l| l.2.is_none()) {
            self.frames.push((0, self.frame.elapsed().as_millis(), 0));
        }
        if std::mem::take(&mut self.pressed) {
            let h = g.run.as_ref().map(|r| (r.hero.act, r.hero.vel.len()));
            let shown = g.stage.me.and_then(|m| g.view.figure(m)?.act).map(|a| a.0);
            let ok = h.is_some_and(|h| h.0 == HeroAct::Dodge && h.1 > 1.0);
            if let (Some((x, z)), Some(r)) = (self.turned.take(), &g.run) {
                // (Where one wants to go now, not where one was going.)
                let v = r.hero.vel;
                if (v.x * x + v.z * z) < v.len() * 0.95 {
                    let s = format!("a dodge goes the wrong way: {v:?} instead of {x} {z}");
                    return self.end(g, Err(s));
                }
                godot_print!("SMOKE: a dodge goes where one turns to: {v:?}");
            }
            if !ok || shown != Some(crate::view::Act::Roll) {
                let s =
                    format!("a dodge does not begin in the frame of the press: {h:?}, {shown:?}");
                self.end(g, Err(s));
            }
        }
    }

    pub fn before(&mut self, g: &mut Game, dt: f32) {
        let whole = std::mem::replace(&mut self.frame, std::time::Instant::now()).elapsed();
        if let Some(f) = self.frames.last_mut().filter(|f| f.0 == 0) {
            *f = (whole.as_millis(), f.1, g.own.as_millis());
        }
        for b in std::mem::take(&mut self.release) {
            g.buttons.up(b);
        }
        self.t += dt;
        self.wait -= dt;
        if self.done.is_some() {
            return;
        }
        if self.t > self.limit {
            let at = g
                .run
                .as_ref()
                .map(|r| (r.hero.pos, r.session.mirror.area.cleared));
            let s = format!(
                "not done after {:.0} s, at step {}, {at:?}",
                self.t, self.step
            );
            return self.end(g, Err(s));
        }
        let fights = self.groups;
        self.broken.step(g, dt, fights);
        match self.role {
            Role::Tapes => return self.play_tapes(g, dt),
            Role::Maps => return self.load_maps(g),
            Role::Pad => return self.by_pad(g),
            _ => {}
        }
        self.record(g);
        if self.shows(g, dt) {
            return;
        }
        if let Some(b) = self.bout.as_mut().filter(|_| self.playing) {
            b.step(g, self.t, dt);
            let (shot, over) = (b.shot.take(), b.over);
            if let Some(n) = shot {
                self.shot(&n);
            }
            if over && self.done.is_none() {
                self.end(g, Ok("every skill was used".into()));
            }
        }
        if self.wait > 0.0 {
            return;
        }
        if !self.playing {
            self.walk_menus(g);
            return;
        }
        if self.dealer.is_some() {
            return self.deal(g, dt);
        }
        if self.doors.is_some() {
            return self.doors(g);
        }
        if self.gates.is_some() {
            return self.gates(g, dt);
        }
        if self.tour.is_some() {
            return self.tour(g, dt);
        }
        let meant = self.meant.take();
        let mashes = self.player.who == Who::Masher;
        let ok = self.player.before(g, meant, dt);
        self.bot.careless = self.player.who == Who::Careless || self.player.gives_in();
        if mashes && self.player.who != Who::Masher {
            // (What counts is what comes now.)
            self.hurt = (0.0, 0.0);
            godot_print!("SMOKE: all keys were pressed; from here on it is played");
        }
        let ok = ok.and_then(|()| self.player.check(g, dt));
        if let Err(s) = ok {
            return self.end(g, Err(s));
        }
        // (The quitter is at the title now and then, the masher anywhere.)
        // (Whoever falls often is asked whether it shall be gentler. The bots say no: they are here to see how it is.)
        if matches!(g.screen, Screen::Ask { .. })
            && self.role != Role::Look
            && !self.player.by_hand()
        {
            self.asked += dt;
            if self.asked > 1.0 {
                godot_print!("SMOKE: asked whether it shall be gentler, and says no");
                g.go(Screen::None);
            }
        } else {
            self.asked = 0.0;
        }
        if g.run.is_some() {
            self.watch(g, dt);
            if g.run.as_ref().is_some_and(|r| r.session.tape.is_some()) {
                return;
            }
            if let Some(rarity) = self.sells.take() {
                g.act(super::menus::Do::SellAll(rarity, None));
                g.go(Screen::None);
            }
            if let Some(msg) = self.door.take() {
                // (Through the dark, as everybody.)
                g.going.get_or_insert((0.0, msg));
            }
            self.wear(g);
            self.seek(g, dt);
        }
    }

    /// What this area still has, once a second; and where to go for it, if nothing is to be left out.
    fn seek(&mut self, g: &Game, dt: f32) {
        self.look_in -= dt;
        if let Some((to, left)) = &mut self.goes {
            *left -= dt;
            if *left <= 0.0 {
                self.gave_up.push(*to);
            }
            if *left <= 0.0 || g.run.as_ref().is_some_and(|r| r.hero.pos.dist(*to) < 1.4) {
                // (There: a moment to open it, or to listen.)
                *left = left.min(2.0);
            }
        }
        if self.goes.is_some_and(|x| x.1 <= 0.0) {
            self.goes = None;
        }
        if self.look_in > 0.0 {
            self.bot.errand = self.goes.map(|x| x.0);
            return;
        }
        self.look_in = 1.0;
        let Some(r) = &g.run else { return };
        let m = &r.session.mirror;
        let Some(a) = g.content.area(m.area.area) else {
            return;
        };
        use knell_sim::FindKind as F;
        let mut open: Vec<(V2, String)> = Vec::new();
        for (i, f) in a.def.finds.iter().enumerate() {
            let left = match f.kind {
                F::Note => !r.heard.contains(&f.text),
                _ => !m.found.contains(&(i as u8)),
            };
            if left {
                open.push((f.at, format!("{:?}", f.kind).to_lowercase()));
            }
        }
        for (p, say) in m.people(&g.content, r.hero.pos) {
            if say.is_some_and(|s| !r.heard.contains(&s.text)) {
                open.push((p.at, format!("talk with {}", p.who)));
            }
        }
        let mut count = std::collections::BTreeMap::<&str, u32>::new();
        open.iter()
            .for_each(|o| *count.entry(&o.1).or_default() += 1);
        let undone = a.def.events.iter().enumerate();
        let undone = undone.filter(|(i, _)| {
            m.events
                .get(*i)
                .is_none_or(|e| e.0 != knell_protocol::EventState::Done)
        });
        let undone: Vec<&str> = undone.map(|(_, e)| e.key.as_str()).collect();
        let packs = (0..a.def.groups.len()).filter(|i| m.area.cleared >> i & 1 == 0);
        self.leaves = format!("{count:?}, not done {undone:?}, packs {}", packs.count());
        if self.player.who != Who::Thorough || self.goes.is_some() || r.calm < 0.5 {
            self.bot.errand = self.goes.map(|x| x.0).filter(|_| r.calm >= 0.5);
            return;
        }
        // The nearest that can be got to, in turn. (Pots and gold only on the way.)
        let gave_up = |p: &V2| self.gave_up.iter().any(|g| g.dist(*p) < 1.6);
        open.retain(|(p, k)| {
            let small = matches!(k.as_str(), "pot" | "gold");
            !gave_up(p) && (!small || p.dist(r.hero.pos) < 12.0)
        });
        open.sort_by(|x, y| x.0.dist(r.hero.pos).total_cmp(&y.0.dist(r.hero.pos)));
        let ways = a.ground.flow(r.hero.pos, m.area.open, 2000.0);
        let to = open.iter().find(|(p, _)| {
            let beside = a.ground.free(*p, 0.5, m.area.open);
            ways.next(beside).is_some() || beside.dist(r.hero.pos) < 2.0
        });
        self.goes = to.map(|(p, _)| (a.ground.free(*p, 0.5, m.area.open), 40.0));
        self.bot.errand = self.goes.map(|x| x.0);
    }

    /// Between fights: spends points, puts on what is rarer.
    fn wear(&mut self, g: &mut Game) {
        let Some(r) = &mut g.run else { return };
        let quiet = r.calm > 1.5 && !r.hero.downed;
        if !quiet
            || !matches!(
                self.player.who,
                Who::Good | Who::Pad | Who::Desk | Who::Quitter | Who::Thorough | Who::Weak
            )
        {
            return;
        }
        if self.bout.is_none() {
            self.bot.learn(&g.content, &mut r.hero);
        }
        let c = g.content.clone();
        // With `--wears=1`: in each area something else of what has a sound of its own, so that all of it is heard once.
        let here = r.session.mirror.area.area;
        if let Some((area, n)) = &mut self.wears
            && *area != Some(here)
        {
            let charms = [
                "ember_tin",
                "weathercock",
                "stove_door",
                "straw_man",
                "bellows_charm",
                "bag_of_chaff",
                "windfall_core",
            ];
            let wanted = [
                "reeves_scale",
                "rooks_quill",
                "jorys_button",
                charms[*n % charms.len()],
            ];
            (*area, *n) = (Some(here), *n + 1);
            let level = r.hero.save.sheet.level;
            let before = r.hero.save.worn.len();
            for key in wanted {
                let relic = c.loot.relics.iter().find(|x| x.key == key);
                let base = c
                    .loot
                    .bases
                    .iter()
                    .find(|b| relic.map_or(b.key == key, |x| x.slot == b.slot));
                let Some(b) = base else { continue };
                let item = knell_protocol::Item {
                    base: b.id,
                    rarity: 4,
                    level,
                    affixes: Default::default(),
                    relic: relic.map_or(0, |x| x.id),
                };
                let _ = r.hero.wear(item);
            }
            // (Put there by hand: nothing is missing, and nothing is too many.)
            r.began += r.hero.save.worn.len() - before;
        }
        let slot = |i: &knell_protocol::Item| knell_sim::loot::describe(&c.loot, i).map(|d| d.slot);
        let better = r.hero.save.pack.iter().position(|i| {
            let worn = slot(i).and_then(|s| crate::logic::bag::worn(&c, &r.hero, s));
            worn.is_none_or(|w| (i.rarity, i.level) > (w.rarity, w.level))
        });
        if let Some(i) = better {
            crate::logic::bag::put_on(&mut r.hero, i);
        }
    }

    /// From the title into the game, as a player would: by keys (or the pad).
    fn walk_menus(&mut self, g: &mut Game) {
        self.wait = 0.12;
        let n = self.step;
        self.step += 1;
        match n {
            0 => {
                self.wait = 2.0;
                if self.player.who == Who::Weak {
                    g.settings.ease = 0;
                }
                if let Some((key, level)) = self.begin.clone()
                    && let Err(e) = Self::somebody_at(g, &key, level, self.role == Role::Join)
                        .and_then(|()| {
                            if self.video.is_some() {
                                self.guise(g, &self.guise.clone())?;
                            }
                            if self.dealer.is_some() {
                                self.furnish(g)?;
                            }
                            if self.tour.is_some() || self.gates.is_some() || self.doors.is_some() {
                                Self::all_ways(g, self.gates.is_some() || self.doors.is_some())?;
                            }
                            if self.doors.is_some() {
                                doors::with_friends_at_home(g, &key)?;
                            }
                            Ok(())
                        })
                {
                    self.end(g, Err(e));
                }
            }
            // (`--parts`: out of the friend's world, a little alone in one's own, and to the title.)
            PARTS.. => {
                let state = g.run.as_ref().map(|r| r.session.state());
                let alone = matches!(state, Some(State::Alone));
                if g.run.is_none() && g.screen == Screen::Title {
                    let s = "left the friend's world by the menu, and then to the title".into();
                    self.end(g, Ok(s));
                } else if n > PARTS + 400 {
                    self.end(g, Err(format!("can't leave: {state:?}, {:?}", g.ui.names)));
                } else if matches!(g.screen, Screen::Ask { .. }) && n % 2 == 1 {
                    // (Side by side, not one below the other.)
                    let yes = g.ui.names.get(g.ui.focus).is_some_and(|n| n == "Yes");
                    self.press(g, if yes { ENTER } else { Button::Key(key::RIGHT) });
                } else if g.screen == Screen::None && alone && n < PARTS + 200 {
                    // (So long that it is saved a few times.)
                    if n == PARTS + 199 {
                        self.shot("left");
                    }
                } else if g.screen == Screen::None && n.is_multiple_of(6) {
                    self.press(g, ESC);
                } else if g.screen == Screen::Pause && n % 2 == 1 {
                    self.choose(
                        g,
                        if alone {
                            "To the title"
                        } else {
                            "Leave this game"
                        },
                    );
                }
            }
            1 => self.shot("title"),
            2 => self.press(g, ENTER),
            3 => {
                self.shot("wardens");
                if g.screen != Screen::Wardens {
                    self.end(g, Err("Play did not lead to the wardens".into()));
                }
            }
            4 => self.press(g, ENTER),
            5 if matches!(g.screen, Screen::NewWarden { .. }) => {
                let name = match self.role {
                    Role::Join => "Bryn",
                    _ => "Ada",
                };
                g.buttons.typed.extend(name.chars());
                if let Screen::NewWarden { look, .. } = &mut g.screen {
                    // (Not by chance here: the pictures are to be the same each time.)
                    let o = crate::view::outfit::Outfit::plain(self.cloak);
                    *look = o.on(self.cloak & 1, self.cloak, self.cloak).first();
                }
            }
            6 if matches!(g.screen, Screen::NewWarden { .. }) => {
                self.shot("new_warden");
            }
            12 if matches!(g.screen, Screen::NewWarden { .. }) => self.press(g, ENTER),
            5..=13 => {}
            14 => {
                if g.run.is_none() || g.screen != Screen::None {
                    return self.end(g, Err("no game has begun".into()));
                }
                let saved = matches!(g.saves.load(0), Place::Taken(_));
                if !saved {
                    return self.end(g, Err("the new warden was not saved".into()));
                }
                if let Some(r) = &g.run {
                    let s = &r.hero.save;
                    let things = s.pack.len() + s.worn.len() + s.stash.len();
                    godot_print!(
                        "SMOKE: begins at level {} with {things} things",
                        s.sheet.level
                    );
                }
                self.wait = 1.4;
            }
            15 => {
                self.shot("start");
                let b = if self.pad {
                    Button::Pad(0)
                } else {
                    Button::Key(key::SPACE)
                };
                if self.video.is_none() || self.dealer.is_some() {
                    if !self.is_broken("dodge") {
                        self.press(g, b);
                    }
                    self.pressed = true;
                }
            }
            16 if self.role == Role::Solo => self.playing = true,
            // The other roles go on through the menu.
            16 => self.press(g, ESC_OR_START[usize::from(self.pad)]),
            17 => {
                self.shot("pause");
                if g.screen != Screen::Pause {
                    self.end(g, Err("no menu".into()));
                }
            }
            _ => match self.role {
                Role::Host => self.open_world(g, n - 18),
                Role::Join => self.join_world(g, n - 18),
                _ => self.look(g, n - 18),
            },
        }
    }

    /// Puts a warden into the first place who has come as far as this area, with things of their level.
    fn somebody_at(g: &mut Game, key: &str, level: u8, guest: bool) -> Result<(), String> {
        let a = g.content.area_by_key(key).ok_or(format!("no area {key}"))?;
        let mut c = crate::logic::saves::Character::new("Ada", 0);
        let s = &mut c.save;
        s.sheet.level = level;
        s.at = Some((a.def.id, 0));
        s.ways = vec![(a.def.id, 1)];
        // What had to be done before one could come here.
        for b in g.content.areas.iter().take_while(|b| b.def.key != key) {
            for e in b.def.events.iter().filter(|e| e.story && !e.side) {
                s.story.insert(format!("{}/{}", b.def.key, e.key), 1);
            }
        }
        // (What has fallen on the way so far, the best of it worn, and the points spent: as in crates/sim/tests/slow.rs.)
        let seed = if guest { 9 } else { 5 };
        let mut rng = knell_sim::geom::Rng::new(seed);
        let content = g.content.clone();
        let n = (2 * u32::from(level)).min(14) * u32::from(level > 1);
        let found =
            (0..n).filter_map(|_| knell_sim::loot::roll(&content.loot, level, (0, 1.0), &mut rng));
        let mut h = Hero::new(content.clone(), c.save.clone(), seed);
        let mut bot = Bot::new(seed);
        bot.branch = Some(knell_sim::Branch::Blade);
        bot.tidy(&content, &mut h, found.collect());
        c.save = h.save.clone();
        g.saves.store(0, &c)?;
        g.places = g.saves.all();
        Ok(())
    }

    /// Goes down the list to the button with this name and presses it. `true` when it has been pressed.
    fn choose(&mut self, g: &mut Game, name: &str) -> bool {
        let at = g.ui.names.get(g.ui.focus).is_some_and(|n| n == name);
        if !at && !g.ui.names.iter().any(|n| n == name) {
            let s = format!("no button \"{name}\" among {:?}", g.ui.names);
            self.end(g, Err(s));
            return false;
        }
        self.press(g, if at { ENTER } else { DOWN });
        at
    }

    fn open_world(&mut self, g: &mut Game, n: usize) {
        match n {
            0..=5 if g.screen == Screen::Pause => {
                // (On every second step, so that the key is up in between; until it is there.)
                if self.choose(g, "Invite friends") {
                    self.step = 18 + 5;
                } else if self.done.is_none() {
                    self.step = 18;
                }
            }
            6 if !matches!(g.screen, Screen::Invite { .. }) => {
                self.end(g, Err("Invite is not where it should be".into()));
            }
            6 => {
                self.shot("invite");
                self.press(g, DOWN);
            }
            8 => self.press(g, ENTER),
            9.. => {
                let code = g
                    .run
                    .as_ref()
                    .and_then(|r| r.session.hosting())
                    .and_then(|h| h.code);
                let Some(code) = code else {
                    // (Trying again: the server may need a moment.)
                    return;
                };
                if !self.taken.contains("code") {
                    self.shot("invite_open");
                    self.taken.insert("code".into());
                    let file = format!("{}.tmp", self.code_file);
                    let ok = std::fs::write(&file, code)
                        .and_then(|()| std::fs::rename(&file, &self.code_file));
                    if ok.is_err() {
                        return self.end(g, Err("the code could not be handed over".into()));
                    }
                }
                if g.screen == Screen::None {
                    self.playing = true;
                } else {
                    self.press(g, ESC);
                }
            }
            _ => {}
        }
    }

    fn join_world(&mut self, g: &mut Game, n: usize) {
        match n {
            0..=7 if g.screen == Screen::Pause => {
                if self.choose(g, "Join a friend") {
                    self.step = 18 + 7;
                } else if self.done.is_none() {
                    self.step = 18;
                }
            }
            8 if !matches!(g.screen, Screen::Join { .. }) => {
                self.end(g, Err("Join is not where it should be".into()));
            }
            8 => {
                let Ok(code) = std::fs::read_to_string(&self.code_file) else {
                    self.step -= 1;
                    return;
                };
                // (With a pad on the keyboard on the screen, sign by sign.)
                if self.pad {
                    let done = match &g.screen {
                        Screen::Join { typed, .. } => typed.chars().count(),
                        _ => 0,
                    };
                    let open = g.ui.writing_on.open.as_ref();
                    let next = code
                        .chars()
                        .filter(|c| *c != '-' && !c.is_whitespace())
                        .nth(done);
                    let way = match (next, open) {
                        (Some(c), Some(o)) => o.keys.way_to(crate::logic::keyboard::Key::Sign(c)),
                        (Some(_), None) => None,
                        (None, _) => return self.press(g, Button::Pad(6)),
                    };
                    let Some(way) = way else {
                        return self.end(g, Err("the code can't be written with the pad".into()));
                    };
                    let cross = [((-1, 0), 13), ((1, 0), 14), ((0, -1), 11), ((0, 1), 12)];
                    let b = cross.iter().find(|c| c.0 == way).map_or(0, |c| c.1);
                    self.press(g, Button::Pad(b));
                    self.step -= 1;
                    return;
                }
                g.buttons.typed.extend(code.trim().chars());
            }
            10 => self.press(g, ENTER),
            // The first time somebody changes their mind on the way: back to the title, and once more.
            11 if self.player.who == Who::Quitter && !self.fled => {
                self.fled = true;
                if !g.run.as_ref().is_some_and(|r| r.session.is_joining()) {
                    return self.end(g, Err("nobody is on the way".into()));
                }
                g.act(super::Do::ToTitle);
                if g.run.is_some() || g.screen != Screen::Title {
                    return self.end(g, Err("could not leave while joining".into()));
                }
                godot_print!("SMOKE: left while joining");
                self.step = 2;
            }
            11.. => {
                let state = g.run.as_ref().map(|r| r.session.state());
                if matches!(state, Some(State::Away { .. })) && g.screen == Screen::None {
                    self.playing = true;
                } else if !g.trouble.is_empty() {
                    let s = g.trouble.clone();
                    self.end(g, Err(format!("could not join: {s}")));
                }
            }
            _ => {}
        }
    }

    /// The bag, the tabs and the menu with a mouse and with a pad: what they do comes as events, through the engine.
    fn hands(&mut self, g: &mut Game, n: usize) -> Result<(), String> {
        const A: i32 = 0;
        const B: i32 = 1;
        const SELECT: i32 = 4;
        const START: i32 = 6;
        const LB: i32 = 9;
        const RB: i32 = 10;
        let k = g.hud.scale();
        let bag = g.ui.regions.iter().find(|r| r.name == "bag").copied();
        let (top, all) = g.ui.shelves.bag_at();
        let at = |x: f32, y: f32| Vector2::new(x, y) * k;
        let rows = all.div_ceil(bag.map_or(8, |r| r.cols));
        let bar = |part: f32| {
            let [x, y, w, h] = bag.map_or([0.0; 4], |r| r.at);
            at(x + w - 3.0, y + h * part)
        };
        let mut input = godot::classes::Input::singleton();
        let mut send = |e: Gd<InputEvent>| input.parse_input_event(&e);
        let moved = |p: Vector2| {
            let mut e = InputEventMouseMotion::new_gd();
            e.set_position(p);
            e.upcast::<InputEvent>()
        };
        let mouse = |p: Vector2, n: i32, on: bool| {
            let mut e = InputEventMouseButton::new_gd();
            e.set_position(p);
            e.set_button_index(MouseButton::from_ord(n));
            e.set_pressed(on);
            e.upcast::<InputEvent>()
        };
        let pad = |n: i32, on: bool| {
            let mut e = InputEventJoypadButton::new_gd();
            e.set_button_index(JoyButton::from_ord(n));
            e.set_pressed(on);
            e.upcast::<InputEvent>()
        };
        let trigger = |v: f32| {
            let mut e = InputEventJoypadMotion::new_gd();
            e.set_axis(JoyAxis::TRIGGER_RIGHT);
            e.set_axis_value(v);
            e.upcast::<InputEvent>()
        };
        let ok = |good: bool, s: &str| {
            if good {
                Ok(())
            } else {
                Err(format!("{s} (row {top} of {all} things)"))
            }
        };
        match n {
            66 => {
                ok(
                    bag.is_some() && top == 0,
                    "the bag does not begin at the top",
                )?;
                send(moved(bar(0.01)));
                send(mouse(bar(0.01), 1, true));
            }
            67 => send(moved(bar(0.5))),
            68 => {
                let half = rows / 2;
                ok(
                    top.abs_diff(half) < half / 4 + 2,
                    "the bar does not follow the hand",
                )?;
                send(moved(bar(0.99)));
            }
            69 => {
                ok(top + 9 > rows, "the bar does not lead to the end")?;
                send(mouse(bar(0.99), 1, false));
                self.kept = top;
            }
            70 => {
                // (Let go: from now on it stays where it is.)
                send(moved(bar(0.3)));
                let [x, y, ..] = bag.map_or([0.0; 4], |r| r.at);
                send(mouse(at(x + 20.0, y + 20.0), 4, true));
                send(mouse(at(x + 20.0, y + 20.0), 4, false));
            }
            71 => {
                ok(
                    top + 1 == self.kept || top == self.kept,
                    "it was let go, and still moves",
                )?;
                let [x, y, ..] = bag.map_or([0.0; 4], |r| r.at);
                send(moved(at(x + 20.0, y + 20.0)));
                send(mouse(at(x + 20.0, y + 20.0), 4, true));
                send(mouse(at(x + 20.0, y + 20.0), 4, false));
                self.kept = top;
            }
            72 => {
                ok(top < self.kept, "the wheel does nothing")?;
                self.kept = top;
                send(pad(8, true));
                send(pad(8, false));
            }
            73 => {
                let by = g.settings.bag_order.by;
                ok(
                    by == crate::logic::shelf::By::Rarity && g.buttons.pad,
                    "RS does not sort",
                )?;
                send(pad(7, true));
                send(pad(7, false));
            }
            74 => {
                ok(
                    g.settings.bag_order.turned,
                    "LS does not turn the order round",
                )?;
                self.kept = top;
                send(trigger(1.0));
            }
            75 => {
                ok(
                    top != self.kept || rows < 8,
                    "the trigger does not turn the page",
                )?;
                send(trigger(0.0));
                // (From the top: farther down the cross goes up through the things first.)
                g.ui.shelves.all_seen();
                g.ui.focus = bag.map_or(0, |r| r.first);
            }
            // With the cross to a button that drops a whole quality, and pressed: it asks, and stands on No.
            76 => {
                let of = g.content.loot.rarities[0].name.as_str();
                let i = g.ui.names.iter().position(|n| n.starts_with(of));
                let i = i.ok_or("no button for a whole quality")?;
                self.tries += 1;
                if self.tries > 40 {
                    let on = g.ui.names.get(g.ui.focus);
                    return Err(format!(
                        "the cross stays on {on:?}, and the button is {:?}",
                        g.ui.names[i]
                    ));
                }
                match g.ui.way_to(i).ok_or("the cross does not lead there")? {
                    (0, 0) => {
                        self.kept = all;
                        send(pad(0, true));
                        send(pad(0, false));
                    }
                    way => {
                        let cross = [((-1, 0), 13), ((1, 0), 14), ((0, -1), 11), ((0, 1), 12)];
                        let b = cross.iter().find(|c| c.0 == way).map_or(12, |c| c.1);
                        send(pad(b, true));
                        send(pad(b, false));
                        self.step -= 1;
                    }
                }
            }
            77 => {
                let asks = matches!(g.screen, Screen::Ask { .. });
                let no = g.ui.names.get(g.ui.focus).is_some_and(|n| n == "No");
                ok(asks && no, "it does not ask, or stands on Yes")?;
                self.shot("drop_all_asks");
            }
            78 => {
                send(pad(0, true));
                send(pad(0, false));
            }
            79 => {
                let back = matches!(g.screen, Screen::Bag { .. });
                ok(back && all == self.kept, "No is not no")?;
                send(pad(RB, true));
            }
            // The tabs: pressed, held, and let go; the button that opened the window must not close it.
            80 => {
                ok(
                    matches!(g.screen, Screen::Skills { .. }),
                    "RB does not lead to the skills",
                )?;
                send(pad(RB, false));
                send(pad(B, true));
                send(pad(B, false));
            }
            81 => {
                ok(g.screen == Screen::None, "B does not close the window")?;
                send(pad(SELECT, true));
            }
            82 => {
                ok(
                    matches!(g.screen, Screen::Skills { .. }),
                    "Select does not open the last tab, or not for long",
                )?;
                send(pad(SELECT, false));
            }
            // The skills, with nothing but the pad: a slot, another skill into it, a variant of that.
            83 => {
                let open = matches!(g.screen, Screen::Skills { .. });
                ok(open, "the window has closed by itself")?;
                self.shot("tab_skills");
                self.focus(g, "Slot 2")?;
                send(pad(A, true));
                send(pad(A, false));
            }
            84 => {
                let chosen = matches!(g.screen, Screen::Skills { slot: 1, .. });
                ok(chosen, "A on a slot does not choose it")?;
                self.focus(g, "Coffin Lid")?;
                send(pad(A, true));
                send(pad(A, false));
            }
            85 => {
                let h = g.run.as_ref().map(|r| &r.hero);
                let there = h.is_some_and(|h| h.save.skills.slots[1] == 5);
                // (Whoever begins again beside an enemy may not change anything, and that is right.)
                let quiet = g
                    .run
                    .as_ref()
                    .is_some_and(|r| r.hero.may_change(&r.session.mirror));
                self.beset = !there && !quiet;
                ok(
                    there || self.beset,
                    "A on a skill does not put it into the slot",
                )?;
                let waits = h.is_some_and(|h| !h.ready(1));
                ok(
                    waits || self.beset,
                    "what has just come into a slot is ready",
                )?;
                self.focus(g, "Shut Fast")?;
                send(pad(A, true));
                send(pad(A, false));
            }
            86 => {
                let h = g.run.as_ref().map(|r| &r.hero);
                let there = h.is_some_and(|h| h.skill_in(1) == Some((5, 1)));
                ok(there || self.beset, "A on a variant does not choose it")?;
                self.shot("tab_skills_changed");
                // (Not learned yet: nothing happens.)
                self.focus(g, "Slammed Shut")?;
                send(pad(A, true));
                send(pad(A, false));
            }
            87 => {
                let h = g.run.as_ref().map(|r| &r.hero);
                let still = h.is_some_and(|h| h.skill_in(1) == Some((5, 1)));
                ok(still || self.beset, "something that is not known was taken")?;
                self.shot("tab_skills_unknown");
                self.focus(g, "Black Ribbon")?;
            }
            88 => {
                self.shot("tab_skills_new");
                send(pad(RB, true));
                send(pad(RB, false));
            }
            89 => {
                ok(g.screen == Screen::Tree, "RB does not lead on to the tree")?;
                // (The cross alone leads to each node, from wherever one is.)
                for n in &g.content.clone().growth.tree {
                    self.focus(g, &n.name)?;
                }
                send(pad(LB, true));
                send(pad(LB, false));
            }
            90 => {
                ok(
                    matches!(g.screen, Screen::Skills { .. }),
                    "the window has closed by itself",
                )?;
                self.shot("tab_skills");
                for _ in 0..2 {
                    send(pad(LB, true));
                    send(pad(LB, false));
                }
            }
            // (Two presses within one frame are one.)
            91 => {
                let bag = matches!(g.screen, Screen::Bag { .. });
                ok(bag, "LB does not lead back to the bag")?;
                self.shot("tab_bag");
                send(pad(LB, true));
                send(pad(LB, false));
            }
            92 => {
                ok(
                    g.screen == Screen::Party,
                    "LB does not lead round to the friends",
                )?;
                self.shot("tab_friends");
                send(pad(SELECT, true));
                send(pad(SELECT, false));
            }
            93 => {
                ok(g.screen == Screen::None, "Select does not close the window")?;
                send(pad(START, true));
            }
            94 => {
                ok(g.screen == Screen::Pause, "Start does not open the menu")?;
                self.shot("start_menu");
                send(pad(START, false));
            }
            95 => {
                ok(g.screen == Screen::Pause, "the menu has closed by itself")?;
                let gone = ["Bag", "Skills", "Tree", "Map", "Diary", "Trade"];
                let old = g.ui.names.iter().any(|n| gone.contains(&n.as_str()));
                ok(!old, "what is in the window is in the menu, too")?;
                send(pad(B, true));
                send(pad(B, false));
            }
            96 => {
                ok(g.screen == Screen::None, "B does not close the menu")?;
                self.by_hand = false;
            }
            _ => {}
        }
        Ok(())
    }

    /// Leads the focus to the thing with this name. There has to be a way to it by the cross alone.
    fn focus(&mut self, g: &mut Game, name: &str) -> Result<(), String> {
        let to = g.ui.names.iter().position(|n| n == name);
        let to = to.ok_or_else(|| format!("there is no {name}"))?;
        if g.ui.way_to(to).is_none() {
            return Err(format!("the cross does not lead to {name}"));
        }
        g.ui.focus = to;
        Ok(())
    }

    /// Pictures of the screens, with something in the bag.
    fn look(&mut self, g: &mut Game, n: usize) {
        // (What is on the screen now was put there by the step before.)
        if let Err(e) = pad::all_reached(g) {
            return self.end(g, Err(format!("at {n}: {e}")));
        }
        match n {
            0 => {
                if let Some(r) = &mut g.run {
                    let mut rng = knell_sim::geom::Rng::new(5);
                    let loot = &g.content.loot;
                    for i in 0..13 {
                        let item = knell_sim::loot::roll(loot, 6, (i % 5, 1.0), &mut rng);
                        r.hero.save.pack.extend(item);
                    }
                    for i in [0, 1, 2, 5] {
                        crate::logic::bag::put_on(&mut r.hero, i);
                    }
                }
                self.press(g, ESC);
            }
            2 => g.act(super::Do::Go(Screen::Bag { at: 0 })),
            3..=9 if n % 2 == 1 => self.press(g, Button::Key(key::RIGHT)),
            // Somebody who wears nothing yet, looks at three things and puts them on.
            10 => {
                if let Some(r) = &mut g.run {
                    let s = &mut r.hero.save;
                    let worn = std::mem::take(&mut s.worn);
                    s.pack.splice(0..0, worn);
                    s.pack.truncate(24);
                    r.hero.dress();
                }
                self.wait = 0.6;
            }
            11 => {
                self.shot("bag");
                self.naked = g.stage.wears;
            }
            12 => {
                // One thing for each place, by its number in `loot.json`.
                for base in [2, 11, 21, 31, 41] {
                    let Some(r) = &mut g.run else { break };
                    let mut item = r.hero.save.pack[0].clone();
                    (item.base, item.rarity, item.relic) = (base, 2, 0);
                    item.affixes = Default::default();
                    r.hero.save.pack.insert(0, item);
                    g.act(super::Do::PutOn(0));
                }
                self.wait = 0.6;
            }
            13 => {
                if g.stage.wears == self.naked {
                    return self.end(g, Err("new clothes are not seen".into()));
                }
                self.shot("bag_dressed");
            }
            14..=15 => {
                let tab = n - 12;
                g.act(super::Do::Go(Screen::Settings {
                    tab,
                    bind: None,
                    from_title: false,
                }));
            }
            _ => {}
        }
        if (14..=15).contains(&n) {
            self.wait = 0.2;
        }
        match n {
            16 => {
                g.act(super::Do::Go(Screen::Settings {
                    tab: 0,
                    bind: None,
                    from_title: false,
                }));
            }
            17 => self.shot("settings_sound"),
            18 => g.act(super::Do::Go(Screen::Settings {
                tab: 1,
                bind: None,
                from_title: false,
            })),
            19 => self.shot("settings_picture"),
            20 => g.act(super::Do::Go(Screen::Settings {
                tab: 3,
                bind: None,
                from_title: false,
            })),
            21 => self.shot("settings_buttons"),
            36 => g.act(super::Do::Go(Screen::Settings {
                tab: 2,
                bind: None,
                from_title: false,
            })),
            37 => self.shot("settings_playing"),
            22 => {
                if let Some(r) = &mut g.run {
                    r.hero.save.sheet.level = 9;
                    r.hero.save.gold = 640;
                    // (Some of it learned, old and new, and two points left.)
                    r.hero.save.learned.clear();
                    for n in [1, 3, 39, 41, 35, 21] {
                        r.hero.learn(n);
                    }
                    r.hero.save.skills.slots = [1, 7, 3, 6];
                    r.hero.dress();
                    let some = r.hero.save.pack.split_off(6);
                    r.hero.save.stash.extend(some);
                    r.hero.save.ways = vec![(1, 7)];
                }
                g.act(super::Do::Go(Screen::Tree));
            }
            23 => self.press(g, DOWN),
            24 => self.shot("tree"),
            25 => {
                // (Chosen and seen in the same picture.)
                let new = g.ui.names.iter().position(|n| n == "Lit at Both Ends");
                g.ui.focus = new.unwrap_or(0);
                self.shot("tree_node");
            }
            26..=33 if n.is_multiple_of(2) => {
                g.act(super::Do::Go(Screen::Stone {
                    tab: (n - 26) / 2,
                    page: 0,
                    pick: Some(knell_sim::Place::Worn(0)),
                }));
            }
            27..=33 => self
                .shot(["stone_travel", "stone_stash", "stone_smith", "stone_nights"][(n - 27) / 2]),
            34 => {
                let typed = "7K3M-Q".into();
                g.act(super::Do::Go(Screen::Join {
                    typed,
                    from_title: false,
                }));
            }
            35 => self.shot("join"),
            // The largest of all stands before the warden: they are to be seen through him.
            38 => {
                g.act(super::Do::Play);
                if let Some(p) = g.view.hero_at() {
                    let at = p + Vector3::new(0.35, 0.0, 1.9);
                    g.view.spawn(crate::view::Kind::OldHarrow, at, 0.4);
                }
                self.wait = 0.8;
            }
            39 => self.shot("behind_old_harrow"),
            40 => g.act(super::Do::Go(Screen::Map { all: false })),
            41 => self.shot("map"),
            42 => {
                if let Some(r) = &mut g.run {
                    // (As if one had come as far as the Cloister.)
                    for (i, a) in g.content.areas.iter().take(5).enumerate() {
                        crate::logic::atlas::look_around(&mut r.seen, a, a.def.start);
                        for e in a.def.events.iter().filter(|e| e.story && i < 4) {
                            let of = format!("{}/{}", a.def.key, e.key);
                            if !e.side || i == 0 {
                                r.hero.save.story.insert(of, 1);
                            }
                        }
                    }
                }
                g.act(super::Do::Go(Screen::Map { all: true }));
            }
            43 => {
                self.shot("vale");
                self.wait = 0.2;
            }
            44 => {
                if let Some(r) = &mut g.run {
                    // (As if one had met everybody already.)
                    r.heard = g.content.texts.keys().cloned().collect();
                }
                g.act(super::Do::Go(Screen::Diary { page: 0 }));
            }
            45 => self.shot("diary"),
            46 => g.act(super::Do::Go(Screen::Stone {
                tab: 4,
                page: 0,
                pick: None,
            })),
            48 => self.shot("stone_mirror"),
            // Running to the right, and in one frame round and away: by keys, then by the stick.
            49 => {
                // (And the button for errands: of one that has been seen.)
                if let Some(r) = &mut g.run
                    && let Some(a) = g.content.area(r.session.mirror.area.area)
                    && let Some(e) = a.def.events.iter().find(|e| !e.story)
                {
                    atlas::look_around(&mut r.seen, a, e.points[0]);
                }
                g.act(super::Do::Play);
                g.buttons.down(Button::Key('D' as i32));
                self.wait = 0.5;
            }
            50 => {
                g.buttons.up(Button::Key('D' as i32));
                self.press(g, Button::Key('F' as i32));
                let to = if self.is_broken("turn") { 'D' } else { 'A' };
                self.press(g, Button::Key(to as i32));
                self.press(g, Button::Key(key::SPACE));
                (self.pressed, self.turned) = (true, Some((-1.0, 0.0)));
                self.wait = 1.6;
            }
            51 => {
                let words = g.guide.next.as_ref().map(|n| n.words.clone());
                // (Only where there is one: a warden whose game was killed may begin in any area.)
                let here = g.run.as_ref().map(|r| r.session.mirror.area.area);
                let area = here.and_then(|a| g.content.area(a));
                let e = area.and_then(|a| a.def.events.iter().find(|e| !e.story));
                let want = e.map(|e| g.content.words(&e.name).to_string());
                let shown = |want: &String| words.is_some_and(|w| w.starts_with(want));
                if !want.as_ref().is_none_or(shown) {
                    return self.end(g, Err("the errand that was chosen is not shown".into()));
                }
                g.buttons.axis(0, 1.0);
                self.wait = 0.5;
            }
            52 => {
                g.buttons.axis(0, 0.0);
                g.buttons.axis(1, -1.0);
                self.press(g, Button::Pad(0));
                (self.pressed, self.turned) = (true, Some((0.0, -1.0)));
                self.wait = 0.3;
            }
            // As many things as nobody has yet, and all the screens that show them.
            53 => {
                g.buttons.axis(1, 0.0);
                if let Some(r) = &mut g.run {
                    let mut rng = knell_sim::geom::Rng::new(8);
                    let loot = &g.content.loot;
                    let mut many = |n: usize| -> Vec<knell_protocol::Item> {
                        let one =
                            |i| knell_sim::loot::roll(loot, 4 + (i % 9) as u8, (0, 1.0), &mut rng);
                        (0..n).filter_map(one).collect()
                    };
                    let s = &mut r.hero.save;
                    (s.pack, s.stash) = (many(self.things), many(self.things));
                    let rule = |rarities: &[u8], on| knell_sim::SellRule {
                        on,
                        rarities: rarities.to_vec(),
                        ..Default::default()
                    };
                    s.rules = vec![rule(&[0], true), rule(&[0, 1], false)];
                    s.rules[1].below = Some(5);
                    s.rules[1].slots = vec![knell_sim::Slot::Gloves, knell_sim::Slot::Boots];
                    crate::logic::bag::sell_all(&mut r.hero, 3, None);
                }
                g.act(super::Do::Go(Screen::Bag { at: 0 }));
                self.slowest = 0.0;
            }
            54 => {
                let first = g.ui.names.iter().position(|n| n == "bag 0");
                let Some(first) = first else {
                    return self.end(g, Err("nothing is in the bag".into()));
                };
                g.ui.focus = first + 2;
                self.press(g, Button::Key('R' as i32));
            }
            55 => {
                if g.settings.bag_order.by != crate::logic::shelf::By::Rarity {
                    return self.end(g, Err("the key does not sort the bag".into()));
                }
                self.press(g, Button::Key(key::PAGE_DOWN));
            }
            56 => self.shot("bag_many"),
            57 => g.act(super::Do::Go(super::menus::STASH)),
            58 => self.shot("stash"),
            59 | 61 => {
                let at = (n == 61).then_some(1);
                g.act(super::Do::Go(Screen::Rules { at, from_bag: true }));
            }
            60 => self.shot("auto_sell"),
            62 => self.shot("auto_sell_change"),
            63 => g.act(super::Do::Go(Screen::Stone {
                tab: 1,
                page: 1,
                pick: None,
            })),
            64 => self.shot("buy_back"),
            // The same by events, as they come from a mouse and from a pad.
            65 => {
                self.by_hand = true;
                g.settings.bag_order = Default::default();
                g.ui.shelves.all_seen();
                g.act(super::Do::Go(Screen::Bag { at: 0 }));
            }
            // (An event needs a frame to arrive and another to be seen in the picture.)
            66..=96 if self.frames_to_go > 0 => {
                self.frames_to_go -= 1;
                self.step -= 1;
            }
            66..=96 => {
                self.frames_to_go = 3;
                if let Err(e) = self.hands(g, n) {
                    self.end(g, Err(format!("by events, at {n}: {e}")));
                }
            }
            // Something better, and something worse, on the ground.
            97 => {
                if let Some(r) = &mut g.run {
                    let mut rng = knell_sim::geom::Rng::new(21);
                    let at = r.hero.pos;
                    let item = knell_sim::loot::roll(&g.content.loot, 9, (3, 1.0), &mut rng);
                    if let Some(item) = item {
                        let beam = g.view.fx.loot(super::v3(at), super::stage::tier(&item));
                        let lies = super::stage::Lies { beam, free: false };
                        g.stage.loot.things.push((at, item, lies));
                    }
                }
                self.wait = 1.6;
            }
            98 => self.shot("ground"),
            // Two good things side by side: the one of which most gets better and worse.
            99 => {
                g.stage.loot.things.clear();
                if let Some(r) = &mut g.run {
                    let mut rng = knell_sim::geom::Rng::new(12);
                    let c = g.content.clone();
                    let mut one = |i| {
                        knell_sim::loot::roll(&c.loot, 7, (2 + usize::from(i % 3), 1.0), &mut rng)
                    };
                    let all: Vec<_> = (0..40u8).filter_map(&mut one).collect();
                    let h = &mut r.hero;
                    h.save.worn.clear();
                    for i in &all[..14] {
                        if super::cards::worn_instead(&c, h, i).is_none() {
                            h.wear(i.clone());
                        }
                    }
                    h.save.pack = all[14..].to_vec();
                    h.dress();
                    let told = |i: &knell_protocol::Item| {
                        let d = knell_sim::loot::describe(&c.loot, i)?;
                        let old = super::cards::worn_instead(&c, h, i)?;
                        let old = knell_sim::loot::describe(&c.loot, &old);
                        let all = crate::logic::compare::lines(&d, old.as_ref());
                        let better = all.iter().filter(|l| l.new > l.worn).count();
                        let worse = all.iter().filter(|l| l.new < l.worn).count();
                        Some(better.min(worse) * 10 + all.len())
                    };
                    let best = h.save.pack.iter().enumerate().max_by_key(|i| told(i.1));
                    self.kept = best.map_or(0, |b| b.0);
                }
                g.settings.bag_order = Default::default();
                g.act(super::Do::Go(Screen::Bag { at: 0 }));
                self.wait = 0.6;
            }
            100 => {
                // (The newest stands first.)
                let shown = g.run.as_ref().map_or(0, |r| r.hero.save.pack.len());
                let name = format!("bag {}", shown.saturating_sub(self.kept + 1));
                match g.ui.names.iter().position(|n| *n == name) {
                    Some(i) => g.ui.focus = i,
                    None => self.end(g, Err(format!("{name} is not to be seen"))),
                }
                self.wait = 0.4;
            }
            101 => self.shot("bag_compare"),
            102 => {
                let s = format!(
                    "the screens have been drawn; with {} things in the bag and in the stash a frame of ours took at most {:.1} ms",
                    self.things, self.slowest
                );
                self.end(g, Ok(s));
            }
            _ => {}
        }
    }

    /// What friends do for each other does not come up by chance in half a minute: both pour at once, and the guest
    /// is made weak, so that she goes down and is helped up.
    fn be_a_friend(&mut self, g: &mut Game) {
        let role = self.role;
        let two = matches!(role, Role::Host | Role::Join) && self.until.is_empty();
        let Some(r) = g.run.as_mut().filter(|_| two) else {
            return;
        };
        let m = &r.session.mirror;
        let friend = m.friends.values().find(|f| f.state.is_some());
        let Some(f) = friend else {
            self.pour_in = f32::MAX;
            return;
        };
        // Both pour when the clock of the world says so.
        let now = m.now / 1000.0;
        let to = pour_in(self.poured.0, now);
        self.hush = hush((now - self.poured.0) as f32, self.t - self.poured.1);
        self.poured = (now, self.t);
        let once = !self.seen.contains("feast") || self.again;
        let ready = self.together > 4.0 && once && !r.hero.downed;
        self.pour_in = match to {
            _ if !ready => f32::MAX,
            // (For a film they stand still until it has run out.)
            t if self.again && t > 8.3 => -0.5,
            t => t,
        };
        // (For a film each is emptied only once.)
        let fills = !(1.0..9.9).contains(&to) && !(self.again && to <= 0.0);
        if ready && fills {
            r.hero.bowl = 100.0;
        }
        let quiet = r.calm > 1.0 && f.pos.dist(r.hero.pos) < 6.0;
        let falls = role == Role::Join && self.seen.contains("feast") && quiet && !self.again;
        let fallen = f.info.downed;
        if fallen {
            self.seen.insert("friend down");
        }
        // (Again after a while: the host may have been down, too, and nobody was helped up.)
        if falls && !r.hero.downed && self.t > self.fell + 15.0 {
            self.fell = self.t;
            self.seen.insert("down");
            r.hero.hp = 0.0;
            r.hero.downed = true;
            r.hero.act = HeroAct::Downed;
            r.session.say(knell_protocol::ClientMsg::Downed);
        }
        // Why somebody is not helped up: told each time it breaks off.
        let now = r.hero.lifting.map(|l| l.1);
        if let (Some(was), None) = (self.lifts, now)
            && fallen
        {
            let hurt = self.hurt.1 > self.hurt_then;
            let why = match () {
                () if was > g.content.hero.lift - 0.2 => "done",
                () if r.hero.downed => "down as well",
                () if hurt => "struck",
                () => "moved",
            };
            godot_print!("SMOKE: helping ended after {was:.1} s: {why}");
        }
        (self.lifts, self.hurt_then) = (now, self.hurt.1);
        if r.hero.lifting.is_some_and(|l| l.1 > 0.8) {
            self.seen.insert("helped");
            self.shot("lift");
        }
        let feast = |b: &(String, String, f32)| b.0 == "A feast!" && b.2 > 0.12;
        if g.hud.banner.as_ref().is_some_and(feast) {
            self.seen.insert("feast");
            self.shot("feast");
        }
    }

    /// While the bot plays: is everything as it should be, and is this a moment for a picture?
    fn watch(&mut self, g: &mut Game, dt: f32) {
        self.be_a_friend(g);
        let at = self.pours.iter().map(|p| p - self.t);
        if !self.pours.is_empty() {
            self.pour_in = f32::MAX;
        }
        if let (Some(to), Some(r)) = (at.clone().find(|d| (-0.9..1.2).contains(d)), &mut g.run) {
            // (Nothing else in hand while it runs out.)
            self.pour_in = if to < 0.0 { (to - 0.05).min(-0.06) } else { to };
            if (0.0..0.5).contains(&to) {
                r.hero.bowl = 100.0;
            }
            if to < 0.0 && r.hero.bowl >= 100.0 {
                self.pour_in = 0.0;
            }
        }
        let Some(r) = &g.run else {
            return self.end(g, Err("the game is gone".into()));
        };
        let (h, m) = (&r.hero, &r.session.mirror);
        let near = m
            .foes
            .values()
            .filter(|f| f.pos.dist(h.pos) < 6.0 && f.can_be_hit());
        let near = near.count();
        self.most = self.most.max(near);
        let (parts, chunks) = g.view.fx.count();
        self.air = (self.air.0.max(parts), self.air.1.max(chunks));
        self.kinds.extend(m.foes.values().map(|f| f.snap.kind));
        self.attacks
            .extend(m.threats.iter().map(|t| (t.kind, t.attack)));
        self.picked = self.picked.max(h.save.pack.len());
        if h.downed && !self.was_down {
            self.downs += 1;
            let area = g
                .content
                .area(m.area.area)
                .map_or("", |a| a.def.key.as_str());
            *self.report.deaths.entry(area.into()).or_default() += 1;
            // Who was about to strike, or stood nearest.
            let by = m.threats.iter().filter(|t| t.from.dist(h.pos) < 8.0);
            let by = by.filter_map(|t| Some(g.content.foe(t.kind)?.key.as_str()));
            let by: BTreeSet<&str> = by.collect();
            let near = m
                .foes
                .values()
                .filter(|f| f.pos.dist(h.pos) < 8.0 && f.can_be_hit());
            godot_print!(
                "SMOKE: down in {area} at {:.0} {:.0}, {} near, strikes of {by:?}",
                h.pos.x,
                h.pos.z,
                near.count()
            );
            // Whether it was the things they wear, the number of enemies, or this client that is slow.
            let mut foes: std::collections::BTreeMap<&str, usize> = Default::default();
            for f in m
                .foes
                .values()
                .filter(|f| !f.is_calm() && f.pos.dist(h.pos) < 16.0)
            {
                if let Some(d) = g.content.foe(f.snap.kind) {
                    *foes.entry(d.key.as_str()).or_default() += 1;
                }
            }
            let gear = h
                .save
                .worn
                .iter()
                .map(|i| format!("{}/{}", i.level, i.rarity));
            let gear: Vec<String> = gear.collect();
            let a = g.content.area(m.area.area).map_or(0, |a| a.def.level);
            let tier = usize::from(m.tier);
            let more = g.content.growth.tiers.get(tier).map_or(0, |t| t.levels);
            let last = self.recent.iter().filter(|x| x.0 > self.t - 10.0);
            let (blows, all) = last.fold((0, 0.0), |s, x| (s.0 + u32::from(x.1 > 0.0), s.1 + x.1));
            let steps = self
                .recent
                .iter()
                .filter(|x| x.0 > self.t - 10.0 && x.1 == 0.0);
            let steps: Vec<V2> = steps.map(|x| x.2).collect();
            let walked: f32 = steps.windows(2).map(|w| w[0].dist(w[1])).sum();
            let friend = m
                .friends
                .values()
                .map(|f| (f.info.downed, f.pos.dist(h.pos) as i32));
            let friends: Vec<_> = friend.collect();
            let gap = self
                .gaps
                .iter()
                .filter(|x| x.0 > self.t - 10.0)
                .map(|x| x.1);
            let gap = gap.fold(0.0, f32::max);
            godot_print!(
                "SMOKE:   level {}, {:.0} health, {:.0} power, {:.0} % guard, {} nodes, things (level/quality) {gear:?}; enemies of level {} awake: {foes:?}; last 10 s: {blows} blows took {all:.0}, walked {walked:.0} m, longest pause of this client {gap:.2} s; friends (down, m away) {friends:?}",
                h.save.sheet.level,
                h.stats.hp,
                h.stats.power,
                h.stats.guard * 100.0,
                h.save.learned.len(),
                u16::from(a) + u16::from(more)
            );
        }
        self.was_down = h.downed;
        self.least = self.least.min(h.hp / h.stats.hp);
        let groups = m.area.cleared.count_ones();
        // (A world begun anew begins with nothing.)
        self.groups = self.groups.min(groups);
        if groups > self.groups {
            self.groups = groups;
            if let Some(a) = g.content.area(m.area.area) {
                let last = |i: &usize| m.area.cleared >> i & 1 == 1;
                let _ = last;
                let name = format!("{} {groups}", a.def.key);
                let least = (self.least * 100.0).round();
                let secs = (self.t - self.since).round();
                self.report.fights.push((name, secs, self.hurt.0, least));
                self.since = self.t;
            }
            godot_print!(
                "SMOKE: fight {groups} over at {:.0} s: {:.0} damage taken, least health {:.0} %, {} times down so far",
                self.t,
                self.hurt.0,
                self.least * 100.0,
                self.downs
            );
            (self.hurt.0, self.least) = (0.0, 1.0);
        }
        self.probe_in -= dt;
        let tape = self.role == Role::Tapes;
        // (Each look costs two more pictures: whoever plays against the clock, or measures the frames, does without.)
        if self.probe_in <= 0.0
            && self.looks
            && near > 0
            && !h.downed
            && (tape || self.role == Role::Solo && self.player.who == Who::Good)
            && r.session.tape.is_none()
        {
            self.probe_in = if tape { 0.2 } else { 0.7 };
            self.probe = true;
        }
        let landed = matches!(h.act, HeroAct::Swing1 | HeroAct::Swing2 | HeroAct::Swing3)
            && (0.12..if self.steps > 1 { 0.16 } else { 0.34 }).contains(&h.since);
        let boss = m
            .area
            .boss
            .and_then(|b| m.foes.get(&b.enemy).map(|f| (b, f)));
        let bossy =
            |f: &knell_sim::FoeView| g.content.foe(f.snap.kind).is_some_and(FoeDef::is_boss);
        let mut moments: Vec<String> = Vec::new();
        let mut say = |s: &str| moments.push(s.to_owned());
        let key = g.content.area(m.area.area).map(|a| a.def.key.clone());
        // Half of the dark is gone again: how long that was by the clock, and how much of it was loading.
        if g.loaded.is_some_and(|l| l.2.is_some())
            && let Some((_, load, Some(all))) = g.loaded.take()
        {
            let all = all.as_millis();
            let (load, key) = (load.as_millis(), key.clone().unwrap_or_default());
            let frames: Vec<String> = std::mem::take(&mut self.frames)
                .iter()
                .map(|(all, world, own)| format!("{all}/{world}/{own}"))
                .collect();
            godot_print!(
                "SMOKE: into {key}: loaded in {load} ms, to be seen after {all} ms; its frames, ms in all/to the figures/all of our own: {}",
                frames.join(" ")
            );
        }
        if let Some(key) = key.filter(|k| self.stay.as_ref().is_none_or(|s| s.0 != *k))
            && let Some((was, since)) = self.stay.replace((key, self.t))
        {
            let secs = (self.t - since).round();
            // (A guess, until people have played: PERSON in crates/maps/src/pace.rs.)
            let person = secs * 2.6 / 60.0;
            godot_print!("SMOKE: {was} took {secs:.0} s, a person perhaps {person:.0} min");
            self.report.stays.push((was.clone(), secs));
            self.gave_up.clear();
            self.goes = None;
            godot_print!("SMOKE: left behind in {was}: {}", self.leaves);
            let heard = std::mem::take(&mut self.heard);
            godot_print!(
                "SMOKE: heard in {was}: {}",
                heard.into_iter().collect::<Vec<_>>().join(", ")
            );
            if let Some(r) = &g.run {
                let (to, level) = (&self.stay, r.hero.save.sheet.level);
                let to = to.as_ref().map_or("", |s| &s.0);
                godot_print!("SMOKE: now in {to}, at level {level}");
            }
            if self.only && self.player.sees_through(self.hurt.1) {
                if !self.player.done() {
                    let s = format!(
                        "left before all was tried: only {:?}",
                        self.player.moments()
                    );
                    return self.end(g, Err(s));
                }
                if self.hurt.1 <= 0.0 {
                    let s = format!("nothing has hurt in all this time; {was}");
                    return self.end(g, Err(s));
                }
                // (Which piece belongs to which area is up to `logic::sounds`.)
                let music = |k: &String| k.starts_with("music/") && !k.ends_with("_explore");
                if !g.audio.played.contains_key("hero/blade_1") || !g.audio.played.keys().any(music)
                {
                    return self.end(
                        g,
                        Err("never heard: a blow, or the music of a fight".into()),
                    );
                }
                let s = format!("{was} done after {secs:.0} s, down {} times", self.downs);
                return self.end(g, Ok(s));
            }
        }
        if g.hud.dark <= 0.0 {
            self.heard.extend(g.audio.loops().map(str::to_owned));
            self.boss(g);
        }
        if let Some((key, since)) = &self.stay
            && self.t - since > 3.0
        {
            say(&format!("area_{key}"));
        }
        if let Some(t) = &g.hud.talk
            && t.t > 1.8
        {
            say(if t.who.is_some() { "talk" } else { "note" });
            if let Some(a) = g.content.area(m.area.area) {
                say(&format!("talk_{}", a.def.key));
            }
        }
        if g.talk.open.as_ref().is_some_and(|o| o.small && o.t > 0.5) {
            say("talk_in_fight");
        }
        if m.area.boss.is_none()
            && let Some(f) = m.foes.values().find(|f| {
                matches!(g.content.foe(f.snap.kind), Some(d) if d.key == "the_heap" || d.key == "choirmaster")
            })
            && f.pos.dist(h.pos) < 6.0
            && let Some(d) = g.content.foe(f.snap.kind)
        {
            say(&d.key);
        }
        if near >= 2 && landed {
            say("first_fight");
        }
        if near >= 6 && landed {
            say("crowd");
        }
        if (0.08..0.3).contains(&h.since) && h.act == HeroAct::Pour {
            say("pour");
        }
        if h.act == HeroAct::Skill1 && h.since > 0.2 {
            say("mown_field");
        }
        if h.act == HeroAct::Skill3 && h.since > 0.4 {
            say("hallowed_ground");
        }
        if h.pos.dist(knell_sim::v2(34.5, 1.5)) < 4.0 {
            say("garth");
        }
        if h.pos.dist(knell_sim::v2(34.0, 23.0)) < 4.0 {
            say("ossuary");
        }
        if h.pos.dist(knell_sim::v2(63.0, 22.0)) < 4.0 {
            say("refectory");
        }
        if h.pos.dist(knell_sim::v2(63.0, -7.0)) < 4.0 {
            say("cellarers_walk");
        }
        if h.pos.dist(knell_sim::v2(36.0, -9.0)) < 3.0 {
            say("north_wall");
        }
        if h.downed {
            say("down");
        }
        // (The way out of the barn, at its beginning, in the middle and near its end.)
        if g.stage.flight {
            self.fled_for += dt;
            for at in [3, 10, 18, 26] {
                if self.fled_for > at as f32 {
                    say(&format!("flight_{at}"));
                }
            }
        }
        let fire = m
            .fires
            .keys()
            .filter_map(|k| Some(g.content.area(m.area.area)?.stubble.at(*k)));
        if near >= 2 && fire.filter(|p| p.dist(h.pos) < 5.5).count() > 6 {
            say("stubble_burns");
        }
        // (Covered by somebody large.)
        for f in m.foes.values() {
            let off = f.pos - h.pos;
            let large = g.content.foe(f.snap.kind).is_some_and(|d| d.radius > 0.9);
            if large && (0.4..4.0).contains(&off.z) && off.x.abs() < 1.2 {
                say(&format!("behind_{}", f.snap.kind));
            }
        }
        // (The flask: half empty in a fight, and at the mouth; one of each for each place in a pack's fight.)
        let flask = h.flask();
        if near >= 2 && matches!(flask.left, 1 | 2) && flask.part > 0.3 && h.busy() > 0.0 {
            say(&format!("flask_{}", m.area.cleared.count_ones()));
        }
        if (0.2..0.42).contains(&h.drinks.sip) {
            let near = match (near >= 2, h.face.sin() > 0.3 && h.face.cos() < 0.1) {
                (true, true) => "fight",
                (true, false) => "back",
                _ => "calm",
            };
            say(&format!("drinking_{near}_{}", m.area.cleared.count_ones()));
        }
        if !g.stage.loot.things.is_empty() && g.stage.loot.nearest(h.pos).is_some() {
            say("loot");
        }
        if g.stage.card.is_some_and(|t| t > 1.6) {
            say("boss_card");
            if let Some((_, b)) = boss
                && let Some(d) = g.content.foe(b.snap.kind)
            {
                say(&format!("boss_card_{}", d.key));
            }
        }
        for t in &m.threats {
            let left = f64::from(t.lands) - m.now;
            let part = left / f64::from((t.lands - t.at).max(1));
            if let (Some(d), Some(a)) = (
                g.content.foe(t.kind),
                knell_sim::attack_def(&g.content, t.kind, t.attack),
            ) && t.from.dist(h.pos) < 7.0
            {
                if (0.2..0.45).contains(&part) {
                    say(&format!("{}_{}_warns", d.key, a.key));
                }
                if left < -600.0 {
                    say("wave");
                }
                if left < -60.0 {
                    say(&format!("{}_{}", d.key, a.key));
                }
            }
        }
        if let Some((_, f)) = boss
            && f.snap.act == Does::Windup
            && f.pos.dist(h.pos) < 5.0
            && landed
        {
            say("boss_fight");
        }
        if m.foes
            .values()
            .any(|f| bossy(f) && f.snap.act == Does::Change)
            && boss.is_some_and(|b| b.0.phase > 0)
        {
            say("boss_phase");
        }
        // Which way it goes: the arrow, and the mark in view; with something in our hands, too.
        if let Some(l) = g.hud.lead.filter(|l| l.there >= 1.0) {
            let (p, all) = (g.view.to_window(l.at), g.view.window());
            let part = |v: f32, w: f32| (0.2..0.8).contains(&(v / w));
            let seen = part(p.x, all.x) && part(p.y, all.y);
            let far =
                !(-0.2..1.2).contains(&(p.x / all.x)) || !(-0.2..1.2).contains(&(p.y / all.y));
            match (seen && l.mark, far, m.carries()) {
                (true, _, false) => say("mark"),
                (true, _, true) => say("mark_carried"),
                (_, true, false) => say("arrow"),
                (_, true, true) if g.hud.news.is_empty() => say("arrow_carried"),
                _ => {}
            }
        }
        let friends = m.friends.values().filter(|f| f.state.is_some());
        let friend = friends.min_by(|a, b| a.pos.dist(h.pos).total_cmp(&b.pos.dist(h.pos)));
        let close = friend.is_some_and(|f| f.pos.dist(h.pos) < 5.0);
        if close && near >= 2 && landed {
            say("two_together");
        }
        let has = friend.is_some();
        let groups = g
            .content
            .area(m.area.area)
            .map_or(&[][..], |a| &a.def.groups);
        // (What lies off the way is for whoever wants to: the thorough do it, and are asked about it elsewhere.)
        let main = groups.iter().enumerate().filter(|(_, g)| !g.side);
        let all = main.fold(0u32, |b, (i, _)| b | 1 << i);
        // The last there is in this release.
        let last = g.content.area(m.area.area).is_some_and(|a| {
            // (They are in the order of the campaign; several have the same level.)
            let place = |key: &str| g.content.areas.iter().position(|a| a.def.key == key);
            let here = place(&a.def.key);
            let on = |e: &knell_sim::ExitDef| {
                g.content
                    .leads(&e.to)
                    .is_some_and(|b| place(&b.def.key) > here && g.built.contains(&b.def.key))
            };
            !a.def.exits.iter().any(on)
        });
        // Done here: on to the next area, as soon as the feast is over.
        self.onward -= dt;
        if self.onward <= 0.0
            && r.won < 2.0
            && let Some(msg) = self.bot.say(&g.content, h, m)
        {
            self.onward = 1.0;
            self.door = Some(msg);
        }
        // (Whoever has a full bag sells the plain things at the next waystone, as people do.)
        let stone = g
            .content
            .area(m.area.area)
            .is_some_and(|a| a.def.waypoints.iter().any(|w| w.at.dist(h.pos) < 5.0));
        let full =
            stone && !self.player.by_hand() && self.dealer.is_none() && h.save.pack.len() > 20;
        self.sells = (0..2).find(|r| full && !crate::logic::bag::heap(h, *r, None).is_empty());
        let cleared = m.area.cleared;
        let alive = m.foes.len();
        let bodies = g.view.bodies();
        // (And the story is told to its end, which is said, too: a picture of that.)
        let told = g.guide.next.as_ref().is_some_and(|n| n.words == atlas::END);
        let over = last && cleared & all == all && told;
        self.over = if over { self.over + dt } else { 0.0 };
        if last
            && g.hud
                .banner
                .as_ref()
                .is_some_and(|b| b.0.starts_with("The road ends") && b.2 > 1.5)
        {
            self.shot("ending");
        }
        let won = over && self.over > 14.0;
        let level = h.save.sheet.level;
        let after = f32::from(level) * 1e6 + h.save.xp;
        let alone = r.session.state() == State::Alone;
        for s in moments {
            self.shot(&s);
            if self.picture.is_some() {
                break;
            }
        }
        for (step, done) in &mut self.until {
            if done.is_none() && h.save.story.contains_key(step) {
                let far = friend.map(|f| f.pos.dist(h.pos));
                godot_print!(
                    "SMOKE: step {step} done after {:.0} s, the friend {}",
                    self.t,
                    far.map_or("is not there".into(), |d| format!("is {d:.0} m away"))
                );
                *done = Some((self.t, has));
            }
        }
        if self.t > self.told + 60.0 {
            self.told = self.t;
            let far = friend.map(|f| (f.info.downed, f.pos.dist(h.pos)));
            let mut near: Vec<_> = m.foes.values().collect();
            near.sort_by(|a, b| a.pos.dist(h.pos).total_cmp(&b.pos.dist(h.pos)));
            let near = near.iter().take(3).map(|f| {
                let key = g.content.foe(f.snap.kind).map_or("?", |d| d.key.as_str());
                (key, f.pos.dist(h.pos) as i32, f.snap.act, f.can_be_hit())
            });
            let near: Vec<_> = near.collect();
            godot_print!(
                "SMOKE: at {:.0} s: down {}, at {:.0} {:.0}, friend (down, how far) {far:?}, cleared {:b}, {}; near: {near:?}; wants {:?}, goes to {:?}; events {:?}",
                self.t,
                h.downed,
                h.pos.x,
                h.pos.z,
                m.area.cleared,
                self.leaves,
                self.bot.errand,
                self.meant.map(|i| i.go),
                m.events.iter().map(|e| e.0).collect::<Vec<_>>()
            );
        }
        match self.role {
            Role::Host | Role::Join if !self.until.is_empty() => {
                if has && !self.friend[0] {
                    self.friend[0] = true;
                    godot_print!("SMOKE: a friend is here");
                }
                // (A little longer: the friend's own client has to hear of it, too.)
                let all: Option<Vec<_>> = self.until.iter().map(|u| u.1).collect();
                if let Some(all) = all.filter(|a| a.iter().all(|x| self.t > x.0 + 12.0)) {
                    let s = format!(
                        "played together for {:.0} s, {} times down, {:.0} damage taken, level {level}, done: {:?}",
                        self.t, self.downs, self.hurt.1, self.until
                    );
                    let how = if all.iter().all(|x| x.1) {
                        Ok(s)
                    } else {
                        Err(format!("a step without the friend: {s}"))
                    };
                    self.shot("end");
                    self.end(g, how);
                }
            }
            Role::Host | Role::Join => {
                let before = self.friend;
                match self.friend {
                    [false, ..] => self.friend[0] = has,
                    [_, false, _] => self.friend[1] = !has,
                    [_, _, false] => self.friend[2] = has,
                    _ => {}
                }
                if before != self.friend {
                    // (scripts/smoke.sh waits for these words.)
                    let n = self.friend.iter().filter(|x| **x).count();
                    let s = [
                        "",
                        "a friend is here",
                        "the friend is lost",
                        "the friend is back",
                    ][n];
                    godot_print!("SMOKE: {s}");
                    self.together = if has { 0.0 } else { self.together };
                }
                self.together += if has { dt } else { 0.0 };
                if self.parts.is_some_and(|t| self.together > t) {
                    (self.parts, self.playing, self.step) = (None, false, PARTS);
                    return;
                }
                let enough = if self.role == Role::Host {
                    // (And what friends are for has happened.)
                    let all = ["feast", "friend down", "helped"];
                    self.friend[2]
                        && self.together > 40.0
                        && all.iter().all(|s| self.seen.contains(s))
                } else {
                    !self.waits_for_end && guest_goes(m.friends.is_empty(), self.together)
                };
                if let Some((t, xp)) = &mut self.left {
                    *t += dt;
                    // The world goes on without the host, and there is still something to win in it.
                    if *t > 20.0 && after > *xp {
                        let s = format!("alone for {t:.0} s, and still winning");
                        return self.end(g, Ok(s));
                    }
                } else if self.waits_for_end && self.friend[0] && alone {
                    godot_print!("SMOKE: goes on alone");
                    self.left = Some((0.0, after));
                }
                if enough {
                    let s = format!(
                        "together for {:.0} s, {:?}, seen: {:?}, up to {} enemies near",
                        self.together, self.friend, self.seen, self.most
                    );
                    self.end(g, Ok(s));
                }
            }
            // Whoever dodges nothing must not get through unharmed, but has to come as far as the boss.
            _ if self.player.who == Who::Careless && self.downs >= 2 && self.groups >= 5 => {
                let s = format!(
                    "dodges nothing: {:.0} damage taken, {} times down, {} fights won",
                    self.hurt.1, self.downs, self.groups
                );
                self.end(g, Ok(s));
            }
            _ if won && !self.player.done() => {
                let s = format!(
                    "cleared before all was tried: only {:?}",
                    self.player.moments()
                );
                self.end(g, Err(s));
            }
            _ if won => {
                // (Whoever begins in act 2 does not meet the Wheelbearer any more, and may begin behind the wall of straw.)
                let first = [
                    "hero/hit_bone",
                    "gaunt/telegraph",
                    "penitent/telegraph",
                    "wheelbearer/intro",
                    "wheelbearer/telegraph",
                    "world/fire_start",
                    "music/cloister_explore",
                    "music/cloister_combat",
                    "music/wheelbearer",
                    "hero/step_wet_stone",
                ];
                let second = [
                    "hero/blade_1",
                    "bowl/full",
                    "bowl/pour",
                    "old_harrow/stamp",
                    "world/gate",
                    "world/gust",
                    "music/victory",
                ];
                let act = |k: &str| g.content.areas.iter().find(|a| a.def.key == k);
                let begun = self.begin.as_ref().and_then(|b| act(&b.0));
                let late = begun.is_some_and(|a| a.def.act > 1);
                let first = first.into_iter().filter(|_| !late);
                let missing: Vec<_> = first
                    .chain(second)
                    .filter(|s| !g.audio.played.contains_key(*s))
                    .collect();
                let left = bodies.saturating_sub(alive + 1);
                let s = format!(
                    "area cleared after {:.0} s, level {level}, {:.0} damage taken, {} downs, {} things in the bag, {} kinds and {} attacks seen, up to {} enemies near",
                    self.t,
                    self.hurt.1,
                    self.downs,
                    self.picked,
                    self.kinds.len(),
                    self.attacks.len(),
                    self.most
                );
                let how = if !missing.is_empty() {
                    Err(format!("never heard: {missing:?}; {s}"))
                } else if left > 12 {
                    Err(format!("{left} bodies are left over; {s}"))
                } else if self.hurt.1 <= 0.0 {
                    Err(format!("nothing has hurt in all this time; {s}"))
                } else if self.looks && self.blind() {
                    Err(format!("one can't see enough; {s}"))
                } else if self.picked == 0
                    && matches!(self.player.who, Who::Good | Who::Pad | Who::Desk)
                {
                    Err(format!("nothing was picked up; {s}"))
                } else {
                    Ok(s)
                };
                self.shot("end");
                godot_print!("SMOKE: down, by area: {:?}", self.report.deaths);
                self.end(g, how);
            }
            _ => {}
        }
    }
}

const ESC_OR_START: [Button; 2] = [ESC, Button::Pad(6)];

/// Seconds until both pour, every tenth second of the world's clock; 0: now. (However long a frame was, the moment is not
/// passed over: on a busy machine a frame takes half a second.)
fn pour_in(before: f64, now: f64) -> f32 {
    // (A little longer than one frame: who has just struck can't pour at once.)
    if (now / 10.0).floor() > (before / 10.0).floor() || now % 10.0 < 0.8 {
        0.0
    } else {
        (10.0 - now % 10.0) as f32
    }
}

/// So many seconds of the world before they pour nothing else is begun, or somebody is still in the middle of a blow. On a
/// busy machine the world, which goes by the clock, is up to three times as fast as a warden, who goes by frames.
fn hush(world: f32, ours: f32) -> f32 {
    1.3 * (world / ours.max(0.001)).clamp(1.0, 3.5)
}

/// Whether a guest has had enough: when the host has, and goes. Never by a clock of their own: on a busy machine they were
/// gone before anybody had fallen and been helped up, and the host waited for that in vain until the time was over.
/// (A host who is only in another area has not gone.)
fn guest_goes(host_left: bool, together: f32) -> bool {
    host_left && together > 8.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ring_together_however_long_a_frame_takes() {
        for frame in [0.016, 0.13, 0.4, 0.9] {
            let (mut t, mut poured) = (3.0f64, vec![]);
            while t < 64.0 {
                if pour_in(t, t + frame) <= 0.0 {
                    poured.push(t + frame);
                }
                t += frame;
            }
            assert!(poured.iter().all(|t| t % 10.0 <= frame.max(0.8) + 1e-6));
            poured.dedup_by_key(|t| (*t / 10.0) as u32);
            assert_eq!(poured.len(), 6, "{frame}");
        }
        assert!((pour_in(18.0, 18.8) - 1.2).abs() < 1e-3);
        assert_eq!(hush(0.016, 0.016), 1.3);
        assert!(hush(0.4, 0.133) > 3.8 && hush(9.0, 0.016) < 4.6);
    }

    #[test]
    fn a_guest_stays_as_long_as_the_host_does() {
        assert!(!guest_goes(false, 91.0) && !guest_goes(false, 500.0));
        assert!(guest_goes(true, 41.0));
        assert!(!guest_goes(true, 3.0), "they have hardly met");
    }
}
