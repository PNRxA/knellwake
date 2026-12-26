//! Trading between two players, wherever they stand.
//!
//! The bags are saved on two computers, so there is no moment at which both change at once. Instead:
//! 1. Both agree. Each puts aside what they give, **writes that down**, and says so.
//! 2. The host writes down that the trade counts. **This is the moment at which it counts.**
//! 3. Both are told, and take what they get.
//!
//! Whoever is cut off in between has it put aside in their save, neither lost nor given, and asks
//! as soon as they come into a world again: the host's, or any in which the other one is. (What is
//! left of that: docs/NETWORK.md, "Trading".)

use knell_protocol::*;
use serde::{Deserialize, Serialize};

use crate::content::{Content, LootDef};
use crate::geom::mix;
use crate::hero::{Hero, Out};
use crate::loot;
use crate::mirror::Mirror;
use crate::save::Save;
use crate::world::World;

/// ms after a change until one can agree.
const PAUSE: u32 = 1000;
/// ms until a question that nobody answers is over, and until something that is due and not put
/// aside by both is.
const ANSWER: u32 = 30_000;
const HOLD: u32 = 10_000;
/// How many trades that are over a save remembers.
const KEPT: usize = 256;

/// A trade that was agreed to and of which it is not known yet whether it counts. What is given is
/// no longer in the bag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Deal {
    pub id: DealId,
    /// Their name, and the mark of their save.
    pub with: String,
    pub other: u64,
    pub gives: Laid,
    pub gets: Laid,
}

/// Whether this version of the game knows such a thing at all.
pub fn known(d: &LootDef, item: &Item) -> bool {
    let relic = d.relics.iter().any(|r| r.id == item.relic);
    let ids: Vec<u8> = item.affixes.iter().map(|a| a.id).collect();
    let twice = ids.iter().enumerate().any(|(i, a)| ids[..i].contains(a));
    loot::describe(d, item).is_some() && (relic || item.relic == 0) && !twice && item.level > 0
}

fn sound(c: &Content, l: &Laid) -> bool {
    l.gold <= MOST_GOLD && l.items.iter().all(|i| known(&c.loot, i))
}

// ---- In the save ---------------------------------------------------------------------------------

impl Save {
    /// Places in the bag that are kept free for what was promised.
    pub fn promised(&self) -> usize {
        self.deals.iter().map(|d| d.gets.items.len()).sum()
    }

    pub fn room(&self, c: &Content) -> usize {
        let most = c.growth.prices.pack;
        most.saturating_sub(self.pack.len() + self.promised())
    }

    /// (However full it is: nothing falls away.)
    fn receive(&mut self, l: Laid) {
        self.pack.extend(l.items.into_vec());
        self.gold = self.gold.saturating_add(l.gold);
    }

    /// Takes this out of the bag, all or nothing.
    fn put_aside(&mut self, l: &Laid) -> bool {
        let mut pack = self.pack.clone();
        for i in l.items.iter() {
            let Some(k) = pack.iter().position(|p| p == i) else {
                return false;
            };
            pack.remove(k);
        }
        let Some(gold) = self.gold.checked_sub(l.gold) else {
            return false;
        };
        (self.pack, self.gold) = (pack, gold);
        true
    }

    /// How a trade has ended. `false`: there is none like that (any more).
    pub fn settle(&mut self, id: DealId, counts: bool) -> bool {
        let Some(i) = self.deals.iter().position(|d| d.id == id) else {
            return false;
        };
        let d = self.deals.remove(i);
        self.receive(if counts { d.gets } else { d.gives });
        remember(
            if counts {
                &mut self.dealt
            } else {
                &mut self.undealt
            },
            id,
        );
        true
    }

    /// Without ever hearing how it ended: one keeps what one gave, and has what was promised.
    /// Nothing can be lost by that, but something may exist twice.
    pub fn settle_alone(&mut self, i: usize) -> bool {
        if i >= self.deals.len() {
            return false;
        }
        let d = self.deals.remove(i);
        self.receive(d.gives);
        self.receive(d.gets);
        remember(&mut self.dealt, d.id);
        true
    }

    /// What we were the judge of ourselves needs no question. For when it is read.
    pub(crate) fn judge(&mut self) {
        let mine: Vec<DealId> = self.deals.iter().map(|d| d.id).collect();
        let own = |d: &DealId| d.judge == self.mark && self.mark != 0;
        let own: Vec<DealId> = mine.into_iter().filter(own).collect();
        for id in own {
            self.settle(id, self.judged.contains(&id));
        }
    }

    /// Whether that trade counted, if this save knows.
    fn verdict(&self, OpenDeal { deal: id, other }: OpenDeal) -> Option<bool> {
        if self.dealt.contains(&id) || self.judged.contains(&id) {
            return Some(true);
        }
        // (Judged here, or it was with us: without us it cannot have counted.)
        let mine = [id.judge, other].contains(&self.mark) && self.mark != 0;
        let open = self.deals.iter().any(|d| d.id == id);
        (self.undealt.contains(&id) || mine && !open).then_some(false)
    }
}

fn remember(list: &mut Vec<DealId>, id: DealId) {
    if !list.contains(&id) {
        list.push(id);
        let much = list.len().saturating_sub(KEPT);
        list.drain(..much);
    }
}

// ---- One of the two ------------------------------------------------------------------------------

impl Hero {
    /// Whether this can be given away. (Everything can that this version of the game knows.)
    pub fn can_give(&self, item: &Item) -> bool {
        known(&self.content.loot, item)
    }

    /// These of the bag (by index), and so much gold: as much of it as there is.
    pub fn lay(&self, items: &[usize], gold: u32) -> Laid {
        let mut all: Vec<usize> = items.to_vec();
        all.sort_unstable();
        all.dedup();
        let all = all.into_iter().filter_map(|i| self.save.pack.get(i));
        Laid {
            items: all.filter(|i| self.can_give(i)).cloned().collect(),
            gold: gold.min(self.save.gold).min(MOST_GOLD),
        }
    }

    /// Asks somebody to trade, or offers them a gift. `None`: we are at it with somebody already.
    /// (If they have just asked us, this accepts.)
    pub fn ask(&mut self, m: &Mirror, with: PlayerId, gift: Option<Laid>) -> Option<ClientMsg> {
        let asked = |t: &TradeView| t.stage == TradeStage::Asked && t.with == with;
        if m.trade
            .as_ref()
            .is_some_and(|t| !(asked(t) && gift.is_none()))
        {
            return None;
        }
        self.laid = gift.clone().unwrap_or_default();
        Some(ClientMsg::TradeAsk { with, gift })
    }

    /// Lays this out, in place of what lay there.
    pub fn offer(&mut self, laid: Laid) -> ClientMsg {
        self.laid = laid;
        self.told_room = self.save.room(&self.content) as u8;
        ClientMsg::TradeOffer {
            laid: self.laid.clone(),
            room: self.told_room,
        }
    }

    /// What lies there of ours. (It is still in the bag, and better left alone.)
    pub fn laid(&self) -> &Laid {
        &self.laid
    }

    /// `Out::SaveThen` could not be written: this has to be said instead.
    pub fn cannot(&mut self, said: &ClientMsg) -> ClientMsg {
        let id = match said {
            ClientMsg::TradeHeld(id) => {
                self.save.settle(*id, false);
                *id
            }
            ClientMsg::TradeLogged(id) => {
                self.save.judged.retain(|j| j != id);
                *id
            }
            other => return other.clone(),
        };
        ClientMsg::TradeCannot(id)
    }

    /// The bag has got fuller or emptier while we trade.
    pub(crate) fn room_changes(&mut self, m: &Mirror, out: &mut Vec<Out>) {
        let trade = m.trade.as_ref();
        let open = trade.is_some_and(|t| t.stage != TradeStage::Settling) && self.trading;
        if open && self.save.room(&self.content) as u8 != self.told_room {
            let laid = std::mem::take(&mut self.laid);
            out.push(Out::Send(self.offer(laid)));
        }
    }

    pub(crate) fn trades(&mut self, m: &Mirror, msg: &ServerMsg, out: &mut Vec<Out>) {
        match msg {
            ServerMsg::Welcome { .. } => {
                (self.laid, self.trading) = (Laid::default(), false);
                {
                    let open = self.save.deals.iter().take(8).map(|d| OpenDeal {
                        deal: d.id,
                        other: d.other,
                    });
                    out.push(Out::Send(ClientMsg::Deals {
                        mark: self.save.mark,
                        open: open.collect(),
                    }));
                }
            }
            ServerMsg::Trade(t) if t.stage != TradeStage::Settling && !self.trading => {
                // It has just begun: how much room there is.
                self.trading = true;
                let laid = std::mem::take(&mut self.laid);
                out.push(Out::Send(self.offer(laid)));
            }
            ServerMsg::TradeOver { .. } => {
                self.trading = false;
                self.laid = Laid::default();
            }
            ServerMsg::TradeDue {
                deal,
                with,
                other,
                gives,
                gets,
            } => {
                let c = self.content.clone();
                // (Never more than we have laid out, whatever the world says.)
                let same = *gives == self.laid;
                let mut after = self.save.clone();
                let fits = after.put_aside(gives) && after.room(&c) >= gets.items.len();
                let rich = after.gold.checked_add(gets.gold).is_some();
                if !(same && fits && rich && sound(&c, gets)) {
                    return out.push(Out::Send(ClientMsg::TradeCannot(*deal)));
                }
                after.deals.push(Deal {
                    id: *deal,
                    with: with.to_string(),
                    other: *other,
                    gives: gives.clone(),
                    gets: gets.clone(),
                });
                self.save = after;
                out.push(Out::SaveThen(ClientMsg::TradeHeld(*deal)));
            }
            ServerMsg::TradeLog(id) if self.is_host(m) && id.judge == self.save.mark => {
                if self.save.undealt.contains(id) {
                    // (It was over for us before this came.)
                    return out.push(Out::Send(ClientMsg::TradeCannot(*id)));
                }
                if !self.save.judged.contains(id) {
                    self.save.judged.push(*id);
                }
                out.push(Out::SaveThen(ClientMsg::TradeLogged(*id)));
            }
            ServerMsg::TradeDone(id) | ServerMsg::TradeOff(id) => {
                let counts = matches!(msg, ServerMsg::TradeDone(_));
                if self.save.settle(*id, counts) {
                    out.push(Out::Save);
                }
            }
            ServerMsg::TradeAsked(o) => {
                if let Some(yes) = self.save.verdict(*o) {
                    out.push(Out::Send(ClientMsg::TradeWas { deal: o.deal, yes }));
                }
            }
            _ => {}
        }
    }
}

// ---- The world between them ----------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
struct Side {
    laid: Laid,
    room: u8,
    ok: bool,
    held: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Stage {
    /// Seat 0 of the two has asked. `true`: with a gift.
    Asked(bool),
    Open,
    Due(DealId),
    /// Both have put it aside, and the host writes it down.
    Judged(DealId),
}

#[derive(Debug, Clone)]
pub(crate) struct Trade {
    who: [PlayerId; 2],
    sides: [Side; 2],
    stage: Stage,
    turn: u16,
    /// Since when it is as it is.
    since: u32,
}

impl Trade {
    /// Whether what side `i` gets does not fit.
    fn full(&self, i: usize) -> bool {
        let (gets, gives) = (&self.sides[1 - i].laid, &self.sides[i].laid);
        gets.items.len() > usize::from(self.sides[i].room) + gives.items.len()
    }

    fn changed(&mut self, now: u32) {
        self.turn = self.turn.wrapping_add(1);
        self.since = now;
        for s in &mut self.sides {
            s.ok = false;
        }
    }
}

/// What the world knows of trades.
#[derive(Debug, Default)]
pub(crate) struct Trades {
    all: Vec<Trade>,
    /// Those that are over, and whether they counted.
    settled: std::collections::BTreeMap<DealId, bool>,
    /// Who does not know how which one has ended.
    open: Vec<(PlayerId, OpenDeal)>,
    /// The marks of the saves of those who are here.
    marks: std::collections::BTreeMap<PlayerId, u64>,
    /// The mark of the host's save: whose judgement it is.
    judge: u64,
    count: u64,
}

impl World {
    fn trade_of(&self, id: PlayerId) -> Option<(usize, usize)> {
        let of = |t: &Trade| t.who.iter().position(|w| *w == id);
        let all = self.trades.all.iter().enumerate();
        all.into_iter().find_map(|(i, t)| Some((i, of(t)?)))
    }

    fn show_trade(&mut self, i: usize) {
        let (t, now) = (self.trades.all[i].clone(), self.now());
        for k in 0..2 {
            let side = |j: usize| TradeSide {
                laid: t.sides[j].laid.clone(),
                ok: t.sides[j].ok,
                full: t.full(j),
            };
            let stage = match t.stage {
                Stage::Asked(_) if k == 0 => TradeStage::Asking,
                Stage::Asked(_) => TradeStage::Asked,
                Stage::Open => TradeStage::Open,
                _ => TradeStage::Settling,
            };
            let view = TradeView {
                with: t.who[1 - k],
                stage,
                turn: t.turn,
                mine: side(k),
                theirs: side(1 - k),
                wait: (t.since + PAUSE).saturating_sub(now).min(PAUSE) as u16,
            };
            self.tell(t.who[k], ServerMsg::Trade(view));
        }
    }

    fn end_trade(&mut self, i: usize, why: TradeEnd) {
        let t = self.trades.all.remove(i);
        let deal = match t.stage {
            Stage::Due(id) | Stage::Judged(id) => Some(id),
            _ => None,
        };
        if let Some(id) = deal {
            self.settled(id, why == TradeEnd::Done);
        }
        for who in t.who {
            match deal {
                Some(id) if why == TradeEnd::Done => self.tell(who, ServerMsg::TradeDone(id)),
                Some(id) => self.tell(who, ServerMsg::TradeOff(id)),
                None => {}
            }
            self.tell(who, ServerMsg::TradeOver { why });
        }
    }

    /// Everybody who has waited for it hears how it has ended.
    fn settled(&mut self, id: DealId, counts: bool) {
        self.trades.settled.insert(id, counts);
        let (told, open) = std::mem::take(&mut self.trades.open)
            .into_iter()
            .partition(|o| o.1.deal == id);
        self.trades.open = open;
        let told: Vec<(PlayerId, OpenDeal)> = told;
        for (who, _) in told {
            let m = if counts {
                ServerMsg::TradeDone(id)
            } else {
                ServerMsg::TradeOff(id)
            };
            self.tell(who, m);
        }
    }

    /// Both have agreed.
    fn trade_due(&mut self, i: usize) {
        self.trades.count += 1;
        let number = mix(&[self.seed, self.trades.count, u64::from(self.tick)]);
        let judge = self.trades.judge;
        let id = DealId { judge, number };
        let now = self.now();
        let t = &mut self.trades.all[i];
        (t.stage, t.since) = (Stage::Due(id), now);
        let t = t.clone();
        self.show_trade(i);
        for k in 0..2 {
            let with = self.name_of(t.who[1 - k]);
            let due = ServerMsg::TradeDue {
                deal: id,
                with,
                other: self.trades.marks.get(&t.who[1 - k]).copied().unwrap_or(0),
                gives: t.sides[k].laid.clone(),
                gets: t.sides[1 - k].laid.clone(),
            };
            self.tell(t.who[k], due);
        }
    }

    fn name_of(&self, id: PlayerId) -> Text<24> {
        let p = self.players().find(|p| p.id == id);
        p.map(|p| p.sheet.name.clone()).unwrap_or_default()
    }

    /// `false`: it is no message about trades.
    pub(crate) fn trade(&mut self, id: PlayerId, msg: &ClientMsg) -> bool {
        let now = self.now();
        let c = self.content().clone();
        let mine = self.trade_of(id);
        match msg {
            ClientMsg::TradeAsk { with, gift } => {
                if gift.as_ref().is_some_and(|g| !sound(&c, g)) {
                    self.tell(
                        id,
                        ServerMsg::TradeOver {
                            why: TradeEnd::Unable,
                        },
                    );
                    return true;
                }
                if let Some((i, 1)) = mine
                    && self.trades.all[i].who[0] == *with
                    && self.trades.all[i].stage == Stage::Asked(false)
                    && gift.is_none()
                {
                    // We both want it.
                    return self.trade(id, &ClientMsg::TradeAnswer { yes: true });
                }
                let there = |w: PlayerId| self.players().any(|p| p.id == w && !p.downed);
                let why = if *with == id || !there(*with) || !there(id) {
                    Some(TradeEnd::Unable)
                } else if mine.is_some() || self.trade_of(*with).is_some() {
                    Some(TradeEnd::Busy)
                } else {
                    None
                };
                if let Some(why) = why {
                    // (A trade that is open goes on.)
                    if mine.is_none() {
                        self.tell(id, ServerMsg::TradeOver { why });
                    }
                    return true;
                }
                // (Until they say how much room there is.)
                let side = Side {
                    room: u8::MAX,
                    ..Side::default()
                };
                let mut sides = [side.clone(), side];
                sides[0].laid = gift.clone().unwrap_or_default();
                self.trades.all.push(Trade {
                    who: [id, *with],
                    sides,
                    stage: Stage::Asked(gift.is_some()),
                    turn: 0,
                    since: now,
                });
                self.show_trade(self.trades.all.len() - 1);
            }
            ClientMsg::TradeAnswer { yes } => {
                let Some((i, 1)) = mine else { return true };
                let Stage::Asked(gift) = self.trades.all[i].stage else {
                    return true;
                };
                if !yes {
                    self.end_trade(i, TradeEnd::Refused);
                } else if !gift {
                    let t = &mut self.trades.all[i];
                    t.stage = Stage::Open;
                    t.changed(now);
                    self.show_trade(i);
                } else if self.trades.all[i].full(1) {
                    self.end_trade(i, TradeEnd::Unable);
                } else {
                    for s in &mut self.trades.all[i].sides {
                        s.ok = true;
                    }
                    self.trade_due(i);
                }
            }
            ClientMsg::TradeOffer { laid, room } => {
                let Some((i, k)) = mine else { return true };
                let t = &mut self.trades.all[i];
                let asked = matches!(t.stage, Stage::Asked(_));
                if t.stage != Stage::Open && !asked {
                    return true;
                }
                if !sound(&c, laid) {
                    self.end_trade(i, TradeEnd::Unable);
                    return true;
                }
                let full = t.full(k);
                t.sides[k].room = *room;
                // (Until it is open only the room counts: a gift stays as it is.)
                if !asked && t.sides[k].laid != *laid {
                    t.sides[k].laid = laid.clone();
                    t.changed(now);
                } else if t.full(k) && !full {
                    t.changed(now);
                }
                self.show_trade(i);
            }
            ClientMsg::TradeConfirm { turn } => {
                let Some((i, k)) = mine else { return true };
                let t = &mut self.trades.all[i];
                let may = t.stage == Stage::Open && t.turn == *turn && now >= t.since + PAUSE;
                if !may || t.full(0) || t.full(1) {
                    self.show_trade(i);
                    return true;
                }
                t.sides[k].ok = true;
                if t.sides.iter().all(|s| s.ok) {
                    self.trade_due(i);
                } else {
                    self.show_trade(i);
                }
            }
            ClientMsg::TradeStop => {
                if let Some((i, _)) = mine
                    && matches!(self.trades.all[i].stage, Stage::Asked(_) | Stage::Open)
                {
                    self.end_trade(i, TradeEnd::Stopped);
                }
            }
            ClientMsg::TradeHeld(deal) => {
                let due = mine.filter(|(i, _)| self.trades.all[*i].stage == Stage::Due(*deal));
                let Some((i, k)) = due else { return true };
                self.trades.all[i].sides[k].held = true;
                if !self.trades.all[i].sides.iter().all(|s| s.held) {
                    return true;
                }
                let host = self.players().find(|p| p.host).map(|p| p.id);
                match host.filter(|_| deal.judge != 0) {
                    Some(host) => {
                        self.trades.all[i].stage = Stage::Judged(*deal);
                        self.tell(host, ServerMsg::TradeLog(*deal));
                    }
                    // (A world without a host has only its own memory.)
                    None => self.end_trade(i, TradeEnd::Done),
                }
            }
            ClientMsg::TradeLogged(deal) => {
                let host = self.players().any(|p| p.id == id && p.host);
                let i = self.trades.all.iter();
                let i = i.into_iter().position(|t| t.stage == Stage::Judged(*deal));
                if let Some(i) = i.filter(|_| host) {
                    self.end_trade(i, TradeEnd::Done);
                }
            }
            ClientMsg::TradeCannot(deal) => {
                let host = self.players().any(|p| p.id == id && p.host);
                let all = self.trades.all.iter();
                let i = all.into_iter().position(|t| match t.stage {
                    Stage::Due(d) => d == *deal && t.who.contains(&id),
                    Stage::Judged(d) => d == *deal && host,
                    _ => false,
                });
                if let Some(i) = i {
                    self.end_trade(i, TradeEnd::Unable);
                }
            }
            ClientMsg::Deals { mark, open } => {
                if self.players().any(|p| p.id == id && p.host) {
                    self.trades.judge = *mark;
                    // (Come back in the middle of it: once more.)
                    let due: Vec<DealId> = self
                        .trades
                        .all
                        .iter()
                        .filter_map(|t| match t.stage {
                            Stage::Judged(d) => Some(d),
                            _ => None,
                        })
                        .collect();
                    for deal in due {
                        self.tell(id, ServerMsg::TradeLog(deal));
                    }
                }
                self.trades.marks.insert(id, *mark);
                // Somebody may know what others here wait for.
                let others: Vec<OpenDeal> = self.trades.open.iter().map(|o| o.1).collect();
                for deal in others {
                    self.tell(id, ServerMsg::TradeAsked(deal));
                }
                for o in open.iter().copied() {
                    let deal = o.deal;
                    let known = self.trades.settled.get(&deal).copied();
                    let both = self
                        .trades
                        .open
                        .iter()
                        .any(|p| p.1.deal == deal && p.0 != id);
                    self.trades.open.push((id, o));
                    if let Some(counts) = known {
                        self.settled(deal, counts);
                    } else if both {
                        // Neither knows, and both have put it aside: then it counts now.
                        self.settled(deal, true);
                    } else {
                        let ids: Vec<PlayerId> = self.players().map(|p| p.id).collect();
                        for who in ids.into_iter().filter(|w| *w != id) {
                            self.tell(who, ServerMsg::TradeAsked(o));
                        }
                    }
                }
            }
            ClientMsg::TradeWas { deal, yes } => {
                let asked = self.trades.open.iter().any(|o| o.1.deal == *deal);
                if asked && !self.trades.settled.contains_key(deal) {
                    self.settled(*deal, *yes);
                }
            }
            _ => return false,
        }
        true
    }

    /// What ends by itself.
    pub(crate) fn trades_step(&mut self) {
        let now = self.now();
        let late = |t: &Trade| match t.stage {
            Stage::Asked(_) => now > t.since + ANSWER,
            Stage::Due(_) => now > t.since + HOLD,
            _ => false,
        };
        while let Some(i) = self.trades.all.iter().position(late) {
            self.end_trade(i, TradeEnd::Late);
        }
    }

    /// Somebody is down, or gone.
    pub(crate) fn trade_ends(&mut self, id: PlayerId, why: TradeEnd) {
        if why == TradeEnd::Left {
            self.trades.open.retain(|o| o.0 != id);
            self.trades.marks.remove(&id);
        }
        let Some((i, _)) = self.trade_of(id) else {
            return;
        };
        let goes_on = match self.trades.all[i].stage {
            // Only the host's word is missing.
            Stage::Judged(_) => true,
            Stage::Due(_) => why == TradeEnd::Down,
            _ => false,
        };
        if !goes_on {
            self.end_trade(i, why);
        }
    }
}
