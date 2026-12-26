//! Trades: whatever goes wrong, nothing is lost, and as long as those who know meet again nothing is
//! doubled either.

mod common;

use std::collections::VecDeque;
use std::sync::Arc;

use common::*;
use knell_protocol::*;
use knell_sim::*;

/// A game on one of several computers: what runs, and what is on its disk.
struct Pc {
    disk: String,
    /// While it runs and is in the world.
    on: Option<(PlayerId, Hero, Mirror)>,
    /// To them, not there yet.
    line: VecDeque<ServerMsg>,
}

struct Net {
    c: Arc<Content>,
    world: Option<World>,
    /// Whose computer the world is on.
    host: usize,
    pcs: Vec<Pc>,
    seed: u64,
    /// So many more messages or writings, and then somebody is cut off.
    fuse: Option<(usize, Cut)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cut {
    /// The game of this one is killed.
    Kill(usize),
    /// Their line is cut, and nothing of it arrives; the game itself goes on.
    Line(usize),
}

fn thing(c: &Content, rng: &mut geom::Rng) -> Item {
    loot::roll(&c.loot, 5, (rng.below(5), 1.0), rng).unwrap()
}

impl Net {
    fn new(seed: u64, n: usize) -> Self {
        let c = courts();
        let mut rng = geom::Rng::new(seed);
        let pcs = ["Ada", "Bryn", "Cass", "Dorn"][..n].iter().map(|name| {
            let mut s = Save::default();
            s.sheet.name = Text::new(name);
            s.gold = 100 + rng.below(500) as u32;
            let many = 4 + rng.below(16);
            s.pack = (0..many).map(|_| thing(&c, &mut rng)).collect();
            // (Each has a mark of its own from the first time it is played.)
            let h = Hero::new(
                c.clone(),
                s,
                seed * 100 + name.len() as u64 + u64::from(name.as_bytes()[0]),
            );
            Pc {
                disk: h.save.write(),
                on: None,
                line: VecDeque::new(),
            }
        });
        let mut net = Self {
            c: c.clone(),
            world: None,
            host: 0,
            pcs: pcs.collect(),
            seed,
            fuse: None,
        };
        for i in 0..n {
            net.start(i);
        }
        net.settle();
        net
    }

    /// Their game is started, and they come in. The host's brings the world.
    fn start(&mut self, i: usize) {
        if self.pcs[i].on.is_some() {
            return;
        }
        if i == self.host && self.world.is_none() {
            self.seed += 1;
            self.world = Some(World::new(self.c.clone(), self.seed));
        }
        let Some(w) = &mut self.world else { return };
        let save = Save::read(&self.c, &self.pcs[i].disk).unwrap();
        let hero = Hero::new(self.c.clone(), save, 7);
        let id = w
            .join(hero.save.sheet.clone(), i == self.host, None)
            .unwrap();
        self.pcs[i].line.clear();
        self.pcs[i].on = Some((id, hero, Mirror::default()));
        self.post();
    }

    /// The game of this one ends without a word. The host's takes the world with it.
    fn kill(&mut self, i: usize) {
        self.pcs[i].line.clear();
        let Some((id, ..)) = self.pcs[i].on.take() else {
            return;
        };
        if i == self.host {
            self.world = None;
            for p in 0..self.pcs.len() {
                self.quit(p);
            }
        } else if let Some(w) = &mut self.world {
            w.leave(id, Gone::Lost);
            self.post();
        }
    }

    /// They end the game themselves (or their line is gone): it is saved.
    fn quit(&mut self, i: usize) {
        self.pcs[i].line.clear();
        if let Some((id, h, _)) = self.pcs[i].on.take() {
            self.pcs[i].disk = h.save.write();
            if let Some(w) = &mut self.world {
                w.leave(id, Gone::Lost);
                self.post();
            }
        }
    }

    fn post(&mut self) {
        let Some(w) = &mut self.world else { return };
        for (to, m) in w.drain() {
            for p in &mut self.pcs {
                if p.on.as_ref().is_some_and(|o| to.includes(o.0)) {
                    p.line.push_back(m.clone());
                }
            }
        }
    }

    /// `true`: that was the moment.
    fn burns(&mut self) -> bool {
        let Some((left, cut)) = &mut self.fuse else {
            return false;
        };
        if *left > 0 {
            *left -= 1;
            return false;
        }
        let cut = *cut;
        self.fuse = None;
        match cut {
            Cut::Kill(i) => self.kill(i),
            Cut::Line(i) => self.quit(i),
        }
        true
    }

    fn say(&mut self, i: usize, m: ClientMsg) {
        let bytes = encode(&m).unwrap();
        let m = decode(&bytes, MAX_CLIENT_BYTES).unwrap();
        if let (Some(w), Some(on)) = (&mut self.world, &self.pcs[i].on) {
            w.handle(on.0, m);
        }
        self.post();
    }

    /// One message arrives with this one. `false`: there was none.
    fn hears(&mut self, i: usize) -> bool {
        let Some(m) = self.pcs[i].line.pop_front() else {
            return false;
        };
        // (If somebody else is cut off just now, it arrives all the same.)
        self.burns();
        let Some((_, h, mirror)) = &mut self.pcs[i].on else {
            return true;
        };
        mirror.take(&self.c, &m);
        for o in h.take(mirror, &m) {
            if matches!(o, Out::Save | Out::SaveThen(_)) {
                self.burns();
                let Some((_, h, _)) = &self.pcs[i].on else {
                    return true;
                };
                self.pcs[i].disk = h.save.write();
                self.burns();
            }
            if let Out::Send(m) | Out::SaveThen(m) = o {
                self.say(i, m);
            }
        }
        true
    }

    /// Until nobody has anything to say.
    fn settle(&mut self) {
        while (0..self.pcs.len()).any(|i| self.hears(i)) {}
    }

    fn wait(&mut self, secs: f32) {
        for _ in 0..(secs * 30.0) as usize {
            if let Some(w) = &mut self.world {
                w.step(1.0 / 30.0);
                // (All else that a world says is not looked at here.)
                let out = w.drain();
                for (to, m) in out {
                    let trade = matches!(
                        m,
                        ServerMsg::Trade(_) | ServerMsg::TradeOver { .. } | ServerMsg::TradeOff(_)
                    );
                    for p in &mut self.pcs {
                        if trade && p.on.as_ref().is_some_and(|o| to.includes(o.0)) {
                            p.line.push_back(m.clone());
                        }
                    }
                }
            }
            self.settle();
        }
    }

    fn id(&self, i: usize) -> Option<PlayerId> {
        self.pcs[i].on.as_ref().map(|o| o.0)
    }

    fn view(&self, i: usize) -> Option<&TradeView> {
        self.pcs[i].on.as_ref()?.2.trade.as_ref()
    }

    fn save(&self, i: usize) -> &Save {
        &self.pcs[i].on.as_ref().unwrap().1.save
    }

    fn does(&mut self, i: usize, f: impl FnOnce(&mut Hero, &Mirror) -> Option<ClientMsg>) {
        let Some((_, h, m)) = &mut self.pcs[i].on else {
            return;
        };
        if let Some(m) = f(h, m) {
            self.say(i, m);
        }
    }

    fn ask(&mut self, i: usize, k: usize, gift: Option<(Vec<usize>, u32)>) {
        let Some(with) = self.id(k) else { return };
        self.does(i, |h, m| {
            let gift = gift.map(|(all, gold)| h.lay(&all, gold));
            h.ask(m, with, gift)
        });
    }

    fn offer(&mut self, i: usize, all: &[usize], gold: u32) {
        self.does(i, |h, _| {
            let laid = h.lay(all, gold);
            Some(h.offer(laid))
        });
    }

    fn agree(&mut self, i: usize) {
        self.does(i, |_, m| {
            let turn = m.trade.as_ref()?.turn;
            Some(ClientMsg::TradeConfirm { turn })
        });
    }

    /// All things and all gold there are, on all disks. What is put aside counts for whoever put it
    /// aside.
    fn sum(&self) -> (Vec<String>, u64) {
        let (mut all, mut gold) = (vec![], 0);
        for p in &self.pcs {
            let s = match &p.on {
                Some((_, h, _)) => h.save.clone(),
                None => Save::read(&self.c, &p.disk).unwrap(),
            };
            let aside = s.deals.iter();
            all.extend(aside.clone().flat_map(|d| d.gives.items.iter().cloned()));
            gold += aside.map(|d| u64::from(d.gives.gold)).sum::<u64>() + u64::from(s.gold);
            all.extend(s.pack);
        }
        let mut all: Vec<String> = all.iter().map(|i| format!("{i:?}")).collect();
        all.sort();
        (all, gold)
    }

    fn open_deals(&self) -> usize {
        let of = |p: &Pc| match &p.on {
            Some((_, h, _)) => h.save.deals.len(),
            None => Save::read(&self.c, &p.disk).unwrap().deals.len(),
        };
        self.pcs.iter().map(of).sum()
    }
}

#[test]
fn two_trade_and_see_what_they_agree_to() {
    let mut n = Net::new(1, 3);
    let (a, b) = (n.save(1).clone(), n.save(2).clone());
    n.ask(1, 2, None);
    n.settle();
    assert_eq!(n.view(2).unwrap().stage, TradeStage::Asked);
    // (Nobody else can come between them.)
    n.ask(0, 2, None);
    n.settle();
    assert!(n.view(0).is_none());
    n.say(2, ClientMsg::TradeAnswer { yes: true });
    n.settle();
    n.offer(1, &[0, 2], 50);
    n.offer(2, &[1], 0);
    n.settle();
    let v = n.view(2).unwrap().clone();
    assert_eq!(v.stage, TradeStage::Open);
    assert_eq!(
        v.theirs.laid.items[..],
        [a.pack[0].clone(), a.pack[2].clone()]
    );
    assert_eq!((v.theirs.laid.gold, v.mine.laid.items.len()), (50, 1));
    // Too early after a change.
    n.agree(1);
    n.settle();
    assert!(!n.view(1).unwrap().mine.ok);
    n.wait(1.2);
    n.agree(1);
    n.settle();
    assert!(n.view(2).unwrap().theirs.ok);
    // Whoever changes something, the one who has agreed or the other, a thing or only gold: both words are gone, for both.
    for (k, items, gold) in [
        (2, &[1, 2][..], 0),
        (2, &[1, 2], 7),
        (1, &[0, 2], 51),
        (1, &[2], 51),
        (2, &[1], 0),
        (1, &[0, 2], 50),
    ] {
        n.offer(k, items, gold);
        n.settle();
        for i in [1, 2] {
            let v = n.view(i).unwrap();
            assert!(!v.mine.ok && !v.theirs.ok, "{k} has changed something");
        }
        n.wait(1.2);
        n.agree(1);
        n.settle();
        assert!(n.view(1).unwrap().mine.ok && n.view(2).unwrap().theirs.ok);
    }
    // One changes something: nobody has agreed any more, and what was seen before does not count.
    let old = n.view(2).unwrap().turn;
    n.offer(1, &[0], 50);
    n.settle();
    assert!(!n.view(2).unwrap().theirs.ok);
    n.wait(1.2);
    n.say(2, ClientMsg::TradeConfirm { turn: old });
    n.settle();
    assert!(!n.view(2).unwrap().mine.ok);
    n.agree(1);
    n.agree(2);
    n.settle();
    assert!(n.view(1).is_none() && n.view(2).is_none());
    assert!(n.save(2).pack.contains(&a.pack[0]) && n.save(1).pack.contains(&b.pack[1]));
    assert_eq!((n.save(1).gold, n.save(2).gold), (a.gold - 50, b.gold + 50));
    assert_eq!(n.save(1).pack.len(), a.pack.len());
    assert_eq!(n.open_deals(), 0);
}

#[test]
fn a_gift_only_has_to_be_accepted() {
    let mut n = Net::new(2, 2);
    let before = n.sum();
    let had = n.save(0).pack.clone();
    n.ask(0, 1, Some((vec![0], 30)));
    n.settle();
    let v = n.view(1).unwrap();
    assert_eq!((v.stage, v.theirs.laid.gold), (TradeStage::Asked, 30));
    assert_eq!(v.theirs.laid.items[..], had[..1]);
    n.say(1, ClientMsg::TradeAnswer { yes: true });
    n.settle();
    assert!(n.save(1).pack.contains(&had[0]) && n.save(0).pack.len() == had.len() - 1);
    assert_eq!(n.sum(), before);
    // Refused, and withdrawn.
    for m in [
        (1, ClientMsg::TradeAnswer { yes: false }),
        (0, ClientMsg::TradeStop),
    ] {
        n.ask(0, 1, Some((vec![0], 30)));
        n.settle();
        n.say(m.0, m.1);
        n.settle();
        assert!(n.view(0).is_none() && n.view(1).is_none());
    }
    assert_eq!(n.sum(), before);
}

/// Whatever a broken game says: the world and the other one are not harmed by it.
#[test]
fn nonsense_is_refused() {
    let mut n = Net::new(4, 2);
    let before = n.sum();
    let good = thing(&n.c, &mut geom::Rng::new(3));
    let bad = [
        Item {
            base: 250,
            ..good.clone()
        },
        Item {
            rarity: 99,
            ..good.clone()
        },
        Item {
            relic: 251,
            ..good.clone()
        },
        Item {
            level: 0,
            ..good.clone()
        },
        Item {
            affixes: [Affix { id: 251, value: 1 }].into_iter().collect(),
            ..good.clone()
        },
    ];
    let laid = |items: Vec<Item>, gold| Laid {
        items: items.into_iter().collect(),
        gold,
    };
    let mut all: Vec<Laid> = bad.into_iter().map(|i| laid(vec![i], 0)).collect();
    all.push(laid(vec![], u32::MAX));
    for l in all {
        let with = n.id(1).unwrap();
        let gift = Some(l);
        n.say(0, ClientMsg::TradeAsk { with, gift });
        n.settle();
        assert!(n.view(1).is_none());
    }
    // A thing one does not have: it goes as far as putting it aside, and no farther.
    let with = n.id(1).unwrap();
    let gift = Some(laid(vec![good], 1));
    n.say(0, ClientMsg::TradeAsk { with, gift });
    n.settle();
    n.say(1, ClientMsg::TradeAnswer { yes: true });
    n.settle();
    assert!(n.view(1).is_none() && n.open_deals() == 0);
    assert_eq!(n.sum(), before);
    let deal = DealId {
        judge: 1,
        number: 2,
    };
    for m in [
        ClientMsg::TradeHeld(deal),
        ClientMsg::TradeLogged(deal),
        ClientMsg::TradeCannot(deal),
        ClientMsg::TradeWas { deal, yes: true },
        ClientMsg::TradeConfirm { turn: 9 },
        ClientMsg::TradeAnswer { yes: true },
        ClientMsg::TradeAsk {
            with: PlayerId(200),
            gift: None,
        },
        ClientMsg::TradeAsk {
            with: PlayerId(0),
            gift: None,
        },
    ] {
        n.say(0, m);
        n.settle();
    }
    assert_eq!(n.sum(), before);
}

/// One trade, and somebody is cut off at each of its messages and writings, one after the other: the
/// one who gives, the one who gets and the host, their game or only their line. Once all have met
/// again nothing is lost and nothing doubled.
#[test]
fn cut_off_at_any_moment() {
    let mut tried = 0;
    let mut late = 0;
    for cut in [0, 1, 2]
        .iter()
        .flat_map(|i| [Cut::Kill(*i), Cut::Line(*i)])
    {
        // (Between two guests, and with the host as one of the two.)
        for (a, b) in [(1, 2), (0, 1)] {
            for at in 0..60 {
                let mut n = Net::new(5, 3);
                let before = n.sum();
                n.ask(a, b, None);
                n.settle();
                n.say(b, ClientMsg::TradeAnswer { yes: true });
                n.settle();
                n.offer(a, &[0, 1], 20);
                n.offer(b, &[0], 5);
                n.settle();
                n.wait(1.2);
                n.fuse = Some((at, cut));
                n.agree(a);
                n.agree(b);
                n.settle();
                if n.fuse.take().is_some() {
                    break;
                }
                tried += 1;
                late += usize::from(n.open_deals() > 0);
                let (all, gold) = n.sum();
                assert!(all.len() >= before.0.len() - 3 && gold + 25 >= before.1);
                for i in 0..3 {
                    n.start(i);
                }
                n.settle();
                n.wait(0.5);
                assert_eq!(n.open_deals(), 0, "{cut:?} {a} {b} at {at}");
                assert_eq!(n.sum(), before, "{cut:?} {a} {b} at {at}");
            }
        }
    }
    println!("{tried} cuts, {late} left something open");
    assert!(tried > 60 && late > 10, "{tried} {late}");
}

/// Bags with 5,000 things in them: as many as one side holds go over at once, and wherever the game of
/// one of them is killed, nothing is lost or doubled.
#[test]
fn trades_out_of_very_large_bags() {
    let mut rng = geom::Rng::new(4);
    let mut cuts = 0;
    for at in (0..60).step_by(3) {
        let mut n = Net::new(5, 2);
        for p in &mut n.pcs {
            let (_, h, _) = p.on.as_mut().unwrap();
            while h.save.pack.len() < 5000 {
                h.save.pack.push(thing(&n.c, &mut rng));
            }
            p.disk = h.save.write();
        }
        let before = n.sum();
        n.ask(0, 1, None);
        n.settle();
        n.say(1, ClientMsg::TradeAnswer { yes: true });
        n.settle();
        let last: Vec<usize> = (4970..5000).collect();
        n.offer(0, &last, 20);
        n.offer(1, &[4999, 0, 2500], 5);
        n.settle();
        assert_eq!(n.view(1).unwrap().theirs.laid.items.len(), 24);
        n.wait(1.2);
        n.fuse = Some((at, Cut::Kill(at % 2)));
        let from = std::time::Instant::now();
        n.agree(0);
        n.agree(1);
        n.settle();
        let took = from.elapsed();
        if n.fuse.take().is_some() {
            println!("one trade, with all that is written for it: {took:?}");
            assert_eq!(n.save(0).pack.len(), 5000 - 24 + 3);
            assert_eq!((n.open_deals(), n.sum()), (0, before));
            break;
        }
        cuts += 1;
        for i in 0..2 {
            n.start(i);
        }
        n.settle();
        n.wait(0.5);
        assert_eq!((n.open_deals(), n.sum()), (0, before), "at {at}");
    }
    assert!(cuts > 3, "{cuts}");
}

/// The host is never seen again, but the other one is: what one of them knows is enough. And if
/// nobody ever comes again nothing is lost.
#[test]
fn without_the_host_and_without_anybody() {
    let mut open = 0;
    for at in 0..60 {
        let mut n = Net::new(6, 3);
        let before = n.sum();
        n.ask(1, 2, Some((vec![0, 1], 9)));
        n.settle();
        n.fuse = Some((at, Cut::Kill(0)));
        n.say(2, ClientMsg::TradeAnswer { yes: true });
        n.settle();
        if n.fuse.take().is_some() {
            break;
        }
        let both: Vec<String> = n.pcs.iter().map(|p| p.disk.clone()).collect();
        open += usize::from(n.open_deals() > 0);
        // Bryn has a world now, and Cass comes.
        n.host = 1;
        n.start(1);
        n.start(2);
        n.settle();
        assert_eq!((n.open_deals(), n.sum()), (0, before.clone()), "at {at}");
        // The other end of it: each of them settles it alone.
        for (p, d) in n.pcs.iter_mut().zip(both) {
            (p.on, p.disk) = (None, d);
        }
        for i in 1..3 {
            let mut s = Save::read(&n.c, &n.pcs[i].disk).unwrap();
            while s.settle_alone(0) {}
            n.pcs[i].disk = s.write();
        }
        let after = n.sum();
        let mut left = after.0.clone();
        for i in &before.0 {
            let k = left.iter().position(|l| l == i);
            left.remove(k.expect("nothing is lost"));
        }
        assert!(after.1 >= before.1);
    }
    assert!(open > 2, "{open}");
}

/// Four who trade, give, change their minds, leave and are cut off, all at the same time.
#[test]
fn four_who_trade_at_random() {
    let (mut done, mut cuts) = (0, 0);
    for seed in 0..150 {
        let mut n = Net::new(1000 + seed, 4);
        let mut rng = geom::Rng::new(seed);
        let before = n.sum();
        for _ in 0..160 {
            let (i, k) = (rng.below(4), rng.below(4));
            let some = |rng: &mut geom::Rng| -> Vec<usize> {
                (0..rng.below(6)).map(|_| rng.below(24)).collect()
            };
            match rng.below(16) {
                0 => n.ask(i, k, None),
                1 => {
                    let gift = (some(&mut rng), rng.below(200) as u32);
                    n.ask(i, k, Some(gift));
                }
                2..=4 => n.say(
                    i,
                    ClientMsg::TradeAnswer {
                        yes: rng.below(5) > 0,
                    },
                ),
                5 | 6 => {
                    let all = some(&mut rng);
                    n.offer(i, &all, rng.below(300) as u32);
                }
                7..=12 => {
                    n.agree(i);
                    if n.view(i).is_some() {
                        n.agree(k);
                    }
                }
                13 if rng.below(3) == 0 => n.say(i, ClientMsg::TradeStop),
                14 if rng.below(3) == 0 => {
                    let cut = if rng.below(2) == 0 {
                        Cut::Kill(i)
                    } else {
                        Cut::Line(i)
                    };
                    n.fuse = Some((rng.below(12), cut));
                    cuts += 1;
                }
                15 => {
                    // Whoever is not there comes back.
                    if n.world.is_none() {
                        n.host = rng.below(4);
                        let host = n.host;
                        n.start(host);
                    }
                    for i in 0..4 {
                        n.start(i);
                    }
                }
                _ => n.wait(rng.range(0.1, 1.4)),
            }
            // (Not always all of it at once.)
            for _ in 0..rng.below(12) {
                n.hears(rng.below(4));
            }
        }
        n.fuse = None;
        n.settle();
        // They all meet once more, in the world of each of them.
        for host in 0..4 {
            for i in 0..4 {
                n.quit(i);
            }
            (n.world, n.host) = (None, host);
            n.start(host);
            for i in 0..4 {
                n.start(i);
            }
            n.settle();
        }
        assert_eq!(n.open_deals(), 0, "seed {seed}");
        assert_eq!(n.sum(), before, "seed {seed}");
        let all: usize = (0..4).map(|i| n.save(i).dealt.len()).sum();
        done += all / 2;
    }
    println!("{done} trades, {cuts} cuts");
    assert!(done > 150 && cuts > 150, "{done} {cuts}");
}

/// Wherever the two are, and whatever goes on around them; only whoever goes down is out of it.
#[test]
fn far_apart_and_in_the_middle_of_a_fight() {
    let mut n = Net::new(8, 3);
    let before = n.sum();
    let id = n.id(2).unwrap();
    n.world.as_mut().unwrap().open_ways(&[(3, 1), (2, 1)]);
    n.ask(1, 2, None);
    n.settle();
    n.say(2, ClientMsg::TradeAnswer { yes: true });
    n.settle();
    n.offer(1, &[0], 7);
    n.say(2, ClientMsg::Travel { area: 3, way: 0 });
    n.settle();
    let at = |n: &Net| {
        let mut all = n.world.as_ref().unwrap().players();
        all.find(|p| p.id == id).map(|p| p.area)
    };
    assert_eq!(at(&n), Some(3));
    n.say(1, ClientMsg::Hurt { amount: 9 });
    n.settle();
    n.wait(1.2);
    n.agree(1);
    n.agree(2);
    n.settle();
    assert!(n.view(1).is_none() && n.sum() == before);
    assert_eq!(n.save(1).dealt.len(), 1);
    n.ask(1, 2, None);
    n.settle();
    n.say(2, ClientMsg::TradeAnswer { yes: true });
    n.settle();
    n.offer(2, &[0], 7);
    n.say(2, ClientMsg::Downed);
    n.settle();
    assert!(n.view(1).is_none() && n.view(2).is_none());
    // And nobody waits for ever for an answer.
    n.ask(0, 1, None);
    n.settle();
    assert!(n.view(1).is_some());
    n.wait(31.0);
    assert!(n.view(0).is_none() && n.view(1).is_none());
    assert_eq!(n.sum(), before);
}
