//! The flask: what a draught does, what fills it, and that nothing else heals after a fight.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

/// Far from every waystone of the first small map, and nobody there.
const HERE: V2 = v2(20.0, 0.0);

struct Lab {
    c: std::sync::Arc<Content>,
    h: Hero,
    m: Mirror,
}

impl Lab {
    fn new(save: Save) -> Self {
        let c = courts();
        let mut h = Hero::new(c.clone(), save, 1);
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
        Self { c, h, m }
    }

    fn hear(&mut self, m: ServerMsg) {
        self.m.take(&self.c, &m);
        self.h.take(&self.m, &m);
    }

    /// The button is pressed once.
    fn run(&mut self, secs: f32, mut input: Input) -> Vec<Out> {
        let mut out = Vec::new();
        for _ in 0..(secs / FRAME).round() as u32 {
            self.m.step(&self.c, FRAME);
            out.extend(self.h.step(FRAME, &input, &mut self.m));
            input.drink = false;
        }
        out
    }

    fn wound(&mut self, part: f32) {
        self.h.hp = self.h.stats.hp * part;
    }

    fn part(&self) -> f32 {
        self.h.hp / self.h.stats.hp
    }
}

fn drink() -> Input {
    Input {
        drink: true,
        ..Default::default()
    }
}

fn draughts(out: &[Out]) -> usize {
    out.iter().filter(|o| **o == Out::Drink).count()
}

#[test]
fn a_draught_heals_quickly_while_one_walks_and_a_blow_does_not_stop_it() {
    let mut l = Lab::new(Save::default());
    let def = l.c.hero.flask;
    l.wound(0.3);
    let walks = Input {
        go: v2(1.0, 0.0),
        ..drink()
    };
    let before = l.h.pos;
    assert_eq!(draughts(&l.run(def.sip * 0.5, walks)), 1);
    assert!(l.h.pos.dist(before) > 0.5, "one walks on");
    // The gaunt's club, in the middle of it.
    let at = l.m.now as u32;
    let pos = l.h.pos;
    l.hear(ServerMsg::Telegraph {
        at,
        windup: 60,
        enemy: EnemyId(7),
        kind: 1,
        attack: 0,
        from: (pos - v2(1.0, 0.0)).into(),
        dir: Angle(0),
        marks: List::default(),
    });
    let out = l.run(def.secs, Input::default());
    let lost: f32 = out
        .iter()
        .filter_map(|o| match o {
            Out::Hurt { amount } => Some(*amount),
            _ => None,
        })
        .sum();
    assert!(lost > 0.0);
    let now = l.part() + lost / l.h.stats.hp;
    assert!((now - 0.3 - def.heals).abs() < 0.02, "{now}");
    assert_eq!(l.h.flask().left, def.draughts - 1);
}

#[test]
fn nobody_drinks_in_vain() {
    let mut l = Lab::new(Save::default());
    let most = l.c.hero.flask.draughts;
    assert!(l.run(0.1, drink()).contains(&Out::Dry(Dry::Whole)));
    assert_eq!(l.h.flask().left, most);
    // (A pause between two: pressing it at once does nothing yet.)
    l.wound(0.1);
    assert_eq!(draughts(&l.run(0.2, drink())), 1);
    assert_eq!(draughts(&l.run(1.0, drink())), 0);
    for left in (0..most - 1).rev() {
        l.run(l.c.hero.flask.pause, Input::default());
        l.wound(0.1);
        assert_eq!(draughts(&l.run(0.2, drink())), 1);
        assert_eq!(l.h.flask().left, left);
    }
    l.run(l.c.hero.flask.pause, Input::default());
    let out = l.run(0.2, drink());
    assert!(out.contains(&Out::Dry(Dry::Empty)) && draughts(&out) == 0);
}

/// Nothing after a fight heals any more, and waiting neither fills the flask nor heals all of it.
#[test]
fn waiting_and_a_cleared_place_are_no_draught() {
    let empty = Save {
        flask: Some(Held { left: 0, part: 0.0 }),
        ..Save::default()
    };
    let mut l = Lab::new(empty);
    l.wound(0.6);
    let quiet = AreaState {
        area: 1,
        cleared: 1,
        ..Default::default()
    };
    l.hear(ServerMsg::Area(quiet));
    l.run(30.0, Input::default());
    assert!((l.part() - 0.6).abs() < 0.01, "{}", l.part());
    // (But nobody is left with next to nothing.)
    l.wound(0.05);
    l.run(30.0, Input::default());
    let most = l.c.hero.mend[2];
    assert!((l.part() - most).abs() < 0.01, "{}", l.part());
    assert_eq!(l.h.flask(), Held { left: 0, part: 0.0 });
    // Those who fall fill it.
    let falls = ServerMsg::Death {
        at: 1,
        enemy: EnemyId(9),
        kind: 1,
        pos: HERE.into(),
        by: None,
        xp: 5,
    };
    for _ in 0..(1.05 / l.c.hero.flask.foe) as u32 {
        l.hear(falls.clone());
    }
    assert_eq!(l.h.flask().left, 1);
}

#[test]
fn blows_that_land_fill_it() {
    let mut t = small(3);
    t.join("Ada");
    let h = &mut t.players[0].hero;
    h.save.flask = Some(Held { left: 0, part: 0.0 });
    let far = |t: &Table| {
        let h = t.players[0].hero.flask();
        f32::from(h.left) + h.part
    };
    // (Not at the first waystone, where it is full at once.)
    t.players[0].hero.save.flask = None;
    t.run(60.0, |t| t.players[0].dealt > 0.0);
    t.players[0].hero.save.flask = Some(Held { left: 0, part: 0.0 });
    t.run(4.0, |_| false);
    assert!(far(&t) > 0.0);
}

/// What is left is saved: no new flask for whoever leaves the game and comes back. An older save knows
/// nothing of it, and it is full.
#[test]
fn it_is_saved_and_an_old_save_has_a_full_one() {
    let c = courts();
    let mut l = Lab::new(Save::default());
    l.wound(0.2);
    let out = l.run(0.2, drink());
    assert!(out.contains(&Out::Save));
    let text = l.h.save.write();
    let back = Hero::new(c.clone(), Save::read(&c, &text).unwrap(), 2);
    assert_eq!(back.flask(), l.h.flask());
    assert!(back.flask().left < c.hero.flask.draughts && back.save.drank);
    let old = Save::default().write();
    assert!(!old.contains("\"flask\""), "nothing is said of a full one");
    let old = Hero::new(c.clone(), Save::read(&c, &old).unwrap(), 2);
    assert_eq!(old.flask().left, c.hero.flask.draughts);
    // Nonsense in a file is no way to more.
    let bad = Save {
        flask: Some(Held {
            left: 200,
            part: f32::NAN,
        }),
        ..Save::default()
    };
    let h = Hero::new(c.clone(), bad, 2);
    assert_eq!(h.flask().left, c.hero.flask.draughts);
}

#[test]
fn a_waystone_and_waking_fill_it_and_heal() {
    let used = Save {
        flask: Some(Held { left: 0, part: 0.4 }),
        ..Save::default()
    };
    let mut l = Lab::new(used.clone());
    let most = l.c.hero.flask.draughts;
    let stone = l.c.areas[0].def.waypoints[0].at;
    l.h.pos = stone;
    l.wound(0.3);
    l.run(20.0, Input::default());
    assert!(l.h.flask().left == most && l.part() > 0.99);
    let mut l = Lab::new(used);
    l.h.downed = true;
    l.hear(ServerMsg::Wake {
        at: 2000,
        pos: HERE.into(),
    });
    assert!(l.h.flask().left == most && l.part() > 0.99);
}

#[test]
fn friends_see_each_other_drink() {
    let mut t = small(3);
    t.join("Ada");
    t.join("Bryn");
    t.players.iter_mut().for_each(|p| p.passive = true);
    t.run(0.5, |_| false);
    let h = &mut t.players[0].hero;
    h.hp = h.stats.hp * 0.5;
    t.players[0].input = Some(drink());
    t.run(0.3, |_| false);
    let saw = |k: usize| {
        let all = t.players[k].heard.iter();
        all.filter(|m| matches!(m, ServerMsg::Drink { by } if *by == PlayerId(0)))
            .count()
    };
    assert_eq!((saw(0), saw(1)), (0, 1));
}
