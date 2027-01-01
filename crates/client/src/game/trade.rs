//! Giving things to each other: the request beside the fight, the table with both sides, and the way from the bag. What a
//! trade is and when it counts: docs/NETWORK.md, "Trading".

use knell_protocol::{ClientMsg, Item, Laid, PlayerId, TradeStage, TradeView};
use knell_sim::loot::describe;

use super::Game;
use super::cards::{self, Beside, Look};
use super::menus::{
    Do, Facts, Screen, Size, head, head_of, item_icon, place, rarity_color, trade_plan,
};
use super::shelves::{Board, Which};
use super::ui::Pen;
use crate::logic::buttons::{Action, name};
use crate::logic::keyboard::Kind;
use crate::logic::settings::Settings;
use crate::logic::trade;
use crate::net::State;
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
    /// We have agreed to this state of it, and seconds until that is said again. (The world may have thought it too early.)
    pub word: Option<(u16, f32)>,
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
    p.text(Face::Small, x + 8.0, y + h - 8.0, &keys, PALE);
}

/// Things in rows. The one looked at, and the one that was chosen.
fn things(
    p: &mut Pen,
    f: &Facts,
    (x, y): (f32, f32),
    all: &[Item],
    (what, z, places): (&str, Size, usize),
) -> (Option<usize>, Option<usize>) {
    let (mut on, mut hit) = (None, None);
    for i in 0..places {
        let (cx, cy) = (x + z.cell * (i % ROW) as f32, y + z.cell * (i / ROW) as f32);
        let Some(item) = all.get(i) else {
            place(p, cx, cy, z, None, false);
            continue;
        };
        let h = p.spot(cx, cy, z.cell - 2.0, z.cell - 2.0);
        p.ui.names[h.index] = format!("{what} {i}");
        if h.on {
            on = Some(i);
        }
        if h.hit {
            hit = Some(i);
        }
        let icon = item_icon(p.hud, f.content, item);
        let icon = (icon.as_str(), rarity_color(item.rarity));
        place(p, cx, cy, z, Some(icon), h.on);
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

/// So many of a side are shown before one has to turn the page.
const ROW: usize = 6;
const SHOWN: usize = 2 * ROW;

fn page(all: &[Item], now: &mut usize, places: usize) -> Vec<Item> {
    let pages = all.len().div_ceil(places).max(1);
    *now = (*now).min(pages - 1);
    all.iter()
        .skip(*now * places)
        .take(places)
        .cloned()
        .collect()
}

fn turn_page(p: &mut Pen, (x, y): (f32, f32), all: usize, now: &mut usize, places: usize) {
    let pages = all.div_ceil(places);
    if pages > 1 && p.button(x - 46.0, y, 46.0, &format!("{} of {pages}", *now + 1)) {
        *now = (*now + 1) % pages;
    }
}

pub fn table(
    p: &mut Pen,
    f: &Facts,
    set: &mut Settings,
    pages: &mut [usize; 2],
    out: &mut Vec<Do>,
) {
    let (Some(hero), Some(t)) = (f.hero, f.mirror.and_then(|m| m.trade.as_ref())) else {
        return;
    };
    let who = called(f, t.with);
    let plan = trade_plan(p.w, p.h);
    let (z, col, top, high) = (plan.size, plan.col, plan.top, plan.high);
    // From above: what one gives (two rows), the gold, the bag.
    let gy = top + 16.0 + z.cell * 2.0;
    let by = gy + 40.0;
    let x = head_of(p, &format!("Trade with {who}"), z.wide, top + high + 2.0);
    let open = t.stage == TradeStage::Open;
    let (left, right, side) = (x, x + plan.apart, x + 2.0 * plan.apart);
    // The thing looked at, whether it is on our side, and what is said of it.
    let mut shown: Option<(Item, bool, String)> = None;
    let mut lay: Option<Laid> = None;

    // What we give, and out of what.
    p.text(Face::Small, left, top + 9.0, "You give", GOLD);
    let mine = page(&t.mine.laid.items, &mut pages[0], SHOWN);
    let (on, hit) = things(p, f, (left, top + 14.0), &mine, ("mine", z, SHOWN));
    shown = on
        .map(|i| (mine[i].clone(), true, "You give".into()))
        .or(shown);
    let all = t.mine.laid.items.len();
    turn_page(p, (left + col, top - 5.0), all, &mut pages[0], SHOWN);
    let placed = trade::placed(&hero.save.pack, hero.laid());
    let lying = |i: &Item| {
        let mut all = hero.save.pack.iter().zip(&placed);
        all.position(|(x, on)| *on && x == i)
    };
    if let Some(i) = hit.filter(|_| open).and_then(|i| lying(&mine[i])) {
        lay = Some(trade::turned(hero, i));
    }
    let gold = hero.laid().gold;
    p.plate(left, gy, col, 17.0, EDGE);
    // (With a pad one goes there and presses A, and numbers to choose from open.)
    let h = p.spot(left, gy, col, 17.0);
    p.ui.names[h.index] = "gold".into();
    if h.on {
        p.plate(left, gy, col, 17.0, GOLD);
        p.fill(left + 2.0, gy + 2.0, col - 4.0, 13.0, BRASS, 0.55);
        if h.hit && open && p.ui.pad {
            p.opens_keys(Kind::Gold, f);
        }
    }
    p.text(
        Face::Small,
        left + 6.0,
        gy + 11.0,
        &format!("{gold} gold"),
        GOLD,
    );
    let have = format!("of {}", hero.save.gold);
    let hw = p.width(Face::Small, &have);
    p.text(Face::Small, left + col - 6.0 - hw, gy + 11.0, &have, DIM);
    // (By steps, or typed.)
    let line = format!("{gold} of {}", hero.save.gold);
    let mut to = trade::typed(gold, &p.counts(f, line));
    let steps: [(&str, i64); 6] = [
        ("-100", -100),
        ("-10", -10),
        ("+10", 10),
        ("+100", 100),
        ("all", i64::from(u32::MAX)),
        ("none", -i64::from(u32::MAX)),
    ];
    let step = (col + 1.0) / 6.0;
    for (i, (s, by)) in steps.into_iter().enumerate() {
        let bx = left + (step * i as f32).round();
        if p.button_if(bx, gy + 19.0, step.floor() - 1.0, s, open) {
            to = (i64::from(gold) + by).clamp(0, i64::from(u32::MAX)) as u32;
        }
    }
    let to = trade::with_gold(hero, to);
    if open && to.gold != gold {
        lay = Some(to);
    }
    p.text(Face::Small, left, by + 9.0, "Your bag", GOLD);
    let board = Board {
        which: Which::Bag,
        name: "bag",
        x: left,
        y: by + 14.0,
        size: z,
        cols: ROW,
        rows: plan.rows,
        away: &placed,
        hides: true,
    };
    let chosen = board.draw(p, f, hero, set);
    if let Some(i) = chosen.on
        && let Some(item) = hero.save.pack.get(i)
    {
        shown = Some((item.clone(), true, "In the bag".into()));
        if chosen.hit && open {
            if hero.can_give(item) {
                lay = Some(trade::turned(hero, i));
            } else {
                p.ui.sounds.push("ui/error");
            }
        }
    }

    // What they give.
    p.text(Face::Small, right, top + 9.0, &format!("{who} gives"), GOLD);
    let theirs = page(&t.theirs.laid.items, &mut pages[1], SHOWN);
    let (on, _) = things(p, f, (right, top + 14.0), &theirs, ("theirs", z, SHOWN));
    let gives = format!("{who} gives");
    shown = on
        .map(|i| (theirs[i].clone(), false, gives.clone()))
        .or(shown);
    let all = t.theirs.laid.items.len();
    turn_page(p, (right + col, top - 5.0), all, &mut pages[1], SHOWN);
    let new = f.changed.filter(|c| c.0 < TOLD);
    let edge = if new.is_some_and(|c| c.1) { HOT } else { EDGE };
    p.plate(right, gy, col, 17.0, edge);
    let s = format!("{} gold", t.theirs.laid.gold);
    p.text(Face::Small, right + 6.0, gy + 11.0, &s, GOLD);

    // Both words, below each other, and how it stands.
    let mut y = gy + 20.0;
    let s = if t.theirs.ok {
        format!("{who} agrees")
    } else {
        format!("{who} has not agreed")
    };
    word(p, right, y, col, &s, t.theirs.ok);
    y += 19.0;
    let s = if t.mine.ok {
        "You agree"
    } else {
        "You have not agreed"
    };
    word(p, right, y, col, s, t.mine.ok);
    y += 20.0;
    if let Some((s, bad)) = trade::stands(t, &who, new.map(|c| c.1)) {
        p.lines(right, y + 9.0, col, &s, if bad { HOT } else { PALE });
    }
    let nothing = t.mine.laid == Laid::default() && t.theirs.laid == Laid::default();
    let can = open && !t.mine.ok && f.ready && !f.word && !nothing;
    let y = top + high - 21.0;
    let s = match t.stage {
        TradeStage::Settling => "Changing hands ...",
        _ if t.mine.ok || f.word => "Waiting ...",
        _ => "Agree",
    };
    let half = (col / 2.0).floor() - 2.0;
    if p.button_if(right, y, half, s, can) {
        out.push(Do::Say(ClientMsg::TradeConfirm { turn: t.turn }));
    }
    let stop = t.stage != TradeStage::Settling;
    if p.button_if(right + col - half, y, half, "Call it off", stop) || p.ui.back && stop {
        out.push(Do::Say(ClientMsg::TradeStop));
    }

    // The thing looked at, whoever it belongs to, beside what we wear.
    let sw = x + z.wide - side;
    // (While nothing is looked at: what one would get, if there is a place for that.)
    let whole = plan.cards(true)[0] >= 2.0 * plan.apart;
    let first = t.theirs.laid.items.first().filter(|_| whole);
    match shown.or(first.map(|i| (i.clone(), false, gives))) {
        Some((item, mine, says)) => {
            let old = cards::worn_instead(f.content, hero, &item);
            let l = Look {
                item: &item,
                beside: Beside::Worn(old.as_ref()),
                says: &says,
                foot: None,
            };
            let [cx, cy, cw, ch] = plan.cards(mine);
            cards::draw(p, f.content, &l, [x + cx, cy, cw, ch], true);
        }
        None => {
            p.plate(side, top, sw, high - 4.0, EDGE);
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

/// Whom to give this thing of the bag.
pub fn friends(p: &mut Pen, f: &Facts, gift: usize, out: &mut Vec<Do>) {
    let w = 260.0;
    let x = head(p, "Give to ...", w);
    let mut y = 54.0;
    if let Some(i) = f.hero.and_then(|h| h.save.pack.get(gift)) {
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
            out.push(Do::Give(*id, gift));
        }
        y += 21.0;
    }
    if p.button(x, y + 6.0, w, "Back") || p.ui.back {
        out.push(Do::Go(Screen::Bag { at: gift }));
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
            self.audio.say(&self.view, "ui/trade_lay");
        }
        // (One of the two has said yes.)
        let said = |t: &Option<TradeView>| t.as_ref().map(|t| (t.mine.ok, t.theirs.ok));
        if let (Some(a), Some(t)) = (said(&b.last), said(&now))
            && (t.0 && !a.0 || t.1 && !a.1)
        {
            self.audio.say(&self.view, "ui/trade_agree");
        }
        // (Called off or refused. How it went when both had agreed is told by `settled`.)
        let ends = |t: &TradeView| t.stage != TradeStage::Settling;
        if now.is_none() && b.last.as_ref().is_some_and(ends) {
            self.audio.say(&self.view, "ui/trade_off");
        }
        b.ready_in -= dt;
        let turn = |t: &Option<TradeView>| t.as_ref().map(|t| (t.with, t.turn, t.wait));
        if turn(&b.last) != turn(&now) {
            // (A little longer: the world must not think it too early.)
            b.ready_in = now
                .as_ref()
                .map_or(0.0, |t| f32::from(t.wait) / 1000.0 + 0.1);
        }
        // (Only to what we have seen: any change is another turn.)
        let open = |t: &&TradeView| t.stage == TradeStage::Open && !t.mine.ok;
        let of = now.as_ref().filter(open).map(|t| t.turn);
        b.word = b.word.filter(|w| Some(w.0) == of);
        if let Some((turn, left)) = &mut b.word {
            *left -= dt;
            if *left < 0.0 {
                *left = 0.4;
                r.session.say(ClientMsg::TradeConfirm { turn: *turn });
            }
        }
        let was = std::mem::replace(&mut b.last, now.clone()).map(|t| t.stage);
        let table = matches!(self.screen, Screen::Trade { .. });
        // (The line is gone, and one goes on alone: that world would wait for ever while a screen is open.)
        let alone = r.session.state() == State::Alone;
        let Some(t) = now.filter(|_| !alone) else {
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
                    self.audio.say(&self.view, "ui/trade_ask");
                }
                if no || yes {
                    r.session.say(ClientMsg::TradeAnswer { yes });
                }
            }
            TradeStage::Asking if no => r.session.say(ClientMsg::TradeStop),
            TradeStage::Asking => {}
            TradeStage::Open if was != Some(TradeStage::Open) => {
                self.go(Screen::Trade { pages: [0; 2] });
                self.audio.say(&self.view, "ui/trade_open");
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
                    self.audio.say(&self.view, "ui/trade_done");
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
