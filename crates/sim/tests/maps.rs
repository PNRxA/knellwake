//! Every map of the campaign as it is in the game: played alone, and by four, one of whom comes
//! later and one of whom, the host, leaves in the middle. All of its story can be done all the same.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

/// Bots who look at everything play this area until nothing is left to be done in it.
fn plays(c: &std::sync::Arc<Content>, area: &AreaDef, four: bool) -> (f32, u32) {
    let mut t = Table::with(c.clone(), 40 + u64::from(area.id));
    let mut rng = geom::Rng::new(9);
    let mut comes = |t: &mut Table, name: &str| {
        let id = t.join(name);
        let p = t.players.last_mut().unwrap();
        p.hero.save.sheet.level = area.level;
        p.hero.dress();
        p.hero.hp = p.hero.stats.hp;
        (p.bot.explore, p.bot.thorough, p.bot.lapse) = (true, true, 0.25);
        // What one has learned and found by then. (Without a branch a bot spends no points: once it
        // stood in a map for level 21 with none of its skills, and the map seemed far too hard.)
        p.bot.branch = Some([Branch::Blade, Branch::Bell, Branch::Rose][usize::from(id.0) % 3]);
        let n = (2 * u32::from(area.level)).min(14) * u32::from(area.level > 1);
        let bag = (0..n).filter_map(|_| loot::roll(&c.loot, area.level, (0, 1.0), &mut rng));
        p.bag = bag.collect();
        t.world.open_ways(&[(area.id, 1)]);
        t.world.handle(
            id,
            ClientMsg::Travel {
                area: area.id,
                way: 0,
            },
        );
        id
    };
    let host = comes(&mut t, "Ada");
    if four {
        comes(&mut t, "Bryn");
        comes(&mut t, "Cass");
    }
    t.run(0.5, |_| false);
    let done = |t: &Table| {
        let m = &t.players[0].mirror;
        let all = (1u64 << area.groups.len()) - 1;
        let story = area.events.iter().enumerate().filter(|(_, e)| e.story);
        let mut story =
            story.map(|(i, _)| m.events.get(i).is_some_and(|e| e.0 == EventState::Done));
        m.area.area == area.id && u64::from(m.area.cleared) == all && story.all(|d| d)
    };
    let mut downs = 0;
    if four {
        t.run(60.0, |_| false);
        comes(&mut t, "Dorn");
        t.run(60.0, |_| false);
        downs += t.players[0].downs;
        t.leave(host);
    }
    let ok = t.run(1500.0, done);
    let p = &t.players[0];
    assert!(
        ok,
        "{} ({}): cleared {:b}, events {:?} {:?}, at {:?}",
        area.key,
        if four { "four" } else { "alone" },
        p.mirror.area.cleared,
        p.mirror.events,
        p.mirror.errands,
        p.hero.pos
    );
    (
        t.time,
        downs + t.players.iter().map(|p| p.downs).sum::<u32>(),
    )
}

/// Maps of an act that is not in the release are not played, until it is.
fn act(n: u8, four: bool) {
    if !Content::game().unwrap().released(n) {
        return println!("act {n} is shut");
    }
    let c = Content::everything().unwrap();
    for a in c
        .areas
        .iter()
        .filter(|a| a.def.act == n && !a.def.groups.is_empty() && !a.def.side)
    {
        let (secs, downs) = plays(&c, &a.def, four);
        println!("{}, four {four}: {secs:.0} s, {downs} downs", a.def.key);
    }
}

#[test]
fn the_first_act_alone() {
    act(1, false);
}

#[test]
fn the_first_act_with_people_coming_and_going() {
    act(1, true);
}

#[test]
fn the_second_act_alone() {
    act(2, false);
}

#[test]
fn the_second_act_with_people_coming_and_going() {
    act(2, true);
}

#[test]
fn the_third_act_alone() {
    act(3, false);
}

#[test]
fn the_third_act_with_people_coming_and_going() {
    act(3, true);
}

/// Side places have no fire of their own: whoever comes in gets everything that is there.
#[test]
fn the_side_places() {
    let c = Content::everything().unwrap();
    let all = [
        include_str!("../../../godot/data/root_cellar.json"),
        include_str!("../../../godot/data/hollow_elm.json"),
        include_str!("../../../godot/data/captains_cabin.json"),
        include_str!("../../../godot/data/school.json"),
    ];
    assert_eq!(c.areas.iter().filter(|a| a.def.side).count(), all.len());
    let game = Content::game().unwrap();
    for text in all {
        let c = Content::alone(text).unwrap();
        if !game.released(c.areas[0].def.act) {
            continue;
        }
        let mut t = Table::with(c, 5);
        t.join("Ada");
        let p = &mut t.players[0];
        p.hero.save.sheet.level = 10;
        p.hero.dress();
        p.hero.hp = p.hero.stats.hp;
        (p.bot.explore, p.bot.thorough) = (true, true);
        let done = |t: &Table| {
            let m = &t.players[0].mirror;
            m.events.iter().all(|e| e.0 == EventState::Done)
        };
        assert!(t.run(200.0, done), "{:?}", t.players[0].hero.pos);
    }
}
