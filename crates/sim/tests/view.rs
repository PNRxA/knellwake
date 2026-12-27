//! What a client sees over a bad line.

mod common;

use std::collections::{BTreeMap, VecDeque};

use common::*;
use knell_protocol::*;
use knell_sim::*;

#[test]
fn movement_is_smooth_and_attacks_are_announced_in_time_over_a_jittery_line() {
    let c = courts();
    let mut w = World::new(c.clone(), 4);
    let sheet = Sheet {
        level: 1,
        ..Default::default()
    };
    let me = w.join(sheet, false, None).unwrap();
    let pos = v2(-6.0, 6.0);
    for i in 0..12 {
        w.put(
            1,
            ["gaunt", "mourner", "candler"][i % 3],
            v2(2.0 + (i % 4) as f32, i as f32 * 0.5),
        );
    }
    let mut m = Mirror::default();
    let mut rng = geom::Rng::new(3);
    let mut line: VecDeque<(f32, ServerMsg)> = VecDeque::new();
    let (mut time, mut due): (f32, f32) = (0.0, 0.0);
    let mut before: BTreeMap<EnemyId, V2> = BTreeMap::new();
    let (mut jerks, mut moves, mut threats, mut late) = (0, 0, 0, Vec::new());
    let mut seen = 0;
    for frame in 0..60 * 15 {
        time += FRAME;
        let hp = PlayerState {
            pos: pos.into(),
            hp: 9,
            hp_max: 9,
            ..Default::default()
        };
        w.handle(me, ClientMsg::State(hp));
        w.step(FRAME);
        for (_, msg) in w.drain() {
            // 40 to 110 ms on the way, in order.
            due = due.max(time + rng.range(0.04, 0.11));
            line.push_back((due, msg));
        }
        while line.front().is_some_and(|l| l.0 <= time) {
            let msg = line.pop_front().unwrap().1;
            m.take(&c, &msg);
            if let ServerMsg::Telegraph { at, windup, .. } = msg {
                threats += 1;
                // How much of its time is still to be seen.
                late.push((f64::from(at) - m.now, windup));
            }
        }
        let was = m.now;
        m.step(&c, FRAME);
        if frame > 120 {
            assert!(
                m.now >= was && m.now - was < 40.0,
                "{} ms in one frame",
                m.now - was
            );
            seen = seen.max(m.foes.len());
            for (id, f) in &m.foes {
                if let Some(old) = before.get(id) {
                    let d = f.pos.dist(*old);
                    moves += usize::from(d > 0.01);
                    // (Nobody but a mourner's glide is faster than 6 m/s.)
                    let fast = matches!(f.snap.act, Act::Strike | Act::Stagger);
                    jerks += usize::from(d > 0.16 && !fast);
                }
            }
        }
        before = m.foes.iter().map(|(id, f)| (*id, f.pos)).collect();
    }
    assert!(
        seen >= 12 && moves > 1000 && threats > 10,
        "{seen} {moves} {threats}"
    );
    // (Most are the last frames of a leap or a glide: so the more, the more often they strike.)
    assert!(jerks * 50 < moves, "{jerks} jerks in {moves}");
    // The announcement comes while its beginning is not over by more than a blink.
    let worst = late.iter().map(|l| l.0).fold(f64::MAX, f64::min);
    assert!(worst > -60.0, "{worst} ms");
}

#[test]
fn after_a_pause_of_the_world_the_view_finds_back() {
    let c = courts();
    let mut m = Mirror::default();
    let snap = |at| {
        ServerMsg::Snapshot(Snapshot {
            at,
            ..Default::default()
        })
    };
    let mut at = 1000;
    let mut run = |m: &mut Mirror, n: u32| {
        for _ in 0..n {
            at += 66;
            m.take(&c, &snap(at));
            for _ in 0..4 {
                m.step(&c, 0.0165);
            }
        }
        f64::from(at) - m.now
    };
    assert!((20.0..140.0).contains(&run(&mut m, 60)));
    // Our clock goes on for a second, the world's does not.
    for _ in 0..60 {
        m.step(&c, 0.0165);
    }
    assert!((20.0..140.0).contains(&run(&mut m, 60)));
}
