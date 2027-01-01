//! Doors and gates: solid while they are shut, and nobody is caught in one.

use knell_protocol::{ClientMsg, No, PlayerId, ServerMsg};
use knell_sim::{Area, Content, Save, V2, v2};

mod common;
use common::Table;

/// Areas of act 1 and what one goes through there: its name, the wall, whether it is a way out.
fn all(c: &Content) -> Vec<(&Area, String, [f32; 5], Option<usize>)> {
    let mut out = vec![];
    for a in c.areas.iter().filter(|a| a.def.act == 1) {
        let gates = a.def.gates.iter().filter(|g| g.pool.is_none());
        out.extend(gates.map(|g| (a, format!("{}/{}", a.def.key, g.key), g.wall, None)));
        for (i, e) in a.def.exits.iter().enumerate() {
            // (A lift on a rope is no door.)
            if e.after != ["hoist"] {
                let name = format!("{} to {}", a.def.key, e.to);
                let door = e.door.unwrap_or_else(|| panic!("{name}: no door"));
                out.push((a, name, door, Some(i)));
            }
        }
    }
    assert!(out.len() >= 17);
    out
}

fn middle(w: [f32; 5]) -> (V2, V2, f32) {
    let (a, b) = (v2(w[0], w[1]), v2(w[2], w[3]));
    let along = (b - a).unit();
    ((a + b) * 0.5, v2(-along.z, along.x), a.dist(b))
}

/// Against each of them, along its whole length, from both sides, at walking speed, in a leap and as a bolt.
#[test]
fn nothing_goes_through_a_door_that_is_shut() {
    let c = Content::game().unwrap();
    for (a, name, wall, exit) in all(&c) {
        let (at, out, long) = middle(wall);
        let along = v2(out.z, -out.x);
        for k in -4..=4 {
            for side in [-1.0, 1.0] {
                let line = at + along * (k as f32 / 8.0 * (long - 0.6));
                for r in [0.35, 0.42, 0.9] {
                    let from = line + out * (side * (wall[4] / 2.0 + r + 0.3));
                    if a.ground.clearance(from, 0) < r {
                        continue;
                    }
                    for step in [0.05, 0.25, 1.0] {
                        let mut p = from;
                        for _ in 0..(3.0 / step) as i32 {
                            p = a.ground.slide(p, out * (-side * step), r, 0);
                        }
                        let past = (p - at).dot(out) * side;
                        assert!(past > 0.0, "{name}: {from:?} walks to {p:?}");
                    }
                }
                // Bolts and eyes, too.
                let (from, to) = (line + out * (side * 1.5), line - out * (side * 1.5));
                assert!(!a.ground.sees(from, to, 0), "{name}: seen through");
            }
        }
        // Whoever stood where one was led on before still stands free, and gets away.
        let flow = a.ground.flow(a.def.start, u32::MAX, 2000.0);
        if let Some(i) = exit {
            let e = &a.def.exits[i];
            let p = v2(e.at[0], e.at[1]);
            let free = a.ground.clearance(p, u32::MAX) > 0.42 && flow.distance(p).is_some();
            assert!(free, "{name}: caught");
        }
        if let Some(i) = exit {
            let e = &a.def.exits[i];
            let before = (0..9).map(|k| at + along * ((k as f32 / 8.0 - 0.5) * (long - 1.2)));
            let mut inside = 0;
            for p in before {
                let to = v2(e.at[0], e.at[1]) - at;
                let out = out * to.dot(out).signum();
                let p = p + out * (wall[4] / 2.0 + 0.5);
                let ok =
                    a.ground.clearance(p, u32::MAX) > 0.4 && flow.distance(p + out * 0.5).is_some();
                assert!(!ok || e.near(p, 1.2), "{name}: nothing happens at {p:?}");
                inside += usize::from(ok);
            }
            assert!(inside > 3, "{name}: one cannot stand before it");
            // Nobody simply walks round it, to the back of its picture.
            let to = (v2(e.at[0], e.at[1]) - at).dot(out).signum();
            let (front, back) = (at + out * (to * 1.6), at - out * (to * 1.6));
            if a.ground.clearance(back, u32::MAX) > 0.0 {
                let way = a.ground.flow(back, u32::MAX, 400.0).distance(front);
                assert!(way.is_none_or(|w| w > 14.0), "{name}: {way:?} m round it");
            }
        }
    }
}

/// Who comes through a door stands before one, free.
#[test]
fn one_arrives_beside_a_door_and_not_in_it() {
    let c = Content::game().unwrap();
    for a in c.areas.iter().filter(|a| a.def.act <= 2) {
        for e in &a.def.exits {
            let Some(to) = c.leads(&e.to) else { continue };
            let free = to.ground.clearance(e.arrive, u32::MAX);
            assert!(free > 0.39, "{} to {}: {free}", a.def.key, e.to);
        }
    }
}

/// A way that is shut says so at once, to the host and to a guest, and nobody is moved.
#[test]
fn a_way_that_is_shut_answers() {
    let mut t = Table::new(3);
    for name in ["Anna", "Bert"] {
        t.join(name);
    }
    for p in &mut t.players {
        p.passive = true;
    }
    let c = t.content.clone();
    let a = c.area_by_key("lych_lane").unwrap();
    let e = &a.def.exits[0];
    for i in 0..2 {
        let id = PlayerId(i as u8);
        t.world.handle(id, ClientMsg::Exit { exit: 0 });
        t.world.handle(id, ClientMsg::Exit { exit: 200 });
        t.frame();
        let no = |m: &&ServerMsg| **m == ServerMsg::No(No::Unable);
        assert_eq!(
            t.players[i].heard.iter().filter(no).count(),
            2,
            "{i}: {}",
            e.to
        );
        assert_eq!(t.players[i].mirror.area.area, a.def.id);
    }
}

/// Host and guest go through every door of act 1, each to the other side, once all is done that it waits for;
/// and before that nobody gets through, wherever they stand.
#[test]
fn a_guest_goes_through_every_door_as_the_host_does() {
    let c = Content::game().unwrap();
    let mut save = Save::default();
    let act: Vec<_> = c.areas.iter().filter(|a| a.def.act == 1).collect();
    for a in &act {
        let groups = (0..a.def.groups.len()).fold(0u32, |b, i| b | 1 << i);
        save.quiet.push((0, a.def.id, groups));
        for e in a.def.events.iter().filter(|e| e.story) {
            save.story.insert(format!("{}/{}", a.def.key, e.key), 1);
        }
    }
    let mut n = 0;
    for a in &act {
        for (i, e) in a.def.exits.iter().enumerate() {
            let to = c.area_by_key(&e.to).unwrap().def.id;
            for done in [false, true] {
                if !done && e.after.is_empty() {
                    continue;
                }
                let mut t = Table::new(5);
                if done {
                    t.world.begin(&save);
                }
                t.join("Anna");
                t.join("Bert");
                t.world.open_ways(&[(a.def.id, 1)]);
                for p in &mut t.players {
                    p.passive = true;
                    t.world.handle(
                        p.id,
                        ClientMsg::Travel {
                            area: a.def.id,
                            way: 0,
                        },
                    );
                }
                t.run(0.3, |_| false);
                for k in 0..2 {
                    assert_eq!(t.players[k].mirror.area.area, a.def.id, "{}", a.def.key);
                    let id = t.players[k].id;
                    let at = v2(e.at[0], e.at[1]);
                    t.world.stand(id, at);
                    t.players[k].hero.pos = at;
                    t.world.handle(id, ClientMsg::Exit { exit: i as u8 });
                    t.frame();
                    t.frame();
                    let here = t.players[k].mirror.area.area;
                    let want = if done { to } else { a.def.id };
                    assert_eq!(here, want, "{} to {}, {done}, {k}", a.def.key, e.to);
                }
                n += 1;
            }
        }
    }
    assert!(n >= 24, "{n}");
}

/// From every waystone one gets to the next, in any part of the story, once no enemy is near. Whoever is led somewhere and stands beside it
/// is no enemy: the Grey Cloak waits ten metres from the first stone of the undercroft, and kept everybody there.
#[test]
fn one_gets_away_from_every_waystone() {
    let c = Content::game().unwrap();
    let mut all = Save::default();
    let areas: Vec<_> = c
        .areas
        .iter()
        .filter(|a| c.released(a.def.act) && !a.def.waypoints.is_empty())
        .collect();
    for a in &areas {
        let groups = (0..a.def.groups.len()).fold(0u32, |b, i| b | 1 << i);
        all.quiet.push((0, a.def.id, groups));
    }
    let mut held = vec![];
    // (With nothing done of the story; and with all that comes before this area.)
    for before in [false, true] {
        let mut save = all.clone();
        for a in &areas {
            let mut t = Table::with(c.clone(), 5);
            t.world.begin(&save);
            let id = t.join("Ada");
            t.players[0].passive = true;
            for b in &areas {
                t.world
                    .open_ways(&[(b.def.id, (1 << b.def.waypoints.len()) - 1)]);
            }
            let home = areas[usize::from(a.def.id == areas[0].def.id)].def.id;
            for (i, w) in a.def.waypoints.iter().enumerate() {
                let way = i as u8;
                let area = a.def.id;
                t.world.handle(id, ClientMsg::Travel { area, way });
                t.run(1.5, |_| false);
                assert_eq!(t.players[0].mirror.area.area, area, "{}", a.def.key);
                let to = ClientMsg::Travel { area: home, way: 0 };
                t.world.handle(id, to);
                t.run(0.5, |_| false);
                if t.players[0].mirror.area.area != home {
                    held.push(format!("{}/{}", a.def.key, w.key));
                    break;
                }
            }
            if before {
                for e in a.def.events.iter().filter(|e| e.story && !e.side) {
                    save.story.insert(format!("{}/{}", a.def.key, e.key), 1);
                }
            }
        }
    }
    assert!(held.is_empty(), "nobody gets away from {held:?}");
}
