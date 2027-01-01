//! Things that move when somebody touches them: walls that fall, barrels that roll.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

fn field(more: &str) -> Table {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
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
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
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
    assert!(now < had - 30.0, "{had} {now}");
    assert_eq!(there(&t, aside).unwrap().1, had, "not in its way");
}

fn at(t: &Table, id: EnemyId) -> V2 {
    let all = t.world.foes(99);
    all.iter().find(|f| f.id == id).map_or(V2::ZERO, |f| f.pos)
}

/// Harmless, until somebody pours: then they run away from it, over whoever stands there.
#[test]
fn cattle_run_away_from_a_pouring() {
    let mut t = field(r#""groups": []"#);
    let cow = t.world.put(99, "strawbeast", v2(30.0, 0.0)).unwrap();
    let foe = t.world.put(99, "penitent", v2(37.0, 0.0)).unwrap();
    t.players[0].hero.pos = v2(26.0, 0.0);
    let hp = |t: &Table| t.world.foes(99).iter().find(|f| f.id == foe).map(|f| f.hp);
    let had = hp(&t).unwrap();
    let from = at(&t, cow);
    let me = from - v2(4.0, 0.0);
    t.world.handle(
        PlayerId(0),
        ClientMsg::Pour {
            pos: me.into(),
            radius: 40,
            damage: 1,
            crack: 1,
            small: false,
        },
    );
    t.run(3.2, |_| false);
    let to = at(&t, cow);
    assert!(to.dist(me) > 12.0, "{from:?} {to:?}");
    assert!(hp(&t).is_none_or(|h| h < had), "over friend and foe");
    let grazes = at(&t, cow);
    t.run(5.0, |_| false);
    assert!(at(&t, cow).dist(grazes) < 9.0, "and then it only grazes");
}

/// The one who drives them stands behind them, and they come over the player.
#[test]
fn a_drover_sends_his_cattle_over_the_player() {
    let mut t = field(r#""groups": []"#);
    t.players[0].hero.pos = v2(24.0, 0.0);
    for z in [-2.0, 0.0, 2.0] {
        t.world.put(99, "strawbeast", v2(31.0, z));
    }
    t.world.put(99, "drover", v2(36.0, 0.0)).unwrap();
    let c = t.content.clone();
    let cow = c.foe_index("strawbeast").map(|i| c.foes[i].id).unwrap();
    let mut near = 0;
    t.run(14.0, |t| {
        let all = t.players[0].mirror.threats.iter();
        near = all.filter(|x| x.kind == cow && x.dir.x < -0.6).count();
        near > 0
    });
    assert!(near > 0, "somebody runs the player's way");
}

const POSTS: &str = r#""groups": [], "perches": [[30, 0], [38, 5], [38, -5]]"#;

/// Its feathers fly with the wind: beside it and behind it one is safe, until it has turned the
/// wind. Struck hard it sits somewhere else.
#[test]
fn a_weathercock_lives_by_the_wind() {
    let mut t = field(POSTS);
    let cock = t.world.put(99, "weathercock", v2(29.0, 0.0)).unwrap();
    assert!(at(&t, cock).dist(v2(30.0, 0.0)) < 0.1, "on its post");
    let c = t.content.clone();
    let def = &c.foes[c.foe_index("weathercock").unwrap()];
    t.players[0].hero.pos = v2(38.0, 0.0);
    let (mut feathers, mut crows, mut wind) = (0, 0, 0.0f32);
    let mut seen = 0;
    for k in 0..900 {
        // (First where it blows to, and then across it.)
        t.players[0].hero.pos = if k < 240 {
            v2(38.0, 0.0)
        } else {
            v2(30.0, 7.0)
        };
        t.players[0].hero.hp = 100.0;
        t.frame();
        let heard = &t.players[0].heard;
        for m in &heard[seen.min(heard.len())..] {
            if let ServerMsg::Telegraph { attack, dir, .. } = m {
                match def.attacks[usize::from(*attack)].key.as_str() {
                    "feathers" => {
                        let off = geom::turn(dir.radians(), wind).abs();
                        assert!(off < 0.1, "not with the wind");
                        feathers += 1;
                    }
                    _ => {
                        crows += 1;
                        assert!(k >= 240, "it has no reason to turn it");
                        wind += std::f32::consts::FRAC_PI_2;
                    }
                }
            }
        }
        seen = heard.len();
    }
    assert!(feathers > 3 && crows == 1, "{feathers} {crows}");
    let hit = ClientMsg::Hit {
        enemy: cock,
        source: 0,
        damage: 90,
        stagger: 5,
        crit: false,
        dir: Angle::new(0.0),
        push: 40,
    };
    t.world.handle(PlayerId(0), hit);
    t.run(3.0, |_| false);
    assert!(at(&t, cock).x > 37.9, "{:?}", at(&t, cock));
}

/// The inn's own cattle follow; a Pouring frightens them, and one fetches them again.
#[test]
fn whoever_is_led_can_be_frightened_and_fetched() {
    let mut t = field(
        r#""groups": [], "events": [ { "key": "cow", "name": "Cow", "text": "", "points": [[10, 0]], "radius": 3,
        "keep": 9999, "story": true, "lead": { "foe": "ribbon_cow", "to": [50, 0], "near": 9, "bolts": 12 } } ]"#,
    );
    let cow = |t: &Table| t.world.foes(99).first().map(|f| f.pos);
    t.players[0].hero.pos = v2(11.0, 0.0);
    t.run(0.5, |_| false);
    t.players[0].hero.pos = v2(18.0, 0.0);
    t.run(2.0, |_| false);
    let was = cow(&t).unwrap();
    assert!(was.x > 14.0, "it follows: {was:?}");
    let pour = ClientMsg::Pour {
        pos: v2(18.0, 0.0).into(),
        radius: 40,
        damage: 1,
        crack: 1,
        small: false,
    };
    t.world.handle(PlayerId(0), pour);
    t.run(3.0, |_| false);
    let now = cow(&t).unwrap();
    assert!(now.x < was.x - 6.0, "{was:?} {now:?}");
    t.players[0].hero.pos = now + v2(2.0, 0.0);
    for _ in 0..1500 {
        let Some(p) = cow(&t) else { break };
        t.players[0].hero.pos = v2((p.x + 3.0).min(50.0), 0.0);
        t.frame();
    }
    assert!(
        t.players[0].mirror.has_done(&t.content, "trial/cow"),
        "it is home"
    );
}

/// Left alone it only bumps; struck, it has wasps in it, and they follow. In a fire it is baked.
#[test]
fn a_windfall_is_better_left_alone() {
    let mut t = field(r#""groups": []"#);
    let one = t.world.put(99, "windfall", v2(33.0, 0.0)).unwrap();
    t.players[0].hero.pos = v2(30.0, 0.0);
    t.run(5.0, |_| false);
    assert!(at(&t, one).dist(v2(30.0, 0.0)) < 2.0, "it comes along");
    assert!(t.players[0].mirror.clouds.is_empty());
    let lost = t.players[0].hurt / t.players[0].hero.stats.hp;
    assert!(lost < 0.2, "it only bumps: {lost}");
    let m = &t.players[0].mirror;
    assert!(m.foes.values().any(|f| f.snap.kind == 56));
    let hit = |enemy| ClientMsg::Hit {
        enemy,
        source: 0,
        damage: 5,
        stagger: 5,
        crit: false,
        dir: Angle::new(0.0),
        push: 4,
    };
    t.world.handle(PlayerId(0), hit(one));
    assert!(t.run(1.0, |t| !t.players[0].mirror.clouds.is_empty()));
    assert!(at(&t, one) == V2::ZERO, "it is gone");
    t.players[0].hero.pos = v2(20.0, 0.0);
    let far = |t: &Table| {
        let m = &t.players[0].mirror;
        m.clouds.first().map(|c| c.pos(m.now).dist(v2(20.0, 0.0)))
    };
    let was = far(&t).unwrap();
    t.run(1.5, |_| false);
    assert!(far(&t).unwrap() < was - 3.0, "they follow");
    assert!(t.run(6.0, |t| t.players[0].mirror.clouds.is_empty()));
}

/// He strikes hard and somewhere: his friends had better not stand there.
#[test]
fn a_toper_hits_his_friends() {
    let mut t = field(r#""groups": []"#);
    t.world.put(99, "toper", v2(32.0, 0.0)).unwrap();
    for k in 0..5 {
        t.world.put(99, "penitent", v2(32.0, -2.0 + k as f32));
    }
    let hp = |t: &Table| -> f32 {
        let all = t.world.foes(99).iter();
        all.filter(|f| t.content.foes[f.def].key == "penitent")
            .map(|f| f.hp)
            .sum()
    };
    let had = hp(&t);
    for _ in 0..1200 {
        t.players[0].hero.pos = v2(30.0, 0.0);
        t.players[0].hero.hp = 100.0;
        t.frame();
    }
    assert!(hp(&t) < had * 0.9, "{had} {}", hp(&t));
}

/// Whoever stands at the wheel shuts the ford for a while; it opens again by itself.
#[test]
fn a_sluice_shuts_a_ford_for_a_while() {
    let mut t = field(
        r#""groups": [], "gates": [ { "key": "ford", "wall": [30, -12, 30, 12, 3], "after": [],
        "lever": { "at": [10, 0], "radius": 1.5, "hold": 1, "shut": 5, "again": 3 } } ]"#,
    );
    let open = |t: &Table| t.players[0].mirror.area.open & 1 == 1;
    assert!(open(&t));
    let foe = t.world.put(99, "gaunt", v2(30.0, 0.0)).unwrap();
    t.players[0].hero.pos = v2(10.0, 0.0);
    assert!(t.run(1.6, |t| !open(t)), "shut");
    let p = at(&t, foe);
    let room = t.content.areas[0].ground.clearance(p, 0);
    assert!(room > 0.25, "nobody stays in it: {p:?}");
    // (Standing there on and on does not keep it shut.)
    assert!(t.run(6.0, open), "and open again");
    assert!(!t.run(2.0, |t| !open(t)));
    assert!(t.run(3.0, |t| !open(t)), "once more");
}

/// The Reeve takes with each blow, and counts when his scales are full. Struck while he does,
/// everybody has it back and more; and it is never lost, whatever happens.
#[test]
fn the_reeve_takes_counts_and_spills() {
    let mut t = field(r#""groups": []"#);
    let reeve = t.world.put(99, "the_reeve", v2(33.0, 0.0)).unwrap();
    let c = t.content.clone();
    let count = c.foes[c.foe_index("the_reeve").unwrap()]
        .attacks
        .iter()
        .position(|a| a.key == "count")
        .unwrap() as u8;
    t.players[0].hero.save.gold = 1000;
    let counts = |t: &Table| {
        let all = t.players[0].mirror.threats.iter();
        all.filter(|x| x.attack == count && x.until.is_none())
            .count()
            > 0
    };
    let mut least = 1000;
    let mut began = false;
    for _ in 0..60 * 90 {
        let p = &mut t.players[0];
        (p.hero.pos, p.hero.hp) = (v2(30.0, 0.0), 9999.0);
        t.frame();
        let s = &t.players[0].hero.save;
        assert_eq!(s.gold + s.weighed, 1000, "it is in his scales");
        least = least.min(s.gold);
        if counts(&t) {
            began = true;
            break;
        }
    }
    assert!(began && least < 700, "{least}");
    assert_eq!(t.players[0].mirror.scales.get(&reeve), Some(&SCALES));
    // (What is in the scales is saved as ours.)
    let text = t.players[0].hero.save.write();
    assert_eq!(Save::read(&c, &text).unwrap().gold, 1000);
    let light = |stagger| ClientMsg::Hit {
        enemy: reeve,
        source: 0,
        damage: 9,
        stagger,
        crit: false,
        dir: Angle::new(0.0),
        push: 0,
    };
    t.world.handle(PlayerId(0), light(6));
    t.run(0.2, |_| false);
    assert!(t.players[0].hero.save.weighed > 0, "that was too light");
    t.world.handle(PlayerId(0), light(16));
    t.run(0.2, |_| false);
    let s = &t.players[0].hero.save;
    assert!(s.weighed == 0 && s.gold > 1050, "{}", s.gold);
    assert_eq!(t.players[0].mirror.scales.get(&reeve), Some(&0));
}

/// She cannot be got at while a root stands; when the last is cut she lies there. They grow again.
#[test]
fn mother_rook_falls_with_her_tree() {
    let spots = r#""groups": [], "props": [
        { "mesh": "root_spot", "at": [34, -5], "r": 0 }, { "mesh": "root_spot", "at": [34, 5], "r": 0 },
        { "mesh": "root_spot", "at": [44, -5], "r": 0 }, { "mesh": "root_spot", "at": [44, 5], "r": 0 } ]"#;
    let mut t = field(spots);
    let rook = t.world.put(99, "mother_rook", v2(39.0, 0.0)).unwrap();
    let roots = |t: &Table| -> Vec<(EnemyId, V2)> {
        let all = t.world.foes(99).iter();
        let all = all.filter(|f| t.content.foes[f.def].key == "nest_root");
        all.map(|f| (f.id, f.pos)).collect()
    };
    let hold = |t: &mut Table, secs: f32, until: &dyn Fn(&Table) -> bool| {
        for _ in 0..(secs * 60.0) as usize {
            let p = &mut t.players[0];
            (p.hero.pos, p.hero.hp) = (v2(28.0, 0.0), 9999.0);
            t.frame();
            if until(t) {
                return true;
            }
        }
        false
    };
    assert!(hold(&mut t, 12.0, &|t| roots(t).len() == 4), "four roots");
    for (_, at) in roots(&t) {
        assert!((at.z.abs() - 5.0).abs() < 1.0, "at their places: {at:?}");
    }
    let hit = |enemy, damage| ClientMsg::Hit {
        enemy,
        source: 0,
        damage,
        stagger: 5,
        crit: false,
        dir: Angle::new(0.0),
        push: 0,
    };
    let hp = |t: &Table| {
        let f = t.world.foes(99).iter().find(|f| f.id == rook).unwrap();
        (f.hp, f.act)
    };
    let had = hp(&t).0;
    t.world.handle(PlayerId(0), hit(rook, 500));
    assert!(had - hp(&t).0 < 30.0, "out of reach");
    for (id, _) in roots(&t) {
        t.world.handle(PlayerId(0), hit(id, 60_000));
    }
    hold(&mut t, 0.1, &|_| false);
    assert_eq!(hp(&t).1, Act::Stagger, "down she comes");
    let had = hp(&t).0;
    t.world.handle(PlayerId(0), hit(rook, 500));
    assert!(had - hp(&t).0 > 400.0);
    assert!(
        hold(&mut t, 40.0, &|t| roots(t).len() == 4),
        "they grow again"
    );
}
