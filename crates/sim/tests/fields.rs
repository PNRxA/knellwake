//! Rowanfall: fire, wind, torn ground, and what its people do.

mod common;

use std::collections::BTreeSet;

use common::*;
use knell_protocol::*;
use knell_sim::*;

const AREA: u8 = 2;

/// A world with one player in Rowanfall, far from the groups they would wake.
struct Field {
    w: World,
    me: PlayerId,
    m: Mirror,
    heard: Vec<ServerMsg>,
}

impl Field {
    fn new(pos: V2) -> Self {
        let c = Content::game().unwrap();
        let mut w = World::new(c, 5);
        let me = w.join(Sheet::default(), true, None).unwrap();
        w.open_ways(&[(AREA, 7)]);
        w.handle(me, ClientMsg::Travel { area: AREA, way: 0 });
        let mut f = Self {
            w,
            me,
            m: Mirror::default(),
            heard: vec![],
        };
        f.stand(pos);
        f.run(0.0);
        f
    }

    fn stand(&mut self, pos: V2) {
        let s = PlayerState {
            pos: pos.into(),
            hp: 100,
            hp_max: 100,
            ..Default::default()
        };
        self.w.handle(self.me, ClientMsg::State(s));
    }

    fn run(&mut self, secs: f32) {
        for _ in 0..=(secs * 30.0) as u32 {
            for (_, m) in self.w.drain() {
                self.m.take(&self.w.content().clone(), &m);
                self.heard.push(m);
            }
            if secs > 0.0 {
                self.w.step(1.0 / 30.0);
                self.m.step(&self.w.content().clone(), 1.0 / 30.0);
            }
        }
    }

    fn foe(&self, id: EnemyId) -> Option<&Foe> {
        self.w.foes(AREA).iter().find(|f| f.id == id)
    }

    fn until(&mut self, secs: f32, f: impl Fn(&Self) -> bool) -> bool {
        (0..(secs * 30.0) as u32).any(|_| {
            self.run(0.04);
            f(self)
        })
    }

    fn told(&self, f: impl Fn(&ServerMsg) -> bool) -> usize {
        self.heard.iter().filter(|m| f(m)).count()
    }

    fn hit(&mut self, enemy: EnemyId, damage: u16, stagger: u8) {
        let m = ClientMsg::Hit {
            enemy,
            source: 0,
            damage,
            stagger,
            crit: false,
            dir: Angle(0),
            push: 0,
        };
        self.w.handle(self.me, m);
    }
}

#[test]
fn stubble_burns_spreads_hurts_and_grows_again() {
    // In the ford: outside of the zone where fires begin by themselves.
    let mut f = Field::new(v2(49.0, -18.0));
    let c = f.w.content().clone();
    let stubble = &c.area(AREA).unwrap().stubble;
    let at = v2(64.0, -25.0);
    let gaunt = f.w.put(AREA, "pressman", at).unwrap();
    let full = f.foe(gaunt).unwrap().hp;
    f.w.handle(f.me, ClientMsg::Spark { pos: at.into() });
    f.run(0.3);
    let first = f.m.fires.len();
    assert!((3..12).contains(&first), "{first}");
    f.run(1.2);
    assert!(f.m.fires.len() > first);
    assert!(f.foe(gaunt).unwrap().hp < full, "enemies burn, too");
    f.run(6.0);
    // The client knows the same fire, and it stays in its patch.
    let mut burnt = BTreeSet::new();
    for m in &f.heard {
        if let ServerMsg::Fire { cells, .. } = m {
            burnt.extend(cells.iter().copied());
        }
    }
    assert!(burnt.len() > 40, "{}", burnt.len());
    assert!(
        burnt
            .iter()
            .all(|c| stubble.cell(stubble.at(*c)) == Some(*c))
    );
    assert!(
        burnt
            .iter()
            .all(|c| stubble.at(*c).x < 73.0 && stubble.at(*c).z < -16.0)
    );
    // It goes out in the end; at once nothing is there to burn again, later there is.
    assert!(
        f.until(90.0, |f| f.m.fires.is_empty()),
        "for ever: {}",
        f.m.fires.len()
    );
    let count = |f: &Field| f.told(|m| matches!(m, ServerMsg::Fire { .. }));
    f.run(40.0);
    let before = count(&f);
    f.w.handle(f.me, ClientMsg::Spark { pos: at.into() });
    f.run(0.1);
    assert!(count(&f) > before);
}

#[test]
fn a_lit_stookling_carries_fire_and_ends_in_it() {
    let mut f = Field::new(v2(63.0, -26.0));
    let mut ids = Vec::new();
    for i in 0..5 {
        ids.push(
            f.w.put(AREA, "stookling", v2(69.0 + i as f32 * 0.7, -26.0))
                .unwrap(),
        );
    }
    f.w.handle(
        f.me,
        ClientMsg::Spark {
            pos: Pos::new(70.0, -26.0),
        },
    );
    assert!(f.until(3.0, |f| f.w.foes(AREA).iter().any(|s| s.lit.is_some())));
    f.run(0.1);
    assert!(f.m.foes.values().any(|s| s.snap.lit), "and one sees it");
    let gone = |f: &Field| ids.iter().all(|i| f.foe(*i).is_none());
    assert!(f.until(15.0, gone), "they burn down");
}

#[test]
fn the_wind_pushes_whoever_is_not_behind_something() {
    let c = Content::game().unwrap();
    let area = c.area(AREA).unwrap();
    let g = &area.ground;
    // Behind the haycock at (83, -27.5) when it blows along +x, and beside it.
    assert!(sheltered(g, v2(84.8, -27.5), v2(1.0, 0.0), 0));
    assert!(!sheltered(g, v2(84.8, -27.5), v2(0.0, 1.0), 0));
    let mut t = Table::new(3);
    t.join("Ada");
    t.world.open_ways(&[(AREA, 7)]);
    t.world
        .handle(PlayerId(0), ClientMsg::Travel { area: AREA, way: 1 });
    t.players[0].passive = true;
    t.frame();
    t.players[0].hero.pos = v2(75.0, 7.0);
    let blew = (0..60 * 25).any(|_| {
        t.players[0].hero.hp = 9999.0;
        t.frame();
        let p = &t.players[0];
        p.mirror.wind(&t.content, p.hero.pos) != V2::ZERO
    });
    let p = &t.players[0];
    assert!(
        blew,
        "{:?} {:?} {} {}",
        p.mirror.gust, p.hero.pos, p.downs, p.mirror.now
    );
    let at = |t: &Table| t.players[0].hero.pos;
    let (before, dir) = (at(&t), t.players[0].mirror.gust.unwrap().dir);
    t.run(0.6, |_| false);
    let moved = at(&t) - before;
    assert!(moved.dot(dir) > 0.8, "{moved:?} {dir:?}");
    // It was announced long enough before.
    let gust = t.players[0].heard.iter().find_map(|m| match m {
        ServerMsg::Gust { at, .. } => Some(*at),
        _ => None,
    });
    assert!(gust.is_some());
}

#[test]
fn a_ram_breaks_open_on_a_wall() {
    // Between us and it nothing, behind us the cider press.
    let mut f = Field::new(v2(73.6, 25.0));
    let ram = f.w.put(AREA, "hurdle_ram", v2(83.0, 25.0)).unwrap();
    assert!(
        f.until(20.0, |f| f.foe(ram).unwrap().act == Act::Strike),
        "it charges"
    );
    f.stand(v2(76.0, 19.0));
    assert!(f.until(1.5, |f| f.foe(ram).unwrap().act == Act::Stagger));
    f.run(0.05);
    assert_eq!(f.foe(ram).unwrap().armour, 0.0);
    assert!(f.told(|m| matches!(m, ServerMsg::Cracked { enemy, .. } if *enemy == ram)) == 1);
    assert!(f.until(3.5, |f| f.foe(ram).unwrap().act != Act::Stagger));
}

#[test]
fn old_harrow_tears_the_ground_and_stumbles_over_it() {
    let mut f = Field::new(v2(76.5, -56.0));
    let harrow = f.w.put(AREA, "old_harrow", v2(76.5, -70.0)).unwrap();
    // We run in a circle, so that he crosses his own furrows sooner or later.
    let mut fell = false;
    for i in 0..1800 {
        let a = i as f32 * 0.021;
        f.stand(v2(76.5, -62.0) + V2::from_angle(a) * 10.0);
        f.run(0.03);
        let h = f.foe(harrow).unwrap();
        fell |= h.act == Act::Stagger;
        if fell && f.m.furrows.len() >= 2 {
            break;
        }
    }
    assert!(fell && f.m.furrows.len() >= 2 && f.m.furrows.len() <= 6);
    // One is slow in it, and gets there: it is no wall.
    let w = f.m.furrows[0];
    assert!(f.m.torn((w.from + w.to) * 0.5));
    // He is hurt more while he lies there, and burns in the end without harm.
    let hp = f.foe(harrow).unwrap().hp_max;
    for _ in 0..200 {
        f.hit(harrow, (hp / 40.0) as u16, 0);
        f.run(0.1);
        if f.foe(harrow).unwrap().phase == 2 {
            break;
        }
    }
    assert!(f.foe(harrow).unwrap().lit.is_some());
    let phases = f.told(|m| matches!(m, ServerMsg::Phase { .. }));
    assert_eq!(phases, 2);
}

#[test]
fn rooks_are_called_sent_home_and_fall_with_their_mistress() {
    let mut f = Field::new(v2(30.0, 8.0));
    let wife = f.w.put(AREA, "rookwife", v2(38.0, 1.0)).unwrap();
    let rooks = |f: &Field| {
        f.w.foes(AREA)
            .iter()
            .filter(|r| r.owner == Some(wife))
            .count()
    };
    assert!(f.until(20.0, |f| rooks(f) > 0), "she calls them");
    assert_eq!(rooks(&f), 4);
    let home = |m: &ServerMsg| {
        matches!(
            m,
            ServerMsg::Telegraph {
                kind: 15,
                attack: 1,
                ..
            }
        )
    };
    assert!(
        f.until(30.0, |f| f.told(home) >= 2),
        "they come when they are called"
    );
    assert!(rooks(&f) <= 6, "never more than that: {}", rooks(&f));
    // One can be struck down, and all end with her.
    let one =
        f.w.foes(AREA)
            .iter()
            .find(|r| r.owner == Some(wife))
            .unwrap()
            .id;
    f.hit(one, 200, 0);
    assert!(f.foe(one).is_none());
    f.hit(wife, 60_000, 0);
    assert!(f.foe(wife).is_none());
    assert_eq!(rooks(&f), 0);
}

#[test]
fn a_tatterjack_waits_among_the_scarecrows() {
    let mut f = Field::new(v2(24.0, -5.0));
    f.run(0.5);
    let posed = |f: &Field| -> Vec<EnemyId> {
        f.w.foes(AREA)
            .iter()
            .filter(|j| j.act == Act::Posed)
            .map(|j| j.id)
            .collect()
    };
    let all = posed(&f);
    assert_eq!(all.len(), 3);
    // The others of the group notice us; these don't.
    f.stand(v2(24.0, -12.0));
    f.run(1.5);
    assert_eq!(posed(&f), all);
    // Caught: it takes twice the damage, and is awake.
    let before = f.foe(all[0]).unwrap().hp;
    f.hit(all[0], 20, 0);
    let j = f.foe(all[0]).unwrap();
    assert!(j.hp == before - 40.0 && j.act != Act::Posed && j.awake);
    // Another one, by going near.
    let at = f.foe(all[1]).unwrap().pos;
    f.stand(at + v2(0.0, 2.5));
    f.run(0.1);
    assert!(f.foe(all[1]).unwrap().awake && !f.foe(all[2]).unwrap().awake);
    // The last one does not wait for ever when it is alone: the way on must not be shut.
    f.stand(v2(24.0, -5.0));
    let others = |f: &Field| -> Vec<EnemyId> {
        let mine =
            f.w.foes(AREA)
                .iter()
                .filter(|o| o.group == 1 && o.id != all[2]);
        mine.map(|o| o.id).collect()
    };
    let done = (0..60).any(|_| {
        for o in others(&f) {
            f.hit(o, 9999, 0);
        }
        f.run(1.0);
        f.foe(all[2]).is_none_or(|j| j.awake)
    });
    assert!(done);
}

#[test]
fn a_gleaner_draws_in_and_can_be_toppled() {
    let mut t = Table::new(4);
    t.join("Ada");
    t.world.open_ways(&[(AREA, 7)]);
    t.world
        .handle(PlayerId(0), ClientMsg::Travel { area: AREA, way: 0 });
    t.players[0].passive = true;
    t.frame();
    t.players[0].hero.pos = v2(-6.0, 0.0);
    let g = t.world.put(AREA, "gleaner", v2(-1.5, -3.0)).unwrap();
    let foe = |t: &Table| {
        t.world
            .foes(AREA)
            .iter()
            .find(|f| f.id == g)
            .cloned()
            .unwrap()
    };
    let mut drawn: f32 = 0.0;
    let mut before = t.players[0].hero.pos.dist(foe(&t).pos);
    t.run(20.0, |t| {
        let now = t.players[0].hero.pos.dist(foe(t).pos);
        drawn = drawn.max(before - now);
        before = now;
        drawn > 2.0
    });
    assert!(drawn > 2.0, "{drawn}");
    let hit = |damage| ClientMsg::Hit {
        enemy: g,
        source: 0,
        damage,
        stagger: 60,
        crit: false,
        dir: Angle(0),
        push: 0,
    };
    t.world.handle(PlayerId(0), hit(1));
    assert_eq!(foe(&t).act, Act::Stagger);
    t.run(2.5, |_| false);
    assert_eq!(foe(&t).act, Act::Stagger, "it lies there");
    let before = foe(&t).hp;
    t.world.handle(PlayerId(0), hit(20));
    assert_eq!(foe(&t).hp, before - 32.0);
}

#[test]
fn one_slides_on_must() {
    let c = Content::game().unwrap();
    let mut t = Table::new(4);
    t.join("Ada");
    t.world.open_ways(&[(AREA, 7)]);
    t.world
        .handle(PlayerId(0), ClientMsg::Travel { area: AREA, way: 0 });
    t.frame();
    let p = &mut t.players[0];
    let slide = |p: &mut One| {
        p.hero.pos = v2(-6.0, 2.0);
        let go = |x| Input {
            go: v2(x, 0.0),
            ..Default::default()
        };
        for _ in 0..20 {
            p.hero.step(FRAME, &go(1.0), &mut p.mirror);
        }
        let from = p.hero.pos.x;
        for _ in 0..15 {
            p.hero.step(FRAME, &go(0.0), &mut p.mirror);
        }
        p.hero.pos.x - from
    };
    assert!(slide(p) < 0.1);
    let must = Zone {
        at: 0,
        kind: ZoneKind::Attack {
            kind: 13,
            attack: 0,
        },
        pos: Pos::new(-4.0, 2.0),
        radius: 80,
        windup: 0,
        life: 60_000,
        damage: 0,
    };
    p.mirror.take(&c, &ServerMsg::Zone(must));
    let (hp, slid) = (p.hero.hp, slide(p));
    assert!(slid > 0.35, "{slid}");
    assert_eq!(p.hero.hp, hp, "it does not hurt");
}

/// Whatever an enemy does: whoever begins to react 0.3 s after it is announced can get away
/// unhurt, wherever they stand, in some direction, with a dodge at the latest.
#[test]
fn every_attack_can_be_escaped() {
    let c = Content::game().unwrap();
    let mut tried = 0;
    for foe in &c.foes {
        for (i, a) in foe.attacks.iter().enumerate() {
            if matches!(
                a.strike,
                Strike::Aura { .. } | Strike::Call { .. } | Strike::Order { .. }
            ) {
                continue;
            }
            let [near, far] = a.range;
            for d in [near.max(foe.radius + 0.4), (near + far) / 2.0, far] {
                tried += 1;
                let one = [Coming::new(foe, i, d)];
                let way = answers().find(|(go, at)| escapes(&c, &one, &[(0.3, *go, *at)]));
                assert!(way.is_some(), "{}/{} from {d} m", foe.key, a.key);
            }
        }
    }
    assert!(tried > 100);
}

/// Ways to answer: where to walk, and when to dodge. Those without a dodge come first.
fn answers() -> impl Iterator<Item = (V2, f32)> {
    let dodges = [
        99.0, 0.3, 0.45, 0.6, 0.75, 0.9, 1.05, 1.2, 1.4, 1.6, 1.8, 2.0, 2.2, 2.4,
    ];
    let way = |k| V2::from_angle(k as f32 * std::f32::consts::FRAC_PI_6);
    dodges
        .into_iter()
        .flat_map(move |at| (0..12).map(move |k| (way(k), at)))
}

/// An attack on its way.
#[derive(Clone, Copy)]
struct Coming<'a> {
    foe: &'a FoeDef,
    attack: usize,
    /// How far away the attacker is, and on which side of the player.
    dist: f32,
    side: f32,
    /// When it is announced.
    at: f32,
}

impl<'a> Coming<'a> {
    fn new(foe: &'a FoeDef, attack: usize, dist: f32) -> Self {
        Self {
            foe,
            attack,
            dist,
            side: 0.0,
            at: 0.0,
        }
    }

    fn lands(&self) -> f32 {
        self.at + self.foe.attack(self.attack).windup
    }
}

/// Whether somebody gets away unhurt who does this: from when on they walk where, and when they
/// dodge (each of these replaces the one before).
fn escapes(c: &std::sync::Arc<Content>, coming: &[Coming], plan: &[(f32, V2, f32)]) -> bool {
    // The middle of the threshing floor.
    escapes_at(c, (AREA, v2(76.5, -62.0), 1000), coming, plan)
}

fn escapes_at(
    c: &std::sync::Arc<Content>,
    (area, me, start): (u8, V2, u32),
    coming: &[Coming],
    plan: &[(f32, V2, f32)],
) -> bool {
    let mut h = Hero::new(c.clone(), Save::default(), 1);
    let mut m = Mirror::default();
    let area = AreaState {
        area,
        ..Default::default()
    };
    let hello = ServerMsg::Welcome {
        you: PlayerId(0),
        at: start,
        pos: me.into(),
        area,
        players: List::default(),
        zones: List::default(),
    };
    m.take(c, &hello);
    h.take(&m, &hello);
    m.step(c, 0.001);
    let ends = |x: &Coming| x.lands() + x.foe.attack(x.attack).active + 2.0;
    let end = coming.iter().map(ends).fold(0.0, f32::max);
    let mut from = vec![None; coming.len()];
    let mut shot = vec![false; coming.len()];
    let mut aim = vec![V2::ZERO; coming.len()];
    let mut time = 0.0;
    while time < end {
        for (k, x) in coming.iter().enumerate() {
            let a = x.foe.attack(x.attack);
            let enemy = EnemyId(1 + k as u16);
            let kind = x.foe.id;
            let attack = x.attack as u8;
            let toward = V2::from_angle(x.side);
            if from[k].is_none() && time >= x.at {
                let start = h.pos - toward * x.dist;
                from[k] = Some(start);
                // Aimed as they aim: ahead of somebody who runs.
                let goal = ahead_of(h.pos, h.vel, a.windup);
                let toward = (goal - start).unit();
                aim[k] = toward;
                let marks: Vec<V2> = match a.strike {
                    Strike::Blast {
                        at: Where::Ahead(d),
                        ..
                    } => vec![start + toward * d],
                    Strike::Blast { .. } => vec![goal],
                    _ => vec![],
                };
                m.take(
                    c,
                    &ServerMsg::Telegraph {
                        at: m.now as u32,
                        windup: (a.windup * 1000.0) as u16,
                        enemy,
                        kind,
                        attack,
                        from: start.into(),
                        dir: Angle::new(toward.angle()),
                        marks: marks.into_iter().map(Pos::from).collect(),
                    },
                );
            }
            if let (Some(start), false, true, Strike::Shots { count, degrees, .. }) =
                (from[k], shot[k], time >= x.lands(), &a.strike)
            {
                shot[k] = true;
                let n = f32::from(*count);
                let gap = if *degrees >= 360.0 {
                    degrees / n
                } else {
                    degrees / (n - 1.0).max(1.0)
                };
                let first = -(gap * (n - 1.0) / 2.0);
                let dir =
                    |i: u8| Angle::new(aim[k].angle() + (first + gap * f32::from(i)).to_radians());
                m.take(
                    c,
                    &ServerMsg::Shots {
                        at: m.now as u32,
                        enemy,
                        kind,
                        attack,
                        from: start.into(),
                        dirs: (0..*count).map(dir).collect(),
                    },
                );
            }
        }
        time += FRAME;
        m.step(c, FRAME);
        let now = plan.iter().rev().find(|p| time > p.0);
        let (_, go, dodge) = now.copied().unwrap_or((0.0, V2::ZERO, 99.0));
        let input = Input {
            go,
            dodge: time >= dodge && time < dodge + FRAME,
            ..Default::default()
        };
        let out = h.step(FRAME, &input, &mut m);
        if out.iter().any(|o| matches!(o, Out::Hurt { .. })) {
            return false;
        }
    }
    true
}

/// The same for two at a time: whatever two enemies of one area may do together (there are only so
/// many turns), whoever
/// answers the first one and sees the second 0.3 s after it is announced still gets away from both.
#[test]
fn every_two_attacks_can_be_escaped() {
    let c = Content::game().unwrap();
    let (mut tried, mut hit, mut stuck) = (0, 0, vec![]);
    for area in &c.areas {
        let groups = area.def.groups.iter().flat_map(|g| g.waves.iter());
        let mut foes: Vec<&FoeDef> = vec![];
        for s in groups.flatten() {
            foes.extend(c.foes.iter().filter(|f| f.key == s.foe));
        }
        // And whom those call.
        for f in foes.clone() {
            for a in &f.attacks {
                if let Strike::Call { foe, .. } = &a.strike {
                    foes.extend(c.foes.iter().filter(|f| f.id == foe.0));
                }
            }
        }
        foes.sort_by_key(|f| f.id);
        foes.dedup_by_key(|f| f.id);
        let all: Vec<(&FoeDef, usize)> = foes
            .iter()
            .flat_map(|f| (0..f.attacks.len()).map(move |i| (*f, i)))
            .filter(|(f, i)| f.attack(*i).damage > 0.0)
            .collect();
        for (n, (f, i)) in all.iter().enumerate() {
            for (g, k) in &all[n..] {
                let (a, b) = (f.attack(*i), g.attack(*k));
                let boss = f.id == g.id && f.is_boss();
                if boss || i32::from(a.near + b.near) > NEAR || i32::from(a.far + b.far) > FAR {
                    continue;
                }
                for apart in [0.0, 0.25, 0.5] {
                    for side in [0.5, 1.57, 3.1] {
                        let at = |f: &FoeDef, a: &AttackDef| {
                            (a.range[0].max(f.radius + 0.4) + a.range[1].min(9.0)) / 2.0
                        };
                        let mut x = Coming::new(f, *i, at(f, a));
                        let mut y = Coming::new(g, *k, at(g, b));
                        y.side = side;
                        y.at = a.windup + apart - b.windup;
                        if y.at < 0.0 {
                            (x.at, y.at) = (-y.at, 0.0);
                        }
                        // (Two never begin at once.)
                        if (x.at - y.at).abs() < 0.25 {
                            continue;
                        }
                        tried += 1;
                        let both = [x, y];
                        // (Or this test says nothing.)
                        hit += u32::from(!escapes(&c, &both, &[]));
                        // What they do about the first one, not knowing of the second.
                        let first = if x.at < y.at { x } else { y };
                        let known = first.at.max(x.at.max(y.at)) + 0.3;
                        let alone = Coming { at: 0.0, ..first };
                        let (go, dodge) = answers()
                            .find(|a| escapes(&c, &[alone], &[(0.3, a.0, a.1)]))
                            .expect("one alone can be escaped");
                        let way = answers().any(|(then, at)| {
                            let plan = [(0.3, go, dodge), (known, then, at)];
                            escapes(&c, &both, &plan)
                        });
                        if !way {
                            stuck.push(format!(
                                "{}/{} and {}/{} {apart} s later from {side}",
                                f.key, a.key, g.key, b.key
                            ));
                        }
                    }
                }
            }
        }
    }
    println!("{tried} pairs, {hit} of them hurt those who stand still");
    assert!(tried > 1000 && hit > tried * 9 / 10);
    assert!(stuck.is_empty(), "{} of {tried}: {stuck:#?}", stuck.len());
}
