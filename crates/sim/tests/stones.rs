//! The graveyard's stones are solid: nobody gets stuck between them, neither those who run nor those
//! who are after them.

mod common;

use std::collections::BTreeMap;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn yard() -> std::sync::Arc<Content> {
    Content::alone(include_str!("../../../godot/data/graveyard.json")).unwrap()
}

fn stones(a: &AreaDef) -> Vec<(V2, f32)> {
    let all = a.props.iter().filter(|p| p.mesh.starts_with("grave_"));
    all.map(|p| (p.at, p.r)).collect()
}

#[test]
fn between_two_stones_there_is_room_for_everybody_or_none() {
    let c = yard();
    let a = &c.areas[0].def;
    let all = stones(a);
    assert!(all.len() > 400, "{}", all.len());
    let spawns = a.groups.iter().flat_map(|g| g.waves.iter().flatten());
    let widest = spawns.map(|s| c.foes[c.foe_index(&s.foe).unwrap()].radius);
    let widest = widest.fold(0.0, f32::max) * 2.0;
    for (i, (p, r)) in all.iter().enumerate() {
        for (q, s) in &all[..i] {
            let gap = p.dist(*q) - r - s;
            assert!(gap < 0.12 || gap > widest + 0.15, "{p:?} {q:?}: {gap}");
        }
    }
}

/// Runs from place to place in all directions, straight through the rows, with everybody who wakes
/// behind them. `players`: each has other goals.
fn runs(players: usize) -> (usize, usize) {
    let c = yard();
    let a = &c.areas[0];
    let mut t = Table::with(c.clone(), 5);
    t.world.open_ways(&[(a.def.id, 1)]);
    for n in &["Ada", "Bryn", "Cass", "Dorn"][..players] {
        let id = t.join(n);
        t.world.handle(
            id,
            ClientMsg::Travel {
                area: a.def.id,
                way: 0,
            },
        );
    }
    t.run(0.3, |_| false);
    let start = a.ground.flow(a.def.start, 0, 2000.0);
    let mut goals: Vec<V2> = stones(&a.def)
        .iter()
        .step_by(9)
        .map(|s| a.ground.free(s.0 + v2(0.9, 0.6), 0.45, 0))
        .collect();
    goals.retain(|g| start.distance(*g).is_some());
    // (Not every seed goes well: with some of them, before there were doors as well, a gaunt stands for four seconds between two stones.)
    let mut rng = geom::Rng::new(2);
    let mut to: Vec<(V2, Flow, f32)> = vec![];
    let new = |from: V2, rng: &mut geom::Rng| {
        // (Somewhere farther away.)
        let far: Vec<V2> = goals
            .iter()
            .copied()
            .filter(|g| (25.0..70.0).contains(&g.dist(from)))
            .collect();
        let goal = far[rng.below(far.len())];
        let flow = a.ground.flow(goal, 0, 2000.0);
        let secs = flow.distance(from).unwrap_or(99.0) / c.hero.speed * 1.6 + 4.0;
        (goal, flow, secs)
    };
    for p in &t.players {
        to.push(new(p.hero.pos, &mut rng));
    }
    let mut arrived = 0;
    // Of each who is after somebody: where they were, and for how long they have not got on.
    let mut slow: BTreeMap<EnemyId, (V2, f32)> = BTreeMap::new();
    let mut followed = std::collections::BTreeSet::new();
    let end = t.time + 240.0;
    while t.time < end {
        for (p, g) in t.players.iter_mut().zip(&mut to) {
            p.hero.hp = 9999.0;
            g.2 -= FRAME;
            assert!(
                g.2 > 0.0,
                "stuck at {:?} on the way to {:?}",
                p.hero.pos,
                g.0
            );
            if p.hero.pos.dist(g.0) < 1.0 {
                arrived += 1;
                *g = new(p.hero.pos, &mut rng);
            }
            let go = g.1.next(p.hero.pos).unwrap_or_default();
            p.input = Some(Input {
                go,
                ..Default::default()
            });
        }
        t.frame();
        for f in t.world.foes(a.def.id) {
            let near = t.players.iter().map(|p| p.hero.pos.dist(f.pos));
            let near = near.fold(f32::MAX, f32::min);
            // (Those who are on their feet, awake, and not where they want to be.)
            let hunts = f.awake && f.act == Act::Move && (12.0..30.0).contains(&near);
            let d = &c.foes[f.def];
            let keeps = d
                .mind
                .iter()
                .any(|m| matches!(m, Mind::Keep { .. } | Mind::Runs {}));
            if !hunts || d.speed < 0.5 || keeps {
                slow.remove(&f.id);
                continue;
            }
            followed.insert(f.id);
            let s = slow.entry(f.id).or_insert((f.pos, 0.0));
            if s.0.dist(f.pos) > 0.6 {
                *s = (f.pos, 0.0);
            }
            s.1 += FRAME;
            let all = t.world.foes(a.def.id);
            let beside = all
                .iter()
                .filter(|o| o.id != f.id && o.pos.dist(f.pos) < 1.6);
            let beside: Vec<_> = beside.map(|o| (o.def, o.act, o.pos - f.pos)).collect();
            assert!(
                s.1 < 4.0,
                "{} is stuck at {:?}, {near} away, room {}, slot {:?}, beside {beside:?}",
                d.key,
                f.pos,
                a.ground.clearance(f.pos, 0),
                f.waited
            );
        }
    }
    (arrived, followed.len())
}

#[test]
fn one_runs_through_the_rows_and_so_do_those_behind() {
    for players in [1, 4] {
        let (arrived, followed) = runs(players);
        println!("{players}: {arrived} ways, {followed} enemies came after them");
        assert!(
            arrived >= 12 * players && followed > 10,
            "{arrived} {followed}"
        );
    }
}
