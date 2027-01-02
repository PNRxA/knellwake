//! One area while somebody is in it: its enemies, groups, gates and dangers.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use knell_protocol::{
    Act, AreaState, BossInfo, EnemyId, EventState, HitKind, ServerMsg, Zone, ZoneKind,
};

use crate::breaks::Open;
use crate::content::{Area, Burden, Content, Mind, Spawn, StartleDef, Strike};
use crate::errand::EVENT;
use crate::errand::Going;
use crate::fair::{Coming, REACT, Runner, Yard};
use crate::fire::Fires;
use crate::foe::{Around, Deed, Foe, Mate, Prey, RISE, Turns};
use crate::geom::{Rng, V2, v2};
use crate::ground::Flow;
use crate::place::{Drift, NOBODY};
use crate::tide::Depth;

/// Groups appear so far outside of their zone.
const APPEAR: f32 = 15.0;
/// And before anybody is so near to one of their places, whoever sees how far: out of sight even in the corners of the far view
/// (10.5 m to each side; 10.7 m up and, with a head's height, 10.4 m down; the camera runs up to 2.6 m ahead), and a way to walk until one is told.
pub const UNSEEN: f32 = 20.0;
/// Nobody nearer than this for so many seconds: the group gives up and is as before.
const LOST: (f32, f32) = (34.0, 8.0);
/// Most enemies on their feet at once.
const CROWD: usize = 60;
/// How often ways are looked for again.
const FLOW_SECS: f32 = 0.25;
/// Enemies follow over ways of this length.
const FLOW_REACH: f32 = 80.0;

/// A blow with so much weight is a good one.
const GOOD: f32 = 12.0;
/// Those who sit look for a post within this distance.
const SITS: f32 = 16.0;
/// Fire costs enemies this part of their health every half second (bosses nothing).
const FIRE: f32 = 0.055;
/// The second blow of one that is `Echoing` comes so many ms after the first.
pub const ECHO: u16 = 900;
/// How far one who is `Gorged` steadies the others.
const BOUND: f32 = 7.0;
/// `id` of the candle in `foes.json`.
const CANDLE: u8 = 40;
/// Health, armour and poise a boss has more for each further player.
pub(crate) const BOSSES: f32 = 0.85;
/// For each further player: so many more of a pack, and so much more health for each of them. (Together with `foe::PACKED`
/// and `foe::STEADY` a pack costs each of four about what it costs one alone; with the numbers only it cost a third.)
const MORE: f32 = 0.5;
const STURDY: f32 = 0.85;
/// What a pack gives, in experience, gold and things, grows only as if there were so many more.
const PAID: f32 = 0.3;
/// Torn ground stays until so many newer furrows are there.
pub const FURROWS: usize = 6;
/// A waypoint is open once somebody has been so near.
const WAY: f32 = 4.5;

/// A wind that blows or is about to.
#[derive(Debug, Clone, Copy)]
pub struct Gust {
    /// When it was announced, in ms.
    pub at: u32,
    /// Index of the hazard.
    pub hazard: usize,
    pub dir: V2,
}

/// Whom an event concerns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scope {
    Near(V2),
    Area,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Stage {
    Waiting,
    /// So many waves have come.
    Fighting(usize),
    Cleared,
}

/// Somebody has died.
#[derive(Debug)]
pub struct Death {
    pub foe: Foe,
    pub by: Option<usize>,
}

/// A blow, as the world gets it.
#[derive(Debug, Clone, Copy)]
pub struct Blow {
    pub damage: f32,
    pub stagger: f32,
    pub crit: bool,
    /// Direction and metres.
    pub push: V2,
    pub by: Option<usize>,
}

/// Shots, and echoes of a blow.
struct Flight {
    def: usize,
    attack: usize,
    from: V2,
    dir: V2,
    marks: Vec<V2>,
    lands: u32,
    ends: u32,
}

/// Something that comes down on enemies, too.
pub(crate) struct Falling {
    pub left: f32,
    pub pos: V2,
    pub radius: f32,
    pub damage: f32,
    pub fire: bool,
}

pub struct Run {
    /// Index into `Content::areas`.
    pub area: usize,
    pub foes: Vec<Foe>,
    pub open: Open,
    pub(crate) stages: Vec<Stage>,
    /// Seconds each group has been without anybody near.
    alone: Vec<f32>,
    pub rest: V2,
    pub zones: Vec<Zone>,
    pub fires: Fires,
    pub furrows: VecDeque<(V2, V2, f32)>,
    pub gust: Option<Gust>,
    /// Where the wind blows to, in radians, for those who live by it (`Mind::Perch`).
    pub gale: f32,
    /// One bit for each open waypoint.
    pub ways: u32,
    /// Index of the tier of the world, and the level of enemies here with it.
    tier: usize,
    pub level: u8,
    pub(crate) now: u32,
    /// The last number given to an enemy. Each area counts for itself.
    pub ids: u16,
    /// Until fire hurts again.
    scorch: f32,
    /// Seconds added to the clock of the tide.
    pub shift: f32,
    pub(crate) water_was: f32,
    pub clouds: Vec<Drift>,
    pub(crate) cloud_ids: u16,
    /// Where something has set fire to the air in this step.
    pub(crate) sparks: Vec<V2>,
    /// Of each gate with a lever: how far it has been turned, and for how many seconds it stays shut
    /// (below 0: until it can be used again).
    levers: Vec<(f32, f32)>,
    /// Seconds until each root grows again.
    pub(crate) root_in: Vec<f32>,
    pub nets: Vec<(EnemyId, EnemyId)>,
    pub events: Vec<Going>,
    /// Waves of events that have been worth something: event and wave.
    pub(crate) paid: BTreeSet<(usize, usize)>,
    /// Events that were won in this step.
    pub won: Vec<usize>,
    /// Packs that have just woken.
    pub(crate) gathers: Vec<crate::pack::Gather>,
    /// The ways of those who run to wake others, and to which group.
    pub(crate) runs: BTreeMap<EnemyId, (usize, Flow)>,
    /// Groups that were called, and in how many seconds they come.
    pub(crate) called: Vec<(usize, f32)>,
    /// Who is about to hit whom of their own: in how many seconds, and how much of their health.
    pub(crate) quarrels: Vec<(f32, EnemyId, EnemyId, f32)>,
    /// Things that are open or taken, one bit for each.
    pub found: u128,
    /// For how long somebody has stood at one of them.
    pub(crate) opening: BTreeMap<usize, f32>,
    /// Those that were found in this step, and by whom.
    pub(crate) gifts: Vec<(usize, usize)>,
    /// To which of its places each group that walks is on its way.
    pub(crate) legs: Vec<usize>,
    /// What the story has brought so far, in all areas: `area/event`.
    pub(crate) known: BTreeSet<String>,
    /// Answers given in this step: event and option.
    pub(crate) chosen: Vec<(usize, u8)>,
    /// Players who are put elsewhere in this step.
    pub(crate) shoved: Vec<(usize, V2)>,
    /// So many times as much time for all that is counted.
    pub patience: f32,
    /// Boats that are not there any more (`crew.rs`), by group.
    pub(crate) crews: BTreeMap<(usize, usize), crate::crew::Crew>,
    /// Who hangs on whose rope, and for how many seconds more.
    pub(crate) ties: Vec<(usize, EnemyId, f32)>,
    /// How often each event that is held (`EventDef::defend`) was lost.
    pub(crate) failed: BTreeMap<usize, u8>,
    /// Players here.
    pub(crate) crowd: usize,
    hazards: Vec<f32>,
    /// Blows that go on without whoever sent them.
    flights: Vec<Flight>,
    /// Seconds since each player last began to dodge, and whether they are at it.
    rolled: [(f32, bool); 8],
    /// Where each player is about to go, for so many seconds (`Runner::about`).
    heads: [(V2, f32); 8],
    /// Who has rolled over whom.
    crushed: BTreeSet<(EnemyId, EnemyId)>,
    /// Walls that come down, and in how many seconds; `None`: it stands, or lies there already.
    pub(crate) creaks: Vec<Option<f32>>,

    pub(crate) falling: Vec<Falling>,
    pub(crate) rubble: crate::breaks::Rubble,
    pub(crate) flows: [Option<Flow>; 8],
    flow_age: [f32; 8],
    /// Gates and water when the ways were found.
    ways_for: (u32, u8),
    gaps: [f32; 8],
    lulls: [f32; 8],
    pub rng: Rng,
    pub out: Vec<(Scope, ServerMsg)>,
    pub dead: Vec<Death>,
    /// The state everybody has been told.
    told: AreaState,
}

impl Run {
    pub fn new(c: &Content, area: usize, tier: usize, seed: u64) -> Self {
        let def = &c.areas[area].def;
        let mut rng = Rng::new(seed);
        let mut run = Self {
            area,
            foes: Vec::new(),
            open: Open::default(),
            stages: vec![Stage::Waiting; def.groups.len()],
            alone: vec![0.0; def.groups.len()],
            rest: def.start,
            zones: Vec::new(),
            fires: Fires::default(),
            furrows: VecDeque::new(),
            levers: vec![],
            paid: BTreeSet::new(),
            gust: None,
            gale: 0.0,
            ways: 0,
            tier,
            level: def.level.saturating_add(c.growth.tiers[tier].levels),
            scorch: 0.0,
            now: 0,
            ids: 0,
            shift: 0.0,
            water_was: 0.0,
            clouds: Vec::new(),
            cloud_ids: 0,
            sparks: Vec::new(),
            root_in: def.roots.iter().map(|r| r.again * 0.4).collect(),
            nets: Vec::new(),
            events: def.events.iter().map(Going::new).collect(),
            won: Vec::new(),
            gathers: Vec::new(),
            called: Vec::new(),
            quarrels: Vec::new(),
            runs: BTreeMap::new(),
            found: 0,
            opening: BTreeMap::new(),
            gifts: Vec::new(),
            legs: vec![0; def.groups.len()],
            known: BTreeSet::new(),
            chosen: Vec::new(),
            shoved: Vec::new(),
            patience: 1.0,
            crews: BTreeMap::new(),
            ties: vec![],
            failed: BTreeMap::new(),
            crowd: 1,
            hazards: def
                .hazards
                .iter()
                .map(|h| rng.range(h.every[0], h.every[1]))
                .collect(),
            creaks: Vec::new(),
            flights: Vec::new(),
            rolled: [(9.0, false); 8],
            heads: [(V2::ZERO, 0.0); 8],
            crushed: BTreeSet::new(),
            falling: Vec::new(),
            rubble: Default::default(),
            flows: Default::default(),
            flow_age: [9.0; 8],
            ways_for: (0, 0),
            gaps: [0.0; 8],
            lulls: [0.0; 8],
            rng,
            out: Vec::new(),
            dead: Vec::new(),
            told: AreaState::default(),
        };
        run.gates(c);
        run.stand(&c.areas[area]);
        run.told = run.state(c);
        run
    }

    /// What was done here on another day, or in another area since: events of the story (`all`),
    /// and groups that stay away (one bit for each).
    pub fn remember(&mut self, c: &Content, all: &BTreeMap<String, u8>, quiet: u32) {
        let def = &c.areas[self.area].def;
        let answers = all.iter().map(|(k, n)| format!("{k}={n}"));
        self.known = all.keys().cloned().chain(answers).collect();
        for (g, e) in self.events.iter_mut().zip(&def.events) {
            let key = format!("{}/{}", def.key, e.key);
            if e.story && g.state != EventState::Done && all.contains_key(&key) {
                *g = Going::done(e);
            }
        }
        for (i, s) in self.stages.iter_mut().enumerate() {
            if quiet >> i & 1 == 1 && *s == Stage::Waiting {
                *s = Stage::Cleared;
            }
        }
        self.gates(c);
    }

    /// Goes on where another world has stopped (`World::go_on`).
    pub fn restore(&mut self, c: &Content, state: AreaState, foes: Vec<Foe>) {
        for (i, s) in self.stages.iter_mut().enumerate() {
            if state.cleared >> i & 1 == 1 {
                *s = Stage::Cleared;
            } else if foes.iter().any(|f| f.group == i) {
                // (Nobody told us which wave it was: these are the last.)
                *s = Stage::Fighting(c.areas[self.area].def.groups[i].waves.len());
            }
        }
        self.foes = foes;
        self.ways |= state.ways;
        self.gates(c);
        self.told = self.state(c);
    }

    /// (`sluice=1`: only if that was the answer.)
    pub fn cleared(&self, key: &str, c: &Content) -> bool {
        if key.contains('=') {
            let area = &c.areas[self.area].def.key;
            return self.known.contains(&format!("{area}/{key}"));
        }
        let groups = &c.areas[self.area].def.groups;
        let i = groups.iter().position(|g| g.key == key);
        let event = || c.areas[self.area].def.event(key);
        match i {
            Some(i) => self.stages[i] == Stage::Cleared,
            None => event().is_some_and(|i| self.events[i].state == EventState::Done),
        }
    }

    /// The groups that are cleared, as bits.
    fn done(&self) -> u32 {
        let all = self.stages.iter().enumerate();
        all.filter(|(_, s)| **s == Stage::Cleared)
            .fold(0, |b, (i, _)| b | 1 << i)
    }

    pub fn state(&self, c: &Content) -> AreaState {
        let cleared = self.done();
        let boss = self
            .foes
            .iter()
            .find(|f| f.awake && c.foes[f.def].is_boss());
        AreaState {
            area: c.areas[self.area].def.id,
            cleared,
            open: self.open.gates,
            ways: self.ways,
            boss: boss.map(|f| BossInfo {
                enemy: f.id,
                kind: c.foes[f.def].id,
                phase: f.phase as u8,
            }),
        }
    }

    pub(crate) fn gates(&mut self, c: &Content) {
        let open = |i: usize, g: &crate::content::GateDef| {
            let shut = self.levers.get(i).is_some_and(|l| l.1 > 0.0);
            let there = g.act.is_none_or(|act| c.released(act));
            there && !shut && g.after.iter().all(|k| self.cleared(k, c))
        };
        let gates = c.areas[self.area].def.gates.iter().enumerate();
        let ours = u32::MAX.checked_shl(gates.len() as u32).unwrap_or(0);
        // (The rest belongs to the roots.)
        let roots = self.open.gates & ours;
        self.open.gates = roots
            | gates
                .filter(|(i, g)| open(*i, g))
                .fold(0, |b, (i, _)| b | 1 << i);
    }

    /// Gates that somebody shuts for a while.
    fn levers(&mut self, c: &Content, area: &Area, dt: f32, prey: &[Option<Prey>; 8]) {
        self.levers.resize(area.def.gates.len(), (0.0, f32::MIN));
        for (i, g) in area.def.gates.iter().enumerate() {
            let Some(l) = g.lever else { continue };
            let there = prey.iter().flatten().any(|p| p.pos.dist(l.at) < l.radius);
            let (turned, left) = &mut self.levers[i];
            let was = *left > 0.0;
            *left = (*left - dt).max(-l.again);
            *turned = if there && *left <= -l.again {
                *turned + dt / l.hold
            } else {
                0.0
            };
            if *turned >= 1.0 {
                (*turned, *left) = (0.0, l.shut);
            }
            if was == (*left > 0.0) {
                continue;
            }
            self.gates(c);
            // Nobody stays in it.
            let r = c.hero.radius;
            for (seat, p) in prey.iter().enumerate() {
                let Some(p) = p.map(|p| p.pos) else { continue };
                if area.ground.clearance(p, self.open) < r {
                    let to = area.ground.free(p, r + 0.05, self.open);
                    self.shoved.push((seat, to));
                }
            }
            for f in &mut self.foes {
                let r = c.foes[f.def].radius;
                if area.ground.clearance(f.pos, self.open) < r * 0.8 && !c.foes[f.def].flies {
                    f.pos = area.ground.free(f.pos, r, self.open);
                }
            }
        }
    }

    /// The pool of this gate fills, for as long as its wheel says.
    fn opens(&mut self, c: &Content, area: &Area, gate: usize) {
        self.levers
            .resize(area.def.gates.len().max(self.levers.len()), (0.0, f32::MIN));
        if let Some(l) = area.def.gates[gate].lever {
            self.levers[gate] = (0.0, l.shut);
            self.gates(c);
        }
    }

    /// Everybody was down: what is not cleared begins anew.
    pub fn reset(&mut self, c: &Content) {
        self.foes.clear();
        self.zones.clear();
        self.flights.clear();
        self.falling.clear();
        self.fires.clear();
        self.furrows.clear();
        self.gust = None;
        self.levers.clear();
        self.gates(c);
        self.clouds.clear();
        self.nets.clear();
        self.errands_anew(&c.areas[self.area]);
        self.stand(&c.areas[self.area]);
        self.mend();
        for s in &mut self.stages {
            if *s != Stage::Cleared {
                *s = Stage::Waiting;
            }
        }
    }

    /// `here`: everybody in this area, also the downed. `prey`: whom enemies go after.
    pub fn step(&mut self, c: &Content, at: u32, dt: f32, here: &[V2], prey: &[Option<Prey>; 8]) {
        let area = &c.areas[self.area];
        self.zones
            .retain(|z| at < z.at + u32::from(z.windup) + u32::from(z.life));
        for (i, w) in area.def.waypoints.iter().enumerate() {
            let burns = w.after.iter().all(|k| self.cleared(k, c));
            if burns && here.iter().any(|p| p.dist(w.at) < WAY) {
                self.ways |= 1 << i;
                // (Whoever falls gets up at the last fire.)
                self.rest = w.at;
            }
        }
        self.crowd = here.len();
        self.now = at;
        self.groups(c, dt, here);
        self.rounds(c, area, dt);
        self.finds(c, area, dt, prey);
        self.water(c, area, at);
        self.roots(c, area, dt, here);
        self.topple(c, area, at, dt, prey);
        self.levers(c, area, dt, prey);
        self.come_down(c, at, dt);
        self.hazards(c, area, at, dt, prey);
        self.burn(c, area, at, dt);
        self.drift(c, area, at, prey);
        self.pair_up(c);
        self.regrow(c, dt);
        self.errands(c, area, (at, dt), prey);
        let level = self.level(area, at);
        self.find_ways(area, dt, prey, level);
        self.packs(c, dt, prey);
        self.runners(c, area, prey);
        self.holes(c, dt, prey);
        self.walled_in(c, area, dt, prey);
        self.row(c, area, dt, prey);
        self.pulls(c, area, dt, prey);
        self.charges(c, at);
        self.rubble_step(c, area, at, dt);
        self.act(c, area, at, dt, prey);
        self.quarrel(c, at, dt);
        self.crush(c, at);
        let state = self.state(c);
        if state != self.told {
            self.told = state;
            self.out.push((Scope::Area, ServerMsg::Area(state)));
        }
    }

    // ---- Groups ----------------------------------------------------------------------------

    fn groups(&mut self, c: &Content, dt: f32, here: &[V2]) {
        let def = &c.areas[self.area].def;
        for (i, g) in def.groups.iter().enumerate() {
            let zone = v2(g.zone[0], g.zone[1]);
            let to = |p: &V2| {
                let walks = g.walks.iter().map(|w| w.dist(*p));
                walks.fold(p.dist(zone), f32::min)
            };
            // (Those who walk are met anywhere on their round.)
            let near = here.iter().map(to).fold(f32::MAX, f32::min);
            match self.stages[i] {
                Stage::Cleared => {}
                Stage::Waiting => {
                    let close = |s: &Spawn| {
                        let far = |p: &V2| p.dist(s.at) - s.within;
                        here.iter().map(far).fold(f32::MAX, f32::min) < UNSEEN
                    };
                    if near < g.zone[2] + APPEAR || g.waves[0].iter().any(close) {
                        self.stages[i] = Stage::Fighting(1);
                        self.alone[i] = 0.0;
                        self.spawn(c, i, &g.waves[0], here.len(), false);
                    }
                }
                Stage::Fighting(waves) => {
                    let alive = self.foes.iter().filter(|f| f.group == i).count();
                    if alive == 0 && waves >= g.waves.len() {
                        self.stages[i] = Stage::Cleared;
                        if !g.pack {
                            self.rest = g.rest;
                        }
                        self.gates(c);
                        continue;
                    }
                    let awake = self.foes.iter().any(|f| f.group == i && f.awake);
                    let more = waves < g.waves.len() && alive <= g.left && (awake || alive == 0);
                    // (On their feet: those who still sleep there, seen from afar, keep nobody away.)
                    let up = |f: &&Foe| f.group != NOBODY && f.awake;
                    let all = self.foes.iter().filter(up).count();
                    if more && (alive == 0 || all < CROWD && !self.crowded()) {
                        self.stages[i] = Stage::Fighting(waves + 1);
                        self.spawn(c, i, &g.waves[waves], here.len(), true);
                    }
                    let close = here.iter().any(|p| p.dist(zone) < g.zone[2] * g.sight);
                    if !awake && g.walks.is_empty() && close && !self.crowded() {
                        self.wake(c, i);
                    }
                    let far = |f: &Foe| here.iter().all(|p| p.dist(f.pos) > LOST.0);
                    let lost = self.foes.iter().filter(|f| f.group == i).all(far);
                    self.alone[i] = if lost { self.alone[i] + dt } else { 0.0 };
                    if self.alone[i] > LOST.1 {
                        self.foes.retain(|f| f.group != i);
                        self.stages[i] = Stage::Waiting;
                    }
                }
            }
        }
    }

    pub(crate) fn wake(&mut self, c: &Content, group: usize) {
        let was = self.foes.iter().any(|f| f.group == group && f.awake);
        for f in self.foes.iter_mut().filter(|f| f.group == group) {
            f.wake(&mut self.rng);
        }
        if !was {
            self.roused(c, group);
        }
    }

    pub(crate) fn spawn(
        &mut self,
        c: &Content,
        group: usize,
        wave: &[Spawn],
        players: usize,
        awake: bool,
    ) {
        for s in wave {
            if s.unless.iter().any(|k| self.known.contains(k)) {
                continue;
            }
            let Some(def) = c.foe_index(&s.foe) else {
                continue;
            };
            // (There is only ever one of a boss.)
            let more = if s.more && !c.foes[def].is_boss() {
                1.0 + MORE * players.saturating_sub(1) as f32
            } else {
                1.0
            };
            for _ in 0..(s.n as f32 * more).round() as u32 {
                let at = self.rng.around(s.at, s.within);
                let elites = c.growth.tiers[self.tier].elites;
                let burden = self.burden(&c.foes[def], s);
                // (Nobody has to look for those.)
                let group = if c.foes[def].thing { NOBODY } else { group };
                let elite = s.elite
                    || burden.is_some()
                    || s.more && elites > 0.0 && self.rng.unit() < elites;
                self.add(c, def, group, at, (players, elite));
                let f = self.foes.last_mut().expect("just added");
                f.burden = burden;
                f.worth = if more > 1.0 {
                    (1.0 + PAID * players.saturating_sub(1) as f32) / more
                } else {
                    1.0
                };
                if s.lit {
                    f.lit = c.foes[def].tinder.map(|t| t.secs * 3.0);
                }
                if s.posed {
                    f.begin(Act::Posed, 0.0);
                } else if awake {
                    f.awake = true;
                    if c.foes[def].thing {
                        // (As when they are called: it can be cut at once.)
                        f.begin(Act::Rise, RISE);
                    } else {
                        f.come();
                    }
                } else if s.buried {
                    f.begin(Act::Hidden, 0.0);
                }
            }
        }
        self.helper(c, group, wave, players, awake);
    }

    /// One more who wants an answer, against three or more.
    fn helper(&mut self, c: &Content, group: usize, wave: &[Spawn], players: usize, awake: bool) {
        let all = &c.areas[self.area].def.helpers;
        let boss = |s: &Spawn| c.foe_index(&s.foe).is_some_and(|i| c.foes[i].is_boss());
        let (Some(first), false) = (wave.first(), all.is_empty()) else {
            return;
        };
        if players < 3 || group >= EVENT || wave.iter().any(|s| all.contains(&s.foe) || boss(s)) {
            return;
        }
        let one = Spawn {
            foe: all[self.rng.below(all.len())].clone(),
            n: 1,
            within: 2.0,
            more: false,
            burden: None,
            unless: vec![],
            elite: false,
            posed: false,
            lit: false,
            ..first.clone()
        };
        self.spawn(c, group, &[one], players, awake);
    }

    /// A burden for this one, by chance: rare, and rather in hard nights.
    fn burden(&mut self, d: &crate::content::FoeDef, s: &Spawn) -> Option<Burden> {
        let fits = s.more && !d.is_boss() && !d.thing && d.hp >= 60.0 && d.speed > 0.0;
        let chance = 0.03 + 0.012 * self.tier as f32;
        if s.burden.is_some() || !fits || self.rng.unit() >= chance {
            return s.burden;
        }
        let all = [Burden::Echoing, Burden::Gorged, Burden::Candlebound];
        Some(all[self.rng.below(3)])
    }

    /// One more enemy, at `at` or beside it.
    pub fn add(
        &mut self,
        c: &Content,
        def: usize,
        group: usize,
        at: V2,
        (players, elite): (usize, bool),
    ) {
        let (area, d) = (&c.areas[self.area], &c.foes[def]);
        // (Those who sit take the nearest post that is free.)
        let sits = d.mind.iter().any(|m| matches!(m, Mind::Perch { .. }));
        let posts = area
            .def
            .perches
            .iter()
            .filter(|p| sits && p.dist(at) < SITS);
        let posts = posts.filter(|p| self.foes.iter().all(|f| f.pos.dist(**p) > 0.8));
        let post = posts.min_by(|a, b| a.dist(at).total_cmp(&b.dist(at)));
        let free = || area.ground.free(at, d.radius + 0.1, self.open);
        let pos = post.copied().unwrap_or_else(free);
        self.ids = self.ids.wrapping_add(1).max(1);
        let hp = self.hp_times(c, players, d.is_boss());
        let id = EnemyId(self.ids);
        self.foes
            .push(Foe::new(id, def, d, group, pos, (hp, elite), &mut self.rng));
        if let Some(f) = self.foes.last_mut() {
            f.stands_against(players);
        }
    }

    /// The number of players here has changed: enemies keep the part of their health they have.
    pub fn rescale(&mut self, c: &Content, players: usize) {
        let times = [false, true].map(|boss| self.hp_times(c, players, boss));
        for f in &mut self.foes {
            let d = &c.foes[f.def];
            let size = if f.elite { 1.8 } else { 1.0 };
            let max = d.hp * size * times[usize::from(d.is_boss())];
            f.hp *= max / f.hp_max;
            f.hp_max = max;
            f.stands_against(players);
        }
    }

    // ---- Dangers of the place ----------------------------------------------------------------

    fn hazards(&mut self, c: &Content, area: &Area, at: u32, dt: f32, prey: &[Option<Prey>; 8]) {
        for (i, h) in area.def.hazards.iter().enumerate() {
            let runs = |k: &String| {
                let i = area.def.event(k);
                i.is_some_and(|i| self.events[i].state == EventState::Running)
            };
            if !h.during.as_ref().is_none_or(runs) {
                continue;
            }
            let inside: Vec<V2> = prey
                .iter()
                .flatten()
                .map(|p| p.pos)
                .filter(|p| h.zone.contains(*p))
                .collect();
            if inside.is_empty() {
                continue;
            }
            // (More players, more stones.)
            self.hazards[i] -= dt * inside.len() as f32;
            if self.hazards[i] > 0.0 {
                continue;
            }
            self.hazards[i] = self.rng.range(h.every[0], h.every[1]);
            if h.gust.is_some() {
                // From anywhere, but the way it blows is seen before.
                let dir = V2::from_angle(self.rng.range(0.0, std::f32::consts::TAU));
                self.gust = Some(Gust { at, hazard: i, dir });
                let dir = knell_protocol::Angle::new(dir.angle());
                let gust = ServerMsg::Gust {
                    at,
                    hazard: i as u8,
                    dir,
                };
                self.out.push((Scope::Area, gust));
                continue;
            }
            if let Some(d) = &h.cloud {
                let (close, all) = (inside[self.rng.below(inside.len())], &h.vents);
                // From one of the nearer ones.
                let mut near: Vec<V2> = all
                    .iter()
                    .copied()
                    .filter(|v| v.dist(close) < 16.0)
                    .collect();
                if !near.is_empty() {
                    let from = near.swap_remove(self.rng.below(near.len()));
                    self.cloud(c, at, 0, from, d);
                }
                continue;
            }
            let near = inside[self.rng.below(inside.len())];
            let pos = area
                .ground
                .free(self.rng.around(near, h.near), 0.3, self.open);
            let damage = h.damage * self.hits(c);
            let (left, radius, fire) = (h.windup, h.radius, h.sets_fire);
            self.falling.push(Falling {
                left,
                pos,
                radius,
                damage,
                fire,
            });
            self.danger(Zone {
                at,
                kind: ZoneKind::Hazard(i as u8),
                pos: pos.into(),
                radius: (h.radius * 16.0) as u8,
                windup: (h.windup * 1000.0) as u16,
                life: 0,
                damage: damage as u16,
            });
        }
    }

    pub(crate) fn danger(&mut self, z: Zone) {
        self.zones.push(z);
        self.out
            .push((Scope::Near(z.pos.into()), ServerMsg::Zone(z)));
    }

    fn come_down(&mut self, c: &Content, at: u32, dt: f32) {
        for f in &mut self.falling {
            f.left -= dt;
        }
        while let Some(i) = self.falling.iter().position(|f| f.left <= 0.0) {
            let Falling {
                pos,
                radius,
                damage,
                fire,
                ..
            } = self.falling.swap_remove(i);
            if fire {
                self.ignite(&c.areas[self.area], at, pos, radius);
                self.kindle(c, at, pos, radius);
            }
            let s = crate::breaks::Smash {
                blows: 2,
                dir: V2::ZERO,
                by: None,
            };
            self.jolt(c, at, pos, radius, s);
            let hit = self
                .foes
                .iter()
                .filter(|f| f.awake && f.pos.dist(pos) < radius);
            let hit: Vec<(EnemyId, V2)> = hit.map(|f| (f.id, (f.pos - pos).unit())).collect();
            for (id, push) in hit {
                let blow = Blow {
                    damage,
                    stagger: 30.0,
                    crit: false,
                    push,
                    by: None,
                };
                self.blow(c, at, id, blow);
            }
        }
    }

    /// What the damage of enemies and dangers is multiplied with here.
    pub fn hits(&self, c: &Content) -> f32 {
        let danger = c.areas[self.area].def.danger;
        c.foe_times(self.level).0 * c.growth.tiers[self.tier].damage * danger
    }

    /// Sets fire to all stubble within `radius`.
    pub fn ignite(&mut self, area: &Area, at: u32, pos: V2, radius: f32) {
        let n = radius.ceil() as i32;
        let mut cells = Vec::new();
        for z in -n..=n {
            for x in -n..=n {
                let off = v2(x as f32, z as f32);
                if off.len() <= radius
                    && let Some(c) = area.stubble.cell(pos + off)
                    && self.fires.light(c, at)
                {
                    cells.push(c);
                }
            }
        }
        self.tell_fire(at, &cells);
    }

    fn tell_fire(&mut self, at: u32, cells: &[u16]) {
        for some in cells.chunks(96) {
            let cells = some.iter().copied().collect();
            self.out.push((Scope::Area, ServerMsg::Fire { at, cells }));
        }
    }

    /// The wind that blows at this moment: its direction and metres a second.
    pub fn wind(&self, area: &Area, at: u32) -> Option<(V2, f32, usize)> {
        let g = self.gust?;
        let h = &area.def.hazards[g.hazard];
        let (gust, since) = (h.gust?, at.saturating_sub(g.at) as f32 / 1000.0 - h.windup);
        (since >= 0.0 && since < gust.secs).then_some((g.dir, gust.metres / gust.secs, g.hazard))
    }

    /// Fire and wind.
    fn burn(&mut self, c: &Content, area: &Area, at: u32, dt: f32) {
        let wind = self.wind(area, at);
        // (Without a gust: as the cocks say, if there are any.)
        let sits = |f: &Foe| f.awake && f.has(&c.foes[f.def], |m| matches!(m, Mind::Perch { .. }));
        let blows = self.foes.iter().any(sits);
        let calm = V2::from_angle(self.gale) * if blows { 0.6 } else { 0.0 };
        let dir = wind.map_or(calm, |w| w.0);
        let new = self.fires.step(&area.stubble, at, dt, dir, &mut self.rng);
        self.tell_fire(at, &new);
        if let Some((dir, speed, hazard)) = wind {
            let zone = &area.def.hazards[hazard].zone;
            for f in self.foes.iter_mut().filter(|f| f.act != Act::Hidden) {
                let d = &c.foes[f.def];
                let out = !zone.contains(f.pos) || d.is_boss();
                if !out && !crate::growth::sheltered(&area.ground, f.pos, dir, self.open) {
                    f.push(d, &area.ground, self.open, dir * (speed * dt));
                }
            }
        }
        // Those that burn set fire to what they walk on, and to their like.
        let lit: Vec<(EnemyId, V2)> = self
            .foes
            .iter()
            .filter(|f| f.lit.is_some())
            .map(|f| (f.id, f.pos))
            .collect();
        for (_, p) in &lit {
            if area
                .stubble
                .cell(*p)
                .is_some_and(|c| self.fires.light(c, at))
            {
                let cell = area.stubble.cell(*p).unwrap_or_default();
                self.tell_fire(at, &[cell]);
            }
        }
        for f in self.foes.iter_mut().filter(|f| f.lit.is_none()) {
            let Some(t) = c.foes[f.def].tinder else {
                continue;
            };
            let hot = self.fires.hot(&area.stubble, f.pos, at);
            let beside = lit.iter().any(|(_, p)| p.dist(f.pos) < 0.9);
            if hot || beside && self.rng.unit() < 1.2 * dt {
                f.lit = Some(t.secs);
                if f.act == Act::Posed {
                    f.unmask();
                }
            }
        }
        let mut dead = Vec::new();
        for f in &mut self.foes {
            if let Some(left) = &mut f.lit {
                *left -= dt;
                if *left <= 0.0 {
                    dead.push(f.id);
                }
            }
        }
        // Some are only afraid of it.
        let burning = self.fires.burning.keys().map(|k| area.stubble.at(*k));
        let hot: Vec<V2> = burning.chain(lit.iter().map(|l| l.1)).collect();
        if !hot.is_empty() && self.foes.iter().any(|f| c.foes[f.def].startles.is_some()) {
            for p in hot {
                self.startle(c, p, |s| s.fire);
            }
        }
        self.scorch -= dt;
        if self.scorch <= 0.0 {
            self.scorch = 0.5;
            for f in &mut self.foes {
                let d = &c.foes[f.def];
                let safe = d.flies || d.is_boss() || f.untouchable();
                if !safe && self.fires.hot(&area.stubble, f.pos, at) {
                    f.hp -= f.hp_max * FIRE;
                    if f.hp <= 0.0 {
                        dead.push(f.id);
                    }
                }
            }
        }
        dead.sort();
        dead.dedup();
        for id in dead {
            self.burnt(c, id);
        }
    }

    /// Fire has ended this one.
    pub(crate) fn burnt(&mut self, c: &Content, id: EnemyId) {
        if let Some(i) = self.foes.iter().position(|f| f.id == id) {
            // (Whoever has hurt it most has done this, too.)
            let by = self.foes[i]
                .anger
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1));
            let by = by.filter(|b| *b.1 > 0.0).map(|b| b.0);
            self.die(c, i, by);
        }
    }

    // ---- Enemies -------------------------------------------------------------------------------

    fn find_ways(&mut self, area: &Area, dt: f32, prey: &[Option<Prey>; 8], level: f32) {
        // (Other water, other ways.)
        let key = (self.open.gates, (level * 8.0) as u8);
        if key != self.ways_for {
            self.ways_for = key;
            self.flows = Default::default();
        }
        // One a step at most, so that no step is much longer than others.
        let mut due = None;
        for (i, p) in prey.iter().enumerate() {
            self.flow_age[i] += dt;
            let Some(p) = p else {
                self.flows[i] = None;
                self.flow_age[i] = 9.0;
                continue;
            };
            let stale = self.flow_age[i] > FLOW_SECS;
            if stale && due.is_none_or(|(j, _): (usize, V2)| self.flow_age[i] > self.flow_age[j]) {
                due = Some((i, p.pos));
            }
        }
        if let Some((i, pos)) = due
            && self.foes.iter().any(|f| f.awake)
        {
            // (Still there: the way is, too.)
            let same = self.flows[i].as_ref().filter(|f| f.open == self.open);
            if same.and_then(|f| f.distance(pos)).is_none_or(|d| d > 0.4) {
                let dry = |p| area.waters.depth(p, level) < Depth::Deep;
                self.flows[i] = Some(area.ground.flow_where(pos, self.open, FLOW_REACH, dry));
            }
            self.flow_age[i] = 0.0;
        }
    }

    fn act(&mut self, c: &Content, area: &Area, at: u32, dt: f32, prey: &[Option<Prey>; 8]) {
        let mate = |f: &Foe| Mate {
            id: f.id,
            group: f.group,
            owner: f.owner,
            face: f.face,
            carries: !c.foes[f.def].thing
                && !c.foes[f.def].is_boss()
                && !c.foes[f.def].flies
                && !f.has(&c.foes[f.def], |m| matches!(m, Mind::Ride { .. }))
                && !self.foes.iter().any(|r| r.host == Some(f.id)),
            pos: f.pos,
            def: f.def,
            radius: c.foes[f.def].radius,
            weight: c.foes[f.def].weight,
            awake: f.awake,
            buried: f.act == Act::Hidden,
            posed: f.act == Act::Posed,
            hurt: f.hp < f.hp_max * 0.75,
            thing: c.foes[f.def].thing,
            shy: c.foes[f.def].startles.is_some() && matches!(f.act, Act::Idle | Act::Move),
        };
        let mates: Vec<Mate> = self.foes.iter().map(mate).collect();
        let mut turns = Turns::default();
        turns.coming = self.on_its_way(c, at);
        let runners = self.runners_now(c, area, at, dt, prey);
        for (i, g) in self.gaps.iter_mut().enumerate() {
            *g -= dt;
            turns.gap[i] = *g;
        }
        for (i, l) in self.lulls.iter_mut().enumerate() {
            *l = (*l - dt).max(0.0);
            turns.lull[i] = *l;
        }
        for f in &self.foes {
            f.count(&c.foes[f.def], &mut turns);
        }
        let level = self.level(area, at);
        let times = self.times(c, at, dt);
        let furrows = self.furrows.make_contiguous();

        let around = Around {
            yard: Yard {
                hero: &c.hero,
                ground: &area.ground,
                open: self.open,
                react: REACT,
            },
            runners: &runners,
            nets: &self.nets,
            times: &times,
            waters: &area.waters,
            level,
            furrows,
            ground: &area.ground,
            open: self.open,
            prey,
            flows: &self.flows,
            mates: &mates,
            at,
            dt,
            gale: self.gale,
            perches: &area.def.perches,
        };
        let mut order: Vec<usize> = (0..self.foes.len()).collect();
        order.sort_by(|a, b| self.foes[*b].waited.total_cmp(&self.foes[*a].waited));
        let (mut landed, mut seen) = (Vec::new(), Vec::new());
        let (mut dashed, mut falls) = (Vec::new(), Vec::new());
        for i in order {
            let f = &mut self.foes[i];
            let d = &c.foes[f.def];
            if f.friend {
                continue;
            }
            if d.thing && f.awake && f.act == Act::Move {
                // (What belongs to the place forgets those who have gone.)
                let far = |p: &Prey| p.pos.dist(f.pos) > d.sight + 12.0;
                if prey.iter().flatten().all(far) {
                    f.awake = false;
                    f.begin(Act::Idle, 0.0);
                }
            }
            if !f.awake && matches!(f.act, Act::Idle | Act::Move) {
                let group = area.def.groups.get(f.group);
                let sight = d.sight * group.map_or(1.0, |g| g.sight);
                let sees = |p: &Prey| {
                    let r = p.pos.dist(f.pos);
                    r < sight && area.ground.sees(f.pos, p.pos, self.open)
                };
                if prey.iter().flatten().any(sees) {
                    if d.thing {
                        // (Belongs to no group: each for itself.)
                        f.wake(&mut self.rng);
                    } else {
                        seen.push(f.group);
                    }
                }
            }
            let (id, pos) = (f.id, f.pos);
            f.step(d, &around, &mut turns, &mut self.rng, |deed| match deed {
                Deed::Say(m) => self.out.push((Scope::Near(pos), m)),
                Deed::Lands => landed.push(id),
                Deed::Dashed(from) => dashed.push((id, from)),
                Deed::Falls(secs) => falls.push((id, secs)),
            });
        }
        (self.gaps, self.lulls) = (turns.gap, turns.lull);
        for (mine, new) in self.heads.iter_mut().zip(turns.heads) {
            if let Some(go) = new {
                *mine = (go, REACT + 0.1);
            }
        }
        self.apart(c, area);
        for g in seen {
            if !self.crowded() {
                self.wake(c, g);
            }
        }
        for (id, from) in dashed {
            self.dashed(c, area, at, id, from);
        }
        for (id, secs) in falls {
            if let Some(i) = self.foes.iter().position(|f| f.id == id) {
                // It is its own fault: the armour is gone, too.
                if self.foes[i].armour > 0.0 {
                    self.foes[i].armour = 0.0;
                    let pos = self.foes[i].pos;
                    self.out
                        .push((Scope::Near(pos), ServerMsg::Cracked { at, enemy: id }));
                }
                self.unbalance(c, at, i, secs);
            }
        }
        for id in landed {
            self.lands(c, area, at, id);
        }
        // Who carries somebody is quick, and heals.
        let hosts: Vec<EnemyId> = self.foes.iter().filter_map(|f| f.host).collect();
        for f in self.foes.iter_mut().filter(|f| hosts.contains(&f.id)) {
            f.haste = f.haste.max(0.3);
            f.hp = (f.hp + f.hp_max * 0.03 * dt).min(f.hp_max);
        }
    }

    /// What will hurt besides the blows that enemies are at now: shots, echoes, what falls, and what
    /// goes round.
    fn on_its_way<'c>(&mut self, c: &'c Content, at: u32) -> Vec<Coming<'c>> {
        self.flights.retain(|f| f.ends > at);
        let secs = |t: u32| (f64::from(t) - f64::from(at)) as f32 / 1000.0;
        let mut all = vec![];
        for f in &self.flights {
            let def = c.foes[f.def].attack(f.attack);
            all.extend(Coming::of(def, f.from, f.dir, &f.marks, secs(f.lands)));
        }
        for z in &self.zones {
            if z.damage > 0 {
                let lands = secs(z.at + u32::from(z.windup));
                all.push(Coming::Spot {
                    pos: z.pos.into(),
                    radius: f32::from(z.radius) / 16.0,
                    from: lands,
                    to: lands + 0.1 + f32::from(z.life) / 1000.0,
                });
            }
        }
        for f in self.foes.iter().filter(|f| f.awake) {
            if let Some((def, angle)) = f.orbits(&c.foes[f.def], at) {
                all.push(Coming::Orbit {
                    middle: f.pos,
                    def,
                    angle,
                });
            }
        }
        all
    }

    /// Where players are, how they go, and when they can dodge.
    fn runners_now(
        &mut self,
        c: &Content,
        area: &Area,
        at: u32,
        dt: f32,
        prey: &[Option<Prey>; 8],
    ) -> [Option<Runner>; 8] {
        let level = self.level(area, at);
        let mut all = [None; 8];
        for (i, p) in prey.iter().enumerate() {
            self.rolled[i].0 += dt;
            self.heads[i].1 -= dt;
            let Some(p) = p else { continue };
            if p.rolls && !self.rolled[i].1 {
                self.rolled[i].0 = 0.0;
            }
            self.rolled[i].1 = p.rolls;
            all[i] = Some(Runner {
                pos: p.pos,
                vel: p.vel,
                dodge_in: (c.hero.dodge.cooldown - self.rolled[i].0).max(0.0),
                rolls: p.rolls.then_some(self.rolled[i].0),
                slow: area.waters.takes(p.pos, level, self.open).0,
                busy: 0.0,
                about: if self.heads[i].1 > 0.0 {
                    self.heads[i].0
                } else {
                    V2::ZERO
                },
            });
        }
        all
    }

    /// Those on their way over their own side.
    fn crush(&mut self, c: &Content, at: u32) {
        let mut hit = vec![];
        for f in self.foes.iter().filter(|f| f.act == Act::Strike) {
            let a = c.foes[f.def].attack(f.attack);
            let Strike::Dash { width, .. } = a.strike else {
                continue;
            };
            if a.foes <= 0.0 {
                continue;
            }
            let herd = c.foes[f.def].startles.is_some();
            let by = f.dying.flatten();
            for m in self.foes.iter().filter(|m| m.id != f.id) {
                let near = m.pos.dist(f.pos) < width / 2.0 + c.foes[m.def].radius;
                let own = herd && m.def == f.def;
                if near && !own && !m.untouchable() && !self.crushed.contains(&(f.id, m.id)) {
                    hit.push((f.id, m.id, a.damage * a.foes, f.dir, by));
                }
            }
        }
        for (roller, id, damage, dir, by) in hit {
            self.crushed.insert((roller, id));
            let blow = Blow {
                damage: damage * c.foe_times(self.level).1,
                stagger: 40.0,
                crit: false,
                push: dir * 1.5,
                by,
            };
            self.blow(c, at, id, blow);
        }
        let there = |id: &EnemyId| self.foes.iter().any(|f| f.id == *id);
        self.crushed.retain(|(roller, _)| there(roller));
    }

    /// Nobody stands inside of somebody else, whatever they do.
    fn apart(&mut self, c: &Content, area: &Area) {
        let foes = &mut self.foes;
        for i in 1..foes.len() {
            let (before, rest) = foes.split_at_mut(i);
            let a = &mut rest[0];
            for b in before {
                let (da, db) = (&c.foes[a.def], &c.foes[b.def]);
                let gap = (da.radius + db.radius) * 0.9;
                let off = a.pos - b.pos;
                let rides = a.act == Act::Riding || b.act == Act::Riding;
                if rides
                    || off.dot(off) >= gap * gap
                    || a.act == Act::Hidden
                    || b.act == Act::Hidden
                {
                    continue;
                }
                let to = if off == V2::ZERO {
                    v2(1.0, 0.0)
                } else {
                    off.unit()
                };
                let by = to * ((gap - off.len()) * 0.5);
                let share = db.weight / (da.weight + db.weight);
                a.shift(da, &area.ground, self.open, by * share);
                b.shift(db, &area.ground, self.open, -by * (1.0 - share));
            }
        }
    }

    /// It has struck somebody, and has a part of their gold in its scales.
    pub fn tithe(&mut self, c: &Content, enemy: EnemyId) {
        let Some(f) = self.foes.iter_mut().find(|f| f.id == enemy) else {
            return;
        };
        let d = &c.foes[f.def];
        let counts = d.counts.as_ref();
        let Some(i) = counts.and_then(|k| d.attacks.iter().position(|a| a.key == *k)) else {
            return;
        };
        f.weighs = (f.weighs + 1).min(knell_protocol::SCALES);
        if f.weighs == knell_protocol::SCALES {
            f.order = Some((i, f.pos + V2::from_angle(f.face)));
        }
        let full = f.weighs;
        self.out
            .push((Scope::Area, ServerMsg::Scales { enemy, full }));
    }

    /// Whether it bends over its scales just now.
    fn counting(&self, c: &Content, i: usize) -> bool {
        let f = &self.foes[i];
        let d = &c.foes[f.def];
        let key = &d.attack(f.attack).key;
        f.act == Act::Windup && d.counts.as_ref() == Some(key)
    }

    fn spill(&mut self, c: &Content, at: u32, i: usize) {
        let enemy = self.foes[i].id;
        self.foes[i].weighs = 0;
        self.out.push((Scope::Area, ServerMsg::Spill { at, enemy }));
        self.out
            .push((Scope::Area, ServerMsg::Scales { enemy, full: 0 }));
        self.unbalance(c, at, i, 2.6);
    }

    /// Whoever can be frightened, and is as near as `far` says, runs away from `from`.
    fn startle(&mut self, c: &Content, from: V2, far: impl Fn(&StartleDef) -> f32) {
        for m in &mut self.foes {
            let d = &c.foes[m.def];
            let Some(s) = d.startles.as_ref().filter(|s| m.pos.dist(from) < far(s)) else {
                continue;
            };
            if matches!(m.act, Act::Idle | Act::Move) {
                let i = d.attacks.iter().position(|a| a.key == s.attack);
                let away = (m.pos - from).unit();
                m.order = i.map(|i| (i, m.pos + away * 10.0));
            }
        }
    }

    /// What a dash leaves behind, once it is over.
    fn dashed(&mut self, c: &Content, area: &Area, at: u32, id: EnemyId, from: V2) {
        let Some(f) = self.foes.iter().find(|f| f.id == id) else {
            return;
        };
        let (d, i, to) = (&c.foes[f.def], f.attack, f.pos);
        let def = d.attack(i);
        if let Some(width) = def.ploughs.filter(|_| from.dist(to) > 2.0) {
            self.furrows.push_back((from, to, width / 2.0));
            if self.furrows.len() > FURROWS {
                self.furrows.pop_front();
            }
            let furrow = ServerMsg::Furrow {
                at,
                from: from.into(),
                to: to.into(),
                width: (width * 16.0) as u8,
            };
            self.out.push((Scope::Area, furrow));
        }
        if def.ends {
            // (Only now: it was on its way.)
            let by = self.foes.iter().position(|f| f.id == id);
            if let Some(k) = by {
                let by = self.foes[k].dying.flatten();
                self.die(c, k, by);
            }
        }
        if let Some(l) = def.leaves {
            let n = (from.dist(to) / (l.radius * 1.8)).ceil().clamp(1.0, 14.0);
            for k in 0..n as usize {
                let p = from + (to - from) * (k as f32 / n);
                self.leaves(c, area, at, (d.id, i as u8), p, l);
            }
        }
    }

    fn leaves(
        &mut self,
        c: &Content,
        area: &Area,
        at: u32,
        (kind, attack): (u8, u8),
        pos: V2,
        l: crate::content::Leaves,
    ) {
        if l.fire {
            self.ignite(area, at, pos, l.radius);
            self.kindle(c, at, pos, l.radius);
        }
        self.danger(Zone {
            at,
            kind: ZoneKind::Attack { kind, attack },
            pos: pos.into(),
            radius: (l.radius * 16.0) as u8,
            windup: 0,
            life: (l.secs * 1000.0) as u16,
            damage: (l.damage * self.hits(c)).round() as u16,
        });
    }

    /// The announced attack happens. Players see to it themselves whether it hits them.
    fn lands(&mut self, c: &Content, area: &Area, at: u32, id: EnemyId) {
        let Some(f) = self.foes.iter().find(|f| f.id == id) else {
            return;
        };
        let (d, i) = (&c.foes[f.def], f.attack);
        let (def, from, dir, group) = (d.attack(i), f.from, f.dir, f.group);
        let index = f.def;
        let marks = if f.marks.is_empty() {
            vec![from]
        } else {
            f.marks.clone()
        };
        let brood = self.foes.iter().filter(|m| m.owner == Some(id)).count();
        if f.burden == Some(Burden::Echoing) && def.damage > 0.0 && !def.ends {
            // Once more, on the same place.
            let touches = !matches!(def.strike, Strike::Shots { .. } | Strike::Wave { .. });
            if touches {
                let echo = ServerMsg::Telegraph {
                    at,
                    windup: ECHO,
                    enemy: id,
                    kind: d.id,
                    attack: i as u8,
                    from: from.into(),
                    dir: knell_protocol::Angle::new(dir.angle()),
                    marks: f.marks.iter().map(|m| (*m).into()).collect(),
                };
                self.out.push((Scope::Near(from), echo));
                let lands = at + u32::from(ECHO);
                self.flights.push(Flight {
                    def: f.def,
                    attack: i,
                    from,
                    dir,
                    marks: f.marks.clone(),
                    lands,
                    ends: lands + (def.active * 1000.0) as u32,
                });
            }
        }
        if !area.things.is_empty() {
            self.stroke(at, (index, i), def, from, dir, &marks);
        }
        if let Some(arms) = d.arms.filter(|_| def.arms != 0) {
            let it = self.foes.iter_mut().find(|f| f.id == id);
            it.expect("found above").grows(arms.most, -def.arms);
        }
        match &def.strike {
            &Strike::Shots {
                count,
                degrees,
                speed,
                reach,
                ..
            } => {
                self.flights.push(Flight {
                    def: index,
                    attack: i,
                    from,
                    dir,
                    marks: vec![],
                    lands: at,
                    ends: at + (reach / speed.max(0.1) * 1000.0) as u32,
                });
                let dirs = spread(dir, count, degrees);
                let shots = ServerMsg::Shots {
                    at,
                    enemy: id,
                    kind: d.id,
                    attack: i as u8,
                    from: from.into(),
                    dirs: dirs.map(knell_protocol::Angle::new).collect(),
                };
                self.out.push((Scope::Near(from), shots));
            }
            &Strike::Aura {
                radius,
                heal,
                haste,
            } => {
                for m in self.foes.iter_mut().filter(|m| m.awake && m.id != id) {
                    if m.pos.dist(from) < radius && !c.foes[m.def].is_boss() {
                        m.hp = (m.hp + m.hp_max * heal).min(m.hp_max);
                        m.haste = haste;
                    }
                }
            }
            Strike::Order { attack } => {
                for m in self
                    .foes
                    .iter_mut()
                    .filter(|m| m.owner == Some(id) && m.act == Act::Move)
                {
                    let i = c.foes[m.def].attacks.iter().position(|a| a.key == *attack);
                    m.order = i.map(|i| (i, from));
                }
            }
            // (Away from whoever it was.)
            &Strike::Drive { radius } => self.startle(c, from, |_| radius),
            Strike::Sluice {} => {
                // (Where whoever it means stands, or stood.)
                let near = marks.first().copied().unwrap_or(from);
                if let Some(i) = area.waters.sluice(near) {
                    self.opens(c, area, i);
                }
            }
            Strike::Turn {} => {
                let by = crate::geom::turn(self.gale, dir.angle());
                self.gale += std::f32::consts::FRAC_PI_2.copysign(by);
            }
            Strike::Water { high } => self.call_water(area, at, *high),
            Strike::Roots {} => self.call_roots(c, area),
            &Strike::Alarm { radius } => self.alarm(c, from, radius),
            Strike::Call {
                foe,
                count,
                radius,
                most,
                places,
                stalls,
                stays,
            } => {
                // (Those that are not too far.)
                let props = area.def.props.iter().filter(|p| p.mesh == *stalls);
                let stalls: Vec<V2> = props
                    .map(|p| p.at)
                    .filter(|p| p.dist(from) < 20.0)
                    .collect();
                let places = if stalls.is_empty() { places } else { &stalls };
                // (A boss calls more against more.)
                let more =
                    self.crowd.saturating_sub(1) as f32 * if d.is_boss() { 0.35 } else { 0.0 };
                let times = |n: u8| (f32::from(n) * (1.0 + more)).round() as u8;
                let (foe, count, radius, most) = (*foe, times(*count), *radius, times(*most));
                let count = count.min(most.saturating_add(count).saturating_sub(brood as u8));
                let Some(kind) = c.foes.iter().position(|f| f.id == foe.0) else {
                    return;
                };
                let group = if c.foes[kind].thing { NOBODY } else { group };
                for k in 0..usize::from(count) {
                    let place = match places.len() {
                        0 => self.rng.around(from, radius),
                        n => places[(k + brood) % n],
                    };
                    self.add(c, kind, group, place, (self.crowd, false));
                    let new = self.foes.last_mut().expect("just added");
                    new.awake = true;
                    new.owner = Some(id);
                    new.stays = *stays;
                    // (What flies is in the air at once.)
                    if c.foes[kind].flies {
                        new.begin(Act::Move, 0.0);
                    } else {
                        if c.foes[kind].thing {
                            // (What only grows there, a heart or a root, can be cut at once.)
                            new.begin(Act::Rise, RISE);
                        } else {
                            new.come();
                        }
                    }
                }
            }
            _ => {}
        }
        if let Some(l) = def
            .leaves
            .filter(|_| !matches!(def.strike, Strike::Dash { .. }))
        {
            for &m in &marks {
                self.leaves(c, area, at, (d.id, i as u8), m, l);
            }
        }
        if let Some(cloud) = &def.cloud {
            let at_ = if marks.is_empty() { from } else { marks[0] };
            self.cloud(c, at, d.id, at_, cloud);
        }
        if def.foes > 0.0 && !matches!(def.strike, Strike::Dash { .. }) {
            // Friends who stand too near.
            let touched = self.foes.iter().filter(|m| {
                let r = c.foes[m.def].radius;
                m.id != id && def.touches(from, dir, &marks, 0.0, m.pos, r)
            });
            let touched: Vec<(EnemyId, V2)> = touched.map(|m| (m.id, m.pos)).collect();
            for (who, pos) in touched {
                let blow = Blow {
                    damage: def.damage * def.foes * c.foe_times(self.level).1,
                    stagger: 30.0,
                    crit: false,
                    push: (pos - from).unit(),
                    by: None,
                };
                self.blow(c, at, who, blow);
            }
        }
        if def.downs > 0.0 {
            // Friend and foe.
            for i in 0..self.foes.len() {
                let m = &self.foes[i];
                let hit = def.touches(from, dir, &marks, 0.0, m.pos, 0.4);
                if hit && m.id != id && !c.foes[m.def].is_boss() && !m.untouchable() {
                    self.unbalance(c, at, i, def.downs);
                }
            }
        }
        if def.ends
            && !matches!(def.strike, Strike::Dash { .. })
            && let Some(i) = self.foes.iter().position(|f| f.id == id)
        {
            let by = self.foes[i].dying.flatten();
            self.die(c, i, by);
        }
    }

    // ---- What players do to them ---------------------------------------------------------------

    /// A blow lands. Nothing happens if the enemy is gone or can't be hit.
    pub fn blow(&mut self, c: &Content, at: u32, id: EnemyId, b: Blow) {
        let Some(i) = self.foes.iter().position(|f| f.id == id) else {
            return;
        };
        let ground = &c.areas[self.area].ground;
        let f = &mut self.foes[i];
        let d = &c.foes[f.def];
        if f.untouchable() {
            return;
        }
        if d.closes > 0.0 {
            return;
        }
        if d.choir > 0 {
            // (Struck on the mouth: that voice is gone for a while, before the blow counts.)
            self.unbalance(c, at, i, 0.0);
        }
        let sung = self.sung(c, i);
        let keeps = |w: &Foe| w.owner == Some(id) && c.foes[w.def].thing;
        let warded = self.foes.iter().any(keeps);
        let steady = b.by.is_some() && self.gorged(self.foes[i].pos).is_some();
        let f = &mut self.foes[i];
        let guard = f.guarded(d, b.push).filter(|_| b.by.is_some());
        let mut damage = b.damage * guard.unwrap_or(1.0);
        // Lying there, or caught pretending.
        damage *= match f.act {
            Act::Stagger => d.fall.map_or(1.0, |f| f.times),
            Act::Posed => 2.0,
            _ => 1.0,
        };
        if f.act == Act::Posed {
            f.unmask();
        }
        if let Some(arms) = d.arms.filter(|_| f.armour <= 0.0) {
            damage *= arms.times;
        }
        if let Some(part) = d.warded.filter(|_| warded) {
            damage *= part;
        }
        let armoured = f.armour > 0.0;
        let mut burst = false;
        if armoured {
            f.armour -= damage;
            burst = f.armour <= 0.0;
            damage *= 0.4;
        }
        let mut damage = damage.round().max(1.0);
        if sung {
            // (It is hurt, but does not die.)
            damage = damage.min(f.hp - 1.0).max(0.0);
        }
        f.hp -= damage;
        if let Some(by) = b.by {
            f.anger[by] += damage;
            let kind = HitKind {
                crit: b.crit,
                blocked: guard.is_some() || sung && damage < 1.0,
                armoured,
            };
            let said = damage.min(60_000.0) as u16;
            let hit = ServerMsg::Hit {
                at,
                enemy: id,
                by: knell_protocol::PlayerId(by as u8),
                damage: said,
                kind,
            };
            self.out.push((Scope::Near(f.pos), hit));
        }
        if guard.is_none() {
            f.push(d, ground, self.open, b.push);
        }
        let (pos, group) = (f.pos, f.group);
        if f.hp > 0.0 && b.stagger >= GOOD && self.counting(c, i) {
            self.spill(c, at, i);
        }
        let f = &mut self.foes[i];
        if f.hp <= 0.0 {
            return self.fall(c, at, i, b.by, b.push);
        }
        if f.next_phase(d) {
            let phase = f.phase as u8;
            self.out
                .push((Scope::Near(pos), ServerMsg::Cancel { at, enemy: id }));
            let phase = ServerMsg::Phase {
                at,
                enemy: id,
                kind: d.id,
                phase,
            };
            self.out.push((Scope::Area, phase));
        } else if burst {
            self.crack(c, at, i);
        } else if guard.is_none() && !(armoured && b.stagger < 25.0) {
            // (Armour holds against light blows.)
            let winds = f.act == Act::Windup;
            let firm = winds && d.attack(f.attack).firm;
            let soft = if winds { d.attack(f.attack).soft } else { 1.0 };
            // (Whoever bares himself is not kept on his feet by anybody.)
            if f.shake(d, b.stagger * soft) && !firm && !(steady && soft <= 1.0) {
                self.unbalance(c, at, i, if d.is_boss() { 1.8 } else { 0.8 });
            }
        }
        self.wake(c, group);
    }

    pub(crate) fn unbalance(&mut self, c: &Content, at: u32, i: usize, secs: f32) {
        let f = &mut self.foes[i];
        let secs = secs.max(c.foes[f.def].fall.map_or(0.0, |f| f.secs));
        let conducts = f.conducts(&c.foes[f.def]);
        if matches!(f.act, Act::Windup | Act::Strike) {
            let cancel = ServerMsg::Cancel { at, enemy: f.id };
            self.out.push((Scope::Near(f.pos), cancel));
        }
        f.stagger(secs);
        if conducts {
            self.stops(c, at, i);
        }
    }

    /// Its armour is gone: a good moment for everybody.
    fn crack(&mut self, c: &Content, at: u32, i: usize) {
        let f = &mut self.foes[i];
        f.armour = 0.0;
        self.out
            .push((Scope::Near(f.pos), ServerMsg::Cracked { at, enemy: f.id }));
        let secs = if c.foes[f.def].is_boss() { 3.0 } else { 1.5 };
        self.unbalance(c, at, i, secs);
    }

    /// The nearest one who is gorged that reaches `pos`.
    fn gorged(&self, pos: V2) -> Option<EnemyId> {
        let bound = |f: &&Foe| f.burden == Some(Burden::Gorged) && f.pos.dist(pos) < BOUND;
        self.foes.iter().find(bound).map(|f| f.id)
    }

    /// Its health is gone. For some that is not the end.
    fn fall(&mut self, c: &Content, at: u32, i: usize, by: Option<usize>, push: V2) {
        let f = &mut self.foes[i];
        let d = &c.foes[f.def];
        if let Some(last) = d.last.as_ref().filter(|_| f.dying.is_none()) {
            let Some(k) = d.attacks.iter().position(|a| a.key == *last) else {
                return;
            };
            (f.dying, f.hp, f.from, f.attack) = (Some(by), 1.0, f.pos, k);
            if matches!(d.attacks[k].strike, Strike::Dash { .. }) && push != V2::ZERO {
                // (It rolls the way it was struck.)
                (f.dir, f.face) = (push.unit(), push.angle());
            }
            f.marks.clear();
            f.begin(Act::Windup, d.attacks[k].windup);
            let said = ServerMsg::Telegraph {
                at,
                windup: (d.attacks[k].windup * 1000.0) as u16,
                enemy: f.id,
                kind: d.id,
                attack: k as u8,
                from: f.pos.into(),
                dir: knell_protocol::Angle::new(f.dir.angle()),
                marks: Default::default(),
            };
            self.out.push((Scope::Near(f.pos), said));
            return;
        }
        let candle = crate::content::Stump {
            foe: CANDLE,
            secs: 5.0,
            health: 0.5,
        };
        let bound = f.burden == Some(Burden::Candlebound);
        let stump = d
            .stump
            .or(bound.then_some(candle))
            .filter(|_| !(bound && f.spent));
        let (pos, group, def) = (f.pos, f.group, f.def);
        self.die(c, i, by);
        let Some((s, kind)) =
            stump.and_then(|s| Some((s, c.foes.iter().position(|f| f.id == s.foe)?)))
        else {
            return;
        };
        // (Not in the place of one who is still being buried: with a number of its own.)
        self.add(c, kind, group, pos, (1, false));
        if let Some(new) = self.foes.last_mut() {
            new.becomes = Some((def, s.secs, s.health));
            (new.awake, new.elite, new.spent) = (true, false, true);
        }
    }

    pub(crate) fn die(&mut self, c: &Content, i: usize, by: Option<usize>) {
        let foe = self.foes.remove(i);
        if !c.foes[foe.def].thing {
            self.feed(c, foe.pos);
        }
        let (boss, thing) = (c.foes[foe.def].is_boss(), c.foes[foe.def].thing);
        let (group, id) = (foe.group, foe.id);
        let owner = foe.owner;
        if c.foes[foe.def].counts.is_some() {
            let (at, enemy) = (self.now, id);
            self.out.push((Scope::Area, ServerMsg::Spill { at, enemy }));
        }
        self.dead.push(Death { foe, by });
        self.wake(c, group);
        // Those it has called fall with it, and with a boss everybody.
        let mine = |f: &Foe| boss && f.group == group || f.owner == Some(id) && !f.stays;
        while let Some(j) = self.foes.iter().position(mine) {
            self.die(c, j, None);
        }
        // The last of those that kept somebody from harm.
        if let Some(o) = owner
            && thing
            && !self
                .foes
                .iter()
                .any(|f| f.owner == Some(o) && c.foes[f.def].thing)
            && let Some(k) = self.foes.iter().position(|f| f.id == o)
            && c.foes[self.foes[k].def].warded.is_some()
        {
            self.unbalance(c, self.now, k, 0.0);
        }
    }

    /// Empties a bowl at `pos`: whoever is near is thrown off balance and loses armour.
    /// `crack`: armour it takes; `times`: how much stronger than a Pouring everything else is.
    pub fn ring(&mut self, c: &Content, at: u32, pos: V2, r: Ring, by: Blow) {
        let Ring {
            radius,
            times,
            crack,
        } = r;
        let near = self
            .foes
            .iter()
            .filter(|f| f.pos.dist(pos) < radius + c.foes[f.def].radius);
        let ids: Vec<EnemyId> = near.map(|f| f.id).collect();
        self.blow_away(at, pos, radius);
        let s = crate::breaks::Smash {
            blows: 1,
            dir: V2::ZERO,
            by: by.by,
        };
        self.jolt(c, at, pos, radius * 0.6, s);
        self.startle(c, pos, |s| s.hears);
        // One who is gorged gives it on to all around.
        let bound = |f: &&Foe| ids.contains(&f.id) && f.burden == Some(Burden::Gorged);
        let gorged: Vec<V2> = self.foes.iter().filter(bound).map(|f| f.pos).collect();
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            let falls = !c.foes[f.def].is_boss() && !f.untouchable() && f.awake;
            if falls && gorged.iter().any(|b| b.dist(f.pos) < BOUND + 2.0) {
                self.unbalance(c, at, i, 2.2);
            }
        }
        for id in ids {
            let Some(i) = self.foes.iter().position(|f| f.id == id) else {
                continue;
            };
            let f = &mut self.foes[i];
            if f.act == Act::Hidden && f.awake {
                // Sound goes under the ground, too.
                f.begin(Act::Rise, RISE);
            }
            if f.aloft && c.foes[f.def].aloft {
                // (It hangs on a buoy, too.)
                self.unbalance(c, at, i, crate::crew::DOWN);
                self.foes[i].aloft = false;
                continue;
            }
            if f.untouchable() {
                continue;
            }
            if c.foes[f.def].startles.is_some() {
                continue;
            }
            if self.counting(c, i) {
                self.spill(c, at, i);
            }
            let f = &mut self.foes[i];
            if c.foes[f.def].closes > 0.0 {
                self.die(c, i, None);
                continue;
            }
            if f.conducts(&c.foes[f.def]) {
                self.breaks(c, at, i);
            }
            // (Some may have fallen.)
            let Some(i) = self.foes.iter().position(|f| f.id == id) else {
                continue;
            };
            let f = &mut self.foes[i];
            let boss = c.foes[f.def].is_boss();
            let had = f.armour > 0.0;
            f.armour -= crack;
            if f.act == Act::Posed {
                f.unmask();
            }
            if had && f.armour <= 0.0 {
                self.crack(c, at, i);
            } else if !boss && !had {
                self.unbalance(c, at, i, 1.3 * times.min(1.6));
            }
            let pos = (self.foes[i].pos - pos).unit() * (1.2 * times);
            let blow = Blow {
                damage: by.damage * times,
                stagger: 0.0,
                push: pos,
                ..by
            };
            self.blow(c, at, id, blow);
        }
    }
}

/// The angles of so many shots at once.
pub(crate) fn spread(dir: V2, count: u8, degrees: f32) -> impl Iterator<Item = f32> {
    let n = f32::from(count);
    // (All around: the last is not on top of the first.)
    let gap = if degrees >= 360.0 {
        degrees / n
    } else {
        degrees / (n - 1.0).max(1.0)
    };
    let first = dir.angle() - (gap * (n - 1.0) / 2.0).to_radians();
    (0..count).map(move |k| first + (gap * f32::from(k)).to_radians())
}

/// How a bowl is emptied.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    pub radius: f32,
    pub times: f32,
    pub crack: f32,
}

impl Run {
    /// What the health of an enemy is multiplied with.
    pub fn hp_times(&self, c: &Content, players: usize, boss: bool) -> f32 {
        let more = players.saturating_sub(1) as f32;
        let tier = c.growth.tiers[self.tier].hp;
        let more = 1.0 + more * if boss { BOSSES } else { STURDY };
        c.foe_times(self.level).1 * tier * more * c.areas[self.area].def.sturdy
    }
}
