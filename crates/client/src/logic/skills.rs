//! What the window says about a skill: its numbers, and whether something in the tree or on a thing means it. Only words; what
//! is drawn is in `game/skills.rs`.

use knell_sim::{AttackDef, Content, Effect, Idle, Save, Strike};

/// One line: what it is, and how much.
pub type Line = (&'static str, String);

fn secs(s: f32) -> String {
    let t = (s * 10.0).round() / 10.0;
    if (t - t.round()).abs() < 0.05 {
        format!("{t:.0} s")
    } else {
        format!("{t:.1} s")
    }
}

fn metres(m: f32) -> String {
    let t = (m * 10.0).round() / 10.0;
    if (t - t.round()).abs() < 0.05 {
        format!("{t:.0} m")
    } else {
        format!("{t:.1} m")
    }
}

fn percent(p: f32) -> String {
    format!("{:.0} %", p * 100.0)
}

/// The numbers of a skill, for somebody whose blows are worth `power` and who recovers faster by this part.
pub fn numbers(d: &AttackDef, power: f32, haste: f32) -> Vec<Line> {
    let own = &d.own;
    let hits = |part: f32| format!("{:.0}", (part * power).max(1.0));
    let mut all: Vec<Line> = Vec::new();
    if d.damage > 0.0 {
        let many = match d.strike {
            Strike::Shots { count, .. } if count > 1 => format!(", {count} nails"),
            _ if own.returns => ", and once more".into(),
            _ if own.row > 1 => format!(", {} places", own.row),
            _ if own.again > 0.0 => format!(" every {}", exact(own.again)),
            _ if own.later > 0.0 => format!(", after {}", secs(own.later)),
            _ => String::new(),
        };
        let much = match own.gathers {
            Some([least, most]) => {
                format!("{} to {}", hits(d.damage * least), hits(d.damage * most))
            }
            None => hits(d.damage) + &many,
        };
        all.push(("Damage", much));
    }
    let bursts = [own.starts, own.ends, own.guards.and_then(|g| g.answers)];
    for b in bursts.into_iter().flatten() {
        let word = if own.guards.is_some_and(|g| g.answers.is_some()) {
            "Answer"
        } else {
            "Damage"
        };
        all.push((
            word,
            format!("{}, {} around", hits(b.damage), metres(b.radius)),
        ));
    }
    if let Some(g) = own.guards {
        if g.nails > 0 {
            all.push((
                "Answer",
                format!("{} nails of {}", g.nails, hits(g.nail_damage)),
            ));
        }
        if g.heals > 0.0 {
            all.push(("Heals", format!("{} for each blow", percent(g.heals))));
            let [power, left] = g.lends;
            all.push((
                "Stronger",
                format!("by {} for {}", percent(power), secs(left)),
            ));
        }
        all.push(("Stays up", secs(d.active)));
    } else if own.gathers.is_some() {
        all.push(("Hardest after", secs(d.active)));
    } else if own.again > 0.0 {
        let word = if own.held { "At most" } else { "Goes on" };
        all.push((word, secs(d.active)));
    }
    if let Some(s) = own.stands {
        if s.every > 0.0 {
            let many = if s.many > 1 {
                format!("{} candles, ", s.many)
            } else {
                String::new()
            };
            let each = format!("{many}{} every {}", hits(s.damage), exact(s.every));
            all.push(("Damage", each));
            all.push(("Reaches", metres(s.reach)));
        }
        if let Some(b) = s.bursts {
            all.push((
                "Damage",
                format!("{}, {} around", hits(b.damage), metres(b.radius)),
            ));
        }
        if s.links > 0.0 {
            let much = format!("{} every half second", hits(s.links));
            all.push(("Between two", much));
        }
        if s.heals > 0.0 {
            let part = format!("{:.1} % a second", s.heals * 100.0);
            all.push(("Heals", format!("{part}, within {}", metres(s.near))));
        }
        all.push(("Stands", secs(s.secs)));
    } else if own.ribbon.is_none() && own.guards.is_none() {
        let far = match d.strike {
            Strike::Ring { radius, .. } => metres(radius) + " around you",
            Strike::Blast { radius, .. } if own.row > 1 => metres(radius) + " each",
            Strike::Blast { radius, .. } => metres(radius) + " around",
            Strike::Arc { reach, .. } => metres(reach) + " ahead",
            _ => metres(d.reach()),
        };
        all.push(("Reaches", far));
    }
    if let Some(r) = own.ribbon {
        if let Some(t) = r.trips {
            all.push((
                "Damage",
                format!("{} every {}", hits(t.damage), secs(t.every)),
            ));
        }
        if let Some(t) = r.ties {
            all.push(("The others get", percent(t.part)));
        }
        if r.keeps > 0.0 {
            all.push(("Keeps", percent(r.keeps)));
        }
        let least = if r.most > r.least {
            format!("{} to {}", hits(r.least), hits(r.most))
        } else {
            hits(r.least)
        };
        all.push((
            "Bursts with",
            format!("{least}, {} around", metres(r.radius)),
        ));
        all.push(("Stays", secs(r.secs)));
    }
    if let Some(l) = d.leaves {
        let much = format!("{} every half second", hits(l.damage));
        all.push(("Burns", format!("{much}, for {}", secs(l.secs))));
    }
    if d.charges > 0 {
        all.push((
            "Uses",
            format!("{} before it has to recover", d.charges + 1),
        ));
    }
    let wait = d.cooldown * (1.0 - haste);
    let idle = own.guards.filter(|g| g.idle < 1.0);
    let wait = match idle {
        Some(g) => format!(
            "{}, or {} if it caught nothing",
            secs(wait),
            secs(wait * g.idle)
        ),
        None => secs(wait),
    };
    all.push(("Recovers in", wait));
    all
}

/// Small times to the hundredth.
fn exact(s: f32) -> String {
    let s = format!("{s:.2}");
    format!("{} s", s.trim_end_matches('0').trim_end_matches('.'))
}

/// Said beside what is only about skills that are in no slot just now.
pub fn idle(c: &Content, save: &Save, effects: &[Effect]) -> Option<String> {
    Some(match knell_sim::idle(c, save, effects)? {
        Idle::Skill(s) => {
            let name = c.hero.skill(s)?.name();
            format!("You do not use {name} now: it is in no slot.")
        }
        Idle::Partner => "It needs one of the first and one of the others in your slots.".into(),
    })
}

/// The same for a thing.
pub fn idle_thing(c: &Content, save: &Save, item: &knell_protocol::Item) -> Option<String> {
    let relic = c.loot.relics.iter();
    let relic = relic.filter(|r| item.relic != 0 && r.id == item.relic);
    let base = c.loot.bases.iter().filter(|b| b.id == item.base);
    let mut all = relic
        .map(|r| &r.effects)
        .chain(base.map(|b| &b.effects))
        .filter(|e| !e.is_empty());
    all.find_map(|e| idle(c, save, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skill_and_variant_has_numbers_and_a_wait() {
        let c = Content::game().unwrap();
        for s in &c.hero.pool {
            for way in 0..=3 {
                let all = numbers(s.with(way), 40.0, 0.0);
                println!("{} {way}: {all:?}", s.name());
                assert!((2..=6).contains(&all.len()), "{} {way}: {all:?}", s.name());
                assert!(all.iter().any(|l| l.0 == "Recovers in"));
                let much = ["Damage", "Answer", "Heals", "The others get", "Bursts with"];
                assert!(all.iter().any(|l| much.contains(&l.0)), "{all:?}");
                // No two lines say the same, and none is a number without a meaning.
                assert!(all.iter().all(|l| !l.1.contains("NaN") && !l.1.is_empty()));
            }
        }
        // With all that the tree adds there is still room for it.
        let mut save = Save::default();
        save.sheet.level = 40;
        save.learned = c.growth.tree.iter().map(|n| n.id).collect();
        for (id, way) in save.known(&c) {
            let all = numbers(&knell_sim::forged(&c, &save, id, way).unwrap(), 40.0, 0.0);
            assert!(all.len() <= 7, "{id}/{way}: {all:?}");
        }
        let usual = c.hero.skill(1).unwrap().with(0);
        assert_eq!(numbers(usual, 100.0, 0.0)[0], ("Damage", "190".into()));
        let fast = numbers(usual, 100.0, 0.25);
        assert_eq!(fast.last().unwrap().1, "4.5 s");
    }

    #[test]
    fn what_means_a_skill_in_no_slot_says_so() {
        let c = Content::game().unwrap();
        let mut save = Save::default();
        save.sheet.level = 20;
        save.skills.slots = [1, 2, 3, 4];
        let node = |k: &str| &c.growth.tree.iter().find(|n| n.key == k).unwrap().effects;
        for k in [
            "long_stride",
            "briar_nails",
            "thorn_bed",
            "second_swath",
            "ground_edge",
        ] {
            assert_eq!(idle(&c, &save, node(k)), None, "{k}");
        }
        save.skills.slots = [5, 6, 7, 8];
        for k in ["long_stride", "briar_nails", "thorn_bed", "second_swath"] {
            assert!(idle(&c, &save, node(k)).is_some(), "{k}");
        }
        // The chain, the bowl and what is about every skill always work.
        for k in [
            "ground_edge",
            "second_helping",
            "eighth_cup",
            "grave_seed",
            "quickening",
        ] {
            assert_eq!(idle(&c, &save, node(k)), None, "{k}");
        }
        // The same for the newer ones, and for what needs one of each kind.
        for k in ["wide_linen", "sowers_walk", "last_knock"] {
            assert_eq!(idle(&c, &save, node(k)), None, "{k}");
        }
        assert!(idle(&c, &save, node("pulled_bow")).is_some());
        assert!(idle(&c, &save, node("mixed_company")).is_some());
        assert_eq!(idle(&c, &save, node("four_courses")), None);
        save.skills.slots = [5, 2, 7, 8];
        assert_eq!(idle(&c, &save, node("mixed_company")), None);
        save.skills.slots = [5, 6, 7, 8];
        let s = idle(&c, &save, node("long_stride")).unwrap();
        assert!(s.contains("Warden's Leap"), "{s}");
    }
}
