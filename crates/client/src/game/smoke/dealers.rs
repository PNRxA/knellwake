//! Two who trade by the buttons, as people would: `--trade=1` with the roles host and join. With `--die=trade_<moment>` one of
//! them is killed in the middle of it, and the other goes on; with `--trade=meet` they meet once more, and all has to be settled.

use godot::prelude::*;
use knell_protocol::{Laid, TradeStage, TradeView};

use super::super::Game;
use super::super::menus::Screen;
use super::{ENTER, ESC, Role, Smoke};
use crate::logic::buttons::{Button, key};

#[derive(Default)]
pub struct Dealer {
    meet: bool,
    /// One of the two will be killed.
    cut: bool,
    n: usize,
    wait: f32,
    /// Since the last step, and since the friend was seen.
    since: f32,
    lone: f32,
    met: bool,
    /// Things and gold before the trade.
    had: (usize, u32),
}

impl Dealer {
    pub fn new(how: &str) -> Self {
        Self {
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
    /// Presses the button or the thing with this name. `false`: it is not there.
    fn name(&mut self, g: &mut Game, name: &str) -> bool {
        let Some(i) = g.ui.names.iter().position(|n| n == name) else {
            return false;
        };
        g.ui.focus = i;
        self.press(g, ENTER);
        true
    }

    /// Something to give away: three things in the bag, and gold.
    pub(super) fn furnish(&mut self, g: &mut Game) -> Result<(), String> {
        let crate::logic::saves::Place::Taken(mut c) = g.saves.load(0) else {
            return Err("nobody to furnish".into());
        };
        let host = self.role == Role::Host;
        c.save.sheet.name = knell_protocol::Text::new(if host { "Ada" } else { "Bryn" });
        c.save.gold = if host { 500 } else { 300 };
        let mut rng = knell_sim::geom::Rng::new(if host { 5 } else { 9 });
        for i in 0..3 {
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
        d.wait -= dt;
        d.since += dt;
        let there = g.run.as_ref().is_some_and(|r| {
            let mut all = r.session.mirror.friends.values();
            all.any(|f| f.state.is_some())
        });
        d.lone = if there { 0.0 } else { d.lone + dt };
        if !d.met {
            d.met = there;
            if there {
                godot_print!("SMOKE: a friend is here");
            }
            (d.since, d.wait) = (0.0, 1.5);
        } else if d.wait <= 0.0 {
            match self.deals(g, &mut d) {
                Ok(true) => {
                    godot_print!("SMOKE: trade step {} at {:.1} s", d.n, self.t);
                    d.n += 1;
                    (d.since, d.wait) = (0.0, 0.25);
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
        let host = self.role == Role::Host;
        let t = trade.as_ref();
        let ready = g.barter.ready_in <= 0.0;
        let is = |n: usize, g: u32| -> Result<bool, String> {
            if now == (n, g) {
                return Ok(true);
            }
            // (With somebody killed in the middle it may just as well not have happened: who counts is scripts/trade.py.)
            if d.cut {
                return Ok(false);
            }
            Err(format!("{now:?} things and gold instead of {:?}", (n, g)))
        };
        let gift = t.is_some_and(|t| t.theirs.laid != Laid::default());
        Ok(match (host, d.n) {
            // Ada walks up to Bryn and presses the button for using things; Bryn takes the hand.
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
            (true, 3) => self.name(g, "+100"),
            (true, 4) => self.name(g, "+10"),
            // Ada agrees too early; Bryn lays out more, and that takes back her word.
            (true, 5) => {
                t.is_some_and(|t| t.theirs.laid.items.len() == 2) && ready && self.name(g, "Agree")
            }
            (true, 6) => t.is_some_and(|t| t.mine.ok),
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
            (true, 10) if t.is_none() && open == 0 => is(d.had.0 + 1, d.had.1 - 10)?,
            (false, 10) if t.is_none() && open == 0 => is(d.had.0 - 1, d.had.1 + 10)?,
            // A gift straight from the bag: Bryn only has to accept.
            (true, 11) => {
                self.press(g, Button::Key(key::TAB));
                d.wait = 0.5;
                matches!(g.screen, Screen::None)
            }
            (true, 12) => {
                let i = g.ui.names.iter().position(|n| n == "bag 0");
                g.ui.focus = i.ok_or("no thing in the bag")?;
                self.press(g, key('G'));
                self.shot("trade_give");
                true
            }
            (true, 13) if stage.is_none() && open == 0 && now.0 != d.had.0 + 1 => {
                is(d.had.0, d.had.1 - 10)?
            }
            (false, 11) if gift && d.since > 1.0 => {
                self.shot("trade_gift");
                true
            }
            (false, 12) => {
                self.press(g, key('T'));
                true
            }
            (false, 13) if stage.is_none() && open == 0 && now.0 != d.had.0 - 1 => {
                is(d.had.0, d.had.1 + 10)?
            }
            // Bryn asks by the list, and Ada does not want to.
            (false, 14) => {
                self.press(g, ESC);
                g.screen == Screen::None
            }
            (false, 15) => self.name(g, "Trade"),
            (false, 16) => self.name(g, "Ada"),
            (false, 17) if stage.is_none() && d.since > 0.8 => {
                let said = |n: &(String, u32, f32)| n.0.contains("does not want to trade");
                if !g.hud.news.iter().any(said) {
                    return Err("nobody says that Ada does not want to".into());
                }
                is(d.had.0, d.had.1 + 10)?
            }
            (true, 14) if stage == Some(TradeStage::Asked) => {
                self.press(g, key('N'));
                true
            }
            (true, 15) => d.since > 4.0,
            (true, 16) | (false, 18) => {
                let s = format!(
                    "traded, given and refused: {} things and {} gold",
                    now.0, now.1
                );
                self.end(g, Ok(s));
                false
            }
            _ => false,
        })
    }
}
