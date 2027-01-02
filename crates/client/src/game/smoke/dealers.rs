//! Two who trade by the buttons, as people would: `--trade=1` with the roles host and join. With `--die=trade_<moment>` one of
//! them is killed in the middle of it, and the other goes on; with `--trade=meet` they meet once more, and all has to be settled.
//! `--trade=full`: the bag of the one who asks is full. `--trade=far`: the other one is in the next area. `--name=` and `--friend=`:
//! who one is and with whom, for several pairs at once. `--pad=1`: all of it with a pad, by its cross, without pointing at anything.

use godot::prelude::*;
use knell_protocol::{ClientMsg, Laid, TradeStage, TradeView};

use super::super::Game;
use super::super::menus::Screen;
use super::{ENTER, Smoke};
use crate::logic::buttons::{Button, key};
use crate::logic::tabs::{At, Tab};

#[derive(Default)]
pub struct Dealer {
    meet: bool,
    pad: bool,
    full: bool,
    /// In the middle of a fight: both walk into one first. So long somebody has been after us at the table.
    fight: bool,
    fought: f32,
    far: bool,
    /// Asks first, and is called Ada or Cyd.
    asks: bool,
    name: String,
    friend: String,
    /// One of the two will be killed.
    cut: bool,
    last: Option<TradeView>,
    /// How often something was changed on the table.
    changes: u32,
    n: usize,
    wait: f32,
    /// Since the last step, and since the friend was seen.
    since: f32,
    lone: f32,
    gone: bool,
    met: bool,
    /// Things and gold before the trade.
    had: (usize, u32),
}

impl Dealer {
    /// Their bot still has the legs.
    pub fn walks(&self) -> bool {
        self.fight && self.met && self.fought < 1.0
    }

    pub fn with(self, pad: bool) -> Self {
        Self { pad, ..self }
    }
    pub fn new(how: &str, host: bool, name: Option<&String>, friend: Option<&String>) -> Self {
        let (me, other) = if host {
            ("Ada", "Bryn")
        } else {
            ("Bryn", "Ada")
        };
        let name = name.map_or(me, String::as_str).to_owned();
        Self {
            full: how == "full",
            fight: how == "fight",
            far: how == "far",
            asks: matches!(name.as_str(), "Ada" | "Cyd"),
            name,
            friend: friend.map_or(other, String::as_str).to_owned(),
            meet: how == "meet",
            cut: how == "cut",
            ..Self::default()
        }
    }
}

fn owns(g: &Game) -> (usize, u32) {
    let Some(r) = &g.run else { return (0, 0) };
    let s = &r.hero.save;
    let aside: usize = s.deals.iter().map(|d| d.gives.items.len()).sum();
    let gold: u32 = s.deals.iter().map(|d| d.gives.gold).sum();
    let things = s.pack.len() + s.worn.len() + s.stash.len() + aside;
    (things, s.gold + gold)
}

impl Smoke {
    /// Goes to the button or the thing with this name. `true`: there.
    fn goes_to(&mut self, g: &mut Game, name: &str) -> bool {
        let Some(i) = g.ui.names.iter().position(|n| n == name) else {
            return false;
        };
        if !self.pad {
            g.ui.focus = i;
            return true;
        }
        // (By the cross, as people do: whatever can't be reached that way is not usable with a pad.)
        match g.ui.way_to(i) {
            Some((0, 0)) => return true,
            Some(way) => {
                let cross = [((-1, 0), 13), ((1, 0), 14), ((0, -1), 11), ((0, 1), 12)];
                let b = cross.iter().find(|c| c.0 == way).map_or(12, |c| c.1);
                self.press(g, Button::Pad(b));
            }
            None => {
                let s = format!("the cross does not lead to {name:?} among {:?}", g.ui.names);
                self.end(g, Err(s));
            }
        }
        false
    }

    /// And presses it. `false`: it is not there, or not reached yet.
    fn name(&mut self, g: &mut Game, name: &str) -> bool {
        let there = self.goes_to(g, name);
        if there {
            self.press(g, ENTER);
        }
        there
    }

    /// Goes to the gold, presses A, and writes this number with the keyboard on the screen. `true`: written, and it is shut again.
    fn writes_gold(&mut self, g: &mut Game, all: &str) -> Result<bool, String> {
        let gold = g.run.as_ref().map_or(0, |r| r.hero.laid().gold);
        let now = if gold == 0 {
            String::new()
        } else {
            gold.to_string()
        };
        let Some(o) = &g.ui.writing_on.open else {
            if now != all {
                self.name(g, "gold");
            }
            return Ok(now == all);
        };
        let Some(next) = all.strip_prefix(now.as_str()) else {
            return Err(format!("{gold} gold instead of {all}"));
        };
        let Some(next) = next.chars().next() else {
            if !self.taken.contains("trade_gold") && !self.out.is_empty() {
                self.shot("trade_gold");
                return Ok(false);
            }
            self.press(g, Button::Pad(6));
            return Ok(false);
        };
        let way = o.keys.way_to(crate::logic::keyboard::Key::Sign(next));
        let cross = [((-1, 0), 13), ((1, 0), 14), ((0, -1), 11), ((0, 1), 12)];
        let way = way.ok_or("a number is missing")?;
        let b = cross.iter().find(|c| c.0 == way).map_or(0, |c| c.1);
        self.press(g, Button::Pad(b));
        Ok(false)
    }

    /// Opens the window and turns to this tab, by the buttons. `true` when it is open there.
    fn turns_to(&mut self, g: &mut Game, tab: Tab) -> bool {
        let right = [Button::Key('E' as i32), Button::Pad(10)][usize::from(self.pad)];
        match super::super::window::at(&g.screen) {
            At::World => self.press(g, Button::Key(key::TAB)),
            At::Window {
                tab: t,
                part: false,
            } if t == tab => return true,
            // (On every second step, so that the button is up in between.)
            At::Window { .. } => self.press(g, right),
            // (A table that is just closing: once it is gone.)
            At::Start | At::Elsewhere => {}
        }
        false
    }

    /// Something to give away: three things in the bag, and gold.
    pub(super) fn furnish(&mut self, g: &mut Game) -> Result<(), String> {
        let crate::logic::saves::Place::Taken(mut c) = g.saves.load(0) else {
            return Err("nobody to furnish".into());
        };
        let Some(d) = &self.dealer else {
            return Err("nobody who trades".into());
        };
        c.save.sheet.name = knell_protocol::Text::new(&d.name);
        c.save.gold = if d.asks { 500 } else { 300 };
        // (Everybody has things of their own: so one sees whose is whose.)
        let seed = d.name.bytes().map(u64::from).sum();
        let mut rng = knell_sim::geom::Rng::new(seed);
        let many = if d.full && d.asks { 60 } else { 3 };
        while c.save.pack.len() < many {
            let i = c.save.pack.len();
            let item = knell_sim::loot::roll(&g.content.loot, 6, (i % 4, 1.0), &mut rng);
            c.save.pack.extend(item);
        }
        g.saves.store(0, &c)?;
        g.places = g.saves.all();
        Ok(())
    }

    pub(super) fn deal(&mut self, g: &mut Game, dt: f32) {
        let Some(mut d) = self.dealer.take() else {
            return;
        };
        self.pad = d.pad;
        d.wait -= dt;
        let hot = g
            .run
            .as_ref()
            .is_some_and(|r| r.calm < 0.2 && !r.hero.downed);
        if d.fight && d.met && hot && (d.walks() || matches!(g.screen, Screen::Trade { .. })) {
            d.fought += dt;
        }
        // (At the table nobody defends themselves: after some ten seconds one of the two would lie there, and then a trade is off, as
        // it should be. This is about the table, so what the blows take is given back.)
        if d.fight
            && d.met
            && let Some(r) = g.run.as_mut().filter(|r| !r.hero.downed)
        {
            r.hero.hp = r.hero.stats.hp;
        }
        if d.walks() {
            d.since = 0.0;
        }
        d.since += dt;
        let there = g.run.as_ref().is_some_and(|r| {
            let mut all = r.session.mirror.friends.values();
            // (Away in the other area they are still there.)
            all.any(|f| (f.state.is_some() || d.far && d.met) && *f.info.sheet.name == *d.friend)
        });
        // Whoever changes something takes back both words, at once and on both screens.
        let now = g.run.as_ref().and_then(|r| r.session.mirror.trade.clone());
        if let (Some(a), Some(b)) = (&d.last, &now)
            && a.stage == TradeStage::Open
            && b.stage == TradeStage::Open
            && (a.mine.laid != b.mine.laid || a.theirs.laid != b.theirs.laid)
        {
            d.changes += 1;
            if b.mine.ok || b.theirs.ok {
                let s = "the offer has changed, and a word still stands";
                return self.end(g, Err(s.into()));
            }
        }
        let stage = |t: &Option<TradeView>| t.as_ref().map(|t| (t.stage, t.with));
        if stage(&d.last) != stage(&now)
            && let Some(r) = &g.run
        {
            let hp = r.hero.hp / r.hero.stats.hp * 100.0;
            godot_print!(
                "SMOKE: trade {:?} at {:.2} s, step {}, dt {dt:.3}, health {hp:.0}%, calm {:.1}",
                stage(&now),
                self.t,
                d.n,
                r.calm
            );
        }
        d.last = now;
        d.lone = if there { 0.0 } else { d.lone + dt };
        if !d.met {
            d.met = there;
            if there {
                godot_print!("SMOKE: a friend is here");
            }
            (d.since, d.wait) = (0.0, 1.5);
        } else if d.wait <= 0.0 && !d.walks() {
            match self.deals(g, &mut d) {
                Ok(true) => {
                    godot_print!("SMOKE: trade step {} at {:.1} s", d.n, self.t);
                    d.n += 1;
                    let pause = if self.video.is_some() { 0.6 } else { 0.25 };
                    (d.since, d.wait) = (0.0, pause);
                }
                Ok(false) if d.lone > 5.0 => {
                    let (things, gold) = owns(g);
                    let aside = g.run.as_ref().map_or(0, |r| r.hero.save.deals.len());
                    let s = format!(
                        "alone at trade step {}: {things} things and {gold} gold, {aside} put aside",
                        d.n
                    );
                    self.end(g, if d.cut { Ok(s) } else { Err(s) });
                }
                Ok(false) if d.since > 45.0 => {
                    let t = g.run.as_ref().and_then(|r| r.session.mirror.trade.clone());
                    let s = format!(
                        "the trade does not go on at step {}: {t:?}, table {:?}, {:?}",
                        d.n,
                        matches!(g.screen, Screen::Trade { .. }),
                        g.ui.names
                    );
                    self.end(g, Err(s));
                }
                Ok(false) => {}
                Err(s) => self.end(g, Err(format!("trade step {}: {s}", d.n))),
            }
        }
        self.dealer = Some(d);
    }

    /// `true`: this step is done.
    fn deals(&mut self, g: &mut Game, d: &mut Dealer) -> Result<bool, String> {
        let Some(r) = &g.run else {
            return Err("no game".into());
        };
        let open = r.hero.save.deals.len();
        let trade: Option<TradeView> = r.session.mirror.trade.clone();
        let stage = trade.as_ref().map(|t| t.stage);
        let table = matches!(g.screen, Screen::Trade { .. }) && stage == Some(TradeStage::Open);
        let now = owns(g);
        if d.meet {
            // (What was cut off is asked for by the games themselves.)
            if open == 0 && d.since > 8.0 {
                let s = format!("all is settled: {} things and {} gold", now.0, now.1);
                self.end(g, Ok(s));
            }
            return Ok(false);
        }
        let key = |c: char| Button::Key(c as i32);
        let host = d.asks;
        let friends = &r.session.mirror.friends;
        let crowd = friends.len() > 1;
        let near = friends
            .values()
            .any(|f| f.state.is_some() && *f.info.sheet.name == *d.friend);
        // Bryn goes on to the next area first.
        let area = g.content.area(r.session.mirror.area.area);
        let way = area.filter(|a| a.def.key == "gatehouse").and_then(|a| {
            let e = a.def.exits.iter().position(|e| e.to == "almonry")?;
            Some((e as u8, a.def.exits[e].at))
        });
        if !host && d.far && !d.gone {
            let Some((exit, at)) = way else {
                d.gone = true;
                return Ok(false);
            };
            if let Some(r) = &mut g.run {
                r.hero.pos = knell_sim::v2(at[0], at[1]);
            }
            if d.since > 1.0 {
                g.going.get_or_insert((0.0, ClientMsg::Exit { exit }));
            }
            return Ok(false);
        }
        let t = trade.as_ref();
        let ready = g.barter.ready_in <= 0.0;
        let is = |n: usize, g: u32| -> Result<bool, String> {
            if now == (n, g) || d.fight && now.0 == n && now.1 >= g {
                return Ok(true);
            }
            // (With somebody killed in the middle it may just as well not have happened: who counts is scripts/trade.py.)
            if d.cut {
                return Ok(false);
            }
            Err(format!("{now:?} things and gold instead of {:?}", (n, g)))
        };
        let more = 1;
        let with = format!("Trade with {}", d.friend);
        let gift = t.is_some_and(|t| t.theirs.laid != Laid::default());
        Ok(match (host, d.n) {
            // Ada walks up to Bryn and presses the button for using things; Bryn takes the hand.
            // (In a crowd by the list.)
            (true, 0) if d.far || d.fight || d.name != "Ada" || crowd => {
                if d.far && near {
                    return Ok(false);
                }
                d.had = now;
                return Ok(self.turns_to(g, Tab::Friends) && self.name(g, &with));
            }
            (true, 0) => {
                d.had = now;
                let beside = g.beside.is_some();
                if beside {
                    self.shot("trade_beside");
                    self.press(g, key('E'));
                }
                beside
            }
            (false, 0) if stage == Some(TradeStage::Asked) && d.since > 1.0 => {
                d.had = now;
                self.shot("trade_asked");
                true
            }
            (false, 1) => {
                self.press(g, key('T'));
                true
            }
            (true, 1) | (false, 2) => table,
            // One thing and 110 gold against two things and 50 gold.
            (true, 2) | (false, 3 | 4) => self.name(g, "bag 0"),
            // (With a pad on the numbers that open there.)
            (true, 3) if self.pad => self.writes_gold(g, "110")?,
            (true, 4) if self.pad => true,
            (true, 3) => self.name(g, "+100"),
            (true, 4) => self.name(g, "+10"),
            // Ada agrees too early; Bryn lays out more, and that takes back her word.
            (true, 5) => {
                t.is_some_and(|t| t.theirs.laid.items.len() == 2) && ready && self.name(g, "Agree")
            }
            // (Bryn may have been quicker than the eye.)
            (true, 6) => t.is_some_and(|t| t.mine.ok || t.theirs.laid.gold == 100),
            (false, 5) => t.is_some_and(|t| t.theirs.ok) && self.name(g, "+100"),
            (false, 6) => t.is_some_and(|t| t.mine.laid.gold == 100),
            (true, 7) => {
                let t = t.ok_or("the trade is gone")?;
                let more = t.theirs.laid.gold == 100;
                if more && t.mine.ok {
                    return Err("the offer has changed, and the word still stands".into());
                }
                if more && g.barter.changed.is_none() {
                    return Err("nobody is told of the change".into());
                }
                if more {
                    self.shot("trade_changed");
                }
                more
            }
            (true, 8) => ready && self.name(g, "Agree"),
            (true, 9) => t.is_none_or(|t| t.mine.ok),
            (false, 7) => t.is_some_and(|t| t.theirs.ok) && ready,
            (false, 8) => {
                self.shot("trade_table");
                true
            }
            (false, 9) => self.name(g, "Agree"),
            (true, 10) if t.is_none() && open == 0 => is(d.had.0 + more, d.had.1 - 10)?,
            (false, 10) if t.is_none() && open == 0 => is(d.had.0 - more, d.had.1 + 10)?,
            // A gift straight from the bag: Bryn only has to accept.
            (true, 11) => {
                let there = self.turns_to(g, Tab::Bag);
                d.wait = 0.3;
                there
            }
            (true, 12) if matches!(g.screen, Screen::Friends { .. }) => self.name(g, &d.friend),
            (true, 12) => {
                let there = self.goes_to(g, "bag 0");
                if there {
                    self.shot("trade_give");
                    self.press(g, key('G'));
                }
                // (Several friends: the list again.)
                there && !crowd
            }
            (true, 13) if stage.is_none() && open == 0 && now.0 != d.had.0 + more => {
                is(d.had.0 + more - 1, d.had.1 - 10)?
            }
            (false, 11) if gift && d.since > 1.0 => {
                self.shot("trade_gift");
                true
            }
            (false, 12) => {
                self.press(g, key('T'));
                true
            }
            (false, 13) if stage.is_none() && open == 0 && now.0 != d.had.0 - more => {
                is(d.had.0 + 1 - more, d.had.1 + 10)?
            }
            // Bryn asks by the list, and Ada does not want to.
            (false, 14) => self.turns_to(g, Tab::Friends),
            (false, 15) => {
                self.shot("tab_friends");
                self.name(g, &with)
            }
            (false, 16) => true,
            (false, 17) if stage.is_none() && d.since > 0.8 => {
                let said = |n: &(String, u32, f32)| n.0.contains("does not want to trade");
                if !g.hud.news.iter().any(said) {
                    let all: Vec<_> = g.hud.news.iter().map(|n| n.0.as_str()).collect();
                    let down = g.run.as_ref().is_some_and(|r| r.hero.downed);
                    let s = "nobody says that they do not want to";
                    return Err(format!("{s}, but {all:?}; down: {down}"));
                }
                is(d.had.0 + 1 - more, d.had.1 + 10)?
            }
            (true, 14) if stage == Some(TradeStage::Asked) => {
                self.press(g, key('N'));
                true
            }
            (true, 15) => d.since > 4.0,
            (true, 16) | (false, 18) => {
                if d.fight && d.fought < 3.0 {
                    return Err("nobody was after us at the table".into());
                }
                let s = format!(
                    "traded, given and refused: {} things and {} gold; {} changes, and no word outlived one",
                    now.0, now.1, d.changes
                );
                self.end(g, Ok(s));
                false
            }
            _ => false,
        })
    }
}
