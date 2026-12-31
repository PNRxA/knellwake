//! Where one stands before a way on, whether it is open, and what is missing if it is not.

use knell_sim::{Area, Content, GateDef, Mirror, V2, geom, v2};

/// Before a door, a gate or a way out.
#[derive(Debug, Clone, PartialEq)]
pub enum Way {
    /// An exit by index: a press leads on.
    On(usize),
    /// It stays shut, and this is why. The exit, if it is one.
    Shut(Option<usize>, String),
}

/// So near to it a press means it.
const REACH: f32 = 1.2;

/// What is nearest at hand. `built`: whether there is a map of that name in this game.
pub fn here(c: &Content, m: &Mirror, pos: V2, built: impl Fn(&str) -> bool) -> Option<Way> {
    let a = c.area(m.area.area)?;
    if let Some(i) = a.def.exits.iter().position(|e| e.near(pos, REACH)) {
        let e = &a.def.exits[i];
        return Some(if !built(&e.to) || c.leads(&e.to).is_none() {
            Way::Shut(Some(i), NOT_YET.into())
        } else if let Some(why) = missing(c, m, a, &e.after, v2(e.at[0], e.at[1])) {
            Way::Shut(Some(i), why)
        } else {
            Way::On(i)
        });
    }
    // (Not a sluice, and none that somebody holds shut: it opens by itself.)
    let shut = |(i, g): &(usize, &GateDef)| {
        m.area.open >> i & 1 == 0 && g.pool.is_none() && g.lever.is_none()
    };
    let mut gates = a.def.gates.iter().enumerate().filter(shut);
    gates.find_map(|(_, g)| {
        let [x0, z0, x1, z1, wide] = g.wall;
        let on = geom::on_segment(pos, v2(x0, z0), v2(x1, z1));
        if pos.dist(on) > wide / 2.0 + REACH {
            return None;
        }
        let there = g.act.is_none_or(|act| c.released(act));
        let why = missing(c, m, a, &g.after, on).filter(|_| there);
        Some(Way::Shut(None, why.unwrap_or(NOT_YET.into())))
    })
}

const NOT_YET: &str = "The way on is not open yet";

/// If the host says no although nothing seems to be missing.
pub const REFUSED: &str = "Shut. It can't be opened just now";

/// The first thing that is still to be done before the way at `at` opens, in one short line.
pub fn missing(c: &Content, m: &Mirror, a: &Area, after: &[String], at: V2) -> Option<String> {
    let undone = |k: &&String| !m.all_done(c, std::slice::from_ref(*k));
    // (Some have words of their own: those say most.)
    let own = |k: &String| c.said(&format!("act{}/shut_{}_{k}", a.def.act, a.def.key));
    if let Some(s) = after.iter().filter(undone).find_map(own) {
        return Some(s.text.clone());
    }
    let k = after.iter().find(undone)?;
    if let Some(i) = a.def.event(k) {
        return Some(format!(
            "Shut. Not done yet: {}",
            c.words(&a.def.events[i].name)
        ));
    }
    let g = a.def.groups.iter().find(|g| g.key == *k)?;
    let boss = g.waves.iter().flatten().find_map(|s| {
        let d = c.foe_named(&s.foe)?;
        d.is_boss().then_some(&d.name)
    });
    if let Some(name) = boss {
        return Some(format!("Shut. Still standing: {name}"));
    }
    let to = v2(g.zone[0], g.zone[1]) - at;
    Some(if to.len() < 25.0 {
        "Shut. Its guards still stand, close by".into()
    } else {
        const WAYS: [&str; 8] = [
            "east",
            "south-east",
            "south",
            "south-west",
            "west",
            "north-west",
            "north",
            "north-east",
        ];
        let turn = to.z.atan2(to.x) / std::f32::consts::TAU * 8.0;
        let way = WAYS[turn.round().rem_euclid(8.0) as usize % 8];
        format!("Shut. Its guards still stand, to the {way}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::trial::Table;

    /// Before each door of act 1, by a new warden, alone or as a guest: it leads on, or says why not.
    #[test]
    fn whatever_is_shut_says_why() {
        let mut t = Table::new(4);
        t.join("Anna");
        t.join("Bert");
        for p in &mut t.players {
            p.passive = true;
        }
        t.run(0.3, |_| false);
        let c = t.content.clone();
        let (mut open, mut shut) = (0, vec![]);
        for p in &mut t.players {
            for a in c.areas.iter().filter(|a| a.def.act == 1) {
                let m = &mut p.mirror;
                (m.area.area, m.area.open, m.area.cleared) = (a.def.id, 0, 0);
                m.events.clear();
                m.story.clear();
                let exits = a.def.exits.iter().map(|e| (v2(e.at[0], e.at[1]), &e.after));
                let gate = |g: &GateDef| v2((g.wall[0] + g.wall[2]) / 2.0, g.wall[1] + 0.9);
                let gates = a.def.gates.iter().map(|g| (gate(g), &g.after));
                for (at, after) in exits.chain(gates) {
                    match here(&c, m, at, |_| true) {
                        Some(Way::On(_)) => {
                            assert!(after.is_empty());
                            open += 1;
                        }
                        Some(Way::Shut(_, why)) => {
                            assert!(!after.is_empty() && why != NOT_YET, "{}", a.def.key);
                            assert!((8..=52).contains(&why.len()), "{why}");
                            shut.push(why);
                        }
                        None => panic!("{}: nothing at {at:?}", a.def.key),
                    }
                }
            }
        }
        assert!(open >= 14 && shut.len() >= 18, "{open} {shut:?}");
        assert!(shut.iter().any(|s| s.contains("key")), "{shut:?}");
    }
}
