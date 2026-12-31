//! Things side by side: the card of what is looked at, and beside it the card of what is worn in its place. Both have the same lines at
//! the same height. Used wherever one looks at a thing: bag, stash, smith, trade, and before something that lies on the ground.

use knell_protocol::Item;
use knell_sim::loot::describe;
use knell_sim::{Content, Hero};

use super::menus::rarity_color;
use super::ui::Pen;
use crate::logic::bag;
use crate::logic::compare::{self, Way};
use crate::view::hud::{BONE, BRASS, DIM, EDGE, Face, GOLD, GREEN, HOT, INK, PALE};

/// What the thing is held against.
pub enum Beside<'a> {
    /// What is worn in its place, if anything is.
    Worn(Option<&'a Item>),
    /// It is itself what is worn.
    Itself,
}

pub struct Look<'a> {
    pub item: &'a Item,
    pub beside: Beside<'a>,
    /// Where it is: "In the bag".
    pub says: &'a str,
    /// A line below it, such as its price.
    pub foot: Option<(String, u32)>,
}

/// What is worn where this would go.
pub fn worn_instead(c: &Content, hero: &Hero, item: &Item) -> Option<Item> {
    bag::worn(c, hero, describe(&c.loot, item)?.slot)
}

/// How wide a text is.
type Wide<'a> = &'a dyn Fn(Face, &str) -> f32;

/// One thing to draw, from the upper left corner of the first card.
#[derive(Debug, Clone, PartialEq)]
pub enum Put {
    Text(Face, f32, f32, String, u32),
    /// x, y, wide, high
    Fill([f32; 4], u32),
    /// Better: an arrow up. Worse: one down.
    Arrow(f32, f32, bool),
}

/// Both cards, laid out.
pub struct Laid {
    pub puts: Vec<Put>,
    /// x and width of each card.
    pub cards: Vec<(f32, f32)>,
    pub high: f32,
}

/// How close together the lines are.
#[derive(Clone, Copy)]
struct Letters {
    head: (Face, f32),
    body: (Face, f32),
    /// Without what a relic does and without saying everything twice. (Only where there is no room at all: its name says which it is,
    /// and what the values are stands in the first card, on the same lines.)
    brief: bool,
}

const LARGE: Letters = Letters {
    head: (Face::Head, 15.0),
    body: (Face::Head, 15.0),
    brief: false,
};
const PLAIN: Letters = Letters {
    head: (Face::Head, 14.0),
    body: (Face::Small, 11.0),
    brief: false,
};
const CLOSE: Letters = Letters {
    head: (Face::Small, 10.0),
    body: (Face::Small, 9.0),
    brief: false,
};
const BRIEF: Letters = Letters {
    head: (Face::Small, 9.0),
    brief: true,
    ..CLOSE
};

/// Lines no wider than `w`.
pub fn wrapped(wide: Wide, face: Face, s: &str, w: f32) -> Vec<String> {
    let mut all = vec![String::new()];
    for word in s.split(' ') {
        let last = all.last_mut().expect("never empty");
        let more = if last.is_empty() {
            word.to_owned()
        } else {
            format!("{last} {word}")
        };
        if last.is_empty() || wide(face, &more) <= w {
            *last = more;
        } else {
            all.push(word.to_owned());
        }
    }
    all
}

/// From one card to the other, and from the edge of a card to what stands in it.
const GAP: f32 = 4.0;
const EDGES: f32 = 7.0;

fn lay(wide: Wide, c: &Content, l: &Look, w: f32, t: Letters) -> Laid {
    let two = matches!(l.beside, Beside::Worn(_));
    // (The first has the differences in it, too.)
    let part = match (two, t.brief) {
        (false, _) => 1.0,
        (_, false) => 0.57,
        _ => 0.6,
    };
    let first = if two { ((w - GAP) * part).round() } else { w };
    let mut cards = vec![(0.0, first)];
    if two {
        cards.push((first + GAP, w - GAP - first));
    }
    let edges = if t.brief { 4.0 } else { EDGES };
    // (Between name, values and price, and below all of it.)
    let [above, under, before, end] = if t.brief {
        [2.0, 1.0, 1.0, 3.0]
    } else {
        [5.0, 3.0, 3.0, 7.0]
    };
    let mut puts = Vec::new();
    let (small, body, step) = (Face::Small, t.body.0, t.body.1);
    let worn = match l.beside {
        Beside::Worn(i) => i,
        Beside::Itself => None,
    };
    let known = describe(&c.loot, l.item);
    let old = worn.and_then(|i| describe(&c.loot, i));

    // Whose it is. What is worn has a mark of its own.
    puts.push(Put::Text(small, edges, 12.0, l.says.into(), DIM));
    let (x, cw) = cards[cards.len() - 1];
    // (Not only "Worn": the plainest quality is called that.)
    let word = "Worn now";
    let ww = wide(small, word);
    puts.push(Put::Fill([x + cw - ww - 11.0, 4.0, ww + 8.0, 11.0], GOLD));
    puts.push(Put::Text(small, x + cw - ww - 7.0, 12.0, word.into(), INK));
    let mut y = if t.brief { 12.0 } else { 13.0 };

    // Name and kind: as many lines in the one as in the other.
    let row =
        |puts: &mut Vec<Put>, y: &mut f32, (face, step): (Face, f32), says: [(String, u32); 2]| {
            let mut most = 0;
            for ((x, cw), (s, color)) in cards.iter().zip(says) {
                let all = wrapped(wide, face, &s, cw - 2.0 * edges);
                most = most.max(all.len());
                for (i, s) in all.into_iter().enumerate() {
                    puts.push(Put::Text(
                        face,
                        x + edges,
                        *y + step * (i + 1) as f32,
                        s,
                        color,
                    ));
                }
            }
            *y += step * most as f32;
        };
    let Some(d) = known else {
        let s = "From another version of the game".to_owned();
        row(&mut puts, &mut y, t.body, [(s, DIM), (String::new(), DIM)]);
        let high = y + 8.0;
        return Laid { puts, cards, high };
    };
    let rarity = |i: &Item| {
        let r = c.loot.rarities.get(usize::from(i.rarity));
        r.map_or("", |r| r.name.as_str())
    };
    let slot = bag::slot_name(d.slot).to_lowercase();
    let kind = |i: &Item| match t.brief {
        true => format!("Level {}", i.level),
        false => format!("{} {slot}, level {}", rarity(i), i.level),
    };
    let (its, that) = match (worn, &old) {
        (Some(i), Some(o)) => ((o.name.clone(), rarity_color(i.rarity)), (kind(i), DIM)),
        _ => (
            ("Nothing".to_owned(), DIM),
            (format!("No {slot} worn"), DIM),
        ),
    };
    let own = (d.name.clone(), rarity_color(l.item.rarity));
    row(&mut puts, &mut y, t.head, [own, its]);
    // (Kind and level on a line each, if one of the two would be broken somewhere else.)
    let says = [kind(l.item), that.0];
    let fits = |((_, cw), s): (&(f32, f32), &String)| wide(t.body.0, s) <= cw - 2.0 * edges;
    if t.brief || cards.iter().zip(&says).all(fits) {
        row(&mut puts, &mut y, t.body, says.map(|s| (s, DIM)));
    } else {
        let [a, b] = says.map(|s| match s.split_once(", ") {
            Some((kind, level)) => [kind.to_owned(), level.to_owned()],
            None => [s, String::new()],
        });
        let ([a0, a1], [b0, b1]) = (a, b);
        row(&mut puts, &mut y, t.body, [(a0, DIM), (b0, DIM)]);
        row(&mut puts, &mut y, t.body, [(a1, DIM), (b1, DIM)]);
    }
    y += above;
    for (x, cw) in &cards {
        puts.push(Put::Fill([x + edges, y, cw - 2.0 * edges, 1.0], BRASS));
    }
    y += under;

    // The values: figure, what it is, and in the first card what would change.
    let all = compare::lines(&d, old.as_ref());
    let most = |f: &dyn Fn(&compare::Line) -> f32| all.iter().map(f).fold(0.0, f32::max);
    let figures = most(&|n| {
        let of = |v| wide(body, &compare::value(n.stat, v));
        of(n.new).max(of(n.worn))
    });
    let changes = most(&|n| wide(body, &n.change().1)) + 8.0;
    for n in &all {
        let mut lines = 0;
        for (i, (x, cw)) in cards.iter().enumerate() {
            let v = if i == 0 { n.new } else { n.worn };
            let s = compare::value(n.stat, v);
            let (right, at) = (x + edges + figures, y + step);
            let color = if v == 0 { DIM } else { BONE };
            puts.push(Put::Text(body, right - wide(body, &s), at, s, color));
            let mut room = cw - 2.0 * edges - figures - 5.0;
            if two && i == 0 {
                room -= changes + 3.0;
                let (way, s) = n.change();
                let right = x + cw - edges;
                let color = match way {
                    Way::Better => GREEN,
                    Way::Worse => HOT,
                    Way::Same => DIM,
                };
                let left = right - wide(body, &s);
                puts.push(Put::Text(body, left, at, s, color));
                if way != Way::Same {
                    puts.push(Put::Arrow(left - 7.0, at - 5.0, way == Way::Better));
                }
            }
            if t.brief && i > 0 {
                continue;
            }
            let says = wrapped(wide, body, compare::name(n.stat), room);
            lines = lines.max(says.len());
            let color = if v == 0 { DIM } else { PALE };
            for (k, s) in says.into_iter().enumerate() {
                puts.push(Put::Text(body, right + 5.0, at + step * k as f32, s, color));
            }
        }
        y += step * lines as f32;
    }

    // What it does besides.
    let texts = [
        (d.text, rarity_color(l.item.rarity)),
        (
            old.and_then(|o| o.text),
            worn.map_or(DIM, |i| rarity_color(i.rarity)),
        ),
    ];
    if !t.brief && texts.iter().any(|t| t.0.is_some()) {
        y += 4.0;
        let says = texts.map(|(s, c)| (s.unwrap_or_default(), c));
        row(&mut puts, &mut y, t.body, says);
    }
    if let Some((s, color)) = &l.foot {
        y += before;
        row(
            &mut puts,
            &mut y,
            t.body,
            [(s.clone(), *color), (String::new(), DIM)],
        );
    }
    Laid {
        puts,
        cards,
        high: y + end,
    }
}

/// The largest letters for which there is room.
pub fn fitting(wide: Wide, c: &Content, l: &Look, (w, high): (f32, f32), far: bool) -> Laid {
    let large = (far && w >= 300.0).then_some(LARGE);
    let mut all = large
        .into_iter()
        .chain([PLAIN, CLOSE])
        .map(|t| lay(wide, c, l, w, t));
    all.find(|a| a.high <= high)
        .unwrap_or_else(|| lay(wide, c, l, w, BRIEF))
}

/// Draws them; `whole`: each card as high as the place there is.
pub fn draw(p: &mut Pen, c: &Content, l: &Look, [x, y, w, high]: [f32; 4], whole: bool) {
    let far = p.w >= 900.0;
    let all = fitting(&|f, s| p.width(f, s), c, l, (w, high), far);
    let tall = if whole { high } else { all.high };
    let last = all.cards.len() - 1;
    for (i, (cx, cw)) in all.cards.iter().enumerate() {
        p.plate(x + cx, y, *cw, tall, if i == last { BRASS } else { EDGE });
    }
    for put in all.puts {
        match put {
            Put::Text(f, tx, ty, s, c) => p.text(f, x + tx, y + ty, &s, c),
            Put::Fill([fx, fy, w, h], c) => p.fill((x + fx).round(), y + fy, w, h, c, 1.0),
            Put::Arrow(ax, ay, up) => {
                let (ax, ay) = ((x + ax).round(), (y + ay).round());
                for i in 0..3 {
                    let k = if up { i } else { 2 - i } as f32;
                    let c = if up { GREEN } else { HOT };
                    p.fill(ax + 2.0 - k, ay + i as f32, 1.0 + 2.0 * k, 1.0, c, 1.0);
                }
            }
        }
    }
}

/// Before something that lies there: at the right, below the small map, so that the warden is not covered.
pub fn on_the_ground(w: f32, h: f32) -> [f32; 4] {
    let wide = if w < 600.0 { 206.0 } else { 244.0 };
    [w - wide - 8.0, 90.0, wide, h - 90.0 - 34.0]
}

#[cfg(test)]
mod tests {
    use super::super::menus::tests::{letters, things};
    use super::super::menus::{bag_plan, smith_plan, store_plan, trade_plan};
    use super::*;

    /// Where cards stand in each size of the window: what for, how wide, how high, seen from afar.
    fn places() -> Vec<(String, f32, f32, bool)> {
        let mut all = Vec::new();
        for (w, h) in [
            (480.0, 270.0),
            // 1280 x 720 with the largest letters it allows, and 1920 x 1080 with the usual ones
            (640.0, 360.0),
            (800.0, 450.0),
            (960.0, 540.0),
        ] {
            let of = |what: &str, r: [f32; 4]| (format!("{what} at {w}"), r[2], r[3], w >= 900.0);
            all.push(of("bag", bag_plan(w, h).cards));
            all.push(of("stash", store_plan(w, h).cards));
            all.push(of("smith", smith_plan(w, h).cards));
            all.push(of("trade", trade_plan(w, h).cards(true)));
            all.push(of("ground", on_the_ground(w, h)));
        }
        all
    }

    #[test]
    fn everything_has_room_beside_everything() {
        let c = Content::game().unwrap();
        let wide = letters();
        let all = things(&c);
        for (name, w, high, far) in places() {
            let mut cut = 0;
            let price = name.starts_with("stash");
            let price = price.then(|| ("Sells for 99999 gold".to_owned(), GOLD));
            for i in &all {
                let slot = describe(&c.loot, i).unwrap().slot;
                let same = |o: &&Item| describe(&c.loot, o).unwrap().slot == slot;
                // The best of them, a relic, and nothing.
                let some = all.iter().filter(same);
                let last = some.clone().next_back();
                let most = some.max_by_key(|o| o.affixes.len());
                for worn in [None, last, most] {
                    let l = Look {
                        item: i,
                        beside: Beside::Worn(worn),
                        says: "On the ground",
                        foot: price.clone(),
                    };
                    let laid = fitting(&wide, &c, &l, (w, high), far);
                    let thing = describe(&c.loot, i).unwrap().name;
                    assert!(laid.high <= high, "{name}: {thing}: {} > {high}", laid.high);
                    for p in &laid.puts {
                        let Put::Text(f, x, y, s, _) = p else {
                            continue;
                        };
                        // (Within one of the two cards, neither over its edge nor below it.)
                        let end = x + wide(*f, s);
                        let inside = |k: &(f32, f32)| *x >= k.0 + 2.0 && end <= k.0 + k.1 - 2.0;
                        assert!(
                            laid.cards.iter().any(inside),
                            "{name}: {thing}: {s:?} {x}..{end} {:?}",
                            laid.cards
                        );
                        assert!(*y <= laid.high - 2.0, "{name}: {s}");
                    }
                    let texts = [Some(i), worn].into_iter().flatten().any(|i| i.relic > 0);
                    let said: Vec<_> = laid
                        .puts
                        .iter()
                        .filter(|p| matches!(p, Put::Text(..)))
                        .collect();
                    let told = describe(&c.loot, i).unwrap().text.is_none_or(|t| {
                        let first = t.split(' ').next().unwrap().to_owned();
                        said.iter()
                            .any(|p| matches!(p, Put::Text(_, _, _, s, _) if s.starts_with(&first)))
                    });
                    cut += usize::from(texts && !told);
                }
            }
            // (Only in the smallest window may the text of a relic be left out.)
            assert!(cut == 0 || name.ends_with("480"), "{name}: {cut} cut short");
        }
    }

    #[test]
    fn the_same_value_stands_at_the_same_height_in_both() {
        let c = Content::game().unwrap();
        let wide = letters();
        let all = things(&c);
        for pair in all.windows(2) {
            let l = Look {
                item: &pair[0],
                beside: Beside::Worn(Some(&pair[1])),
                says: "In the bag",
                foot: None,
            };
            let laid = fitting(&wide, &c, &l, (240.0, 250.0), false);
            let (a, b) = (
                describe(&c.loot, &pair[0]).unwrap(),
                describe(&c.loot, &pair[1]),
            );
            for n in compare::lines(&a, b.as_ref()) {
                let first = compare::name(n.stat).split(' ').next().unwrap();
                let at: Vec<(f32, f32)> = laid
                    .puts
                    .iter()
                    .filter_map(|p| match p {
                        Put::Text(_, x, y, s, _) if s.split(' ').next() == Some(first) => {
                            Some((*x, *y))
                        }
                        _ => None,
                    })
                    .collect();
                let split = laid.cards[1].0;
                let left: Vec<_> = at.iter().filter(|p| p.0 < split).map(|p| p.1).collect();
                let right: Vec<_> = at.iter().filter(|p| p.0 >= split).map(|p| p.1).collect();
                assert!(!left.is_empty(), "{first}");
                assert!(
                    right.iter().all(|y| left.contains(y))
                        || a.text.is_some()
                        || b.as_ref().is_some_and(|b| b.text.is_some())
                );
            }
        }
    }

    #[test]
    fn what_is_worn_is_marked_and_so_is_nothing() {
        let c = Content::game().unwrap();
        let wide = letters();
        let all = things(&c);
        let has = |laid: &Laid, want: &str| {
            laid.puts
                .iter()
                .any(|p| matches!(p, Put::Text(_, _, _, s, _) if s == want))
        };
        for beside in [
            Beside::Worn(None),
            Beside::Worn(Some(&all[1])),
            Beside::Itself,
        ] {
            let none = matches!(beside, Beside::Worn(None));
            let one = matches!(beside, Beside::Itself);
            let l = Look {
                item: &all[0],
                beside,
                says: "In the bag",
                foot: None,
            };
            let laid = fitting(&wide, &c, &l, (240.0, 250.0), false);
            assert!(has(&laid, "Worn now"));
            assert_eq!(has(&laid, "Nothing"), none);
            assert_eq!(laid.cards.len(), if one { 1 } else { 2 });
            let arrows = laid
                .puts
                .iter()
                .filter(|p| matches!(p, Put::Arrow(..)))
                .count();
            assert!(!none || arrows > 0, "all of it is gained");
            assert!(!one || arrows == 0);
        }
    }
}
