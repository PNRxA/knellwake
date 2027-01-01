//! Checks for the checks: with `--break=<what>` something goes wrong on purpose, and the smoke run has to notice; with
//! `--die=<when>` the program is killed at an exact moment. `scripts/smoke.sh broken` and `killed` use them.

use std::io::Write as _;

use godot::prelude::*;
use knell_protocol::HeroAct;

use super::menus::{Do, Screen};
use super::{Game, v3};
use crate::logic::{files, saves::Saves};

/// The hard way, like the task manager: nothing is written or closed any more.
fn die(when: &str) -> ! {
    eprintln!("SMOKE: dies {when}");
    std::io::stderr().flush().ok();
    let me = std::process::id().to_string();
    std::process::Command::new("kill")
        .args(["-KILL", &me])
        .status()
        .ok();
    // (Not reached. If there is no such command, at least nothing goes on.)
    std::process::abort()
}

fn die_while_saving() {
    die("saving");
}

/// The moment of a trade at which this game is to die, if any.
static MOMENT: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// One of them has come: `--die=trade_<name>`.
pub fn moment(name: &str) {
    if MOMENT.get().is_some_and(|m| m == name) {
        die(name);
    }
}

/// How many frames ago our word on a trade was sent. (0: not yet.)
static SAID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// It is on its way: `--die=trade_said` a moment later, before anybody can have answered.
pub fn said() {
    SAID.store(1, std::sync::atomic::Ordering::Relaxed);
}

#[derive(Default)]
pub struct Broken {
    pub what: String,
    pub when: String,
    t: f32,
    /// Seconds until it says again what the warden owns.
    says_in: f32,
    things: usize,
    since: f32,
    wall: Option<Gd<godot::classes::MeshInstance3D>>,
}

impl Broken {
    pub fn new(what: Option<&String>, when: Option<&String>) -> Self {
        if let Some(m) = when.and_then(|w| w.strip_prefix("trade_")) {
            MOMENT.set(m.to_owned()).ok();
        }
        Self {
            what: what.cloned().unwrap_or_default(),
            when: when.cloned().unwrap_or_default(),
            ..Self::default()
        }
    }

    pub fn is(&self, what: &str) -> bool {
        self.what == what
    }

    /// `fights`: won in this area.
    pub fn step(&mut self, g: &mut Game, dt: f32, fights: u32) {
        self.t += dt;
        let ago = SAID.load(std::sync::atomic::Ordering::Relaxed);
        if ago > 0 {
            SAID.store(ago + 1, std::sync::atomic::Ordering::Relaxed);
        }
        if ago == 2 {
            moment("said");
        }
        if self.is("saves") {
            g.saves = Saves::new(std::path::Path::new("/dev/null/nowhere"));
        }
        if self.t > 9.0 && self.is("error") {
            godot_error!("on purpose");
            self.what.clear();
        }
        // (Once: the engine catches it, and the game would go on as if nothing had happened.)
        if self.t > 9.0 && self.is("panic") {
            self.what.clear();
            panic!("on purpose");
        }
        if g.run.is_some() {
            self.wrong(g);
            self.last_moments(g, dt, fights);
        } else if self.is("leaving") && self.t > 9.0 {
            // While somebody is at the title their file loses something.
            if let crate::logic::saves::Place::Taken(mut c) = g.saves.load(0)
                && c.save.pack.pop().is_some()
            {
                g.saves.store(0, &c).ok();
                self.what.clear();
            }
        }
    }

    fn wrong(&mut self, g: &mut Game) {
        let screen = g.screen != Screen::None;
        let Some(r) = g.run.as_mut() else { return };
        let at = v3(r.hero.pos);
        match self.what.as_str() {
            "bag" if r.save_in.is_none() && r.hero.save.pack.pop().is_some() => self.what.clear(),
            "nan" if self.t > 9.0 => r.hero.bowl = f32::NAN,
            "lies" if self.t > 9.0 => {
                r.hero.downed = true;
                r.hero.act = HeroAct::Downed;
                r.down = 0.0;
            }
            // Something large stands between us and the warden wherever they go, and nothing shows them through it.
            "wall" => {
                g.view.unline();
                let front = at + Vector3::new(0.0, 0.0, 1.1);
                if self.wall.is_none() {
                    self.wall = g.view.prop(&["haycock"], front, 0.0);
                }
                if let Some(w) = &mut self.wall {
                    w.set_transform(Transform3D::new(
                        Basis::from_scale(Vector3::new(1.6, 1.6, 0.5)),
                        front,
                    ));
                }
            }
            // Nobody is warned any more.
            "unwarned" => g.view.fx.unwarn_all(),
            // More than are allowed, but where they hide nothing.
            "air" => {
                g.view.fx.budget = 20_000;
                let gold = g.view.assets.ramp.gold;
                let far = at + Vector3::new(30.0, 0.0, 0.0);
                g.view.fx.twinkle(far, 1500, 2.0, gold);
            }
            // The world goes on behind a screen.
            "pause" if screen => r.hero.pos.x += 0.01,
            "mute" => {
                g.audio.played.retain(|k, _| !k.starts_with("music/"));
            }
            _ => {}
        }
    }

    fn last_moments(&mut self, g: &mut Game, dt: f32, fights: u32) {
        let Some(r) = g.run.as_mut() else { return };
        let s = &r.hero.save;
        let things = s.pack.len() + s.worn.len() + s.stash.len();
        let level = s.sheet.level;
        self.says_in -= dt;
        if !self.when.is_empty() && (self.says_in <= 0.0 || things != self.things) {
            self.says_in = 0.25;
            // (Not through the engine, which may keep it for a moment.)
            eprintln!("OWNS {:.2} {level} {things}", self.t);
        }
        let more = things > self.things && self.things > 0;
        self.things = things;
        match self.when.as_str() {
            "saving" if fights >= 2 && self.things > 0 => {
                files::HALFWAY.set(die_while_saving).ok();
            }
            "picked" if more && fights >= 2 => die("picked"),
            "maps" if g.going.as_ref().is_some_and(|w| w.0 > 0.1) => die("maps"),
            "bag"
                if g.screen != Screen::None
                    || fights >= 2 && r.calm > 1.0 && things > 2 && !s.pack.is_empty() =>
            {
                if g.screen == Screen::None {
                    // Something is thrown away, and the screen stays open.
                    g.act(Do::Go(Screen::Bag { at: 0 }));
                    g.act(Do::Drop(0));
                    self.since = 0.0;
                } else {
                    self.since += dt;
                    if self.since > 1.0 {
                        die("bag");
                    }
                }
            }
            "boss" => {
                let m = &r.session.mirror;
                let boss = m.area.boss.and_then(|b| m.foes.get(&b.enemy));
                if boss.is_some_and(|b| b.snap.hp < 128) {
                    die("boss");
                }
            }
            _ => {}
        }
    }
}
