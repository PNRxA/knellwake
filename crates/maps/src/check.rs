//! What makes a map fair, and bots that try it.

use std::sync::Arc;

use knell_protocol::{ClientMsg, EventState, Sheet, Text};
use knell_sim::geom::Rng;
use knell_sim::trial::Table;
use knell_sim::{Area, Branch, CURRENT, Content, Depth, Save, V2, loot, v2};

use crate::Fault;
use crate::recipe::Recipe;

/// No ground further than this from anything that happens.
const DEAD: f32 = 25.0;
/// Ways between two fights, in metres from the edge of one to the edge of the next.
const WALK: [f32; 2] = [4.0, 60.0];
const TIGHT: f32 = 0.45;

fn at(z: [f32; 3]) -> V2 {
    v2(z[0], z[1])
}

fn cells(a: &Area) -> impl Iterator<Item = V2> {
    let all: Vec<(V2, V2)> = a.def.walk.iter().map(|s| s.bounds()).collect();
    let lo = all.iter().fold(v2(f32::MAX, f32::MAX), |m, b| {
        v2(m.x.min(b.0.x), m.z.min(b.0.z))
    });
    let hi = all.iter().fold(v2(f32::MIN, f32::MIN), |m, b| {
        v2(m.x.max(b.1.x), m.z.max(b.1.z))
    });
    let (w, h) = ((hi.x - lo.x) as i32 + 1, (hi.z - lo.z) as i32 + 1);
    (0..h).flat_map(move |z| (0..w).map(move |x| lo + v2(x as f32 + 0.5, z as f32 + 0.5)))
}

/// Everything about the ground.
pub fn ground(a: &Area) -> Vec<Fault> {
    let mut faults = vec![];
    let (g, d) = (&a.ground, &a.def);
    let all = |open: u32| g.flow(d.start, open, 3000.0);
    let whole = all(u32::MAX);

    // As one who plays it goes: what can be reached, then the gates that opens.
    let (mut open, mut cleared) = (0u32, vec![false; d.groups.len()]);
    loop {
        let flow = all(open);
        let mut more = false;
        for (i, gr) in d.groups.iter().enumerate() {
            if !cleared[i] && flow.next(at(gr.zone)).is_some() {
                (cleared[i], more) = (true, true);
            }
        }
        for (i, gate) in d.gates.iter().enumerate() {
            let done = |k: &String| {
                let n = d.groups.iter().position(|g| g.key == *k);
                // (An event is done where all of its places can be got to.)
                let event = d.event(k).map(|e| &d.events[e]);
                let there = |p: &V2| flow.next(g.free(*p, 0.5, open)).is_some();
                n.is_some_and(|n| cleared[n]) || event.is_some_and(|e| e.points.iter().all(there))
            };
            if open >> i & 1 == 0 && gate.after.iter().all(done) {
                (open, more) = (open | 1 << i, true);
            }
        }
        if !more {
            break;
        }
    }
    for (gr, done) in d.groups.iter().zip(&cleared) {
        if !done {
            faults.push(format!("{}: nobody ever gets there", gr.key));
        }
    }
    // A gate that one can go round is none. (But for sluices, which only hold back water.)
    let gates = d.gates.iter().enumerate();
    for (i, gate) in gates.filter(|(_, g)| g.pool.is_none()) {
        let shut = all(!(1 << i));
        let behind = cells(a).any(|p| {
            g.clearance(p, u32::MAX) > TIGHT
                && whole.distance(p).is_some()
                && shut.next(p).is_none()
        });
        if !behind {
            faults.push(format!("{}: one can go round it", gate.key));
        }
    }
    // Ground where nothing happens, or that cannot be reached.
    let mut places: Vec<(V2, f32)> = d.groups.iter().map(|g| (at(g.zone), 0.0)).collect();
    places.extend(
        d.events
            .iter()
            .flat_map(|e| e.points.iter().map(|p| (*p, e.radius))),
    );
    places.extend(d.finds.iter().map(|f| (f.at, 0.0)));
    places.extend(d.waypoints.iter().map(|w| (w.at, 0.0)));
    let (mut dead, mut lost) = (vec![], vec![]);
    for p in cells(a).filter(|p| g.clearance(*p, u32::MAX) > TIGHT) {
        if whole.next(p).is_none() && p.dist(d.start) > 1.0 {
            lost.push(p);
        } else if places.iter().all(|(q, r)| q.dist(p) > DEAD + r) {
            dead.push(p);
        }
    }
    if lost.len() > 3 {
        faults.push(format!(
            "{} m2 cannot be reached, as at {:?}",
            lost.len(),
            lost[0]
        ));
    }
    // (A hundredth of it: a corner may be only a corner.)
    let all = cells(a)
        .filter(|p| g.clearance(*p, u32::MAX) > TIGHT)
        .count();
    if dead.len() > 12.max(all / 200) {
        faults.push(format!(
            "nothing happens on {} m2, as at {:?}",
            dead.len(),
            dead[0]
        ));
    }
    // How far it is from one fight to the next.
    let main: Vec<_> = d.groups.iter().filter(|g| !g.side).collect();
    // (In a landscape packs are where there is room.)
    let open = main.iter().any(|g| g.ground == "open");
    for two in main.windows(2).filter(|_| !open) {
        let flow = g.flow(at(two[0].zone), u32::MAX, 3000.0);
        let Some(way) = flow.distance(g.free(at(two[1].zone), 0.6, u32::MAX)) else {
            continue;
        };
        let way = way - two[0].zone[2] - two[1].zone[2];
        if !(WALK[0]..WALK[1]).contains(&way) {
            faults.push(format!("{} to {}: {way:.0} m", two[0].key, two[1].key));
        }
    }
    faults.extend(water(a));
    faults
}

/// The tide leaves everybody a way out, and every fight can be got to at some water.
fn water(a: &Area) -> Vec<Fault> {
    let (g, d, w) = (&a.ground, &a.def, &a.waters);
    if !w.has_tide() {
        return vec![];
    }
    let mut faults = vec![];
    let levels = [0.0, 0.5, 1.0];
    for level in levels {
        for from in cells(a).filter(|p| g.clearance(*p, u32::MAX) > TIGHT) {
            let mut p = from;
            let mut secs = 0.0;
            while w.depth(p, level) == Depth::Deep && secs < 12.0 {
                p = g.slide(p, w.shore(p) * (CURRENT * 0.05), 0.38, u32::MAX);
                secs += 0.05;
            }
            if secs >= 12.0 {
                faults.push(format!(
                    "the water does not let go at {from:?}, level {level}: it holds at {p:?}"
                ));
                break;
            }
        }
    }
    for gr in &d.groups {
        let some = levels.iter().any(|l| {
            let dry = |p| w.depth(p, *l) < Depth::Deep;
            g.flow_where(d.start, u32::MAX, 3000.0, dry)
                .next(at(gr.zone))
                .is_some()
        });
        if !some {
            faults.push(format!("{}: only by swimming", gr.key));
        }
    }
    faults
}

/// Not more than three fights before there is a place to breathe.
pub fn rests(r: &Recipe) -> Vec<Fault> {
    let mut fights = 0;
    let mut faults = vec![];
    for c in r.courts.iter().filter(|c| c.from.is_none()) {
        if c.group.is_none() || c.fire {
            fights = 0;
        }
        fights += u32::from(c.group.is_some());
        if fights == 4 {
            faults.push(format!("{}: the fourth fight without a rest", c.key));
        }
    }
    faults
}

/// Who tries a map.
#[derive(Debug, Clone, Copy)]
pub struct Party {
    pub players: usize,
    /// They also go to every pack off the way.
    pub thorough: bool,
    /// Their level, compared with that of the map.
    pub above: i8,
}

#[derive(Debug, Clone, Default)]
pub struct Tried {
    /// Which group was cleared when, in seconds.
    pub cleared: Vec<(usize, f32)>,
    pub secs: f32,
    pub downs: u32,
    /// Part of their health that each lost, over all.
    pub lost: f32,
    /// The same for each group, until it was cleared.
    pub each: Vec<(usize, f32)>,
    pub done: bool,
    /// Their level in the end.
    pub level: u8,
    pub found: usize,
    /// Most enemies awake around one player at once.
    pub crowd: usize,
}

/// Bots play the map, and look at what they see on their way.
pub fn bots(c: &Arc<Content>, area: u8, party: Party, seed: u64, most: f32) -> Tried {
    let mut t = Table::with(c.clone(), seed);
    let mut rng = Rng::new(seed);
    let Party {
        players,
        thorough,
        above,
    } = party;
    let level = c.area(area).map_or(1, |a| a.def.level);
    let level = level.saturating_add_signed(above).max(1);
    for i in 0..players {
        let id = t.join(["Ada", "Bryn", "Cass", "Dorn"][i % 4]);
        let p = &mut t.players[i];
        p.hero.save = Save {
            sheet: Sheet {
                name: Text::new("Bot"),
                level,
                ..Default::default()
            },
            ..Default::default()
        };
        p.hero.dress();
        p.hero.hp = p.hero.stats.hp;
        p.bot.explore = true;
        p.bot.thorough = thorough;
        p.bot.lapse = 0.25;
        p.bot.branch = Some([Branch::Blade, Branch::Bell, Branch::Rose][(i + seed as usize) % 3]);
        // What one has found by then.
        let n = if level == 1 {
            0
        } else {
            (2 * u32::from(level) + 1).min(14)
        };
        p.bag = (0..n)
            .filter_map(|_| loot::roll(&c.loot, level, (0, 1.0), &mut rng))
            .collect();
        t.world.open_ways(&[(area, 1)]);
        t.world.handle(id, ClientMsg::Travel { area, way: 0 });
    }
    t.run(0.5, |_| false);
    let groups = || c.area(area).into_iter().flat_map(|a| a.def.groups.iter());
    let all = groups().count();
    let main = groups().enumerate().filter(|(_, g)| !g.side || thorough);
    let main = main.fold(0u32, |b, (i, _)| b | 1 << i);
    let from = t.time;
    let mut tried = Tried::default();
    let hurt = |t: &Table| {
        let lost = |p: &knell_sim::trial::One| p.hurt / p.hero.stats.hp;
        t.players.iter().map(lost).sum::<f32>() / players.max(1) as f32
    };
    let mut before = 0.0;
    while t.time - from < most && !tried.done {
        t.frame();
        let now = t.players[0].mirror.area.cleared;
        for i in 0..all {
            if now >> i & 1 == 1 && !tried.cleared.iter().any(|c| c.0 == i) {
                tried.cleared.push((i, t.time - from));
                tried.each.push((i, hurt(&t) - before));
                before = hurt(&t);
            }
        }
        // (And the story of this place.)
        let story = c.area(area).into_iter().flat_map(|a| a.def.events.iter());
        let told = story
            .enumerate()
            .filter(|(_, e)| e.story && (!e.side || thorough));
        let told = told.into_iter().all(|(i, _)| {
            let e = t.players[0].mirror.events.get(i);
            e.is_some_and(|e| e.0 == EventState::Done)
        });
        tried.done = now & main == main && told;
    }
    tried.secs = t.time - from;
    tried.level = t.players[0].hero.save.sheet.level;
    tried.downs = t.players.iter().map(|p| p.downs).sum();
    tried.found = t.players[0].mirror.found.len();
    tried.crowd = t.players.iter().map(|p| p.crowd).max().unwrap_or(0);
    tried.lost = hurt(&t);
    if !tried.done {
        let p = &t.players[0];
        let foes = p
            .mirror
            .foes
            .values()
            .filter(|f| f.pos.dist(p.hero.pos) < 24.0);
        let foes: Vec<_> = foes.map(|f| (f.snap.kind, f.snap.act, f.pos)).collect();
        let left: Vec<_> = groups()
            .enumerate()
            .filter(|(i, g)| p.mirror.area.cleared >> i & 1 == 0 && (!g.side || thorough))
            .map(|(i, g)| {
                let foes = t.world.foes(area).iter().filter(|f| f.group == i);
                let foes: Vec<_> = foes
                    .map(|f| (c.foes[f.def].key.as_str(), f.act, f.pos, f.awake))
                    .collect();
                (g.key.as_str(), v2(g.zone[0], g.zone[1]), foes)
            })
            .collect();
        eprintln!(
            "a bot stands at {:?} (going {:?}, down: {}), near it {foes:?}; left: {left:?}; events {:?}",
            p.hero.pos, p.hero.vel, p.hero.downed, p.mirror.events
        );
        let led = t.world.foes(area).iter().filter(|f| f.friend_of_players());
        eprintln!(
            "  {:?}, {:?}",
            p.mirror.errands,
            led.map(|f| (f.pos, f.act)).collect::<Vec<_>>()
        );
    }
    tried
}
