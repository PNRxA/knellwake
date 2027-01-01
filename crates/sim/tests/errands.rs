//! Things to do that are no fight. Each kind has to work alone, with four, with a friend who comes
//! in the middle and without the host; and none may ever be stuck.

mod common;

use std::collections::BTreeMap;
use std::sync::Arc;

use common::*;
use knell_protocol::*;
use knell_sim::*;

const AREA: u8 = 99;
/// A hall of 60 m with a gate in the middle that opens when `job` is done.
fn hall(job: &str) -> Arc<Content> {
    Content::alone(&text(job)).unwrap()
}

fn text(job: &str) -> String {
    let keep = if job.contains("\"keep\":") {
        ""
    } else {
        r#""keep": 30, "#
    };
    format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
        "walk": [ {{ "poly": [[0,-7],[60,-7],[60,7],[0,7]] }} ],
        "waypoints": [ {{ "key": "in", "at": [2, 0] }} ],
        "gates": [ {{ "key": "door", "wall": [40, -7.5, 40, 7.5, 0.6], "after": ["job"] }} ],
        "patches": [ {{ "kind": "stubble", "shape": {{ "poly": [[8,-2],[38,-2],[38,2],[8,2]] }} }} ],
        "groups": [], "events": [ {{ "key": "job", "name": "Job", "text": "Do it.", "story": true, {keep}{job} }} ] }}"#
    )
}

const CARRY: &str = r#""points": [[8, 0]], "radius": 2, "carry": { "to": [34, 0], "secs": 30 }"#;
const FREE: &str = r#""points": [[8, 0]], "radius": 2, "lead": { "foe": "novice_free", "to": [34, 0], "near": 7 }"#;
const FOLLOW: &str = r#""points": [[8, 0]], "radius": 2, "lead": { "foe": "grey_cloak", "to": [34, 0], "near": 9, "ahead": true }"#;
const OUTRUN: &str =
    r#""points": [[8, 0]], "radius": 3, "outrun": { "to": [36, 0], "speed": 4, "wait": 2 }"#;
const FLIGHT: &str = r#""points": [[8, 0]], "radius": 3, "outrun": { "to": [36, 0], "speed": 4, "wait": 2, "load": true, "fire": 3 }"#;
const DEFEND: &str = r#""points": [[20, 0]], "radius": 3, "defend": 25, "waves": [[{ "foe": "gaunt", "n": 3, "at": [32, 0], "within": 3 }]]"#;
const CHOOSE: &str = r#""points": [[8, 0]], "radius": 2, "choose": 2"#;
const LIGHT: &str = r#""points": [[8, 0], [14, 5], [20, -5]], "radius": 1.5, "hold": 2"#;
const POUR: &str = r#""points": [[8, 0], [24, 0]], "radius": 3, "pour": 1.0"#;
const ALL: [(&str, &str); 9] = [
    ("carry", CARRY),
    ("free", FREE),
    ("follow", FOLLOW),
    ("outrun", OUTRUN),
    ("flight", FLIGHT),
    ("defend", DEFEND),
    ("choose", CHOOSE),
    ("light", LIGHT),
    ("pour", POUR),
];

fn table(job: &str, players: usize) -> Table {
    table_in(hall(job), players)
}

fn table_in(c: Arc<Content>, players: usize) -> Table {
    let mut t = Table::with(c, 3);
    t.world.open_ways(&[(AREA, 1)]);
    for i in 0..players {
        let id = t.join(["Ada", "Bryn", "Cass", "Dorn"][i]);
        t.world.handle(id, ClientMsg::Travel { area: AREA, way: 0 });
    }
    t.run(0.2, |_| false);
    assert_eq!(t.players[0].mirror.area.area, AREA);
    t
}

fn state(t: &Table) -> EventState {
    let events = &t.players[0].mirror.events;
    events.first().map_or(EventState::Waiting, |e| e.0)
}

fn done(t: &Table) -> bool {
    state(t) == EventState::Done
}

#[test]
fn each_can_be_done_alone_and_together_and_opens_the_way() {
    for (name, job) in ALL {
        for players in [1, 4] {
            let mut t = table(job, players);
            assert_eq!(t.players[0].mirror.area.open, 0);
            assert!(t.run(150.0, done), "{name} with {players}: {:?}", state(&t));
            let secs = t.time;
            t.run(0.3, |_| false);
            assert_eq!(t.players[0].mirror.area.open, 1, "{name}");
            for p in &t.players {
                assert!(p.hero.save.story.contains_key("trial/job"), "{name}");
            }
            println!("{name} with {players}: {secs:.0} s");
        }
    }
}

/// Somebody comes in the middle, the first one goes in the middle: it can still be done.
#[test]
fn each_goes_on_when_people_come_and_go() {
    for (name, job) in ALL {
        let mut t = table(job, 1);
        t.run(60.0, |t| state(t) == EventState::Running || done(t));
        t.run(1.5, done);
        let late = t.join("Bryn");
        t.run(0.3, |_| false);
        assert_eq!(t.players[1].mirror.area.area, AREA, "{name}");
        t.leave(PlayerId(0));
        assert!(
            t.run(150.0, done),
            "{name} without the first: {:?}",
            state(&t)
        );
        assert_eq!(t.players[0].id, late);
    }
}

/// The host is gone, and with them the world: the guest's own goes on where it was. What was done
/// is done, and what was half done can be begun again.
#[test]
fn each_can_be_begun_again_without_the_host() {
    for (name, job) in ALL {
        for whole in [false, true] {
            let mut t = table(job, 2);
            if whole {
                assert!(t.run(150.0, done), "{name}");
            } else {
                t.run(60.0, |t| state(t) == EventState::Running || done(t));
            }
            t.run(0.3, |_| false);
            let was = done(&t);
            let guest = t.players.remove(1);
            let (at, snap) = guest.mirror.last();
            let (area, story) = (guest.mirror.area, guest.mirror.story.clone());
            let mut w = World::go_on(t.content.clone(), 9, at, area, &snap, (0, &[]));
            w.keep_story(&story);
            let mut n = Table::with(t.content.clone(), 9);
            n.world = w;
            n.join("Bryn");
            n.run(0.3, |_| false);
            assert_eq!(n.players[0].mirror.area.open, u32::from(was), "{name}");
            if !was {
                assert!(n.run(150.0, done), "{name} begun again: {:?}", state(&n));
            }
        }
    }
}

/// Nobody helps, everybody only stands there: nothing gets lost, and later it can be done.
#[test]
fn none_is_lost_by_doing_it_badly() {
    for (name, job) in ALL {
        let mut t = table(job, 1);
        t.run(60.0, |t| state(t) == EventState::Running || done(t));
        // In the middle of it, for far too long.
        t.players[0].passive = true;
        t.run(90.0, done);
        t.players[0].hero.hp = 1.0;
        t.world.handle(PlayerId(0), ClientMsg::Downed);
        t.players[0].hero.downed = true;
        t.run(8.0, |_| false);
        t.players[0].passive = false;
        assert!(t.run(150.0, done), "{name} after all: {:?}", state(&t));
    }
}

#[test]
fn a_dodge_and_a_wound_drop_what_one_carries() {
    let mut t = table(CARRY, 1);
    let held = |t: &Table| t.players[0].mirror.carries();
    assert!(t.run(20.0, held));
    let at = t.players[0].hero.pos;
    let p = &mut t.players[0];
    p.passive = true;
    // No blow while the hands are full.
    let input = Input {
        attack: true,
        skill: Some(0),
        ..Default::default()
    };
    for _ in 0..30 {
        let out = p.hero.step(FRAME, &input, &mut p.mirror);
        assert!(!out.iter().any(|o| matches!(o, Out::Swing { .. })));
    }
    t.world.handle(PlayerId(0), ClientMsg::Hurt { amount: 3 });
    t.run(0.5, |_| false);
    assert!(!held(&t));
    let thing = t.players[0].mirror.errands[&0].at;
    assert!(thing.dist(at) < 1.5, "{thing:?}");
}

/// In time, or it is back where it was: close by, and at once ready again.
#[test]
fn time_runs_out_and_begins_anew() {
    let mut t = table(CARRY, 1);
    t.run(20.0, |t| t.players[0].mirror.carries());
    t.players[0].passive = true;
    let left = t.players[0].mirror.errands[&0].left;
    assert!((25.0..=30.0).contains(&left), "{left}");
    assert!(t.run(40.0, |t| state(t) == EventState::Waiting));
    // More time for those who want it.
    t.world.set_patience(2.0);
    t.players[0].passive = false;
    t.run(20.0, |t| t.players[0].mirror.carries());
    let left = t.players[0].mirror.errands[&0].left;
    assert!(left > 50.0, "{left}");
}

#[test]
fn whoever_is_led_cowers_from_enemies_and_never_dies() {
    let mut t = table(FREE, 1);
    let figure = |t: &Table| {
        let all = t.world.foes(AREA).iter();
        all.clone()
            .find(|f| f.friend_of_players())
            .map(|f| (f.id, f.act, f.pos))
    };
    t.run(10.0, |t| state(t) == EventState::Running);
    let (id, _, pos) = figure(&t).unwrap();
    t.players[0].passive = true;
    let foe = t.world.put(AREA, "penitent", pos + v2(1.5, 0.0)).unwrap();
    t.run(1.0, |_| false);
    assert_eq!(figure(&t).unwrap().1, Act::Stagger);
    // Nobody can strike it.
    let hit = |enemy| ClientMsg::Hit {
        enemy,
        source: 0,
        damage: 60_000,
        stagger: 0,
        crit: false,
        dir: Angle(0),
        push: 0,
    };
    t.world.handle(PlayerId(0), hit(id));
    assert_eq!(figure(&t).unwrap().0, id);
    for _ in 0..9 {
        t.world.handle(PlayerId(0), hit(foe));
    }
    t.players[0].passive = false;
    assert!(t.run(60.0, done));
}

#[test]
fn only_the_host_chooses_and_it_is_remembered() {
    let mut t = table(CHOOSE, 2);
    for p in &mut t.players {
        p.passive = true;
        p.hero.pos = v2(8.0, 0.0);
    }
    t.run(0.3, |_| false);
    let say = |option| ClientMsg::Choose { event: 0, option };
    t.world.handle(PlayerId(1), say(0));
    t.world.handle(PlayerId(0), say(7));
    t.run(0.2, |_| false);
    assert!(!done(&t));
    t.world.handle(PlayerId(0), say(1));
    t.run(0.2, |_| false);
    assert!(done(&t));
    assert_eq!(t.world.story()["trial/job"], 2);
    assert_eq!(t.players[0].hero.save.story["trial/job"], 2);
    // (It came next for the guest, too.)
    assert_eq!(t.players[1].hero.save.story["trial/job"], 2);
}

/// A guest's own choices and own order are not touched by what happens at a friend's.
#[test]
fn a_friends_story_is_not_mine() {
    let two = r#""keep": 9, "choose": 2, "points": [[8, 0]], "radius": 2 },
        { "key": "next", "name": "N", "text": "N.", "story": true, "keep": 9, "after": ["job"], "choose": 2, "points": [[12, 0]], "radius": 2 },
        { "key": "last", "name": "L", "text": "L.", "story": true, "keep": 9, "after": ["next"], "choose": 2, "points": [[16, 0]], "radius": 2"#;
    let c = hall(two);
    let story = |all: &[(&str, u8)]| -> BTreeMap<String, u8> {
        all.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    };
    let mut t = Table::with(c.clone(), 1);
    t.world
        .open_story(&story(&[("trial/job", 1), ("trial/next", 1)]));
    t.join("Ada");
    t.join("Bryn");
    // Bryn has begun, and chosen otherwise.
    t.players[1].hero.save.story = story(&[("trial/job", 2)]);
    t.run(0.3, |_| false);
    let own = |t: &Table| t.players[1].hero.save.story.clone();
    assert_eq!(own(&t), story(&[("trial/job", 2)]), "done before they came");
    // What is done while they are there is theirs.
    let said = |event: u8| ServerMsg::Story {
        whole: false,
        steps: [(AREA, event, 1)].into_iter().collect(),
    };
    let p = &mut t.players[1];
    p.hero.take(&p.mirror, &said(1));
    assert_eq!(own(&t), story(&[("trial/job", 2), ("trial/next", 1)]));
    // Cass has not begun: nothing of the middle is hers.
    let mut cass = Hero::new(c.clone(), Save::default(), 1);
    let m = &mut t.players[1].mirror;
    let part = said(2);
    m.take(&c, &part);
    cass.take(m, &part);
    assert!(cass.save.story.is_empty());
    // What only needs an enemy beaten is hers as well: that they have done together. (Of the whole game, as it is played.)
    let c = knell_sim::Content::game().unwrap();
    let mut n = 0;
    for a in &c.areas {
        for (i, e) in a
            .def
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.story && !e.side)
        {
            let group = |k: &String| a.def.groups.iter().any(|g| g.key == *k);
            if e.after.is_empty() || !e.after.iter().all(group) {
                continue;
            }
            // (Who has done all before it.)
            let before = c.areas.iter().take_while(|b| b.def.key != a.def.key);
            let before = before
                .chain([a])
                .flat_map(|b| b.def.events.iter().map(|e| (&b.def.key, e)));
            let before = before.filter(|(b, e)| {
                e.story
                    && (**b != a.def.key
                        || !e
                            .after
                            .iter()
                            .any(|k| a.def.groups.iter().any(|g| g.key == *k)))
            });
            let story = before
                .map(|(b, e)| (format!("{b}/{}", e.key), 1))
                .collect::<BTreeMap<_, _>>();
            let had = story.len();
            let save = Save {
                story,
                ..Default::default()
            };
            let mut dara = Hero::new(c.clone(), save, 1);
            let part = ServerMsg::Story {
                whole: false,
                steps: [(a.def.id, i as u8, 1)].into_iter().collect(),
            };
            dara.take(m, &part);
            assert_eq!(dara.save.story.len(), had + 1, "{}/{}", a.def.key, e.key);
            n += 1;
        }
    }
    assert!(n > 1);
}

/// On another day: the same steps are done, the same groups stay away, and one begins at the fire
/// where one was last.
#[test]
fn a_world_goes_on_the_next_day() {
    // (With other areas to go to.)
    let mut t = table_in(Content::with_area(&text(LIGHT)).unwrap(), 1);
    assert!(t.run(100.0, done));
    t.run(1.0, |_| false);
    let text = t.players[0].hero.save.write();
    let mut save = Save::read(&t.content, &text).unwrap();
    assert_eq!(save.at, Some((AREA, 0)));
    save.quiet = vec![(0, 1, 0b11)];
    let mut n = Table::with(t.content.clone(), 8);
    n.world.begin(&save);
    n.join("Ada");
    n.run(0.3, |_| false);
    let m = &n.players[0].mirror;
    assert_eq!((m.area.area, m.area.open), (AREA, 1));
    assert!(done(&n));
    // Another night: everything there is as at first.
    n.world.open_ways(&[(1, 1)]);
    let go = |area| ClientMsg::Travel { area, way: 0 };
    n.world.handle(PlayerId(0), go(1));
    n.run(0.2, |_| false);
    assert_eq!(n.players[0].mirror.area.cleared, 0b11);
    n.players[0].passive = true;
    n.world.handle(PlayerId(0), go(AREA));
    n.run(0.2, |_| false);
    n.world.night(1);
    n.world.handle(PlayerId(0), go(1));
    n.run(0.2, |_| false);
    assert_eq!(n.players[0].mirror.area.cleared, 0);
    // A harder tier has a story of its own.
    n.world.set_tier(1);
    assert!(n.world.story().is_empty());
    n.world.set_tier(0);
    assert!(n.world.story().contains_key("trial/job"));
}

/// Things that lie far from each other: what one has found stays found.
#[test]
fn what_is_found_stays_found_however_far_one_goes() {
    for (keep, waves) in [(9999, true), (20, false), (20, true)] {
        let job = format!(
            r#""points": [[4, 0], [8, 0]], "radius": 1, "hold": 0.3, "keep": {keep}, "waves": [{}]"#,
            if waves {
                r#"[{ "foe": "gaunt", "at": [30, 0] }]"#
            } else {
                ""
            }
        );
        let mut t = table(&job, 1);
        t.players[0].passive = true;
        for x in [4.0, 59.0, 8.0] {
            assert!(!done(&t), "{x}");
            t.players[0].hero.pos = v2(x, 0.0);
            t.run(1.0, |_| false);
        }
        assert_eq!(done(&t), keep == 9999 || !waves);
    }
}

/// Everybody falls on the way: the one who was led hides there, and is not back at the beginning.
#[test]
fn whoever_was_led_waits_where_all_fell() {
    let mut t = table(FREE, 1);
    t.players[0].passive = true;
    t.players[0].hero.pos = v2(8.0, 0.0);
    t.run(1.0, |_| false);
    for x in [12.0, 16.0, 20.0] {
        t.players[0].hero.pos = v2(x, 0.0);
        t.run(1.5, |_| false);
    }
    let who = |t: &Table| {
        t.world
            .foes(AREA)
            .iter()
            .find(|f| f.friend_of_players())
            .map(|f| f.pos)
    };
    let at = who(&t).unwrap();
    assert!(at.x > 14.0 && state(&t) == EventState::Running, "{at:?}");
    t.world.handle(PlayerId(0), ClientMsg::Downed);
    t.players[0].hero.downed = true;
    assert!(t.run(6.0, |t| !t.players[0].hero.downed));
    t.run(0.5, |_| false);
    assert_eq!(state(&t), EventState::Waiting, "and we are told");
    assert!(who(&t).unwrap().dist(at) < 1.0);
}

/// Tables that have to be laid together: one sees how long the first of them still is, and whoever is
/// too late begins anew and has lost nothing.
#[test]
fn it_is_shown_how_long_a_trestle_still_stays_laid() {
    let job = r#""points": [[8, 0], [24, 0]], "radius": 3, "pour": 1.0, "keep": 12"#;
    let mut t = table(job, 1);
    t.players[0].passive = true;
    let pours = |t: &mut Table, x: f32| {
        let p = &mut t.players[0];
        (p.hero.pos, p.hero.bowl) = (v2(x, 0.0), 100.0);
        p.passive = false;
        p.input = Some(Input {
            pour: true,
            ..Default::default()
        });
        t.frame();
        t.players[0].passive = true;
        t.run(0.6, |_| false);
    };
    let left = |t: &Table| t.players[0].mirror.errands.get(&0).map_or(0.0, |e| e.left);
    pours(&mut t, 8.0);
    assert!((10.0..12.0).contains(&left(&t)), "{}", left(&t));
    t.run(5.0, |_| false);
    assert!((5.0..7.0).contains(&left(&t)), "{}", left(&t));
    let hp = t.players[0].hero.hp;
    t.run(9.0, |_| false);
    assert!(state(&t) != EventState::Done && t.players[0].hero.hp >= hp);
    pours(&mut t, 8.0);
    pours(&mut t, 24.0);
    assert!(done(&t));
}

/// Of those who come again and again only the first are worth anything: nobody farms a defence, and
/// nobody grows by beginning it anew.
#[test]
fn nobody_farms_a_defence() {
    let mut t = table(DEFEND, 1);
    let paid = |t: &Table| {
        let all = t.players[0].heard.iter().filter_map(|m| match m {
            ServerMsg::Death { xp, .. } => Some(*xp),
            _ => None,
        });
        all.fold((0, 0), |(n, some), xp| (n + 1, some + usize::from(xp > 0)))
    };
    let kills = |t: &mut Table, secs: f32| {
        let end = t.time + secs;
        while t.time < end && !done(t) {
            t.players[0].hero.pos = v2(20.0, 0.0);
            t.players[0].hero.hp = 500.0;
            let ids: Vec<EnemyId> = t.world.foes(AREA).iter().map(|f| f.id).collect();
            for enemy in ids {
                let hit = ClientMsg::Hit {
                    enemy,
                    source: 0,
                    damage: 9999,
                    stagger: 1,
                    crit: false,
                    dir: Angle::new(0.0),
                    push: 0,
                };
                t.world.handle(PlayerId(0), hit);
            }
            t.run(0.5, |_| false);
        }
    };
    t.players[0].passive = true;
    kills(&mut t, 12.0);
    let (all, some) = paid(&t);
    assert!(all > 9 && some == 3, "{all} {some}");
    // They go away, it begins anew, and still.
    t.players[0].hero.pos = v2(2.0, 0.0);
    t.world.handle(PlayerId(0), ClientMsg::Downed);
    t.run(6.0, |_| false);
    assert_eq!(state(&t), EventState::Waiting);
    kills(&mut t, 8.0);
    let (more, some) = paid(&t);
    assert!(more > all && some == 3, "{more} {some}");
}

#[test]
fn in_a_flight_one_has_the_child_and_no_hands_and_beams_fall_only_then() {
    let beam = r#""hazards": [ { "key": "beam", "during": "job", "zone": { "poly": [[0,-7],[60,-7],[60,7],[0,7]] }, "every": [0.5, 1], "radius": 1, "windup": 1, "damage": 1, "near": 5 } ], "groups""#;
    let c = Content::alone(&text(FLIGHT).replacen("\"groups\"", beam, 1)).unwrap();
    let mut t = table_in(c, 2);
    for p in &mut t.players {
        p.passive = true;
    }
    let zones = |t: &Table| t.players[0].mirror.dangers.len();
    t.run(6.0, |_| false);
    assert_eq!(zones(&t), 0, "nothing falls before");
    t.players[1].passive = false;
    assert!(t.run(20.0, |t| state(t) == EventState::Running));
    let mut fell = false;
    let mut hands = 0;
    assert!(t.run(60.0, |t| {
        fell |= zones(t) > 0;
        if state(t) == EventState::Running {
            let full = t.players.iter().filter(|p| p.mirror.carries()).count();
            assert!(full <= 1, "one child, one back");
            hands += full;
        }
        done(t)
    }));
    assert!(fell && hands > 30, "{fell} {hands}");
    assert!(t.players.iter().all(|p| !p.mirror.carries()));
}

#[test]
fn a_step_can_wait_for_a_pack_and_who_was_fed_stays_away() {
    let pack = r#""groups": [ { "key": "pack", "zone": [20, 0, 9], "rest": [4, 0], "waves": [[
        { "foe": "gaunt", "n": 2, "at": [20, 0], "within": 1, "more": false },
        { "foe": "gaunt", "n": 3, "at": [20, 0], "within": 1, "more": false, "unless": ["trial/job=2"] } ]] } ]"#;
    let after = CHOOSE.replacen("\"choose\"", "\"after\": [\"pack\"], \"choose\"", 1);
    let c = Content::alone(&text(&after).replacen("\"groups\": []", pack, 1)).unwrap();
    let mut t = table_in(c.clone(), 1);
    let choose = ClientMsg::Choose {
        event: 0,
        option: 1,
    };
    t.players[0].passive = true;
    t.world.handle(PlayerId(0), choose.clone());
    t.run(0.5, |_| false);
    assert!(!done(&t), "not before the pack is gone");
    assert_eq!(t.world.foes(AREA).len(), 5);
    t.players[0].passive = false;
    assert!(t.run(120.0, done));
    // Those who were given the second answer find two of them, the others five.
    for (answer, n) in [(1, 5), (2, 2)] {
        let mut t = Table::with(c.clone(), 3);
        let story = BTreeMap::from([("trial/job".to_string(), answer)]);
        t.world.open_story(&story);
        t.world.open_ways(&[(AREA, 1)]);
        let id = t.join("Ada");
        t.world.handle(id, ClientMsg::Travel { area: AREA, way: 0 });
        t.players[0].passive = true;
        t.run(0.2, |_| false);
        assert_eq!(t.world.foes(AREA).len(), n, "{answer}");
    }
}

/// Whoever cannot hold something is asked for less the next time, and in the end for less than half.
#[test]
fn what_was_lost_twice_is_easier_to_hold() {
    let mut t = table(DEFEND, 1);
    t.players[0].passive = true;
    let mut asked = vec![];
    for _ in 0..5 {
        t.players[0].hero.pos = v2(20.0, 0.0);
        assert!(t.run(3.0, |t| state(t) == EventState::Running));
        t.run(0.4, |_| false);
        asked.push(t.players[0].mirror.errands[&0].left);
        // (Down: from the beginning.)
        t.players[0].hero.hp = 0.0;
        t.players[0].hero.downed = true;
        t.world.handle(PlayerId(0), ClientMsg::Downed);
        assert!(t.run(12.0, |t| state(t) == EventState::Waiting
            && !t.players[0].hero.downed));
        t.run(0.5, |_| false);
    }
    assert!(asked.windows(2).all(|w| w[1] <= w[0] + 0.3), "{asked:?}");
    assert!(asked[4] < asked[0] * 0.5, "{asked:?}");
}

/// Whoever lets it fall far from where it lay, and far from where it belongs, finds it there again.
#[test]
fn what_falls_far_away_lies_there() {
    let mut t = table(
        r#""points": [[8, 0]], "radius": 1.6, "keep": 9, "carry": { "to": [2, 6] }"#,
        1,
    );
    t.players[0].passive = true;
    let hold = |t: &mut Table, x: f32, secs: f32| {
        let end = t.time + secs;
        while t.time < end {
            t.players[0].hero.pos = v2(x, 0.0);
            t.frame();
        }
    };
    hold(&mut t, 8.0, 0.5);
    assert!(t.players[0].mirror.carries());
    for x in 8..50 {
        hold(&mut t, x as f32, 0.15);
    }
    assert!(t.players[0].mirror.carries());
    t.world.handle(PlayerId(0), ClientMsg::Hurt { amount: 3 });
    t.run(0.4, |_| false);
    let lies = |t: &Table| t.players[0].mirror.errands[&0];
    assert!(
        lies(&t).by.is_none() && lies(&t).at.x > 45.0,
        "{:?}",
        lies(&t)
    );
}
