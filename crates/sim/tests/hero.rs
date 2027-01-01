//! The own character: what it does, and what hits it.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::*;

/// A hero alone in a quiet corner, with a mirror that is told what the test wants.
struct Lab {
    c: std::sync::Arc<Content>,
    h: Hero,
    m: Mirror,
    at: u32,
}

const HERE: V2 = v2(-6.0, 6.0);

impl Lab {
    fn new() -> Self {
        let c = courts();
        let save = Save {
            skills: four(),
            ..Save::default()
        };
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
        Self { c, h, m, at: 1000 }
    }

    fn hear(&mut self, m: ServerMsg) {
        self.m.take(&self.c, &m);
        self.h.take(&self.m, &m);
    }

    fn foe(&mut self, kind: u8, pos: V2) {
        self.at += 1;
        let e = EnemySnap {
            id: EnemyId(7),
            kind,
            burden: 0,
            pos: pos.into(),
            face: Angle(0),
            hp: 255,
            act: Act::Move,
            attack: 0,
            since: 0,
            armour: 0,
            lit: false,
            elite: false,
        };
        let enemies = [e].into_iter().collect();
        self.hear(ServerMsg::Snapshot(Snapshot {
            at: self.at,
            area: 1,
            enemies,
            ..Default::default()
        }));
    }

    fn run(&mut self, secs: f32, input: Input) -> Vec<Out> {
        let mut out = Vec::new();
        for i in 0..(secs / FRAME) as u32 {
            self.m.step(&self.c, FRAME);
            // (Pressed once; the attack button is held.)
            let first = i == 0;
            let now = Input {
                skill: input.skill.filter(|_| first),
                dodge: input.dodge && first,
                toll: input.toll && first,
                ..input
            };
            out.extend(self.h.step(FRAME, &now, &mut self.m));
        }
        out
    }

    /// The gaunt's club comes down on us in so many ms.
    fn threat(&mut self, ms: u16) {
        let at = self.m.now as u32;
        self.hear(ServerMsg::Telegraph {
            at,
            windup: ms,
            enemy: EnemyId(7),
            kind: 1,
            attack: 0,
            from: (HERE - v2(1.0, 0.0)).into(),
            dir: Angle(0),
            marks: List::default(),
        });
    }
}

fn struck(out: &[Out]) -> usize {
    out.iter()
        .filter(|o| matches!(o, Out::Struck { .. }))
        .count()
}

fn hurt(out: &[Out]) -> bool {
    out.iter().any(|o| matches!(o, Out::Hurt { .. }))
}

#[test]
fn three_blows_make_a_chain() {
    let mut l = Lab::new();
    l.foe(1, HERE + v2(1.5, 0.0));
    let aim = HERE + v2(1.5, 0.0);
    let out = l.run(
        1.6,
        Input {
            aim,
            attack: true,
            ..Default::default()
        },
    );
    let swings: Vec<_> = out
        .iter()
        .filter_map(|o| match o {
            Out::Swing(i) => Some(*i),
            _ => None,
        })
        .collect();
    assert_eq!(swings[..4], [0, 1, 2, 0]);
    assert!(struck(&out) >= 3);
    assert!(l.h.bell >= 9.0, "it charges the bell: {}", l.h.bell);
    // Nobody there: nothing is hit.
    l.h.pos = HERE;
    let out = l.run(
        0.5,
        Input {
            aim: HERE - v2(3.0, 0.0),
            attack: true,
            ..Default::default()
        },
    );
    assert_eq!(struck(&out), 0);
}

#[test]
fn skills_have_cooldowns_and_a_press_too_early_counts() {
    let mut l = Lab::new();
    l.foe(1, HERE + v2(6.0, 0.0));
    let aim = HERE + v2(6.0, 0.0);
    let nail = Input {
        aim,
        skill: Some(1),
        ..Default::default()
    };
    let out = l.run(0.6, nail);
    assert!(out.contains(&Out::Skill(1)) && struck(&out) == 1, "{out:?}");
    assert!(l.h.cooldowns[1] > 3.0);
    assert!(!l.run(0.5, nail).contains(&Out::Skill(1)));
    let rest = l.h.cooldowns[1] - 0.1;
    l.run(rest, Input::default());
    assert!(l.run(0.3, nail).contains(&Out::Skill(1)), "0.1 s early");
    // The ground burns for a while.
    l.run(1.0, Input::default());
    let out = l.run(
        4.8,
        Input {
            skill: Some(2),
            ..nail
        },
    );
    assert!(struck(&out) >= 6, "{}", struck(&out));
    // The leap goes somewhere.
    let before = l.h.pos;
    l.run(
        1.0,
        Input {
            skill: Some(3),
            ..nail
        },
    );
    assert!(l.h.pos.dist(before) > 4.0);
}

#[test]
fn what_is_dodged_does_not_hurt() {
    let mut l = Lab::new();
    l.run(0.3, Input::default());
    l.threat(400);
    let out = l.run(0.8, Input::default());
    assert!(hurt(&out));
    assert!(l.h.hp < l.h.stats.hp);
    let hp = l.h.hp;
    l.h.pos = HERE;
    l.run(0.6, Input::default());
    l.threat(400);
    assert!(!hurt(&l.run(0.3, Input::default())));
    // In place, against the wall of nothing: only the timing saves us.
    let out = l.run(
        0.5,
        Input {
            dodge: true,
            go: v2(0.0, 0.0),
            ..Default::default()
        },
    );
    assert!(!hurt(&out), "{out:?}");
    assert!(l.h.hp >= hp);
    // Called off.
    l.h.pos = HERE;
    l.threat(400);
    let at = l.m.now as u32 + 100;
    l.hear(ServerMsg::Cancel {
        at,
        enemy: EnemyId(7),
    });
    assert!(!hurt(&l.run(0.8, Input::default())));
    // One step aside is enough, too.
    l.h.pos = HERE;
    l.threat(400);
    assert!(!hurt(&l.run(
        0.8,
        Input {
            go: v2(1.0, 0.0),
            ..Default::default()
        }
    )));
}

#[test]
fn down_and_up_again() {
    let mut l = Lab::new();
    l.run(0.3, Input::default());
    l.h.hp = 3.0;
    l.threat(100);
    let out = l.run(0.5, Input::default());
    assert!(out.contains(&Out::Down) && out.contains(&Out::Send(ClientMsg::Downed)));
    let pos = l.h.pos;
    l.run(
        0.5,
        Input {
            go: v2(1.0, 0.0),
            attack: true,
            dodge: true,
            ..Default::default()
        },
    );
    assert!(l.h.downed && l.h.pos == pos);
    l.hear(ServerMsg::Lifted {
        player: PlayerId(3),
        by: None,
    });
    assert!(l.h.downed, "that was somebody else");
    l.hear(ServerMsg::Lifted {
        player: PlayerId(0),
        by: None,
    });
    assert!(!l.h.downed && l.h.hp > 40.0);
    l.h.hp = 0.0;
    l.hear(ServerMsg::Wake {
        at: 1,
        pos: Pos::new(1.0, 2.0),
    });
    assert!(l.h.pos.dist(v2(1.0, 2.0)) < 0.1 && l.h.hp == l.h.stats.hp);
}

#[test]
fn levels_and_clothes() {
    let mut l = Lab::new();
    let before = l.h.stats;
    let need = l.h.needed();
    let death = |xp| ServerMsg::Death {
        at: 0,
        enemy: EnemyId(1),
        kind: 1,
        pos: Pos::default(),
        by: None,
        xp,
    };
    l.hear(death(need as u16 - 1));
    assert_eq!(l.h.save.sheet.level, 1);
    l.hear(death(1));
    assert_eq!((l.h.save.sheet.level, l.h.save.xp), (2, 0.0));
    assert!(l.h.stats.power > before.power && l.h.stats.hp > before.hp);
    let sword = |level| Item {
        base: 1,
        rarity: 0,
        level,
        affixes: List::default(),
        relic: 0,
    };
    let bare = l.h.stats.power;
    assert_eq!(l.h.wear(sword(1)), None);
    assert!(l.h.stats.power > bare);
    assert_eq!(l.h.wear(sword(5)), Some(sword(1)), "one of each kind");
    let odd = Item {
        base: 250,
        ..sword(1)
    };
    assert_eq!(l.h.wear(odd), None);
    assert_eq!(l.h.save.worn, [sword(5)], "what is not known is not worn");
    // What is saved can be read again.
    let text = serde_json::to_string(&l.h.save).unwrap();
    assert_eq!(serde_json::from_str::<Save>(&text).unwrap(), l.h.save);
}

/// Support, shooter and zoner in one.
#[test]
fn a_candler_shoots_burns_and_heals() {
    let c = courts();
    let mut w = World::new(c, 6);
    let me = w.join(Sheet::default(), true, None).unwrap();
    let state = PlayerState {
        pos: HERE.into(),
        hp: 9,
        hp_max: 9,
        ..Default::default()
    };
    w.handle(me, ClientMsg::State(state));
    w.put(1, "candler", v2(0.0, 6.0)).unwrap();
    let mates: Vec<_> = (0..3)
        .map(|i| w.put(1, "pallbearer", v2(-1.0, 5.0 + i as f32)).unwrap())
        .collect();
    for m in &mates {
        let hit = ClientMsg::Hit {
            enemy: *m,
            source: 0,
            damage: 150,
            stagger: 0,
            crit: false,
            dir: Angle(0),
            push: 0,
        };
        w.handle(me, hit);
    }
    let hp = |w: &World| -> f32 {
        w.foes(1)
            .iter()
            .filter(|f| mates.contains(&f.id))
            .map(|f| f.hp)
            .sum()
    };
    let before = hp(&w);
    let (mut shots, mut zones, mut near) = (0, 0, f32::MAX);
    for _ in 0..30 * 40 {
        w.step(1.0 / 30.0);
        for (_, m) in w.drain() {
            match m {
                ServerMsg::Shots { dirs, .. } => shots += dirs.len(),
                ServerMsg::Zone(z) if z.life > 0 => zones += 1,
                _ => {}
            }
        }
        let candler = w
            .foes(1)
            .iter()
            .find(|f| w.content().foes[f.def].key == "candler")
            .unwrap();
        near = near.min(candler.pos.dist(HERE));
    }
    assert!(shots >= 9 && zones >= 1, "{shots} {zones}");
    assert!(hp(&w) > before, "the others feel better");
    assert!(near > 3.5, "and it keeps away: {near}");
}

/// Nobody waits for the world: whatever is pressed has begun when the frame of the press is over.
#[test]
fn every_press_counts_in_the_same_frame() {
    let one = |input: Input| {
        let mut l = Lab::new();
        l.h.bell = 100.0;
        let out = l.run(FRAME * 1.5, input);
        (l.h.act, l.h.pos.dist(HERE), out)
    };
    let aim = HERE + v2(3.0, 0.0);
    let go = v2(0.0, 1.0);
    let plain = Input {
        aim,
        ..Default::default()
    };
    let (act, far, _) = one(Input { go, ..plain });
    assert!(act == HeroAct::Run && far > 0.05, "{far}");
    let dodge = Input {
        dodge: true,
        go,
        ..plain
    };
    let (act, far, out) = one(dodge);
    assert!(act == HeroAct::Dodge && far > 0.1 && out.contains(&Out::Dodge));
    let attack = Input {
        attack: true,
        ..plain
    };
    assert_eq!(one(attack).0, HeroAct::Swing1);
    assert_eq!(
        one(Input {
            toll: true,
            ..plain
        })
        .0,
        HeroAct::Toll
    );
    let skills = [
        HeroAct::Skill1,
        HeroAct::Skill2,
        HeroAct::Skill3,
        HeroAct::Skill4,
    ];
    for (i, act) in skills.into_iter().enumerate() {
        let skill = Some(i);
        assert_eq!(one(Input { skill, ..plain }).0, act);
    }
}
