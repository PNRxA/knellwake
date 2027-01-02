//! Joins everything: buttons go in, the session goes on, view, gauges and sounds show it. The node `KnellGame` is the whole game.

mod audio;
mod between;
mod breaks;
mod broken;
mod cards;
mod crafts;
mod feel;
mod flask;
mod guide;
mod keys;
pub(crate) mod menus;
mod players;
pub mod poses;
mod refused;
mod rules;
mod shelves;
mod skills;
mod smoke;
mod stage;
mod trade;
mod ui;
mod window;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use godot::classes::display_server::{VSyncMode, WindowMode};
use godot::classes::input::MouseMode;
use godot::classes::notify::NodeNotification;
use godot::classes::{
    DisplayServer, INode, InputEvent, InputEventJoypadButton, InputEventJoypadMotion,
    InputEventKey, InputEventMouseButton, InputEventMouseMotion, Node, Os,
};
use godot::obj::{EngineEnum, NewAlloc};
use godot::prelude::*;
use knell_protocol::{Act as Does, ClientMsg, HeroAct, ServerMsg};
use knell_sim::loot::describe;
use knell_sim::{Content, FoeDef, Hero, Input, Out, Picked, Strike, V2, v2};

use crate::logic::atlas::{self, Seen};
use crate::logic::bag;
use crate::logic::buttons::{Action, Button, Buttons, key, name};
use crate::logic::chart::Sheet;
use crate::logic::fame::falls;
use crate::logic::feel::Feel;
use crate::logic::saves::{Character, Place, Saves};
use crate::logic::settings::Settings;
use crate::logic::signpost;
use crate::logic::sounds::{self, Mood, piece};
use crate::logic::tabs::{self, At, Tab, To};
use crate::logic::talk::{self, Line, Talk};
use crate::logic::ways::{self, Way};
use crate::net::tunnel::tidy_code;
use crate::net::{self, Notice, Session, Show, State};
use crate::view::hud::{DIM, Face, GOLD, GREEN, HOT, Hud, INK, Label, Slot, col};
use crate::view::lights::Hue;
use crate::view::outfit::Outfit;
use crate::view::{Distance, Kind, Options, Quality, View};
use audio::Audio;
use menus::{Do, Facts, Screen};
use smoke::Smoke;
use stage::{Stage, up, v3};
use ui::{Pen, Ui};

const SEATS: usize = 4;

/// A warden at play.
struct Run {
    hero: Hero,
    session: Session,
    slot: usize,
    played: f64,
    felled: Vec<String>,
    heard: Vec<String>,
    seen: Seen,
    /// Seconds until it is saved, if there is something new.
    save_in: Option<f32>,
    /// Seconds since the last enemy nearby.
    calm: f32,
    /// Seconds of victory left.
    won: f32,
    bowl: bool,
    weak: f32,
    under: Option<knell_protocol::EnemyId>,
    /// Seconds on the ground.
    down: f32,
    /// A waystone is in reach, and there is time for it.
    stone: bool,
    /// Things one had at the beginning, and things sold since: nothing else may disappear.
    began: usize,
    sold: usize,
}

impl Run {
    fn character(&self) -> Character {
        let mut c = Character::new("", 0);
        c.save = self.hero.save.clone();
        c.played = self.played;
        c.felled = self.felled.clone();
        c.heard = self.heard.clone();
        c.seen = self.seen.clone();
        c
    }
}

/// The map of the area one is in.
#[derive(Default)]
struct Charts {
    /// Which area it is of.
    sheet: Option<(u8, Sheet)>,
    /// It is being drawn, on a thread of its own.
    job: Option<(u8, std::thread::JoinHandle<Sheet>)>,
    /// How far it has been moved on the screen.
    pan: V2,
    /// More has been seen since it was last shown.
    old: bool,
}

struct Game {
    content: Arc<Content>,
    dir: PathBuf,
    settings: Settings,
    saves: Saves,
    places: Vec<Place>,
    view: View,
    hud: Hud,
    stage: Stage,
    audio: Audio,
    ui: Ui,
    buttons: Buttons,
    shaker: feel::Shaker,
    /// What lies in the clipboard looks like a code. (Only that is kept, not what it is.)
    pastes: bool,
    screen: Screen,
    run: Option<Run>,
    trouble: String,
    time: f32,
    talk: Talk,
    /// Seconds until something is done in the gatehouse that one hears.
    chores: f32,
    /// Who was last up of those with a name on the screen.
    boss: String,
    /// The event that would ask us something here.
    question: Option<usize>,
    barter: trade::Barter,
    /// Of which line the hint has been given.
    hinted: String,
    /// How many had come home to the inn when we were there last.
    mended: Option<usize>,
    /// Which of its tunes a map has now.
    turns: sounds::Turns,
    /// Seconds since the sounds of the end; 0: not yet, or over. And in which area that is.
    harvest: f32,
    harvest_in: Option<u8>,
    /// Until what is shut rattles again.
    rattle: f32,
    /// The door that is being opened.
    opening: Option<u8>,
    /// In which area we stand, and whether nothing further was open when we came or since.
    ended: Option<(u8, bool)>,
    /// What the rules have sold just now.
    sales: crate::logic::bag::Sales,
    /// The friend the prompt speaks of.
    beside: Option<knell_protocol::PlayerId>,
    chart: Charts,
    /// Which way it goes.
    guide: guide::Guide,
    /// Whom one could ask to speak.
    asks: Option<Line>,
    /// On the way to another map: seconds since, and what is said once it is dark.
    going: Option<(f32, ClientMsg)>,
    /// The last map: when its loading began, and how long that took.
    /// And when half of the dark was gone again.
    loaded: Option<(std::time::Instant, Duration, Option<Duration>)>,
    /// How long our own part of the last frame was.
    own: Duration,
    /// Of that, in ms: the test itself, the world, trades and saving, the picture, what is written on it, sounds.
    parts: [f32; 6],
    /// The figure on the screen for a new warden.
    model: Option<crate::view::Id>,
    /// Time of the figure in the bag.
    turn: f32,
    /// The tab of the window that was open last.
    tab: Tab,
    seed: u64,
    smoke: Option<Smoke>,
    /// There was one from the start.
    tested: bool,
    quit: bool,
    window: Vector2i,
    /// Areas that can be drawn.
    built: Vec<String>,
}

enum News {
    Event(Gd<InputEvent>),
    Close,
    Unfocused,
    Focused,
}
type Heard = Rc<RefCell<Vec<News>>>;

/// Hears what the engine says. A node of its own: the engine sometimes speaks in the middle of a call from `KnellGame`.
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct KnellEars {
    heard: Heard,
    base: Base<Node>,
}

#[godot_api]
impl INode for KnellEars {
    fn input(&mut self, e: Gd<InputEvent>) {
        self.heard.borrow_mut().push(News::Event(e));
    }
    fn on_notification(&mut self, what: NodeNotification) {
        let n = match what {
            NodeNotification::WM_CLOSE_REQUEST => News::Close,
            NodeNotification::APPLICATION_FOCUS_OUT => News::Unfocused,
            NodeNotification::APPLICATION_FOCUS_IN => News::Focused,
            _ => return,
        };
        self.heard.borrow_mut().push(n);
    }
}

#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct KnellGame {
    heard: Heard,
    game: Option<Game>,
    /// The content, while it is being read, and what the program was called with.
    reading: Option<(Reading, HashMap<String, String>)>,
    began: Option<std::time::Instant>,
    /// A picture to be saved, once it has been drawn: path, frames left.
    shot: Option<(String, u8)>,
    /// Being looked at: frames left, the first of two pictures.
    probe: Option<(u8, Option<Gd<godot::classes::Image>>)>,
    frames: u64,
    /// Time that has passed and has not been played yet, in a test with friends.
    late: f32,
    /// Waits for the other clients of a film.
    pace: Option<smoke::video::Pace>,
    /// For how many frames nothing has been wanted.
    covered: u32,
    base: Base<Node>,
}

#[godot_api]
impl INode for KnellGame {
    fn ready(&mut self) {
        let mut args = HashMap::new();
        for a in Os::singleton().get_cmdline_user_args().as_slice() {
            let a = a.to_string();
            let a = a.trim_start_matches("--");
            let (k, v) = a.split_once('=').unwrap_or((a, "1"));
            args.insert(k.to_string(), v.to_string());
        }
        self.pace = smoke::video::Pace::new(&args);
        self.base().get_tree().set_auto_accept_quit(false);
        if let Some(mut r) = self.base().get_viewport() {
            r.set_disable_3d(true);
        }
        if refused::needed() || args.get("smoke").is_some_and(|s| s == "no_vulkan") {
            return self.refuse(&args);
        }
        let mut ears = KnellEars::new_alloc();
        ears.bind_mut().heard = self.heard.clone();
        self.base_mut().add_child(&ears);
        // (Reading and measuring all maps takes a while: the window is there and answers meanwhile.)
        self.reading = Some((read_content(&args), args));
        self.began = Some(std::time::Instant::now());
    }

    fn process(&mut self, dt: f64) {
        if let Some((reading, args)) = self.reading.take_if(|r| r.0.is_finished()) {
            let me = self.to_gd().upcast::<Node>();
            let content = reading.join();
            let content = content.unwrap_or_else(|_| Err("reading the maps failed".into()));
            match content.and_then(|c| Game::new(&me, &args, c)) {
                Ok(g) => {
                    if let Some(t) = self.began.filter(|_| g.smoke.is_some()) {
                        let ms = t.elapsed().as_millis();
                        godot_print!("SMOKE: the title can be used after {ms} ms");
                    }
                    self.game = Some(g);
                }
                Err(e) => {
                    godot_error!("The game can't begin: {e}");
                    self.base().get_tree().quit_ex().exit_code(1).done();
                }
            }
            return;
        }
        for h in std::mem::take(&mut *self.heard.borrow_mut()) {
            let Some(g) = &mut self.game else {
                // (Closed before it has begun.)
                if matches!(h, News::Close) {
                    self.base().get_tree().quit();
                }
                return;
            };
            match h {
                News::Event(e) => g.event(e),
                News::Close => g.quit = true,
                News::Unfocused => {
                    g.buttons.let_go();
                    g.shaker.away = true;
                }
                News::Focused => {
                    g.shaker.away = false;
                    g.looks_for_code();
                }
            }
        }
        if let Some((path, left)) = &mut self.shot {
            if *left > 0 {
                *left -= 1;
                return;
            }
            let path = std::mem::take(path);
            self.shot = None;
            let img = self
                .base()
                .get_viewport()
                .and_then(|v| v.get_texture())
                .and_then(|t| t.get_image());
            if img.is_none_or(|i| i.save_png(&path) != godot::global::Error::OK) {
                godot_error!("no picture at {path}");
            }
        }
        // Two pictures of one moment, for `logic::readable`.
        if let Some((left, first)) = &mut self.probe {
            if *left > 0 {
                *left -= 1;
                return;
            }
            let Some(g) = &mut self.game else { return };
            let img = g.view.picture().and_then(|t| t.get_image());
            if let Some(first) = first.take() {
                g.view.review(false);
                self.probe = None;
                if let (Some(mut s), Some(mask)) = (g.smoke.take(), img) {
                    s.probed(g, first, mask);
                    g.smoke = Some(s);
                }
            } else {
                g.view.review(true);
                *left = 1;
                *first = img;
                return;
            }
        }
        let size = DisplayServer::singleton().window_get_size();
        let Some(g) = &mut self.game else { return };
        if size != g.window && size.x > 0 {
            g.window = size;
            g.view.resize((size.x, size.y));
            g.apply();
        }
        let mut video = None;
        let live = g.smoke.as_ref().is_some_and(|s| s.live);
        let mut steps = g.smoke.as_ref().map_or(1, |s| s.steps);
        if live {
            // As many steps as time has passed: the world of a friend waits for nobody, however slowly this machine draws.
            self.late = (self.late + dt as f32).min(1.0);
            steps = (self.late * 60.0) as usize;
            self.late -= steps as f32 / 60.0;
        }
        let dt = if steps > 1 || live {
            1.0 / 60.0
        } else {
            dt as f32
        };
        if steps > 1 || live {
            // Playing fast: only now and then a frame is drawn, and those that are wanted.
            self.frames += 1;
            g.view.set_drawn(self.frames.is_multiple_of(12));
        }
        if let Some(p) = &mut self.pace {
            p.wait();
        }
        for _ in 0..steps {
            g.tick(dt);
            if let Some(path) = g.smoke.as_mut().and_then(Smoke::picture) {
                g.view.set_drawn(true);
                self.shot = Some((path, 1));
                break;
            }
            if g.smoke.as_mut().is_some_and(Smoke::wants_probe) {
                g.view.set_drawn(true);
                self.probe = Some((1, None));
                break;
            }
            if g.quit {
                break;
            }
        }
        if let Some(mut s) = g.smoke.take() {
            let drawn = s.filmed(g);
            g.smoke = Some(s);
            if let Some(on) = drawn {
                g.view.set_drawn(on);
                video = Some(!on);
            }
        }
        // (Whoever presses everything also presses Quit. Their player sees to it.)
        let again = g.smoke.as_ref().is_some_and(Smoke::plays_on);
        if g.quit
            && !again
            && let Some(g) = self.game.take()
        {
            let gone = i32::from(g.tested);
            let code = g.smoke.as_ref().map_or(gone, Smoke::verdict);
            g.end();
            self.base().get_tree().quit_ex().exit_code(code).done();
        }
        if let Some(on) = video {
            smoke::video::cover(&mut self.to_gd().upcast::<Node>(), on, &mut self.covered);
        }
    }
}

impl KnellGame {
    /// The renderer that runs can't draw the game: a message, and nothing is read or written.
    fn refuse(&mut self, args: &HashMap<String, String>) {
        let mut tree = self.base().get_tree();
        tree.set_auto_accept_quit(true);
        let test = args.get("smoke").map(String::as_str);
        // (A test of the message with a renderer that works has not tested it; nor can any other test go on without one.)
        if test.is_some_and(|t| t != "no_vulkan" || !refused::needed()) {
            godot_print!("SMOKE FAILED: this renderer is not the one for this test");
            tree.quit_ex().exit_code(1).done();
            return;
        }
        let mut m = refused::KnellRefusal::new_alloc();
        m.bind_mut().test = test.map(|_| args.get("out").cloned().unwrap_or_default());
        m.bind_mut().by = args.get("by").cloned().unwrap_or("pad".into());
        self.base_mut().add_child(&m);
    }
}

type Reading = std::thread::JoinHandle<Result<Arc<Content>, String>>;

/// Reads the content on a thread of its own.
fn read_content(args: &HashMap<String, String>) -> Reading {
    // `--draft=lych_lane,gatehouse`: maps that are not in the game yet, one begins in the first.
    let draft = args.get("draft").map(|names| {
        let read = |n: &str| {
            let path = format!("res://data/{n}.json");
            godot::classes::FileAccess::get_file_as_string(&path).to_string()
        };
        names.split(',').map(read).collect::<Vec<String>>()
    });
    let all = args.contains_key("acts");
    // (Whoever plays a release cannot open what is not in it.)
    let (draft, all) = (
        draft.filter(|_| cfg!(debug_assertions)),
        all && cfg!(debug_assertions),
    );
    std::thread::spawn(move || {
        let c = match draft {
            Some(new) => Content::draft(&new),
            None if all => Content::everything(),
            None => Content::game(),
        };
        c.map_err(|e| e.to_string())
    })
}

impl Game {
    fn new(
        me: &Gd<Node>,
        args: &HashMap<String, String>,
        content: Arc<Content>,
    ) -> Result<Self, String> {
        let dir = match args.get("user") {
            Some(d) => PathBuf::from(d),
            None => PathBuf::from(Os::singleton().get_user_data_dir().to_string()),
        };
        let mut settings = Settings::load(&dir);
        if let Some(q) = args.get("quality").and_then(|q| q.parse().ok()) {
            settings.quality = q;
        }
        if let Some(c) = args.get("camera").and_then(|c| c.parse().ok()) {
            settings.camera = c;
        }
        let built = |a: &knell_sim::Area| {
            if !content.released(a.def.act) {
                return None;
            }
            let path = format!("res://assets/gen/area/{}/area.json", a.def.key);
            godot::classes::FileAccess::file_exists(&path).then(|| a.def.key.clone())
        };
        let built = content.areas.iter().filter_map(built).collect();
        let mut view = View::new(me, Options::default())?;
        view.load_area(&content.areas[0].def.key)?;
        let hud = Hud::new(me, &view)?;
        let audio = Audio::new(me)?;
        let smoke = args.get("smoke").map(|role| Smoke::new(role, args));
        let seed = args
            .get("seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
                now.map_or(1, |d| d.as_micros() as u64)
            });
        let saves = Saves::new(&dir);
        let mut g = Self {
            places: saves.all(),
            saves,
            content,
            dir,
            settings,
            view,
            hud,
            stage: Stage::default(),
            audio,
            ui: Ui::default(),
            buttons: Buttons::default(),
            shaker: feel::Shaker::default(),
            pastes: false,
            screen: Screen::Title,
            run: None,
            trouble: String::new(),
            time: 0.0,
            talk: Talk::default(),
            question: None,
            barter: trade::Barter::default(),
            hinted: String::new(),
            mended: None,
            turns: sounds::Turns::default(),
            harvest: 0.0,
            harvest_in: None,
            rattle: 0.0,
            opening: None,
            ended: None,
            sales: Default::default(),
            beside: None,
            boss: String::new(),
            chores: 6.0,
            chart: Charts::default(),
            guide: guide::Guide::default(),
            asks: None,
            going: None,
            loaded: None,
            own: Duration::ZERO,
            parts: [0.0; 6],
            model: None,
            turn: 0.0,
            tab: Tab::default(),
            seed,
            tested: smoke.is_some(),
            smoke,
            quit: false,
            window: Vector2i::ZERO,
            built,
        };
        g.show_title();
        g.apply();
        Ok(g)
    }

    // ---- Input ---------------------------------------------------------------------------------

    fn event(&mut self, e: Gd<InputEvent>) {
        if self.smoke.as_ref().is_some_and(|s| !s.by_hand) {
            return;
        }
        let e = match e.try_cast::<InputEventMouseMotion>() {
            Ok(m) => {
                let p = m.get_position();
                self.buttons.point(p.x, p.y);
                return;
            }
            Err(e) => e,
        };
        let e = match e.try_cast::<InputEventMouseButton>() {
            Ok(m) => {
                let b = Button::Mouse(m.get_button_index().ord() as u8);
                if m.is_pressed() {
                    self.down(b)
                } else {
                    self.buttons.up(b)
                }
                return;
            }
            Err(e) => e,
        };
        let e = match e.try_cast::<InputEventKey>() {
            Ok(k) => {
                let code = k.get_physical_keycode().ord();
                if k.is_pressed() {
                    let c = k.get_unicode();
                    if code == key::BACKSPACE {
                        self.buttons.typed.push('\u{8}');
                    } else if k.is_ctrl_pressed() && code == 'V' as i32 {
                        self.paste();
                    } else if let Some(c) =
                        char::from_u32(c).filter(|c| !c.is_control() && !k.is_ctrl_pressed())
                    {
                        self.buttons.typed.push(c);
                    }
                    if !k.is_echo() {
                        self.down(Button::Key(code));
                    }
                } else {
                    self.buttons.up(Button::Key(code));
                }
                return;
            }
            Err(e) => e,
        };
        let e = match e.try_cast::<InputEventJoypadButton>() {
            Ok(b) => {
                self.shaker.device = b.get_device();
                let n = Button::Pad(b.get_button_index().ord().max(0) as u8);
                if b.is_pressed() {
                    self.down(n)
                } else {
                    self.buttons.up(n)
                }
                return;
            }
            Err(e) => e,
        };
        if let Ok(a) = e.try_cast::<InputEventJoypadMotion>() {
            let before = self.buttons.pressed().len();
            self.buttons
                .axis(a.get_axis().ord().max(0) as u8, a.get_axis_value());
            // (A stick that lies there and trembles is nobody's.)
            if self.buttons.pressed().len() > before {
                self.shaker.device = a.get_device();
            }
            if let Some(b) = self.buttons.pressed().get(before).copied() {
                self.bind(b);
            }
        }
    }

    fn down(&mut self, b: Button) {
        self.buttons.down(b);
        self.bind(b);
    }

    /// A screen may be waiting for a button.
    fn bind(&mut self, b: Button) {
        if let Screen::Settings { bind, .. } = &mut self.screen
            && let Some(a) = bind.take()
        {
            // (Escape and Start always lead to the menu, or one could lock oneself out.)
            let fixed = [Button::Key(key::ESCAPE), Button::Pad(6)];
            if fixed.contains(&b) || a == Action::Menu {
                self.audio.say(&self.view, "ui/error");
            } else {
                self.settings.keys.set(a, b);
                self.audio.say(&self.view, "ui/equip");
                self.store();
            }
            self.buttons.eat();
        }
    }

    fn paste(&mut self) {
        let s = DisplayServer::singleton().clipboard_get().to_string();
        if let Screen::Join { typed, .. } = &mut self.screen {
            // (Only a code, and the whole of it.)
            self.pastes = tidy_code(&s).is_some();
            if let Some(code) = tidy_code(&s) {
                *typed = code;
                self.ui.writing_on.at = usize::MAX;
            } else {
                self.audio.say(&self.view, "ui/error");
            }
            return;
        }
        self.buttons
            .typed
            .extend(s.trim().chars().take(40).filter(|c| !c.is_control()));
    }

    /// Whether there is anything to paste where a code is asked for. (Asked when one comes there or back to the window: on some
    /// systems it takes a while.)
    fn looks_for_code(&mut self) {
        if matches!(self.screen, Screen::Join { .. }) {
            let d = DisplayServer::singleton();
            self.pastes = d.clipboard_has() && tidy_code(&d.clipboard_get().to_string()).is_some();
        }
    }

    // ---- Settings ------------------------------------------------------------------------------

    fn apply(&mut self) {
        let s = &self.settings;
        self.view.set_options(Options {
            quality: [Quality::Low, Quality::Medium, Quality::High][usize::from(s.quality.min(2))],
            reduced_flash: s.reduced_flash,
            shake: s.shake * if s.reduced_flash { 0.5 } else { 1.0 },
            outline: s.outline,
            camera: [Distance::Near, Distance::Middle, Distance::Far][usize::from(s.camera.min(2))],
        });
        self.hud.pixel = s.ui_pixel((self.window.x, self.window.y), self.view.plain());
        self.audio.volumes(s);
        if self.smoke.is_some() {
            return;
        }
        let mut d = DisplayServer::singleton();
        let full = d.window_get_mode() == WindowMode::FULLSCREEN;
        if full != s.fullscreen {
            d.window_set_mode(if s.fullscreen {
                WindowMode::FULLSCREEN
            } else {
                WindowMode::WINDOWED
            });
        }
        let sync = if s.vsync {
            VSyncMode::ENABLED
        } else {
            VSyncMode::DISABLED
        };
        if d.window_get_vsync_mode() != sync {
            d.window_set_vsync_mode(sync);
        }
    }

    fn store(&mut self) {
        if let Err(e) = self.settings.store(&self.dir) {
            godot_warn!("the settings could not be saved: {e}");
        }
    }

    fn server(&self) -> Option<String> {
        net::server_address(Some(&self.settings.lilypad))
    }

    // ---- Coming and going ----------------------------------------------------------------------

    /// What one sees behind the title: the first thing there is to do in the first area.
    fn title_place(&self) -> Vector3 {
        let a = &self.content.areas[0].def;
        let first = a.events.first().and_then(|e| e.points.first());
        v3(first.copied().unwrap_or(a.start))
    }

    fn show_title(&mut self) {
        self.stage.clear(&mut self.view, true);
        if let Some(id) = self.stage.me.take() {
            self.view.despawn(id);
        }
        let first = &self.content.areas[0].def.key;
        let there = |a: &crate::view::area::Area| a.desc.name == *first;
        if !self.view.area.as_ref().is_some_and(there)
            && let Err(e) = self.view.load_area(first)
        {
            godot_error!("area: {e}");
        }
        self.view.mend();
        self.view.gates(0, true);
        self.places = self.saves.all();
        self.go(Screen::Title);
        self.hud.banner = None;
        self.hud.news.clear();
        self.view.cut_to(self.title_place());
    }

    fn go(&mut self, s: Screen) {
        if s != self.screen {
            if s == Screen::None {
                self.ui.shelves.all_seen();
                if std::mem::take(&mut self.ui.settings_changed) {
                    self.store();
                }
            }
            if let At::Window { tab, .. } = window::at(&s) {
                self.tab = tab;
            }
            self.screen = s;
            self.ui.reset();
            self.buttons.eat();
            self.looks_for_code();
        }
    }

    fn start(&mut self, slot: usize) {
        self.ui.shelves = Default::default();
        let Place::Taken(c) = self.saves.load(slot) else {
            self.trouble = "This character can't be loaded.".into();
            return;
        };
        self.seed = knell_sim::mix(&[self.seed, 7]);
        let mut hero = Hero::new(self.content.clone(), c.save, self.seed);
        hero.dress();
        let session = Session::alone(self.content.clone(), self.seed, &hero);
        self.begin(slot, hero, session, (c.played, c.felled, c.heard, c.seen));
        self.settings.last = Some(slot);
        self.store();
        let at = self.run.as_ref().and_then(|r| r.hero.save.at);
        let area = at.and_then(|at| self.content.area(at.0));
        let a = &area.unwrap_or(&self.content.areas[0]).def;
        self.hud.banner = Some((a.name.clone(), a.line.clone(), 0.0));
    }

    fn begin(
        &mut self,
        slot: usize,
        hero: Hero,
        session: Session,
        (played, felled, heard, seen): (f64, Vec<String>, Vec<String>, Seen),
    ) {
        let s = &hero.save;
        let began = s.worn.len() + s.pack.len() + s.stash.len();
        (self.stage.found, self.stage.left) = (0, 0);
        self.run = Some(Run {
            hero,
            session,
            slot,
            played,
            felled,
            heard,
            seen,
            save_in: None,
            calm: 9.0,
            won: 0.0,
            bowl: false,
            weak: 0.0,
            under: None,
            down: 0.0,
            stone: false,
            began,
            sold: 0,
        });
        // (What somebody else has followed is nothing to this one.)
        self.guide = guide::Guide::default();
        self.trouble.clear();
        self.go(Screen::None);
    }

    fn save(&mut self) {
        if let Some(r) = &mut self.run {
            r.save_in = None;
            self.saves.later(r.slot, r.character());
        }
    }

    fn leave_run(&mut self) {
        self.save();
        if let Some(r) = self.run.take() {
            r.session.quit(Duration::from_millis(600));
        }
    }

    fn end(mut self) {
        self.shaker.stop();
        self.leave_run();
        self.store();
        self.stage.clear(&mut self.view, true);
        self.view.clear();
    }

    fn act(&mut self, d: Do) {
        match d {
            Do::Go(s) => {
                let first = matches!(
                    &s,
                    Screen::Join {
                        from_title: true,
                        ..
                    }
                );
                if first && !self.places.iter().any(|p| matches!(p, Place::Taken(_))) {
                    self.trouble = "Create a warden first, then join your friend.".into();
                    return self.go(Screen::Wardens);
                }
                if !matches!(&s, Screen::Invite { .. }) {
                    self.trouble.clear();
                }
                if self.screen == Screen::None {
                    let bag = matches!(s, Screen::Bag { .. });
                    self.audio
                        .say(&self.view, if bag { "ui/bag_open" } else { "ui/confirm" });
                } else {
                    let tab = |s| matches!(window::at(s), At::Window { .. });
                    let turned = tab(&self.screen) && tab(&s);
                    self.audio
                        .say(&self.view, if turned { "ui/move" } else { "ui/back" });
                }
                self.go(s);
            }
            Do::Play => {
                let bag = matches!(self.screen, Screen::Bag { .. });
                self.audio
                    .say(&self.view, if bag { "ui/bag_close" } else { "ui/back" });
                self.go(Screen::None);
            }
            Do::TryAgain => {
                self.saves.try_again();
                self.places = self.saves.all();
                let good = !self.saves.shut();
                self.audio
                    .say(&self.view, if good { "ui/confirm" } else { "ui/error" });
            }
            Do::Start(i) => self.start(i),
            Do::Create { slot, name, look } => {
                if let Err(e) = self.saves.create(slot, &Character::new(&name, look)) {
                    self.trouble = format!("Saving failed: {e}");
                    self.places = self.saves.all();
                    return self.go(Screen::Wardens);
                }
                self.places = self.saves.all();
                self.start(slot);
            }
            Do::Look(l) => {
                if let Some(r) = &mut self.run {
                    r.hero.save.sheet.look[0] = l;
                    r.save_in = Some(0.5);
                }
                self.store();
            }
            Do::Remove(i) => {
                if let Err(e) = self.saves.remove(i) {
                    self.trouble = e;
                }
                self.places = self.saves.all();
                self.go(Screen::Wardens);
            }
            Do::Apply => {
                self.apply();
                self.store();
            }
            Do::Store => self.store(),
            Do::Feel => self.shaker.more.push(Feel::Try),
            Do::PutOn(i) => {
                if let Some(r) = &mut self.run {
                    let ok = bag::put_on(&mut r.hero, i);
                    if ok {
                        r.save_in = Some(0.5);
                    }
                    self.audio
                        .say(&self.view, if ok { "ui/equip" } else { "ui/error" });
                }
            }
            Do::TakeOff(s) => {
                if let Some(r) = &mut self.run {
                    let ok = bag::take_off(&mut r.hero, s);
                    if ok {
                        r.save_in = Some(0.5);
                    }
                    self.audio
                        .say(&self.view, if ok { "ui/equip" } else { "ui/error" });
                }
            }
            Do::Drop(i) => {
                if let Some(r) = &mut self.run
                    && i < r.hero.save.pack.len()
                {
                    let item = r.hero.save.pack.remove(i);
                    let beam = self.view.fx.loot(v3(r.hero.pos), stage::tier(&item));
                    let lies = stage::Lies { beam, free: false };
                    self.stage.loot.things.push((r.hero.pos, item, lies));
                    r.save_in = Some(0.5);
                    self.audio.say(&self.view, "world/drop_common");
                }
            }
            Do::Learn(n) => {
                if let Some(r) = &mut self.run {
                    let ok = r.hero.learn(n);
                    r.save_in = Some(0.3);
                    self.audio
                        .say(&self.view, if ok { "ui/learn" } else { "ui/error" });
                }
            }
            Do::Forget => {
                if let Some(r) = &mut self.run {
                    r.hero.forget();
                    r.save_in = Some(0.3);
                    self.audio.say(&self.view, "ui/forget");
                }
                self.go(Screen::Tree);
            }
            Do::PutSkill(slot, id) => self.change_skill(|h, m| h.put_skill(m, slot, id)),
            Do::ChooseWay(id, way) => self.change_skill(|h, m| h.choose_way(m, id, way)),
            Do::Looked(id, way) => {
                if let Some(r) = &mut self.run {
                    r.hero.looked_at(id, way);
                    r.save_in.get_or_insert(2.0);
                }
            }
            Do::Stow(at) => {
                if let Some(r) = &mut self.run {
                    let ok = r.hero.save.stow(at);
                    r.save_in = Some(0.3);
                    self.audio
                        .say(&self.view, if ok { "world/stash" } else { "ui/error" });
                }
            }
            Do::Sell(at) => {
                if let Some(r) = &mut self.run
                    && r.hero.save.sell(&self.content, at).is_some()
                {
                    r.sold += 1;
                    r.save_in = Some(0.3);
                    self.audio.say(&self.view, "world/gold");
                }
            }
            Do::SellAll(rarity, only) => {
                if let Some(r) = &mut self.run {
                    let (n, gold) = bag::sell_all(&mut r.hero, rarity, only);
                    r.sold += n;
                    r.save_in = Some(0.3);
                    if n > 0 {
                        self.stage
                            .news
                            .push((format!("Sold {n} things for {gold} gold"), GOLD));
                        self.audio.say(&self.view, "world/gold");
                    }
                }
                self.go(menus::STASH);
            }
            Do::Rules(all) => {
                if let Some(r) = &mut self.run {
                    r.hero.save.rules = all;
                    r.save_in = Some(0.3);
                }
            }
            Do::BuyBack(i) => {
                if let Some(r) = &mut self.run {
                    let ok = r.hero.save.buy_back(i);
                    if ok {
                        r.sold = r.sold.saturating_sub(1);
                        r.save_in = Some(0.0);
                    }
                    let s = if ok { "world/gold_spent" } else { "ui/error" };
                    self.audio.say(&self.view, s);
                }
            }
            Do::DropAll(rarity, only) => {
                if let Some(r) = &mut self.run {
                    let all = bag::empty_out(&mut r.hero, rarity, only);
                    let m = &r.session.mirror;
                    let ground = self.content.area(m.area.area).map(|a| &a.ground);
                    // (Round about, so that each can be seen and none lies in a wall.)
                    for (i, item) in all.into_iter().enumerate() {
                        let (turn, far) = (i as f32 * 2.4, 0.5 + 0.32 * (i as f32).sqrt());
                        let at = r.hero.pos + knell_sim::v2(turn.cos(), turn.sin()) * far;
                        let at = ground.map_or(r.hero.pos, |g| g.free(at, 0.2, m.area.open));
                        let beam = self.view.fx.loot(v3(at), stage::tier(&item));
                        let lies = stage::Lies { beam, free: false };
                        self.stage.loot.things.push((at, item, lies));
                    }
                    r.save_in = Some(0.5);
                    self.audio.say(&self.view, "world/drop_common");
                }
                self.go(Screen::Bag { at: 0 });
            }
            Do::Reroll(at, i) => {
                if let Some(r) = &mut self.run {
                    let ok = r.hero.reroll(at, i);
                    r.save_in = Some(0.3);
                    let s = if ok { "world/smith" } else { "ui/error" };
                    self.audio.say(&self.view, s);
                    if ok {
                        self.audio.say(&self.view, "world/gold_spent");
                    }
                }
            }
            Do::Ahead(area, way) => {
                let to = self.content.area(area).filter(|a| {
                    let here = self.view.area.as_ref();
                    here.is_none_or(|v| v.desc.name != a.def.key)
                });
                let at = to.and_then(|a| Some((a, a.def.waypoints.get(usize::from(way))?.at)));
                if let Some((a, at)) = at {
                    self.view.prepare(&a.def.key, v3(at));
                }
            }
            Do::Travel(area, way) => {
                if self.run.is_some() {
                    self.going = Some((0.0, ClientMsg::Travel { area, way }));
                    self.audio.say(&self.view, "world/travel");
                }
                self.go(Screen::None);
            }
            Do::Answer(event, option) => {
                if let Some(r) = &mut self.run {
                    r.session.say(ClientMsg::Choose { event, option });
                    let area = r.session.mirror.area.area;
                    let key = self.content.area(area);
                    let key = key.and_then(|a| a.def.events.get(usize::from(event)));
                    let s = match (key.map(|e| e.key.as_str()), option) {
                        (Some("book"), 0) => "step/book_keep",
                        (Some("book"), _) => "step/book_burn",
                        _ => "ui/choice",
                    };
                    self.audio.say(&self.view, s);
                }
                self.go(Screen::None);
            }
            Do::Follow(friend) => {
                if self.run.is_some() {
                    self.going = Some((0.0, ClientMsg::Follow { friend }));
                }
                self.go(Screen::None);
            }
            Do::Night(tier) => {
                if let Some(r) = &mut self.run {
                    r.session.set_tier(tier, &r.hero);
                }
                self.go(Screen::None);
            }
            Do::Host => {
                self.trouble.clear();
                if let (Some(s), Some(r)) = (self.server(), &mut self.run)
                    && let Err(e) = r.session.host(&s, SEATS, self.settings.hide_hosting)
                {
                    self.trouble = e.0;
                }
            }
            Do::StopHosting => {
                if let Some(r) = &mut self.run {
                    r.session.stop_hosting();
                }
                self.hud
                    .news
                    .push(("You are no longer hosting".into(), DIM, 0.0));
                self.go(Screen::Pause);
            }
            Do::NewCode => {
                if let Some(Err(e)) = self.run.as_ref().map(|r| r.session.new_code()) {
                    self.trouble = e.0;
                }
            }
            Do::Trade(p) => self.ask_friend(p, None),
            Do::Give(p, i) => self.ask_friend(p, Some(i)),
            Do::Lay(laid) => {
                if let Some(r) = &mut self.run {
                    let msg = r.hero.offer(laid);
                    r.session.say(msg);
                }
            }
            Do::Say(msg) => {
                if let ClientMsg::TradeConfirm { turn } = msg {
                    self.barter.word = Some((turn, 0.4));
                }
                if let Some(r) = &mut self.run {
                    r.session.say(msg);
                }
            }
            Do::Gentle => {
                self.settings.ease = knell_sim::GENTLE;
                self.store();
                self.go(Screen::None);
            }
            Do::Settle(i) => {
                if let Some(r) = &mut self.run
                    && r.hero.save.settle_alone(i)
                {
                    r.save_in = Some(0.0);
                    self.audio.say(&self.view, "penny/pack");
                }
                self.go(Screen::Bag { at: 0 });
            }
            Do::Copy(s) => DisplayServer::singleton().clipboard_set(&s),
            Do::Kick(p) => {
                self.trouble.clear();
                if let Some(Err(e)) = self.run.as_mut().map(|r| r.session.kick(p)) {
                    self.trouble = e.0;
                }
                self.go(Screen::Invite {
                    shown: false,
                    copied: 9.0,
                });
            }
            Do::Join(code) => {
                self.trouble.clear();
                if self.run.is_none() {
                    let taken = |i: &usize| matches!(self.places.get(*i), Some(Place::Taken(_)));
                    let slot = self
                        .settings
                        .last
                        .filter(taken)
                        .or_else(|| (0..self.places.len()).find(taken));
                    let keep = std::mem::take(&mut self.screen);
                    if let Some(i) = slot {
                        self.start(i);
                    }
                    self.hud.banner = None;
                    self.screen = match keep {
                        // (One is in one's own world now; from here "back" leads there.)
                        Screen::Join { typed, .. } => Screen::Join {
                            typed,
                            from_title: false,
                        },
                        s => s,
                    };
                    self.ui.writing_on.stays_shut();
                }
                if let (Some(s), Some(r)) = (self.server(), &mut self.run)
                    && let Err(e) = r.session.join_code(&s, &code, self.settings.hide_joining)
                {
                    self.trouble = e.0;
                }
            }
            Do::CancelJoin => {
                if let Some(r) = &mut self.run {
                    r.session.cancel_joining();
                }
            }
            Do::Leave => {
                if let Some(r) = &mut self.run {
                    r.session.leave(&mut r.hero);
                }
                self.go(Screen::None);
            }
            Do::ToTitle => {
                self.leave_run();
                self.show_title();
            }
            Do::Quit => self.quit = true,
            Do::Paste => self.paste(),
        }
    }

    fn change_skill(
        &mut self,
        how: impl FnOnce(&mut Hero, &knell_sim::Mirror) -> Result<(), knell_sim::Refused>,
    ) {
        let Some(r) = &mut self.run else { return };
        let done = how(&mut r.hero, &r.session.mirror);
        if done.is_ok() {
            r.save_in = Some(0.3);
        }
        let s = if done.is_ok() { "ui/equip" } else { "ui/error" };
        self.audio.say(&self.view, s);
    }

    // ---- Every frame ---------------------------------------------------------------------------

    fn tick(&mut self, dt: f32) {
        let from = std::time::Instant::now();
        self.time += dt;
        if self.tested && self.smoke.is_none() {
            // (Whoever checks the game fell over a mistake in the last frame, and is gone.)
            godot_print!("SMOKE FAILED: the check itself is gone");
            self.quit = true;
            return;
        }
        if let Some(mut s) = self.smoke.take() {
            s.before(self, dt);
            self.smoke = Some(s);
        }
        let mut parts = [0.0f32; 6];
        let mut last = from;
        let mut part = |i: usize| {
            let now = std::time::Instant::now();
            parts[i] += now.duration_since(last).as_secs_f32() * 1000.0;
            last = now;
        };
        part(0);
        let k = self.hud.pixel_now().max(1.0);
        self.ui.begin(&self.buttons, k, dt);
        // The buttons for the window and for the menu work in the game, and lead back to it.
        if self.run.is_some() {
            let (keys, at) = (&self.settings.keys, window::at(&self.screen));
            if let Some(to) = tabs::pressed(&self.buttons, keys, at, self.tab) {
                self.act(match to {
                    To::World => Do::Play,
                    To::Start => Do::Go(Screen::Pause),
                    To::Tab(t) => Do::Go(window::screen(t)),
                });
                self.ui.back = false;
            }
        }
        let alone = self
            .run
            .as_ref()
            .is_some_and(|r| r.session.state() == State::Alone);
        let joining = self.run.as_ref().is_some_and(|r| r.session.is_joining());
        // Alone the world waits while a screen is open. (Not while a way to a friend is being made.)
        let halted = alone && !joining && self.screen != Screen::None;
        if self.run.is_some() && !halted {
            self.play(dt);
        }
        part(1);
        self.trades(dt);
        self.kindly();
        self.sales.pass(dt);
        if let Some(r) = self.run.as_ref().filter(|_| self.screen == Screen::None) {
            self.ui.shelves.look_ahead(&self.content, &r.hero);
        }
        // (Also while the world waits: what is put on, sold or thrown away in the bag is saved with the bag still open.)
        if let Some(r) = &mut self.run
            && let Some(t) = &mut r.save_in
        {
            *t -= dt;
            if *t <= 0.0 {
                self.save();
            }
        }
        for e in self.saves.troubles() {
            self.hud
                .news
                .push((format!("Saving failed: {e}"), HOT, 0.0));
        }
        if self.run.is_none() {
            let t = self.time * 0.06;
            let drift = Vector3::new(3.0 * t.sin(), 0.0, 1.2 * (t * 1.7).cos());
            let at = self.title_place() + drift;
            self.view.frame(at);
        }
        part(2);
        self.fade(dt);
        self.view.mirrored = matches!(self.screen, Screen::Bag { .. });
        // (While the world goes on they turn to us in the picture only: whoever puts something on wants to see it.)
        if self.view.mirrored
            && let Some(f) = self.stage.me.and_then(|m| self.view.figure_mut(m))
        {
            f.pose.yaw = 0.35;
        }
        self.draw_map(dt);
        self.dress();
        self.model();
        if !halted {
            self.view.advance(dt);
        } else if matches!(
            self.screen,
            Screen::Bag { .. } | Screen::Stone { tab: 4, .. }
        ) {
            // The warden in the bag turns slowly, facing us most of the time.
            self.turn += dt;
            let yaw = 0.35 + 0.95 * (self.turn * 0.8).sin();
            self.view.turntable(dt, yaw);
        }
        part(3);
        if let Some(mut s) = self.smoke.take() {
            s.after(self);
            self.smoke = Some(s);
        }
        part(0);
        self.gauges(dt);
        self.menus(dt);
        self.hud.advance(&self.view, dt);
        part(4);
        self.hear(dt);
        self.feels(dt);
        part(5);
        self.parts = parts;
        self.buttons.next();
        self.own = from.elapsed();
    }

    /// What this warden was told and has read. (A text that is not in the game any more is left out.)
    fn diary(&self) -> Vec<(String, String)> {
        let Some(r) = &self.run else {
            return Vec::new();
        };
        let said = crate::logic::talk::diary(&self.content, &r.heard);
        said.map(|s| (s.who.clone(), s.text.clone())).collect()
    }

    /// Keeps the map of this area: draws it aside, and shows more of it as more is seen.
    fn draw_map(&mut self, dt: f32) {
        let Some(r) = &self.run else { return };
        let id = r.session.mirror.area.area;
        let Some(a) = self.content.area(id) else {
            return;
        };
        let ch = &mut self.chart;
        if let Some((of, job)) = ch.job.take_if(|j| j.1.is_finished()) {
            ch.sheet = job.join().ok().map(|s| (of, s));
            ch.old = true;
        }
        if ch.sheet.as_ref().is_none_or(|s| s.0 != id) {
            ch.sheet = None;
            if ch.job.is_none() {
                let path = format!("{}area/{}/area.json", crate::view::assets::GEN, a.def.key);
                let plan = godot::classes::FileAccess::get_file_as_string(&path).to_string();
                let c = self.content.clone();
                let draw = move || Sheet::draw(c.area(id).expect("it is there"), &plan);
                ch.job = Some((id, std::thread::spawn(draw)));
            }
        }
        if let Some((_, s)) = ch.sheet.as_ref().filter(|_| std::mem::take(&mut ch.old)) {
            self.hud.set_chart(s.w, s.h, &s.show(a, &r.seen));
        }
        if self.screen == (Screen::Map { all: false }) {
            let (x, z) = self.buttons.go(&self.settings.keys);
            ch.pan += V2 { x, z } * (dt * 60.0);
            // (Not farther than there is something.)
            let (lo, size) = atlas::bounds(a);
            let to = r.hero.pos + ch.pan;
            ch.pan.x += to.x.clamp(lo.x, lo.x + size.x) - to.x;
            ch.pan.z += to.z.clamp(lo.z, lo.z + size.z) - to.z;
        } else {
            ch.pan = V2::ZERO;
        }
    }

    /// Between two maps it is dark for a moment: the picture goes, the map is loaded, the picture comes.
    fn fade(&mut self, dt: f32) {
        if let Some((from, _, seen @ None)) = &mut self.loaded
            && self.hud.dark < 0.5
        {
            *seen = Some(from.elapsed());
        }
        // (With reduced flash so slowly that no tenth of a second changes the picture by more than a tenth or so.)
        let (away, back) = if self.settings.reduced_flash {
            (0.8, 1.2)
        } else {
            (0.12, 0.22)
        };
        let slow = self.settings.reduced_flash;
        let Some((t, msg)) = &mut self.going else {
            self.opening = None;
            // (The frame that loaded a map is a long one: it counts as a short one.)
            self.hud.dark = (self.hud.dark - dt.min(0.05) / back).max(0.0);
            return;
        };
        // (A door swings first. It is only dark once the host has said yes: whoever is refused never sees it dark.
        // With reduced flash it has to become dark slowly, and so before the answer.)
        let mut away: f32 = away;
        if let ClientMsg::Exit { exit } = msg {
            self.opening = Some(*exit);
            away = away.max(crate::view::ways::SWING);
        }
        let before = *t;
        *t += dt;
        if slow {
            self.hud.dark = (*t / away).min(1.0);
        }
        if before < away && *t >= away {
            let msg = msg.clone();
            match &mut self.run {
                Some(r) => r.session.say(msg),
                None => self.going = None,
            }
        } else if *t > 2.0 + away {
            // (Nobody has answered: it does not stay so for ever.)
            self.going = None;
        }
    }

    /// Somebody stands before the title's church for as long as one chooses how a new warden looks.
    fn model(&mut self) {
        let Screen::NewWarden { look, .. } = &self.screen else {
            if let Some(id) = self.model.take() {
                self.view.despawn(id);
                self.view.model = None;
            }
            return;
        };
        let outfit = Outfit::plain(*look);
        let at = self.title_place() + Vector3::new(0.0, 0.0, 2.6);
        let id = *self
            .model
            .get_or_insert_with(|| self.view.spawn(Kind::Warden(outfit), at, 0.3));
        if self
            .view
            .figure(id)
            .is_some_and(|f| f.kind.outfit() != Some(outfit))
        {
            self.view.dress(id, outfit);
        }
        let yaw = 0.35 + 0.95 * (self.time * 0.8).sin();
        self.view.model = Some((id, yaw));
        let light = at + Vector3::new(0.3, 1.6, 1.4);
        self.view.fx.steady.push((light, 3.2, 2.2, Hue::White));
    }

    /// Whatever is put on is seen at once, by oneself and by friends.
    fn dress(&mut self) {
        if self.smoke.as_ref().is_some_and(|s| s.is_broken("clothes")) {
            return;
        }
        let Some(r) = &mut self.run else { return };
        let outfit = stage::outfit(&r.hero);
        let look = &mut r.hero.save.sheet.look;
        let before = *look;
        outfit.pack(look);
        let new = before != *look;
        if self.stage.wears != Some(outfit) {
            self.stage.wears = Some(outfit);
            if let Some(me) = self.stage.me {
                self.view.dress(me, outfit);
            }
        }
        if new {
            let sheet = r.hero.save.sheet.clone();
            r.session.say(ClientMsg::Sheet(sheet));
        }
    }

    fn input(&mut self) -> Input {
        let Some(r) = &mut self.run else {
            return Input::default();
        };
        let (h, m) = (&r.hero, &r.session.mirror);
        let mut i = Input {
            aim: h.pos + V2::from_angle(h.face) * 3.0,
            ..Default::default()
        };
        r.under = None;
        if self.screen != Screen::None {
            return i;
        }
        if let Some(s) = self.smoke.as_mut()
            && let Some(i) = s.input(&self.content, h, m)
        {
            return i;
        }
        let keys = &self.settings.keys;
        let b = &self.buttons;
        let (x, z) = b.go(keys);
        i.go = V2 { x, z };
        if b.pad {
            let dir = b.look().map(|(x, z)| V2 { x, z });
            let ahead = dir.unwrap_or(if i.go.len() > 0.1 {
                i.go
            } else {
                V2::from_angle(h.face)
            });
            // The stick points roughly; the nearest enemy that way is meant.
            let wide = if dir.is_some() { 0.35 } else { 1.0 };
            let meant = m
                .foes
                .iter()
                .filter(|(_, f)| f.can_be_hit() && f.pos.dist(h.pos) < 8.0)
                .map(|(e, f)| {
                    (
                        e,
                        f,
                        knell_sim::geom::turn(ahead.angle(), (f.pos - h.pos).angle()).abs(),
                    )
                })
                .filter(|(_, f, off)| *off < wide || f.pos.dist(h.pos) < 1.4 && *off < 1.6)
                .min_by(|a, b| {
                    (a.1.pos.dist(h.pos) + a.2 * 2.0).total_cmp(&(b.1.pos.dist(h.pos) + b.2 * 2.0))
                });
            r.under = meant.map(|m| *m.0);
            i.aim = meant.map_or(h.pos + ahead.unit() * 4.5, |m| m.1.pos);
        } else {
            let mouse = Vector2::new(b.mouse.0, b.mouse.1);
            let k = self.view.magnified();
            // Whoever is under the pointer is meant, body and all, not the floor behind them.
            let touch = |f: &knell_sim::FoeView| {
                let feet = self.view.to_window(v3(f.pos));
                let tall = if self.content.foe(f.snap.kind).is_some_and(FoeDef::is_boss) {
                    92.0
                } else {
                    56.0
                };
                let d = (mouse - feet) / k;
                (d.x.abs() < tall * 0.3 && d.y < 8.0 && d.y > -tall).then_some(d.x.abs())
            };
            let over = m.foes.iter().filter(|f| f.1.can_be_hit());
            let over = over.filter_map(|(e, f)| Some((*e, f.pos, touch(f)?)));
            let over = over.min_by(|a, b| a.2.total_cmp(&b.2));
            r.under = over.map(|o| o.0);
            let floor = self.view.to_floor(mouse);
            let floor = V2 {
                x: floor.x,
                z: floor.z,
            };
            // Elsewhere one points past one's own chest, not past one's feet.
            let chest = self.view.to_window(v3(h.pos) + Vector3::new(0.0, 0.9, 0.0));
            let chest = self.view.to_floor(chest);
            let dir = floor
                - V2 {
                    x: chest.x,
                    z: chest.z,
                };
            // (What comes down where one points is meant for the ground there.)
            let mut placed = skills::BUTTONS.iter().zip(&h.kit.skills);
            let ground = placed.any(|(a, s)| s.is_placed() && b.hits(keys, *a));
            i.aim = match over {
                Some(o) => o.1,
                None if ground => floor,
                None => h.pos + dir,
            };
        }
        i.attack = b.holds(keys, Action::Attack);
        i.skill = skills::BUTTONS.iter().position(|a| b.hits(keys, *a));
        i.keep = skills::BUTTONS.map(|a| b.holds(keys, a));
        i.dodge = b.hits(keys, Action::Dodge);
        i.pour = b.hits(keys, Action::Pour);
        i.drink = b.hits(keys, Action::Drink);
        i.help = b.holds(keys, Action::Use);
        if b.hits(keys, Action::Ping) {
            let at = i.aim;
            r.session.say(ClientMsg::Ping {
                pos: at.into(),
                kind: 0,
            });
        }
        i
    }

    fn play(&mut self, dt: f32) {
        let input = self.input();
        // (A bot says by itself what it wants.)
        let by_hand = self.smoke.as_ref().is_none_or(|s| s.doors.is_some());
        let takes = self.screen == Screen::None
            && (self.buttons.hits(&self.settings.keys, Action::Use)
                || self.smoke.as_ref().is_some_and(Smoke::takes));
        let numbers = self.settings.numbers;
        let Some(r) = &mut self.run else { return };
        r.session.set_ease(self.settings.ease);
        r.played += f64::from(dt);
        r.weak -= dt;
        if input.pour && r.hero.bowl < 100.0 && r.weak <= 0.0 && !r.hero.downed {
            r.weak = 0.8;
            self.stage.hear("bowl/weak", 1.0, None);
        }
        let c = self.content.clone();
        let deals = r.hero.save.deals.clone();
        let whom = r.session.mirror.trade.as_ref().map(|t| t.with);
        for s in r.session.update(dt, &input, &mut r.hero) {
            match s {
                // What is given to somebody is on the disk before they hear of it.
                Show::Own(Out::SaveThen(msg)) => {
                    let host = matches!(msg, ClientMsg::TradeLogged(_));
                    broken::moment(if host { "log" } else { "aside" });
                    r.save_in = None;
                    let msg = match self.saves.store(r.slot, &r.character()) {
                        Ok(()) => msg,
                        Err(e) => {
                            self.stage.news.push((format!("Saving failed: {e}"), HOT));
                            r.hero.cannot(&msg)
                        }
                    };
                    broken::moment(if host { "logged" } else { "held" });
                    r.session.say(msg);
                    broken::said();
                }
                Show::Own(Out::Save) => r.save_in = Some(0.0),
                Show::Own(o) => {
                    if matches!(o, Out::Level(_)) {
                        r.save_in = Some(0.2);
                    }
                    if let Some(s) = &mut self.smoke {
                        s.own(&o);
                    }
                    if let (Out::Hurt { amount }, Some(s)) = (&o, &mut self.smoke) {
                        s.hurts(*amount);
                    }
                    let m = &r.session.mirror;
                    self.stage
                        .own(&mut self.view, &mut self.hud, &c, &r.hero, m, &o, numbers);
                }
                Show::World(msg) => {
                    let m = &r.session.mirror;
                    if let ServerMsg::Death { kind, .. } = &msg {
                        r.save_in.get_or_insert(6.0);
                        if let Some(f) = c.foe(*kind).and_then(|d| falls(d, &mut r.felled)) {
                            r.won = f.victory;
                            r.save_in = Some(0.5);
                            self.hud.banner = Some((f.banner.0, f.banner.1, -2.2));
                        }
                    }
                    // The story, and how far an area is.
                    match &msg {
                        ServerMsg::Story { .. } => r.save_in = Some(0.0),
                        ServerMsg::Area(_) | ServerMsg::Enter { .. } => {
                            r.save_in = Some(r.save_in.map_or(0.5, |t| t.min(0.5)));
                        }
                        _ => {}
                    }
                    if let ServerMsg::TradeOver { why } = &msg {
                        let who = whom.and_then(|w| m.friends.get(&w));
                        let who =
                            who.map_or("Your friend".into(), |f| f.info.sheet.name.to_string());
                        if let Some(s) = crate::logic::trade::why(*why, &who) {
                            self.stage.news.push((s, DIM));
                        }
                    }
                    if let ServerMsg::Left { player, why } = &msg {
                        let _ = (player, why);
                        self.stage.news.push(("A friend has left".into(), DIM));
                    }
                    if let ServerMsg::Welcome { area, .. } | ServerMsg::Enter { area, .. } = &msg
                        && let Some(a) = c.area(area.area)
                        && self
                            .view
                            .area
                            .as_ref()
                            .is_none_or(|v| v.desc.name != a.def.key)
                    {
                        let from = std::time::Instant::now();
                        if let Err(e) = self.view.load_area(&a.def.key) {
                            godot_error!("area: {e}");
                        }
                        self.loaded = Some((from, from.elapsed(), None));
                    }
                    let mut refused = false;
                    if matches!(&msg, ServerMsg::Enter { .. } | ServerMsg::No(_)) {
                        let asked = self.going.take().map(|g| g.1);
                        // (The host knows better than we did whether a door opens: it says no, we say why.)
                        if let (Some(ClientMsg::Exit { exit }), ServerMsg::No(_)) = (asked, &msg) {
                            let why = c.area(m.area.area).and_then(|a| {
                                let e = a.def.exits.get(usize::from(exit))?;
                                ways::missing(&c, m, a, &e.after, v2(e.at[0], e.at[1]))
                            });
                            self.stage.shut(why.unwrap_or(ways::REFUSED.into()));
                            refused = true;
                        }
                    }
                    if matches!(&msg, ServerMsg::Enter { .. } | ServerMsg::Welcome { .. }) {
                        self.hud.dark = 1.0;
                    }
                    if let ServerMsg::Enter { area, .. } = &msg
                        && let Some(a) = c.area(area.area)
                    {
                        let line = a.def.line.clone();
                        self.hud.banner = Some((a.def.name.clone(), line, 0.0));
                    }
                    if !refused {
                        self.stage.world(
                            &mut self.view,
                            &mut self.hud,
                            &c,
                            &r.hero,
                            m,
                            &msg,
                            numbers,
                        );
                    }
                }
                Show::Notice(n) => {
                    let (text, color) = match n {
                        Notice::Joined => {
                            if matches!(self.screen, Screen::Join { .. }) {
                                self.screen = Screen::None;
                                self.ui.reset();
                            }
                            ("You are in your friend's world".to_string(), GREEN)
                        }
                        Notice::CouldNotJoin(t) => {
                            self.trouble = t.0.clone();
                            if matches!(self.screen, Screen::Join { .. }) {
                                continue;
                            }
                            (format!("Could not join: {}", t.0), HOT)
                        }
                        Notice::Reconnecting => ("Connection lost. Reconnecting ...".into(), HOT),
                        Notice::Reconnected => ("Reconnected".into(), GREEN),
                        Notice::Alone(t) => (format!("{} You go on alone.", t.0), HOT),
                    };
                    self.stage.news.push((text, color));
                    // A world that goes on alone, or another one, is told by no message.
                    self.stage.cleared = r.session.mirror.area.cleared;
                }
            }
        }
        let still = |d: &knell_sim::Deal| r.hero.save.deals.iter().any(|x| x.id == d.id);
        let over = !deals.iter().all(still);
        if over {
            broken::moment("done");
            self.settled(&deals);
        }
        let Some(r) = &mut self.run else { return };
        if let Some(a) = c.area(r.session.mirror.area.area)
            && atlas::look_around(&mut r.seen, a, r.hero.pos)
        {
            self.chart.old = true;
            r.save_in.get_or_insert(8.0);
        }
        if self.screen == Screen::None && self.buttons.hits(&self.settings.keys, Action::Errand) {
            let (m, me) = (&r.session.mirror, r.hero.pos);
            let words = self.guide.turn(&c, m, me, &self.built, &r.seen);
            self.stage.news.push((words, GOLD));
        }
        // Somebody talks, or there is something to read.
        let lines = self
            .stage
            .sync_people(&mut self.view, &c, r.hero.pos, &r.session.mirror);
        let heard: std::collections::BTreeSet<String> = r.heard.iter().cloned().collect();
        let free = self.stage.loot.nearest(r.hero.pos).is_none() && !r.stone && !r.hero.downed;
        let press = takes && free && by_hand;
        let fight = r.calm < 1.0;
        let talked = self.talk.open.as_ref().is_some_and(|o| !o.small);
        let came = self
            .talk
            .step(dt, r.hero.pos, &lines, &heard, (fight, press));
        if talked && self.talk.open.is_none() {
            self.stage.hear("ui/talk_close", 1.0, None);
        }
        if came.took {
            // (Whoever stops listening to somebody does not at once ask a friend for a trade.)
            self.buttons.eat();
        }
        let takes = takes && !came.took;
        if let Some((key, who)) = came.opened {
            let opened = key.clone();
            // (The same key twice would be the same page twice.)
            if !heard.contains(&key) {
                self.stage.hear("ui/diary", 1.0, None);
                r.heard.push(key);
                r.save_in = Some(0.5);
            }
            let murmur = sounds::murmur(&who, &opened);
            self.stage.hear("ui/talk_open", 1.0, None);
            let from = lines.iter().find(|l| l.who == who).map(|l| up(l.at, 1.5));
            self.stage.hear(murmur, 1.0, from);
            if opened == "act2/osk_fog" {
                self.stage.hear("thing/hurdle_shut", 1.0, None);
            }
        }
        // Somebody works for us, or the story asks.
        let mut wants = match came.does.as_str() {
            "smith" => Some(2),
            "stash" => Some(1),
            _ => None,
        }
        .map(|tab| Screen::Stone {
            tab,
            page: 0,
            pick: None,
        });
        let m = &r.session.mirror;
        self.question = c.area(m.area.area).and_then(|a| {
            let events = a.def.events.iter().enumerate();
            let near = |e: &knell_sim::EventDef| e.points[0].dist(r.hero.pos) < e.radius + 1.0;
            let mut asks = events.filter(|(i, e)| e.choose > 0 && m.ready(&c, *i) && near(e));
            asks.next().map(|(i, _)| i)
        });
        if let Some(event) = self.question.filter(|_| takes && free && !fight)
            && by_hand
        {
            wants = Some(Screen::Choice { event });
        }
        let takes = takes && wants.is_none();
        let talks = self.talk.open.as_ref().map(|o| o.line.who.clone());
        self.stage.gestures(&mut self.view, talks.as_deref());
        self.asks = self.talk.asks(r.hero.pos, &lines, fight).cloned();
        let stone = c.area(r.session.mirror.area.area).is_some_and(|a| {
            let ways = r.session.mirror.area.ways;
            let near = |(i, w): (usize, &knell_sim::WayDef)| {
                ways >> i & 1 == 1 && w.at.dist(r.hero.pos) < 1.8
            };
            a.def.waypoints.iter().enumerate().any(near)
        });
        r.stone = stone && r.hero.at_ease(&r.session.mirror);
        let bare = self.stage.loot.nearest(r.hero.pos).is_none();
        let opens = takes && r.stone && bare && by_hand;
        if takes
            && !r.hero.downed
            && r.hero.lifting.is_none()
            && let Some(i) = self.stage.loot.nearest(r.hero.pos)
        {
            let taken = self.stage.loot.take(i, &mut r.hero, |l| l.free);
            if let Some((item, lies, what)) = taken {
                self.view.fx.loot_taken(lies.beam);
                let color = menus::rarity_color(item.rarity);
                let name = describe(&c.loot, &item).map(|d| d.name);
                match what {
                    Picked::Kept => {
                        self.stage.hear("world/pickup", 1.0, None);
                        // (The table it belongs to answers.)
                        let mut relics = c.loot.relics.iter();
                        if relics.any(|r| r.id == item.relic && r.key == "first_cup") {
                            self.stage.hear("step/cup_1", 1.0, None);
                        }
                        self.stage.news.extend(name.map(|n| (n, color)));
                        // (What is rare is safe at once, whatever happens next.)
                        r.save_in = Some(if item.rarity >= 2 { 0.0 } else { 0.5 });
                    }
                    Picked::Sold { gold } => {
                        r.sold += 1;
                        // (Thing and gold are in one file: it is the one or the other.)
                        r.save_in = Some(0.0);
                        let (line, color, sound) =
                            self.sales.sold(name.unwrap_or_default(), color, gold);
                        // Several in quick succession are one line, and one sound.
                        if let Some(old) = self.sales.instead_of.take() {
                            self.hud.news.retain(|n| n.0 != old);
                            self.stage.news.retain(|n| n.0 != old);
                        }
                        self.stage.news.push((line, color));
                        if sound {
                            self.stage.hear("world/gold", 1.0, None);
                        }
                    }
                }
            }
        }
        // Before somebody is there the next area is begun, so that it is not dark for long.
        // (Not while they look at some other place.)
        let looks = matches!(self.screen, Screen::Stone { .. } | Screen::Map { .. });
        if let Some(a) = c.area(r.session.mirror.area.area).filter(|_| !looks) {
            const NEAR: f32 = 50.0;
            let far = |e: &knell_sim::ExitDef| r.hero.pos.dist(v2(e.at[0], e.at[1]));
            let ways = a.def.exits.iter().filter(|e| self.built.contains(&e.to));
            let next = ways.min_by(|a, b| far(a).total_cmp(&far(b)));
            if let Some(e) = next.filter(|e| far(e) < NEAR) {
                self.view.prepare(&e.to, v3(e.arrive));
            }
        }
        // (A bot takes whatever there is at every moment, and would go back and forth: it says itself when it wants through.)
        if takes
            && by_hand
            && let Some(a) = c.area(r.session.mirror.area.area)
        {
            let m = &r.session.mirror;
            match ways::here(&c, m, r.hero.pos, |to| self.built.iter().any(|b| b == to)) {
                Some(Way::On(i)) if self.going.is_none() => {
                    let e = &a.def.exits[i];
                    if e.door.is_some() {
                        self.stage
                            .hear("world/door", 1.0, Some(v3(v2(e.at[0], e.at[1]))));
                    }
                    self.going = Some((0.0, ClientMsg::Exit { exit: i as u8 }));
                }
                Some(Way::Shut(_, why)) if self.rattle <= 0.0 => {
                    self.rattle = 1.2;
                    self.stage.shut(why);
                }
                _ => {}
            }
        }
        self.rattle -= dt;
        if let Some(s) = wants {
            if came.does == "stash" {
                self.stage.hear("penny/pack", 1.0, None);
            }
            self.go(s);
        } else if opens {
            self.go(Screen::Stone {
                tab: 0,
                page: 0,
                pick: None,
            });
        }
        let Some(r) = &mut self.run else { return };
        let full = r.hero.bowl >= 100.0;
        if full && !r.bowl {
            self.stage.hear("bowl/full", 1.0, None);
        }
        r.bowl = full;
        let still = self.settings.reduced_flash;
        self.stage
            .sync(&mut self.view, &c, &r.hero, &r.session.mirror, dt, still);
        self.stage
            .doors(&mut self.view, &c, &r.session.mirror, self.opening);
        let here = r.session.mirror.friends.values();
        let cloak = r.hero.save.sheet.look[0];
        let cloak = (here.count() > 0).then_some(cloak);
        self.stage.numbers(&mut self.hud, dt, cloak);
        r.down = if r.hero.downed { r.down + dt } else { 0.0 };
        // Between fights only: with friends the world goes on, and an enemy may come.
        if matches!(self.screen, Screen::Stone { .. }) && !r.hero.at_ease(&r.session.mirror) {
            self.stage
                .news
                .push(("Not while enemies are near".into(), HOT));
            self.screen = Screen::None;
            self.ui.reset();
        }
        // Is there a fight?
        let up = |f: &&knell_sim::FoeView| {
            !matches!(f.snap.act, Does::Idle | Does::Hidden) && !f.is_calm() && !f.friend
        };
        let near = r.session.mirror.foes.values().filter(up);
        let fight = near.filter(|f| f.pos.dist(r.hero.pos) < 14.0).count() > 0;
        r.calm = if fight { 0.0 } else { r.calm + dt };
        // Large words make room for a fight.
        if fight
            && let Some(b) = &mut self.hud.banner
            && b.2 > 0.0
            && !matches!(b.0.as_str(), "A feast!")
        {
            b.2 = b.2.max(3.6);
        }
        r.won -= dt;
    }

    fn mood(&self) -> Mood {
        let Some(r) = &self.run else {
            return Mood::Title;
        };
        let m = &r.session.mirror;
        let friends_up = m
            .friends
            .values()
            .any(|f| !f.info.downed && f.state.is_some());
        if r.hero.downed && !friends_up {
            return Mood::Defeat;
        }
        if r.won > 0.0 {
            return Mood::Victory;
        }
        match m.area.boss {
            Some(b) if b.phase > 0 => Mood::BossLate,
            Some(_) => Mood::Boss,
            None if self.stage.lesser.is_some() => Mood::Lesser,
            None if r.calm < 1.0 => Mood::Combat,
            None => Mood::Explore,
        }
    }

    fn hear(&mut self, dt: f32) {
        for n in std::mem::take(&mut self.ui.sounds) {
            self.audio.say(&self.view, n);
        }
        let centre = self.run.as_ref().map_or(Vector3::ZERO, |r| v3(r.hero.pos));
        let sea = self.stage.sea;
        let depth = self
            .run
            .as_ref()
            .map(|r| r.session.mirror.depth(&self.content, r.hero.pos));
        let area = self.run.as_ref().map(|r| r.session.mirror.area.area);
        let area = area
            .and_then(|a| self.content.area(a))
            .unwrap_or(&self.content.areas[0]);
        let place = sounds::place(&area.def.key);
        let stony = place.is_some_and(|p| p.steps == "wet_stone");
        for (p, wet) in std::mem::take(&mut self.view.steps) {
            let salt = sea.map(|_| depth != Some(knell_sim::Depth::Dry));
            let name = match (place.map_or("grass", |p| p.steps.as_str()), wet) {
                _ if salt == Some(true) => "hero/step_wade".to_owned(),
                _ if salt == Some(false) => "hero/step_sand".to_owned(),
                // (Wet stone has a sound of its own.)
                ("grass" | "earth", true) => "hero/step_water".to_owned(),
                (ground, _) => format!("hero/step_{ground}"),
            };
            self.stage.hear(name, 1.0, Some(p));
        }
        let body = run_look(self.run.as_ref());
        self.stage.voice = sounds::voice(body, self.settings.voice);
        for h in std::mem::take(&mut self.stage.sounds) {
            self.audio.play(&self.view, &h, centre);
        }
        let on = |b: bool, v: f32| if b { v } else { 0.0 };
        let run = self.run.as_ref();
        // Of all that belongs to some area only what belongs to this one. (At the title the first one is heard.)
        for l in sounds::ambience() {
            // (While the barn burns nothing else is heard of it.)
            let here = place.filter(|_| !self.stage.flight);
            let here = here.and_then(|p| p.loops.get(l)).copied();
            self.audio.hold(l, here.unwrap_or(0.0), 2.0);
        }
        // The choir sings one chord: all three notes begin at the same moment, and are silenced by loudness alone.
        let [one, two, three] = self.stage.notes;
        let some = one + two + three > 0.0;
        for (name, part) in [
            ("chorister/note_1_loop", one),
            ("chorister/note_2_loop", two),
            ("chorister/note_3_loop", three),
        ] {
            let part = if some { part.max(0.01) } else { 0.0 };
            self.audio
                .hold(name, (part * 20.0).round() / 20.0 + on(some, 0.001), 0.15);
        }
        // The gatehouse: a kettle, work at the anvil once Tamsin is there, and novices who sing badly.
        let home = area.def.key == "gatehouse" && run.is_some();
        let there = |who: &str| home && self.stage.person(who).is_some();
        let novices = (1..=6).any(|i| there(&format!("novice_{i}")));
        self.audio.hold("house/kettle_loop", on(home, 0.5), 2.0);
        self.audio.hold("house/novices_loop", on(novices, 0.6), 2.0);
        let tamsin = there("tamsin");
        if home {
            self.chores -= dt;
            if self.chores < 0.0 {
                self.chores = 9.0 + (self.time * 7.3) % 11.0;
                let mut some = vec!["house/kettle", "house/pour"];
                if tamsin {
                    some.extend(["house/anvil", "house/quench"]);
                }
                some.extend(there("dog").then_some("dog/pant"));
                some.extend(there("penny").then_some("penny/bray"));
                let n = (self.time * 3.1) as usize % some.len();
                self.audio.say(&self.view, some[n]);
            }
        }
        // Aunt Haw in her tree calls down to whoever comes near, and the tree shakes.
        let orchards = area.def.key == "orchards";
        let up = orchards
            && self
                .stage
                .place_of("villager_a")
                .zip(run)
                .is_some_and(|(p, r)| {
                    let needle = ["needle".to_owned()];
                    let done = r.session.mirror.all_done(&self.content, &needle);
                    !done && p.dist(r.hero.pos) < 12.0
                });
        if up {
            self.chores -= dt;
            if self.chores < 0.0 {
                self.chores = 8.0 + (self.time * 7.3) % 7.0;
                let calls = !((self.time * 3.1) as usize).is_multiple_of(3);
                let some = ["people/tree_shake", "people/tree_call"];
                self.audio.say(&self.view, some[usize::from(calls)]);
            }
        } else if orchards {
            self.chores = 0.0;
        }
        let mended = run.map_or(0, |r| r.session.mirror.behind(&self.content, 2));
        let inn = area.def.key == "rowan_inn" && run.is_some();
        let (two, full) = ((1..3).contains(&mended), mended >= 3);
        // The more have come home the more there is to be heard: an oven, hens, the sign in the wind, a fiddle.
        if inn && self.mended != Some(mended) {
            if self.mended.is_some_and(|m| m < mended) {
                self.audio.say(&self.view, "step/someone_home");
                self.audio.say(&self.view, "house/roof_mend");
            }
            self.mended = Some(mended);
        }
        if inn {
            self.chores -= dt;
            if self.chores < 0.0 {
                self.chores = 8.0 + (self.time * 7.3) % 13.0;
                let some = ["house/sign", "house/hens", "house/oven", "penny/step"];
                let n = (self.time * 3.1) as usize % (1 + mended.min(3));
                self.audio.say(&self.view, some[n]);
            }
        }
        self.audio
            .hold("house/fiddle_loop", on(inn && full, 0.35), 2.0);
        self.audio
            .hold("house/inn_two_loop", on(inn && two, 0.8), 2.0);
        self.audio
            .hold("house/inn_full_loop", on(inn && full, 0.8), 2.0);
        // What is carried and glows, and the lantern one follows: by how near they are.
        for (name, part) in [
            ("step/iron_loop", self.stage.glowing),
            ("windfall/wasps_loop", self.stage.wasps),
            ("windfall/roll_loop", self.stage.apples),
            ("step/lantern_loop", self.stage.lantern),
            ("thurifer/swing_loop", self.stage.censer),
            ("thing/mill_loop", self.stage.mill),
        ] {
            self.audio.hold(name, (part * 8.0).round() / 8.0, 0.4);
        }
        self.audio.hold(
            "world/tide_loop",
            on(sea.is_some_and(|s| s.moves), 0.7),
            1.5,
        );
        let deep = depth == Some(knell_sim::Depth::Deep) && sea.is_some();
        self.audio.hold("world/current_loop", on(deep, 0.8), 0.8);
        // The Tidewife's two pieces are one: which of them one hears is up to the water.
        let conducts = |f: &knell_sim::FoeView| {
            let beats = self
                .content
                .foe(f.snap.kind)
                .is_some_and(|d| d.beat.is_some());
            beats && !matches!(f.snap.act, Does::Idle | Does::Hidden)
        };
        self.audio.time_of = run.and_then(|r| {
            let m = &r.session.mirror;
            m.foes.values().any(conducts).then_some(m.now / 1000.0)
        });
        self.audio.pair = sea.map(|s| ("music/tidewife", "music/tidewife_high", s.level));
        let wind = self.stage.wind;
        self.audio.hold(
            "world/wind_loop",
            on(run.is_some() && !stony, 0.4 + 0.6 * wind),
            0.6,
        );
        let flight = self.stage.flight;
        let wall = match (self.stage.front, run) {
            (Some(f), Some(r)) if flight => 1.0 - (f.dist(r.hero.pos) / 22.0).min(0.85),
            _ => 0.0,
        };
        let wall = (wall * 8.0).round() / 8.0;
        self.audio.hold("world/fire_wall_loop", wall, 0.4);
        self.audio
            .hold("world/barn_burning_loop", on(flight, 0.9), 1.0);
        let blaze = on(!flight, (self.stage.blaze / 14.0).min(1.0));
        self.audio.hold("world/fire_loop", blaze, 0.4);
        self.audio.hold(
            "old_harrow/burn_loop",
            on(self.stage.burning_boss, 1.0),
            0.4,
        );
        // The brook, by how near its water is.
        let water = run.map_or(0.0, |r| {
            let to = |s: &knell_sim::geom::Shape| {
                let (lo, hi) = s.bounds();
                let p = r.hero.pos;
                let at = V2 {
                    x: p.x.clamp(lo.x, hi.x),
                    z: p.z.clamp(lo.z, hi.z),
                };
                p.dist(at)
            };
            let near = area.def.water.iter().map(to).fold(99.0, f32::min);
            (1.0 - near / 12.0).max(0.0)
        });
        self.audio
            .hold("world/brook_loop", (water * 5.0).round() / 5.0, 0.8);
        let burns = run.is_some_and(|r| !r.hero.burning.is_empty());
        self.audio.hold("hero/area_linger", on(burns, 1.0), 0.3);
        self.audio.hold(
            "wheelbearer/roll_loop",
            on(self.stage.is_rolling(), 1.0),
            0.15,
        );
        self.audio
            .hold("thing/barrel_loop", on(self.stage.rolls, 0.8), 0.2);
        // (An area may have several: the one who is up.)
        let boss = run.and_then(|r| {
            let m = &r.session.mirror;
            let f = m.area.boss.and_then(|b| m.foes.get(&b.enemy));
            let f = f.or_else(|| m.foes.get(&self.stage.lesser?))?;
            Some(self.content.foe(f.snap.kind)?.key.clone())
        });
        if let Some(b) = boss {
            self.boss = b;
        }
        let def = self.content.foes.iter().find(|f| f.key == self.boss);
        let boss = (
            self.boss.as_str(),
            def.is_some_and(knell_sim::FoeDef::has_cup),
        );
        let mood = self.mood();
        let up = matches!(mood, Mood::Boss | Mood::BossLate | Mood::Lesser);
        let own = def.and_then(|d| d.fame.as_ref()?.piece.clone());
        let piece = match own.filter(|_| up) {
            // (The barn burns behind everybody.)
            _ if self.stage.flight && mood != Mood::Defeat => "music/barn_flight".into(),
            // (The sounds of the end have died away.)
            _ if self.harvest > 7.0 && mood == Mood::Explore => "music/harvest_home".into(),
            Some(own) => own,
            None => {
                let long = self.audio.round_of(self.audio.now());
                self.turns.step(dt, mood, long);
                piece(mood, &area.def.key, boss, mended, &self.turns)
            }
        };
        if self.harvest > 0.0 {
            self.harvest += dt;
            let here = run.map(|r| r.session.mirror.area.area);
            if mood != Mood::Explore || here != self.harvest_in {
                self.harvest = 0.0;
            }
        }
        self.audio.step(dt, &piece);
    }

    // ---- Gauges --------------------------------------------------------------------------------

    fn gauges(&mut self, dt: f32) {
        let beside = self.beside();
        self.beside = None;
        let hud = &mut self.hud;
        for (s, c) in self.stage.news.drain(..) {
            // (The same warning over and over stands there once.)
            if c == HOT || c == GOLD {
                hud.news.retain(|n| n.0 != s);
            }
            hud.news.push((s, c, 0.0));
        }
        // (While somebody talks the news wait.)
        if hud.talk.is_none() {
            hud.news.iter_mut().for_each(|n| n.2 += dt);
        }
        hud.news.retain(|n| n.2 < 6.0);
        if let Some(b) = &mut hud.banner {
            b.2 += dt;
            if b.2 > 4.2 {
                hud.banner = None;
            }
        }
        hud.labels.clear();
        hud.arrows.clear();
        (hud.lead, hud.map) = (None, (0.0, 0.0));
        hud.mates.clear();
        (hud.boss, hud.card, hud.plate, hud.prompt) = (None, None, None, None);
        hud.prompt_of = None;
        hud.task = None;
        hud.gauges = self.run.is_some() && self.screen == Screen::None;
        let Some(r) = &self.run else { return };
        let (c, h, m) = (&self.content, &r.hero, &r.session.mirror);
        let pad = self.buttons.pad;
        let key_of = |a: Action| self.settings.keys.of(a, pad).map_or(String::new(), name);
        hud.health = h.hp / h.stats.hp;
        hud.hp = (h.hp.ceil() as i32, h.stats.hp.round() as i32);
        hud.pour = (h.bowl / 100.0).min(1.0);
        hud.bowl_key = key_of(Action::Pour);
        hud.flask = Some(flask::shown(
            h,
            key_of(Action::Drink),
            dt,
            hud.flask.as_ref(),
        ));
        if hud.flask.as_ref().is_some_and(|f| f.filled <= 0.0) {
            self.stage.hear("hero/flask_filled", 1.0, None);
        }
        if std::mem::take(&mut self.stage.wants_hint) {
            let s = format!(
                "{} drinks from your flask. Blows that land fill it",
                key_of(Action::Drink)
            );
            hud.news.push((s, GOLD, 0.0));
        }
        if std::mem::take(&mut self.stage.learned) {
            let s = format!("{}, Skills: choose what you use", key_of(Action::Bag));
            hud.news.push((s, GOLD, 0.0));
        }
        if h.bowl >= 200.0 {
            hud.bowl_key += "  x2";
        }
        hud.level = (h.save.sheet.level, h.save.xp / h.needed().max(1.0));
        let low = ((0.35 - hud.health) / 0.35).clamp(0.0, 1.0);
        hud.alarm = if h.downed { 1.0 } else { low };
        let mut slots = vec![Slot {
            icon: "slash",
            cool: 0.0,
            secs: 0.0,
            key: key_of(Action::Attack),
            again: false,
            counts: false,
        }];
        let counts = h.in_a_row();
        for (i, a) in skills::BUTTONS.into_iter().enumerate() {
            let whole = h.kit.skills[i].cooldown * (1.0 - h.stats.haste);
            // (With a second charge it can be used although it still recovers.)
            let ready = h.ready(i);
            slots.push(Slot {
                icon: poses::skill_icon(&h.kit.skills[i].key),
                cool: if ready || h.skill_in(i).is_none() {
                    0.0
                } else {
                    (h.cooldowns[i] / whole.max(0.1)).clamp(0.01, 1.0)
                },
                secs: if h.skill_in(i).is_some() {
                    h.cooldowns[i]
                } else {
                    0.0
                },
                key: key_of(a),
                again: h.unties(i),
                counts: counts[i],
            });
        }
        slots.push(Slot {
            icon: "roll",
            cool: (h.dodge_in / h.kit.dodge.cooldown).clamp(0.0, 1.0),
            secs: h.dodge_in.max(0.0),
            key: key_of(Action::Dodge),
            again: false,
            counts: false,
        });
        hud.slots = slots;
        hud.mates = Stage::mates(m);
        self.guide.look(c, m, h.pos, &self.built, dt);
        let next = self.guide.next.as_ref();
        // The last thing there was to do is done: said once, when the feast is over. (Not whenever one comes back.)
        let ended = next.is_some_and(|n| n.words == atlas::END);
        if let Some((area, before)) = &mut self.ended {
            if *area != m.area.area {
                (*area, *before) = (m.area.area, ended);
            } else if ended && !*before && r.won < 0.0 && r.calm > 2.0 && hud.banner.is_none() {
                *before = true;
                let more = "What comes after it comes with a later version. All you have left behind still waits for you";
                hud.banner = Some(("The road ends here for now".into(), more.into(), -1.0));
                // (Two tables answer each other, and then there is music.)
                self.stage.hear("step/two_tables", 1.0, None);
                (self.harvest, self.harvest_in) = (0.01, Some(m.area.area));
            }
        } else {
            self.ended = Some((m.area.area, ended));
        }
        if let Some((_, s)) = self.chart.sheet.as_ref()
            && self.settings.corner_map
            && self.screen == Screen::None
        {
            let mut o = Vec::new();
            let (of, to) = ((&**c, m, &r.seen), (&*self.built, next));
            let right = hud.room(&self.view).0;
            between::corner_map(hud, &mut o, s, of, to, (h.pos, right));
            hud.over.append(&mut o);
            hud.map = (118.0, 90.0);
        }
        hud.task = self.stage.task.clone().filter(|_| m.area.boss.is_none());
        hud.arrows = self.stage.arrows(m);
        let talks = self.talk.open.as_ref().is_some_and(|o| !o.small) || self.stage.card.is_some();
        let busy = self.screen != Screen::None || self.going.is_some() || h.downed;
        let may = signpost::shown(self.settings.arrow, talks, m.area.boss.is_some(), busy);
        hud.lead = self.guide.lead(h.pos, may, dt);
        hud.labels = self.stage.labels(c, m);
        if let Some(b) = m.area.boss
            && let (Some(f), Some(id), Some(d)) = (
                m.foes.get(&b.enemy),
                self.stage.figure_of(b.enemy),
                c.foe(b.kind),
            )
        {
            hud.armour = f32::from(f.snap.armour) / 127.0;
            hud.boss = Some((id, d.name.clone(), f32::from(f.snap.hp) / 255.0));
            hud.card = self.stage.card.map(|t| {
                (
                    id,
                    d.name.clone(),
                    d.fame.as_ref().map_or(String::new(), |f| f.title.clone()),
                    t,
                )
            });
        }
        if let Some(e) = r.under
            && let (Some(f), Some(id)) = (m.foes.get(&e), self.stage.figure_of(e))
            && let Some(d) = c.foe(f.snap.kind).filter(|d| !d.is_boss() && !f.snap.elite)
        {
            hud.plate = Some((id, d.name.clone(), f32::from(f.snap.hp) / 255.0));
        }
        let near = self.stage.loot.nearest(h.pos);
        for (i, (p, item, _)) in self.stage.loot.things.iter().enumerate() {
            if p.dist(h.pos) < 6.0
                && let Some(d) = describe(&c.loot, item)
            {
                hud.labels.push(Label {
                    at: Vector3::new(p.x, 0.5, p.z),
                    text: d.name,
                    color: menus::rarity_color(item.rarity),
                    bar: None,
                    plate: near == Some(i),
                });
            }
        }
        hud.talk = None;
        if self.screen != Screen::None {
            hud.labels.clear();
            return;
        }
        if let Some(o) = &self.talk.open {
            let id = self.stage.person(&o.line.who);
            if o.small {
                // In a fight: over the head, as short as it is.
                let wide = hud.wrap(Face::Small, &o.line.text, 170.0);
                for (i, text) in wide.iter().enumerate() {
                    let high = 2.3 + 0.36 * (wide.len() - 1 - i) as f32;
                    hud.labels.push(Label {
                        at: up(o.line.at, high),
                        text: text.clone(),
                        color: 0xf6ecca,
                        bar: None,
                        plate: true,
                    });
                }
            } else {
                let key = |k: &str| {
                    Some(match k {
                        "pour" => key_of(Action::Pour),
                        "use" => key_of(Action::Use),
                        "dodge" => key_of(Action::Dodge),
                        "strike" => key_of(Action::Attack),
                        "tree" => format!("{}, Tree", key_of(Action::Bag)),
                        _ => return None,
                    })
                };
                // (What we say about buttons is no word of theirs: it stands with the news.)
                if !o.line.hint.is_empty() && self.hinted != o.line.key {
                    self.hinted.clone_from(&o.line.key);
                    let s = talk::with_keys(&o.line.hint, key);
                    hud.news.push((s, GOLD, 0.0));
                }
                hud.talk = Some(crate::view::talk::Talk {
                    who: id,
                    face: o.line.who.clone(),
                    name: o.line.name.clone(),
                    text: o.line.text.clone(),
                    hint: format!("{}: close", key_of(Action::Use)),
                    t: o.t,
                });
            }
        }
        let down = m
            .friends
            .values()
            .find(|f| f.info.downed && f.state.is_some() && f.pos.dist(h.pos) < 2.2);
        hud.prompt = if h.downed {
            // The world waits for a friend as long as one of them stands; when nobody does, all wake soon.
            let up = m
                .friends
                .values()
                .filter(|f| f.state.is_some() && !f.info.downed);
            let near = up.min_by(|a, b| a.pos.dist(h.pos).total_cmp(&b.pos.dist(h.pos)));
            let part = m.lifts.get(&m.me).copied().unwrap_or(0.0);
            Some(match near {
                Some(f) if part > 0.0 => (
                    format!("{:.0} %", part * 100.0),
                    format!("{} is helping you up", f.info.sheet.name),
                ),
                Some(f) => (
                    "You are down".into(),
                    format!(
                        "{} can help you up ({:.0} m away), or pour with you. There is no hurry",
                        f.info.sheet.name,
                        f.pos.dist(h.pos)
                    ),
                ),
                None => {
                    let left = (knell_sim::WIPE - r.down).max(0.0).ceil();
                    let who = if m.friends.is_empty() {
                        "You wake"
                    } else {
                        "All are down. You wake together"
                    };
                    (
                        format!("{left:.0}"),
                        format!("{who} at the last quiet place, with everything you carry"),
                    )
                }
            })
        } else if let Some(f) = down {
            Some((
                key_of(Action::Use),
                format!("Hold to help {} up", f.info.sheet.name),
            ))
        } else if r.stone && near.is_none() {
            let s = "Waystone: travel, stash, smith";
            Some((key_of(Action::Use), s.into()))
        } else if let Some(item) = near.and_then(|i| Some(&self.stage.loot.things.get(i)?.1)) {
            let what = describe(&c.loot, item).map_or("Take it".into(), |d| d.name);
            let icon = menus::item_icon(hud, c, item);
            hud.prompt_of = Some((icon, menus::rarity_color(item.rarity)));
            Some((key_of(Action::Use), what))
        } else if let Some(e) = self
            .question
            .and_then(|i| c.area(m.area.area)?.def.events.get(i))
        {
            Some((key_of(Action::Use), c.words(&e.text).to_owned()))
        } else if let Some(l) = self.asks.as_ref().filter(|l| !l.does.is_empty()) {
            let s = if l.does == "smith" { "smith" } else { "stash" };
            Some((key_of(Action::Use), format!("{}: {s}", l.name)))
        } else if let Some(l) = &self.asks {
            let person = self.stage.person(&l.who).is_some();
            let s = match (person, l.name.is_empty()) {
                (true, false) => format!("Talk to {}", l.name),
                (false, _) => "Read".into(),
                _ => "Look".into(),
            };
            Some((key_of(Action::Use), s))
        } else {
            let way = ways::here(c, m, h.pos, |to| self.built.iter().any(|b| b == to));
            let way = way.map(|w| match w {
                Way::On(_) => (key_of(Action::Use), "Go on".to_string()),
                Way::Shut(_, why) => ("...".into(), why),
            });
            let friend = beside.filter(|_| way.is_none() && r.calm > 1.0);
            self.beside = friend.as_ref().map(|f| f.0);
            let trade = friend.map(|f| (key_of(Action::Use), format!("Trade with {}", f.1)));
            way.or(trade)
        };
        // The pointer of the game: a small cross, lighter over an enemy.
        if !pad && self.smoke.is_none() {
            let k = hud.pixel_now().max(1.0);
            let (x, y) = (
                (self.buttons.mouse.0 / k).round(),
                (self.buttons.mouse.1 / k).round(),
            );
            let c = if r.under.is_some() { HOT } else { 0xf6ecca };
            let mut o = Vec::new();
            for (dx, dy, w, h) in [
                (-6.0, 0.0, 4.0, 1.0),
                (3.0, 0.0, 4.0, 1.0),
                (0.0, -6.0, 1.0, 4.0),
                (0.0, 3.0, 1.0, 4.0),
            ] {
                hud.fill(
                    &mut o,
                    x + dx - 1.0,
                    y + dy - 1.0,
                    w + 2.0,
                    h + 2.0,
                    col(INK, 1.0),
                );
                hud.fill(&mut o, x + dx, y + dy, w, h, col(c, 1.0));
            }
            hud.over.append(&mut o);
        }
    }

    fn menus(&mut self, _dt: f32) {
        self.ui.writing = false;
        let mut screen = std::mem::take(&mut self.screen);
        let mut typed = std::mem::take(&mut self.buttons.typed);
        let (w, h) = self.hud.room(&self.view);
        let run = self.run.as_ref();
        let names = run.map_or(Vec::new(), |r| {
            let of = |f: &knell_sim::Friend| (f.info.id, f.info.sheet.name.to_string());
            r.session.mirror.friends.values().map(of).collect()
        });
        let version = concat!("v", env!("CARGO_PKG_VERSION"));
        let facts = Facts {
            content: &self.content,
            saves: &self.places,
            hero: run.map(|r| &r.hero),
            figure: self
                .view
                .standing()
                .map(|p| self.view.to_picture(p + Vector3::new(0.0, 0.95, 0.0))),
            point: self
                .stage
                .me
                .and_then(|m| self.view.figure(m))
                .map(|f| self.view.to_picture(f.weapon_tip())),
            state: run.map(|r| r.session.state()),
            hosting: run.and_then(|r| r.session.hosting()),
            names,
            stones: run.map_or(Vec::new(), |r| {
                let realm = &r.session.mirror.realm;
                between::stones(&self.content, &r.hero, realm, &self.built)
            }),
            diary: self.diary(),
            chart: self.chart.sheet.as_ref().map(|s| &s.1),
            pan: self.chart.pan,
            seen: run.map(|r| &r.seen),
            built: &self.built,
            mirror: run.map(|r| &r.session.mirror),
            changed: self.barter.changed,
            ready: self.barter.ready_in <= 0.0,
            word: self.barter.word.is_some(),
            next: self.guide.next.clone().filter(|_| run.is_some()),
            tier: run.map_or(0, |r| r.session.mirror.tier),
            at_ease: run.is_some_and(|r| r.hero.at_ease(&r.session.mirror)),
            at_stone: run.is_some_and(|r| r.stone && r.hero.at_ease(&r.session.mirror)),
            // (Not in a fight, and not over what somebody says.)
            ground: run
                .filter(|r| r.calm > 1.0 && !r.hero.downed && self.talk.open.is_none())
                .and_then(|r| {
                    let i = self.stage.loot.nearest(r.hero.pos)?;
                    Some(&self.stage.loot.things.get(i)?.1)
                }),
            online: net::server_address(Some(&self.settings.lilypad)).is_some(),
            joining: run.is_some_and(|r| r.session.is_joining()),
            trouble: &self.trouble,
            shut: self.saves.shut(),
            typed: &typed,
            pastes: self.pastes,
            version,
        };
        self.ui.news.clear();
        if run.is_some_and(|r| r.hero.save.unseen(&self.content).next().is_some()) {
            self.ui.news.push(Tab::Skills);
        }
        let mut pen = Pen {
            ui: &mut self.ui,
            hud: &self.hud,
            o: Vec::new(),
            w,
            h,
        };
        let wanted = menus::draw(&mut pen, &mut screen, &facts, &mut self.settings);
        let mut ops = pen.o;
        drop(facts);
        typed.clear();
        self.screen = screen;
        self.hud.over.append(&mut ops);
        for d in wanted {
            self.act(d);
        }
        // The system's pointer in menus, the game's own in the game.
        if self.smoke.is_none() {
            let playing = self.run.is_some() && self.screen == Screen::None;
            let want = if playing || self.buttons.pad {
                MouseMode::HIDDEN
            } else {
                MouseMode::VISIBLE
            };
            let mut i = godot::classes::Input::singleton();
            if i.get_mouse_mode() != want {
                i.set_mouse_mode(want);
            }
        }
        let _ = (
            GOLD,
            HeroAct::Idle,
            Strike::Ring {
                inner: 0.0,
                radius: 0.0,
            },
        );
    }
}

fn run_look(r: Option<&Run>) -> u8 {
    r.map_or(0, |r| r.hero.save.sheet.look[0])
}
