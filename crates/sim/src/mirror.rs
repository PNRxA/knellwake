//! What one client knows of the world, ready to be shown: positions between two snapshots, attacks
//! that are announced, shots in the air, danger on the ground.
//!
//! Everything is shown as it was a moment ago ([`Mirror::now`]), so that there is always a snapshot
//! on both sides of that moment, and an attack is announced for its full time. What hits the own
//! player is decided by the same clock: what one sees is what counts.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use knell_protocol::{
    Act, Angle, AreaState, EnemyId, EnemySnap, EventState, PlayerId, PlayerInfo, PlayerState,
    ServerMsg, Snapshot, Zone, ZoneKind,
};

use crate::cloud::Cloud;
use crate::content::{AttackDef, Content, PersonDef, SayDef, Strike};
use crate::geom::{V2, turn};
use crate::ground::Ground;
use crate::tide::Depth;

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
    /// On our side: nobody can hurt it.
    pub friend: bool,
    /// Nobody has to fight it: cattle, barrels, windfalls.
    pub grazes: bool,
    /// Out of reach just now.
    pub aloft: bool,
    /// Comes out of the ground for the first time: not there yet.
    pub comes: bool,
    track: Track,
}

impl FoeView {
    /// Nothing one has to be afraid of just now.
    pub fn is_calm(&self) -> bool {
        let rests = matches!(self.snap.act, Act::Idle | Act::Hidden | Act::Posed);
        let strikes = matches!(self.snap.act, Act::Windup | Act::Strike);
        rests || self.friend || self.grazes && !strikes
    }

    /// Not under the ground, and no boss between two phases.
    pub fn can_be_hit(&self) -> bool {
        !self.friend
            && !self.aloft
            && !self.comes
            && !matches!(self.snap.act, Act::Hidden | Act::Change | Act::Riding)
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
    /// The second time of a blow, half as hard.
    pub echo: bool,
}

/// A line of torn ground: one is slow there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Furrow {
    pub from: V2,
    pub to: V2,
    pub width: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flash {
    pub at: u32,
    pub pos: V2,
    pub radius: f32,
    pub damage: f32,
    pub(crate) spent: bool,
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

/// More about an event: see [`ServerMsg::Errand`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Errand {
    pub by: Option<PlayerId>,
    pub at: V2,
    /// Seconds there still are; 0 if nobody counts.
    pub left: f32,
}

/// The tide of an area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tide {
    /// 0: lowest, 1: highest.
    pub level: f32,
    /// Whether it rises at its next turn, or falls.
    pub rises: bool,
    /// Seconds until that begins. (Somebody may call the water earlier.)
    pub turns_in: f32,
}

/// A thing of the place takes a blow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Break {
    pub at: u32,
    pub thing: u8,
    pub by: Option<PlayerId>,
    pub dir: V2,
    /// Blows it still holds; 0: broken.
    pub left: u8,
}

#[derive(Debug)]
pub struct Mirror {
    pub me: PlayerId,
    pub area: AreaState,
    pub foes: BTreeMap<EnemyId, FoeView>,
    /// Everybody else, also those in other areas.
    pub friends: BTreeMap<PlayerId, Friend>,
    /// How far each of those who are down has been helped up, 0 to 1. Also oneself.
    pub lifts: BTreeMap<PlayerId, f32>,
    /// Who hangs on whose rope.
    pub ties: BTreeMap<PlayerId, EnemyId>,
    /// How full the scales of those who weigh are, 0 to [`SCALES`].
    pub scales: BTreeMap<EnemyId, u8>,
    /// The trade we are in, or are asked for.
    pub trade: Option<knell_protocol::TradeView>,
    pub threats: Vec<Threat>,
    pub shots: Vec<Shot>,
    pub dangers: Vec<Danger>,
    /// Pieces of stubble (`Stubble::at` says where) and when they caught fire, in ms. They burn for
    /// `BURNS` seconds.
    pub fires: BTreeMap<u16, u32>,
    /// The last ones at the end.
    pub furrows: VecDeque<Furrow>,
    pub gust: Option<Gust>,
    pub clouds: Vec<Cloud>,
    /// Clouds that have gone off: when, where, how large, health it costs. For a moment.
    pub flashes: Vec<Flash>,
    /// Who holds a net with whom ([`Mirror::nets`]).
    pairs: Vec<(EnemyId, EnemyId)>,
    /// Added to the clock of the tide, in seconds.
    shift: f32,
    /// Events of the area by index, and how full their places are (0 to 1).
    pub events: Vec<(EventState, Vec<f32>)>,
    /// More about some of them, by the same index.
    pub errands: BTreeMap<u8, Errand>,
    /// Things here that are open or taken, by index.
    pub found: BTreeSet<u8>,
    /// Things that are broken here, and how many blows others have taken.
    pub broken: crate::breaks::Broken,
    cracks: BTreeMap<u8, u8>,
    /// Told, but not shown yet; and what of it has happened in this frame, for the picture.
    breaking: Vec<Break>,
    pub broke: Vec<Break>,
    /// What is done of the story in this world: area and event, and what was chosen (from 1 on).
    pub story: BTreeMap<(u8, u8), u8>,
    /// Whether we have been struck down in this area, and got up again.
    pub fallen: bool,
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
            lifts: BTreeMap::new(),
            ties: BTreeMap::new(),
            scales: BTreeMap::new(),
            trade: None,
            threats: Vec::new(),
            shots: Vec::new(),
            dangers: Vec::new(),
            fires: BTreeMap::new(),
            furrows: VecDeque::new(),
            gust: None,
            clouds: Vec::new(),
            flashes: Vec::new(),
            pairs: Vec::new(),
            shift: 0.0,
            events: Vec::new(),
            errands: BTreeMap::new(),
            found: BTreeSet::new(),
            broken: Default::default(),
            cracks: BTreeMap::new(),
            breaking: Vec::new(),
            broke: Vec::new(),
            story: BTreeMap::new(),
            fallen: false,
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
            ServerMsg::Snapshot(s) => self.snapshot(c, s),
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
            ServerMsg::Tide { shift } => self.shift = *shift as f32 / 1000.0,
            ServerMsg::Cloud(new) => {
                self.clouds.retain(|c| c.id != new.id);
                self.clouds.push((*new).into());
            }
            ServerMsg::CloudGone { at, id, flash } => {
                let Some(i) = self.clouds.iter().position(|c| c.id == *id) else {
                    return;
                };
                let c = self.clouds.remove(i);
                if *flash {
                    let pos = c.pos(f64::from(*at));
                    let (radius, damage) = (c.radius, c.flash);
                    self.flashes.push(Flash {
                        at: *at,
                        pos,
                        radius,
                        damage,
                        spent: false,
                    });
                }
            }
            ServerMsg::Net { a, b } => self.pairs.push((*a, *b)),
            ServerMsg::Event {
                event,
                state,
                points,
            } => {
                let i = usize::from(*event).min(31);
                if self.events.len() <= i {
                    self.events.resize(i + 1, (EventState::Waiting, Vec::new()));
                }
                let full = points.iter().map(|p| f32::from(*p) / 255.0).collect();
                self.events[i] = (*state, full);
            }
            ServerMsg::Errand {
                event,
                by,
                at,
                left,
            } => {
                let new = Errand {
                    by: *by,
                    at: (*at).into(),
                    left: f32::from(*left) / 10.0,
                };
                self.errands.insert(*event, new);
            }
            ServerMsg::Found { done, .. } => self.found.extend(done.iter()),
            ServerMsg::Story { steps: some, .. } => {
                self.story
                    .extend(some.iter().map(|(a, e, v)| ((*a, *e), *v)));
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
                // (It begins where the blow itself has landed.)
                let first = |t: &Threat| {
                    (t.enemy, t.attack) == (*enemy, *attack) && t.lands.abs_diff(*at) < 40
                };
                let echo = *windup == crate::run::ECHO && self.threats.iter().any(first);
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
                    echo,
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
            ServerMsg::Scales { enemy, full } => {
                self.scales.insert(*enemy, *full);
            }
            ServerMsg::Tied { player, enemy, on } => {
                self.ties.remove(player);
                if *on {
                    self.ties.insert(*player, *enemy);
                }
            }
            &ServerMsg::Broke {
                at,
                thing,
                by,
                dir,
                left,
            } => self.breaking.push(Break {
                at,
                thing,
                by,
                dir: dir.into(),
                left,
            }),
            ServerMsg::Rubble { broken, cracked } => {
                self.broken = crate::breaks::Broken::read(broken);
                self.cracks = cracked.iter().copied().collect();
            }
            ServerMsg::Trade(t) => self.trade = Some(t.clone()),
            ServerMsg::TradeOver { .. } => self.trade = None,
            ServerMsg::Lifting { player, part } => {
                self.lifts.insert(*player, f32::from(*part) / 255.0);
            }
            ServerMsg::Downed { player } => self.down(*player, true),
            ServerMsg::Lifted { player, .. } => self.down(*player, false),
            ServerMsg::Wake { .. } => {
                self.lifts.clear();
                self.fallen = true;
                self.foes.clear();
                self.threats.clear();
                self.shots.clear();
                self.dangers.clear();
                self.fires.clear();
                self.furrows.clear();
                self.gust = None;
                self.clouds.clear();
                self.flashes.clear();
                self.pairs.clear();
                self.whole();
                self.last = None;
            }
            _ => {}
        }
    }

    fn enter(&mut self, area: AreaState, zones: &[Zone]) {
        self.fallen &= self.area.area == area.area;
        self.area = area;
        self.foes.clear();
        self.threats.clear();
        self.shots.clear();
        self.fires.clear();
        self.furrows.clear();
        self.gust = None;
        self.clouds.clear();
        self.flashes.clear();
        self.pairs.clear();
        self.ties.clear();
        self.scales.clear();
        self.events.clear();
        self.errands.clear();
        self.found.clear();
        self.whole();
        // (Each area counts its enemies for itself.)
        self.gone.clear();
        self.shift = 0.0;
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

    /// Everything stands.
    fn whole(&mut self) {
        self.broken = Default::default();
        self.cracks.clear();
        self.breaking.clear();
        self.broke.clear();
    }

    /// What is in nobody's way: gates that are open, things that are broken.
    pub fn open(&self) -> crate::breaks::Open {
        crate::breaks::Open {
            gates: self.area.open,
            broken: self.broken,
        }
    }

    /// How many blows this thing has taken.
    pub fn took(&self, thing: u8) -> u8 {
        if self.broken.has(thing) {
            return u8::MAX;
        }
        self.cracks.get(&thing).copied().unwrap_or(0)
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
        self.lifts.remove(&player);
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

    fn snapshot(&mut self, c: &Content, s: &Snapshot) {
        let old = self.last.as_ref().is_some_and(|l| l.at >= s.at);
        if s.area != self.area.area || old {
            return;
        }
        self.clock(s.at);
        for (id, f) in &mut self.friends {
            let here = s.players.iter().find(|p| p.0 == *id);
            f.state = here.map(|p| p.1);
            match here {
                Some((_, p)) => f.track.add(s.at, p.pos.into(), p.face.radians()),
                // (Gone to another area. An older snapshot that came after that word had them here again.)
                None => f.track = Track::default(),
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
                friend: c.foe(e.kind).is_some_and(|d| d.friend),
                aloft: false,
                // (What only grows there can be struck at once, as in the world: `Foe::come`.)
                comes: e.act == Act::Rise && !c.foe(e.kind).is_some_and(|d| d.thing),
                grazes: c
                    .foe(e.kind)
                    .is_some_and(|d| d.thing && d.last.is_some() || d.startles.is_some()),
                track: Track::default(),
            });
            f.track.add(s.at, pos, face);
            f.snap = *e;
            f.comes &= e.act == Act::Rise;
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
        self.broke.clear();
        let due = |b: &Break| f64::from(b.at) <= now;
        for b in self.breaking.iter().filter(|b| due(b)) {
            if b.left == 0 {
                self.broken.set(b.thing);
            } else {
                let area = c.area(self.area.area);
                let def = area.and_then(|a| c.breaks_as(a, b.thing));
                let took = def.map_or(0, |d| d.blows.saturating_sub(b.left));
                self.cracks.insert(b.thing, took);
            }
            self.broke.push(*b);
        }
        self.breaking.retain(|b| !due(b));
        let level = self.level(c);
        for f in self.foes.values_mut() {
            (f.pos, f.face) = f.track.at(now);
            f.aloft = Self::aloft(c, f, level);
        }
        for f in self.friends.values_mut() {
            (f.pos, f.face) = f.track.at(now);
        }
        self.threats.retain(|t| {
            let active = attack_def(c, t.kind, t.attack).map_or(0.0, |a| a.active);
            now < f64::from(t.lands) + f64::from(active) * 1000.0 + 50.0
        });
        self.clouds.retain(|c| now < f64::from(c.until));
        self.flashes.retain(|f| now < f64::from(f.at) + 250.0);
        self.fires
            .retain(|_, at| now < f64::from(*at) + f64::from(crate::fire::BURNS) * 1000.0);
        let ground = c.area(self.area.area).map(|a| &a.ground);
        let open = self.open();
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
    pub fn foe_level(&self, c: &Content) -> u8 {
        let area = c.area(self.area.area).map_or(1, |a| a.def.level);
        area.saturating_add(self.tier_def(c).levels)
    }

    pub fn tier_def<'a>(&self, c: &'a Content) -> &'a crate::content::TierDef {
        let t = &c.growth.tiers;
        &t[usize::from(self.tier).min(t.len() - 1)]
    }

    /// What the damage of everything here is multiplied with.
    pub fn hits(&self, c: &Content) -> f32 {
        let danger = c.area(self.area.area).map_or(1.0, |a| a.def.danger);
        c.foe_times(self.foe_level(c)).0 * self.tier_def(c).damage * danger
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
            let open = self.open();
            let now = since >= 0.0 && since < gust.secs && h.zone.contains(p);
            let on = now && !crate::growth::sheltered(&area.ground, p, g.dir, open);
            on.then(|| g.dir * (gust.metres / gust.secs))
        };
        blows().unwrap_or(V2::ZERO)
    }

    /// The level of the water, 0 to 1.
    pub fn level(&self, c: &Content) -> f32 {
        let area = c.area(self.area.area);
        area.map_or(0.0, |a| a.waters.level(self.now, self.shift))
    }

    /// Whether I have something in my hands, and so none free.
    pub fn carries(&self) -> bool {
        self.errands.iter().any(|(i, e)| {
            let state = self.events.get(usize::from(*i)).map(|e| e.0);
            e.by == Some(self.me) && state == Some(EventState::Running)
        })
    }

    /// Whether this is done, in the story of this world.
    pub fn has_done(&self, c: &Content, key: &str) -> bool {
        key.split_once('/').is_some_and(|(area, event)| {
            let a = c.area_by_key(area);
            a.and_then(|a| a.def.event(event).map(|i| (a.def.id, i as u8)))
                .is_some_and(|k| self.story.contains_key(&k))
        })
    }

    /// Whether all of these are done: groups or events of this area, or `area/event`.
    pub fn all_done(&self, c: &Content, keys: &[String]) -> bool {
        let Some(area) = c.area(self.area.area) else {
            return false;
        };
        keys.iter().all(|k| {
            let (k, answer) = crate::content::answer(k);
            if let Some(n) = answer {
                let there = match k.split_once('/') {
                    Some((area, event)) => c.area_by_key(area).map(|a| (a, event)),
                    None => Some((area, k)),
                };
                let at = there.and_then(|(a, e)| Some((a.def.id, a.def.event(e)? as u8)));
                return at.is_some_and(|at| self.story.get(&at) == Some(&n));
            }
            if let Some(i) = area.def.event(k) {
                let e = self.events.get(i);
                return e.is_some_and(|e| e.0 == EventState::Done);
            }
            match area.def.groups.iter().position(|g| g.key == k) {
                Some(i) => self.area.cleared >> i & 1 == 1,
                None => self.has_done(c, k),
            }
        })
    }

    fn any_done(&self, c: &Content, keys: &[String]) -> bool {
        let one = |k: &String| self.all_done(c, std::slice::from_ref(k));
        keys.iter().any(one)
    }

    /// How many places of this act are behind us: those that come before the farthest fire of the
    /// campaign one has been at. (That stays, whatever fills anew in a night.)
    pub fn behind(&self, c: &Content, act: u8) -> usize {
        let been = |a: &crate::content::Area| {
            let there = |s: &AreaState| s.area == a.def.id && s.ways != 0;
            self.realm.iter().any(there) || there(&self.area)
        };
        let far = c.areas.iter().rposition(been).unwrap_or(0);
        let before = c.areas[..far].iter();
        before.filter(|a| a.def.act == act && !a.def.side).count()
    }

    /// Who is here just now for somebody at `at`, and what they have to say.
    pub fn people<'a>(&self, c: &'a Content, at: V2) -> Vec<(&'a PersonDef, Option<&'a SayDef>)> {
        let Some(area) = c.area(self.area.area) else {
            return vec![];
        };
        let mut all: Vec<&PersonDef> = area.def.people.iter().collect();
        all.retain(|p| self.all_done(c, &p.after) && !self.any_done(c, &p.until));
        all.retain(|p| p.before.is_none_or(|act| !c.released(act)));
        all.sort_by(|a, b| a.at.dist(at).total_cmp(&b.at.dist(at)));
        let mut seen = BTreeSet::new();
        all.retain(|p| seen.insert(&p.who));
        let due = |s: &&SayDef| self.all_done(c, &s.after) && (!s.fallen || self.fallen);
        let says = |p: &'a PersonDef| p.says.iter().rev().find(due);
        all.into_iter().map(|p| (p, says(p))).collect()
    }

    /// How fast a bowl fills by itself here: from 0 to 100 each second.
    pub fn hum(&self, c: &Content, at: V2) -> f32 {
        let hums = c.area(self.area.area).into_iter().flat_map(|a| &a.def.hums);
        let near = hums.filter(|h| h.at.dist(at) < h.radius && !self.any_done(c, &h.until));
        near.map(|h| h.charge).fold(0.0, f32::max)
    }

    /// Whether an event of this area can be begun now.
    pub fn ready(&self, c: &Content, event: usize) -> bool {
        let Some(area) = c.area(self.area.area) else {
            return false;
        };
        let done = |i: usize| self.events.get(i).is_some_and(|e| e.0 == EventState::Done);
        let e = area.def.events.get(event);
        e.is_some_and(|e| !done(event) && self.all_done(c, &e.after))
    }

    /// The tide of this area, if it has one, as one picture.
    pub fn tide(&self, c: &Content) -> Option<Tide> {
        let waters = &c.area(self.area.area)?.waters;
        let (rises, turns_in) = waters.next(self.now, self.shift)?;
        Some(Tide {
            level: self.level(c),
            rises,
            turns_in,
        })
    }

    /// Whether the water rises (`Some(true)`) or falls soon: what the foam shows.
    pub fn turns(&self, c: &Content) -> Option<bool> {
        c.area(self.area.area)
            .and_then(|a| a.waters.turns(self.now, self.shift))
    }

    pub fn depth(&self, c: &Content, p: V2) -> Depth {
        let area = c.area(self.area.area);
        area.map_or(Depth::Dry, |a| {
            let full = a.waters.pool(p, self.area.open);
            let least = if full { Depth::Wade } else { Depth::Dry };
            a.waters.depth(p, self.level(c)).max(least)
        })
    }

    /// What the water does to somebody at `p`: how fast they walk, and where it carries them.
    pub(crate) fn takes(&self, c: &Content, p: V2) -> (f32, V2) {
        let area = c.area(self.area.area);
        area.map_or((1.0, V2::ZERO), |a| {
            a.waters.takes(p, self.level(c), self.area.open)
        })
    }

    /// How many arms this one has, if it is one of those.
    pub fn arms(&self, c: &Content, f: &FoeView) -> Option<u8> {
        let a = c.foe(f.snap.kind)?.arms?;
        Some(a.count(f32::from(f.snap.armour) - 0.9, 126.0))
    }

    /// What goes round this one just now, and where it is: it hangs still when they are off balance
    /// or have not woken.
    pub fn orbit<'a>(
        &self,
        c: &'a Content,
        f: &FoeView,
    ) -> Option<(V2, &'a crate::content::OrbitDef)> {
        let o = c.foe(f.snap.kind)?.orbit.as_ref()?;
        let at = V2::from_angle(o.angle(self.now, f.snap.id));
        crate::content::OrbitDef::goes(f.snap.act).then(|| (f.pos + at * o.radius, o))
    }

    /// Nets that are held just now: from where to where, and what they are like.
    pub fn nets<'a>(
        &'a self,
        c: &'a Content,
    ) -> impl Iterator<Item = (V2, V2, &'a crate::content::NetDef)> {
        self.pairs.iter().filter_map(|(a, b)| {
            let (a, b) = (self.foes.get(a)?, self.foes.get(b)?);
            let net = c.foe(a.snap.kind)?.net.as_ref()?;
            let holds = |f: &FoeView| f.snap.act != Act::Stagger;
            let held = holds(a) && holds(b) && a.pos.dist(b.pos) < net.length;
            held.then_some((a.pos, b.pos, net))
        })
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
                ZoneKind::Hazard(_) | ZoneKind::Topple(_) | ZoneKind::Thing(_) => false,
            };
            slick && V2::from(z.pos).dist(p) < f32::from(z.radius) / 16.0
        })
    }

    /// Whether this one hangs out of reach just now.
    fn aloft(c: &Content, f: &FoeView, level: f32) -> bool {
        let d = c.foe(f.snap.kind);
        let lies = f.snap.act == Act::Stagger;
        d.is_some_and(|d| !lies && (d.below || d.aloft && level > crate::tide::HIGH))
    }

    /// Who sees whoever stands at `p`, so that they grow a crust.
    pub fn gazes<'a>(
        &'a self,
        c: &'a Content,
        p: V2,
    ) -> impl Iterator<Item = (&'a FoeView, &'a crate::content::GazeDef)> {
        let area = c.area(self.area.area);
        self.foes.values().filter_map(move |f| {
            let g = c.foe(f.snap.kind)?.gaze.as_ref()?;
            let sees = |a: &crate::content::Area| a.ground.sees(f.pos, p, self.open());
            let calm = f.is_calm() || f.snap.act == Act::Stagger;
            (!calm && f.pos.dist(p) < g.reach && area.is_some_and(sees)).then_some((f, g))
        })
    }

    /// Health that this attack of this enemy costs at the level of the area.
    pub fn damage(&self, c: &Content, enemy: EnemyId, kind: u8, attack: u8) -> f32 {
        let elite = self.foes.get(&enemy).is_some_and(|f| f.snap.elite);
        let base = attack_def(c, kind, attack).map_or(0.0, |a| a.damage);
        let boss = c.foe(kind).is_some_and(|d| d.is_boss());
        let more = self.friends.values().filter(|f| f.state.is_some()).count();
        // (He has one blow for each of them, so it has to count.)
        let size = match (boss, elite) {
            (true, _) => 1.0 + 0.15 * more as f32,
            (_, true) => 1.35,
            _ => 1.0,
        };
        base * self.hits(c) * size
    }
}

pub fn attack_def(c: &Content, kind: u8, attack: u8) -> Option<&AttackDef> {
    c.foe(kind)?.attacks.get(usize::from(attack))
}
