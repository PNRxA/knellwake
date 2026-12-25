//! The world: players come and go, areas run while somebody is in them.

use std::collections::BTreeMap;
use std::sync::Arc;

use knell_protocol::{
    AreaState, ClientMsg, EnemyId, Gone, MAX_PLAYERS, MAX_SNAPSHOT_ENEMIES, PlayerId, PlayerInfo,
    PlayerState, Reject, SNAPSHOT_HZ, ServerMsg, Sheet, Snapshot,
};

use crate::content::Content;
use crate::foe::{Foe, Prey};
use crate::geom::{Rng, V2, mix};
use crate::loot;
use crate::run::{Blow, Run, Scope};

/// Steps a second.
pub const TICKS: u32 = 30;
/// A longer pause than this is not made up for.
const LONGEST: f32 = 0.25;
/// Snapshots hold what is nearer than this; the camera sees some 14 m.
const SIGHT: f32 = 30.0;
/// Events are told a little farther.
const EARSHOT: f32 = 36.0;
/// Loot and experience for whoever is as near as this.
const SHARE: f32 = 40.0;
/// Everybody has been down for so long: they wake at the last resting place.
pub const WIPE: f32 = 3.0;
/// How near one has to be to help a friend up.
const LIFT: f32 = 3.5;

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
    seed: u64,
    tick: u32,
    left_over: f32,
    seats: [Option<Player>; MAX_PLAYERS],
    /// By index into `Content::areas`.
    runs: BTreeMap<usize, Run>,
    down_for: BTreeMap<usize, f32>,
    ids: u16,
    /// Where the first players begin.
    start: usize,
    joined: u64,
    out: Vec<(Recipient, ServerMsg)>,
}

impl World {
    /// The same seed and the same messages make the same world.
    pub fn new(content: Arc<Content>, seed: u64) -> Self {
        Self {
            content,
            seed,
            tick: 0,
            left_over: 0.0,
            seats: Default::default(),
            runs: BTreeMap::new(),
            down_for: BTreeMap::new(),
            ids: 0,
            start: 0,
            joined: 0,
            out: Vec::new(),
        }
    }

    /// A world that goes on where another one, of which we only have what a client knows, was lost:
    /// for the guest who has lost the connection. Enemies have the ids they had.
    pub fn go_on(
        content: Arc<Content>,
        seed: u64,
        at: u32,
        area: AreaState,
        snap: &Snapshot,
    ) -> Self {
        let mut w = Self::new(content.clone(), seed);
        w.tick = (u64::from(at) * u64::from(TICKS) / 1000) as u32;
        let Some(index) = content.areas.iter().position(|a| a.def.id == area.area) else {
            return w;
        };
        w.start = index;
        let mut run = Run::new(&content, index, mix(&[seed, 77]));
        let def = &content.areas[index].def;
        let mut foes = Vec::new();
        for e in snap.enemies.iter().filter(|_| snap.area == area.area) {
            let Some(kind) = content.foes.iter().position(|f| f.id == e.kind) else {
                continue;
            };
            let pos: V2 = e.pos.into();
            // Whose group it was is not known: the nearest one that is not cleared.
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
            let d = &content.foes[kind];
            let level = crate::content::level_times(def.level);
            let mut f = Foe::new(e.id, kind, d, group, pos, (level, e.elite), &mut run.rng);
            f.hp = f.hp_max * f32::from(e.hp) / 255.0;
            f.armour = f.armour_max * f32::from(e.armour) / 127.0;
            f.face = e.face.radians();
            if e.act == knell_protocol::Act::Hidden {
                f.begin(e.act, 0.0);
            } else if e.act != knell_protocol::Act::Idle {
                f.wake(&mut run.rng);
            }
            if let Some(b) = area.boss.filter(|b| b.enemy == e.id) {
                f.phase = usize::from(b.phase).min(d.phases.len().saturating_sub(1));
            }
            w.ids = w.ids.max(e.id.0);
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
            .map_or(c.areas[start].def.start, |r| r.rest);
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

    fn run(&mut self, area: usize) -> &mut Run {
        let seed = mix(&[self.seed, area as u64]);
        self.runs
            .entry(area)
            .or_insert_with(|| Run::new(&self.content, area, seed))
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

    fn tell(&mut self, to: PlayerId, m: ServerMsg) {
        self.send(Recipient::one(to), m);
    }

    /// What has to be told, in order. Snapshots are among it.
    pub fn drain(&mut self) -> Vec<(Recipient, ServerMsg)> {
        std::mem::take(&mut self.out)
    }

    /// A message of a player who is in. Nothing in it is taken on trust that could break the world.
    pub fn handle(&mut self, id: PlayerId, msg: ClientMsg) {
        let seat = usize::from(id.0);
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
            ClientMsg::Hello { .. } | ClientMsg::Leave => {}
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
            ClientMsg::Hurt { amount } => {
                self.send(others(self), ServerMsg::Hurt { player: id, amount });
            }
            ClientMsg::Toll { pos } => self.toll(id, area, pos.into()),
            ClientMsg::Downed => {
                if !std::mem::replace(&mut p.info.downed, true) {
                    self.send(self.everybody(Some(area)), ServerMsg::Downed { player: id });
                }
            }
            ClientMsg::Lift { friend } => {
                if !p.info.downed && friend != id {
                    self.lift(friend, Some(id), |f| {
                        f.area == area && f.pos.dist(here) < LIFT
                    });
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

    fn toll(&mut self, id: PlayerId, area: usize, pos: V2) {
        let content = self.content.clone();
        let (at, t) = (self.now(), &content.hero.toll);
        let seat = usize::from(id.0);
        let since = |then: u32| at.saturating_sub(then) as f32 / 1000.0;
        let answers = self.seats.iter().flatten().find_map(|p| {
            let (then, there) = p.last_toll.filter(|_| p.info.id != id && p.area == area)?;
            let both = since(then) <= t.peal_secs && there.dist(pos) <= t.peal_apart;
            both.then_some((p.info.id, there))
        });
        let Some(p) = self.seats[seat].as_mut().filter(|p| !p.info.downed) else {
            return;
        };
        let power = content.hero.power
            + content.hero.power_per_level * f32::from(p.info.sheet.level.max(1) - 1);
        // (One toll makes one peal.)
        p.last_toll = answers.is_none().then_some((at, pos));
        let blow = Blow {
            damage: power * t.damage,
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
            self.run(area)
                .ring(&content, at, pos, (t.radius, 1.0), blow);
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
        let (middle, radius) = ((pos + other) * 0.5, t.peal_radius + pos.dist(other) * 0.5);
        self.run(area)
            .ring(&content, at, middle, (radius, t.peal_times), blow);
        self.collect(area);
        for friend in (0..MAX_PLAYERS as u8).map(PlayerId) {
            self.lift(friend, Some(id), |f| {
                f.area == area && f.pos.dist(middle) < radius
            });
        }
    }

    fn exit(&mut self, id: PlayerId, exit: usize) {
        let c = self.content.clone();
        let Some(p) = self.seats[usize::from(id.0)]
            .as_ref()
            .filter(|p| !p.info.downed)
        else {
            return;
        };
        let (from, pos) = (p.area, p.pos);
        let Some(e) = c.areas[from].def.exits.get(exit) else {
            return;
        };
        let Some(to) = c.areas.iter().position(|a| a.def.key == e.to) else {
            return;
        };
        let near = pos.dist(crate::geom::v2(e.at[0], e.at[1])) < e.at[2] + 1.5;
        if !near || !e.after.iter().all(|k| self.run(from).cleared(k, &c)) {
            return;
        }
        let run = self.run(to);
        let (state, zones) = (run.state(&c), run.zones.iter().copied().collect());
        let area = c.areas[to].def.id;
        if let Some(p) = self.seats[usize::from(id.0)].as_mut() {
            (p.area, p.info.area, p.pos, p.last_toll) = (to, area, e.arrive, None);
            p.state.pos = e.arrive.into();
        }
        let at = self.now();
        self.tell(
            id,
            ServerMsg::Enter {
                at,
                pos: e.arrive.into(),
                area: state,
                zones,
            },
        );
        let others = Recipient(self.everybody(None).0 & !Recipient::one(id).0);
        self.send(others, ServerMsg::Moved { player: id, area });
        self.crowd_changed(from);
        self.crowd_changed(to);
    }

    /// Passes on what has happened in an area, and shares out what the dead leave.
    fn collect(&mut self, area: usize) {
        let Some(run) = self.runs.get_mut(&area) else {
            return;
        };
        let (out, dead) = (std::mem::take(&mut run.out), std::mem::take(&mut run.dead));
        for (scope, m) in out {
            let to = match scope {
                Scope::Near(at) => self.near(area, at),
                Scope::Area => self.everybody(Some(area)),
            };
            self.send(to, m);
        }
        let c = self.content.clone();
        let (at, level) = (self.now(), c.areas[area].def.level);
        for d in dead {
            let def = &c.foes[d.foe.def];
            let size = if d.foe.elite { 2.5 } else { 1.0 };
            let xp = def.xp * size * crate::content::level_times(level);
            let mut drops = Vec::new();
            for p in self.seats.iter_mut().flatten().filter(|p| p.area == area) {
                let near = p.pos.dist(d.foe.pos) < SHARE;
                drops.push((
                    p.info.id,
                    ServerMsg::Death {
                        at,
                        enemy: d.foe.id,
                        kind: def.id,
                        pos: d.foe.pos.into(),
                        by: d.by.map(|b| PlayerId(b as u8)),
                        xp: if near { xp.round() as u16 } else { 0 },
                    },
                ));
                if near {
                    for item in loot::drops(&c.loot, def.loot * size, level, &mut p.luck) {
                        let pos = p.luck.around(d.foe.pos, 1.0).into();
                        drops.push((p.info.id, ServerMsg::Loot { pos, item }));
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
                    prey[i] = Some(Prey {
                        pos: p.pos,
                        face: p.state.face.radians(),
                    });
                }
            }
            if here.is_empty() {
                continue;
            }
            if let Some(run) = self.runs.get_mut(&area) {
                run.step(&c, at, dt, &here, &prey, &mut self.ids);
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
        if self.tick.is_multiple_of(TICKS / SNAPSHOT_HZ) {
            self.snapshots();
        }
    }

    fn wake(&mut self, area: usize) {
        let c = self.content.clone();
        let at = self.now();
        let run = self.run(area);
        run.reset();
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

    /// For tests and tools: puts an enemy into the area, awake.
    pub fn put(&mut self, area: u8, kind: &str, pos: V2) -> Option<EnemyId> {
        let c = self.content.clone();
        let index = c.areas.iter().position(|a| a.def.id == area)?;
        let def = c.foe_index(kind)?;
        self.run(index);
        let run = self.runs.get_mut(&index)?;
        // (To the last group, so that others are not kept from being cleared.)
        let group = c.areas[index].def.groups.len().saturating_sub(1);
        run.add(&c, def, group, pos, (1, false), &mut self.ids);
        let f = run.foes.last_mut()?;
        f.wake(&mut run.rng);
        Some(f.id)
    }
}
