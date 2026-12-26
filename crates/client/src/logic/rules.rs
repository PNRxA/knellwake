//! What the rules for selling at once say, in plain words, and what they would mean for what is carried now.

use knell_sim::{Content, Save, SellRule};

use super::bag;

/// "a", "a and b", "a, b and c"
fn listed(all: &[String], with: &str) -> String {
    match all {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} {with} {last}", most.join(", ")),
    }
}

/// "Sell gloves of quality Worn or Kept at least 5 levels below you."
pub fn told(c: &Content, r: &SellRule) -> String {
    if r.rarities.is_empty() {
        return "Sells nothing: no quality is chosen".into();
    }
    let name = |n: &u8| c.loot.rarities.get(usize::from(*n)).map(|d| d.name.clone());
    let rarities: Vec<String> = r.rarities.iter().filter_map(name).collect();
    let slots: Vec<String> = bag::SLOTS
        .into_iter()
        .filter(|s| r.slots.contains(s))
        .map(|s| match bag::slot_name(s).to_lowercase() {
            // (Gloves and boots are many already.)
            n if n.ends_with('s') => n,
            n => n + "s",
        })
        .collect();
    let what = if slots.is_empty() {
        "things".into()
    } else {
        listed(&slots, "and")
    };
    // (In capitals, and as a quality: "worn" alone would read like what one wears.)
    let mut s = format!("Sell {what} of quality {}", listed(&rarities, "or"));
    if let Some(n) = r.below {
        s += &match n {
            0 => " of your level or below".to_owned(),
            1 => " at least 1 level below you".to_owned(),
            n => format!(" at least {n} levels below you"),
        };
    }
    if r.worse {
        s += if r.below.is_some() {
            ", if no better than what you wear"
        } else {
            " no better than what you wear"
        };
    }
    s
}

/// Which things of the bag this rule means, on or off.
pub fn means(c: &Content, save: &Save, r: &SellRule) -> Vec<usize> {
    let all = save.pack.iter().enumerate();
    all.filter(|(_, i)| r.matches(c, save, i))
        .map(|(n, _)| n)
        .collect()
}

/// In, if it was out, and the other way round; in order.
pub fn turned<T: Copy + PartialEq>(all: &[T], order: &[T], one: T) -> Vec<T> {
    let on = |x: &T| all.contains(x) != (*x == one);
    order.iter().copied().filter(on).collect()
}

/// How far below one's own level, for the button that goes through them.
pub const BELOW: [Option<u8>; 6] = [None, Some(1), Some(3), Some(5), Some(8), Some(12)];

#[cfg(test)]
mod tests {
    use super::*;
    use knell_protocol::Item;
    use knell_sim::Slot;

    #[test]
    fn a_rule_reads_as_a_sentence() {
        let c = Content::game().unwrap();
        let mut r = SellRule::default();
        assert!(told(&c, &r).starts_with("Sells nothing"));
        r.rarities = vec![0];
        assert_eq!(told(&c, &r), "Sell things of quality Worn");
        r.rarities = vec![0, 1];
        r.slots = vec![Slot::Boots, Slot::Weapon, Slot::Gloves];
        assert_eq!(
            told(&c, &r),
            "Sell weapons, gloves and boots of quality Worn or Kept"
        );
        (r.below, r.worse) = (Some(5), true);
        r.slots = vec![Slot::Hood];
        let s = "Sell hoods of quality Worn or Kept at least 5 levels below you, if no better than what you wear";
        assert_eq!(told(&c, &r), s);
    }

    #[test]
    fn one_sees_what_it_would_mean_before_it_is_on() {
        let c = Content::game().unwrap();
        let mut save = Save::default();
        let item = |rarity, level| Item {
            base: 1,
            rarity,
            level,
            affixes: Default::default(),
            relic: 0,
        };
        save.pack = vec![item(0, 1), item(1, 1), item(0, 9)];
        let r = SellRule {
            rarities: vec![0],
            ..Default::default()
        };
        assert!(!r.on);
        assert_eq!(means(&c, &save, &r), [0, 2]);
        assert_eq!(turned(&[0u8, 2], &[0, 1, 2], 1), [0, 1, 2]);
        assert_eq!(turned(&[0u8, 2], &[0, 1, 2], 2), [0]);
    }
}
