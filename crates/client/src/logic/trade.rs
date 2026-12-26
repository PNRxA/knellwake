//! What our own side of a trade decides without the engine. The rest of it is `knell_sim::trade` (docs/NETWORK.md, "Trading").

use knell_protocol::{DealId, Item, Laid, TradeEnd, TradeStage, TradeView};
use knell_sim::{Deal, Hero, Save};

/// Which places of the bag lie on the table. Two things that are quite the same are two things.
pub fn placed(pack: &[Item], laid: &Laid) -> Vec<bool> {
    let mut left: Vec<&Item> = laid.items.iter().collect();
    let mut on = |i: &Item| {
        let k = left.iter().position(|l| *l == i);
        k.map(|k| left.swap_remove(k)).is_some()
    };
    pack.iter().map(&mut on).collect()
}

/// Our side with this place of the bag laid out, or taken back.
pub fn turned(hero: &Hero, i: usize) -> Laid {
    let mut on = placed(&hero.save.pack, hero.laid());
    if let Some(o) = on.get_mut(i) {
        *o = !*o;
    }
    let all: Vec<usize> = (0..on.len()).filter(|i| on[*i]).collect();
    hero.lay(&all, hero.laid().gold)
}

/// Our side with so much gold: never more than there is.
pub fn with_gold(hero: &Hero, gold: u32) -> Laid {
    Laid {
        items: hero.laid().items.clone(),
        gold: hero.lay(&[], gold).gold,
    }
}

/// What typing does to the gold. (Numbers that are too large stay what they were.)
pub fn typed(gold: u32, all: &[char]) -> u32 {
    all.iter().fold(gold, |g, c| match c {
        '\u{8}' => g / 10,
        c => {
            let more = |d| g.checked_mul(10).and_then(|g| g.checked_add(d));
            c.to_digit(10).and_then(more).unwrap_or(g)
        }
    })
}

/// How many places are missing in the bag of whoever gets `gets` and gives `gives`.
pub fn lacks(room: usize, gives: &Laid, gets: &Laid) -> usize {
    gets.items.len().saturating_sub(room + gives.items.len())
}

/// Something in the offer has become different since we looked: whose side it was. It takes back both words.
pub fn changed(before: &TradeView, now: &TradeView) -> Option<bool> {
    let open = |t: &TradeView| t.stage == TradeStage::Open;
    if !open(before) || !open(now) || before.with != now.with {
        return None;
    }
    if before.theirs.laid != now.theirs.laid {
        return Some(true);
    }
    (before.mine.laid != now.mine.laid && (before.mine.ok || before.theirs.ok)).then_some(false)
}

/// How it stands now, in words, and whether something is in the way. `new`: something was changed lately, and whether by them.
pub fn stands(t: &TradeView, who: &str, room: usize, new: Option<bool>) -> Option<(String, bool)> {
    if t.stage != TradeStage::Open {
        return None;
    }
    let (mine, theirs) = (&t.mine, &t.theirs);
    if mine.full {
        let n = lacks(room, &mine.laid, &theirs.laid).max(1);
        let things = if n == 1 { "thing" } else { "things" };
        let s = format!("No room in your bag for {n} more {things}.");
        return Some((s, true));
    }
    if theirs.full {
        return Some((format!("{who} has no room for all of this."), true));
    }
    // (Whose word stands is said first of all: a change that was before it is over.)
    match (mine.ok, theirs.ok, new) {
        (true, _, _) => Some((format!("Waiting for {who}."), false)),
        (_, true, _) => Some((format!("{who} waits for your word."), false)),
        (_, _, Some(true)) => {
            let s = format!("{who} has changed the offer. Nobody has agreed to it yet.");
            Some((s, true))
        }
        (_, _, Some(false)) => {
            let s = "You have changed the offer. Nobody has agreed to it yet.";
            Some((s.into(), true))
        }
        _ => None,
    }
}

/// How trades have ended that were put aside before: with whom, and what we have got (`None`: ours came back).
pub fn ended(before: &[Deal], save: &Save) -> Vec<(String, Option<Laid>)> {
    let over = |d: &&Deal| !save.deals.iter().any(|x| x.id == d.id);
    let counts = |id: DealId| save.dealt.contains(&id);
    let how = |d: &Deal| (d.with.clone(), counts(d.id).then(|| d.gets.clone()));
    before.iter().filter(over).map(how).collect()
}

/// "3 things and 50 gold", or the thing itself.
pub fn sum(laid: &Laid, name: impl Fn(&Item) -> String) -> String {
    let things = match laid.items.iter().as_slice() {
        [] => String::new(),
        [one] => name(one),
        all => format!("{} things", all.len()),
    };
    match (things.is_empty(), laid.gold) {
        (true, 0) => "nothing".into(),
        (false, 0) => things,
        (true, g) => format!("{g} gold"),
        (false, g) => format!("{things} and {g} gold"),
    }
}

pub fn why(end: TradeEnd, who: &str) -> Option<String> {
    Some(match end {
        // (That is said when the things are there.)
        TradeEnd::Done => return None,
        TradeEnd::Stopped => format!("The trade with {who} is off"),
        TradeEnd::Refused => format!("{who} does not want to trade now"),
        TradeEnd::Busy => format!("{who} is trading with somebody else"),
        TradeEnd::Left => format!("{who} has left: the trade is off"),
        TradeEnd::Down => "Somebody has gone down: the trade is off".into(),
        TradeEnd::Late => format!("{who} did not answer"),
        TradeEnd::Unable => "The trade was not possible. Everybody keeps what they had".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_protocol::{List, PlayerId, TradeSide};
    use knell_sim::Content;

    fn item(base: u8, level: u8) -> Item {
        Item {
            base,
            level,
            rarity: 1,
            affixes: List::default(),
            relic: 0,
        }
    }

    fn hero(pack: Vec<Item>, gold: u32) -> Hero {
        let c = Content::game().unwrap();
        let mut save = Save {
            pack,
            gold,
            ..Save::default()
        };
        save.sheet.level = 1;
        Hero::new(c, save, 1)
    }

    #[test]
    fn two_of_a_kind_are_two() {
        let pack = vec![item(1, 1), item(2, 1), item(1, 1)];
        let mut h = hero(pack, 70);
        assert_eq!(placed(&h.save.pack, h.laid()), [false; 3]);
        let one = turned(&h, 2);
        assert_eq!(one.items.len(), 1);
        h.offer(one);
        // (Which of two equal things it is nobody can tell.)
        assert_eq!(placed(&h.save.pack, h.laid()), [true, false, false]);
        let both = turned(&h, 2);
        h.offer(both);
        assert_eq!(placed(&h.save.pack, h.laid()), [true, false, true]);
        let less = turned(&h, 0);
        h.offer(less);
        assert_eq!(h.laid().items.len(), 1);
        // Gold does not disturb the things, and is never more than there is.
        let much = with_gold(&h, 500);
        assert_eq!((much.items.len(), much.gold), (1, 70));
        h.offer(much);
        assert_eq!(turned(&h, 1).gold, 70);
    }

    #[test]
    fn gold_is_typed() {
        assert_eq!(typed(0, &['1', '2', 'x', '5']), 125);
        assert_eq!(typed(125, &['\u{8}', '\u{8}']), 1);
        assert_eq!(typed(u32::MAX / 2, &['9']), u32::MAX / 2);
    }

    fn view(mine: u32, theirs: u32, ok: bool) -> TradeView {
        let side = |gold| TradeSide {
            laid: Laid {
                items: List::default(),
                gold,
            },
            ok,
            full: false,
        };
        TradeView {
            with: PlayerId(2),
            stage: TradeStage::Open,
            turn: 1,
            mine: side(mine),
            theirs: side(theirs),
            wait: 0,
        }
    }

    #[test]
    fn a_change_of_the_offer_is_noticed() {
        assert_eq!(changed(&view(1, 5, true), &view(1, 4, false)), Some(true));
        assert_eq!(changed(&view(1, 5, true), &view(2, 5, false)), Some(false));
        assert_eq!(changed(&view(1, 5, false), &view(2, 5, false)), None);
        assert_eq!(changed(&view(1, 5, true), &view(1, 5, true)), None);
    }

    #[test]
    fn what_is_said_is_always_how_it_stands() {
        for (mine, theirs, new) in [(false, true), (true, false), (true, true), (false, false)]
            .into_iter()
            .flat_map(|(a, b)| [None, Some(true), Some(false)].map(|n| (a, b, n)))
        {
            let mut t = view(1, 5, false);
            (t.mine.ok, t.theirs.ok) = (mine, theirs);
            let s = stands(&t, "Bryn", 3, new).map_or(String::new(), |s| s.0);
            let nobody = s.contains("Nobody has agreed");
            assert_eq!(nobody, !mine && !theirs && new.is_some(), "{s}");
            assert_eq!(s.contains("waits for your word"), theirs && !mine, "{s}");
            assert_eq!(s.contains("Waiting for"), mine, "{s}");
        }
        let mut t = view(1, 5, false);
        t.mine.full = true;
        assert!(stands(&t, "Bryn", 0, None).unwrap().1);
    }

    #[test]
    fn room_is_counted_with_what_goes() {
        let of = |n: u8| Laid {
            items: (0..n).map(|i| item(i, 1)).collect(),
            gold: 0,
        };
        assert_eq!(lacks(0, &of(0), &of(2)), 2);
        assert_eq!(lacks(1, &of(1), &of(2)), 0);
        let name = |i: &Item| format!("thing {}", i.base);
        assert_eq!(sum(&of(1), name), "thing 0");
        assert_eq!(sum(&Laid { gold: 5, ..of(3) }, name), "3 things and 5 gold");
        assert_eq!(sum(&of(0), name), "nothing");
    }
}
