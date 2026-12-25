//! What a full fight costs: `cargo test --release -p knell-sim --test cost -- --nocapture`.

mod common;

use std::time::Instant;

use common::*;
use knell_protocol::*;
use knell_sim::*;

#[test]
fn sixty_enemies_and_four_players() {
    crowd(small(1), 1, v2(35.0, -2.0));
}

/// With 600 stones around them: these are in the grid of distances like every wall.
#[test]
fn a_crowd_among_stones() {
    let c = knell_sim::Content::game().unwrap();
    let a = c.area_by_key("graveyard").unwrap();
    let stones = a.def.props.iter().filter(|p| p.mesh.starts_with("grave_"));
    let stones: Vec<V2> = stones.map(|p| p.at).collect();
    assert!(stones.len() > 400);
    // (Where most of them stand.)
    let around = |p: &V2| stones.iter().filter(|s| s.dist(*p) < 11.0).count();
    let middle = *stones.iter().max_by_key(|p| around(p)).unwrap();
    println!(
        "{} stones, {} of them within 11 m",
        stones.len(),
        around(&middle)
    );
    let mut t = Table::with(c.clone(), 1);
    t.world.open_ways(&[(a.def.id, 1)]);
    let ways = ClientMsg::Travel {
        area: a.def.id,
        way: 0,
    };
    for name in ["Ada", "Bryn", "Cass", "Dorn"] {
        let id = t.join(name);
        t.world.handle(id, ways.clone());
    }
    t.run(0.2, |_| false);
    crowd(t, a.def.id, middle);
}

fn crowd(mut t: Table, area: u8, middle: V2) {
    for name in ["Ada", "Bryn", "Cass", "Dorn"].iter().skip(t.players.len()) {
        t.join(name);
    }
    t.frame();
    // Four corners, so that the ways are different ones.
    let ground = &t.content.area(area).unwrap().ground;
    let corners = [(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)];
    let corners = corners.map(|(x, z)| ground.free(middle + v2(x, z), 0.45, 0));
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
        let at = middle + v2((i % 10) as f32 * 1.8 - 9.0, (i / 10) as f32 * 2.6 - 6.0);
        t.world.put(area, kinds[i % 6], at).unwrap();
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
    assert!(t.world.foes(area).len() >= 60);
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
        *foes >= 60 && *bytes <= 80 + foes * 13,
        "{bytes} for {foes}"
    );
    // (Generous, for slow machines and builds that are not optimised.)
    assert!(events > 10_000, "they do fight");
    assert!(mean < 8000.0, "a step takes {mean} us");
}
