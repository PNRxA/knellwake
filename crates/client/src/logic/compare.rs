//! Two things side by side: for both the same lines in the same order, and what would change.

use knell_sim::Stat;
use knell_sim::loot::Described;

use super::bag;

/// One value of both. What a thing does not have is 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub stat: Stat,
    pub new: i32,
    pub worn: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Better,
    Worse,
    Same,
}

impl Line {
    /// Whether it gets better, and by how much, with its sign: so it can be read without colours.
    pub fn change(&self) -> (Way, String) {
        let by = self.new - self.worn;
        let way = match by {
            0 => return (Way::Same, "=".into()),
            // (More is better with every one of them: cooldowns count how much shorter they are.)
            1.. => Way::Better,
            _ => Way::Worse,
        };
        (way, format!("{by:+}{}", unit(self.stat)))
    }
}

fn unit(s: Stat) -> &'static str {
    if bag::stat_name(s).1 { "%" } else { "" }
}

/// "12%", or a dash for what is not there.
pub fn value(s: Stat, v: i32) -> String {
    match v {
        0 => "–".into(),
        v => format!("{v}{}", unit(s)),
    }
}

pub fn name(s: Stat) -> &'static str {
    match s {
        // (As in the line about oneself: there is little room.)
        Stat::Crit => "critical",
        s => bag::stat_name(s).0,
    }
}

/// Every value that one of the two has, always in the same order, whatever is looked at.
pub fn lines(new: &Described, worn: Option<&Described>) -> Vec<Line> {
    let of = |d: Option<&Described>, s: Stat| -> i32 {
        let all = d.iter().flat_map(|d| &d.stats).filter(|x| x.0 == s);
        all.map(|x| x.1).sum::<f32>().round() as i32
    };
    let both = new
        .stats
        .iter()
        .chain(worn.iter().flat_map(|d| &d.stats))
        .map(|s| s.0);
    let mut stats: Vec<Stat> = both.collect();
    stats.sort_unstable();
    stats.dedup();
    let line = |stat| Line {
        stat,
        new: of(Some(new), stat),
        worn: of(worn, stat),
    };
    stats.into_iter().map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::Slot;

    fn thing(stats: &[(Stat, f32)]) -> Described {
        Described {
            name: "A thing".into(),
            slot: Slot::Gloves,
            text: None,
            twin: None,
            stats: stats.to_vec(),
        }
    }

    #[test]
    fn both_have_the_same_lines_in_the_same_order() {
        let a = thing(&[(Stat::Crit, 4.0), (Stat::Power, 6.0), (Stat::Power, 2.0)]);
        let b = thing(&[(Stat::Guard, 3.0), (Stat::Crit, 5.0)]);
        let all = lines(&a, Some(&b));
        let of = |l: &Line| (l.stat, l.new, l.worn);
        let want = [(Stat::Power, 8, 0), (Stat::Guard, 0, 3), (Stat::Crit, 4, 5)];
        assert_eq!(all.iter().map(of).collect::<Vec<_>>(), want);
        // The other way round they are the same lines, and every change turns.
        let back = lines(&b, Some(&a));
        for (x, y) in all.iter().zip(&back) {
            assert_eq!((x.stat, x.new, x.worn), (y.stat, y.worn, y.new));
            assert_ne!(x.change().0, y.change().0);
        }
    }

    #[test]
    fn a_change_can_be_read_without_colours() {
        let l = |stat, new, worn| Line { stat, new, worn }.change();
        assert_eq!(l(Stat::Power, 8, 5), (Way::Better, "+3".into()));
        assert_eq!(l(Stat::Guard, 2, 5), (Way::Worse, "-3%".into()));
        assert_eq!(l(Stat::Speed, 5, 5), (Way::Same, "=".into()));
        assert_eq!(value(Stat::Guard, 0), "–");
        assert_eq!(value(Stat::Guard, 12), "12%");
    }

    #[test]
    fn with_nothing_worn_all_of_it_is_gained() {
        let a = thing(&[(Stat::Power, 6.0), (Stat::Leech, 1.0)]);
        let all = lines(&a, None);
        assert!(
            all.iter()
                .all(|l| l.worn == 0 && l.change().0 == Way::Better)
        );
        assert_eq!(all.len(), 2);
    }
}
