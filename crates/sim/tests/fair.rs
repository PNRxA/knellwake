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
    all
}

/// How often somebody was hurt in so many seconds, and how many blows were announced.
fn dance(foes: &str, players: usize, seed: u64, secs: f32) -> (u32, usize) {
    let text = format!(
        r#"{{ "id": 99, "key": "trial", "name": "Trial", "level": 1, "start": [2, 0],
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
    let mut all: Vec<Dodger> = (0..players).map(|_| Dodger::default()).collect();
    let (mut hurt, mut blows) = (0, 0);
    let ground = &c.areas[0].ground;
    let yard = Yard {
        hero: &c.hero,
        ground,
        open: 0,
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
                (d.seen, blows) = (n, blows + n - d.seen);
                d.due.push(now + f64::from(REACT) * 1000.0);
            }
            if d.due.first().is_some_and(|t| now >= *t) {
                d.due.remove(0);
                let me = Runner {
                    pos: p.hero.pos,
                    vel: V2::ZERO,
                    dodge_in: p.hero.dodge_in.max(0.0),
                    rolls: None,
                    slow: 1.0,
                };
                if let Some((go, dodge)) = yard.answer(&me, &coming(&c, &p.mirror)) {
                    d.go = go;
                    d.dodge = dodge.map(|s| now + f64::from(s) * 1000.0);
                }
            }
            p.input = Some(Input {
                go: d.go,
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
            hurt += u32::from(p.hurt > b);
            p.hero.hp = p.hero.stats.hp;
        }
    }
    (hurt, blows)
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
    let mut sum = (0, 0);
    for players in [1, 4] {
        for foes in all {
            let (mut hurt, mut blows) = (0, 0);
            for seed in 1..=3 {
                let (h, b) = dance(foes, players, seed, 60.0);
                (hurt, blows) = (hurt + h, blows + b);
            }
            println!("{players}: {hurt} of {blows} blows: {}", &foes[..60]);
            sum = (sum.0 + hurt, sum.1 + blows);
        }
    }
    println!("{sum:?}");
    // (Not none at all: somebody may turn round in the moment in which it is announced.)
    assert!(sum.0 as usize * 500 < sum.1, "{sum:?}");
}
