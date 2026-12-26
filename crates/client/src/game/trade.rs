//! Giving things to each other: the request beside the fight, the table with both sides, and the way from the bag. What a
//! trade is and when it counts: docs/NETWORK.md, "Trading".

use knell_protocol::{ClientMsg, Item, Laid, PlayerId, TradeStage, TradeView};
use knell_sim::loot::describe;

use super::Game;
use super::menus::{Do, Facts, Screen, head, rarity_color, sheet, slot_icon};
use super::ui::Pen;
use crate::logic::bag;
use crate::logic::buttons::{Action, name};
use crate::logic::settings::Settings;
use crate::logic::trade;
use crate::view::hud::{BONE, BRASS, DIM, EDGE, Face, GOLD, GREEN, HOT, PALE};

/// So long it stands there that the offer has changed.
const TOLD: f32 = 6.0;

/// What the game remembers of the trade that is going on.
#[derive(Default)]
pub struct Barter {
    last: Option<TradeView>,
    /// Seconds since the offer has changed, and whether it was their side.
    pub changed: Option<(f32, bool)>,
    /// Seconds until one may agree: the world says it once, with each change.
    pub ready_in: f32,
}

/// One can stand beside a friend and press the button for using things.
const BESIDE: f32 = 1.8;

fn called(f: &Facts, id: PlayerId) -> String {
    let n = f.names.iter().find(|n| n.0 == id);
    n.map_or("Your friend".into(), |n| n.1.clone())
}

pub fn thing(c: &knell_sim::Content, i: &Item) -> String {
    describe(&c.loot, i).map_or("a thing".into(), |d| d.name)
}

fn listed(f: &Facts, laid: &Laid) -> String {
    trade::sum(laid, |i| thing(f.content, i))
}

/// Somebody asks: a small plate at the side. The fight goes on, and one key is enough.
pub fn request(p: &mut Pen, f: &Facts, set: &Settings) {
    let Some(t) = f.mirror.and_then(|m| m.trade.as_ref()) else {
        return;
    };
    let who = called(f, t.with);
    let key = |a| set.keys.of(a, p.ui.pad).map_or(String::new(), name);
    let (yes, no) = (key(Action::Yes), key(Action::No));
    let gift = t.theirs.laid != Laid::default();
    let (line, below) = match t.stage {
        TradeStage::Asked if gift => (format!("{who} gives you"), listed(f, &t.theirs.laid)),
        TradeStage::Asked => (format!("{who} wants to trade"), String::new()),
        TradeStage::Asking => (format!("Waiting for {who}"), String::new()),
        TradeStage::Open | TradeStage::Settling => return,
    };
    let keys = match t.stage {
        // (A gift that does not fit can only be refused.)
        TradeStage::Asked if t.mine.full => format!("Your bag is full   {no}  Refuse"),
        TradeStage::Asked => format!("{yes}  Accept   {no}  Refuse"),
        _ => format!("{no}  Never mind"),
    };
    let wide = [&line, &below, &keys].map(|s| p.width(Face::Small, s));
    let w = wide.into_iter().fold(110.0, f32::max) + 16.0;
    let h = if below.is_empty() { 34.0 } else { 46.0 };
    let (x, y) = (p.w - w - 8.0, (p.h * 0.44).round());
    p.plate(x, y, w, h, BRASS);
    p.text(Face::Small, x + 8.0, y + 13.0, &line, BONE);
    if !below.is_empty() {
        p.text(Face::Small, x + 8.0, y + 25.0, &below, GOLD);
    }
    let c = if t.mine.full { HOT } else { PALE };
    p.text(Face::Small, x + 8.0, y + h - 8.0, &keys, c);
}

/// Things in rows of eight. The one looked at, and the one that was chosen.
fn things(
    p: &mut Pen,
    f: &Facts,
    (x, y): (f32, f32),
    all: &[Item],
    what: &str,
) -> (Option<usize>, Option<usize>) {
    const CELL: f32 = 26.0;
    let (mut on, mut hit) = (None, None);
    for i in 0..SHOWN {
        let (cx, cy) = (x + CELL * (i % 7) as f32, y + CELL * (i / 7) as f32);
        let Some(item) = all.get(i) else {
            p.plate(cx, cy, 25.0, 25.0, 0x1a2038);
            continue;
        };
        let h = p.spot(cx, cy, 25.0, 25.0);
        p.ui.names[h.index] = format!("{what} {i}");
        let c = rarity_color(item.rarity);
        if h.on {
            p.fill(cx - 1.0, cy - 1.0, 27.0, 27.0, BONE, 1.0);
            on = Some(i);
        }
        if h.hit {
            hit = Some(i);
        }
        p.plate(cx, cy, 25.0, 25.0, if h.on { BONE } else { c });
        let slot = describe(&f.content.loot, item).map(|d| d.slot);
        p.icon(slot.map_or("bones", slot_icon), cx + 2.0, cy + 2.0);
        p.fill(cx + 2.0, cy + 21.0, 21.0, 2.0, c, 1.0);
    }
    (on, hit)
}

/// The word of one of the two: large enough to be seen without looking for it.
fn word(p: &mut Pen, x: f32, y: f32, w: f32, s: &str, ok: bool) {
    p.plate(x, y, w, 17.0, if ok { GREEN } else { EDGE });
    if ok {
        p.fill(x + 2.0, y + 2.0, w - 4.0, 13.0, GREEN, 0.3);
    }
    p.centred(
        Face::Small,
        x + w / 2.0,
        y + 11.0,
        s,
        if ok { BONE } else { DIM },
    );
}

/// How many things a side shows before one has to turn the page: there may be 24.
const SHOWN: usize = 14;

fn page(all: &[Item], page: &mut usize) -> Vec<Item> {
    let pages = all.len().div_ceil(SHOWN).max(1);
    *page = (*page).min(pages - 1);
    all.iter()
        .skip(*page * SHOWN)
        .take(SHOWN)
        .cloned()
        .collect()
}

fn turn_page(p: &mut Pen, x: f32, y: f32, all: usize, now: &mut usize) {
    let pages = all.div_ceil(SHOWN);
    if pages > 1 && p.button(x, y, 46.0, &format!("{} of {pages}", *now + 1)) {
        *now = (*now + 1) % pages;
    }
}

pub fn table(p: &mut Pen, f: &Facts, pages: &mut [usize; 3], out: &mut Vec<Do>) {
    let (Some(hero), Some(t)) = (f.hero, f.mirror.and_then(|m| m.trade.as_ref())) else {
        return;
    };
    let who = called(f, t.with);
    let wide = 604.0;
    let x = head(p, &format!("Trade with {who}"), wide);
    let open = t.stage == TradeStage::Open;
    let col = 188.0;
    let (left, right, side) = (x, x + col + 8.0, x + 2.0 * (col + 8.0));
    let top = 44.0;
    let mut shown: Option<Item> = None;
    let mut lay: Option<Laid> = None;

    // What we give, and out of what.
    p.text(Face::Small, left, top + 8.0, "You give", GOLD);
    let mine = page(&t.mine.laid.items, &mut pages[0]);
    let (on, hit) = things(p, f, (left, top + 14.0), &mine, "mine");
    shown = on.map(|i| mine[i].clone()).or(shown);
    turn_page(
        p,
        left + 136.0,
        top - 4.0,
        t.mine.laid.items.len(),
        &mut pages[0],
    );
    let placed = trade::placed(&hero.save.pack, hero.laid());
    let place = |i: &Item| {
        let all = hero.save.pack.iter().zip(&placed);
        all.into_iter().position(|(x, on)| *on && x == i)
    };
    if let Some(i) = hit.filter(|_| open).and_then(|i| place(&mine[i])) {
        lay = Some(trade::turned(hero, i));
    }
    let gy = top + 72.0;
    let gold = hero.laid().gold;
    p.plate(left, gy, 182.0, 17.0, EDGE);
    p.text(
        Face::Small,
        left + 6.0,
        gy + 11.0,
        &format!("{gold} gold"),
        GOLD,
    );
    let have = format!("of {}", hero.save.gold);
    let hw = p.width(Face::Small, &have);
    p.text(Face::Small, left + 176.0 - hw, gy + 11.0, &have, DIM);
    // (By steps, or typed.)
    let mut to = trade::typed(gold, f.typed);
    let steps: [(&str, i64); 6] = [
        ("-100", -100),
        ("-10", -10),
        ("+10", 10),
        ("+100", 100),
        ("all", i64::from(u32::MAX)),
        ("none", -i64::from(u32::MAX)),
    ];
    for (i, (s, by)) in steps.into_iter().enumerate() {
        if p.button_if(left + 30.5 * i as f32, gy + 20.0, 29.5, s, open) {
            to = (i64::from(gold) + by).clamp(0, i64::from(u32::MAX)) as u32;
        }
    }
    let to = trade::with_gold(hero, to);
    if open && to.gold != gold {
        lay = Some(to);
    }
    let by = gy + 42.0;
    p.text(Face::Small, left, by + 10.0, "Your bag", GOLD);
    let free = hero.save.pack.iter().zip(&placed).filter(|(_, on)| !**on);
    let free: Vec<Item> = free.map(|(i, _)| i.clone()).collect();
    let bag = page(&free, &mut pages[2]);
    let (on, hit) = things(p, f, (left, by + 16.0), &bag, "bag");
    turn_page(p, left + 136.0, by - 2.0, free.len(), &mut pages[2]);
    shown = on.map(|i| bag[i].clone()).or(shown);
    if let Some(chosen) = hit.filter(|_| open).map(|i| &bag[i]) {
        let mut all = hero.save.pack.iter().zip(&placed);
        // (Equal things are one as good as the other.)
        if let Some(i) = all.position(|(x, on)| !*on && x == chosen) {
            if hero.can_give(chosen) {
                lay = Some(trade::turned(hero, i));
            } else {
                p.ui.sounds.push("ui/error");
            }
        }
    }

    // What they give.
    p.text(Face::Small, right, top + 8.0, &format!("{who} gives"), GOLD);
    let theirs = page(&t.theirs.laid.items, &mut pages[1]);
    let (on, _) = things(p, f, (right, top + 14.0), &theirs, "theirs");
    shown = on.map(|i| theirs[i].clone()).or(shown);
    turn_page(
        p,
        right + 136.0,
        top - 4.0,
        t.theirs.laid.items.len(),
        &mut pages[1],
    );
    let agreed = t.mine.ok || t.theirs.ok;
    let news = f.changed.filter(|c| c.0 < TOLD && !agreed);
    let theirs_new = news.is_some_and(|c| c.1);
    p.plate(right, gy, 182.0, 17.0, if theirs_new { HOT } else { EDGE });
    let s = format!("{} gold", t.theirs.laid.gold);
    p.text(Face::Small, right + 6.0, gy + 11.0, &s, GOLD);

    // Both words, below each other, and what stands in the way.
    let mut y = gy + 24.0;
    let s = if t.theirs.ok {
        format!("{who} agrees")
    } else {
        format!("{who} has not agreed")
    };
    word(p, right, y, 182.0, &s, t.theirs.ok);
    y += 20.0;
    word(
        p,
        right,
        y,
        182.0,
        if t.mine.ok {
            "You agree"
        } else {
            "You have not agreed"
        },
        t.mine.ok,
    );
    y += 22.0;
    let room = hero.save.room(f.content);
    let lacks = trade::lacks(room, hero.laid(), &t.theirs.laid);
    let warn = if t.mine.full {
        Some(format!(
            "Your bag is too full: {} too many. Give something, or drop it first.",
            lacks.max(1)
        ))
    } else if t.theirs.full {
        Some(format!("{who} has no room for all of this."))
    } else {
        news.map(|c| {
            let whose = if c.1 {
                format!("{who} has changed the offer.")
            } else {
                "You have changed the offer.".into()
            };
            format!("{whose} Nobody has agreed to it yet.")
        })
    };
    if let Some(s) = warn {
        p.lines(right, y + 8.0, 182.0, &s, HOT);
    }
    let nothing = t.mine.laid == Laid::default() && t.theirs.laid == Laid::default();
    let can = open && !t.mine.ok && !t.mine.full && !t.theirs.full && f.ready && !nothing;
    let y = by + 72.0;
    let s = match t.stage {
        TradeStage::Settling => "Changing hands ...",
        _ if t.mine.ok => "Waiting ...",
        _ => "Agree",
    };
    if p.button_if(right, y, 88.0, s, can) {
        out.push(Do::Say(ClientMsg::TradeConfirm { turn: t.turn }));
    }
    if p.button_if(
        right + 94.0,
        y,
        88.0,
        "Call it off",
        t.stage != TradeStage::Settling,
    ) || p.ui.back && t.stage != TradeStage::Settling
    {
        out.push(Do::Say(ClientMsg::TradeStop));
    }

    // The thing looked at, compared with what we wear, whoever it belongs to.
    let sw = x + wide - side;
    p.plate(side, top, sw, 206.0, EDGE);
    // (While nothing is looked at: what one would get.)
    match shown.as_ref().or(t.theirs.laid.items.first()) {
        Some(i) => {
            let slot = describe(&f.content.loot, i).map(|d| d.slot);
            let old = slot.and_then(|s| bag::worn(f.content, hero, s));
            sheet(p, f, side + 9.0, top + 6.0, sw - 16.0, i, old.as_ref());
        }
        None => {
            let s = "Choose things from your bag to lay them out. Nothing changes hands until both of you agree.";
            p.lines(side + 9.0, top + 18.0, sw - 18.0, s, DIM);
        }
    }
    if let Some(l) = lay {
        out.push(Do::Lay(l));
    }
    let (a, b) = (p.accept(), p.back());
    let more = if p.ui.pad { "" } else { "0-9" };
    let all = [
        (a, "Lay out, take back"),
        (more, "Gold"),
        (b, "Call it off"),
    ];
    let all: Vec<_> = all.into_iter().filter(|h| !h.0.is_empty()).collect();
    p.hints(&all);
}

/// Whom to trade with, or (with a thing of the bag) whom to give it to.
pub fn friends(p: &mut Pen, f: &Facts, gift: Option<usize>, out: &mut Vec<Do>) {
    let w = 260.0;
    let item = gift.and_then(|i| f.hero?.save.pack.get(i));
    let title = if item.is_some() {
        "Give to ..."
    } else {
        "Trade with ..."
    };
    let x = head(p, title, w);
    let mut y = 54.0;
    if let Some(i) = item {
        p.text(
            Face::Small,
            x,
            y,
            &thing(f.content, i),
            rarity_color(i.rarity),
        );
        y += 10.0;
    }
    if f.names.is_empty() {
        y += p.lines(x, y + 4.0, w, "Nobody else is here.", DIM);
    }
    for (id, name) in &f.names {
        if p.button(x, y, w, name) {
            out.push(match gift {
                Some(i) => Do::Give(*id, i),
                None => Do::Trade(*id),
            });
        }
        y += 21.0;
    }
    if p.button(x, y + 6.0, w, "Back") || p.ui.back {
        out.push(Do::Go(match gift {
            Some(at) => Screen::Bag { at },
            None => Screen::Pause,
        }));
    }
    let all = [(p.accept(), "Choose"), (p.back(), "Back")];
    p.hints(&all);
}

impl Game {
    /// Asks a friend, or gives them this thing of the bag.
    pub(super) fn ask_friend(&mut self, with: PlayerId, gift: Option<usize>) {
        let Some(r) = &mut self.run else { return };
        let laid = gift.map(|i| r.hero.lay(&[i], 0));
        if laid.as_ref().is_some_and(|l| l.items.is_empty()) {
            self.audio.say(&self.view, "ui/error");
            return;
        }
        let m = &r.session.mirror;
        match r.hero.ask(m, with, laid) {
            Some(msg) => r.session.say(msg),
            None => {
                let s = "You are already trading with somebody";
                self.stage.news.push((s.into(), HOT));
            }
        }
        self.go(Screen::None);
    }

    /// Whom one stands beside.
    pub(super) fn beside(&self) -> Option<(PlayerId, String)> {
        let r = self.run.as_ref()?;
        let m = &r.session.mirror;
        if r.hero.downed || r.hero.lifting.is_some() || m.trade.is_some() {
            return None;
        }
        let here = m
            .friends
            .values()
            .filter(|f| f.state.is_some() && !f.info.downed);
        let far = |f: &&knell_sim::Friend| f.pos.dist(r.hero.pos);
        let near = here.min_by(|a, b| far(a).total_cmp(&far(b)))?;
        (far(&near) < BESIDE).then(|| (near.info.id, near.info.sheet.name.to_string()))
    }

    /// Every frame: requests, the table, and what has become of it.
    pub(super) fn trades(&mut self, dt: f32) {
        // (The prompt of the last frame speaks of them, so nothing else is meant.)
        if let Some(with) = self.beside.filter(|_| self.screen == Screen::None)
            && self.buttons.hits(&self.settings.keys, Action::Use)
        {
            self.ask_friend(with, None);
        }
        let Some(r) = &mut self.run else {
            self.barter = Barter::default();
            return;
        };
        let now = r.session.mirror.trade.clone();
        let b = &mut self.barter;
        if let Some(c) = &mut b.changed {
            c.0 += dt;
        }
        if let (Some(a), Some(t)) = (&b.last, &now)
            && let Some(theirs) = trade::changed(a, t)
        {
            b.changed = Some((0.0, theirs));
            self.audio.say(&self.view, "ui/page");
        }
        b.ready_in -= dt;
        let turn = |t: &Option<TradeView>| t.as_ref().map(|t| (t.with, t.turn, t.wait));
        if turn(&b.last) != turn(&now) {
            // (A little longer: the world must not think it too early.)
            b.ready_in = now
                .as_ref()
                .map_or(0.0, |t| f32::from(t.wait) / 1000.0 + 0.1);
        }
        let was = std::mem::replace(&mut b.last, now.clone()).map(|t| t.stage);
        let table = matches!(self.screen, Screen::Trade { .. });
        let Some(t) = now else {
            b.changed = None;
            if table {
                self.go(Screen::None);
            }
            return;
        };
        let keys = &self.settings.keys;
        let free = self.screen == Screen::None;
        let (yes, no) = (
            free && self.buttons.hits(keys, Action::Yes),
            free && self.buttons.hits(keys, Action::No),
        );
        match t.stage {
            TradeStage::Asked if self.settings.no_trades => {
                if was != Some(TradeStage::Asked) {
                    r.session.say(ClientMsg::TradeAnswer { yes: false });
                }
            }
            TradeStage::Asked => {
                if was != Some(TradeStage::Asked) {
                    self.audio.say(&self.view, "ui/confirm");
                }
                if no || yes && !t.mine.full {
                    r.session.say(ClientMsg::TradeAnswer { yes });
                }
            }
            TradeStage::Asking if no => r.session.say(ClientMsg::TradeStop),
            TradeStage::Asking => {}
            TradeStage::Open if was != Some(TradeStage::Open) => {
                self.go(Screen::Trade { pages: [0; 3] });
            }
            TradeStage::Open | TradeStage::Settling => {}
        }
    }

    /// How trades have ended for which something was put aside, whenever that was.
    pub(super) fn settled(&mut self, before: &[knell_sim::Deal]) {
        let Some(r) = &self.run else { return };
        for (who, got) in trade::ended(before, &r.hero.save) {
            let (s, c) = match got {
                Some(l) => {
                    let what = trade::sum(&l, |i| thing(&self.content, i));
                    self.audio.say(&self.view, "penny/pack");
                    (format!("From {who}: {what}"), GREEN)
                }
                None => {
                    let s =
                        format!("The trade with {who} did not happen. You have your things back");
                    (s, HOT)
                }
            };
            self.stage.news.push((s, c));
        }
    }
}

impl Game {
    /// Whoever has fallen three times at the same place is asked once whether it shall be gentler, when they stand again.
    pub(super) fn kindly(&mut self) {
        let free = self.screen == Screen::None && self.talk.open.is_none();
        let Some(r) = self.run.as_mut().filter(|_| free) else {
            return;
        };
        if r.hero.downed || r.calm < 1.5 || !r.hero.struggles(&r.session.mirror) {
            return;
        }
        r.hero.gentle_asked();
        r.save_in = Some(0.0);
        self.go(Screen::Ask {
            question: "Shall the night be gentler?".into(),
            warning: "Less damage, the same story. Settings can undo it.".into(),
            yes: Box::new(Do::Gentle),
            back: Box::new(Screen::None),
        });
    }
}
