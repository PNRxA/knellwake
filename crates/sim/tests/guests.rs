//! What a guest takes home from a friend's world: only what would have come next for them.

mod common;

use std::collections::BTreeMap;
use std::sync::Arc;

use common::*;
use knell_protocol::*;
use knell_sim::*;

/// Every step of the released acts, with the first answer, at this tier, up to this one.
fn story(c: &Content, tier: u8, until: Option<&str>) -> BTreeMap<String, u8> {
    let open = c.areas.iter().filter(|a| c.released(a.def.act));
    let steps = open.flat_map(|a| a.def.events.iter().map(move |e| (a, e)));
    let steps = steps.filter(|(_, e)| e.story);
    let all = steps.map(|(a, e)| (format!("{}/{}", a.def.key, e.key), e.choose.min(1)));
    let all = all.take_while(|(k, _)| Some(k.as_str()) != until);
    all.map(|(k, v)| (tier_key(tier, &k), v)).collect()
}

/// How a step is called in a save.
fn tier_key(tier: u8, key: &str) -> String {
    if tier == 0 {
        key.to_owned()
    } else {
        format!("{tier}:{key}")
    }
}

fn part(c: &Content, key: &str, chosen: u8) -> ServerMsg {
    let (area, event) = key.split_once('/').unwrap();
    let a = &c.area_by_key(area).unwrap().def;
    let step = (a.id, a.event(event).unwrap() as u8, chosen);
    ServerMsg::Story {
        whole: false,
        steps: [step].into_iter().collect(),
    }
}

/// Ada, who is through at this tier, and Bryn, who has just begun.
fn far_on(c: &Arc<Content>, tier: u8, mine: Save) -> Table {
    let host = Save {
        story: story(c, tier, None),
        ways: vec![(27, 1)],
        at: Some((27, 0)),
        tier,
        ..Default::default()
    };
    let mut t = Table::with(c.clone(), 3);
    t.world.set_tier(tier);
    t.world.begin(&host);
    t.join("Ada");
    t.join("Bryn");
    t.players[0].hero = Hero::new(c.clone(), host, 1);
    t.players[1].hero = Hero::new(c.clone(), mine, 2);
    t.players.iter_mut().for_each(|p| p.passive = true);
    t.run(0.5, |_| false);
    t
}

#[test]
fn a_new_warden_brings_nothing_home_from_the_end_of_a_friends_story() {
    let c = Content::game().unwrap();
    for tier in [0, 1] {
        let mut t = far_on(&c, tier, Save::default());
        assert_eq!(t.players[1].mirror.tier, tier);
        assert!(t.players[1].mirror.story.len() > 20, "they see it all");
        let clean = |t: &Table, i: usize, what: &str| {
            let s = &t.players[i].hero.save;
            assert!(s.story.is_empty(), "{tier} {what}: {:?}", s.story);
            assert!(s.quiet.is_empty() && s.at.is_none(), "{tier} {what}");
        };
        clean(&t, 1, "in it");
        // What is done there now is far ahead of them.
        for k in [
            "threshing_hill/clapper",
            "rowanfall/house_2",
            "tithe_barn/bar",
        ] {
            let m = part(&c, k, 1);
            let p = &mut t.players[1];
            p.hero.take(&p.mirror, &m);
        }
        clean(&t, 1, "live");
        // The host begins another night, and the same one again.
        t.world.set_tier(1 - tier);
        t.run(0.3, |_| false);
        t.world.set_tier(tier);
        t.run(0.3, |_| false);
        clean(&t, 1, "another night");
        // The host is gone: it goes on, but it is not theirs.
        let guest = t.players.remove(1);
        let (at, snap) = guest.mirror.last();
        let mut area = guest.mirror.area;
        area.cleared = 1;
        let known: Vec<_> = guest.mirror.realm.clone();
        let mut n = Table::with(c.clone(), 9);
        n.world = World::go_on(c.clone(), 9, at, area, &snap, (tier, &known));
        n.world.keep_story(&guest.mirror.story);
        n.join("Bryn");
        n.players[0].hero = guest.hero;
        n.players[0].hero.borrowed = true;
        n.players[0].passive = true;
        n.run(1.0, |_| false);
        assert!(n.players[0].mirror.story.len() > 20);
        area.cleared = 3;
        let m = ServerMsg::Area(area);
        let p = &mut n.players[0];
        p.hero.take(&p.mirror, &m);
        clean(&n, 0, "alone in it");
    }
}

/// Whoever stands where the host stands keeps each step, once, with their own answer to those before.
#[test]
fn whoever_is_as_far_as_the_host_goes_on_with_them() {
    let c = Content::game().unwrap();
    for tier in [0, 1] {
        let next = "drove_road/cow_2";
        let mut mine = Save {
            story: story(&c, tier, Some("drove_road/cow_1")),
            tier,
            ..Default::default()
        };
        let at = |k: &str| tier_key(tier, k);
        mine.story.remove(&at("lych_lane/dog"));
        let mut t = far_on(&c, tier, mine.clone());
        let has = |t: &Table, k: &str| t.players[1].hero.save.story.get(&at(k)).copied();
        let mut live = |t: &mut Table, k: &str, n: u8| {
            let p = &mut t.players[1];
            p.hero.take(&p.mirror, &part(&c, k, n));
        };
        assert_eq!(t.players[1].hero.save.story, mine.story);
        // (In any order. The dog is beside the way.)
        for k in [next, "drove_road/cow_3"] {
            live(&mut t, k, 0);
            assert_eq!(has(&t, k), Some(0), "{k}");
        }
        live(&mut t, "orchards/needle", 0);
        assert_eq!(has(&t, "orchards/needle"), None, "one cow is missing");
        live(&mut t, "drove_road/cow_1", 0);
        live(&mut t, "orchards/home", 0);
        assert_eq!(has(&t, "orchards/home"), None, "the needle is missing");
        // Beside the way: only where one is oneself.
        live(&mut t, "drove_road/hat", 0);
        assert_eq!(has(&t, "drove_road/hat"), None);
        live(&mut t, "threshing_hill/price", 0);
        assert_eq!(has(&t, "threshing_hill/price"), Some(0));
        // The way of the second act, each step as it comes.
        for (k, n) in [
            ("orchards/needle", 0),
            ("orchards/home", 0),
            ("mill_brook/grind", 0),
            ("rowanfall/torch", 0),
            ("rowanfall/house_4", 2),
            ("rowanfall/house_1", 1),
            ("rowanfall/house_2", 1),
            ("rowanfall/house_3", 1),
            ("rookery/hook", 0),
            ("rookery/ribbon", 0),
            ("tithe_barn/bar", 0),
            ("tithe_barn/flight", 0),
        ] {
            live(&mut t, k, n);
            assert_eq!(has(&t, k), Some(n), "{k}");
        }
        // The clapper lies behind the gate that the posts open.
        live(&mut t, "threshing_hill/clapper", 0);
        assert_eq!(has(&t, "threshing_hill/clapper"), None);
        live(&mut t, "threshing_hill/posts", 0);
        live(&mut t, "threshing_hill/clapper", 0);
        assert_eq!(has(&t, "threshing_hill/clapper"), Some(0));
        // What one has answered stays.
        live(&mut t, "rowanfall/house_4", 1);
        assert_eq!(has(&t, "rowanfall/house_4"), Some(2));
    }
}

/// Really done, by both: it is kept once, and both get what it gives.
#[test]
fn a_step_done_together_is_done_for_both() {
    let c = Content::game().unwrap();
    let mut t = Table::with(c.clone(), 6);
    t.join("Ada");
    t.join("Bryn");
    let lit = |t: &Table, i: usize| {
        t.players[i]
            .hero
            .save
            .story
            .contains_key("lych_lane/shrine_1")
    };
    assert!(t.run(240.0, |t| lit(t, 0) && lit(t, 1)));
    t.run(1.0, |_| false);
    let gold = |i: usize| {
        let all = t.players[i].heard.iter();
        all.filter(|m| matches!(m, ServerMsg::Story { whole: false, steps } if steps.iter().any(|s| (s.0, s.1) == (10, 0))))
            .count()
    };
    assert_eq!((gold(0), gold(1)), (1, 1));
}

/// A short loss of the line while one lies there: the world is told again.
#[test]
fn whoever_comes_back_down_is_known_to_be_down() {
    let c = Content::game().unwrap();
    let mut t = Table::with(c, 2);
    t.join("Ada");
    t.join("Bryn");
    t.players.iter_mut().for_each(|p| p.passive = true);
    t.run(0.3, |_| false);
    let id = t.players[1].id;
    // (They go down after the line is cut: nobody hears of it.)
    t.players[1].hero.downed = true;
    let seat = t.world.leave(id, Gone::Lost).unwrap();
    let sheet = t.players[1].hero.save.sheet.clone();
    assert_eq!(t.world.join(sheet, false, Some(seat)).unwrap(), id);
    t.run(0.2, |_| false);
    let friend = t.players[0].mirror.friends.get(&id).unwrap();
    assert!(friend.info.downed);
    t.players[0].hero.downed = true;
    t.world.handle(PlayerId(0), ClientMsg::Downed);
    assert!(t.run(15.0, |t| t.players.iter().all(|p| !p.hero.downed)));
}
