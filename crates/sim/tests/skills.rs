//! The skills one can choose from: how they are learned, how the slots are changed, and that each of them and each variant
//! does what its text says.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

/// Somebody in a quiet corner, and enemies the test puts there.
struct Lab {
    c: std::sync::Arc<Content>,
    h: Hero,
    m: Mirror,
    at: u32,
    foes: Vec<(u16, u8, V2, Act)>,
}

const HERE: V2 = v2(-6.0, 6.0);
const ROOM: AreaState = AreaState {
    area: 1,
    cleared: 0,
    open: 0,
    ways: 0,
    boss: None,
};

fn ahead(x: f32) -> V2 {
    HERE + v2(x, 0.0)
}

impl Lab {
    fn of(save: Save) -> Self {
        let mut c = courts();
        // (Nothing mends by itself: only what the test is about heals.)
        std::sync::Arc::get_mut(&mut c).unwrap().hero.mend = [99.0, 0.0, 0.0];
        let mut h = Hero::new(c.clone(), save, 1);
        let mut m = Mirror::default();
        let hello = ServerMsg::Welcome {
            you: PlayerId(0),
            at: 1000,
            pos: HERE.into(),
            area: ROOM,
            players: List::default(),
            zones: List::default(),
        };
        m.take(&c, &hello);
        h.take(&m, &hello);
        Self {
            c,
            h,
            m,
            at: 1000,
            foes: vec![],
        }
    }

    /// At this level.
    fn at(level: u8) -> Self {
        let mut save = Save::default();
        save.sheet.level = level;
        let mut l = Self::of(save);
        l.run(2.2, Input::default());
        l
    }

    /// With this skill in the first slot, this variant, and ready.
    fn with(id: u8, way: u8) -> Self {
        let mut l = Self::at(20);
        l.h.put_skill(&l.m, 0, id).unwrap();
        l.h.choose_way(&l.m, id, way).unwrap();
        l.run(16.0, Input::default());
        assert!(l.h.ready(0));
        l
    }

    fn hear(&mut self, m: ServerMsg) -> Vec<Out> {
        self.m.take(&self.c, &m);
        self.h.take(&self.m, &m)
    }

    fn foe(&mut self, id: u16, pos: V2) {
        self.foes.push((id, 1, pos, Act::Move));
        self.tell();
    }

    fn tell(&mut self) {
        self.at = (self.m.now as u32 + 100).max(self.at + 1);
        let e = |(id, kind, pos, act): &(u16, u8, V2, Act)| EnemySnap {
            id: EnemyId(*id),
            kind: *kind,
            burden: 0,
            pos: (*pos).into(),
            face: Angle(0),
            hp: 255,
            act: *act,
            attack: 0,
            since: 0,
            armour: 0,
            lit: false,
            elite: false,
        };
        let enemies = self.foes.iter().map(e).collect();
        self.hear(ServerMsg::Snapshot(Snapshot {
            at: self.at,
            area: 1,
            enemies,
            ..Default::default()
        }));
    }

    /// It dies. By us, if the world says so.
    fn dies(&mut self, id: u16) -> Vec<Out> {
        let f = self.foes.iter().position(|f| f.0 == id).unwrap();
        let f = self.foes.remove(f);
        self.hear(ServerMsg::Death {
            at: self.at,
            enemy: EnemyId(id),
            kind: 1,
            pos: f.2.into(),
            by: Some(PlayerId(0)),
            xp: 0,
        })
    }

    /// `skill` is pressed in the first frame. Enemies stay where they are.
    fn run(&mut self, secs: f32, input: Input) -> Vec<Out> {
        let mut out = Vec::new();
        for i in 0..(secs / FRAME).round() as u32 {
            if i % 4 == 0 && !self.foes.is_empty() {
                self.tell();
            }
            self.m.step(&self.c, FRAME);
            let first = i == 0;
            let now = Input {
                skill: input.skill.filter(|_| first),
                dodge: input.dodge && first,
                ..input
            };
            out.extend(self.h.step(FRAME, &now, &mut self.m));
        }
        out
    }

    /// The first skill, towards this place, and what comes of it in so many seconds.
    fn uses(&mut self, aim: V2, secs: f32) -> Vec<Out> {
        let skill = Some(0);
        self.run(
            secs,
            Input {
                aim,
                skill,
                ..Default::default()
            },
        )
    }

    /// The same with the button held for some of that time.
    fn holds(&mut self, aim: V2, held: f32, secs: f32) -> Vec<Out> {
        let input = Input {
            aim,
            skill: Some(0),
            keep: [true, false, false, false],
            ..Default::default()
        };
        let mut out = self.run(held, input);
        let rest = Input {
            aim,
            ..Default::default()
        };
        out.extend(self.run(secs - held, rest));
        out
    }

    /// A gaunt's club comes down on us in so many ms.
    fn threat(&mut self, ms: u16) {
        let at = self.m.now as u32;
        self.hear(ServerMsg::Telegraph {
            at,
            windup: ms,
            enemy: EnemyId(7),
            kind: 1,
            attack: 0,
            from: (self.h.pos - v2(1.0, 0.0)).into(),
            dir: Angle(0),
            marks: List::default(),
        });
    }
}

/// How often this one was struck, and how hard in all, as a part of our power. (Without what crits add.)
fn struck(l: &Lab, out: &[Out], id: u16) -> (usize, f32) {
    let all = out.iter().filter_map(|o| match o {
        Out::Struck {
            enemy,
            damage,
            crit,
            ..
        } if enemy.0 == id => Some(damage / if *crit { l.h.kit.crit[1] } else { 1.0 }),
        _ => None,
    });
    let all: Vec<f32> = all.collect();
    (all.len(), all.iter().sum::<f32>() / l.h.stats.power)
}

fn times(l: &Lab, out: &[Out], id: u16) -> usize {
    struck(l, out, id).0
}

/// How far the first blow on this one pushes, away from `from` (negative: towards it).
fn pushed(out: &[Out], id: u16, at: V2, from: V2) -> f32 {
    let hit = out.iter().find_map(|o| match o {
        Out::Send(ClientMsg::Hit {
            enemy, dir, push, ..
        }) if enemy.0 == id => Some(V2::from(*dir) * (f32::from(*push) / 8.0)),
        _ => None,
    });
    hit.unwrap().dot((at - from).unit())
}

/// The most it is thrown off balance by one blow.
fn staggers(out: &[Out], id: u16) -> u8 {
    let all = out.iter().filter_map(|o| match o {
        Out::Send(ClientMsg::Hit { enemy, stagger, .. }) if enemy.0 == id => Some(*stagger),
        _ => None,
    });
    all.max().unwrap_or(0)
}

fn hurt(out: &[Out]) -> bool {
    out.iter().any(|o| matches!(o, Out::Hurt { .. }))
}

fn near(a: f32, b: f32) -> bool {
    (a / b - 1.0).abs() < 0.12
}

// ---- Learning ------------------------------------------------------------------------------------

#[test]
fn something_new_comes_with_nearly_every_level_up_to_the_second_act() {
    let c = Content::game().unwrap();
    assert_eq!(c.hero.pool.len(), 9);
    let mut new = std::collections::BTreeMap::<u8, Vec<&str>>::new();
    for s in &c.hero.pool {
        new.entry(s.level).or_default().push(s.name());
        for w in &s.ways {
            new.entry(w.level).or_default().push(&w.name);
        }
    }
    for (level, what) in &new {
        println!("level {level}: {}", what.join(", "));
    }
    assert!((1..=17).all(|l| new.contains_key(&l) && new[&l].len() <= 4));
    let first = new[&1].len();
    assert!((1..=2).contains(&first));
    // Four skills, one for each slot, by level 2: that is still in the first half of the Lych Lane. All before act 1 is over.
    assert!(c.hero.pool.iter().all(|s| s.level <= 8));
    let early = c.hero.pool.iter().filter(|s| s.level <= 2).count();
    assert_eq!(early, 4);
}

#[test]
fn a_new_warden_learns_and_the_slots_fill_by_themselves() {
    let mut l = Lab::of(Save::default());
    assert_eq!(l.h.save.skills.slots, [1, 2, 0, 0]);
    assert!(!l.h.ready(2) && !l.h.ready(3));
    // An empty slot does nothing.
    let out = l.run(
        0.5,
        Input {
            skill: Some(3),
            ..Default::default()
        },
    );
    assert!(!out.iter().any(|o| matches!(o, Out::Skill(_))));
    let needed = l.h.needed();
    let more = |xp: f32| ServerMsg::Death {
        at: 0,
        enemy: EnemyId(9),
        kind: 1,
        pos: HERE.into(),
        by: None,
        xp: xp.ceil() as u16,
    };
    let out = l.hear(more(needed));
    assert_eq!(l.h.save.sheet.level, 2);
    assert!(out.contains(&Out::Learned(3, 0)), "{out:?}");
    assert!(out.contains(&Out::Learned(4, 0)));
    assert_eq!(l.h.save.skills.slots, [1, 2, 3, 4]);
    let unseen: Vec<_> = l.h.save.unseen(&l.c).collect();
    assert!(unseen.contains(&(3, 0)));
    l.h.looked_at(3, 0);
    assert!(!l.h.save.unseen(&l.c).any(|u| u == (3, 0)));
    // What is not known yet cannot be looked at, chosen or put anywhere.
    l.h.looked_at(9, 0);
    assert!(!l.h.save.skills.seen.contains(&(9, 0)));
    l.run(2.5, Input::default());
    assert_eq!(l.h.put_skill(&l.m, 0, 9), Err(Refused::Unknown));
    assert_eq!(l.h.choose_way(&l.m, 1, 1), Err(Refused::Unknown));
    assert_eq!(l.h.put_skill(&l.m, 0, 77), Err(Refused::Unknown));
    assert_eq!(l.h.choose_way(&l.m, 1, 9), Err(Refused::Unknown));
}

/// The first minutes are not poor: all four slots are full long before ten of them are over.
#[test]
fn a_new_warden_has_four_skills_soon() {
    let mut t = Table::new(77);
    t.join("Ada");
    let bot = &mut t.players[0].bot;
    (bot.explore, bot.lapse, bot.slow) = (true, 0.25, 450.0);
    let mut last = 1;
    let done = t.run(900.0, |t| {
        let h = &t.players[0].hero;
        let level = h.save.sheet.level;
        if level != last {
            println!(
                "level {level} after {:.0} s: {:?}",
                t.time, h.save.skills.slots
            );
        }
        last = level;
        level >= 2
    });
    assert!(done && t.time < 300.0, "{} s", t.time);
    let s = t.players[0].hero.save.skills.slots;
    assert!(!s.contains(&0), "{s:?}");
}

// ---- Slots ---------------------------------------------------------------------------------------

#[test]
fn any_skill_goes_into_any_slot_and_never_twice() {
    let mut l = Lab::at(20);
    for id in 1..=9 {
        for slot in 0..4 {
            l.h.put_skill(&l.m, slot, id).unwrap();
            let s = l.h.save.skills.slots;
            assert_eq!(s[slot], id);
            for (i, a) in s.iter().enumerate() {
                assert!(*a != 0 && !s[..i].contains(a), "{s:?}");
            }
            let key = l.c.hero.skill(id).unwrap().key();
            assert_eq!(l.h.kit.skills[slot].key, key);
            assert_eq!(l.h.slot_of(key), Some(slot));
        }
    }
    assert_eq!(l.h.put_skill(&l.m, 4, 1), Ok(()), "there is no fifth");
    assert_eq!(l.h.save.skills.slots.len(), 4);
}

#[test]
fn nothing_is_changed_in_a_fight() {
    let mut l = Lab::at(20);
    let before = l.h.save.skills.clone();
    let tries = |l: &mut Lab| {
        let one = l.h.put_skill(&l.m, 0, 7);
        assert_eq!(one, l.h.choose_way(&l.m, 1, 1));
        one
    };
    l.foe(7, ahead(6.0));
    assert_eq!(tries(&mut l), Err(Refused::Fighting));
    // Asleep, or far away.
    for (at, act) in [(ahead(6.0), Act::Idle), (ahead(30.0), Act::Move)] {
        l.foes = vec![(7, 1, at, act)];
        l.tell();
        l.run(0.5, Input::default());
        assert!(l.h.may_change(&l.m), "{at:?}");
    }
    // A boss that is awake: not from the other end of its hall either.
    let boss = Some(BossInfo {
        enemy: EnemyId(7),
        kind: 6,
        phase: 0,
    });
    l.hear(ServerMsg::Area(AreaState { boss, ..ROOM }));
    assert_eq!(tries(&mut l), Err(Refused::Fighting));
    l.hear(ServerMsg::Area(ROOM));
    // Just struck, or down.
    l.foes.clear();
    l.tell();
    l.run(0.2, Input::default());
    l.threat(50);
    assert!(hurt(&l.run(0.4, Input::default())));
    assert_eq!(tries(&mut l), Err(Refused::Fighting));
    assert_eq!(l.h.save.skills, before);
    l.run(2.5, Input::default());
    assert_eq!(tries(&mut l), Ok(()));
}

#[test]
fn nobody_has_a_blow_more_by_changing() {
    let mut l = Lab::at(20);
    l.run(20.0, Input::default());
    // What comes in anew has to recover first, although what was there was ready.
    l.h.put_skill(&l.m, 0, 7).unwrap();
    assert!(!l.h.ready(0));
    assert!(near(l.h.cooldowns[0], l.h.kit.skills[0].cooldown));
    // Out and in again: from the beginning. And a variant likewise.
    l.run(9.0, Input::default());
    l.h.put_skill(&l.m, 0, 1).unwrap();
    l.h.put_skill(&l.m, 0, 7).unwrap();
    assert!(!l.h.ready(0) && l.h.cooldowns[0] > 12.0);
    l.run(14.0, Input::default());
    assert!(l.h.ready(0));
    l.h.choose_way(&l.m, 7, 3).unwrap();
    assert!(!l.h.ready(0) && near(l.h.cooldowns[0], 9.0));
    // The same variant again changes nothing.
    l.run(5.0, Input::default());
    let left = l.h.cooldowns[0];
    l.h.choose_way(&l.m, 7, 3).unwrap();
    l.h.put_skill(&l.m, 0, 7).unwrap();
    assert_eq!(l.h.cooldowns[0], left);
    // Two that change places both go on as they did.
    assert!(l.h.ready(3));
    l.h.put_skill(&l.m, 3, 7).unwrap();
    assert!(l.h.ready(0) && !l.h.ready(3));
    assert_eq!(l.h.cooldowns[3], left);
    // One in no slot: nothing has to wait.
    let ready = l.h.stock;
    l.h.choose_way(&l.m, 9, 1).unwrap();
    assert_eq!(l.h.stock, ready);
}

#[test]
fn what_was_set_down_goes_with_the_skill() {
    let mut l = Lab::with(7, 0);
    l.uses(ahead(3.0), 1.0);
    assert_eq!(l.h.standing.len(), 1);
    l.h.put_skill(&l.m, 0, 1).unwrap();
    assert!(l.h.standing.is_empty());
}

#[test]
fn a_choice_is_kept_and_odd_ones_are_put_right() {
    let c = Content::game().unwrap();
    let mut save = Save::default();
    save.sheet.level = 12;
    save.skills.slots = [5, 5, 200, 9];
    save.skills.ways = vec![(5, 1), (5, 2), (9, 3), (77, 1), (6, 9), (1, 0)];
    let h = Hero::new(c.clone(), save, 1);
    // (Never twice; what is unknown gives way to the first ones that are free.)
    assert_eq!(h.save.skills.slots, [5, 1, 2, 9]);
    assert_eq!(h.save.way_of(&c, 5), 1);
    assert_eq!(h.save.way_of(&c, 9), 0, "level 17");
    let again = Save::read(&c, &h.save.write()).unwrap();
    assert_eq!(again, h.save);
    // Later it counts.
    let mut later = again;
    later.sheet.level = 17;
    assert_eq!(later.way_of(&c, 9), 3);
}

// ---- Saves of before -----------------------------------------------------------------------------

#[test]
fn whoever_played_before_keeps_the_four_skills_where_they_were() {
    let c = Content::game().unwrap();
    for (text, level) in [
        (include_str!("../../client/tests/saves/v1.json"), 0),
        (include_str!("../../client/tests/saves/v5.json"), 0),
        (include_str!("data/save_v3.json"), 5),
        (include_str!("data/save_act2_end.json"), 0),
    ] {
        let mut v: serde_json::Value = serde_json::from_str(text).unwrap();
        // (The game keeps the warden inside a file of its own.)
        let v = if v["save"].is_object() {
            v["save"].take()
        } else {
            v
        };
        for lower in [false, true] {
            let mut v = v.clone();
            if lower {
                v["sheet"]["level"] = 1.into();
                v["learned"] = serde_json::json!([]);
            }
            let s = Save::read(&c, &v.to_string()).unwrap();
            assert!(level == 0 || lower || s.sheet.level == level);
            assert_eq!(s.version, SAVE_VERSION);
            assert_eq!(s.skills.slots, [1, 2, 3, 4], "at level {}", s.sheet.level);
            let h = Hero::new(c.clone(), s, 1);
            assert!((0..4).all(|i| h.ready(i)));
            // And they know all that their level gives, some of it new to them.
            let of = |s: &SkillDef| s.level <= h.save.sheet.level;
            for s in c.hero.pool.iter().filter(|s| of(s)) {
                assert!(h.save.knows(&c, s.id, 0));
            }
            let unseen = h.save.unseen(&c).filter(|u| u.1 == 0).count();
            let new = c.hero.pool.iter().filter(|s| of(s) && s.id > 4).count();
            assert_eq!(unseen, new);
            let again = Save::read(&c, &h.save.write()).unwrap();
            assert_eq!(again, h.save);
        }
    }
}

// ---- What they do --------------------------------------------------------------------------------

#[test]
fn mown_field() {
    // Around, and away.
    let mut l = Lab::with(1, 0);
    for (i, p) in [ahead(2.0), ahead(-2.0), ahead(4.6)]
        .into_iter()
        .enumerate()
    {
        l.foe(i as u16, p);
    }
    let out = l.uses(ahead(2.0), 1.0);
    assert_eq!([0, 1, 2].map(|i| times(&l, &out, i)), [1, 1, 0]);
    assert!(pushed(&out, 0, ahead(2.0), HERE) > 0.8);
    // Half Moon: farther, only ahead.
    let mut l = Lab::with(1, 1);
    for (i, p) in [ahead(2.0), ahead(-2.0), ahead(4.6)]
        .into_iter()
        .enumerate()
    {
        l.foe(i as u16, p);
    }
    let out = l.uses(ahead(2.0), 1.0);
    assert_eq!([0, 1, 2].map(|i| times(&l, &out, i)), [1, 0, 1]);
    // Walking Field: four strokes, and one walks.
    let mut l = Lab::with(1, 2);
    l.foe(0, ahead(2.0));
    let input = Input {
        aim: ahead(2.0),
        skill: Some(0),
        go: v2(0.6, 0.0),
        ..Default::default()
    };
    let out = l.run(2.0, input);
    let (n, sum) = struck(&l, &out, 0);
    assert_eq!(n, 4);
    assert!(near(sum, 5.0), "{sum}");
    assert!(l.h.pos.dist(HERE) > 1.5);
    // (And no more than four are seen: one falls, three again.)
    let again = |out: &[Out]| {
        let all = out.iter().filter(|o| matches!(o, Out::Again { .. }));
        all.count()
    };
    assert_eq!(again(&out), 3);
    // Gleaning: the others come back sooner, this one does not.
    let mut l = Lab::with(1, 3);
    for i in 0..3 {
        l.foe(i, ahead(1.0 + 0.5 * f32::from(i)));
    }
    (l.h.cooldowns, l.h.stock) = ([0.0, 5.0, 9.0, 9.0], [1, 0, 0, 0]);
    l.uses(ahead(2.0), 1.0);
    let [own, a, b, _] = l.h.cooldowns;
    assert!((a - 2.5).abs() < 0.1 && (b - 6.5).abs() < 0.1, "{a} {b}");
    assert!(own > 4.9);
}

#[test]
fn coffin_nail() {
    let two = |way: u8| {
        let mut l = Lab::with(2, way);
        l.foe(0, ahead(3.0));
        l.foe(1, ahead(5.5));
        l.foe(2, ahead(8.5));
        l
    };
    let mut l = two(0);
    let out = l.uses(ahead(3.0), 1.5);
    assert_eq!([0, 1, 2].map(|i| times(&l, &out, i)), [1, 1, 1]);
    // Handful of Nails: five, spread out, not far.
    let mut l = two(1);
    l.foe(3, HERE + V2::from_angle(0.4) * 4.0);
    let seen = l.uses(ahead(3.0), 0.25);
    assert_eq!(l.h.flying.len(), 5);
    let rest = l.run(1.2, Input::default());
    let out = [seen, rest].concat();
    assert_eq!([0, 2, 3].map(|i| times(&l, &out, i).min(1)), [1, 0, 1]);
    // Nailed Down: only the first, and hard.
    let mut l = two(2);
    let out = l.uses(ahead(3.0), 1.5);
    assert_eq!([0, 1, 2].map(|i| times(&l, &out, i)), [1, 0, 0]);
    let gaunt = &l.c.foe(1).unwrap();
    assert!(f32::from(staggers(&out, 0)) >= gaunt.poise);
    // Drawn Nail: twice through everybody within its reach, and it ends at us.
    let mut l = two(3);
    let out = l.uses(ahead(3.0), 2.0);
    assert_eq!([0, 1, 2].map(|i| times(&l, &out, i)), [2, 2, 2]);
    assert!(l.h.flying.is_empty());
}

#[test]
fn hallowed_ground() {
    // Where one points, for four seconds.
    let mut l = Lab::with(3, 0);
    l.foe(0, ahead(5.0));
    let out = l.uses(ahead(5.0), 6.0);
    let n = times(&l, &out, 0);
    assert!((8..=9).contains(&n), "{n}");
    // Walking Ground: around us, wherever we go.
    let mut l = Lab::with(3, 1);
    l.uses(ahead(1.0), 0.8);
    l.run(
        0.8,
        Input {
            go: v2(1.0, 0.0),
            ..Default::default()
        },
    );
    let [b] = &l.h.burning[..] else {
        panic!("one of it")
    };
    assert!(b.follows && b.pos.dist(l.h.pos) < 0.2 && l.h.pos.dist(HERE) > 3.0);
    // Turned Earth: nothing for a second, then hard.
    let mut l = Lab::with(3, 2);
    l.foe(0, ahead(5.0));
    let out = l.uses(ahead(5.0), 1.2);
    assert_eq!(times(&l, &out, 0), 0);
    let out = l.run(0.3, Input::default());
    let (n, sum) = struck(&l, &out, 0);
    assert!(n == 1 && near(sum, 4.0) && staggers(&out, 0) > 30);
    // Row of Graves: three, one behind the other.
    let mut l = Lab::with(3, 3);
    l.foe(0, ahead(2.5));
    l.foe(1, ahead(8.0));
    let out = l.uses(ahead(3.0), 0.5);
    assert_eq!(l.h.burning.len(), 3);
    assert_eq!([0, 1].map(|i| times(&l, &out, i)), [1, 1]);
}

/// With a wall just ahead Row of Graves still has one grave, on this side of it.
#[test]
fn a_row_of_graves_before_a_wall() {
    let mut l = Lab::with(3, 3);
    let c = l.c.clone();
    let area = c.area(1).unwrap();
    let clear = |to: V2| area.ground.clear(l.h.pos, to, 0.05, l.m.open());
    // (Wherever a wall is from where we stand, we go up to it.)
    let (dir, wall) = (0..32)
        .map(|i| V2::from_angle(i as f32 * std::f32::consts::TAU / 32.0))
        .find_map(|d| {
            let far = (4..200).map(|k| k as f32 * 0.1);
            let far = far.into_iter().find(|k| !clear(HERE + d * *k))?;
            Some((d, HERE + d * far))
        })
        .unwrap();
    l.h.pos = wall - dir * 1.6;
    l.h.cooldowns = [0.0; 4];
    l.foe(0, wall - dir * 0.7);
    let out = l.uses(wall, 0.5);
    assert_eq!(l.h.burning.len(), 1);
    assert!(l.h.burning[0].pos.dist(l.h.pos) < 1.7);
    assert_eq!(times(&l, &out, 0), 1);
}

#[test]
fn wardens_leap() {
    let row = |way: u8| {
        let mut l = Lab::with(4, way);
        l.foe(0, ahead(2.5));
        l.foe(1, ahead(5.5) + v2(0.0, 2.6));
        l
    };
    let mut l = row(0);
    let out = l.uses(ahead(3.0), 0.8);
    assert_eq!([0, 1].map(|i| times(&l, &out, i)), [1, 0]);
    assert!(l.h.pos.dist(ahead(5.5)) < 0.3);
    // Heavy Landing: whoever is where it ends, nobody on the way.
    let mut l = row(1);
    l.foe(2, ahead(1.0));
    let out = l.uses(ahead(3.0), 0.8);
    assert_eq!([2, 1].map(|i| times(&l, &out, i)), [0, 1]);
    assert!(l.h.pos.dist(ahead(5.5)) < 0.3);
    // Parting Earth: away from them, and they are struck.
    let mut l = Lab::with(4, 2);
    l.foe(0, ahead(2.0));
    let out = l.uses(ahead(2.0), 0.8);
    assert_eq!(times(&l, &out, 0), 1);
    assert!(l.h.pos.x < HERE.x - 1.5, "{:?}", l.h.pos);
    // Nobody There: farther, and nothing hurts.
    let mut l = Lab::with(4, 3);
    l.threat(250);
    let out = l.uses(ahead(3.0), 0.8);
    assert!(!hurt(&out) && l.h.pos.dist(HERE) > 5.6, "{:?}", l.h.pos);
    let mut l = Lab::with(4, 0);
    l.threat(130);
    assert!(hurt(&l.uses(ahead(3.0), 0.8)), "the plain one is no dodge");
}

#[test]
fn coffin_lid() {
    // The first blow does nothing, and is answered.
    let mut l = Lab::with(5, 0);
    l.foe(0, ahead(2.5));
    l.threat(400);
    let out = l.uses(ahead(2.0), 1.0);
    assert!(!hurt(&out) && out.iter().any(|o| matches!(o, Out::Caught { .. })));
    let (n, sum) = struck(&l, &out, 0);
    assert!(n == 1 && near(sum, 3.8));
    assert!(l.h.cooldowns[0] > 5.0);
    // Nothing to catch: no blow, and it is up again sooner. Too late: it hurts.
    let mut l = Lab::with(5, 0);
    l.foe(0, ahead(2.5));
    let out = l.uses(ahead(2.0), 1.4);
    assert!(times(&l, &out, 0) == 0 && l.h.cooldowns[0] < 3.0);
    l.run(4.0, Input::default());
    l.threat(1300);
    assert!(hurt(&l.uses(ahead(2.0), 1.6)));
    // Shut Fast: all of them, for two seconds; it heals and answers nothing.
    let mut l = Lab::with(5, 1);
    l.foe(0, ahead(2.5));
    l.h.hp = l.h.stats.hp * 0.5;
    l.threat(400);
    let input = Input {
        aim: ahead(2.0),
        skill: Some(0),
        keep: [true, false, false, false],
        ..Default::default()
    };
    let mut out = l.run(1.0, input);
    l.threat(500);
    out.extend(l.run(
        1.2,
        Input {
            skill: None,
            ..input
        },
    ));
    assert!(!hurt(&out) && times(&l, &out, 0) == 0);
    let part = l.h.hp / l.h.stats.hp;
    assert!((part - 0.66).abs() < 0.01, "{part}");
    // And one strikes harder for a while.
    l.foes[0].2 = ahead(1.5);
    let blow = Input {
        aim: ahead(1.5),
        attack: true,
        ..Default::default()
    };
    let out = l.run(0.3, blow);
    assert!(
        near(struck(&l, &out, 0).1, 0.9 * 1.6),
        "{:?}",
        struck(&l, &out, 0)
    );
    // Splinters: nails to all sides, farther than the blow would reach.
    let mut l = Lab::with(5, 2);
    l.foe(0, ahead(5.5));
    l.foe(1, ahead(-5.5));
    l.threat(300);
    let out = l.uses(ahead(2.0), 1.2);
    assert!(!hurt(&out));
    assert_eq!([0, 1].map(|i| times(&l, &out, i)), [1, 1]);
    // Slammed Shut: with something caught or without, ahead.
    for blow in [false, true] {
        let mut l = Lab::with(5, 3);
        l.foe(0, ahead(2.5));
        l.foe(1, ahead(-2.5));
        if blow {
            l.threat(200);
        }
        let out = l.uses(ahead(2.0), 1.0);
        assert!(!hurt(&out));
        assert_eq!([0, 1].map(|i| times(&l, &out, i)), [1, 0], "{blow}");
    }
}

#[test]
fn a_lid_catches_shots_but_no_fire() {
    let mut l = Lab::with(5, 0);
    let shots = |l: &Lab| ServerMsg::Shots {
        at: l.m.now as u32,
        enemy: EnemyId(7),
        kind: l.c.foes.iter().find(|f| f.key == "candler").unwrap().id,
        attack: 0,
        from: ahead(4.0).into(),
        dirs: [Angle::new(std::f32::consts::PI)].into_iter().collect(),
    };
    let msg = shots(&l);
    l.hear(msg);
    let out = l.uses(ahead(2.0), 1.2);
    assert!(!hurt(&out) && out.iter().any(|o| matches!(o, Out::Caught { .. })));
    l.run(9.0, Input::default());
    l.hear(ServerMsg::Zone(Zone {
        at: l.m.now as u32,
        kind: ZoneKind::Hazard(0),
        pos: l.h.pos.into(),
        radius: 40,
        windup: 100,
        life: 3000,
        damage: 9,
    }));
    assert!(hurt(&l.uses(ahead(2.0), 1.0)), "the ground burns under it");
}

#[test]
fn winding_sheet() {
    // Towards us, and nobody past us.
    let mut l = Lab::with(6, 0);
    l.foe(0, ahead(7.0));
    l.foe(1, ahead(2.0));
    let out = l.uses(ahead(7.0), 0.8);
    let (far, close) = (
        pushed(&out, 0, ahead(7.0), HERE),
        pushed(&out, 1, ahead(2.0), HERE),
    );
    assert!((-6.2..-5.5).contains(&far), "{far}");
    assert!((-1.1..-0.8).contains(&close), "{close}");
    assert!(l.h.pos.dist(HERE) < 0.1);
    // Gathered Folds: to the middle of where one points.
    let mut l = Lab::with(6, 1);
    l.foe(0, ahead(3.0));
    l.foe(1, ahead(8.0));
    let out = l.uses(ahead(5.5), 0.8);
    for (id, at) in [(0, ahead(3.0)), (1, ahead(8.0))] {
        assert!(pushed(&out, id, at, ahead(5.5)) < -1.3, "{id}");
    }
    // The Other End: we go, they stay.
    let mut l = Lab::with(6, 2);
    l.foe(0, ahead(3.0));
    l.foe(1, ahead(7.0));
    let out = l.uses(ahead(7.0), 0.8);
    assert!(pushed(&out, 1, ahead(7.0), HERE).abs() < 0.2);
    let left = l.h.pos.dist(ahead(7.0));
    assert!((0.9..1.8).contains(&left), "{left}");
    // Tight Knot: once more, a moment later.
    let mut l = Lab::with(6, 3);
    l.foe(0, ahead(3.0));
    let out = l.uses(ahead(3.0), 0.6);
    assert_eq!(times(&l, &out, 0), 1);
    let out = l.run(0.8, Input::default());
    assert_eq!(times(&l, &out, 0), 1);
    assert!(pushed(&out, 0, ahead(3.0), HERE) < -1.0);
}

#[test]
fn grave_candle() {
    // By itself, at the nearest who is awake, until it is burnt down.
    let mut l = Lab::with(7, 0);
    l.foe(0, ahead(6.0));
    l.foes.push((1, 1, ahead(4.0), Act::Idle));
    let out = l.uses(ahead(3.0), 9.0);
    let n = times(&l, &out, 0);
    assert!((11..=13).contains(&n), "{n}");
    assert_eq!(times(&l, &out, 1), 0, "asleep");
    l.run(0.6, Input::default());
    assert!(l.h.standing.is_empty());
    // Three Stubs.
    let mut l = Lab::with(7, 1);
    l.foe(0, ahead(3.0));
    let out = l.uses(ahead(3.0), 4.0);
    assert_eq!(l.h.standing.len(), 3);
    assert!(times(&l, &out, 0) >= 11);
    // Vigil Light: heals whoever stands there, and only there.
    for (at, heals) in [(2.0, true), (5.9, false)] {
        let mut l = Lab::with(7, 2);
        l.h.hp = l.h.stats.hp * 0.5;
        l.foe(0, ahead(9.0));
        l.uses(ahead(at), 4.0);
        let more = l.h.hp / l.h.stats.hp - 0.5;
        assert_eq!(more > 0.05, heals, "{more}");
    }
    // Waiting Wick: nobody there, nothing; somebody comes, and it bursts.
    let mut l = Lab::with(7, 3);
    l.foe(0, ahead(7.0));
    let out = l.uses(ahead(3.0), 3.0);
    assert!(times(&l, &out, 0) == 0 && l.h.standing.len() == 1);
    l.foes[0].2 = ahead(4.0);
    let out = l.run(0.5, Input::default());
    let (n, sum) = struck(&l, &out, 0);
    assert!(n == 1 && near(sum, 3.0) && l.h.standing.is_empty());
    // Or its time is over.
    let mut l = Lab::with(7, 3);
    l.foe(0, ahead(5.8));
    let out = l.uses(ahead(3.0), 12.6);
    assert_eq!(times(&l, &out, 0), 1);
}

#[test]
fn grave_salt() {
    // As long as the button is held, and ahead.
    let one = |way: u8, held: f32| {
        let mut l = Lab::with(8, way);
        l.foe(0, ahead(3.0));
        l.foe(1, ahead(-2.0));
        let out = l.holds(ahead(3.0), held, 4.0);
        (struck(&l, &out, 0), times(&l, &out, 1), l)
    };
    let (short, _, _) = one(0, 0.8);
    let (long, behind, l) = one(0, 9.0f32.min(3.9));
    assert!((2..=4).contains(&short.0), "{short:?}");
    assert!(long.0 == 10 && behind == 0, "{long:?}");
    assert!(l.h.busy() <= 0.0);
    // One walks slowly, and turns with where one points.
    let mut l = Lab::with(8, 0);
    let input = Input {
        go: v2(1.0, 0.0),
        aim: ahead(-3.0),
        skill: Some(0),
        keep: [true, false, false, false],
        ..Default::default()
    };
    l.run(1.15, input);
    let far = l.h.pos.dist(HERE);
    assert!((2.0..3.2).contains(&far), "{far}");
    // A dodge ends it.
    l.run(
        0.1,
        Input {
            dodge: true,
            skill: None,
            ..input
        },
    );
    assert!(l.h.holding().is_none());
    // Salt Ring: behind, too.
    let (_, behind, _) = one(1, 1.0);
    assert!(behind >= 3);
    // Full Hand: once, and the harder the longer.
    let (tap, _, _) = one(2, 0.1);
    let (held, _, _) = one(2, 2.0);
    assert_eq!((tap.0, held.0), (1, 1));
    assert!(
        near(held.1, 8.8) && tap.1 < held.1 / 2.0,
        "{tap:?} {held:?}"
    );
    // Salted Earth: the ground burns on after the button is let go.
    let mut l = Lab::with(8, 3);
    l.foe(0, ahead(2.8));
    l.holds(ahead(3.0), 1.5, 2.0);
    assert!(l.h.burning.len() >= 2);
    let out = l.run(2.0, Input::default());
    assert!(times(&l, &out, 0) >= 3);
}

#[test]
fn black_ribbon() {
    // Nobody there: it has not been used.
    let mut l = Lab::with(9, 0);
    let out = l.uses(ahead(3.0), 0.5);
    assert!(out.contains(&Out::Nobody) && l.h.ready(0));
    // It keeps what we do, and bursts with it for those around when they die.
    let nails = |l: &mut Lab, n: usize| {
        for _ in 0..n {
            (l.h.cooldowns[1], l.h.stock[1]) = (0.0, 1);
            l.run(
                0.7,
                Input {
                    aim: ahead(4.0),
                    skill: Some(1),
                    ..Default::default()
                },
            );
        }
    };
    let ties = |way: u8| {
        let mut l = Lab::with(9, way);
        l.foe(0, ahead(4.0));
        l.foe(1, ahead(4.0) + v2(0.0, 2.0));
        l.foe(2, ahead(4.0) - v2(0.0, 2.0));
        l
    };
    let mut l = ties(0);
    l.uses(ahead(4.0), 0.5);
    assert_eq!(l.h.ribbon.as_ref().map(|r| r.enemy), Some(EnemyId(0)));
    nails(&mut l, 5);
    l.dies(0);
    let out = l.run(0.2, Input::default());
    assert!(l.h.ribbon.is_none());
    let (n, sum) = struck(&l, &out, 1);
    // (Five nails of 1.7, two fifths of it, some of them critical.)
    assert!(n == 1 && (2.9..5.6).contains(&sum), "{sum}");
    // Or when the time is over, with something in it even if we did nothing.
    let mut l = ties(0);
    let out = l.uses(ahead(4.0), 6.5);
    assert!(near(struck(&l, &out, 1).1, 1.6));
    // Passed On.
    let mut l = ties(1);
    l.uses(ahead(4.0), 0.5);
    l.dies(0);
    let out = l.run(0.2, Input::default());
    assert!(out.iter().any(|o| matches!(o, Out::Passes { .. })));
    let on = l.h.ribbon.as_ref().map(|r| r.enemy.0);
    assert!(on.is_some_and(|e| e == 1 || e == 2) && times(&l, &out, 1) == 0);
    // Tied anew while the old one holds: that one bursts with what it has kept, and there is one again.
    for way in [0, 1] {
        let mut l = ties(way);
        l.uses(ahead(4.0), 0.5);
        nails(&mut l, 5);
        (l.h.cooldowns[0], l.h.stock[0]) = (0.0, 1);
        let out = l.uses(ahead(4.0), 0.5);
        let (n, sum) = struck(&l, &out, 1);
        assert!(n == 1 && sum > 2.9, "{way}: {sum}");
        assert_eq!(l.h.ribbon.as_ref().map(|r| r.enemy), Some(EnemyId(0)));
    }
    // Tied Together: the others get a part at once.
    let mut l = ties(2);
    l.uses(ahead(4.0), 0.5);
    assert_eq!(l.h.ribbon.as_ref().unwrap().others.len(), 2);
    let nail = Input {
        aim: ahead(4.0),
        skill: Some(1),
        ..Default::default()
    };
    let out = l.run(0.7, nail);
    let hits = |id: u16| {
        let all = out.iter().filter_map(move |o| match o {
            Out::Struck { enemy, damage, .. } if enemy.0 == id => Some(*damage),
            _ => None,
        });
        all.sum::<f32>()
    };
    assert!(near(hits(1), hits(0) * 0.45) && near(hits(2), hits(0) * 0.45));
    // Heavy Ribbon: again and again.
    let mut l = ties(3);
    let out = l.uses(ahead(4.0), 5.0);
    assert!((3..=5).contains(&times(&l, &out, 0)) && staggers(&out, 0) >= 26);
}

/// What tree and things do to a skill they do in whatever slot it is, and to every variant.
#[test]
fn tree_and_things_mean_the_skill_wherever_it_is() {
    let c = Content::game().unwrap();
    let mut l = Lab::at(20);
    l.h.save.learned = vec![21, 23, 24, 1, 2, 4, 6];
    l.h.dress();
    for slot in 0..4 {
        l.h.put_skill(&l.m, slot, 3).unwrap();
        let k = &l.h.kit.skills[slot];
        assert_eq!(k.charges, 1);
        assert!(near(k.cooldown, 8.25));
        for way in 0..=3 {
            l.h.choose_way(&l.m, 3, way).unwrap();
            let (k, bare) = (&l.h.kit.skills[slot], c.hero.skill(3).unwrap().with(way));
            let (now, before) = (k.leaves.unwrap(), bare.leaves.unwrap());
            assert!(near(now.damage, before.damage * 2.1), "{way}");
            assert!(near(now.secs, before.secs + 2.0), "{way}");
        }
        l.h.choose_way(&l.m, 3, 0).unwrap();
    }
    // (Two nails more, whatever the variant.)
    for way in 0..=3 {
        let bare = c.hero.skill(2).unwrap().with(way);
        let now = forged(&c, &l.h.save, 2, way).unwrap();
        let count = |a: &AttackDef| match a.strike {
            Strike::Shots { count, .. } => count,
            _ => 0,
        };
        assert_eq!(count(&now), count(bare) + 2);
    }
    // A death shortens the leap's wait in any slot, and nothing else's.
    l.h.put_skill(&l.m, 1, 4).unwrap();
    (l.h.cooldowns, l.h.stock) = ([5.0; 4], [0; 4]);
    l.foe(7, ahead(3.0));
    l.dies(7);
    assert_eq!(l.h.cooldowns, [5.0, 4.0, 5.0, 5.0]);
    // The millstones and the lantern.
    let relic = |id: u8, slot: usize, skill: u8| {
        let r = c.loot.relics.iter().find(|r| r.id == id).unwrap();
        let base = c.loot.bases.iter().find(|b| b.slot == r.slot).unwrap().id;
        let mut l = Lab::at(20);
        l.h.wear(Item {
            base,
            rarity: 4,
            level: 9,
            affixes: List::default(),
            relic: id,
        });
        l.h.put_skill(&l.m, slot, skill).unwrap();
        (0..=3u8)
            .map(|way| {
                l.h.choose_way(&l.m, skill, way).unwrap();
                let bare = c.hero.skill(skill).unwrap().with(way);
                l.h.kit.skills[slot].wide() / bare.wide()
            })
            .collect::<Vec<_>>()
    };
    assert!(relic(10, 3, 1).iter().all(|k| near(*k, 1.5)));
    assert!(relic(11, 0, 3).iter().all(|k| near(*k, 1.4)));
}

/// Everybody else in the world is told what is to be seen, and as large as it is.
#[test]
fn friends_hear_of_every_skill() {
    for id in 1..=9u8 {
        for way in 0..=3 {
            let mut t = small(5);
            t.join("Ada");
            t.join("Bryn");
            for p in &mut t.players {
                p.passive = true;
                p.hero.save.sheet.level = 20;
                p.hero.dress();
            }
            let c = t.content.clone();
            t.run(2.5, |_| false);
            let p = &mut t.players[0];
            let s = &mut p.hero.save.skills;
            (s.slots, s.ways) = ([id, 0, 0, 0], vec![(id, way)]);
            p.hero.dress();
            (p.hero.stock[0], p.hero.cooldowns[0]) = (1, 0.0);
            let aim = p.hero.pos + v2(2.0, 0.0);
            // (A ribbon needs somebody, and there is nobody here.)
            if c.hero.skill(id).unwrap().with(way).own.ribbon.is_some() {
                continue;
            }
            let mut seen = false;
            for i in 0..40 {
                let input = Input {
                    aim,
                    skill: (i == 0).then_some(0),
                    keep: [i < 20, false, false, false],
                    ..Default::default()
                };
                t.players[0].input = Some(input);
                t.frame();
                let ada = t.players[1].mirror.friends.values().next().unwrap();
                let s = ada.state.unwrap();
                seen |= s.act == HeroAct::skill(id) && s.way == way;
            }
            let told = t.players[1].heard.iter().find_map(|m| match m {
                ServerMsg::Cast { by, cast, .. } if by.0 == 0 => Some(*cast),
                _ => None,
            });
            let told = told.unwrap_or_else(|| panic!("{id}/{way}: nothing heard"));
            assert_eq!((told.skill, told.way), (id, way));
            assert!(told.size > 0 && seen, "{id}/{way}");
        }
    }
}
