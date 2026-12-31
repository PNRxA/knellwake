//! The world: players come and go, areas run while somebody is in them.

use std::collections::BTreeMap;
use std::sync::Arc;

use knell_protocol::{
    AreaState, ClientMsg, EnemyId, Gone, HeroAct, List, MAX_PLAYERS, MAX_SNAPSHOT_ENEMIES, No,
    PlayerId, PlayerInfo, PlayerState, Reject, SNAPSHOT_HZ, ServerMsg, Sheet, Snapshot,
};

use crate::content::{Content, FindKind};
use crate::foe::{Foe, Prey};
use crate::geom::{Rng, V2, mix};
use crate::loot;
use crate::run::{Blow, Ring, Run, Scope};
use crate::save::{Save, of_tier};

/// Steps a second.
pub const TICKS: u32 = 30;
/// How kind the world is (`World::set_ease`).
pub const GENTLE: u8 = 0;
pub const NORMAL: u8 = 1;
pub const HARD: u8 = 2;
/// What all damage to players is multiplied with.
pub(crate) const EASES: [f32; 3] = [0.25, 1.0, 1.35];

/// A longer pause than this is not made up for.
const LONGEST: f32 = 0.25;
/// Snapshots hold what is nearer than this; the camera sees some 19 m into the corners.
const SIGHT: f32 = 30.0;
/// Events are told a little farther.
const EARSHOT: f32 = 36.0;
/// Loot and experience for whoever is as near as this.
const SHARE: f32 = 40.0;
/// Everybody has been down for so long: they wake at the last resting place.
pub const WIPE: f32 = 3.0;
/// Nobody travels with an enemy as near as this.
const PEACE: f32 = 13.0;
/// How near one has to be to help a friend up.
const LIFT: f32 = 2.8;

/// Whom a message is for: one bit for each seat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recipient(pub u8);

impl Recipient {
    pub fn one(p: PlayerId) -> Self {
        Self(1u8.checked_shl(u32::from(p.0)).unwrap_or(0))
    }
    pub fn includes(self, p: PlayerId) -> bool {
        self.0 & Self::one(p).0 != 0
    }
}

/// Where somebody was when they left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seat {
    pub id: PlayerId,
    area: u8,
    pos: V2,
    downed: bool,
}

struct Player {
    info: PlayerInfo,
    /// Index into `Content::areas`.
    area: usize,
    state: PlayerState,
    pos: V2,
    last_toll: Option<(u32, V2)>,
    /// For their own drops.
    luck: Rng,
}

pub struct World {
    content: Arc<Content>,
    pub(crate) seed: u64,
    pub(crate) tick: u32,
    /// Of each player who is down: how far they have been helped up, and for how long nobody has.
    lifts: [(f32, f32); MAX_PLAYERS],
    left_over: f32,
    seats: [Option<Player>; MAX_PLAYERS],
    /// By index into `Content::areas`.
    runs: BTreeMap<usize, Run>,
    down_for: BTreeMap<usize, f32>,
    /// Where the first players begin.
    start: usize,
    /// Index into the tiers of the content.
    tier: usize,
    ease: u8,
    /// Waypoints that were open before their area was entered (`Self::open_ways`).
    ways: BTreeMap<usize, u32>,
    /// What has been done of the story (`area/event`), and what was chosen (from 1 on).
    story: BTreeMap<String, u8>,
    /// The same of other tiers, as it is saved.
    stories: BTreeMap<String, u8>,
    /// Groups that were cleared on another day, one bit for each. By tier and area.
    quiet: BTreeMap<(u8, usize), u32>,
    /// So many times as much time for steps where time is counted.
    patience: f32,
    /// Where the first players stand up, if not at the beginning.
    wakes: Option<V2>,
    /// How far the world was when everybody was told.
    told: Vec<AreaState>,
    joined: u64,
    pub(crate) trades: crate::trade::Trades,
    out: Vec<(Recipient, ServerMsg)>,
}

impl World {
    /// The same seed and the same messages make the same world.
    pub fn new(content: Arc<Content>, seed: u64) -> Self {
        Self {
            content,
            seed,
            tick: 0,
            lifts: [(0.0, 0.0); MAX_PLAYERS],
            left_over: 0.0,
            seats: Default::default(),
            runs: BTreeMap::new(),
            down_for: BTreeMap::new(),
            start: 0,
            tier: 0,
            ease: NORMAL,
            ways: BTreeMap::new(),
            story: BTreeMap::new(),
            stories: BTreeMap::new(),
            quiet: BTreeMap::new(),
            patience: 1.0,
            wakes: None,
            told: Vec::new(),
            joined: 0,
            trades: Default::default(),
            out: Vec::new(),
        }
    }

    /// A world that goes on where another one, of which we only have what a client knows, was lost:
    /// for the guest who has lost the connection. Enemies have the ids they had.
    ///
    /// `realm`: what was known of its other areas (`Mirror::realm`), and its tier.
    pub fn go_on(
        content: Arc<Content>,
        seed: u64,
        at: u32,
        area: AreaState,
        snap: &Snapshot,
        (tier, realm): (u8, &[AreaState]),
    ) -> Self {
        let mut w = Self::new(content.clone(), seed);
        w.tick = (u64::from(at) * u64::from(TICKS) / 1000) as u32;
        let index = content.areas.iter().position(|a| a.def.id == area.area);
        let Some(index) = index.filter(|i| content.is_open(*i)) else {
            return w;
        };
        w.start = index;
        w.tier = usize::from(tier).min(content.growth.tiers.len() - 1);
        for s in realm.iter().filter(|s| s.area != area.area) {
            if let Some(i) = content.areas.iter().position(|a| a.def.id == s.area) {
                w.run(i).restore(&content, *s, Vec::new());
            }
        }
        let mut run = Run::new(&content, index, w.tier, mix(&[seed, 77]));
        let def = &content.areas[index].def;
        let mut foes = Vec::new();
        for e in snap.enemies.iter().filter(|_| snap.area == area.area) {
            let Some(kind) = content.foes.iter().position(|f| f.id == e.kind) else {
                continue;
            };
            let pos: V2 = e.pos.into();
            // Whose group it was is not known: the nearest one that is not cleared.
            let thing = content.foes[kind].thing;
            let left = def
                .groups
                .iter()
                .enumerate()
                .filter(|(i, _)| area.cleared >> i & 1 == 0);
            let off = |g: &crate::content::GroupDef| {
                pos.dist(crate::geom::v2(g.zone[0], g.zone[1])) - g.zone[2]
            };
            let near = left.min_by(|a, b| off(a.1).total_cmp(&off(b.1)));
            let Some((group, _)) = near else { continue };
            let group = if thing { crate::place::NOBODY } else { group };
            // (Roots grow again by themselves.)
            if thing && content.foes[kind].speed == 0.0 && content.foes[kind].key == "root" {
                continue;
            }
            let d = &content.foes[kind];
            let hp = run.hp_times(&content, 1, d.is_boss());
            let mut f = Foe::new(e.id, kind, d, group, pos, (hp, e.elite), &mut run.rng);
            f.hp = f.hp_max * f32::from(e.hp) / 255.0;
            f.armour = f.armour_max * f32::from(e.armour) / 126.0;
            if e.lit {
                f.lit = Some(d.tinder.map_or(f32::INFINITY, |t| t.secs));
            }
            f.face = e.face.radians();
            if matches!(
                e.act,
                knell_protocol::Act::Hidden | knell_protocol::Act::Posed
            ) {
                f.begin(e.act, 0.0);
            } else if e.act != knell_protocol::Act::Idle {
                f.wake(&mut run.rng);
            }
            if let Some(b) = area.boss.filter(|b| b.enemy == e.id) {
                f.phase = usize::from(b.phase).min(d.phases.len().saturating_sub(1));
            }
            run.ids = run.ids.max(e.id.0);
            foes.push(f);
        }
        run.restore(&content, area, foes);
        w.runs.insert(index, run);
        w
    }

    pub fn content(&self) -> &Arc<Content> {
        &self.content
    }

    /// World time in ms.
    pub fn now(&self) -> u32 {
        (u64::from(self.tick) * 1000 / u64::from(TICKS)) as u32
    }

    pub fn players(&self) -> impl Iterator<Item = &PlayerInfo> {
        self.seats.iter().flatten().map(|p| &p.info)
    }

    /// Enemies in the area with this id that are alive (for tests and the console).
    pub fn foes(&self, area: u8) -> &[Foe] {
        let index = self.content.areas.iter().position(|a| a.def.id == area);
        index
            .and_then(|i| self.runs.get(&i))
            .map_or(&[], |r| &r.foes)
    }

    // ---- Coming and going ----------------------------------------------------------------------

    /// Somebody comes in. They are answered with `Welcome` and stand beside a friend, or where they
    /// were (`back`). `host`: the world is on their computer.
    pub fn join(
        &mut self,
        sheet: Sheet,
        host: bool,
        back: Option<Seat>,
    ) -> Result<PlayerId, Reject> {
        let empty = |i: &usize| self.seats[*i].is_none();
        let old = back
            .map(|s| usize::from(s.id.0))
            .filter(|i| *i < MAX_PLAYERS && empty(i));
        let Some(seat) = old.or_else(|| (0..MAX_PLAYERS).find(empty)) else {
            return Err(Reject::Full);
        };
        let id = PlayerId(seat as u8);
        let back = back.and_then(|s| {
            let area = self.content.areas.iter().position(|a| a.def.id == s.area)?;
            Some((area, s.pos, s.downed))
        });
        let friend = self
            .seats
            .iter()
            .flatten()
            .min_by_key(|p| (p.info.downed, !p.info.host));
        let friend = friend.map(|p| (p.area, p.pos, false));
        let c = self.content.clone();
        let start = self.start;
        let rest = self
            .runs
            .get(&start)
            .map(|r| r.rest)
            .or(self.wakes)
            .unwrap_or(c.areas[start].def.start);
        let (area, near, downed) = back.or(friend).unwrap_or((start, rest, false));
        self.joined += 1;
        let run = self.run(area);
        let beside = if back.is_some() {
            near
        } else {
            run.rng.around(near, 1.8)
        };
        let pos = c.areas[area]
            .ground
            .free(beside, c.hero.radius + 0.2, run.open);
        // (A friend stands at a wall: not on the other side of it.)
        let through = c.areas[area].ground.clear(near, pos, 0.05, run.open);
        let pos = if through { pos } else { near };
        // (Whoever comes at high water does not begin in it. Whoever was there before goes on.)
        let here = &c.areas[area];
        let pos = if back.is_some() {
            pos
        } else {
            here.waters.ashore(&here.ground, pos, run.open)
        };
        let (state, zones) = (run.state(&c), run.zones.iter().copied().collect());
        let info = PlayerInfo {
            id,
            sheet,
            area: c.areas[area].def.id,
            host,
            downed,
        };
        self.tell(
            id,
            ServerMsg::Welcome {
                you: id,
                at: self.now(),
                pos: pos.into(),
                area: state,
                players: self.players().cloned().collect(),
                zones,
            },
        );
        self.send(self.everybody(None), ServerMsg::Joined(info.clone()));
        let realm = ServerMsg::Realm {
            tier: self.tier as u8,
            ease: self.ease,
            areas: self.realm(),
        };
        self.tell(id, realm);
        if !self.story.is_empty() {
            let story = self.story_msg(&self.story, true);
            self.tell(id, story);
        }
        self.tell_ground(id, area);
        if downed {
            self.tell(id, ServerMsg::Downed { player: id });
        }
        self.seats[seat] = Some(Player {
            info,
            area,
            state: PlayerState {
                pos: pos.into(),
                hp: 1,
                hp_max: 1,
                ..Default::default()
            },
            pos,
            last_toll: None,
            luck: Rng::new(mix(&[self.seed, seat as u64, self.joined])),
        });
        self.crowd_changed(area);
        Ok(id)
    }

    /// Somebody goes. What is returned gets them back to the same place.
    pub fn leave(&mut self, id: PlayerId, why: Gone) -> Option<Seat> {
        self.trade_ends(id, knell_protocol::TradeEnd::Left);
        let p = self.seats.get_mut(usize::from(id.0))?.take()?;
        self.send(self.everybody(None), ServerMsg::Left { player: id, why });
        self.crowd_changed(p.area);
        Some(Seat {
            id,
            area: p.info.area,
            pos: p.pos,
            downed: p.info.downed,
        })
    }

    /// Puts somebody who has just joined where they say they are: for a world that goes on where
    /// another one was lost.
    pub fn stand(&mut self, id: PlayerId, pos: V2) {
        for (to, m) in &mut self.out {
            if let ServerMsg::Welcome { pos: said, .. } = m
                && to.includes(id)
            {
                *said = pos.into();
            }
        }
        if let Some(p) = self
            .seats
            .get_mut(usize::from(id.0))
            .and_then(Option::as_mut)
        {
            (p.pos, p.state.pos) = (pos, pos.into());
        }
    }

    /// All areas somebody has been in.
    fn realm(&self) -> List<AreaState, 64> {
        let mut all: Vec<AreaState> = self.runs.values().map(|r| r.state(&self.content)).collect();
        for (i, ways) in self.ways.iter().filter(|w| !self.runs.contains_key(w.0)) {
            let area = self.content.areas[*i].def.id;
            all.push(AreaState {
                area,
                ways: *ways,
                ..Default::default()
            });
        }
        all.into_iter().collect()
    }

    /// Which tier it is played at (index into `GrowthDef::tiers`).
    pub fn tier(&self) -> u8 {
        self.tier as u8
    }

    /// Gentle, normal or hard, at any time and for everybody here. Nothing begins anew.
    pub fn set_ease(&mut self, ease: u8) {
        if self.ease != ease.min(HARD) {
            self.ease = ease.min(HARD);
            let realm = ServerMsg::Realm {
                tier: self.tier as u8,
                ease: self.ease,
                areas: self.realm(),
            };
            self.send(self.everybody(None), realm);
        }
    }

    pub fn ease(&self) -> u8 {
        self.ease
    }

    /// Everything from the beginning at another tier. For whoever the world belongs to: no message
    /// does this. Open waypoints stay open.
    pub fn set_tier(&mut self, tier: u8) {
        for (i, r) in &self.runs {
            *self.ways.entry(*i).or_default() |= r.ways;
        }
        self.tier = usize::from(tier).min(self.content.growth.tiers.len() - 1);
        self.runs.clear();
        (self.start, self.wakes) = (0, None);
        let stories = self.stories.clone();
        self.open_story(&stories);
        let c = self.content.clone();
        let realm = ServerMsg::Realm {
            tier: self.tier as u8,
            ease: self.ease,
            areas: self.realm(),
        };
        self.send(self.everybody(None), realm);
        let story = self.story_msg(&self.story, true);
        self.send(self.everybody(None), story);
        for i in 0..MAX_PLAYERS {
            let Some(p) = &self.seats[i] else { continue };
            let (id, down) = (p.info.id, p.info.downed);
            self.go(id, 0, self.beside(0, c.areas[0].def.start, i));
            if down {
                self.lift(id, None, |_| true);
            }
        }
    }

    /// The world of whoever has this character: goes on where they were. Before anybody joins.
    pub fn begin(&mut self, save: &Save) {
        self.open_ways(&save.ways);
        self.open_story(&save.story);
        let c = self.content.clone();
        let index = |id: u8| c.areas.iter().position(|a| a.def.id == id);
        for (tier, area, bits) in &save.quiet {
            if let Some(i) = index(*area) {
                self.quiet.insert((*tier, i), *bits);
            }
        }
        // (Whoever was in an act that is not in this release wakes at the last place that is.)
        let open = |a: u8| index(a).is_some_and(|i| c.is_open(i));
        let known = save.ways.iter().filter(|w| open(w.0) && w.1 != 0);
        let last = known.max_by_key(|w| index(w.0));
        let last = last.map(|w| (w.0, w.1.trailing_zeros() as u8));
        if let Some((area, way)) = save.at.filter(|a| open(a.0)).or(save.at.and(last))
            && let Some(i) = index(area)
            && let Some(w) = c.areas[i].def.waypoints.get(usize::from(way))
        {
            (self.start, self.wakes) = (i, Some(w.at));
        }
    }

    /// What has been done of the story in this world, before now. Unknown parts are left out.
    pub fn open_story(&mut self, story: &BTreeMap<String, u8>) {
        self.stories = story.clone();
        let mine = of_tier(story, self.tier as u8);
        let known = mine.into_iter().filter(|(k, _)| self.part(k).is_some());
        self.story = known.collect();
    }

    /// The story as a client knows it: for a world that goes on without its host. After `go_on`.
    pub fn keep_story(&mut self, story: &BTreeMap<(u8, u8), u8>) {
        let c = self.content.clone();
        let name = |(k, v): (&(u8, u8), &u8)| {
            let a = &c.area(k.0)?.def;
            Some((
                format!("{}/{}", a.key, a.events.get(usize::from(k.1))?.key),
                *v,
            ))
        };
        self.story = story.iter().filter_map(name).collect();
        for r in self.runs.values_mut() {
            r.remember(&c, &self.story, 0);
        }
    }

    /// What was broken where the world goes on. After `go_on`.
    pub fn keep_broken(&mut self, broken: crate::breaks::Broken) {
        let (c, start) = (self.content.clone(), self.start);
        self.run(start).wreck(&c, broken);
    }

    pub fn story(&self) -> &BTreeMap<String, u8> {
        &self.story
    }

    /// So many times as much time for steps where time is counted (1: as it is meant).
    pub fn set_patience(&mut self, times: f32) {
        self.patience = if times.is_finite() {
            times.clamp(1.0, 4.0)
        } else {
            1.0
        };
        let p = self.patience;
        self.runs.values_mut().for_each(|r| r.patience = p);
    }

    /// Everything that was cleared here comes back, and events that are not of the story. For
    /// whoever the world belongs to.
    pub fn night(&mut self, area: u8) {
        let Some(i) = self.content.areas.iter().position(|a| a.def.id == area) else {
            return;
        };
        self.quiet.remove(&(self.tier as u8, i));
        if self.seats.iter().flatten().any(|p| p.area == i) {
            return;
        }
        if let Some(r) = self.runs.remove(&i) {
            *self.ways.entry(i).or_default() |= r.ways;
        }
    }

    /// Area id and index of the event of `area/event`.
    fn part(&self, key: &str) -> Option<(u8, u8)> {
        let (area, event) = key.split_once('/')?;
        let a = &self.content.area_by_key(area)?.def;
        Some((a.id, a.event(event)? as u8))
    }

    fn story_msg(&self, some: &BTreeMap<String, u8>, whole: bool) -> ServerMsg {
        let all = some
            .iter()
            .filter_map(|(k, v)| self.part(k).map(|(a, e)| (a, e, *v)));
        ServerMsg::Story {
            whole,
            steps: all.collect(),
        }
    }

    /// A part of the story is done.
    fn goes_on(&mut self, area: usize, event: usize, chosen: u8) {
        let def = &self.content.areas[area].def;
        let key = format!("{}/{}", def.key, def.events[event].key);
        if self.story.contains_key(&key) {
            return;
        }
        self.story.insert(key.clone(), chosen);
        self.stories
            .insert(crate::save::tier_key(self.tier as u8, &key), chosen);
        let m = self.story_msg(&BTreeMap::from([(key, chosen)]), false);
        self.send(self.everybody(None), m);
        let c = self.content.clone();
        for r in self.runs.values_mut() {
            r.remember(&c, &self.story, 0);
        }
    }

    /// Opens waypoints from the beginning: those the player has been at before, on another day.
    /// (area id, one bit for each.)
    pub fn open_ways(&mut self, ways: &[(u8, u32)]) {
        for (area, bits) in ways {
            if let Some(i) = self.content.areas.iter().position(|a| a.def.id == *area) {
                let def = &self.content.areas[i].def;
                let bits = bits & ((1u64 << def.waypoints.len()) - 1) as u32;
                *self.ways.entry(i).or_default() |= bits;
                if let Some(r) = self.runs.get_mut(&i) {
                    r.ways |= bits;
                }
            }
        }
    }

    /// A place near `at` for the player in this seat, so that not all stand in one heap.
    fn beside(&self, area: usize, at: V2, seat: usize) -> V2 {
        let c = &self.content;
        let open = self.runs.get(&area).map_or(0.into(), |r| r.open);
        let off = V2::from_angle(seat as f32 * 2.4) * if seat == 0 { 0.0 } else { 1.3 };
        let g = &c.areas[area].ground;
        let p = g.free(at + off, c.hero.radius + 0.1, open);
        let p = if g.clear(at, p, 0.05, open) { p } else { at };
        c.areas[area].waters.ashore(g, p, open)
    }

    /// Puts a player into another area, or elsewhere in the same one.
    fn go(&mut self, id: PlayerId, to: usize, pos: V2) {
        let c = self.content.clone();
        if !c.is_open(to) {
            return;
        }
        let run = self.run(to);
        let (state, zones) = (run.state(&c), run.zones.iter().copied().collect());
        let area = c.areas[to].def.id;
        let at = self.now();
        let Some(p) = self.seats[usize::from(id.0)].as_mut() else {
            return;
        };
        let from = std::mem::replace(&mut p.area, to);
        (p.info.area, p.pos, p.last_toll) = (area, pos, None);
        p.state.pos = pos.into();
        self.tell(
            id,
            ServerMsg::Enter {
                at,
                pos: pos.into(),
                area: state,
                zones,
            },
        );
        self.tell_ground(id, to);
        if from != to {
            let others = Recipient(self.everybody(None).0 & !Recipient::one(id).0);
            self.send(others, ServerMsg::Moved { player: id, area });
            self.crowd_changed(from);
            self.crowd_changed(to);
        }
    }

    /// For somebody who is new in an area: what burns there and where the ground is torn.
    fn tell_ground(&mut self, id: PlayerId, area: usize) {
        let at = self.now();
        let Some(run) = self.runs.get(&area) else {
            return;
        };
        let mut since: BTreeMap<u32, Vec<u16>> = BTreeMap::new();
        for (c, t) in &run.fires.burning {
            since.entry(*t).or_default().push(*c);
        }
        // (Unless the water goes by the clock alone.)
        let mut all: Vec<_> = (run.shift != 0.0)
            .then(|| run.tide_msg())
            .into_iter()
            .collect();
        all.extend(run.clouds.iter().map(|d| ServerMsg::Cloud(d.cloud.into())));
        all.extend(
            run.nets
                .iter()
                .map(|(a, b)| ServerMsg::Net { a: *a, b: *b }),
        );
        all.extend(run.events.iter().enumerate().map(|(i, e)| e.msg(i)));
        if run.found != 0 {
            let done = (0..128u8).filter(|i| run.found >> i & 1 == 1).collect();
            all.push(ServerMsg::Found { by: None, done });
        }
        all.extend(run.rubble_msg());
        for (at, cells) in since {
            for some in cells.chunks(96) {
                all.push(ServerMsg::Fire {
                    at,
                    cells: some.iter().copied().collect(),
                });
            }
        }
        for (from, to, half) in &run.furrows {
            let width = (half * 32.0) as u8;
            all.push(ServerMsg::Furrow {
                at,
                from: (*from).into(),
                to: (*to).into(),
                width,
            });
        }
        if let Some(g) = run.gust {
            let dir = knell_protocol::Angle::new(g.dir.angle());
            all.push(ServerMsg::Gust {
                at: g.at,
                hazard: g.hazard as u8,
                dir,
            });
        }
        for m in all {
            self.tell(id, m);
        }
    }

    /// Whether this player can leave just now: nobody is after them.
    fn at_peace(&self, id: PlayerId) -> Result<(), No> {
        let p = self.seats[usize::from(id.0)].as_ref().ok_or(No::Unable)?;
        if p.info.downed {
            return Err(No::Unable);
        }
        let foes = self.runs.get(&p.area).map_or(&[][..], |r| &r.foes);
        let near = |f: &Foe| f.awake && f.pos.dist(p.pos) < PEACE;
        if foes.iter().any(near) {
            Err(No::Fighting)
        } else {
            Ok(())
        }
    }

    fn travel(&mut self, id: PlayerId, area: u8, way: u8) -> Result<(), No> {
        self.at_peace(id)?;
        let to = self
            .content
            .areas
            .iter()
            .position(|a| a.def.id == area)
            .filter(|i| self.content.is_open(*i))
            .ok_or(No::Unknown)?;
        let def = self.content.areas[to].def.waypoints.get(usize::from(way));
        let place = def.ok_or(No::Unknown)?.at;
        let known = self.runs.get(&to).map_or(0, |r| r.ways) | self.ways.get(&to).unwrap_or(&0);
        if known >> way & 1 == 0 {
            return Err(No::Unknown);
        }
        self.go(id, to, self.beside(to, place, usize::from(id.0)));
        Ok(())
    }

    fn follow(&mut self, id: PlayerId, friend: PlayerId) -> Result<(), No> {
        self.at_peace(id)?;
        let f = self
            .seats
            .get(usize::from(friend.0))
            .and_then(Option::as_ref);
        let f = f.filter(|f| f.info.id != id).ok_or(No::Unable)?;
        let (area, pos) = (f.area, f.pos);
        self.go(id, area, self.beside(area, pos, usize::from(id.0)));
        Ok(())
    }

    /// Tells everybody how far the world is, if that has changed.
    fn tell_realm(&mut self) {
        // (Bosses awake are the business of their area.)
        let all = self.realm().into_vec().into_iter();
        let all: Vec<_> = all.map(|a| AreaState { boss: None, ..a }).collect();
        if all != self.told {
            self.told.clone_from(&all);
            let areas = all.into_iter().collect();
            let realm = ServerMsg::Realm {
                tier: self.tier as u8,
                ease: self.ease,
                areas,
            };
            self.send(self.everybody(None), realm);
        }
    }

    fn run(&mut self, area: usize) -> &mut Run {
        let seed = mix(&[self.seed, area as u64, self.tier as u64]);
        let (c, tier) = (&self.content, self.tier);
        let ways = self.ways.get(&area).copied().unwrap_or(0);
        let quiet = self.quiet.get(&(tier as u8, area)).copied().unwrap_or(0);
        let (story, patience) = (&self.story, self.patience);
        self.runs.entry(area).or_insert_with(|| {
            let mut run = Run::new(c, area, tier, seed);
            run.ways = ways;
            run.patience = patience;
            run.remember(c, story, quiet);
            run
        })
    }

    fn crowd_changed(&mut self, area: usize) {
        let n = self
            .seats
            .iter()
            .flatten()
            .filter(|p| p.area == area)
            .count();
        if let Some(run) = self.runs.get_mut(&area)
            && n > 0
        {
            run.rescale(&self.content, n);
        }
    }

    // ---- Messages ------------------------------------------------------------------------------

    /// Everybody, or everybody in one area.
    fn everybody(&self, area: Option<usize>) -> Recipient {
        self.those(|p| area.is_none_or(|a| p.area == a))
    }

    fn those(&self, f: impl Fn(&Player) -> bool) -> Recipient {
        let bits = self.seats.iter().flatten().filter(|p| f(p));
        Recipient(bits.fold(0, |b, p| b | Recipient::one(p.info.id).0))
    }

    fn near(&self, area: usize, at: V2) -> Recipient {
        self.those(|p| p.area == area && p.pos.dist(at) < EARSHOT)
    }

    fn send(&mut self, to: Recipient, m: ServerMsg) {
        if to.0 != 0 {
            self.out.push((to, m));
        }
    }

    pub(crate) fn tell(&mut self, to: PlayerId, m: ServerMsg) {
        self.send(Recipient::one(to), m);
    }

    /// What has to be told, in order. Snapshots are among it.
    pub fn drain(&mut self) -> Vec<(Recipient, ServerMsg)> {
        std::mem::take(&mut self.out)
    }

    /// A message of a player who is in. Nothing in it is taken on trust that could break the world.
    pub fn handle(&mut self, id: PlayerId, msg: ClientMsg) {
        let seat = usize::from(id.0);
        if self.seats.get(seat).is_some_and(Option::is_some) && self.trade(id, &msg) {
            return;
        }
        let at = self.now();
        let content = self.content.clone();
        let c = &*content;
        let Some(p) = self.seats.get_mut(seat).and_then(Option::as_mut) else {
            return;
        };
        let area = p.area;
        let here = p.pos;
        let others = |w: &Self| Recipient(w.near(area, here).0 & !Recipient::one(id).0);
        match msg {
            // (The way in is the server's business.)
            ClientMsg::Tied { enemy, on } => {
                if let Some(run) = self.runs.get_mut(&area) {
                    run.tie(c, seat, enemy, on);
                }
                self.collect(area);
            }
            ClientMsg::Smash {
                area: there,
                thing,
                blows,
                dir,
            } => {
                let s = crate::breaks::Smash {
                    blows: blows.min(2),
                    dir: dir.into(),
                    by: Some(seat),
                };
                if there == c.areas[area].def.id
                    && let Some(run) = self.runs.get_mut(&area)
                    && run.within_reach(c, thing, here)
                {
                    run.smash(c, at, thing, s);
                }
                self.collect(area);
            }
            ClientMsg::Tithe { enemy } => {
                if let Some(run) = self.runs.get_mut(&area) {
                    run.tithe(c, enemy);
                }
                self.collect(area);
            }
            // (Trades: `trade.rs`.)
            ClientMsg::Hello { .. } | ClientMsg::Leave => {}
            ClientMsg::TradeAsk { .. }
            | ClientMsg::TradeAnswer { .. }
            | ClientMsg::TradeOffer { .. }
            | ClientMsg::TradeConfirm { .. }
            | ClientMsg::TradeStop
            | ClientMsg::TradeHeld(_)
            | ClientMsg::TradeCannot(_)
            | ClientMsg::TradeLogged(_)
            | ClientMsg::Deals { .. }
            | ClientMsg::TradeWas { .. } => {}
            ClientMsg::State(s) => {
                p.state = s;
                p.pos = s.pos.into();
            }
            ClientMsg::Hit {
                enemy,
                source: _,
                damage,
                stagger,
                crit,
                dir,
                push,
            } => {
                let blow = Blow {
                    damage: f32::from(damage),
                    stagger: f32::from(stagger),
                    crit,
                    push: V2::from(dir) * (f32::from(push) / 8.0).max(0.01),
                    by: Some(seat),
                };
                if let Some(run) = self.runs.get_mut(&area) {
                    run.blow(c, at, enemy, blow);
                }
                self.collect(area);
            }
            ClientMsg::Cast { source, pos, aim } => {
                self.send(
                    others(self),
                    ServerMsg::Cast {
                        at,
                        by: id,
                        source,
                        pos,
                        aim,
                    },
                );
            }
            ClientMsg::Drink => self.send(others(self), ServerMsg::Drink { by: id }),
            ClientMsg::Choose { event, option } => {
                // (Whoever the world belongs to; if nobody does, anybody.)
                let hosted = self.players().any(|p| p.host);
                let may = self.seats[seat]
                    .as_ref()
                    .is_some_and(|p| !p.info.downed && (p.info.host || !hosted));
                if may && let Some(run) = self.runs.get_mut(&area) {
                    run.choose(&c.areas[area], usize::from(event), option, here);
                }
                self.collect(area);
            }
            ClientMsg::Hurt { amount } => {
                if let Some(run) = self.runs.get_mut(&area) {
                    run.hurt(seat);
                }
                self.send(others(self), ServerMsg::Hurt { player: id, amount });
            }
            ClientMsg::Toll {
                pos,
                radius,
                damage,
                crack,
                small,
            } => {
                let r = Ring {
                    radius: f32::from(radius) / 8.0,
                    times: 1.0,
                    crack: f32::from(crack),
                };
                self.toll(id, area, pos.into(), r, f32::from(damage), small);
            }
            ClientMsg::Spark { pos } => {
                if let Some(run) = self.runs.get_mut(&area) {
                    run.ignite(&c.areas[area], at, pos.into(), 1.0);
                    run.spark(pos.into());
                    run.kindle(c, at, pos.into(), 1.0);
                }
                self.collect(area);
            }
            ClientMsg::Travel { area, way } => {
                if let Err(no) = self.travel(id, area, way) {
                    self.tell(id, ServerMsg::No(no));
                }
            }
            ClientMsg::Follow { friend } => {
                if let Err(no) = self.follow(id, friend) {
                    self.tell(id, ServerMsg::No(no));
                }
            }
            ClientMsg::Downed => {
                if !std::mem::replace(&mut p.info.downed, true) {
                    self.send(self.everybody(Some(area)), ServerMsg::Downed { player: id });
                    self.trade_ends(id, knell_protocol::TradeEnd::Down);
                }
            }
            ClientMsg::Sheet(sheet) => {
                p.info.sheet = sheet.clone();
                let to = Recipient(self.everybody(None).0 & !Recipient::one(id).0);
                self.send(to, ServerMsg::Sheet { player: id, sheet });
            }
            ClientMsg::Exit { exit } => self.exit(id, usize::from(exit)),
            ClientMsg::Chat(text) => {
                if !text.is_empty() {
                    self.send(self.everybody(None), ServerMsg::Chat { from: id, text });
                }
            }
            ClientMsg::Ping { pos, kind } => {
                self.send(
                    self.everybody(Some(area)),
                    ServerMsg::Ping {
                        from: id,
                        pos,
                        kind,
                    },
                );
            }
        }
    }

    /// Whoever kneels beside somebody helps them up, the more the quicker. What a blow interrupts is
    /// not lost at once.
    fn help_up(&mut self, dt: f32) {
        let h = self.content.clone();
        let h = &h.hero;
        // Whom each of them helps: the nearest.
        let mut helps: [Vec<PlayerId>; MAX_PLAYERS] = Default::default();
        for p in self.seats.iter().flatten().filter(|p| !p.info.downed) {
            if p.state.act != HeroAct::Help {
                continue;
            }
            let near = self.seats.iter().enumerate();
            let near = near.filter_map(|(i, f)| Some((i, f.as_ref()?)));
            let near = near.filter(|(_, f)| f.info.downed && f.area == p.area);
            let near = near.map(|(i, f)| (i, f.pos.dist(p.pos)));
            let near = near.min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, _)) = near.filter(|n| n.1 < LIFT) {
                helps[i].push(p.info.id);
            }
        }
        for (i, by) in helps.iter().enumerate() {
            let Some(p) = &self.seats[i] else { continue };
            let (id, area, down) = (p.info.id, p.area, p.info.downed);
            let (part, idle) = &mut self.lifts[i];
            let was = *part;
            if !down {
                (*part, *idle) = (0.0, 0.0);
            } else if let Some(times) = by.len().checked_sub(1).map(|n| h.lift_many[n.min(2)]) {
                *part += times * dt / h.lift;
                *idle = 0.0;
            } else {
                *idle += dt;
                if *idle > h.lift_grace {
                    *part = (*part - dt / h.lift).max(0.0);
                }
            }
            let part = *part;
            if part >= 1.0 {
                self.lift(id, by.first().copied(), |_| true);
            } else if down && part != was && (self.tick.is_multiple_of(3) || part == 0.0) {
                let part = (part * 255.0) as u8;
                let to = self.everybody(Some(area));
                self.send(to, ServerMsg::Lifting { player: id, part });
            }
        }
    }

    fn lift(&mut self, id: PlayerId, by: Option<PlayerId>, ok: impl Fn(&Player) -> bool) {
        let Some(p) = self
            .seats
            .get_mut(usize::from(id.0))
            .and_then(Option::as_mut)
        else {
            return;
        };
        if p.info.downed && ok(p) {
            p.info.downed = false;
            let area = p.area;
            self.send(
                self.everybody(Some(area)),
                ServerMsg::Lifted { player: id, by },
            );
        }
    }

    fn toll(&mut self, id: PlayerId, area: usize, pos: V2, r: Ring, damage: f32, small: bool) {
        let content = self.content.clone();
        let (at, t) = (self.now(), &content.hero.toll);
        let seat = usize::from(id.0);
        let since = |then: u32| at.saturating_sub(then) as f32 / 1000.0;
        let answers = self
            .seats
            .iter()
            .flatten()
            .filter(|_| !small)
            .find_map(|p| {
                let (then, there) = p.last_toll.filter(|_| p.info.id != id && p.area == area)?;
                let both = since(then) <= t.peal_secs && there.dist(pos) <= t.peal_apart;
                both.then_some((p.info.id, there))
            });
        let Some(p) = self.seats[seat].as_mut().filter(|p| !p.info.downed) else {
            return;
        };
        // (One toll makes one peal.)
        if !small {
            p.last_toll = answers.is_none().then_some((at, pos));
        }
        let blow = Blow {
            damage,
            stagger: 0.0,
            crit: false,
            push: V2::ZERO,
            by: Some(seat),
        };
        self.send(
            self.near(area, pos),
            ServerMsg::Toll {
                at,
                by: id,
                pos: pos.into(),
            },
        );
        let Some((with, other)) = answers else {
            let run = self.run(area);
            run.ring(&content, at, pos, r, blow);
            if !small {
                run.rung(&content.areas[area], pos, false);
            }
            return self.collect(area);
        };
        if let Some(q) = self.seats[usize::from(with.0)].as_mut() {
            q.last_toll = None;
        }
        let peal = ServerMsg::Peal {
            at,
            by: id,
            with,
            pos: pos.into(),
            other: other.into(),
        };
        self.send(self.everybody(Some(area)), peal);
        // One ring that holds both.
        let (middle, radius) = (
            (pos + other) * 0.5,
            t.peal_radius.max(r.radius) + pos.dist(other) * 0.5,
        );
        let peal = Ring {
            radius,
            times: t.peal_times,
            crack: r.crack * t.peal_times,
        };
        let run = self.run(area);
        run.ring(&content, at, middle, peal, blow);
        for at in [pos, other] {
            run.rung(&content.areas[area], at, true);
        }
        self.collect(area);
        for friend in (0..MAX_PLAYERS as u8).map(PlayerId) {
            self.lift(friend, Some(id), |f| {
                f.area == area && f.pos.dist(middle) < radius
            });
        }
    }

    /// Whoever asks is led on, or hears that they are not.
    fn exit(&mut self, id: PlayerId, exit: usize) {
        if !self.leads_on(id, exit) {
            self.tell(id, ServerMsg::No(knell_protocol::No::Unable));
        }
    }

    fn leads_on(&mut self, id: PlayerId, exit: usize) -> bool {
        let c = self.content.clone();
        let Some(p) = self.seats[usize::from(id.0)]
            .as_ref()
            .filter(|p| !p.info.downed)
        else {
            return false;
        };
        let (from, pos) = (p.area, p.pos);
        let Some(e) = c.areas[from].def.exits.get(exit) else {
            return false;
        };
        let to = c.leads(&e.to).map(|a| a.def.id);
        let Some(to) = c.areas.iter().position(|a| Some(a.def.id) == to) else {
            return false;
        };
        if !e.near(pos, 1.5) || !e.after.iter().all(|k| self.run(from).cleared(k, &c)) {
            return false;
        }
        self.go(id, to, e.arrive);
        true
    }

    /// Player `seat` has found something. What is in it is for everybody near.
    fn found(&mut self, area: usize, i: usize, seat: usize) {
        let c = self.content.clone();
        let f = &c.areas[area].def.finds[i];
        let level = self.runs.get(&area).map_or(1, |r| r.level);
        let luck = c.growth.tiers[self.tier].luck;
        let m = ServerMsg::Found {
            by: Some(PlayerId(seat as u8)),
            done: [i as u8].into_iter().collect(),
        };
        self.send(self.everybody(Some(area)), m);
        // How sure a thing is, and how much gold.
        let (things, gold) = match f.kind {
            FindKind::Chest => (1.5, 14.0),
            FindKind::Pot => (0.04, 1.6),
            FindKind::Gold => (0.0, 7.0),
            FindKind::Shrine | FindKind::Note => return,
        };
        let mut all = Vec::new();
        for p in self.seats.iter_mut().flatten().filter(|p| p.area == area) {
            if p.pos.dist(f.at) > SHARE {
                continue;
            }
            let id = p.info.id;
            let amount = (gold * p.luck.range(0.6, 1.4) * f32::from(level).sqrt()).round() as u16;
            let pos = p.luck.around(f.at, 0.9).into();
            if f.kind != FindKind::Pot || p.luck.unit() < 0.4 {
                all.push((id, ServerMsg::Gold { pos, amount }));
            }
            for item in loot::drops(&c.loot, (things, luck), level, &mut p.luck) {
                let pos = p.luck.around(f.at, 1.2).into();
                all.push((
                    id,
                    ServerMsg::Loot {
                        pos,
                        item,
                        gift: false,
                    },
                ));
            }
        }
        for (to, m) in all {
            self.tell(to, m);
        }
    }

    /// A thing is broken: what was in it, for each who is here their own.
    fn spills(&mut self, area: usize, thing: u8) {
        let c = self.content.clone();
        let place = &c.areas[area];
        let Some(def) = c.breaks_as(place, thing).filter(|d| d.holds > 0.0) else {
            return;
        };
        let at = place.things[usize::from(thing)].body.middle();
        let level = self.runs.get(&area).map_or(1, |r| r.level);
        let (b, luck) = (&c.breaks, c.growth.tiers[self.tier].luck);
        let mut all = Vec::new();
        for p in self.seats.iter_mut().flatten().filter(|p| p.area == area) {
            let id = p.info.id;
            if p.luck.unit() < b.gold.chance * def.holds {
                let amount = b.gold.amount * p.luck.range(0.6, 1.4) * f32::from(level).sqrt();
                let (pos, amount) = (at.into(), amount.round().max(1.0) as u16);
                all.push((id, ServerMsg::Gold { pos, amount }));
            }
            if p.luck.unit() < b.broth.chance * def.holds {
                let part = p.luck.range(b.broth.part[0], b.broth.part[1]);
                let (pos, part) = (at.into(), (part * 255.0).round() as u8);
                all.push((id, ServerMsg::Broth { pos, part }));
            }
            let much = (b.thing * def.holds, luck);
            for item in loot::drops(&c.loot, much, level, &mut p.luck) {
                let (pos, gift) = (p.luck.around(at, 0.8).into(), false);
                all.push((id, ServerMsg::Loot { pos, item, gift }));
            }
        }
        for (to, m) in all {
            self.tell(to, m);
        }
    }

    /// Passes on what has happened in an area, and shares out what the dead leave.
    fn collect(&mut self, area: usize) {
        let Some(run) = self.runs.get_mut(&area) else {
            return;
        };
        let (out, dead) = (std::mem::take(&mut run.out), std::mem::take(&mut run.dead));
        let won = std::mem::take(&mut run.won);
        let chosen = std::mem::take(&mut run.chosen);
        let shoved = std::mem::take(&mut run.shoved);
        let gifts = std::mem::take(&mut run.gifts);
        let spilled = std::mem::take(&mut run.rubble.spilled);
        for (scope, m) in out {
            let to = match scope {
                Scope::Near(at) => self.near(area, at),
                Scope::Area => self.everybody(Some(area)),
            };
            self.send(to, m);
        }
        let c = self.content.clone();
        let at = self.now();
        let level = self.runs.get(&area).map_or(1, |r| r.level);
        let tier = &c.growth.tiers[self.tier];
        for (seat, pos) in shoved {
            let Some(p) = self.seats[seat].as_mut() else {
                continue;
            };
            (p.pos, p.state.pos) = (pos, pos.into());
            let id = p.info.id;
            self.tell(id, ServerMsg::Shoved { pos: pos.into() });
        }
        for (i, seat) in gifts {
            self.found(area, i, seat);
        }
        for thing in spilled {
            self.spills(area, thing);
        }
        for (i, option) in chosen {
            self.goes_on(area, i, option + 1);
        }
        for i in won {
            let e = &c.areas[area].def.events[i];
            if e.story {
                self.goes_on(area, i, 0);
            }
            let mut gifts = Vec::new();
            for p in self.seats.iter_mut().flatten().filter(|p| p.area == area) {
                let place = e
                    .points
                    .iter()
                    .min_by(|a, b| a.dist(p.pos).total_cmp(&b.dist(p.pos)));
                let Some(place) = place.filter(|q| q.dist(p.pos) < SHARE) else {
                    continue;
                };
                let amount = (f32::from(e.gold) * f32::from(level).sqrt()) as u16;
                let pos = p.luck.around(*place, 1.0).into();
                gifts.push((p.info.id, ServerMsg::Gold { pos, amount }));
                for item in loot::drops(&c.loot, (e.loot, tier.luck), level, &mut p.luck) {
                    let pos = p.luck.around(*place, 1.5).into();
                    gifts.push((
                        p.info.id,
                        ServerMsg::Loot {
                            pos,
                            item,
                            gift: true,
                        },
                    ));
                }
                let sure = e.gives.and_then(|slot| {
                    loot::roll_for(&c.loot, level, (1, tier.luck), Some(slot), &mut p.luck)
                });
                if let Some(item) = sure {
                    let pos = p.luck.around(*place, 1.5).into();
                    gifts.push((
                        p.info.id,
                        ServerMsg::Loot {
                            pos,
                            item,
                            gift: true,
                        },
                    ));
                }
            }
            for (to, m) in gifts {
                self.tell(to, m);
            }
        }
        for d in dead {
            let def = &c.foes[d.foe.def];
            let size = if d.foe.elite { 2.5 } else { 1.0 };
            let size = if d.foe.spent { 0.0 } else { size * d.foe.worth };
            let xp = def.xp * size * crate::content::level_times(level) * tier.xp;
            // The last boss there is: the next tier is open.
            let last = c.areas[area].def.exits.iter().all(|e| {
                let to = c.leads(&e.to);
                to.is_none_or(|t| t.def.level < c.areas[area].def.level)
            });
            if def.is_boss() && last && self.tier + 1 < c.growth.tiers.len() {
                let open = ServerMsg::TierOpen {
                    tier: self.tier as u8 + 1,
                };
                self.send(self.everybody(None), open);
            }
            let mut drops = Vec::new();
            for p in self.seats.iter_mut().flatten().filter(|p| p.area == area) {
                let near = p.pos.dist(d.foe.pos) < SHARE;
                // (By the level of each: nobody gets far ahead by clearing everything, or by helping
                // a friend.)
                let long = c
                    .long()
                    .then(|| c.hero.xp.long.part(p.info.sheet.level, level));
                let part = long.unwrap_or(1.0);
                drops.push((
                    p.info.id,
                    ServerMsg::Death {
                        at,
                        enemy: d.foe.id,
                        kind: def.id,
                        pos: d.foe.pos.into(),
                        by: d.by.map(|b| PlayerId(b as u8)),
                        xp: if near { (xp * part).round() as u16 } else { 0 },
                    },
                ));
                if near {
                    let gold =
                        def.xp * size * c.growth.prices.gold_per_xp * f32::from(level).sqrt();
                    let amount = (gold * p.luck.range(0.6, 1.4)).round() as u16;
                    if amount > 0 && p.luck.unit() < 0.5 || def.is_boss() {
                        let pos = p.luck.around(d.foe.pos, 0.8).into();
                        drops.push((
                            p.info.id,
                            ServerMsg::Gold {
                                pos,
                                amount: amount * 2,
                            },
                        ));
                    }
                    let luck = (def.loot * size, tier.luck);
                    for item in loot::drops(&c.loot, luck, level, &mut p.luck) {
                        let pos = p.luck.around(d.foe.pos, 1.0).into();
                        drops.push((
                            p.info.id,
                            ServerMsg::Loot {
                                pos,
                                item,
                                gift: false,
                            },
                        ));
                    }
                    let relic = def
                        .relic
                        .then(|| loot::roll(&c.loot, level, (loot::RELIC, 1.0), &mut p.luck));
                    if let Some(item) = relic.flatten() {
                        let pos = p.luck.around(d.foe.pos, 1.0).into();
                        drops.push((
                            p.info.id,
                            ServerMsg::Loot {
                                pos,
                                item,
                                gift: false,
                            },
                        ));
                    }
                }
            }
            for (to, m) in drops {
                self.tell(to, m);
            }
        }
    }

    // ---- Time ----------------------------------------------------------------------------------

    /// Lets `dt` seconds pass, in steps of 1/30 s. Not calling it is a pause.
    pub fn step(&mut self, dt: f32) {
        if dt.is_finite() && dt > 0.0 {
            self.left_over += dt.min(LONGEST);
        }
        let one = 1.0 / TICKS as f32;
        // (A little early: 1/60 s twice is one step, whatever the rounding.)
        while self.left_over > one - 1e-4 {
            self.left_over -= one;
            self.one_step(one);
        }
    }

    fn one_step(&mut self, dt: f32) {
        self.tick += 1;
        let c = self.content.clone();
        let at = self.now();
        let areas: Vec<usize> = self.runs.keys().copied().collect();
        for area in areas {
            let mut prey = [None; MAX_PLAYERS];
            let mut here = Vec::new();
            for (i, p) in self.seats.iter().enumerate() {
                let Some(p) = p.as_ref().filter(|p| p.area == area) else {
                    continue;
                };
                here.push(p.pos);
                if !p.info.downed {
                    let v = p.state.vel;
                    let act = p.state.act as u8;
                    let swings = (HeroAct::Swing1 as u8..=HeroAct::Skill4 as u8).contains(&act);
                    prey[i] = Some(Prey {
                        vel: crate::geom::v2(f32::from(v[0]) / 8.0, f32::from(v[1]) / 8.0),
                        strikes: swings && p.state.since < 14,
                        rolls: p.state.act == HeroAct::Dodge,
                        pos: p.pos,
                        face: p.state.face.radians(),
                    });
                }
            }
            if here.is_empty() {
                continue;
            }
            if let Some(run) = self.runs.get_mut(&area) {
                run.step(&c, at, dt, &here, &prey);
            }
            self.collect(area);
            let down = self.down_for.entry(area).or_default();
            *down = if prey.iter().any(Option::is_some) {
                0.0
            } else {
                *down + dt
            };
            if *down > WIPE {
                *down = 0.0;
                self.wake(area);
            }
        }
        self.help_up(dt);
        self.trades_step();
        if self.tick.is_multiple_of(TICKS / 2) {
            self.tell_realm();
        }
        if self.tick.is_multiple_of(TICKS / SNAPSHOT_HZ) {
            self.snapshots();
        }
    }

    fn wake(&mut self, area: usize) {
        let c = self.content.clone();
        let at = self.now();
        let run = self.run(area);
        run.reset(&c);
        let (rest, open) = (run.rest, run.open);
        for i in 0..MAX_PLAYERS {
            let Some(p) = self.seats[i].as_mut().filter(|p| p.area == area) else {
                continue;
            };
            // (Around the place, not in one heap.)
            let off = V2::from_angle(i as f32 * 2.4) * if i == 0 { 0.0 } else { 1.3 };
            let pos = c.areas[area]
                .ground
                .free(rest + off, c.hero.radius + 0.1, open);
            let here = &c.areas[area];
            let pos = here.waters.ashore(&here.ground, pos, open);
            (p.pos, p.state.pos, p.info.downed) = (pos, pos.into(), false);
            let id = p.info.id;
            self.tell(
                id,
                ServerMsg::Wake {
                    at,
                    pos: pos.into(),
                },
            );
            let others = Recipient(self.everybody(Some(area)).0 & !Recipient::one(id).0);
            self.send(
                others,
                ServerMsg::Lifted {
                    player: id,
                    by: None,
                },
            );
        }
    }

    fn snapshots(&mut self) {
        let at = self.now();
        for i in 0..MAX_PLAYERS {
            let Some(me) = &self.seats[i] else { continue };
            let Some(run) = self.runs.get(&me.area) else {
                continue;
            };
            let mut near: Vec<(f32, &Foe)> = run
                .foes
                .iter()
                .map(|f| (f.pos.dist(me.pos), f))
                .filter(|f| f.0 < SIGHT)
                .collect();
            if near.len() > MAX_SNAPSHOT_ENEMIES {
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
            let others = self.seats.iter().flatten();
            let others = others.filter(|p| p.area == me.area && p.info.id != me.info.id);
            let snap = Snapshot {
                at,
                area: me.info.area,
                players: others.map(|p| (p.info.id, p.state)).collect(),
                enemies: near
                    .iter()
                    .map(|(_, f)| f.snap(&self.content.foes[f.def]))
                    .collect(),
            };
            let to = me.info.id;
            self.tell(to, ServerMsg::Snapshot(snap));
        }
    }

    /// For tests and tools: gives an enemy a burden.
    pub fn burden(&mut self, area: u8, id: EnemyId, b: crate::content::Burden) {
        let index = self.content.areas.iter().position(|a| a.def.id == area);
        let foes = index
            .and_then(|i| self.runs.get_mut(&i))
            .map(|r| &mut r.foes);
        if let Some(f) = foes.and_then(|f| f.iter_mut().find(|f| f.id == id)) {
            (f.burden, f.elite) = (Some(b), true);
        }
    }

    /// For tests and tools: puts an enemy into the area, awake.
    pub fn put(&mut self, area: u8, kind: &str, pos: V2) -> Option<EnemyId> {
        let c = self.content.clone();
        let index = c.areas.iter().position(|a| a.def.id == area)?;
        let def = c.foe_index(kind)?;
        self.run(index);
        let run = self.runs.get_mut(&index)?;
        // (To the last group, so that others are not kept from being cleared.)
        let thing = c.foes[def].thing;
        let last = c.areas[index].def.groups.len().saturating_sub(1);
        let group = if thing { crate::place::NOBODY } else { last };
        run.add(&c, def, group, pos, (1, false));
        let f = run.foes.last_mut()?;
        f.wake(&mut run.rng);
        Some(f.id)
    }
}
