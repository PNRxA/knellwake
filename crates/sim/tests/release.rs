//! Where this release ends: after Old Harrow the way to the sea is shut, by whoever hosts, and one
//! can go on playing. The next one opens it for whoever stands there.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

/// The switch: `released` of the third act in `growth.json`. With it these tests are done.
fn shut() -> Option<std::sync::Arc<Content>> {
    let c = Content::game().unwrap();
    (!c.released(3)).then_some(c)
}

/// A character saved by a bot of the first release after it had taken up the second clapper. Never
/// change this file: such characters exist.
const AT_THE_END: &str = include_str!("data/save_act2_end.json");

fn of(c: &Content, key: &str) -> (usize, u8) {
    let i = c.areas.iter().position(|a| a.def.key == key).unwrap();
    (i, c.areas[i].def.id)
}

fn table(c: &std::sync::Arc<Content>, save: &Save) -> Table {
    let mut t = Table::with(c.clone(), 5);
    t.world.begin(save);
    t.join("Ada");
    let p = &mut t.players[0];
    p.hero = Hero::new(c.clone(), save.clone(), 3);
    p.bot.explore = true;
    t.run(0.5, |_| false);
    t
}

/// The gate to the sea, as a bit.
fn gate(c: &Content) -> u32 {
    let hill = c.areas[of(c, "threshing_hill").0].def.gates.iter();
    1 << hill.clone().position(|g| g.key == "to_sea").unwrap()
}

/// Up to Old Harrow, and what comes after him. `KEEP=file` writes the character.
#[test]
fn the_second_act_has_an_end() {
    let Some(c) = shut() else { return };
    let (i, hill) = of(&c, "threshing_hill");
    let def = &c.areas[i].def;
    let boss = def
        .groups
        .iter()
        .position(|g| g.key == "threshing")
        .unwrap();
    let mut save = Save::default();
    save.sheet.level = def.level + 2;
    save.at = Some((hill, 1));
    save.ways = vec![(20, 1), (hill, 0b111)];
    save.quiet = vec![(0, hill, ((1u32 << def.groups.len()) - 1) & !(1 << boss))];
    save.story = [("threshing_hill/posts", 0), ("threshing_hill/price", 0)]
        .map(|(k, v)| (k.to_string(), v))
        .into();
    let mut t = table(&c, &save);
    let mut rng = geom::Rng::new(4);
    let p = &mut t.players[0];
    p.bot.branch = Some(Branch::Blade);
    let bag = (0..14).filter_map(|_| loot::roll(&c.loot, def.level, (0, 1.0), &mut rng));
    p.bot.tidy(&c, &mut p.hero, bag.collect());
    let osk = |t: &Table| {
        let all = t.players[0].mirror.people(&c, t.players[0].hero.pos);
        let osk = all.into_iter().find(|p| p.0.who == "osk");
        osk.map(|p| p.1.unwrap().text.clone())
    };
    assert_eq!(osk(&t), None);
    let down = |t: &Table| t.players[0].mirror.area.cleared >> boss & 1 == 1;
    assert!(t.run(900.0, down), "Old Harrow stands");
    t.run(0.3, |_| false);
    assert_eq!(osk(&t).as_deref(), Some("act2/osk_fog"));
    // The last step of the story can be done, and is kept.
    let clapper = def.event("clapper").unwrap() as u8;
    let taken = |t: &Table| t.players[0].mirror.story.contains_key(&(hill, clapper));
    assert!(t.run(120.0, taken), "the clapper is not taken");
    assert_eq!(osk(&t).as_deref(), Some("act2/osk_wait"));
    // Nobody gets on, however long they stay.
    t.run(60.0, |_| false);
    let m = &t.players[0].mirror;
    assert_eq!((m.area.area, m.area.open & gate(&c)), (hill, 0));
    assert_eq!(t.players[0].hero.save.tier, 1);
    // And they can go back, and do what is left there.
    let back = ClientMsg::Travel { area: 20, way: 0 };
    t.world.handle(PlayerId(0), back);
    let done = t.run(3.0, |t| t.players[0].mirror.area.area == 20);
    assert!(done, "no way back");
    let save = &t.players[0].hero.save;
    assert!(save.story.contains_key("threshing_hill/clapper"));
    if let Ok(f) = std::env::var("KEEP") {
        let mut save = save.clone();
        save.at = Some((hill, 3));
        std::fs::write(f, save.write()).unwrap();
    }
}

/// The host lets nobody into an act that is shut: not on foot, by a waypoint, from an old save, as
/// a friend, or as the one who goes on with a lost world.
#[test]
fn nobody_gets_past_the_end() {
    let Some(c) = shut() else { return };
    let mut save = Save::read(&c, AT_THE_END).unwrap();
    // (A save that knows waypoints of the third act, and rested there.)
    let later: Vec<_> = c.areas.iter().filter(|a| a.def.act > 2).collect();
    let quiet = save.ways.clone();
    save.ways.extend(later.iter().map(|a| (a.def.id, u32::MAX)));
    save.at = Some((of(&c, "dunes").1, 0));
    let mut t = table(&c, &save);
    let open = |t: &Table| c.released(c.area(t.players[0].mirror.area.area).unwrap().def.act);
    assert!(open(&t) && !quiet.is_empty());
    t.join("Bryn");
    t.players.iter_mut().for_each(|p| p.passive = true);
    t.run(0.5, |_| false);
    for a in &later {
        for way in 0..a.def.waypoints.len() as u8 {
            for p in 0..2 {
                let go = ClientMsg::Travel {
                    area: a.def.id,
                    way,
                };
                t.world.handle(PlayerId(p), go);
            }
        }
    }
    // On foot: the way is walled off, and the place behind it leads nowhere.
    let (i, _) = of(&c, "threshing_hill");
    let hill = &c.areas[i];
    let exit = hill.def.exits.iter().find(|e| e.to == "dunes").unwrap();
    let top = hill.def.waypoints.iter().find(|w| w.key == "top").unwrap();
    let all = !gate(&c);
    let at = v2(exit.at[0], exit.at[1]);
    assert!(hill.ground.flow(top.at, all, 2000.0).next(at).is_none());
    assert!(
        hill.ground
            .flow(top.at, u32::MAX, 2000.0)
            .next(at)
            .is_some()
    );
    let go = ClientMsg::Follow {
        friend: PlayerId(0),
    };
    t.world.handle(PlayerId(1), go);
    t.run(1.0, |_| false);
    assert!(open(&t));
    assert!(later.iter().all(|a| t.world.foes(a.def.id).is_empty()));
    // A guest whose host is gone, with a world that stood there.
    for a in later {
        let there = AreaState {
            area: a.def.id,
            ..Default::default()
        };
        let none = Snapshot {
            at: 0,
            area: a.def.id,
            players: List::default(),
            enemies: List::default(),
        };
        let mut w = World::go_on(c.clone(), 3, 0, there, &none, (0, &[]));
        let id = w.join(save.sheet.clone(), true, None).unwrap();
        let mut in_it = Vec::new();
        w.step(0.1);
        for (to, m) in w.drain() {
            if let ServerMsg::Welcome { area, .. } | ServerMsg::Enter { area, .. } = m
                && to.includes(id)
            {
                in_it.push(area.area);
            }
        }
        assert!(!in_it.is_empty());
        for area in in_it {
            assert!(c.released(c.area(area).unwrap().def.act), "{area}");
        }
    }
}

/// With the next release: whoever was saved at the end finds the gate open and goes on.
#[test]
fn whoever_was_at_the_end_goes_on_to_the_sea() {
    let c = Content::everything().unwrap();
    let old: serde_json::Value = serde_json::from_str(AT_THE_END).unwrap();
    let save = Save::read(&c, AT_THE_END).unwrap();
    assert_eq!(old["sheet"]["level"], save.sheet.level);
    assert!(save.story.contains_key("threshing_hill/clapper"));
    let (hill, dunes) = (of(&c, "threshing_hill").1, of(&c, "dunes").1);
    assert_eq!(save.at.map(|a| a.0), Some(hill));
    let mut t = table(&c, &save);
    t.players[0].bot.branch = Some(Branch::Blade);
    let m = &t.players[0].mirror;
    assert_eq!((m.area.area, m.area.open & gate(&c)), (hill, gate(&c)));
    assert!(
        m.people(&c, t.players[0].hero.pos)
            .iter()
            .all(|p| p.0.who != "osk")
    );
    let there = t.run(300.0, |t| t.players[0].mirror.area.area == dunes);
    assert!(there, "stands at {:?}", t.players[0].hero.pos);
    let now = &t.players[0].hero.save;
    assert!(now.sheet.level >= save.sheet.level && now.gold >= save.gold);
    assert_eq!(now.worn.len(), save.worn.len());
    assert!(save.story.keys().all(|k| now.story.contains_key(k)));
}

/// Before the first release guests lost the steps that wait for a beaten group. Whoever lacks them has them again as soon as they
/// come into a world where they are done, and keeps them when they leave; whoever plays on alone can still do them.
#[test]
fn a_guest_who_lacks_the_barn_and_the_clapper_can_still_have_them() {
    let Some(c) = shut() else { return };
    let mut host = Save::read(&c, AT_THE_END).unwrap();
    let lost = [
        "tithe_barn/bar",
        "tithe_barn/flight",
        "threshing_hill/clapper",
    ];
    let done = lost.iter().map(|k| ((*k).to_string(), 0));
    host.story.extend(done);
    let mut mine = host.clone();
    mine.story.retain(|k, _| !lost.contains(&k.as_str()));
    let mut t = table(&c, &host);
    t.join("Bryn");
    t.players[1].hero = Hero::new(c.clone(), mine.clone(), 4);
    t.run(0.5, |_| false);
    let has = |s: &Save| lost.iter().all(|k| s.story.contains_key(*k));
    assert!(has(&t.players[1].hero.save));
    t.world.leave(PlayerId(1), Gone::Left);
    t.run(0.5, |_| false);
    assert!(has(&t.players[1].hero.save), "kept after leaving");
    // Alone: the barn is as it was before, and its steps are to be done.
    let (_, barn) = of(&c, "tithe_barn");
    mine.at = Some((barn, 0));
    let t = table(&c, &mine);
    let m = &t.players[0].mirror;
    let events = &c.area(barn).unwrap().def.events;
    for (e, now) in events.iter().zip(&m.events) {
        assert_eq!(now.0, EventState::Waiting, "{}", e.key);
    }
    assert_eq!(m.area.cleared, 0);
}
