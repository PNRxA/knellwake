//! What one client knows of the world, ready to be shown: positions between two snapshots, attacks
//! that are announced, shots in the air, danger on the ground.
//!
//! Everything is shown as it was a moment ago ([`Mirror::now`]), so that there is always a snapshot
//! on both sides of that moment, and an attack is announced for its full time. What hits the own
//! player is decided by the same clock: what one sees is what counts.

use std::collections::{BTreeMap, VecDeque};

use knell_protocol::{
    Act, Angle, AreaState, EnemyId, EnemySnap, PlayerId, PlayerInfo, PlayerState, ServerMsg,
    Snapshot, Zone, ZoneKind,
};

use crate::content::{AttackDef, Content, Strike, level_times};
use crate::geom::{V2, turn};
use crate::ground::Ground;

/// How far behind the world everything is shown, in ms.
pub const BEHIND: f64 = 100.0;
/// Goes on for so long after the last snapshot, in ms.
const GUESS: f64 = 120.0;

/// The clock is set by the messages of so many ms.
const WINDOW: f64 = 2000.0;

/// Something that moves, between its last snapshots.
#[derive(Debug, Clone, Default)]
struct Track(VecDeque<(u32, V2, f32)>);

impl Track {
    fn add(&mut self, at: u32, pos: V2, face: f32) {
        // (A jump is a jump, not a very fast walk.)
        if self.0.back().is_some_and(|l| l.1.dist(pos) > 4.0) {
            self.0.clear();
        }
        self.0.push_back((at, pos, face));
        if self.0.len() > 5 {
            self.0.pop_front();
        }
    }

    fn at(&self, now: f64) -> (V2, f32) {
        let Some(last) = self.0.back() else {
            return (V2::ZERO, 0.0);
        };
        let i = self
            .0
            .iter()
            .position(|s| f64::from(s.0) > now)
            .unwrap_or(self.0.len());
        let (a, b) = match i {
            0 => return (self.0[0].1, self.0[0].2),
            i if i < self.0.len() => (self.0[i - 1], self.0[i]),
            n if n >= 2 => (self.0[n - 2], self.0[n - 1]),
            _ => return (last.1, last.2),
        };
        let now = now.min(f64::from(last.0) + GUESS);
        let k = ((now - f64::from(a.0)) / f64::from((b.0 - a.0).max(1))) as f32;
        (a.1 + (b.1 - a.1) * k, a.2 + turn(a.2, b.2) * k.min(1.0))
    }
}

/// An enemy as it is shown now.
#[derive(Debug, Clone)]
pub struct FoeView {
    pub pos: V2,
    /// Radians.
    pub face: f32,
    /// The newest word about it.
    pub snap: EnemySnap,
    track: Track,
}

impl FoeView {
    /// Not under the ground, and no boss between two phases.
    pub fn can_be_hit(&self) -> bool {
        !matches!(self.snap.act, Act::Hidden | Act::Change)
    }
}

#[derive(Debug, Clone)]
pub struct Friend {
    pub info: PlayerInfo,
    pub pos: V2,
    pub face: f32,
    /// `None` until one has come, and while they are in another area.
    pub state: Option<PlayerState>,
    track: Track,
}

/// An announced attack.
#[derive(Debug, Clone)]
pub struct Threat {
    pub enemy: EnemyId,
    pub kind: u8,
    pub attack: u8,
    /// World time in ms.
    pub at: u32,
    pub lands: u32,
    pub from: V2,
    pub dir: V2,
    pub marks: Vec<V2>,
    pub(crate) spent: bool,
    /// Something has ended it before its time (a crash, a stumble), in ms.
    pub until: Option<u32>,
}

/// A line of torn ground: one is slow there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Furrow {
    pub from: V2,
    pub to: V2,
    pub width: f32,
}

/// Wind, announced or blowing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gust {
    pub at: u32,
    /// Index into the hazards of the area: its zone, wind-up and strength.
    pub hazard: u8,
    pub dir: V2,
}

#[derive(Debug, Clone)]
pub struct Shot {
    pub enemy: EnemyId,
    pub kind: u8,
    pub attack: u8,
    pub at: u32,
    pub from: V2,
    pub dir: V2,
    pub speed: f32,
    pub size: f32,
    pub reach: f32,
    pub(crate) spent: bool,
}

impl Shot {
    /// Where it is at this time.
    pub fn pos(&self, now: f64) -> V2 {
        self.from + self.dir * (self.speed * ((now - f64::from(self.at)) / 1000.0) as f32)
    }
}

#[derive(Debug, Clone)]
pub struct Danger {
    pub zone: Zone,
    /// When it next hurts the own player.
    pub(crate) next: f64,
}

#[derive(Debug)]
pub struct Mirror {
    pub me: PlayerId,
    pub area: AreaState,
    pub foes: BTreeMap<EnemyId, FoeView>,
    /// Everybody else, also those in other areas.
    pub friends: BTreeMap<PlayerId, Friend>,
    pub threats: Vec<Threat>,
    pub shots: Vec<Shot>,
    pub dangers: Vec<Danger>,
    /// Pieces of stubble (`Stubble::at` says where) and when they caught fire, in ms. They burn for
    /// `BURNS` seconds.
    pub fires: BTreeMap<u16, u32>,
    /// The last ones at the end.
    pub furrows: VecDeque<Furrow>,
    pub gust: Option<Gust>,
    /// How hard the world is, and how far all of its areas are (this one: see `area`).
    pub tier: u8,
    /// How kind it is: [`crate::GENTLE`], [`crate::NORMAL`], [`crate::HARD`].
    pub ease: u8,
    pub realm: Vec<AreaState>,
    /// The world time that is shown, in ms.
    pub now: f64,
    /// How much farther the world's clock is than ours, in ms.
    ahead: Option<f64>,
    /// When messages came, by our clock, and how much farther the world's was in them.
    heard: VecDeque<(f64, f64)>,
    local: f64,
    last: Option<Snapshot>,
    gone: VecDeque<EnemyId>,
}

impl Default for Mirror {
    fn default() -> Self {
        Self {
            me: PlayerId(0),
            area: AreaState::default(),
            foes: BTreeMap::new(),
            friends: BTreeMap::new(),
            threats: Vec::new(),
            shots: Vec::new(),
            dangers: Vec::new(),
            fires: BTreeMap::new(),
            furrows: VecDeque::new(),
            gust: None,
            tier: 0,
            ease: crate::NORMAL,
            realm: Vec::new(),
            now: 0.0,
            ahead: None,
            heard: VecDeque::new(),
            local: 0.0,
            last: None,
            gone: VecDeque::new(),
        }
    }
}

impl Mirror {
    /// Takes in what the world says. Everything that is not a state (sounds, numbers, loot) is
    /// for the caller to show as well.
    pub fn take(&mut self, c: &Content, msg: &ServerMsg) {
        match msg {
            ServerMsg::Welcome {
                you,
                at,
                area,
                players,
                zones,
                ..
            } => {
                *self = Self {
                    me: *you,
                    local: self.local,
                    ..Self::default()
                };
                self.clock(*at);
                self.enter(*area, zones);
                for p in players.iter() {
                    self.friend(p.clone());
                }
            }
            ServerMsg::Enter {
                at, area, zones, ..
            } => {
                self.clock(*at);
                self.enter(*area, zones);
            }
            ServerMsg::Snapshot(s) => self.snapshot(s),
            ServerMsg::Joined(p) => self.friend(p.clone()),
            ServerMsg::Left { player, .. } => {
                self.friends.remove(player);
            }
            ServerMsg::Sheet { player, sheet } => {
                if let Some(f) = self.friends.get_mut(player) {
                    f.info.sheet = sheet.clone();
                }
            }
            ServerMsg::Moved { player, area } => {
                if let Some(f) = self.friends.get_mut(player) {
                    (f.info.area, f.state, f.track) = (*area, None, Track::default());
                }
            }
            ServerMsg::Realm { tier, ease, areas } => {
                (self.tier, self.ease, self.realm) = (*tier, *ease, areas.to_vec());
            }
            ServerMsg::Fire { at, cells } => {
                self.fires.extend(cells.iter().map(|c| (*c, *at)));
            }
            ServerMsg::Furrow {
                from, to, width, ..
            } => {
                let (from, to) = ((*from).into(), (*to).into());
                self.furrows.push_back(Furrow {
                    from,
                    to,
                    width: f32::from(*width) / 16.0,
                });
                if self.furrows.len() > crate::run::FURROWS {
                    self.furrows.pop_front();
                }
            }
            ServerMsg::Gust { at, hazard, dir } => {
                self.gust = Some(Gust {
                    at: *at,
                    hazard: *hazard,
                    dir: (*dir).into(),
                });
            }
            ServerMsg::Area(a) if a.area == self.area.area => self.area = *a,
            ServerMsg::Telegraph {
                at,
                windup,
                enemy,
                kind,
                attack,
                from,
                dir,
                marks,
            } => {
                let lands = at.saturating_add(u32::from(*windup));
                self.threats.push(Threat {
                    enemy: *enemy,
                    kind: *kind,
                    attack: *attack,
                    at: *at,
                    lands,
                    from: (*from).into(),
                    dir: (*dir).into(),
                    marks: marks.iter().map(|m| (*m).into()).collect(),
                    spent: false,
                    until: None,
                });
            }
            ServerMsg::Cancel { at, enemy } => {
                for t in self.threats.iter_mut().filter(|t| t.enemy == *enemy) {
                    t.until = Some(*at);
                }
                self.threats.retain(|t| t.enemy != *enemy || t.lands <= *at);
            }
            ServerMsg::Shots {
                at,
                enemy,
                kind,
                attack,
                from,
                dirs,
            } => {
                let Some(def) = attack_def(c, *kind, *attack) else {
                    return;
                };
                let Strike::Shots {
                    speed, size, reach, ..
                } = def.strike
                else {
                    return;
                };
                self.shots.extend(dirs.iter().map(|d: &Angle| Shot {
                    enemy: *enemy,
                    kind: *kind,
                    attack: *attack,
                    at: *at,
                    from: (*from).into(),
                    dir: (*d).into(),
                    speed,
                    size,
                    reach,
                    spent: false,
                }));
            }
            ServerMsg::Zone(z) => self.dangers.push(Danger {
                zone: *z,
                next: 0.0,
            }),
            ServerMsg::Death { at, enemy, .. } => {
                self.foes.remove(enemy);
                self.threats.retain(|t| t.enemy != *enemy || t.lands <= *at);
                // (A snapshot from before may still come.)
                self.gone.push_back(*enemy);
                if self.gone.len() > 200 {
                    self.gone.pop_front();
                }
            }
            ServerMsg::Downed { player } => self.down(*player, true),
            ServerMsg::Lifted { player, .. } => self.down(*player, false),
            ServerMsg::Wake { .. } => {
                self.foes.clear();
                self.threats.clear();
                self.shots.clear();
                self.dangers.clear();
                self.fires.clear();
                self.furrows.clear();
                self.gust = None;
                self.last = None;
            }
            _ => {}
        }
    }

    fn enter(&mut self, area: AreaState, zones: &[Zone]) {
        self.area = area;
        self.foes.clear();
        self.threats.clear();
        self.shots.clear();
        self.fires.clear();
        self.furrows.clear();
        self.gust = None;
        self.dangers = zones
            .iter()
            .map(|z| Danger {
                zone: *z,
                next: 0.0,
            })
            .collect();
        self.last = None;
        for f in self.friends.values_mut() {
            (f.state, f.track) = (None, Track::default());
        }
    }

    fn friend(&mut self, info: PlayerInfo) {
        let f = Friend {
            info,
            pos: V2::ZERO,
            face: 0.0,
            state: None,
            track: Track::default(),
        };
        self.friends.insert(f.info.id, f);
    }

    fn down(&mut self, player: PlayerId, down: bool) {
        if let Some(f) = self.friends.get_mut(&player) {
            f.info.downed = down;
        }
    }

    /// Learns how late it is. The quickest of the last messages is the nearest to the truth.
    fn clock(&mut self, at: u32) {
        let local = self.local;
        self.heard.push_back((local, f64::from(at) - local));
        self.heard.retain(|h| h.0 > local - WINDOW);
        self.ahead = self.heard.iter().map(|h| h.1).reduce(f64::max);
    }

    fn snapshot(&mut self, s: &Snapshot) {
        let old = self.last.as_ref().is_some_and(|l| l.at >= s.at);
        if s.area != self.area.area || old {
            return;
        }
        self.clock(s.at);
        for (id, state) in s.players.iter() {
            if let Some(f) = self.friends.get_mut(id) {
                f.track.add(s.at, state.pos.into(), state.face.radians());
                f.state = Some(*state);
            }
        }
        let mut before = std::mem::take(&mut self.foes);
        for e in s.enemies.iter().filter(|e| !self.gone.contains(&e.id)) {
            let known = before.remove(&e.id);
            let (pos, face) = (e.pos.into(), e.face.radians());
            let mut f = known.unwrap_or_else(|| FoeView {
                pos,
                face,
                snap: *e,
                track: Track::default(),
            });
            f.track.add(s.at, pos, face);
            f.snap = *e;
            self.foes.insert(e.id, f);
        }
        self.last = Some(s.clone());
    }

    /// Time goes on: call it once a frame, after the messages.
    pub fn step(&mut self, c: &Content, dt: f32) {
        self.local += f64::from(dt) * 1000.0;
        let to = self.local + self.ahead.unwrap_or(0.0) - BEHIND;
        // Never back, except after a jump of the world's clock.
        self.now = if to < self.now - 1000.0 {
            to
        } else {
            to.max(self.now)
        };
        let now = self.now;
        for f in self.foes.values_mut() {
            (f.pos, f.face) = f.track.at(now);
        }
        for f in self.friends.values_mut() {
            (f.pos, f.face) = f.track.at(now);
        }
        self.threats.retain(|t| {
            let active = attack_def(c, t.kind, t.attack).map_or(0.0, |a| a.active);
            now < f64::from(t.lands) + f64::from(active) * 1000.0 + 50.0
        });
        self.fires
            .retain(|_, at| now < f64::from(*at) + f64::from(crate::fire::BURNS) * 1000.0);
        let ground = c.area(self.area.area).map(|a| &a.ground);
        let open = self.area.open;
        self.shots.retain(|s| {
            let p = s.pos(now);
            let wall = |g: &Ground| g.air(p, open) < s.size * 0.3;
            now < f64::from(s.at) || s.from.dist(p) < s.reach && !ground.is_some_and(wall)
        });
        self.dangers.retain(|d| {
            let z = &d.zone;
            now < f64::from(z.at) + f64::from(z.windup) + f64::from(z.life) + 100.0
        });
    }

    /// The last snapshot, for a world that goes on without the others (`World::go_on`), and the
    /// time in it.
    pub fn last(&self) -> (u32, Snapshot) {
        let snap = self.last.clone().unwrap_or(Snapshot {
            area: self.area.area,
            ..Default::default()
        });
        (snap.at.max(self.now.max(0.0) as u32), snap)
    }

    /// The level of enemies here, with the tier.
    pub fn level(&self, c: &Content) -> u8 {
        let area = c.area(self.area.area).map_or(1, |a| a.def.level);
        area.saturating_add(self.tier_def(c).levels)
    }

    pub fn tier_def<'a>(&self, c: &'a Content) -> &'a crate::content::TierDef {
        let t = &c.growth.tiers;
        &t[usize::from(self.tier).min(t.len() - 1)]
    }

    /// What the damage of everything here is multiplied with.
    pub fn hits(&self, c: &Content) -> f32 {
        let area = c.area(self.area.area);
        let fierce = area.map_or(1.0, |a| a.def.fierce(self.area.cleared));
        level_times(self.level(c)) * self.tier_def(c).damage * fierce
    }

    /// Whether the stubble at `p` burns and hurts.
    pub fn hot(&self, c: &Content, p: V2) -> bool {
        let since = c.area(self.area.area).and_then(|a| a.stubble.cell(p));
        let since = since.and_then(|c| self.fires.get(&c));
        since.is_some_and(|t| self.now > f64::from(*t) + f64::from(crate::fire::CATCHES) * 1000.0)
    }

    /// The wind that blows at `p`, in metres a second.
    pub fn wind(&self, c: &Content, p: V2) -> V2 {
        let blows = || {
            let (g, area) = (self.gust?, c.area(self.area.area)?);
            let h = area.def.hazards.get(usize::from(g.hazard))?;
            let (gust, since) = (
                h.gust?,
                (self.now - f64::from(g.at)) as f32 / 1000.0 - h.windup,
            );
            let open = self.area.open;
            let now = since >= 0.0 && since < gust.secs && h.zone.contains(p);
            let on = now && !crate::growth::sheltered(&area.ground, p, g.dir, open);
            on.then(|| g.dir * (gust.metres / gust.secs))
        };
        blows().unwrap_or(V2::ZERO)
    }

    /// Whether the ground at `p` is torn, or slippery.
    pub fn torn(&self, p: V2) -> bool {
        let near = |f: &Furrow| crate::geom::on_segment(p, f.from, f.to).dist(p) < f.width / 2.0;
        self.furrows.iter().any(near)
    }

    pub fn slick(&self, c: &Content, p: V2) -> bool {
        self.dangers.iter().any(|d| {
            let z = &d.zone;
            let slick = match z.kind {
                ZoneKind::Attack { kind, attack } => attack_def(c, kind, attack)
                    .and_then(|a| a.leaves)
                    .is_some_and(|l| l.slick),
                ZoneKind::Hazard(_) => false,
            };
            slick && V2::from(z.pos).dist(p) < f32::from(z.radius) / 16.0
        })
    }

    /// Health that this attack of this enemy costs at the level of the area.
    pub fn damage(&self, c: &Content, enemy: EnemyId, kind: u8, attack: u8) -> f32 {
        let elite = self.foes.get(&enemy).is_some_and(|f| f.snap.elite);
        let base = attack_def(c, kind, attack).map_or(0.0, |a| a.damage);
        base * self.hits(c) * if elite { 1.35 } else { 1.0 }
    }
}

pub fn attack_def(c: &Content, kind: u8, attack: u8) -> Option<&AttackDef> {
    c.foe(kind)?.attacks.get(usize::from(attack))
}
