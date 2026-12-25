//! Things that move when somebody touches them: walls that fall, barrels that roll.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn field(more: &str) -> Table {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "level": 1, "start": [2, 0],
        "walk": [ {{ "poly": [[0,-12],[60,-12],[60,12],[0,12]] }} ],
        "waypoints": [ {{ "key": "in", "at": [2, 0] }} ], {more} }}"#
    );
    let mut t = Table::with(Content::alone(&text).unwrap(), 3);
    t.world.open_ways(&[(99, 1)]);
    let id = t.join("Ada");
    t.world.handle(id, ClientMsg::Travel { area: 99, way: 0 });
    t.players[0].passive = true;
    t.run(0.3, |_| false);
    t
}

const WALL: &str = r#""groups": [], "topples": [ { "at": [30, -4], "turn": 0, "many": 3, "wait": 1.2, "near": 5, "damage": 30 } ]"#;

#[test]
fn a_wall_creaks_falls_once_and_lies_there() {
    let mut t = field(WALL);
    let open = |t: &Table, z: f32| {
        let g = &t.content.areas[0].ground;
        g.clearance(v2(30.0, z), t.players[0].mirror.area.open) > 0.3
    };
    assert!(open(&t, -2.3), "one can stand in front of it");
    let foe = t.world.put(99, "penitent", v2(32.0, -2.4)).unwrap();
    let hp = |t: &Table| {
        t.world
            .foes(99)
            .iter()
            .find(|f| f.id == foe)
            .map_or(0.0, |f| f.hp)
    };
    let had = hp(&t);
    let me = &mut t.players[0].hero;
    (me.pos, me.hp) = (v2(30.0, -2.0), 100.0);
    t.run(1.1, |_| false);
    let marks = t.players[0].mirror.dangers.len();
    assert_eq!(marks, 3, "it is announced");
    assert!(t.players[0].hero.hp >= 100.0 && open(&t, -2.3));
    t.run(1.0, |_| false);
    assert!(t.players[0].hero.hp < 80.0, "under it");
    assert!(hp(&t) < had, "friend and foe");
    assert!(!open(&t, -2.3), "it lies there");
    assert!(
        t.content.areas[0]
            .ground
            .clearance(t.players[0].hero.pos, t.players[0].mirror.area.open)
            > 0.2
    );
    // And only once.
    let left = t.players[0].hero.hp;
    t.players[0].hero.pos = v2(30.0, 1.0);
    t.run(4.0, |_| false);
    assert!(t.players[0].hero.hp >= left);
}

#[test]
fn a_wall_that_would_cut_something_off_is_refused() {
    let shut = r#""block": [ { "poly": [[28,-12],[32,-12],[32,-4],[28,-4]] }, { "poly": [[28,0],[32,0],[32,12],[28,12]] } ],
        "groups": [ { "key": "g", "zone": [50, 0, 5], "rest": [2, 0], "waves": [[{ "foe": "gaunt", "at": [50, 0] }]] } ],
        "topples": [ { "at": [30, -3.8], "turn": 0, "many": 2, "wait": 1.2, "near": 5, "damage": 30 } ]"#;
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "level": 1, "start": [2, 0],
        "walk": [ {{ "poly": [[0,-12],[60,-12],[60,12],[0,12]] }} ], {shut} }}"#
    );
    let why = Content::alone(&text).unwrap_err().to_string();
    assert!(why.contains("cuts off"), "{why}");
}

/// It rolls away from whoever strikes it, over those who stand there, and breaks at the wall.
#[test]
fn a_barrel_rolls_the_way_it_is_struck() {
    let mut t = field(r#""groups": []"#);
    let barrel = t.world.put(99, "wine_barrel", v2(30.0, 0.0)).unwrap();
    let there = |t: &Table, id| {
        t.world
            .foes(99)
            .iter()
            .find(|f| f.id == id)
            .map(|f| (f.pos, f.hp))
    };
    let gaunt = t.world.put(99, "penitent", v2(36.0, 0.3)).unwrap();
    let aside = t.world.put(99, "penitent", v2(36.0, 6.0)).unwrap();
    let had = there(&t, gaunt).unwrap().1;
    t.players[0].hero.pos = v2(28.5, 0.0);
    let hit = ClientMsg::Hit {
        enemy: barrel,
        source: 0,
        damage: 20,
        stagger: 5,
        crit: false,
        dir: Angle::new(0.0),
        push: 4,
    };
    t.world.handle(PlayerId(0), hit);
    let mut far = 0.0f32;
    t.run(3.0, |t| {
        far = far.max(there(t, barrel).map_or(0.0, |b| b.0.x));
        there(t, barrel).is_none()
    });
    assert!(far > 38.0, "{far}");
    assert!(there(&t, barrel).is_none(), "it breaks in the end");
    let now = there(&t, gaunt).map_or(0.0, |g| g.1);
    assert!(now < had - 40.0, "{had} {now}");
    assert_eq!(there(&t, aside).unwrap().1, had, "not in its way");
}
