//! What a full fight costs: `cargo test --release -p knell-sim --test cost -- --nocapture`.

mod common;

use std::time::Instant;

use common::*;
use knell_protocol::*;
use knell_sim::*;

#[test]
fn sixty_enemies_and_four_players() {
    let mut t = Table::new(1);
    for name in ["Ada", "Bryn", "Cass", "Dorn"] {
        t.join(name);
    }
    t.frame();
    // Four corners of the garth, so that the ways are different ones.
    let corners = [
        v2(26.0, -11.0),
        v2(44.0, -11.0),
        v2(44.0, 7.0),
        v2(26.0, 7.0),
    ];
    for (p, at) in t.players.iter_mut().zip(corners) {
        p.hero.pos = at;
    }
    let kinds = [
        "gaunt",
        "gaunt",
        "mourner",
        "penitent",
        "pallbearer",
        "candler",
    ];
    for i in 0..60 {
        let at = v2(26.0 + (i % 10) as f32 * 1.8, -8.0 + (i / 10) as f32 * 2.6);
        t.world.put(1, kinds[i % 6], at).unwrap();
    }
    let (mut steps, mut snaps, mut events) = (Vec::new(), Vec::new(), 0);
    let secs = 20;
    for _ in 0..secs * TICKS {
        // The players stay up: what counts is the crowd.
        for p in &t.players {
            t.world.handle(
                p.id,
                ClientMsg::State(PlayerState {
                    hp: 100,
                    hp_max: 100,
                    pos: p.hero.pos.into(),
                    ..Default::default()
                }),
            );
        }
        let from = Instant::now();
        t.world.step(1.0 / TICKS as f32);
        let out = t.world.drain();
        steps.push(from.elapsed().as_secs_f64() * 1e6);
        for (to, m) in out {
            let n = encode(&m).unwrap().len();
            match m {
                ServerMsg::Snapshot(s) => snaps.push((n, s.enemies.len())),
                _ => events += n * to.0.count_ones() as usize,
            }
        }
    }
    assert!(t.world.foes(1).len() >= 60);
    steps.sort_by(f64::total_cmp);
    let mean = steps.iter().sum::<f64>() / steps.len() as f64;
    let (p99, most) = (steps[steps.len() * 99 / 100], steps[steps.len() - 1]);
    println!("one step: {mean:.0} us on average, 99 % below {p99:.0} us, at most {most:.0} us");
    let (bytes, foes) = snaps.iter().max().unwrap();
    println!("largest snapshot: {bytes} bytes with {foes} enemies and 3 players");
    let sum: usize = snaps.iter().map(|s| s.0).sum();
    let each = |n: usize| n as f64 / 4.0 / f64::from(secs) / 1000.0;
    println!(
        "to each player: {:.1} kB/s of snapshots, {:.1} kB/s of events",
        each(sum),
        each(events)
    );
    assert!(
        *foes >= 60 && *bytes <= 80 + foes * 12,
        "{bytes} for {foes}"
    );
    // (Generous, for slow machines and builds that are not optimised.)
    assert!(events > 10_000, "they do fight");
    assert!(mean < 8000.0, "a step takes {mean} us");
}
