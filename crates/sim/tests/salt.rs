//! The people of Saltmere: salt, ropes, oars and high water.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::trial::FRAME;
use knell_sim::*;

const AREA: u8 = 99;
const DRY: &str = r#""exits": []"#;
/// Low for 10 s, high from 14 to 34; all wet but a mound at (4, 0).
const TIDE: &str = r#""tide": { "low": 10, "rise": 4, "high": 20, "fall": 4 },
    "flats": [ { "shape": { "poly": [[0,-14],[60,-14],[60,14],[0,14]] }, "wade": 0.3, "deep": 9, "without": [ { "circle": [4, 0, 3] } ] } ]"#;

/// A long field with one player who does nothing by themselves. `more`: what else there is.
fn field(more: &str) -> Table {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [4, 0],
        "walk": [ {{ "poly": [[0,-14],[60,-14],[60,14],[0,14]] }} ],
        "waypoints": [ {{ "key": "in", "at": [4, 0] }} ], "groups": [], {more} }}"#
    );
    let mut t = Table::with(Content::alone(&text).unwrap(), 3);
    t.world.open_ways(&[(AREA, 1)]);
    let id = t.join("Ada");
    t.world.handle(id, ClientMsg::Travel { area: AREA, way: 0 });
    let p = &mut t.players[0];
    p.passive = true;
    p.hero.save.sheet.level = 20;
    p.hero.dress();
    p.hero.hp = p.hero.stats.hp;
    t.run(0.3, |_| false);
    t
}

fn put(t: &mut Table, kind: &str, x: f32, z: f32) -> EnemyId {
    t.world.put(AREA, kind, v2(x, z)).unwrap()
}

fn foe(t: &Table, id: EnemyId) -> &Foe {
    t.world.foes(AREA).iter().find(|f| f.id == id).unwrap()
}

fn go(t: &mut Table, secs: f32, go: V2, dodge: bool) {
    for i in 0..(secs / FRAME) as u32 {
        let aim = t.players[0].hero.pos + go;
        let dodge = dodge && i == 0;
        let input = Input {
            go,
            aim,
            dodge,
            ..Input::default()
        };
        t.players[0].input = Some(input);
        t.frame();
    }
}

/// Runs on, and nobody dies of it.
fn live(t: &mut Table, secs: f32, until: impl Fn(&Table) -> bool) -> bool {
    (0..(secs / FRAME) as u32).any(|_| {
        let h = &mut t.players[0].hero;
        h.hp = h.stats.hp;
        t.frame();
        until(t)
    })
}

fn hit(t: &mut Table, enemy: EnemyId, damage: u16, stagger: u8) {
    let m = ClientMsg::Hit {
        enemy,
        source: 0,
        damage,
        stagger,
        crit: false,
        dir: Angle(0),
        push: 0,
    };
    let id = t.players[0].id;
    t.world.handle(id, m);
}

#[test]
fn whom_a_saint_sees_grows_a_crust_and_cover_or_water_take_it_off() {
    let layers = |t: &Table| t.players[0].hero.layers();
    let mut t = field(r#""block": [ { "wall": [12, -6, 12, -2, 1] } ]"#);
    let saint = put(&mut t, "salt_saint", 13.0, 0.0);
    let seen = live(&mut t, 5.0, |t| layers(t) == 2);
    assert!(seen, "in sight");
    let walks = |t: &mut Table, x: f32| {
        let was = t.players[0].hero.pos;
        go(t, 0.5, v2(x, 0.0), false);
        t.players[0].hero.pos.dist(was)
    };
    let slow = walks(&mut t, 1.0);
    // Behind the wall it crumbles.
    t.players[0].hero.pos = v2(9.0, -8.0);
    assert!(live(&mut t, 6.0, |t| layers(t) == 0), "out of sight");
    assert!(walks(&mut t, -1.0) > slow * 1.1, "and walks as before");
    // Whoever stays is hurt by the fifth, and it begins anew.
    t.players[0].hero.pos = v2(6.0, 0.0);
    assert!(live(&mut t, 12.0, |t| layers(t) == 4));
    let hurt = t.players[0].hurt;
    assert!(live(&mut t, 3.0, |t| layers(t) == 0), "it bursts");
    let part = (t.players[0].hurt - hurt) / t.players[0].hero.stats.hp;
    assert!(part > 0.05, "{part}");
    assert!(foe(&t, saint).pos.dist(v2(13.0, 0.0)) < 0.1, "it stands");
    // Water washes it off, and after the highest water the saint is somewhere else.
    let mut t = field(TIDE);
    let saint = put(&mut t, "salt_saint", 13.0, 0.0);
    assert!(live(&mut t, 8.0, |t| layers(t) >= 2));
    let stood = foe(&t, saint).pos;
    t.players[0].hero.pos = v2(9.0, 0.0);
    assert!(live(&mut t, 12.0, |t| layers(t) == 0), "washed off");
    let gone = |t: &Table| foe(t, saint).pos.dist(stood) > 1.0;
    assert!(live(&mut t, 12.0, gone), "gone");
}

#[test]
fn a_rope_holds_whoever_walks_is_dragged_by_a_dodge_and_can_be_cut() {
    let mut t = field(DRY);
    let man = put(&mut t, "wrackman", 9.5, 0.0);
    let tied = |t: &Table| t.players[0].hero.tied.is_some();
    assert!(live(&mut t, 12.0, tied), "caught by standing still");
    t.run(0.3, |_| false);
    assert_eq!(t.players[0].mirror.ties.get(&PlayerId(0)), Some(&man));
    // Whoever walks gets no farther than the rope is long. (A little, for what is on its way.)
    let off = |t: &Table| t.players[0].hero.pos - foe(t, man).pos;
    t.players[0].hero.pos = foe(&t, man).pos + v2(5.0, 0.0);
    go(&mut t, 1.2, v2(1.0, 0.0), false);
    assert!(tied(&t) && off(&t).len() < 6.9, "{}", off(&t).len());
    // A dodge drags him.
    let was = foe(&t, man).pos;
    let dir = off(&t).unit();
    go(&mut t, 0.7, dir, true);
    let dragged = (foe(&t, man).pos - was).dot(dir);
    assert!(dragged > 0.8, "{dragged}");
    // Three blows cut it.
    let mut free = false;
    for _ in 0..400 {
        let (h, at) = (&t.players[0].hero, foe(&t, man).pos);
        let near = h.pos.dist(at) < 1.8;
        let go = if near { V2::ZERO } else { (at - h.pos).unit() };
        let input = Input {
            go,
            aim: at,
            attack: near,
            ..Input::default()
        };
        t.players[0].input = Some(input);
        free = live(&mut t, FRAME * 1.5, |t| !tied(t));
        if free {
            break;
        }
    }
    assert!(free, "cut");
    t.run(0.3, |_| false);
    assert!(t.players[0].mirror.ties.is_empty(), "and everybody knows");
    // And whoever dies takes his rope with him.
    assert!(live(&mut t, 20.0, tied), "once more");
    hit(&mut t, man, 60_000, 0);
    t.run(0.5, |_| false);
    assert!(!tied(&t) && t.players[0].mirror.ties.is_empty());
}

#[test]
fn a_crew_keeps_its_rows_strikes_side_after_side_and_loses_the_count() {
    let mut t = field(DRY);
    let place = |i: usize| (18.0 + (i / 2) as f32, (i % 2) as f32 * 2.0 - 1.0);
    let crew: Vec<EnemyId> = (0..8)
        .map(|i| put(&mut t, "oarsman", place(i).0, place(i).1))
        .collect();
    live(&mut t, 6.0, |_| false);
    let places: Vec<V2> = crew.iter().map(|i| foe(&t, *i).pos).collect();
    let middle = places.iter().fold(V2::ZERO, |a, p| a + *p) * 0.125;
    let far = places.iter().map(|p| p.dist(middle)).fold(0.0, f32::max);
    assert!(far < 3.2, "together: {far}");
    assert!(middle.x < 17.5, "on its way: {middle:?}");
    let kind = t.content.foes.iter().find(|f| f.key == "oarsman");
    let kind = kind.unwrap().id;
    let strokes = |t: &Table| -> Vec<(u32, usize)> {
        let one = |m: &ServerMsg| match m {
            ServerMsg::Telegraph {
                at,
                enemy,
                kind: k,
                attack: 0,
                ..
            } if *k == kind => Some((*at, crew.iter().position(|c| c == enemy)? % 2)),
            _ => None,
        };
        t.players[0].heard.iter().filter_map(one).collect()
    };
    t.players[0].heard.clear();
    live(&mut t, 16.0, |_| false);
    let all = strokes(&t);
    assert!(all.len() >= 6, "{all:?}");
    // Each side as one, and the other one 1.2 s later, or in the next count.
    for w in all.windows(2) {
        let same = w[1].0 - w[0].0 < 100;
        assert!(!same || w[0].1 == w[1].1, "{all:?}");
        assert!(same || w[1].0 - w[0].0 >= 1100, "{all:?}");
    }
    // Two of them off balance: nobody counts any more.
    hit(&mut t, crew[0], 1, 250);
    hit(&mut t, crew[1], 1, 250);
    live(&mut t, 0.2, |_| false);
    t.players[0].heard.clear();
    live(&mut t, 4.0, |_| false);
    let rows = strokes(&t);
    let whole = rows.windows(4).any(|w| w[3].0 - w[0].0 < 100);
    assert!(!whole, "{rows:?}");
}

#[test]
fn a_buoyman_is_out_of_reach_until_the_ebb_or_a_pouring() {
    let mut t = field(TIDE);
    let man = put(&mut t, "buoyman", 8.0, 0.0);
    let strike = |t: &mut Table| {
        let was = foe(t, man).hp;
        hit(t, man, 10, 0);
        t.run(0.1, |_| false);
        was - foe(t, man).hp > 5.0
    };
    let aloft = |t: &Table| t.players[0].mirror.foes[&man].aloft;
    assert!(strike(&mut t) && !aloft(&t), "at low water");
    live(&mut t, 16.0, |_| false);
    assert!(aloft(&t) && !strike(&mut t), "at high water");
    let pour = ClientMsg::Pour {
        pos: foe(&t, man).pos.into(),
        radius: 40,
        damage: 1,
        crack: 0,
        small: false,
    };
    let id = t.players[0].id;
    t.world.handle(id, pour);
    t.run(0.3, |_| false);
    assert!(!aloft(&t) && strike(&mut t), "his bowl has answered");
    live(&mut t, 6.0, |_| false);
    assert!(aloft(&t), "up again");
    live(&mut t, 16.0, |_| false);
    assert!(!aloft(&t) && strike(&mut t), "the ebb");
}

#[test]
fn the_harbourmaster_opens_pools_and_is_helpless_in_one() {
    let pools = r#""gates": [
        { "key": "north", "wall": [0,0,0,0,0], "after": [], "pool": { "poly": [[0,-14],[16,-14],[16,0],[0,0]] }, "lever": { "at": [30, -5], "radius": 1.5, "hold": 1, "shut": 8, "again": 0 } },
        { "key": "south", "wall": [0,0,0,0,0], "after": [], "pool": { "poly": [[0,0.5],[16,0.5],[16,14],[0,14]] }, "lever": { "at": [30, 5], "radius": 1.5, "hold": 1, "shut": 8, "again": 0 } } ]"#;
    let mut t = field(pools);
    let c = t.content.clone();
    let wet = |t: &Table, z| t.players[0].mirror.depth(&c, v2(8.0, z)) > Depth::Dry;
    let lies = |t: &Table, id| foe(t, id).act == Act::Stagger;
    assert!(!wet(&t, -6.0) && !wet(&t, 6.0), "dry at first");
    // Not where he stands himself, but where I am.
    t.players[0].hero.pos = v2(8.0, -6.0);
    let man = put(&mut t, "harbourmaster", 20.0, -6.0);
    assert!(live(&mut t, 30.0, |t| wet(t, -6.0)), "he fills it");
    assert!(!wet(&t, 6.0), "only one of them");
    assert!(live(&mut t, 10.0, |t| !wet(t, -6.0)), "it runs dry again");
    // Somebody turns the wheel while he stands in it.
    let inside = |t: &Table| foe(t, man).pos.x < 10.5 && !wet(t, -6.0) && !lies(t, man);
    assert!(live(&mut t, 40.0, inside), "he comes in when it is dry");
    t.players[0].hero.pos = v2(30.0, -5.0);
    assert!(live(&mut t, 3.0, |t| lies(t, man)), "helpless");
}

#[test]
fn the_eel_father_can_be_hurt_only_when_he_lies_there() {
    let mut t = field(DRY);
    let eel = put(&mut t, "eel_father", 12.0, 0.0);
    let (mut bites, mut was) = (0, false);
    for _ in 0..60 * 60 {
        hit(&mut t, eel, 50, 0);
        live(&mut t, FRAME * 1.5, |_| false);
        let f = foe(&t, eel);
        if f.act == Act::Stagger {
            break;
        }
        assert_eq!(f.hp, f.hp_max, "below");
        let strikes = f.act == Act::Strike;
        bites += u32::from(strikes && !was);
        was = strikes;
    }
    assert_eq!(bites, 3);
    hit(&mut t, eel, 50, 0);
    t.frame();
    assert!(foe(&t, eel).hp < foe(&t, eel).hp_max);
}

/// Water never takes anybody out of the game: whoever comes at the flood stands on dry ground, and
/// whoever goes down on the flats is washed ashore, where a friend gets at them.
#[test]
fn a_guest_at_the_flood_and_a_friend_who_is_down() {
    let deep = TIDE.replace("\"deep\": 9", "\"deep\": 0.6");
    let mut t = field(&deep);
    live(&mut t, 15.0, |_| false);
    // The host stands far out, on the way to the shore.
    t.players[0].hero.pos = v2(26.0, 5.0);
    t.run(0.1, |_| false);
    let c = t.content.clone();
    let depth = |t: &Table, i: usize| {
        let p = &t.players[i];
        p.mirror.depth(&c, p.hero.pos)
    };
    assert_eq!(depth(&t, 0), Depth::Deep);
    let bryn = t.join("Bryn");
    t.players[1].passive = true;
    t.run(0.3, |_| false);
    assert_eq!(t.players[1].mirror.area.area, AREA);
    assert_eq!(depth(&t, 1), Depth::Dry, "{:?}", t.players[1].hero.pos);
    // And whoever follows a friend.
    t.players[0].hero.pos = v2(30.0, 5.0);
    let to = ClientMsg::Follow {
        friend: PlayerId(0),
    };
    t.run(0.1, |_| false);
    t.world.handle(bryn, to);
    t.run(0.2, |_| false);
    assert_eq!(depth(&t, 1), Depth::Dry);
    // Down on the flats while the water rises.
    t.run(20.0, |t| t.players[0].mirror.level(&c) < 0.1);
    let far = v2(18.0, 6.0);
    t.players[1].hero.pos = far;
    t.run(0.2, |_| false);
    t.players[1].hero.hp = 0.5;
    let saint = put(&mut t, "cockler", 19.0, 6.0);
    assert!(t.run(20.0, |t| t.players[1].hero.downed));
    hit(&mut t, saint, 60_000, 0);
    let ashore = |t: &Table| {
        let p = &t.players[1];
        p.hero.pos.dist(far) > 4.0
            && c.area(AREA).unwrap().waters.depth(p.hero.pos, 1.0) == Depth::Dry
    };
    t.players[0].hero.pos = v2(3.0, 0.0);
    assert!(live(&mut t, 40.0, ashore), "{:?}", t.players[1].hero.pos);
    // The friend helps them up, at high water.
    for _ in 0..60 * 12 {
        let (h, at) = (&t.players[0].hero, t.players[1].hero.pos);
        let off = at - h.pos;
        let near = off.len() < 1.4;
        let go = if near { V2::ZERO } else { off.unit() };
        let input = Input {
            go,
            aim: at,
            help: near,
            ..Input::default()
        };
        t.players[0].input = Some(input);
        t.frame();
        if !t.players[1].hero.downed {
            return;
        }
    }
    panic!("nobody helps them up");
}

#[test]
fn with_three_somebody_comes_who_wants_an_answer() {
    let more = r#""helpers": ["creelman"], "exits": []"#;
    let text = |g: &str| {
        format!(
            r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [4, 0],
            "walk": [ {{ "poly": [[0,-14],[60,-14],[60,14],[0,14]] }} ],
            "waypoints": [ {{ "key": "in", "at": [4, 0] }} ], "groups": [ {g} ], {more} }}"#
        )
    };
    let pack = r#"{ "key": "a", "zone": [55, 0, 4], "rest": [4, 0], "waves": [[{ "foe": "gaunt", "n": 4, "at": [55, 0], "within": 2 }]] }"#;
    for (players, n) in [(2, 0), (3, 1), (4, 1)] {
        let c = Content::alone(&text(pack)).unwrap();
        let mut t = Table::with(c.clone(), 3);
        for i in 0..players {
            t.join(["Ada", "Bryn", "Cass", "Dorn"][i]);
            t.players[i].passive = true;
        }
        t.run(0.5, |_| false);
        for p in &mut t.players {
            p.hero.pos = v2(40.0, 0.0);
        }
        t.run(0.5, |_| false);
        let man = c.foe_index("creelman").unwrap();
        let there = t.world.foes(AREA).iter().filter(|f| f.def == man).count();
        assert_eq!(there, n, "with {players}");
    }
}
