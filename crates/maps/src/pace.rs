//! Whether a map stays interesting, as far as that can be counted. Nobody but a person can tell
//! whether it is fun.

use std::collections::BTreeSet;

use knell_sim::{AreaDef, Content, GroupDef};

use crate::Fault;

/// A person needs so many times as long as a bot. (A guess, until people have played.)
pub const PERSON: f32 = 2.6;
/// Something new at least every so many seconds of a person's time.
pub const NEW: f32 = 9.0 * 60.0;
/// A fight is a big one if it is so many times the usual size.
const BIG: f32 = 1.3;

fn kinds(g: &GroupDef) -> BTreeSet<&str> {
    let all = g.waves.iter().flatten();
    all.map(|s| s.foe.as_str()).collect()
}

fn size(c: &Content, g: &GroupDef) -> f32 {
    let hp = |s: &knell_sim::Spawn| {
        let d = c.foe_index(&s.foe).map(|i| &c.foes[i]);
        d.map_or(0.0, |d| d.hp + d.armour) * s.n as f32
    };
    g.waves.iter().flatten().map(hp).sum()
}

/// `known`: kinds that players have met before this map.
pub fn variety(c: &Content, a: &AreaDef, known: &BTreeSet<String>) -> Vec<Fault> {
    let mut faults = vec![];
    let mut known = known.clone();
    for g in &a.groups {
        let new: Vec<&str> = kinds(g)
            .into_iter()
            .filter(|k| !known.contains(*k))
            .collect();
        if new.len() > 1 {
            faults.push(format!("{}: {} at once are new", g.key, new.join(" and ")));
        }
        if let Some(k) = new.iter().find(|k| !g.new.iter().any(|n| n == *k)) {
            faults.push(format!("{}: {k} is new here, and not said to be", g.key));
        }
        known.extend(new.into_iter().map(String::from));
    }
    let main: Vec<&GroupDef> = a.groups.iter().filter(|g| !g.side).collect();
    let boss = |g: &GroupDef| {
        let mut all = kinds(g).into_iter().filter_map(|k| c.foe_index(k));
        all.any(|i| c.foes[i].is_boss())
    };
    let sizes: Vec<f32> = main.iter().map(|g| size(c, g)).collect();
    let usual: Vec<f32> = main
        .iter()
        .zip(&sizes)
        .filter(|(g, _)| !boss(g))
        .map(|(_, s)| *s)
        .collect();
    let mean = usual.iter().sum::<f32>() / usual.len().max(1) as f32;
    for (i, two) in main.windows(2).enumerate() {
        if kinds(two[0]) == kinds(two[1]) && two[0].ground == two[1].ground {
            faults.push(format!(
                "{} and {}: the same enemies on the same ground",
                two[0].key, two[1].key
            ));
        }
        if sizes[i] > mean * BIG && sizes[i + 1] > mean * BIG && !boss(two[1]) {
            faults.push(format!(
                "{} and {}: two big ones in a row",
                two[0].key, two[1].key
            ));
        }
    }
    faults
}

/// `cleared`: when a bot had cleared each group, in seconds, in that order.
pub fn news(a: &AreaDef, cleared: &[(usize, f32)]) -> Vec<Fault> {
    let mut last = 0.0;
    let mut faults = vec![];
    for (i, at) in cleared {
        let Some(g) = a.groups.get(*i) else { continue };
        if (at - last) * PERSON > NEW {
            faults.push(format!(
                "nothing new for {:.0} minutes until {}",
                (at - last) * PERSON / 60.0,
                g.key
            ));
        }
        if !g.new.is_empty() {
            last = *at;
        }
    }
    faults
}
