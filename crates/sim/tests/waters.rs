//! Saltmere: the tide, and those who live by it.

mod common;

use common::field::*;
use common::*;
use knell_protocol::*;
use knell_sim::*;

const AREA: u8 = 3;

fn waters(c: &Content) -> &Waters {
    &c.area(AREA).unwrap().waters
}

/// Seconds until the water of the client's picture is as high as `f` wants it.
fn wait(f: &mut Field, high: bool) {
    let c = f.w.content().clone();
    let there = f.until(120.0, |f| {
        let level = f.m.level(&c);
        if high { level > 0.99 } else { level < 0.01 }
    });
    assert!(there);
}

#[test]
fn the_tide_is_the_same_for_everybody_and_is_announced() {
    let c = Content::game().unwrap();
    let w = waters(&c);
    let (mut most, mut least, mut foam) = (0.0f32, 1.0f32, 0);
    for s in 0..184 {
        let ms = f64::from(s) * 1000.0;
        let level = w.level(ms, 0.0);
        (most, least) = (most.max(level), least.min(level));
        // Before it begins to rise or fall it says so, and it says so rightly.
        if let Some(rises) = w.turns(ms, 0.0) {
            foam += 1;
            let later = w.level(ms + 8000.0, 0.0);
            assert_eq!(later > level, rises);
        }
        assert!(
            (level - w.level(ms + 92_000.0, 0.0)).abs() < 1e-3,
            "every 92 s"
        );
    }
    assert!(most == 1.0 && least == 0.0 && foam >= 20, "{foam}");
    // The next turn is when it is said to be.
    for s in 0..92 {
        let ms = f64::from(s) * 1000.0;
        let (rises, turns_in) = w.next(ms, 0.0).unwrap();
        let then = ms + f64::from(turns_in) * 1000.0;
        let from = if rises { 0.0 } else { 1.0 };
        assert!((w.level(then - 10.0, 0.0) - from).abs() < 1e-3, "{s}");
        assert!((w.level(then + 1000.0, 0.0) - from).abs() > 1e-3, "{s}");
    }
    // Called: it turns at once.
    for high in [true, false] {
        for s in [3.0, 40.0, 61.0, 88.0] {
            let shift = w.call(s * 1000.0, 0.0, high);
            let soon = w.level((s + 13.0) * 1000.0, shift);
            assert_eq!(soon > 0.99, high, "{s} {soon}");
        }
    }
}

/// From everywhere, at every water, one gets to a dry place, by doing nothing at all.
#[test]
fn nobody_is_trapped_or_hurt_by_the_water() {
    let c = Content::game().unwrap();
    let area = c.area(AREA).unwrap();
    let mut wet = 0;
    for level in [0.0, 0.5, 1.0] {
        for x in -14..78 {
            for z in -94..14 {
                let mut p = v2(x as f32 + 0.5, z as f32 + 0.5);
                if area.ground.clearance(p, u32::MAX) < 0.45 {
                    continue;
                }
                let from = p;
                let mut secs = 0.0;
                while area.waters.depth(p, level) == Depth::Deep {
                    p = area.ground.slide(
                        p,
                        area.waters.shore(p) * (CURRENT * 0.05),
                        0.38,
                        u32::MAX,
                    );
                    secs += 0.05;
                    assert!(
                        secs < 12.0,
                        "still in the water at {p:?} from {from:?}, level {level}"
                    );
                }
                wet += usize::from(secs > 0.0);
            }
        }
    }
    assert!(wet > 3000, "{wet}");
}

/// Each state of the water shuts one way and opens another, and the whole area can be reached at
/// high and at low water.
#[test]
fn every_water_has_its_ways() {
    let c = Content::game().unwrap();
    let area = c.area(AREA).unwrap();
    let way = |level: f32| {
        let dry = |p| area.waters.depth(p, level) < Depth::Deep;
        area.ground.flow_where(area.def.start, u32::MAX, 600.0, dry)
    };
    let (low, high) = (way(0.0), way(1.0));
    for g in &area.def.groups {
        assert!(low.distance(g.rest).is_some(), "{} at low water", g.key);
        assert!(
            high.distance(g.rest).is_some() || g.key == "sands",
            "{} at high water",
            g.key
        );
    }
    // The sands only at low water; over the raft only at high water.
    assert!(high.distance(v2(26.0, -26.0)).is_none() && low.distance(v2(26.0, -26.0)).is_some());
    let raft = v2(24.5, -40.0);
    assert!(high.distance(raft).is_some() && low.distance(raft).is_none());
}

#[test]
fn cocklers_come_out_of_sand_but_not_out_of_stone() {
    let dives = |at: V2, me: V2| {
        let mut f = Field::new(AREA, me);
        let id = f.w.put(AREA, "cockler", at).unwrap();
        f.until(9.0, |f| f.foe(id).is_some_and(|c| c.act == Act::Hidden))
    };
    assert!(dives(v2(16.0, -28.0), v2(18.0, -20.0)), "sand");
    assert!(!dives(v2(20.0, 3.0), v2(31.0, 4.0)), "stone");
}

#[test]
fn a_cockler_comes_over_the_stone_on_foot() {
    // (On the edge of the causeway, with stone all the way.)
    let mut f = Field::new(AREA, v2(0.0, -12.0));
    let id = f.w.put(AREA, "cockler", v2(-3.02, -30.2)).unwrap();
    let near = |f: &Field| f.foe(id).is_some_and(|c| c.pos.dist(v2(0.0, -12.0)) < 4.0);
    assert!(
        f.until(20.0, near),
        "{:?}",
        f.foe(id).map(|c| (c.act, c.pos))
    );
}

#[test]
fn a_creel_holds_until_one_dodges() {
    let mut t = Table::new(4);
    t.join("Ada");
    t.world.open_ways(&[(AREA, 7)]);
    t.world
        .handle(PlayerId(0), ClientMsg::Travel { area: AREA, way: 0 });
    t.players[0].passive = true;
    t.frame();
    for dodges in [false, true] {
        t.players[0].hero.pos = v2(5.0, 6.0);
        t.world.put(AREA, "creel", v2(5.6, 6.0)).unwrap();
        assert!(t.run(5.0, |t| t.players[0].hero.held > 0.0));
        let p = &mut t.players[0];
        let from = p.hero.pos;
        let mut step = |dodge| {
            let go = Input {
                go: v2(-1.0, 0.0),
                dodge,
                ..Default::default()
            };
            p.hero.step(FRAME, &go, &mut p.mirror);
            p.hero.pos.dist(from)
        };
        let far = (0..40).map(|i| step(dodges && i == 30)).last().unwrap();
        assert_eq!(far > 1.0, dodges, "{far}");
        t.run(2.0, |_| false);
    }
    assert!(
        t.world
            .foes(AREA)
            .iter()
            .all(|f| t.content.foes[f.def].key != "creel"),
        "used up"
    );
}

#[test]
fn two_menders_hold_a_net_and_one_alone_does_not() {
    let mut f = Field::new(AREA, v2(0.0, 3.0));
    let a = f.w.put(AREA, "netmender", v2(-4.0, 8.0)).unwrap();
    let b = f.w.put(AREA, "netmender", v2(1.0, 9.0)).unwrap();
    let c = f.w.content().clone();
    assert!(f.until(3.0, |f| f.m.nets(&c).count() == 1));
    // It sweeps over whoever stands still, from both sides.
    let mut over = 0;
    let mut was = 0.0f32;
    for _ in 0..400 {
        f.run(0.04);
        let Some((a, b, _)) = f.m.nets(&c).next() else {
            continue;
        };
        let side = (b - a).cross(v2(0.0, 3.0) - a).signum();
        over += usize::from(side * was < 0.0);
        was = side;
    }
    assert!(over >= 2, "{over}");
    f.hit(a, 60_000, 0);
    f.run(0.2);
    assert_eq!(f.m.nets(&c).count(), 0);
    assert!(f.foe(b).is_some());
}

#[test]
fn the_angler_sees_only_what_moves() {
    let stabs = |walks: bool| {
        let mut f = Field::new(AREA, v2(0.0, 3.0));
        f.w.put(AREA, "grey_angler", v2(4.0, 5.0)).unwrap();
        for i in 0..250 {
            let x = if walks {
                (i as f32 * 0.06).sin() * 2.0
            } else {
                0.0
            };
            let vel = if walks { [30, 0] } else { [0, 0] };
            let s = PlayerState {
                pos: Pos::new(x, 3.0),
                vel,
                hp: 9,
                hp_max: 9,
                ..Default::default()
            };
            f.w.handle(f.me, ClientMsg::State(s));
            f.run(0.034);
        }
        f.told(|m| matches!(m, ServerMsg::Telegraph { kind: 26, .. }))
    };
    assert_eq!(stabs(false), 0);
    assert!(stabs(true) >= 3);
}

#[test]
fn the_twin_mirrors_and_answers() {
    let mut f = Field::new(AREA, v2(0.0, 4.0));
    let twin = f.w.put(AREA, "shallow_twin", v2(4.0, 4.0)).unwrap();
    f.run(0.5);
    let at = |f: &Field| f.foe(twin).unwrap().pos;
    let answers = |f: &Field| f.told(|m| matches!(m, ServerMsg::Telegraph { kind: 27, .. }));
    let act = |f: &mut Field, x: f32, vel: i8, act: HeroAct| {
        let pos = Pos::new(x, 4.0);
        let s = PlayerState {
            pos,
            vel: [0, vel],
            act,
            hp: 9,
            hp_max: 9,
            ..Default::default()
        };
        f.w.handle(f.me, ClientMsg::State(s));
        f.run(0.034);
    };
    // We go down the screen, it goes up.
    let from = at(&f);
    for _ in 0..15 {
        act(&mut f, 0.0, 32, HeroAct::Run);
    }
    assert!(at(&f).z < from.z - 1.0, "{from:?} {:?}", at(&f));
    for _ in 0..60 {
        act(&mut f, 0.0, 0, HeroAct::Idle);
    }
    assert_eq!(answers(&f), 0, "nothing by itself");
    for _ in 0..12 {
        act(&mut f, 0.0, 0, HeroAct::Swing1);
    }
    assert_eq!(answers(&f), 1);
}

#[test]
fn a_strandling_lives_by_the_water() {
    let mut f = Field::new(AREA, v2(6.0, -8.0));
    let id = f.w.put(AREA, "strandling", v2(12.0, -8.0)).unwrap();
    f.run(1.0);
    assert_eq!(f.foe(id).unwrap().act, Act::Stagger, "it lies in the sand");
    let hp = f.foe(id).unwrap().hp;
    f.hit(id, 20, 0);
    assert_eq!(f.foe(id).unwrap().hp, hp - 36.0);
    f.stand(v2(2.0, -20.0));
    wait(&mut f, true);
    let c = f.w.content().clone();
    let mut drags = false;
    for _ in 0..600 {
        f.run(0.034);
        let s = f.foe(id).unwrap();
        assert!(waters(&c).depth(s.pos, 1.0) > Depth::Dry, "{:?}", s.pos);
        drags |= s.act == Act::Windup;
    }
    assert!(drags, "at the shore it is at home");
}

#[test]
fn the_tidewife_calls_the_water_and_is_caught_by_it() {
    // At the edge of an island: she has to stay off the stone.
    let mut f = Field::new(AREA, v2(43.0, -72.0));
    let wife = f.w.put(AREA, "tidewife", v2(50.0, -78.0)).unwrap();
    let calls = |f: &Field| f.told(|m| matches!(m, ServerMsg::Tide { shift } if *shift > 0));
    assert!(f.until(70.0, |f| calls(f) >= 1), "she calls it");
    // When it ebbs she lies there, unless she stands on stone.
    let falls = f.until(200.0, |f| {
        let w = f.foe(wife).unwrap();
        w.act == Act::Stagger && w.until > 4.0
    });
    assert!(falls);
    // Both waters have their own attacks.
    let mut used = std::collections::BTreeSet::new();
    for m in &f.heard {
        if let ServerMsg::Telegraph {
            kind: 29, attack, ..
        } = m
        {
            used.insert(*attack);
        }
    }
    assert!(used.contains(&0) || used.contains(&1), "{used:?}");
    assert!(used.contains(&3) || used.contains(&5), "{used:?}");
}

/// Alone it takes a while, together it goes faster, and in the water it does not go at all.
#[test]
fn the_ferryman_wants_hands_and_dry_sand() {
    let secs = |hands: usize| {
        let mut w = World::new(Content::game().unwrap(), 5);
        w.open_ways(&[(AREA, 7)]);
        let all: Vec<_> = (0..hands)
            .map(|_| w.join(Sheet::default(), false, None).unwrap())
            .collect();
        for p in &all {
            w.handle(*p, ClientMsg::Travel { area: AREA, way: 1 });
        }
        let mut gifts = 0;
        for i in 0..30 * 200 {
            for p in &all {
                let pos = Pos::new(31.0, -31.0);
                let s = PlayerState {
                    pos,
                    hp: 9,
                    hp_max: 9,
                    ..Default::default()
                };
                w.handle(*p, ClientMsg::State(s));
            }
            w.step(1.0 / 30.0);
            for (_, m) in w.drain() {
                gifts += usize::from(matches!(m, ServerMsg::Loot { .. }));
                if let ServerMsg::Event {
                    state: EventState::Done,
                    ..
                } = m
                {
                    gifts += 1000;
                }
            }
            if gifts >= 1000 {
                w.step(0.04);
                let more = w
                    .drain()
                    .iter()
                    .filter(|m| matches!(m.1, ServerMsg::Loot { .. }))
                    .count();
                assert!(gifts - 1000 + more >= 2 * hands, "{gifts} {more}");
                return i as f32 / 30.0;
            }
        }
        panic!("never");
    };
    let (alone, two) = (secs(1), secs(2));
    assert!((60.0..130.0).contains(&alone), "two ebbs: {alone}");
    assert!((15.0..30.0).contains(&two), "{two}");
}
