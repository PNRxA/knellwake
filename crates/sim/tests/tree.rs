//! The nodes of the tree that are about the five newer skills, and the two for a mixed set: each does what its text says, with
//! the numbers of its text, for every variant of its skill; what was learned before stays; friends see and the host counts it.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

const HERE: V2 = v2(-6.0, 6.0);
const NEW: std::ops::RangeInclusive<u8> = 31..=42;
const LID: u8 = 5;
const SHEET: u8 = 6;
const CANDLE: u8 = 7;
const SALT: u8 = 8;
const RIBBON: u8 = 9;

fn ahead(x: f32) -> V2 {
    HERE + v2(x, 0.0)
}

/// Somebody with these nodes and these skills, all ready, and enemies who stand still.
struct Lab {
    c: std::sync::Arc<Content>,
    h: Hero,
    m: Mirror,
    at: u32,
    foes: Vec<(u16, V2)>,
}

impl Lab {
    fn new(nodes: &[u8], slots: [u8; 4], way: u8) -> Self {
        let mut c = courts();
        std::sync::Arc::get_mut(&mut c).unwrap().hero.mend = [99.0, 0.0, 0.0];
        let mut save = Save::default();
        save.sheet.level = 20;
        save.learned = nodes.to_vec();
        save.skills.slots = slots;
        save.skills.ways = vec![(slots[0], way)];
        let mut h = Hero::new(c.clone(), save, 1);
        assert_eq!(
            h.save.learned.len(),
            nodes.len(),
            "{nodes:?}: no way to one"
        );
        let mut m = Mirror::default();
        let hello = ServerMsg::Welcome {
            you: PlayerId(0),
            at: 1000,
            pos: HERE.into(),
            area: AreaState {
                area: 1,
                ..Default::default()
            },
            players: List::default(),
            zones: List::default(),
        };
        m.take(&c, &hello);
        h.take(&m, &hello);
        // (No luck in it.)
        h.stats.crit = 0.0;
        let foes = vec![];
        let mut l = Self {
            c,
            h,
            m,
            at: 1000,
            foes,
        };
        l.run(0.1, Input::default());
        l
    }

    fn foe(&mut self, id: u16, pos: V2) {
        self.foes.push((id, pos));
        self.tell();
    }

    fn tell(&mut self) {
        self.at = (self.m.now as u32 + 100).max(self.at + 1);
        let e = |(id, pos): &(u16, V2)| EnemySnap {
            id: EnemyId(*id),
            kind: 1,
            burden: 0,
            pos: (*pos).into(),
            face: Angle(0),
            hp: 255,
            act: Act::Move,
            attack: 0,
            since: 0,
            armour: 0,
            lit: false,
            elite: false,
        };
        let snap = ServerMsg::Snapshot(Snapshot {
            at: self.at,
            area: 1,
            enemies: self.foes.iter().map(e).collect(),
            ..Default::default()
        });
        self.m.take(&self.c, &snap);
        self.h.take(&self.m, &snap);
    }

    /// `skill` is pressed in the first frame.
    fn run(&mut self, secs: f32, input: Input) -> Vec<Out> {
        let mut out = Vec::new();
        for i in 0..(secs / FRAME).round() as u32 {
            if i % 4 == 0 && !self.foes.is_empty() {
                self.tell();
            }
            self.m.step(&self.c, FRAME);
            let now = Input {
                skill: input.skill.filter(|_| i == 0),
                ..input
            };
            out.extend(self.h.step(FRAME, &now, &mut self.m));
        }
        out
    }

    fn uses(&mut self, slot: usize, aim: V2, secs: f32) -> Vec<Out> {
        let input = Input {
            aim,
            skill: Some(slot),
            keep: [true; 4],
            ..Default::default()
        };
        self.run(secs, input)
    }

    /// A gaunt's club comes down on us in so many ms.
    fn threat(&mut self, ms: u16) {
        let blow = ServerMsg::Telegraph {
            at: self.m.now as u32,
            windup: ms,
            enemy: EnemyId(77),
            kind: 1,
            attack: 0,
            from: (self.h.pos - v2(1.0, 0.0)).into(),
            dir: Angle(0),
            marks: List::default(),
        };
        self.m.take(&self.c, &blow);
        self.h.take(&self.m, &blow);
    }

    /// How often this one was struck, and how hard in all, as a part of our power.
    fn struck(&self, out: &[Out], id: u16) -> (usize, f32) {
        let all = out.iter().filter_map(|o| match o {
            Out::Struck { enemy, damage, .. } if enemy.0 == id => Some(*damage),
            _ => None,
        });
        let all: Vec<f32> = all.collect();
        (all.len(), all.iter().sum::<f32>() / self.h.stats.power)
    }
}

fn near(a: f32, b: f32) -> bool {
    (a / b - 1.0).abs() < 0.1
}

fn node(c: &Content, id: u8) -> &NodeDef {
    c.growth.tree.iter().find(|n| n.id == id).unwrap()
}

/// What a skill is with these nodes, against what it is without.
fn both(nodes: &[u8], skill: u8, way: u8) -> (AttackDef, AttackDef) {
    let c = Content::game().unwrap();
    let mut save = Save::default();
    save.sheet.level = 20;
    let bare = forged(&c, &save, skill, way).unwrap();
    save.learned = nodes.to_vec();
    (bare, forged(&c, &save, skill, way).unwrap())
}

// ---- The tree as a whole -------------------------------------------------------------------------

/// Those of before are where they were, and every way that was open is still open.
#[test]
fn nothing_of_before_has_moved() {
    let c = Content::game().unwrap();
    assert_eq!(c.growth.tree.len(), 36);
    let before: [(u8, &str, &[u8]); 24] = [
        (1, "ground_edge", &[]),
        (2, "fourth_stroke", &[1]),
        (3, "red_tally", &[1]),
        (4, "step_inside", &[2, 3]),
        (5, "second_swath", &[2, 3]),
        (6, "long_stride", &[4]),
        (7, "reapers_measure", &[5, 4]),
        (8, "last_word", &[6, 7]),
        (11, "wet_steel", &[]),
        (12, "wide_pour", &[11]),
        (13, "loaded_nail", &[11]),
        (14, "second_helping", &[12, 13]),
        (15, "full_belly", &[12, 13]),
        (16, "deep_bowl", &[14]),
        (17, "quickening", &[15, 14]),
        (18, "eighth_cup", &[16, 17]),
        (21, "thorn_bed", &[]),
        (22, "grave_seed", &[21]),
        (23, "briar_nails", &[21]),
        (24, "second_bloom", &[22, 23]),
        (25, "bramble_coat", &[22, 23]),
        (26, "red_harvest", &[24]),
        (27, "sap", &[25, 24]),
        (28, "rose_garden", &[26, 27]),
    ];
    for (id, key, after) in before {
        let n = node(&c, id);
        assert_eq!(n.key, key);
        assert!(after.iter().all(|a| n.after.contains(a)), "{key}");
        assert_eq!(after.is_empty(), n.after.is_empty(), "{key}");
        // (What was added are only the newer ones.)
        assert!(n.after.iter().all(|a| after.contains(a) || NEW.contains(a)));
    }
    let places: std::collections::BTreeSet<_> = c.growth.tree.iter().map(|n| n.at).collect();
    assert_eq!(places.len(), 36, "two in one place");
    // (Act 1 ends with about seven points, act 2 with about two dozen: nobody has all of it there.)
    assert!(points(25) < c.growth.tree.len() && points(40) >= c.growth.tree.len());
}

/// Whatever somebody could have learned in the tree of before, in whatever order, they have afterwards, with all its effects.
#[test]
fn whoever_had_learned_something_keeps_it() {
    let c = courts();
    let mut old = courts();
    let tree = &mut std::sync::Arc::get_mut(&mut old).unwrap().growth.tree;
    tree.retain(|n| !NEW.contains(&n.id));
    for n in tree.iter_mut() {
        n.after.retain(|a| !NEW.contains(a));
    }
    let mut rng = geom::Rng::new(4);
    for _ in 0..400 {
        let mut save = Save::default();
        save.sheet.level = rng.range(2.0, 30.0) as u8;
        save.skills = four();
        while save.free_points() > 0 {
            let open: Vec<u8> = open_nodes(&old, &save.learned).map(|n| n.id).collect();
            if open.is_empty() {
                break;
            }
            save.learned
                .push(open[rng.range(0.0, open.len() as f32 - 0.01) as usize]);
        }
        let now = Save::read(&c, &save.write()).unwrap();
        let sorted = |s: &Save| {
            let mut l = s.learned.clone();
            l.sort_unstable();
            l
        };
        assert_eq!(sorted(&now), sorted(&save));
        assert_eq!(now.free_points(), save.free_points());
        save.learned.clone_from(&now.learned);
        let (a, b) = (build(&old, &save), build(&c, &now));
        assert_eq!(
            format!("{:?}", (a.0.skills, a.1, a.2)),
            format!("{:?}", (b.0.skills, b.1, b.2))
        );
    }
}

/// The characters of older versions that lie here for the tests.
#[test]
fn old_characters_keep_their_tree() {
    let c = Content::game().unwrap();
    let files = [
        include_str!("data/save_v3.json"),
        include_str!("data/save_act2_end.json"),
        include_str!("../../client/tests/saves/v1.json"),
        include_str!("../../client/tests/saves/v5.json"),
        include_str!("../../client/tests/saves/v5-act2-end.json"),
        include_str!("../../client/tests/saves/v5-act3.json"),
        include_str!("../../client/tests/saves/v7-act3.json"),
    ];
    let mut some = 0;
    for text in files {
        let old: serde_json::Value = serde_json::from_str(text).unwrap();
        let old = old.get("save").unwrap_or(&old);
        let had = old.get("learned").and_then(|l| l.as_array());
        let mut had: Vec<u8> = had.map_or(vec![], |l| {
            l.iter().map(|n| n.as_u64().unwrap() as u8).collect()
        });
        let s = Save::read(&c, &old.to_string()).unwrap();
        let mut has = s.learned.clone();
        has.sort_unstable();
        had.sort_unstable();
        assert_eq!(has, had);
        assert_eq!(s.free_points(), points(s.sheet.level) - had.len());
        some += usize::from(!had.is_empty());
        // It can go on from there, forget all of it, and learn the new ones.
        let mut h = Hero::new(c.clone(), s, 1);
        h.save.gold = 1_000_000;
        assert_eq!(h.forget(), !had.is_empty());
        assert_eq!(h.save.free_points(), points(h.save.sheet.level));
        if h.save.free_points() > 1 {
            assert!(h.learn(39) && h.learn(40), "a beginning");
        }
    }
    assert!(some >= 4, "{some} of them have learned something");
}

/// No trap: each node that changes the numbers of a skill changes each of its variants, and none for the worse.
#[test]
fn a_node_is_good_for_every_variant() {
    let skills = [
        (31, LID),
        (33, RIBBON),
        (34, RIBBON),
        (35, SHEET),
        (36, SHEET),
        (39, CANDLE),
        (40, CANDLE),
        (41, SALT),
        (42, SALT),
    ];
    for (id, skill) in skills {
        for way in 0..=3 {
            let (bare, now) = both(&[id], skill, way);
            assert_ne!(format!("{bare:?}"), format!("{now:?}"), "{id}/{way}");
            assert!(now.cooldown <= bare.cooldown && now.damage >= bare.damage);
            assert!(now.charges >= bare.charges && now.own.walk >= bare.own.walk);
        }
    }
}

/// The words in the texts, and the numbers they stand for.
#[test]
fn what_a_text_says_is_what_the_data_say() {
    let c = Content::game().unwrap();
    let words = |s: &str| match s {
        "a third" => 1.0 / 3.0,
        "a quarter" => 0.25,
        "a fifth" => 0.2,
        "half" => 0.5,
        "two fifths" => 0.4,
        "four" => 4.0,
        "three" => 3.0,
        "two" => 2.0,
        "a second" => 1.0,
        "full" => 1.0,
        _ => panic!("{s}"),
    };
    let kit = |id: u8| {
        let all = node(&c, id).effects.iter();
        let mut all = all.filter_map(|e| {
            if let Effect::Kit(k) = e {
                Some(k.clone())
            } else {
                None
            }
        });
        all.next().unwrap()
    };
    let rule = |id: u8| {
        let all = node(&c, id).effects.iter();
        let mut all = all.filter_map(|e| {
            if let Effect::When(r) = e {
                Some(r.clone())
            } else {
                None
            }
        });
        all.next().unwrap()
    };
    let cool = |r: &Rule| {
        r.does
            .iter()
            .find_map(|d| match d {
                Do::Cool { secs, .. } => Some(*secs),
                _ => None,
            })
            .unwrap()
    };
    let guard = rule(42).does.iter().find_map(|d| match d {
        Do::Boost { secs, guard, .. } => Some((*secs, *guard)),
        _ => None,
    });
    let filled = rule(36).does.iter().find_map(|d| match d {
        Do::Charge { bowl } => Some(*bowl),
        _ => None,
    });
    let (secs, guard) = guard.unwrap();
    let lent = rule(32).does.iter().find_map(|d| match d {
        Do::Boost { secs, power, .. } => Some((*secs, *power)),
        _ => None,
    });
    let lent = lent.unwrap();
    let said: Vec<(u8, &str, &str, f32)> = vec![
        (31, "two fifths", "two fifths more", kit(31).damage - 1.0),
        (31, "a quarter", "a quarter sooner", 1.0 - kit(31).cooldown),
        (32, "a third", "first third of a second", rule(32).early),
        (32, "four", "four seconds sooner", cool(&rule(32))),
        (32, "a third", "a third stronger", lent.1),
        (32, "three", "three seconds", lent.0),
        (33, "half", "half as much again", kit(33).damage - 1.0),
        (33, "a quarter", "a quarter farther", kit(33).size - 1.0),
        (34, "half", "Half the time", kit(34).unties),
        (35, "a quarter", "a quarter larger", kit(35).size - 1.0),
        (35, "a third", "a third harder", kit(35).damage - 1.0),
        (36, "a second", "used twice", f32::from(kit(36).charges)),
        (36, "four", "by four more", filled.unwrap()),
        (37, "a second", "a second sooner", cool(&rule(37))),
        (
            38,
            "four",
            "Four different skills",
            f32::from(rule(38).turns),
        ),
        (38, "two", "two seconds sooner", cool(&rule(38))),
        (39, "three", "three seconds longer", kit(39).lasts),
        (39, "a third", "a third more", kit(39).damage - 1.0),
        (40, "a second", "used twice", f32::from(kit(40).charges)),
        (40, "a quarter", "a quarter sooner", 1.0 - kit(40).cooldown),
        (41, "a fifth", "a fifth farther", kit(41).size - 1.0),
        (41, "a quarter", "a quarter harder", kit(41).damage - 1.0),
        (42, "full", "full speed", kit(42).walk),
        (42, "a quarter", "by a quarter", guard),
        (42, "three", "three seconds", secs),
    ];
    for (id, word, phrase, is) in said {
        let text = &node(&c, id).text;
        assert!(text.contains(phrase), "{id}: {text}");
        assert!(
            (words(word) - is).abs() < 0.011,
            "{id}: {phrase}, and it is {is}"
        );
    }
    // Both ways of Mixed Company are equally good.
    let all: Vec<&Effect> = node(&c, 37).effects.iter().collect();
    let secs: Vec<f32> = all
        .iter()
        .filter_map(|e| {
            if let Effect::When(r) = e {
                Some(cool(r))
            } else {
                None
            }
        })
        .collect();
    assert!(secs.len() == 2 && secs[0] == secs[1]);
}

// ---- Each of them --------------------------------------------------------------------------------

#[test]
fn good_oak() {
    for (nodes, much) in [(&[][..], 3.8), (&[31], 3.8 * 1.4)] {
        let mut l = Lab::new(nodes, [LID, 0, 0, 0], 0);
        l.foe(0, ahead(2.5));
        l.threat(600);
        let out = l.uses(0, ahead(2.0), 1.0);
        let (n, sum) = l.struck(&out, 0);
        assert!(n == 1 && near(sum, much), "{sum}");
    }
    let (bare, now) = both(&[31], LID, 2);
    let nails = |d: &AttackDef| d.own.guards.unwrap().nail_damage;
    assert!(near(nails(&now), nails(&bare) * 1.4));
    let (bare, now) = both(&[31], LID, 1);
    let gives = |d: &AttackDef| d.own.guards.map(|g| (g.heals, g.lends[0], g.lends[1]));
    let (bare, now) = (gives(&bare).unwrap(), gives(&now).unwrap());
    assert!(near(now.0, bare.0 * 1.4) && near(now.1, bare.1 * 1.4) && now.2 == bare.2);
    let (bare, now) = both(&[31], LID, 3);
    assert!(near(
        now.own.ends.unwrap().damage,
        bare.own.ends.unwrap().damage * 1.4
    ));
    assert!(near(now.cooldown, bare.cooldown * 0.75));
}

#[test]
fn at_the_last_knock() {
    for way in 0..=3 {
        let wait = |ms: u16| {
            let mut l = Lab::new(&[31, 32], [LID, 0, 0, 0], way);
            l.threat(ms);
            let out = l.uses(0, ahead(2.0), 0.7);
            assert!(
                out.iter().any(|o| matches!(o, Out::Caught { .. })),
                "{way}/{ms}"
            );
            let seen = out.iter().any(|o| {
                matches!(
                    o,
                    Out::Works {
                        how: Works::Cool,
                        ..
                    }
                )
            });
            (l.h.cooldowns[0], seen)
        };
        let (soon, late) = (wait(200), wait(520));
        assert!(
            near(late.0 - soon.0, 4.0) || soon.0 == 0.0,
            "{way}: {soon:?} {late:?}"
        );
        assert!(
            soon.0 < 0.5 && late.0 > 3.0 && soon.1 && !late.1,
            "{way}: {soon:?} {late:?}"
        );
    }
    // Without it there is no difference.
    let mut l = Lab::new(&[31], [LID, 0, 0, 0], 0);
    l.threat(200);
    l.uses(0, ahead(2.0), 0.7);
    assert!(l.h.cooldowns[0] > 3.5);
}

/// Somebody with a ribbon round the first of three.
fn tied(nodes: &[u8], way: u8) -> Lab {
    let mut l = Lab::new(nodes, [RIBBON, 2, 0, 0], way);
    for (i, side) in [(0, 0.0), (1, 2.0), (2, -2.0), (3, 3.8)] {
        l.foe(i, ahead(4.0) + v2(0.0, side));
    }
    l.uses(0, ahead(4.0), 0.3);
    assert_eq!(l.h.ribbon.as_ref().map(|r| r.enemy), Some(EnemyId(0)));
    l
}

#[test]
fn widows_yard() {
    let ends = |nodes: &[u8]| {
        let mut l = tied(nodes, 0);
        let out = l.run(
            6.5,
            Input {
                aim: ahead(4.0),
                ..Default::default()
            },
        );
        (l.struck(&out, 1).1, l.struck(&out, 3).0)
    };
    let (bare, now) = (ends(&[]), ends(&[1, 2, 33]));
    assert!(near(now.0, bare.0 * 1.5), "{bare:?} {now:?}");
    assert_eq!((bare.1, now.1), (0, 1), "a quarter farther");
    let (bare, now) = both(&[33], RIBBON, 2);
    let part = |d: &AttackDef| d.own.ribbon.unwrap().ties.unwrap().part;
    assert!(near(part(&now), part(&bare) * 1.5));
}

#[test]
fn pulled_bow() {
    for way in 0..=3 {
        let mut l = tied(&[1, 2, 33, 34], way);
        // A button pressed twice does not waste it.
        let early = l.uses(0, ahead(4.0), 0.1);
        assert!(l.h.ribbon.is_some() && l.struck(&early, 1).0 == 0);
        l.run(
            1.5,
            Input {
                aim: ahead(4.0),
                ..Default::default()
            },
        );
        assert!(l.h.unties(0) && !l.h.ready(0));
        let (left, wait) = (l.h.ribbon.as_ref().unwrap().left, l.h.cooldowns[0]);
        let out = l.uses(0, ahead(4.0), 0.1);
        assert!(l.h.ribbon.is_none() && !l.h.unties(0));
        assert!(l.struck(&out, 1).0 >= 1, "{way}: it bursts at once");
        assert!((wait - l.h.cooldowns[0] - left / 2.0).abs() < 0.15, "{way}");
    }
    // Without it the button says nothing while it recovers.
    let mut l = tied(&[1, 2, 33], 0);
    l.run(
        1.5,
        Input {
            aim: ahead(4.0),
            ..Default::default()
        },
    );
    l.uses(0, ahead(4.0), 0.1);
    assert!(l.h.ribbon.is_some() && !l.h.unties(0));
}

#[test]
fn wide_linen() {
    let far = |nodes: &[u8]| {
        let mut l = Lab::new(nodes, [SHEET, 0, 0, 0], 0);
        l.foe(0, ahead(10.8));
        l.foe(1, ahead(4.0));
        let out = l.uses(0, ahead(9.0), 0.8);
        (l.struck(&out, 0).0, l.struck(&out, 1).1)
    };
    let (bare, now) = (far(&[]), far(&[35]));
    assert_eq!((bare.0, now.0), (0, 1));
    assert!(near(now.1, bare.1 * 1.33));
    let (bare, now) = both(&[35], SHEET, 1);
    assert!(near(now.wide(), bare.wide() * 1.25));
}

#[test]
fn both_corners() {
    let mut l = Lab::new(&[35, 36], [SHEET, 0, 0, 0], 0);
    l.foe(0, ahead(3.0));
    l.foe(1, ahead(5.0));
    let bowl = l.h.bowl;
    l.uses(0, ahead(5.0), 0.8);
    assert!(l.h.ready(0), "once more");
    let with = l.h.bowl - bowl;
    l.uses(0, ahead(5.0), 0.8);
    assert!(!l.h.ready(0) && l.h.cooldowns[0] > 0.0);
    let mut bare = Lab::new(&[35], [SHEET, 0, 0, 0], 0);
    bare.foe(0, ahead(3.0));
    bare.foe(1, ahead(5.0));
    bare.uses(0, ahead(5.0), 0.8);
    assert!(!bare.h.ready(0));
    assert!(
        near(with - bare.h.bowl, 2.0 * 4.0),
        "{with} {}",
        bare.h.bowl
    );
}

#[test]
fn mixed_company() {
    let way = [11, 12, 37];
    let after = |slots: [u8; 4]| {
        let mut l = Lab::new(&way, slots, 0);
        (l.h.cooldowns, l.h.stock) = ([0.0, 5.0, 5.0, 5.0], [1, 0, 0, 0]);
        l.uses(0, ahead(3.0), 0.5);
        [1, 2, 3].map(|i| (4.5 - l.h.cooldowns[i]).round())
    };
    // One of the first brings back the others, and the other way round; none its own kind.
    assert_eq!(after([1, 2, CANDLE, SALT]), [0.0, 1.0, 1.0]);
    assert_eq!(after([CANDLE, 1, SALT, 4]), [1.0, 0.0, 1.0]);
    assert_eq!(after([1, 2, 3, 4]), [0.0; 3]);
    // And it says so if there is only one kind.
    let c = Content::game().unwrap();
    let mut save = Save::default();
    for (slots, says) in [
        ([1, 2, 3, 4], true),
        ([5, 6, 7, 8], true),
        ([1, 2, 3, 5], false),
    ] {
        save.skills.slots = slots;
        let s = idle(&c, &save, &node(&c, 37).effects);
        assert_eq!(s == Some(Idle::Partner), says, "{slots:?}");
    }
}

#[test]
fn four_courses() {
    let mut l = Lab::new(&[11, 12, 14, 38], [1, 2, SHEET, CANDLE], 0);
    l.foe(0, ahead(2.0));
    let mut use_of = |slot: usize| {
        (l.h.cooldowns, l.h.stock) = ([8.0; 4], [1; 4]);
        let out = l.uses(slot, ahead(2.0), 0.7);
        let splash = out
            .iter()
            .any(|o| matches!(o, Out::Splash { radius, .. } if *radius > 4.0));
        (splash, l.h.cooldowns[(slot + 1) % 4] < 6.0, l.h.in_a_row())
    };
    // One twice: it begins anew with that one.
    assert_eq!(use_of(0), (false, false, [true, false, false, false]));
    assert_eq!(use_of(1), (false, false, [true, true, false, false]));
    assert_eq!(use_of(0), (false, false, [true, false, false, false]));
    assert!(!use_of(2).0);
    assert_eq!(use_of(3), (false, false, [true, false, true, true]));
    // The fourth.
    assert_eq!(use_of(1), (true, true, [false; 4]));
    assert!(!use_of(1).0);
    // Blows of the chain between them do no harm.
    let mut l = Lab::new(&[11, 12, 14, 38], [1, 2, SHEET, CANDLE], 0);
    l.uses(0, ahead(2.0), 0.7);
    l.run(
        1.0,
        Input {
            attack: true,
            aim: ahead(2.0),
            ..Default::default()
        },
    );
    assert_eq!(l.h.in_a_row(), [true, false, false, false]);
}

#[test]
fn tallow_to_spare() {
    let burns = |nodes: &[u8]| {
        let mut l = Lab::new(nodes, [CANDLE, 0, 0, 0], 0);
        l.foe(0, ahead(5.0));
        let out = l.uses(0, ahead(3.0), 10.5);
        let (n, sum) = l.struck(&out, 0);
        (l.h.standing.len(), sum / n as f32)
    };
    let (bare, now) = (burns(&[]), burns(&[39]));
    assert_eq!((bare.0, now.0), (0, 1), "three seconds longer");
    assert!(near(now.1, bare.1 * 1.33), "{bare:?} {now:?}");
    let (bare, now) = both(&[39], CANDLE, 3);
    let b = |d: &AttackDef| {
        (
            d.own.stands.unwrap().bursts.unwrap().damage,
            d.own.stands.unwrap().secs,
        )
    };
    assert!(near(b(&now).0, b(&bare).0 * 1.33) && b(&now).1 == b(&bare).1 + 3.0);
}

#[test]
fn lit_at_both_ends() {
    // One in the middle between two candles, one beside, one who sleeps would be left alone.
    for way in 0..=3 {
        let mut l = Lab::new(&[39, 40], [CANDLE, 0, 0, 0], way);
        l.uses(0, HERE + v2(4.0, -3.0), 0.7);
        assert!(l.h.linked().is_none() && l.h.ready(0));
        let first = l.h.standing.len();
        l.uses(0, HERE + v2(4.0, 3.0), 0.7);
        assert_eq!(l.h.standing.len(), 2 * first, "{way}: both stand");
        let (a, b) = l.h.linked().unwrap();
        let mid = (a + b) * 0.5;
        l.foe(0, mid);
        l.foe(1, mid + v2(5.9, 0.0));
        let out = l.run(2.0, Input::default());
        let light = out.iter().filter(|o| {
            matches!(o, Out::Struck { enemy, damage, .. } if enemy.0 == 0 && near(*damage, 0.35 * l.h.stats.power))
        });
        assert!((3..=6).contains(&light.count()), "{way}");
        assert!(out.iter().all(|o| !matches!(o, Out::Struck { enemy, damage, .. } if enemy.0 == 1 && near(*damage, 0.35 * l.h.stats.power))));
    }
    // A third takes the place of the first; without the node there is only one.
    let mut l = Lab::new(&[39, 40], [CANDLE, 0, 0, 0], 0);
    for z in [-3.0, 0.0, 3.0] {
        (l.h.cooldowns[0], l.h.stock[0]) = (0.0, 1);
        l.uses(0, HERE + v2(4.0, z), 0.7);
    }
    let at: Vec<f32> =
        l.h.standing
            .iter()
            .map(|s| (s.pos.z - HERE.z).round())
            .collect();
    assert_eq!(at, [0.0, 3.0]);
    let mut l = Lab::new(&[39], [CANDLE, 0, 0, 0], 0);
    for z in [-3.0, 3.0] {
        (l.h.cooldowns[0], l.h.stock[0]) = (0.0, 1);
        l.uses(0, HERE + v2(4.0, z), 0.7);
    }
    assert!(l.h.standing.len() == 1 && l.h.linked().is_none());
}

#[test]
fn coarse_salt() {
    let casts = |nodes: &[u8]| {
        let mut l = Lab::new(nodes, [SALT, 0, 0, 0], 0);
        l.foe(0, ahead(5.3));
        l.foe(1, ahead(2.0));
        let out = l.uses(0, ahead(3.0), 1.5);
        let (n, sum) = l.struck(&out, 1);
        (l.struck(&out, 0).0 > 0, sum / n as f32)
    };
    let (bare, now) = (casts(&[]), casts(&[41]));
    assert_eq!((bare.0, now.0), (false, true));
    assert!(near(now.1, bare.1 * 1.25));
}

#[test]
fn sowers_walk() {
    let walks = |nodes: &[u8], way: u8| {
        let mut l = Lab::new(nodes, [SALT, 0, 0, 0], way);
        let input = Input {
            go: v2(1.0, 0.0),
            aim: ahead(-3.0),
            skill: Some(0),
            keep: [true; 4],
            ..Default::default()
        };
        l.run(0.2, input);
        let from = l.h.pos;
        l.run(
            0.5,
            Input {
                skill: None,
                ..input
            },
        );
        let far = l.h.pos.dist(from);
        l.threat(50);
        let hp = l.h.hp;
        l.run(
            0.2,
            Input {
                skill: None,
                ..input
            },
        );
        (far, hp - l.h.hp)
    };
    for way in 0..=3 {
        let (bare, now) = (walks(&[41], way), walks(&[41, 42], way));
        assert!(near(now.0, 0.5 * 5.2), "{way}: {now:?}");
        assert!(now.0 > bare.0 * 1.2, "{way}");
        assert!(
            now.1 > 0.0 && near(now.1, bare.1 * 0.75),
            "{way}: {bare:?} {now:?}"
        );
    }
}

// ---- Together ------------------------------------------------------------------------------------

/// Host and guest: what the one does with these nodes does the same to enemies as what the other does, and each sees it of the
/// other.
#[test]
fn host_and_guest_have_the_same_of_it() {
    let nodes = [39, 40, 41, 42, 35, 36, 31, 32, 1, 2, 33, 34, 11, 12, 37, 38];
    let play = |who: usize| {
        let mut t = small(5);
        t.join("Ada");
        t.join("Bryn");
        for p in &mut t.players {
            p.passive = true;
            p.hero.save.sheet.level = 30;
            p.hero.save.learned = nodes.to_vec();
            p.hero.save.skills.slots = [CANDLE, SALT, SHEET, RIBBON];
            p.hero.dress();
        }
        t.run(2.5, |_| false);
        let p = &mut t.players[who];
        (p.hero.stock, p.hero.cooldowns) = ([2, 1, 2, 1], [0.0; 4]);
        // (Real ones, in the world of the host.)
        let at = t.players[who].hero.pos;
        for z in [-1.5, 0.0, 1.5] {
            t.world.put(1, "gaunt", at + v2(5.0, z)).unwrap();
        }
        let health = |t: &Table| t.world.foes(1).iter().map(|f| f.hp.max(0.0)).sum::<f32>();
        let before = health(&t);
        for i in 0..340 {
            let side = if i < 60 { -2.0 } else { 2.0 };
            let p = &mut t.players[who];
            p.input = Some(Input {
                aim: p.hero.pos + v2(2.5, side),
                skill: [(0, 0), (60, 0), (120, 1), (280, 2)]
                    .iter()
                    .find(|x| x.0 == i)
                    .map(|x| x.1),
                keep: [true; 4],
                ..Default::default()
            });
            t.frame();
        }
        let lost = before - health(&t);
        let other = &t.players[1 - who];
        let casts: Vec<Cast> = other
            .heard
            .iter()
            .filter_map(|m| match m {
                ServerMsg::Cast { cast, .. } => Some(*cast),
                _ => None,
            })
            .collect();
        assert!(t.players[who].hero.linked().is_some());
        (
            lost,
            casts
                .iter()
                .map(|c| (c.skill, c.way, c.size, c.secs, c.many))
                .collect::<Vec<_>>(),
        )
    };
    let (host, guest) = (play(0), play(1));
    assert_eq!(host.1, guest.1);
    assert!(
        host.0 > 0.0 && (0.6..1.6).contains(&(host.0 / guest.0)),
        "{} {}",
        host.0,
        guest.0
    );
    let candles: Vec<_> = host.1.iter().filter(|c| c.0 == CANDLE).collect();
    assert_eq!(candles.len(), 2);
    assert!(
        candles.iter().all(|c| c.3 == 120 && c.4 == 1 | LINKED),
        "{candles:?}"
    );
    let sheet = host.1.iter().find(|c| c.0 == SHEET).unwrap();
    assert_eq!(f32::from(sheet.2) / 16.0, 9.0 * 1.25);
}
