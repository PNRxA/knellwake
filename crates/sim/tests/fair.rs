//! Nobody is hit who sees everything and gets out of the way: also with several enemies, bosses
//! with their helpers, and four players, each of them a target.

mod common;

use common::*;
use knell_protocol::*;
use knell_sim::fair::{Coming, REACT, Runner, Yard};
use knell_sim::*;

/// Somebody who does nothing but get out of the way, as well as it can be done: [`REACT`] seconds
/// after each blow that is announced they choose anew.
#[derive(Default)]
struct Dodger {
    seen: usize,
    /// When to choose anew.
    due: Vec<f64>,
    go: V2,
    dodge: Option<f64>,
    /// Until then they strike at nobody.
    away: f64,
}

fn coming<'a>(c: &'a Content, m: &Mirror) -> Vec<Coming<'a>> {
    let secs = |t: u32| ((f64::from(t) - m.now) / 1000.0) as f32;
    let mut all = vec![];
    for t in m.threats.iter().filter(|t| t.until.is_none()) {
        if let Some(def) = attack_def(c, t.kind, t.attack) {
            all.extend(Coming::of(def, t.from, t.dir, &t.marks, secs(t.lands)));
        }
    }
    // (Those that fly are no threats any more.)
    for s in &m.shots {
        all.push(Coming::Shot {
            from: s.from,
            dir: s.dir,
            speed: s.speed,
            size: s.size,
            reach: s.reach,
            leaves: secs(s.at),
        });
    }
    for d in m.dangers.iter().filter(|d| d.zone.damage > 0) {
        let z = &d.zone;
        let from = secs(z.at + u32::from(z.windup));
        all.push(Coming::Spot {
            pos: z.pos.into(),
            radius: f32::from(z.radius) / 16.0,
            from,
            to: from + 0.1 + f32::from(z.life) / 1000.0,
        });
    }
    for f in m.foes.values() {
        let Some((at, o)) = m.orbit(c, f) else {
            continue;
        };
        all.push(Coming::Orbit {
            middle: f.pos,
            def: o,
            angle: (at - f.pos).angle(),
        });
    }
    all
}

#[derive(Debug, Default)]
struct Sum {
    hurt: usize,
    /// Blows that were announced.
    blows: usize,
    /// So many of them found somebody in the middle of a blow of their own, and for so many of
    /// these there was no way out.
    busy: usize,
    held: usize,
}

/// So many seconds of getting out of the way, and if somebody `fights`, of striking in between.
fn dance(
    foes: &str,
    players: usize,
    seed: u64,
    secs: f32,
    (fights, react): (bool, f32),
    sum: &mut Sum,
) {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "line": "-", "level": 1, "start": [2, 0],
        "walk": [ {{ "poly": [[0,-20],[60,-20],[60,20],[0,20]] }} ],
        "waypoints": [ {{ "key": "in", "at": [22, 0] }} ],
        "groups": [ {{ "key": "all", "zone": [34, 0, 12], "rest": [2, 0], "waves": [[ {foes} ]] }} ] }}"#
    );
    let c = Content::alone(&text).unwrap();
    let mut t = Table::with(c.clone(), seed);
    t.world.open_ways(&[(99, 1)]);
    for n in &["Ada", "Bryn", "Cass", "Dorn"][..players] {
        let id = t.join(n);
        t.world.handle(id, ClientMsg::Travel { area: 99, way: 0 });
    }
    // (Friends do not stand in one another: each blow would count four times.)
    for (i, p) in t.players.iter_mut().enumerate() {
        p.hero.pos += v2((i % 2) as f32 * 3.0, (i / 2) as f32 * 3.0);
    }
    let mut all: Vec<Dodger> = (0..players).map(|_| Dodger::default()).collect();
    let ground = &c.areas[0].ground;
    let yard = Yard {
        hero: &c.hero,
        ground,
        open: 0.into(),
        react: 0.0,
    };
    let end = t.time + secs;
    while t.time < end {
        for (p, d) in t.players.iter_mut().zip(&mut all) {
            p.passive = true;
            let said = p
                .heard
                .iter()
                .filter(|m| matches!(m, ServerMsg::Telegraph { .. }));
            let n = said.count();
            let now = p.mirror.now;
            if n > d.seen {
                sum.blows += n - d.seen;
                d.seen = n;
                d.due.push(now + f64::from(react) * 1000.0);
            }
            if d.due.first().is_some_and(|t| now >= *t) {
                d.due.remove(0);
                let me = Runner {
                    pos: p.hero.pos,
                    vel: V2::ZERO,
                    dodge_in: p.hero.dodge_in.max(0.0),
                    rolls: None,
                    slow: 1.0,
                    busy: p.hero.busy(),
                    about: V2::ZERO,
                };
                let all = coming(&c, &p.mirror);
                let answer = yard.answer(&me, &all);
                if me.busy > 0.0 {
                    sum.busy += 1;
                    sum.held += usize::from(answer.is_none());
                }
                if answer.is_some_and(|(go, dodge)| go != V2::ZERO || dodge.is_some()) {
                    let ends = all.iter().map(Coming::ends).fold(0.0, f32::max);
                    d.away = now + f64::from(ends.min(2.0)) * 1000.0;
                }
                if let Some((go, dodge)) = answer {
                    d.go = go;
                    d.dodge = dodge.map(|s| now + f64::from(s) * 1000.0);
                }
            }
            let near = p.mirror.foes.values().map(|f| f.pos);
            let near = near.min_by(|a, b| a.dist(p.hero.pos).total_cmp(&b.dist(p.hero.pos)));
            let strikes = near.filter(|_| fights && now >= d.away);
            let mut hits = false;
            if let Some(f) = strikes {
                let near = f.dist(p.hero.pos) < 2.2;
                d.go = if near {
                    V2::ZERO
                } else {
                    (f - p.hero.pos).unit()
                };
                // (Nobody goes on, or stays, where they see that it will hurt.)
                let me = Runner {
                    pos: p.hero.pos,
                    vel: d.go * c.hero.speed,
                    dodge_in: p.hero.dodge_in.max(0.0),
                    rolls: None,
                    slow: 1.0,
                    busy: 0.0,
                    about: V2::ZERO,
                };
                let ahead = Yard {
                    react: 0.35,
                    ..yard
                };
                let all = coming(&c, &p.mirror);
                hits = near;
                if !matches!(ahead.answer(&me, &all), Some((V2::ZERO, None))) {
                    hits = false;
                    let still = Runner {
                        vel: V2::ZERO,
                        busy: p.hero.busy(),
                        ..me
                    };
                    if let Some((go, dodge)) = yard.answer(&still, &all) {
                        d.go = go;
                        d.dodge = dodge.map(|s| now + f64::from(s) * 1000.0);
                        let ends = all.iter().map(Coming::ends).fold(0.0, f32::max);
                        d.away = now + f64::from(ends.clamp(0.1, 2.0)) * 1000.0;
                    }
                }
            }
            p.input = Some(Input {
                go: d.go,
                aim: near.unwrap_or_default(),
                attack: hits,
                dodge: d.dodge.is_some_and(|t| now >= t),
                ..Default::default()
            });
            if d.dodge.is_some_and(|t| now >= t) {
                d.dodge = None;
            }
        }
        let before: Vec<f32> = t.players.iter().map(|p| p.hurt).collect();
        t.frame();
        for (p, b) in t.players.iter_mut().zip(before) {
            sum.hurt += usize::from(p.hurt > b);
            p.hero.hp = p.hero.stats.hp;
        }
    }
}

#[test]
fn whoever_sees_everything_is_hardly_ever_hit() {
    let all = [
        r#"{ "foe": "gaunt", "n": 8, "at": [34, 0], "within": 4 }, { "foe": "mourner", "n": 3, "at": [38, 0], "within": 3 }"#,
        r#"{ "foe": "scrivener", "n": 3, "at": [38, 0], "within": 3 }, { "foe": "mourner", "n": 4, "at": [34, 0], "within": 3 }, { "foe": "candler", "n": 2, "at": [38, 4] }"#,
        r#"{ "foe": "pallbearer", "n": 3, "at": [34, 0], "within": 3 }, { "foe": "penitent", "n": 2, "at": [36, 3] }, { "foe": "scrivener", "n": 2, "at": [38, -3] }"#,
        r#"{ "foe": "choirmaster", "at": [38, 0] }, { "foe": "gaunt", "n": 7, "at": [34, 0], "within": 4 }, { "foe": "mourner", "n": 2, "at": [36, 4] }, { "foe": "penitent", "at": [34, -4] }"#,
        r#"{ "foe": "the_heap", "at": [38, 0] }, { "foe": "gaunt", "n": 6, "at": [34, 0], "within": 4 }, { "foe": "candler", "at": [40, 4] }"#,
        r#"{ "foe": "wheelbearer", "at": [38, 0] }, { "foe": "gaunt", "n": 4, "at": [34, 0], "within": 4 }"#,
    ];
    let all_of = |fights: bool, react: f32| {
        let mut sum = Sum::default();
        for (players, foes) in [1, 4].iter().flat_map(|n| all.map(|f| (*n, f))) {
            for seed in 1..=8 {
                dance(foes, players, seed, 60.0, (fights, react), &mut sum);
            }
        }
        println!("fights: {fights}, after {react} s: {sum:?}");
        sum
    };
    if std::env::var("SLOW").is_ok() {
        for react in [0.3, 0.45, 0.6, 0.75] {
            all_of(true, react);
        }
    }
    // (Not none at all: somebody may turn round in the moment in which it is announced.)
    // Over 24 fights of each kind it is 1 blow in 475, also before enemies struck more often; so few
    // as here are still much like dice.
    let sum = all_of(false, REACT);
    assert!(sum.hurt * 300 < sum.blows, "{sum:?}");
    // Nor does a blow of one's own hold anybody fast: a dodge breaks it off at any moment.
    let sum = all_of(true, REACT);
    assert!(sum.busy > 300 && sum.held * 100 < sum.busy, "{sum:?}");
    assert!(sum.hurt * 100 < sum.blows, "{sum:?}");
}
