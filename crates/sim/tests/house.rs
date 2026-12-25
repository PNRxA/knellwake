//! The Vetch Glasshouse: clouds, roots, and a boss who never moves. Burdens and events, too.

mod common;

use common::field::*;
use knell_protocol::*;
use knell_sim::*;

const AREA: u8 = 4;

fn toll(pos: V2) -> ClientMsg {
    ClientMsg::Toll {
        pos: pos.into(),
        radius: 48,
        damage: 1,
        crack: 1,
        small: false,
    }
}

fn key(f: &Field, id: EnemyId) -> String {
    let foe = f.foe(id).expect("it is there");
    f.w.content().foes[foe.def].key.clone()
}

fn count(f: &Field, k: &str) -> usize {
    let c = f.w.content();
    f.w.foes(AREA)
        .iter()
        .filter(|f| c.foes[f.def].key == k)
        .count()
}

#[test]
fn a_boxhound_grows_again_unless_the_stump_goes_too() {
    let mut f = Field::new(AREA, v2(0.0, 5.0));
    let hound = f.w.put(AREA, "boxhound", v2(4.0, 5.0)).unwrap();
    f.hit(hound, 9999, 0);
    assert!(f.foe(hound).is_none());
    let stump =
        f.w.foes(AREA)
            .iter()
            .find(|s| s.becomes.is_some())
            .unwrap()
            .id;
    assert!(!f.until(4.0, |f| count(f, "boxhound") > 0));
    assert!(
        f.until(2.0, |f| count(f, "boxhound") == 1),
        "it stands again"
    );
    assert_eq!(key(&f, stump), "boxhound");
    f.run(0.2);
    // The client sees it, too, though it has seen one die.
    assert!(f.m.foes.values().any(|b| b.snap.kind == 30));
    f.hit(stump, 9999, 0);
    let stump =
        f.w.foes(AREA)
            .iter()
            .find(|s| s.becomes.is_some())
            .unwrap()
            .id;
    f.hit(stump, 9999, 0);
    f.run(8.0);
    assert_eq!(count(&f, "boxhound") + count(&f, "boxstump"), 0);
    let xp: u32 = f
        .heard
        .iter()
        .map(|m| {
            if let ServerMsg::Death { xp, .. } = m {
                u32::from(*xp)
            } else {
                0
            }
        })
        .sum();
    let one = f.w.content().foe(30).unwrap().xp * level_times(13);
    assert_eq!(xp, one.round() as u32, "once");
}

#[test]
fn crawlers_keep_to_the_walls() {
    let mut f = Field::new(AREA, v2(0.0, -24.5));
    let id = f.w.put(AREA, "trellis_crawler", v2(15.5, -32.0)).unwrap();
    f.run(2.0);
    let c = f.w.content().clone();
    let g = &c.area(AREA).unwrap().ground;
    let (mut far, mut went, mut last) = (0.0f32, 0.0, f.foe(id).unwrap().pos);
    for i in 0..500 {
        // We run up and down in the middle.
        f.stand(v2((i as f32 * 0.02).sin() * 12.0, -24.5));
        f.run(0.034);
        let p = f.foe(id).unwrap().pos;
        far = far.max(g.clearance(p, u32::MAX));
        went += p.dist(last);
        last = p;
    }
    assert!(far < 1.6 && went > 12.0, "{far} {went}");
}

#[test]
fn a_monk_swells_with_the_dead_and_bursts() {
    let mut f = Field::new(AREA, v2(-6.0, -57.0));
    let monk = f.w.put(AREA, "pitcher_monk", v2(-6.0, -50.0)).unwrap();
    for i in 1..=5 {
        let gaunt = f.w.put(AREA, "gaunt", v2(-4.0, -49.0)).unwrap();
        f.hit(gaunt, 9999, 0);
        assert_eq!(f.foe(monk).unwrap().fed, i);
    }
    let m = f.foe(monk).unwrap();
    assert!(m.armour > m.hp_max * 0.7);
    // Far away it eats nothing.
    assert!(f.until(8.0, |f| f.foe(monk).is_none()), "it bursts");
    assert!(!f.m.clouds.is_empty(), "and leaves a cloud");
}

#[test]
fn bees_follow_and_a_toll_scatters_them() {
    let mut f = Field::new(AREA, v2(30.0, -20.0));
    f.w.put(AREA, "skepbearer", v2(40.0, -20.0)).unwrap();
    assert!(f.until(8.0, |f| f.m.clouds.iter().any(|c| c.seeks.is_some())));
    // It comes to where we are.
    let here = v2(30.0, -20.0);
    assert!(f.until(9.0, |f| f.m.clouds.iter().any(|c| c.holds(here, f.m.now))));
    let first =
        f.m.clouds
            .iter()
            .find(|c| c.holds(here, f.m.now))
            .unwrap()
            .id;
    f.w.handle(f.me, toll(here));
    f.run(0.3);
    assert!(
        !f.m.clouds.iter().any(|c| c.holds(here, f.m.now)),
        "it hurts nobody now"
    );
    f.run(3.0);
    let near = |f: &Field| {
        f.m.clouds
            .iter()
            .filter(|c| c.id == first)
            .map(|c| c.pos(f.m.now).dist(here))
            .fold(99.0, f32::min)
    };
    assert!(near(&f) > 1.5, "{}", near(&f));
}

#[test]
fn spores_go_off_at_a_flame_and_hurt_enemies_more() {
    let mut f = Field::new(AREA, v2(-6.0, -57.0));
    // A monk that bursts not far from the lamp at (8, -42).
    let monk = f.w.put(AREA, "pitcher_monk", v2(7.0, -43.0)).unwrap();
    for _ in 0..5 {
        let g = f.w.put(AREA, "gaunt", v2(6.0, -44.0)).unwrap();
        f.hit(g, 9999, 0);
    }
    f.until(8.0, |f| f.foe(monk).is_none());
    let gone = |m: &ServerMsg| matches!(m, ServerMsg::CloudGone { flash: true, .. });
    assert!(f.until(4.0, |f| f.told(gone) > 0), "{:?}", f.m.clouds);
    // The same by a spark of ours, with somebody in it.
    let mut f = Field::new(AREA, v2(-6.0, -57.0));
    let monk = f.w.put(AREA, "pitcher_monk", v2(-6.0, -50.5)).unwrap();
    for _ in 0..5 {
        let g = f.w.put(AREA, "gaunt", v2(-5.0, -50.5)).unwrap();
        f.hit(g, 9999, 0);
    }
    f.until(8.0, |f| f.foe(monk).is_none());
    let at = f.m.clouds[0].pos(f.m.now);
    let hound = f.w.put(AREA, "skepbearer", at).unwrap();
    let hp = f.foe(hound).unwrap().hp;
    f.w.handle(f.me, ClientMsg::Spark { pos: at.into() });
    f.run(0.1);
    assert!(f.told(gone) == 1 && f.foe(hound).unwrap().hp < hp - 60.0);
}

#[test]
fn the_death_of_a_shriekroot_throws_down_friend_and_foe() {
    let mut f = Field::new(AREA, v2(0.0, 5.0));
    let root = f.w.put(AREA, "shriekroot", v2(4.0, 5.0)).unwrap();
    let hound = f.w.put(AREA, "boxhound", v2(5.5, 5.0)).unwrap();
    f.hit(root, 9999, 0);
    assert!(f.foe(root).is_some(), "not yet");
    f.hit(root, 9999, 0);
    assert!(f.until(1.4, |f| f.foe(root).is_none()));
    assert_eq!(f.foe(hound).unwrap().act, Act::Stagger);
    let by = |m: &ServerMsg| {
        matches!(
            m,
            ServerMsg::Death {
                kind: 35,
                by: Some(_),
                ..
            }
        )
    };
    f.run(0.1);
    assert_eq!(f.told(by), 1, "and it is our deed");
}

#[test]
fn a_graftling_rides_and_is_thrown() {
    let mut f = Field::new(AREA, v2(0.0, 5.0));
    let monk = f.w.put(AREA, "skepbearer", v2(4.0, 5.0)).unwrap();
    let other = f.w.put(AREA, "skepbearer", v2(-5.0, 1.0)).unwrap();
    let rider = f.w.put(AREA, "graftling", v2(5.0, 2.0)).unwrap();
    assert!(f.until(4.0, |f| f.foe(rider).unwrap().act == Act::Riding));
    let on = f.foe(rider).unwrap().host.unwrap();
    let hp = f.foe(rider).unwrap().hp;
    f.hit(rider, 30, 0);
    assert_eq!(f.foe(rider).unwrap().hp, hp, "out of reach up there");
    assert!(f.foe(on).unwrap().haste > 0.0);
    f.hit(on, 9999, 0);
    f.run(0.1);
    assert_eq!(f.foe(rider).unwrap().act, Act::Stagger);
    f.hit(rider, 10, 0);
    assert!(f.foe(rider).unwrap().hp < hp);
    let left = if on == monk { other } else { monk };
    assert!(f.until(8.0, |f| f.foe(rider).unwrap().host == Some(left)));
}

#[test]
fn roots_shut_a_passage_and_never_on_anybody() {
    let mut f = Field::new(AREA, v2(0.0, -36.5));
    let bit = 1 << 1;
    let shut = |f: &Field| f.m.area.open & bit == 0;
    // We stand in it: it grows, and waits.
    assert!(f.until(60.0, |f| count(f, "root") > 0));
    f.run(6.0);
    assert!(!shut(&f), "not while we are there");
    f.stand(v2(0.0, -33.4));
    f.run(1.0);
    assert!(shut(&f));
    let c = f.w.content().clone();
    let g = &c.area(AREA).unwrap().ground;
    assert!(g.clearance(v2(0.0, -36.5), f.m.area.open) < 0.0);
    let root =
        f.w.foes(AREA)
            .iter()
            .find(|r| r.root == Some(0))
            .unwrap()
            .id;
    f.hit(root, 9999, 0);
    f.run(0.2);
    assert!(!shut(&f), "cut open");
    f.run(10.0);
    assert!(!shut(&f), "for a while");
}

#[test]
fn mother_vetch_is_kept_from_harm_by_her_hearts() {
    let mut f = Field::new(AREA, v2(36.0, -76.0));
    let vetch = f.w.put(AREA, "mother_vetch", v2(36.0, -88.0)).unwrap();
    assert!(f.until(20.0, |f| count(f, "heartroot") == 3));
    f.until(5.0, |f| f.foe(vetch).unwrap().act == Act::Move);
    let wound = |f: &mut Field| {
        let before = f.foe(vetch).unwrap().hp;
        f.hit(vetch, 100, 0);
        before - f.foe(vetch).unwrap().hp
    };
    // (Armour takes its part of both.)
    assert_eq!(wound(&mut f), 7.0);
    let hearts: Vec<_> =
        f.w.foes(AREA)
            .iter()
            .filter(|h| h.owner == Some(vetch))
            .map(|h| h.id)
            .collect();
    for h in hearts {
        f.hit(h, 9999, 0);
    }
    let v = f.foe(vetch).unwrap();
    assert_eq!(v.act, Act::Stagger);
    assert!(wound(&mut f) > 50.0);
    // In the end she parts the hall.
    for _ in 0..400 {
        f.hit(vetch, 250, 0);
        for h in
            f.w.foes(AREA)
                .iter()
                .filter(|h| h.owner.is_some())
                .map(|h| h.id)
                .collect::<Vec<_>>()
        {
            f.hit(h, 9999, 0);
        }
        f.run(0.1);
        if f.foe(vetch).unwrap().phase == 1 {
            break;
        }
    }
    f.until(20.0, |f| count(f, "root") >= 4);
    assert!(count(&f, "root") >= 4);
    assert_eq!(
        f.foe(vetch).unwrap().pos,
        v2(36.0, -88.0),
        "she never moves"
    );
}

// ---- Burdens -----------------------------------------------------------------------------------

/// Kinds of the first area, with a burden, where nobody else is.
fn burdened(b: Burden) -> (Field, EnemyId) {
    let mut f = Field::new(AREA, v2(0.0, 5.0));
    let id = f.w.put(AREA, "mourner", v2(4.0, 3.0)).unwrap();
    f.w.burden(AREA, id, b);
    (f, id)
}

#[test]
fn an_echoing_one_strikes_every_place_twice() {
    let (mut f, id) = burdened(Burden::Echoing);
    let mine = |f: &Field| -> Vec<(u32, u16, Pos)> {
        f.heard
            .iter()
            .filter_map(|m| match m {
                ServerMsg::Telegraph {
                    at,
                    windup,
                    enemy,
                    from,
                    ..
                } if *enemy == id => Some((*at, *windup, *from)),
                _ => None,
            })
            .collect()
    };
    assert!(f.until(12.0, |f| mine(f).len() >= 2));
    let all = mine(&f);
    assert_eq!(all[1].2, all[0].2);
    let lands = |t: (u32, u16, Pos)| t.0 + u32::from(t.1);
    assert!(
        (850..1000).contains(&(lands(all[1]) - lands(all[0]))),
        "{all:?}"
    );
    f.run(0.1);
    assert_eq!(f.m.foes[&id].snap.burden, 1);
}

#[test]
fn one_bound_to_a_bell_steadies_the_others_until_it_is_rung() {
    let (mut f, id) = burdened(Burden::Bellbound);
    let other = f.w.put(AREA, "gaunt", v2(5.0, 5.0)).unwrap();
    f.hit(other, 1, 250);
    assert_ne!(f.foe(other).unwrap().act, Act::Stagger);
    let far = f.w.put(AREA, "gaunt", v2(-6.5, 7.0)).unwrap();
    f.w.handle(
        f.me,
        ClientMsg::Toll {
            pos: Pos::new(4.0, 2.0),
            radius: 16,
            damage: 1,
            crack: 0,
            small: false,
        },
    );
    for i in [id, other] {
        assert_eq!(f.foe(i).unwrap().act, Act::Stagger, "{i:?}");
    }
    let _ = far;
    f.hit(id, 9999, 0);
    f.run(3.0);
    f.hit(other, 1, 250);
    assert_eq!(f.foe(other).unwrap().act, Act::Stagger);
}

#[test]
fn a_candle_must_be_snuffed() {
    let (mut f, id) = burdened(Burden::Candlebound);
    let full = f.foe(id).unwrap().hp_max;
    f.hit(id, 9999, 0);
    assert_eq!(count(&f, "candle"), 1);
    assert!(f.until(6.0, |f| count(f, "mourner") == 1));
    let again = f.w.foes(AREA).iter().find(|m| m.spent).unwrap();
    assert!(again.hp < full * 0.6);
    let again = again.id;
    f.hit(again, 9999, 0);
    assert_eq!(count(&f, "candle") + count(&f, "mourner"), 0, "only once");
    let (mut f, id) = burdened(Burden::Candlebound);
    f.hit(id, 9999, 0);
    let candle =
        f.w.foes(AREA)
            .iter()
            .find(|c| c.becomes.is_some())
            .unwrap()
            .id;
    f.hit(candle, 50, 0);
    f.run(7.0);
    assert_eq!(count(&f, "mourner"), 0);
}

// ---- Events ------------------------------------------------------------------------------------

/// The mute bell: three Tolls by one, or one peal by two.
#[test]
fn a_bell_can_be_rung_alone_or_together() {
    for hands in [1, 2] {
        let mut w = World::new(Content::game().unwrap(), 5);
        let all: Vec<_> = (0..hands)
            .map(|_| w.join(Sheet::default(), false, None).unwrap())
            .collect();
        let at = v2(69.4, -4.6);
        let mut tolls = 0;
        let mut done = false;
        for i in 0..30 * 90 {
            for p in &all {
                let s = PlayerState {
                    pos: at.into(),
                    hp: 9,
                    hp_max: 9,
                    ..Default::default()
                };
                w.handle(*p, ClientMsg::State(s));
                if i % 420 == 30 && !done {
                    w.handle(*p, toll(at));
                    tolls += 1;
                }
            }
            w.step(1.0 / 30.0);
            done |= w.drain().iter().any(|m| {
                matches!(
                    m.1,
                    ServerMsg::Event {
                        state: EventState::Done,
                        ..
                    }
                )
            });
        }
        assert!(done);
        assert_eq!(tolls, if hands == 1 { 3 } else { 2 });
    }
}

/// Three fires and four buds: one who runs is fast enough, whatever the order of the first.
#[test]
fn one_can_run_from_place_to_place() {
    let c = Content::game().unwrap();
    for (id, event) in [(2u8, 0usize), (4, 0)] {
        let area = c.area(id).unwrap();
        let e = &area.def.events[event];
        let speed = c.hero.speed;
        let mut best = f32::MAX;
        // Every order, by foot.
        let n = e.points.len();
        let mut orders = vec![vec![]];
        for _ in 0..n {
            orders = orders
                .into_iter()
                .flat_map(|o: Vec<usize>| {
                    (0..n)
                        .filter(|i| !o.contains(i))
                        .map(|i| [&o[..], &[i]].concat())
                        .collect::<Vec<_>>()
                })
                .collect();
        }
        for o in orders {
            let mut secs = 0.0;
            for w in o.windows(2) {
                let f = area.ground.flow(e.points[w[1]], u32::MAX, 300.0);
                secs += f.distance(e.points[w[0]]).unwrap() / speed + e.hold;
            }
            best = best.min(secs);
        }
        println!("{}: {best:.0} s of {}", e.key, e.keep);
        assert!(
            best < e.keep * 0.92 && best > e.keep * 0.45,
            "{}: {best}",
            e.key
        );
    }
}
