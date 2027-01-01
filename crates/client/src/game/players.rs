//! People who do not play as intended. Each goes through the real buttons and screens; what must never happen is checked for all of
//! them: nothing carried disappears, nobody is stuck, a character stays what it was.

use std::collections::BTreeMap;

use knell_protocol::{HeroAct, Item};
use knell_sim::geom::Rng;
use knell_sim::{Input, V2};
use serde::Serialize;

use super::Game;
use super::menus::Screen;
use super::stage::v3;
use crate::logic::buttons::{Action, Button, key};
use crate::logic::saves::Place;
use crate::logic::settings::Settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Who {
    /// Dodges, learns, puts things on. Straight into the hero, not through buttons.
    #[default]
    Good,
    /// Never dodges.
    Careless,
    /// Opens a screen in the middle of every fight and thinks for a while.
    Idler,
    /// Presses everything there is, everywhere, for two minutes.
    Masher,
    /// Gamepad only.
    Pad,
    /// Keyboard and mouse only.
    Desk,
    /// Goes to the title in the worst moments, and comes back. Lets itself be beaten once, as one of them is to lie on the ground.
    Quitter,
    /// Carries as much as there is room for, and wants more.
    Packrat,
    /// Leaves nothing out: every pack, side story, chest, shrine, note and everything people have to say.
    Thorough,
    /// Slow, and overlooks much; on gentle.
    Weak,
}

impl Who {
    pub fn by_name(s: &str) -> Self {
        match s {
            "careless" => Self::Careless,
            "idler" => Self::Idler,
            "masher" => Self::Masher,
            "pad" => Self::Pad,
            "desk" => Self::Desk,
            "quitter" => Self::Quitter,
            "packrat" => Self::Packrat,
            "thorough" => Self::Thorough,
            "weak" => Self::Weak,
            _ => Self::Good,
        }
    }
    pub fn name(self) -> String {
        format!("{self:?}").to_lowercase()
    }
}

/// For people to read (scripts/smoke.sh players makes a table of it).
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub player: String,
    pub result: String,
    pub seconds: f32,
    /// Until the first blow is given or taken.
    pub first_fight: Option<f32>,
    /// By area.
    pub deaths: BTreeMap<String, u32>,
    /// Area and fight, seconds it took, damage taken, least health in percent.
    pub fights: Vec<(String, f32, f32, f32)>,
    /// Areas in the order in which they were left, and the seconds spent there.
    pub stays: Vec<(String, f32)>,
    pub level: u8,
    pub things: usize,
    pub gold: u32,
    pub seen: Sight,
}

/// How well one could see, over all moments that were looked at.
#[derive(Debug, Default, Serialize)]
pub struct Sight {
    pub moments: u32,
    /// Of the edge of the own warden, the part that stands out: on average, and in the worst twentieth of the moments.
    pub hero: f32,
    pub hero_worst: f32,
    /// Of the rims of warnings, the part that no effect hides.
    pub warnings: f32,
    pub warnings_worst: f32,
    /// The worst moments: second, hero, warnings, what was going on.
    pub worst: Vec<(f32, f32, f32, String)>,
}

/// What somebody owns, to compare before and after.
#[derive(Debug, Clone, PartialEq)]
struct Owned {
    level: u8,
    gold: u32,
    things: Vec<Item>,
}

fn owned(g: &Game) -> Option<Owned> {
    let s = &g.run.as_ref()?.hero.save;
    let all = s.worn.iter().chain(&s.pack).chain(&s.stash);
    let mut things: Vec<Item> = all.cloned().collect();
    things.sort_by_key(|i| {
        (
            i.base,
            i.rarity,
            i.level,
            i.relic,
            format!("{:?}", i.affixes),
        )
    });
    Some(Owned {
        level: s.sheet.level,
        gold: s.gold,
        things,
    })
}

pub struct Player {
    pub who: Who,
    rng: Rng,
    held: Vec<Button>,
    t: f32,
    /// Items that came into this world and are neither carried nor on the ground.
    missing: i64,
    down: f32,
    /// Quitter: what has been done, and what was owned at that moment.
    moments: Vec<&'static str>,
    away: Option<(Owned, f32, u32)>,
    /// Idler: seconds until the screen is opened or closed; and health when it was opened.
    think_in: f32,
    was: Option<(f32, V2)>,
    calm_again: f32,
    /// How often a screen was open and the world stood still.
    pauses: u32,
    /// Whether a rule has sold what was picked up.
    sold: bool,
    /// Has pressed everything there is, and plays like anybody else now.
    mashed: bool,
}

/// Where the pointer goes to mean this place.
fn point_at(g: &Game, aim: V2, floor: bool) -> (f32, f32) {
    let up = if floor { 0.0 } else { 0.9 };
    let p = g
        .view
        .to_window(v3(aim) + godot::builtin::Vector3::new(0.0, up, 0.0));
    (p.x, p.y)
}

impl Player {
    pub fn new(who: Who, seed: u64) -> Self {
        Self {
            who,
            rng: Rng::new(seed + 77),
            held: Vec::new(),
            t: 0.0,
            missing: 0,
            down: 0.0,
            moments: Vec::new(),
            away: None,
            think_in: 0.0,
            was: None,
            calm_again: 0.0,
            pauses: 0,
            sold: false,
            mashed: false,
        }
    }

    /// Whether whoever leaves an area now has seen it through. Who presses everything there is may walk out by the way they came,
    /// or begin with another warden: that says nothing yet. Afterwards they have to be in a fight first. `hurt`: since then.
    pub fn sees_through(&self, hurt: f32) -> bool {
        self.who != Who::Masher && (!self.mashed || hurt > 0.0)
    }

    /// Wants to fall now. (Whoever plays well and has a flask does not.)
    pub fn gives_in(&self) -> bool {
        let had = |m: &str| self.moments.contains(&m);
        self.who == Who::Quitter && had("fight") && had("things about") && !had("down")
    }

    /// Plays by buttons, not straight into the hero.
    pub fn by_hand(&self) -> bool {
        matches!(self.who, Who::Pad | Who::Desk | Who::Masher)
    }

    /// Holds exactly these.
    fn hold(&mut self, g: &mut Game, want: Vec<Button>) {
        for b in std::mem::take(&mut self.held) {
            if !want.contains(&b) {
                g.buttons.up(b);
            }
        }
        for b in &want {
            g.buttons.down(*b);
        }
        self.held = want;
    }

    /// Turns what a good player wants into buttons.
    fn play_by_hand(&mut self, g: &mut Game, i: &Input) {
        let pad = self.who == Who::Pad;
        let keys = g.settings.keys.clone();
        let mut want = Vec::new();
        let mut on = |a: Action, yes: bool| {
            if let Some(b) = keys.of(a, pad).filter(|_| yes) {
                want.push(b);
            }
        };
        on(Action::Attack, i.attack);
        on(Action::Dodge, i.dodge);
        on(Action::Pour, i.pour);
        // (Taking things: a press now and then, not held.)
        on(Action::Use, i.help || (self.t * 3.0).fract() < 0.2);
        for (n, a) in super::skills::BUTTONS.into_iter().enumerate() {
            on(a, i.skill == Some(n) || i.keep[n]);
        }
        let Some(h) = g.run.as_ref().map(|r| (r.hero.pos, r.hero.kit.clone())) else {
            return;
        };
        let to = i.aim - h.0;
        if pad {
            let look = if to.len() > 0.3 { to.unit() } else { V2::ZERO };
            for (axis, v) in [(0, i.go.x), (1, i.go.z), (2, look.x), (3, look.z)] {
                g.buttons.axis(axis, v);
            }
        } else {
            on(Action::Left, i.go.x < -0.38);
            on(Action::Right, i.go.x > 0.38);
            on(Action::Up, i.go.z < -0.38);
            on(Action::Down, i.go.z > 0.38);
            let (x, y) = point_at(g, i.aim, i.skill.is_some_and(|s| h.1.skills[s].is_placed()));
            g.buttons.point(x, y);
        }
        self.hold(g, want);
    }

    /// Anything, anywhere.
    fn mash(&mut self, g: &mut Game) {
        const KEYS: [i32; 12] = [
            key::ENTER,
            key::ESCAPE,
            key::TAB,
            key::UP,
            key::DOWN,
            key::LEFT,
            key::RIGHT,
            key::BACKSPACE,
            key::SPACE,
            key::SHIFT,
            'X' as i32,
            'E' as i32,
        ];
        let mut want = Vec::new();
        for _ in 0..self.rng.below(4) {
            want.push(match self.rng.below(5) {
                0 => Button::Key(KEYS[self.rng.below(KEYS.len())]),
                1 => Button::Key(33 + self.rng.below(60) as i32),
                2 => Button::Mouse(1 + self.rng.below(5) as u8),
                3 => Button::Pad(self.rng.below(15) as u8),
                _ => {
                    Button::Key(['W', 'A', 'S', 'D', 'Q', '1', '2', '3'][self.rng.below(8)] as i32)
                }
            });
        }
        let all = g.view.window();
        let (x, y) = (self.rng.range(0.0, all.x), self.rng.range(0.0, all.y));
        g.buttons.point(x, y);
        g.buttons
            .axis(self.rng.below(6) as u8, self.rng.range(-1.0, 1.0));
        if self.rng.below(3) == 0 {
            g.buttons
                .typed
                .push(['a', 'Z', '7', '\u{8}', 'é', '<'][self.rng.below(6)]);
        }
        // (A waiting screen for a new button takes the first that comes.)
        if let Some(b) = want.first() {
            g.bind(*b);
        }
        self.hold(g, want);
        // The window was closed: open it again.
        if std::mem::take(&mut g.quit) {
            g.leave_run();
            g.show_title();
        }
    }

    /// Before each frame. `input`: what a good player would do now. `Err`: something is wrong.
    pub fn before(&mut self, g: &mut Game, input: Option<Input>, dt: f32) -> Result<(), String> {
        self.t += dt;
        match self.who {
            Who::Masher if self.t < 120.0 => self.mash(g),
            Who::Masher if !self.held.is_empty() || self.t < 121.0 => {
                // Enough. Is the game still one that can be played?
                self.hold(g, Vec::new());
                for a in 0..6 {
                    g.buttons.axis(a, 0.0);
                }
                g.buttons.let_go();
                g.settings = Settings::default();
                g.leave_run();
                g.show_title();
                let taken = |p: &Place| matches!(p, Place::Taken(_));
                let slot = g.places.iter().position(taken);
                let slot = slot.unwrap_or_else(|| {
                    // (Sent away by the hand that pressed everything. The file is still there, by another name.)
                    let c = crate::logic::saves::Character::new("Ada", 0);
                    g.saves.store(0, &c).ok();
                    0
                });
                g.start(slot);
                if g.run.is_none() || g.screen != Screen::None {
                    return Err("no game can be begun after mashing the keys".into());
                }
                self.t = 121.0;
                // From here on by keyboard and mouse.
                self.who = Who::Desk;
                self.mashed = true;
            }
            Who::Pad | Who::Desk => {
                if let (Some(i), Screen::None) = (input, &g.screen) {
                    self.play_by_hand(g, &i);
                } else {
                    self.hold(g, Vec::new());
                }
            }
            Who::Idler => self.idle(g, dt)?,
            Who::Quitter => self.leave_and_return(g, dt)?,
            Who::Packrat => {
                if let Some(r) = g.run.as_mut().filter(|_| self.moments.is_empty()) {
                    // More than anybody has ever carried, and a rule that sells the plain things.
                    self.moments.push("filled");
                    let loot = &g.content.loot;
                    let mut rng = Rng::new(3);
                    while r.hero.save.pack.len() < 5000 {
                        r.hero
                            .save
                            .pack
                            .extend(knell_sim::loot::roll(loot, 1, (0, 1.0), &mut rng));
                    }
                    r.hero.save.rules = vec![knell_sim::SellRule {
                        on: true,
                        rarities: vec![0, 1],
                        ..Default::default()
                    }];
                    // (Put there by hand: that is the new beginning.)
                    let s = &r.hero.save;
                    let here =
                        s.pack.len() + s.worn.len() + s.stash.len() + g.stage.loot.things.len();
                    let known = r.began + g.stage.found as usize;
                    let gone = r.sold + g.stage.left as usize;
                    self.missing = known as i64 - gone as i64 - here as i64;
                } else {
                    // (Not by the news: they are on the screen and gone from the list before the next frame begins.)
                    self.sold = g.sales.any();
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn idle(&mut self, g: &mut Game, dt: f32) -> Result<(), String> {
        let Some(r) = &g.run else { return Ok(()) };
        self.think_in -= dt;
        let fight = r.calm < 0.2 && !r.hero.downed;
        let alone = r.session.state() == crate::net::State::Alone;
        let now = (r.hero.hp, r.hero.pos);
        if g.screen == Screen::None {
            if fight && self.think_in <= 0.0 {
                self.was = Some(now);
                self.think_in = 2.5;
                let s = [
                    Screen::Pause,
                    Screen::Bag { at: 0 },
                    Screen::Settings {
                        tab: 1,
                        bind: None,
                        from_title: false,
                    },
                ];
                g.act(super::Do::Go(s[self.rng.below(3)].clone()));
            }
        } else if self.think_in <= 0.0 {
            if alone && self.was.is_some_and(|w| w != now) {
                return Err(format!(
                    "the world went on behind the screen: {:?}, {now:?}",
                    self.was
                ));
            }
            self.pauses += 1;
            g.act(super::Do::Play);
            self.think_in = self.rng.range(2.0, 6.0);
        }
        Ok(())
    }

    /// Down, in the thick of it, with things on the ground, and before the boss.
    fn leave_and_return(&mut self, g: &mut Game, dt: f32) -> Result<(), String> {
        if let Some((had, wait, slot)) = &mut self.away {
            *wait -= dt;
            if *wait > 0.0 {
                return Ok(());
            }
            let (had, slot) = (had.clone(), *slot);
            self.away = None;
            g.start(slot as usize);
            let has = owned(g).ok_or("the character does not come back")?;
            if has != had {
                return Err(format!(
                    "something was lost by leaving: {had:?} became {has:?}"
                ));
            }
            return Ok(());
        }
        let Some(r) = &g.run else { return Ok(()) };
        let (h, m) = (&r.hero, &r.session.mirror);
        let boss = m.area.boss.and_then(|b| m.foes.get(&b.enemy));
        let now = [
            ("fight", r.calm < 0.2 && matches!(h.act, HeroAct::Swing2)),
            (
                "things about",
                !g.stage.loot.things.is_empty() && r.calm > 0.5,
            ),
            ("down", h.downed),
            ("boss", boss.is_some_and(|b| b.snap.hp < 150)),
        ];
        let new = now.iter().find(|n| n.1 && !self.moments.contains(&n.0));
        if let Some((name, _)) = new {
            self.moments.push(name);
            godot::global::godot_print!("SMOKE: leaves for the title: {name}");
            let slot = r.slot as u32;
            let had = owned(g).ok_or("nobody there")?;
            g.act(super::Do::Go(Screen::Pause));
            g.act(super::Do::ToTitle);
            if g.run.is_some() || g.screen != Screen::Title {
                return Err("the title does not come".into());
            }
            self.away = Some((had, 0.6, slot));
            self.missing = 0;
        }
        Ok(())
    }

    /// Whether everything that belongs to the plan has been done.
    pub fn done(&self) -> bool {
        match self.who {
            Who::Quitter => self.moments.len() >= 3,
            Who::Idler => self.pauses >= 5,
            Who::Packrat => self.sold,
            _ => true,
        }
    }

    pub fn moments(&self) -> &[&'static str] {
        &self.moments
    }

    /// After each frame, for everybody.
    pub fn check(&mut self, g: &Game, dt: f32) -> Result<(), String> {
        let Some(r) = &g.run else {
            // (At the title for a moment, or for ever?)
            self.calm_again += dt;
            let most = if self.who == Who::Masher { 200.0 } else { 6.0 };
            return if self.calm_again > most {
                Err("nobody is playing any more".into())
            } else {
                Ok(())
            };
        };
        self.calm_again = 0.0;
        let s = &r.hero.save;
        let h = &r.hero;
        let sound =
            h.hp.is_finite() && h.pos.x.is_finite() && h.pos.z.is_finite() && h.bowl.is_finite();
        if !sound || h.hp > h.stats.hp + 0.5 {
            return Err(format!(
                "the hero is out of order: {} of {}, {:?}",
                h.hp, h.stats.hp, h.pos
            ));
        }
        // Everything that has dropped is carried, on the ground, sold, or was left behind with its area.
        let here = s.pack.len() + s.worn.len() + s.stash.len() + g.stage.loot.things.len();
        let known = r.began + g.stage.found as usize;
        let gone = r.sold + g.stage.left as usize;
        let missing = known as i64 - gone as i64 - here as i64;
        if missing != self.missing {
            return Err(format!(
                "{} things are missing: {known} came, {gone} went, {here} are here",
                missing - self.missing
            ));
        }
        // Nobody lies there for ever.
        let alone = r.session.mirror.friends.is_empty() && g.screen == Screen::None;
        self.down = if h.downed && alone {
            self.down + dt
        } else {
            0.0
        };
        if self.down > 10.0 {
            return Err("down for ten seconds, and nothing happens".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_mashes_the_keys_has_not_seen_an_area_through_by_leaving_it() {
        let mut p = Player::new(Who::Masher, 5);
        assert!(!p.sees_through(0.0) && !p.sees_through(30.0));
        (p.who, p.mashed) = (Who::Desk, true);
        assert!(!p.sees_through(0.0) && p.sees_through(30.0));
        // For everybody else it is a fault if nothing has hurt: they are asked.
        assert!(Player::new(Who::Desk, 5).sees_through(0.0));
    }

    #[test]
    fn the_quitter_falls_after_the_first_two_moments_and_only_once() {
        let mut p = Player::new(Who::Quitter, 5);
        assert!(!p.gives_in());
        p.moments = vec!["things about"];
        assert!(!p.gives_in());
        p.moments.push("fight");
        assert!(p.gives_in() && !p.done());
        p.moments.push("down");
        assert!(!p.gives_in() && p.done());
        assert!(!Player::new(Who::Good, 5).gives_in());
    }
}
