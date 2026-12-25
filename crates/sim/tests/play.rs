//! The game as a whole, played by bots.

mod common;

use common::*;
use knell_sim::*;

fn cleared(t: &Table) -> u32 {
    t.players[0].mirror.area.cleared.count_ones()
}

/// How long it takes, and how often somebody went down.
fn play_through(seed: u64, players: usize, reaction: f64) -> (f32, u32) {
    let mut t = Table::new(seed);
    for i in 0..players {
        t.join(["Ada", "Bryn", "Cass", "Dorn"][i]);
        t.players[i].bot.reaction = reaction;
    }
    let all = t.content.areas[0].def.groups.len() as u32;
    let mut told = 0;
    let done = t.run(1800.0, |t| {
        if cleared(t) != told {
            told = cleared(t);
            let p = &t.players[0];
            println!(
                "  {:5.0} s: {told} groups cleared, level {}, {} downs, {} items, took {:.0} (least {:.2}), dealt {:.0}, up to {} foes",
                t.time,
                p.hero.save.sheet.level,
                p.downs,
                p.found.len(),
                p.hurt,
                p.least,
                p.dealt,
                p.crowd
            );
        }
        told == all
    });
    let p = &t.players[0];
    assert!(
        done,
        "stuck at {:?} with {told} of {all}, foes {:?}",
        p.hero.pos,
        p.mirror.foes.len()
    );
    (t.time, t.players.iter().map(|p| p.downs).sum())
}

#[test]
fn a_lone_bot_clears_the_area() {
    for (seed, reaction) in [(1, 420.0), (2, 420.0), (3, 180.0), (4, 60.0)] {
        let (secs, downs) = play_through(seed, 1, reaction);
        println!("alone, seed {seed}, reaction {reaction}: {secs:.0} s, {downs} downs");
    }
}

#[test]
fn bots_clear_it_together() {
    for n in [2, 4] {
        let (secs, downs) = play_through(7, n, 420.0);
        println!("{n} players: {secs:.0} s, {downs} downs");
    }
}

/// So that whoever changes the data sees what it looks like: `cargo test map -- --nocapture`.
#[test]
fn a_map_of_the_area() {
    let c = Content::game().unwrap();
    let a = &c.areas[0];
    for z in (-60..38).step_by(2) {
        let line = (-12..80).map(|x| {
            let p = v2(x as f32, z as f32);
            let d = a.ground.clearance(p, 0);
            if d >= 0.4 {
                ' '
            } else if a.ground.clearance(p, u32::MAX) >= 0.4 {
                '='
            } else {
                '#'
            }
        });
        println!("{}", line.collect::<String>());
    }
}
