//! Nobody appears out of nothing in view: whoever comes later comes out of the ground, and is no danger until then.

use std::collections::{BTreeMap, BTreeSet};

use knell_protocol::{
    Act, Angle, AreaState, ClientMsg, EnemyId, EnemySnap, List, PlayerId, ServerMsg, Snapshot,
};
use knell_sim::{Branch, Content, Mirror, UNSEEN, V2, v2};

mod common;
use common::Table;

/// Every map of act 1, by bots, one alone and three: each enemy that is new.
#[test]
fn whoever_comes_later_comes_visibly() {
    let c = Content::game().unwrap();
    let areas: Vec<u8> = c
        .areas
        .iter()
        .filter(|a| a.def.act == 1 && !a.def.groups.is_empty())
        .map(|a| a.def.id)
        .collect();
    let runs = areas.iter().flat_map(|a| [1, 3].map(|n| (*a, n)));
    let all: Vec<_> = runs
        .map(|(area, n)| std::thread::spawn(move || watch(area, n)))
        .collect();
    let came: usize = all.into_iter().map(|t| t.join().unwrap()).sum();
    assert!(came > 60, "only {came} came at all");
}

fn watch(area: u8, players: usize) -> usize {
    let mut t = Table::new(u64::from(area) + 40);
    for i in 0..players {
        let id = t.join(["Anna", "Bert", "Cora"][i]);
        let p = t.players.last_mut().unwrap();
        // (Strong enough to see much of the map.)
        p.hero.save.sheet.level = 14;
        p.hero.dress();
        p.hero.hp = p.hero.stats.hp;
        (p.bot.explore, p.bot.branch) = (true, Some(Branch::Blade));
        t.world.open_ways(&[(area, 1)]);
        t.world.handle(id, ClientMsg::Travel { area, way: 0 });
    }
    t.run(0.3, |_| false);
    let c = t.content.clone();
    let mut known: BTreeSet<EnemyId> = BTreeSet::new();
    let mut coming: BTreeMap<EnemyId, (f32, V2)> = BTreeMap::new();
    let mut came = 0;
    let end = 150.0;
    while t.time < end {
        t.frame();
        let me = &t.players[0];
        if me.mirror.area.area != area {
            // (On the way out.)
            break;
        }
        for (id, f) in &me.mirror.foes {
            // (Of those far beyond the picture one hears only now and then.)
            if me.hero.pos.dist(f.pos) > 28.0 {
                coming.remove(id);
                continue;
            }
            let d = c.foe(f.snap.kind).unwrap();
            let act = f.snap.act;
            if known.insert(*id) && t.time > 0.6 {
                let near = me.hero.pos.dist(f.pos);
                let known_way =
                    matches!(act, Act::Rise | Act::Hidden | Act::Posed) || d.thing || d.friend;
                // (What is left of somebody lies where they fell.)
                let left = d.speed == 0.0;
                let seen = near < UNSEEN - 6.0;
                assert!(
                    !seen || known_way || left,
                    "{} ({act:?}) appears {near} m away in {area}",
                    d.key
                );
                if act == Act::Rise {
                    // (Things that grow there can be struck at once.)
                    assert_eq!(f.can_be_hit(), d.thing, "{}", d.key);
                    // (Not those who had begun before one came near.)
                    if f.snap.since < 8 {
                        coming.insert(*id, (t.time, f.pos));
                        came += 1;
                    }
                }
            }
            if act != Act::Rise
                && let Some((since, at)) = coming.remove(id)
            {
                let took = t.time - since;
                assert!(
                    (0.55..1.3).contains(&took),
                    "{} took {took} s, then {act:?}",
                    d.key
                );
                assert!(f.pos.dist(at) < 1.0, "{} slid", d.key);
                assert!(!matches!(act, Act::Strike), "{} strikes at once", d.key);
            }
        }
    }
    came
}

/// A blow and a Pouring while somebody is still coming out do nothing to them.
#[test]
fn nobody_is_struck_before_they_are_there() {
    let c = Content::game().unwrap();
    let d = c.foes.iter().position(|f| f.key == "gaunt").unwrap();
    let mut rng = knell_sim::geom::Rng::new(1);
    let mut f = knell_sim::Foe::new(
        EnemyId(1),
        d,
        &c.foes[d],
        0,
        v2(0.0, 0.0),
        (1.0, false),
        &mut rng,
    );
    f.come();
    assert!(f.untouchable());
    f.begin(Act::Move, 0.0);
    assert!(!f.untouchable());
}

/// What grows there, a root or a heart, can be cut while it still rises: for whoever strikes, too, and not only in the world.
#[test]
fn what_rises_is_struck_only_if_it_is_a_thing() {
    let c = Content::game().unwrap();
    let mut m = Mirror::default();
    let area = AreaState {
        area: 1,
        cleared: 0,
        open: 0,
        ways: 0,
        boss: None,
    };
    let hello = ServerMsg::Welcome {
        you: PlayerId(0),
        at: 1000,
        pos: v2(0.0, 0.0).into(),
        area,
        players: List::default(),
        zones: List::default(),
    };
    m.take(&c, &hello);
    let kinds = ["nest_root", "heartroot", "gaunt"];
    let e = |(i, key): (usize, &&str)| EnemySnap {
        id: EnemyId(i as u16),
        kind: c.foes.iter().find(|d| d.key == **key).unwrap().id,
        burden: 0,
        pos: v2(i as f32, 0.0).into(),
        face: Angle(0),
        hp: 255,
        act: Act::Rise,
        attack: 0,
        since: 0,
        armour: 0,
        lit: false,
        elite: false,
    };
    let snap = Snapshot {
        at: 1100,
        area: 1,
        enemies: kinds.iter().enumerate().map(e).collect(),
        ..Default::default()
    };
    m.take(&c, &ServerMsg::Snapshot(snap));
    let hit: Vec<bool> = m.foes.values().map(|f| f.can_be_hit()).collect();
    assert_eq!(hit, [true, true, false]);
}
