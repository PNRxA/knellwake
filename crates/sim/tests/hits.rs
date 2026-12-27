//! How hard a single blow is: as a part of the full health of whoever has just come to that map.
//! `cargo test --release -p knell-sim --test hits -- --nocapture` shows the worst of each map,
//! `ALL=1` every attack of every enemy, `TIER=1` another night.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use knell_sim::*;

/// What an ordinary light and heavy blow may cost at most, an elite and a lesser boss, and a boss.
const LIGHT_MOST: f32 = 0.25;
const HEAVY_MOST: f32 = 0.45;
const ELITE_MOST: f32 = 0.6;
const BOSS_MOST: f32 = 0.75;
/// Elites strike so much harder, a boss for each friend.
const ELITE: f32 = 1.35;
const FRIEND: f32 = 0.15;

/// Health in blows of this level: what somebody lasts who comes there, half of them longer, and what
/// 85 of 100 have at least. (Dressed in the best of 14 finds from the level before; nothing yet on
/// the first map.)
fn wardens(c: &Arc<Content>, level: u8, finds: u32, luck: f32) -> (f32, f32) {
    let one = |seed: u64| {
        let mut rng = geom::Rng::new(seed * 31 + u64::from(level));
        let mut save = Save::default();
        save.sheet.level = level.min(c.hero.xp.most_level);
        let mut h = Hero::new(c.clone(), save, seed);
        let mut bot = Bot::new(seed);
        bot.branch = Some([Branch::Blade, Branch::Bell, Branch::Rose][seed as usize % 3]);
        let level = level.max(2) - 1;
        let find = |_| loot::roll(&c.loot, level, (0, luck), &mut rng);
        bot.tidy(c, &mut h, (0..finds).filter_map(find).collect());
        h.stats.hp / (1.0 - h.stats.guard)
    };
    let mut all: Vec<f32> = (0..101).map(one).collect();
    all.sort_by(f32::total_cmp);
    (all[50], all[15])
}

struct Blow {
    area: String,
    foe: String,
    key: String,
    heavy: bool,
    boss: bool,
    /// A boss with a bell, at the end of an act.
    great: bool,
    /// Parts of the health of an ordinary warden and of a poor one.
    part: f32,
    poor: f32,
}

/// All that can strike somebody in this area, at this tier.
fn blows(c: &Arc<Content>, a: &AreaDef, tier: usize) -> Vec<Blow> {
    let mut who: BTreeSet<usize> = BTreeSet::new();
    let events = a.events.iter().flat_map(|e| e.waves.iter().flatten());
    let groups = a.groups.iter().flat_map(|g| g.waves.iter().flatten());
    let there = groups.chain(events).map(|s| s.foe.as_str());
    let there = there.chain(a.helpers.iter().map(String::as_str));
    who.extend(there.filter_map(|k| c.foe_index(k)));
    // And whom those call.
    loop {
        let calls = who.iter().flat_map(|i| &c.foes[*i].attacks);
        let calls = calls.filter_map(|k| match k.strike {
            Strike::Call { foe, .. } => c.foes.iter().position(|f| f.id == foe.0),
            _ => None,
        });
        let more: Vec<usize> = calls.filter(|i| !who.contains(i)).collect();
        if more.is_empty() {
            break;
        }
        who.extend(more);
    }
    let t = &c.growth.tiers[tier];
    let level = a.level.saturating_add(t.levels);
    let (half, poor) = wardens(c, level, if level == 1 { 0 } else { 14 }, t.luck);
    let times = c.foe_times(level).0 * t.damage * a.danger;
    let mut all = Vec::new();
    for d in who.iter().map(|i| &c.foes[*i]) {
        let boss = d.is_boss();
        let great = d.fame.as_ref().is_some_and(|f| f.bell);
        let strikes = d
            .attacks
            .iter()
            .map(|k| (k.key.clone(), k.damage, k.windup));
        let round = d
            .orbit
            .iter()
            .map(|o| ("orbit".to_string(), o.damage, HEAVY));
        for (key, damage, windup) in strikes.chain(round).filter(|s| s.1 > 0.0) {
            all.push(Blow {
                area: a.key.clone(),
                foe: d.key.clone(),
                key,
                heavy: windup >= HEAVY,
                boss,
                great,
                part: damage * times / half,
                poor: damage * times / poor,
            });
        }
    }
    for (key, damage) in a.hazards.iter().map(|h| (h.key.clone(), h.damage)) {
        if damage > 0.0 {
            all.push(Blow {
                area: a.key.clone(),
                foe: "-".into(),
                key,
                heavy: true,
                boss: false,
                great: false,
                part: damage * times / half,
                poor: damage * times / poor,
            });
        }
    }
    all.sort_by(|a, b| b.part.total_cmp(&a.part));
    all
}

fn table(tier: usize) -> Vec<Blow> {
    let c = Content::game().unwrap();
    let areas = c.areas.iter().filter(|a| c.released(a.def.act));
    areas.flat_map(|a| blows(&c, &a.def, tier)).collect()
}

/// No enemy of the release strikes harder than people can take, and a new one cannot either: the
/// limits of each kind of blow on the first night, for somebody who is dressed like most.
#[test]
fn no_single_blow_is_too_hard() {
    let mut bad = Vec::new();
    for b in table(0) {
        let four = 1.0 + 3.0 * FRIEND;
        let (most, hardest) = match (b.boss, b.heavy) {
            (true, _) if b.great => (BOSS_MOST, b.part * four),
            (true, _) => (ELITE_MOST, b.part * four),
            (_, true) => (HEAVY_MOST, b.part),
            _ => (LIGHT_MOST, b.part),
        };
        let name = format!("{}: {} {}", b.area, b.foe, b.key);
        if hardest > most {
            bad.push(format!(
                "{name}: {:.0} % of {:.0}",
                hardest * 100.0,
                most * 100.0
            ));
        }
        if !b.boss && b.part * ELITE > ELITE_MOST {
            bad.push(format!(
                "{name}: {:.0} % from an elite",
                b.part * ELITE * 100.0
            ));
        }
        if !b.boss && b.poor * ELITE >= 1.0 {
            bad.push(format!("{name}: kills whoever is poorly dressed"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Later nights: a light blow of an ordinary enemy never kills from full health.
#[test]
fn light_blows_kill_nobody_in_any_night() {
    let mut bad = Vec::new();
    for tier in 0..Content::game().unwrap().growth.tiers.len() {
        for b in table(tier).iter().filter(|b| !b.boss && !b.heavy) {
            let part = b.poor * ELITE;
            if part >= 1.0 {
                bad.push(format!(
                    "night {}, {}: {} {}: {part:.2}",
                    tier + 1,
                    b.area,
                    b.foe,
                    b.key
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_hardest_blows_of_each_map() {
    let tier = std::env::var("TIER").ok().and_then(|t| t.parse().ok());
    let all = std::env::var("ALL").is_ok();
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    for b in table(tier.unwrap_or(0)) {
        let n = shown.entry(b.area.clone()).or_default();
        *n += 1;
        if all || *n <= 4 {
            let kind = match (b.boss, b.heavy) {
                (true, _) if b.great => "boss",
                (true, _) => "lesser",
                (_, true) => "heavy",
                _ => "light",
            };
            let four = if b.boss { 1.0 + 3.0 * FRIEND } else { 1.0 };
            println!(
                "HIT {:15} {:13} {:12} {kind:6} alone {:3.0} four {:3.0} poor {:3.0}",
                b.area,
                b.foe,
                b.key,
                b.part * 100.0,
                b.part * four * 100.0,
                b.poor * 100.0
            );
        }
    }
}
