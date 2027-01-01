//! One enemy: what it wants, how it moves, how it attacks.
//!
//! What makes kinds different is in the data: a list of habits ([`Mind`]) and of attacks. The code
//! here knows no kind by name. An enemy announces every attack and then no longer changes its aim,
//! so that whoever sees it coming can get out of the way.

use knell_protocol::{Act, Angle, EnemyId, EnemySnap, ServerMsg};

use crate::breaks::Open;
use crate::content::Burden;
use crate::content::{AttackDef, FoeDef, Mind, Strike, Where};
use crate::fair::{self, Coming, Runner, Yard};
use crate::geom::{Rng, V2, turn, v2};
use crate::ground::{Flow, Ground};
use crate::tide::{Depth, Waters};

/// How much one player is attacked at the same time (`AttackDef::near` and `far`): however many
/// stand around them, a few strike and the others wait.
pub const NEAR: i32 = 6;
pub const FAR: i32 = 3;
/// So many times as much may be on its way to them: whoever has a turn has to get there first, and there is no lull while
/// they walk.
const COMING: i32 = 2;
/// Seconds between the beginnings of two attacks on the same player, at least.
const GAP: f32 = 0.25;
/// A blow that is announced for so long is a heavy one.
pub const HEAVY: f32 = 0.9;
/// Seconds between the beginnings of two heavy blows of ordinary enemies at the same player, or at
/// friends who stand as near to each other as this. (Bosses and light blows do not wait for it.)
const HEAVIES: f32 = 1.0;
const TOGETHER: f32 = 6.0;
/// Near enough to the last letter to wipe it out.
const WIPES: f32 = 1.1;
/// So much faster than they walk do they gather.
const GATHERS: f32 = 1.7;
/// How far ahead of a running target blows are aimed, as a part of the time until they land.
const AHEAD: f32 = 0.45;
/// So much faster than usual when it is one's turn.
const RUSH: f32 = 1.4;
/// Seconds to get into reach once it is one's turn.
const PATIENCE: f32 = 3.0;
pub const RISE: f32 = 0.9;
/// And whoever comes for the first time, whom nobody can strike meanwhile: quicker, or fights would take longer.
pub const COMES: f32 = 0.8;
/// How long a boss takes to stand up when somebody comes.
const GETS_UP: f32 = 2.7;
const CHANGE: f32 = 1.6;
/// How fast one is in torn ground.
pub const FURROW: f32 = 0.6;

#[derive(Debug, Clone)]
pub struct Foe {
    pub id: EnemyId,
    /// Index into `Content::foes`.
    pub def: usize,
    pub group: usize,
    pub elite: bool,
    pub pos: V2,
    /// Radians.
    pub face: f32,
    pub hp: f32,
    pub hp_max: f32,
    pub armour: f32,
    pub armour_max: f32,
    pub act: Act,
    /// Seconds since `act` began, and until it ends (0: by itself never).
    pub since: f32,
    pub until: f32,
    pub attack: usize,
    /// Where the announced blow comes from, its direction and its places.
    pub from: V2,
    pub dir: V2,
    pub marks: Vec<V2>,
    pub awake: bool,
    pub phase: usize,
    pub target: Option<usize>,
    /// Damage done by each player, fading.
    pub anger: [f32; 8],
    pub haste: f32,
    /// Seconds it will burn on (a boss: for ever).
    pub lit: Option<f32>,
    /// Who has called it.
    pub owner: Option<EnemyId>,
    /// Does not end with that one.
    pub stays: bool,
    /// Seconds somebody has stood in it (a hole); 1 for a runner who has given the alarm.
    pub(crate) filled: f32,
    /// An attack it has been told to make, and where to.
    pub order: Option<(usize, V2)>,
    /// Where its dash has begun: what it has done on the way comes when it ends.
    pub dashed: Option<V2>,
    pub burden: Option<Burden>,
    /// It is a stump: becomes this kind (index) again after so many seconds, with this part of its
    /// health.
    pub becomes: Option<(usize, f32, f32)>,
    /// Has died once already, and brings nothing more.
    pub spent: bool,
    /// Dead, but for its last attack; who has done it.
    pub dying: Option<Option<usize>>,
    /// Closes this passage of the area.
    pub root: Option<usize>,
    /// Whom it rides on.
    pub host: Option<EnemyId>,
    /// How many have died beside it.
    pub fed: u8,
    /// Blows with which it has taken something, since it last counted.
    pub weighs: u8,
    /// Where an odd habit wants to go.
    pub(crate) aim: V2,
    /// Stagger it has taken, fading.
    off: f32,
    pub(crate) home: V2,
    /// Its health when it last sat down on a post.
    pub(crate) sat: f32,
    cooldowns: Vec<f32>,
    /// Which attack comes next, when it is our turn, and for how long it has been.
    pub(crate) turn: Option<(usize, f32)>,
    /// Since its last attack.
    pub waited: f32,
    /// Seconds before the next attack.
    pause: f32,
    /// What its phase begins with, until that has been struck: a stagger only puts it off.
    next: Option<usize>,
    /// Which way it circles.
    pub(crate) side: f32,
    think: f32,
    /// Out of reach just now.
    pub(crate) aloft: bool,
    /// Is on its way out of the ground for the first time.
    pub comes: bool,
    /// Attacks since it last lay down.
    bouts: u8,
    /// Has gone somewhere else with this high water.
    pub(crate) moved: bool,
    /// Seconds before water throws it off balance again.
    soaked: f32,
    /// Somebody hangs on its rope.
    pub(crate) ties: bool,
    /// Its place in the boat, and which way that goes (`crew.rs`).
    pub(crate) seat: Option<(V2, f32)>,
    /// Where it waits until its pack comes (`pack.rs`).
    pub(crate) slot: Option<V2>,
    /// On the players' side (`errand.rs` moves it).
    pub(crate) friend: bool,
    /// Can go straight to the target; can see it.
    walks: bool,
    sees: bool,
    boss: bool,
    /// A boss has more armour and stands more firmly before more players: so many times.
    stout: f32,
    /// What it is worth to whoever beats it: less, if it is one of more than there would be for one alone.
    pub worth: f32,
    /// Seconds in a place nobody can get to.
    pub walled: f32,
}

/// A player, as enemies see them.
#[derive(Debug, Clone, Copy)]
pub struct Prey {
    pub pos: V2,
    pub face: f32,
    /// Metres a second.
    pub vel: V2,
    /// Is about to strike.
    pub strikes: bool,
    /// Is dodging.
    pub rolls: bool,
}

impl Prey {
    /// Where one aims to hit somebody who runs on as they do now. Announced like every blow: who turns or dodges is not there.
    fn soon(&self, windup: f32) -> V2 {
        ahead_of(self.pos, self.vel, windup)
    }
}

/// Where somebody is aimed at who is at `pos` and runs like this, by a blow with this wind-up.
pub fn ahead_of(pos: V2, vel: V2, windup: f32) -> V2 {
    pos + vel.at_most(5.0) * (windup * AHEAD).min(0.4)
}

/// Another enemy, as it was at the beginning of the step.
#[derive(Debug, Clone, Copy)]
pub struct Mate {
    pub id: EnemyId,
    pub group: usize,
    pub owner: Option<EnemyId>,
    pub pos: V2,
    pub face: f32,
    /// Could take a rider.
    pub carries: bool,
    pub def: usize,
    pub radius: f32,
    pub weight: f32,
    pub awake: bool,
    pub buried: bool,
    pub posed: bool,
    pub hurt: bool,
    /// Can be frightened.
    pub shy: bool,
    pub thing: bool,
}

/// ([`Foe::tempo`])
const CROWDED: f32 = 0.6;
/// The same for ordinary enemies; and so much harder is each of them thrown off its feet for each further player, or four
/// who strike at once would never let any of them come to a blow.
const PACKED: f32 = 0.7;
const STEADY: f32 = 1.0;
/// So many times as fast they get to their place in the boat.
const SEATED: f32 = 2.2;
/// So far beside the wind one is out of it, in radians.
const LEE: f32 = 0.42;

/// Everything around an enemy.
pub struct Around<'a> {
    /// What the players could do about a blow.
    pub yard: Yard<'a>,
    pub runners: &'a [Option<Runner>; 8],
    pub ground: &'a Ground,
    pub open: Open,
    pub prey: &'a [Option<Prey>; 8],
    pub flows: &'a [Option<Flow>; 8],
    pub mates: &'a [Mate],
    /// Torn ground, as lines and half widths.
    pub furrows: &'a [(V2, V2, f32)],
    /// Who holds a net with whom.
    pub nets: &'a [(EnemyId, EnemyId)],
    /// Groups that strike in time (`beat.rs`).
    pub times: &'a [crate::beat::Time],
    pub waters: &'a Waters,
    pub level: f32,
    pub at: u32,
    pub dt: f32,
    /// Where the wind blows to, in radians.
    pub gale: f32,
    /// Posts to sit on.
    pub perches: &'a [V2],
}

/// Who is being attacked by how much, and all that is on its way.
#[derive(Debug, Default)]
pub struct Turns<'c> {
    /// (`fair.rs`)
    pub coming: Vec<Coming<'c>>,
    /// How many have been looked at in this step.
    pub looked: u32,
    /// Where players will go now because of what has just been announced.
    pub heads: [Option<V2>; 8],
    near: [i32; 8],
    far: [i32; 8],
    /// Of these, those that have begun to strike.
    now: [(i32, i32); 8],
    /// Seconds until the next attack on them may begin.
    pub gap: [f32; 8],
    /// The same for the next heavy one.
    pub lull: [f32; 8],
}

/// What an enemy does to the world.
pub enum Deed {
    Say(ServerMsg),
    /// Its attack comes down now.
    Lands,
    /// A dash is over; it has begun here.
    Dashed(V2),
    /// Its dash has run into something, or stumbled.
    Falls(f32),
}

impl Foe {
    #[allow(clippy::too_many_arguments)]
    /// Whether somebody who can be frightened stands between it and its target.
    fn drives(&self, a: &Around, radius: f32) -> f32 {
        let Some(p) = self.prey(a) else { return 0.0 };
        let to = p.pos - self.pos;
        let between = |m: &&Mate| {
            let off = m.pos - self.pos;
            m.shy && off.len() < radius.min(to.len()) && off.unit().dot(to.unit()) > 0.75
        };
        if a.mates.iter().any(|m| between(&m)) {
            1.0
        } else {
            0.0
        }
    }

    pub fn new(
        id: EnemyId,
        def: usize,
        d: &FoeDef,
        group: usize,
        pos: V2,
        (hp, elite): (f32, bool),
        rng: &mut Rng,
    ) -> Self {
        let size = if elite { 1.8 } else { 1.0 };
        Self {
            id,
            def,
            group,
            elite,
            pos,
            // (A boss looks down the screen, to where one comes from.)
            face: match rng.range(0.0, std::f32::consts::TAU) {
                _ if d.is_boss() => std::f32::consts::FRAC_PI_2,
                any => any,
            },
            hp: d.hp * size * hp,
            hp_max: d.hp * size * hp,
            armour: d.armour
                * size
                * d.arms
                    .map_or(1.0, |a| f32::from(a.first) / f32::from(a.most.max(1))),
            armour_max: d.armour * size,
            act: Act::Idle,
            since: 0.0,
            until: 0.0,
            attack: 0,
            from: pos,
            dir: v2(1.0, 0.0),
            marks: Vec::new(),
            awake: false,
            phase: 0,
            target: None,
            anger: [0.0; 8],
            haste: 0.0,
            lit: None,
            owner: None,
            stays: false,
            filled: 0.0,
            order: None,
            dashed: None,
            burden: None,
            becomes: None,
            spent: false,
            dying: None,
            root: None,
            host: None,
            fed: 0,
            weighs: 0,
            aim: V2::ZERO,
            off: 0.0,
            home: pos,
            sat: d.hp * size * hp,
            cooldowns: d
                .attacks
                .iter()
                .map(|a| a.cooldown * rng.range(0.0, 0.35))
                .collect(),
            turn: None,
            waited: rng.range(0.0, 1.0),
            pause: rng.range(0.0, 0.5),
            next: None,
            side: if rng.unit() < 0.5 { -1.0 } else { 1.0 },
            think: rng.range(0.0, 0.3),
            walks: true,
            sees: true,
            boss: d.is_boss(),
            stout: 1.0,
            worth: 1.0,
            walled: 0.0,
            friend: d.friend,
            aloft: false,
            comes: false,
            bouts: 0,
            moved: false,
            soaked: 0.0,
            ties: false,
            seat: None,
            slot: None,
        }
    }

    pub fn begin(&mut self, act: Act, secs: f32) {
        (self.act, self.since, self.until) = (act, 0.0, secs);
        self.comes = false;
    }

    /// Comes out of the ground, for everybody to see. Until it is there it can neither strike nor be struck.
    pub fn come(&mut self) {
        self.begin(Act::Rise, COMES);
        self.comes = true;
    }

    /// Can't be hit.
    pub fn untouchable(&self) -> bool {
        self.friend
            || self.aloft
            || self.comes && self.act == Act::Rise
            || matches!(self.act, Act::Hidden | Act::Change | Act::Riding)
            || self.dying.is_some()
    }

    pub fn friend_of_players(&self) -> bool {
        self.friend
    }

    /// Is no thing any more, but an enemy with its mind on the players.
    pub fn unmask(&mut self) {
        self.awake = true;
        self.waited = 0.0;
        self.pause = 0.0;
        self.begin(Act::Move, 0.0);
    }

    /// Notices the players. (One under the ground takes its time.)
    pub fn wake(&mut self, rng: &mut Rng) {
        if self.awake || self.act == Act::Posed {
            return;
        }
        self.awake = true;
        if self.act == Act::Hidden {
            self.until = self.since + rng.range(0.05, 1.3);
        } else if self.boss {
            // Gets up first, so that nobody is run over while still looking.
            self.begin(Act::Change, GETS_UP);
        } else {
            self.begin(Act::Move, 0.0);
        }
    }

    /// What goes round it, and where that is.
    pub(crate) fn orbits<'c>(
        &self,
        d: &'c FoeDef,
        at: u32,
    ) -> Option<(&'c crate::content::OrbitDef, f32)> {
        let o = d.orbit.as_ref()?;
        crate::content::OrbitDef::goes(self.act).then(|| (o, o.angle(f64::from(at), self.id)))
    }

    pub fn snap(&self, d: &FoeDef) -> EnemySnap {
        let part = |v: f32, max: f32, top: f32| {
            if v <= 0.0 {
                0
            } else {
                (v / max * top).ceil().clamp(1.0, top) as u8
            }
        };
        let guards = d.mind.iter().any(|m| matches!(m, Mind::Guard { .. }));
        EnemySnap {
            id: self.id,
            kind: d.id,
            burden: self.burden.map_or(0, |b| b as u8),
            pos: self.pos.into(),
            face: Angle::new(self.face),
            hp: part(self.hp, self.hp_max, 255.0).max(1),
            act: if self.act == Act::Move && guards {
                Act::Guard
            } else {
                self.act
            },
            attack: self.attack as u8,
            since: (self.since * 50.0).min(255.0) as u8,
            armour: part(self.armour, self.armour_max.max(1.0), 126.0),
            lit: self.lit.is_some(),
            elite: self.elite,
        }
    }

    /// Whether its shield is between it and a blow that goes in direction `dir`. The part of the
    /// damage that comes through.
    pub fn guarded(&self, d: &FoeDef, dir: V2) -> Option<f32> {
        if !self.awake || self.act != Act::Move {
            return None;
        }
        d.mind.iter().find_map(|m| match m {
            Mind::Guard { degrees, through } => {
                let off = turn(self.face, (-dir).angle()).abs();
                (off < degrees.to_radians() / 2.0).then_some(*through)
            }
            _ => None,
        })
    }

    /// Takes stagger; `true` if this throws it off balance.
    pub fn shake(&mut self, d: &FoeDef, by: f32) -> bool {
        self.off += by;
        let size = if self.elite { 1.5 } else { 1.0 };
        let falls = self.off >= d.poise * size * self.stout && self.act != Act::Stagger;
        if falls {
            self.off = 0.0;
        }
        falls
    }

    pub fn stagger(&mut self, secs: f32) {
        self.dashed = None;
        self.turn = None;
        self.aloft = false;
        // (What a phase begins with is still to come.)
        self.begin(Act::Stagger, secs);
    }

    /// More arms, or fewer: each is a part of its armour.
    pub(crate) fn grows(&mut self, most: u8, by: i8) {
        let one = self.armour_max / f32::from(most.max(1));
        self.armour = (self.armour + one * f32::from(by)).clamp(0.0, self.armour_max);
        // (Not a crumb of one.)
        if self.armour < one * 0.05 {
            self.armour = 0.0;
        }
    }

    /// The next phase begins now, if its health says so.
    pub fn next_phase(&mut self, d: &FoeDef) -> bool {
        let next = d.phases.get(self.phase + 1);
        let Some(p) = next.filter(|p| self.hp < self.hp_max * p.below) else {
            return false;
        };
        self.phase += 1;
        self.armour = self.armour.max(self.armour_max * p.armour);
        self.turn = None;
        self.next = p.first.as_ref().and_then(|k| index(d, k));
        (self.off, self.pause) = (0.0, 0.0);
        if p.lit {
            self.lit = Some(f32::INFINITY);
        }
        self.begin(Act::Change, CHANGE);
        true
    }

    /// Counts what this one takes of the players' attention.
    pub fn count<'c>(&self, d: &'c FoeDef, turns: &mut Turns<'c>) {
        if matches!(self.act, Act::Windup | Act::Strike) {
            let at = d.attack(self.attack);
            // (A dash that has begun: from where it did.)
            let lands = match self.act {
                Act::Windup => self.until - self.since,
                _ => -self.since,
            };
            turns
                .coming
                .extend(self.sends(at, self.from, self.dir, &self.marks, lands));
        }
        let busy = matches!(self.act, Act::Windup | Act::Strike).then_some(self.attack);
        if let (Some(t), Some(a)) = (self.target, busy.or(self.turn.map(|t| t.0))) {
            turns.near[t] += i32::from(d.attack(a).near);
            turns.far[t] += i32::from(d.attack(a).far);
            if busy.is_some() {
                turns.now[t].0 += i32::from(d.attack(a).near);
                turns.now[t].1 += i32::from(d.attack(a).far);
            }
        }
    }

    /// One step. The order matters for who gets the next turn: those who have waited longest first.
    pub fn step<'c>(
        &mut self,
        d: &'c FoeDef,
        a: &Around,
        turns: &mut Turns<'c>,
        rng: &mut Rng,
        mut out: impl FnMut(Deed),
    ) {
        let dt = a.dt;
        self.since += dt;
        self.waited += dt;
        self.haste = (self.haste - dt).max(0.0);
        self.off = (self.off - d.poise * 0.35 * dt).max(0.0);
        let quick = self.quick(d);
        let tempo = self.tempo(a);
        for c in &mut self.cooldowns {
            *c -= dt * quick * tempo;
        }
        for x in &mut self.anger {
            *x *= 1.0 - 0.15 * dt;
        }
        if self.gasps(d, a) && self.act == Act::Stagger {
            return;
        }
        let high = d.aloft && a.level > crate::tide::HIGH;
        self.aloft = (high || d.below) && self.act != Act::Stagger;
        if d.moves > 0.0 {
            self.moves(d, a, rng);
        }
        self.soaked -= dt;
        let wet = || a.waters.wet(self.pos, a.level, a.open);
        if d.soaks > 0.0 && self.awake && self.soaked <= 0.0 && wet() {
            self.soaked = d.soaks + 5.0;
            return out(Deed::Falls(d.soaks));
        }
        let over = self.until > 0.0 && self.since >= self.until;
        match self.act {
            // (Whoever is frightened runs, awake or not.)
            Act::Idle if self.order.is_some() && d.startles.is_some() => {
                self.awake = true;
                self.begin(Act::Move, 0.0);
            }
            Act::Idle => {}
            Act::Posed => self.wait(d, a),
            Act::Riding => self.ride(a),
            Act::Hopping => {
                let left = (self.until - self.since).max(dt);
                self.pos += (self.aim - self.pos) * (dt / left).min(1.0);
                if over {
                    (self.pos, self.sat) = (self.aim, self.hp);
                    self.begin(Act::Move, 0.0);
                }
            }
            Act::Hidden if !self.awake => {}
            Act::Hidden => self.burrow(d, a, quick),
            Act::Rise | Act::Stagger | Act::Recover | Act::Change if over => {
                self.begin(Act::Move, 0.0);
            }
            Act::Windup => {
                // Steps up to where the blow comes from.
                let left = (self.until - self.since).max(dt);
                self.pos += (self.from - self.pos) * (dt / left).min(1.0);
                if d.attack(self.attack).wiped
                    && let Some(last) = self.marks.last()
                {
                    let written = self.marks.len() as f32 * crate::content::LETTER;
                    let there = |p: &Prey| p.pos.dist(*last) < WIPES;
                    let now = self.since >= written && self.since - dt < written;
                    if now && a.prey.iter().flatten().any(there) {
                        return out(Deed::Falls(1.6));
                    }
                }
                if over {
                    self.pos = self.from;
                    self.next = self.next.filter(|i| *i != self.attack);
                    self.begin(Act::Strike, d.attack(self.attack).active);
                    out(Deed::Lands);
                }
            }
            Act::Strike => {
                let at = d.attack(self.attack);
                if let Strike::Dash { length, .. } = at.strike {
                    let from = *self.dashed.get_or_insert(self.pos);
                    let by = self.dir * (length / at.active * dt);
                    let to = self.goes(d, a, by);
                    // (Sliding along a wall is no crash.)
                    let ahead = (to - self.pos).dot(self.dir);
                    let stopped = ahead < by.len() * 0.4;
                    let trips = at.trips.filter(|_| {
                        let crosses = |f: &(V2, V2, f32)| {
                            let along = (f.1 - f.0).unit().dot(self.dir).abs();
                            let near = crate::geom::on_segment(to, f.0, f.1).dist(to) < f.2;
                            near && along < 0.77 && to.dist(from) > 2.0
                        };
                        a.furrows.iter().any(crosses)
                    });
                    self.pos = to;
                    if let Some(secs) = trips.or(at.crash.filter(|_| stopped)) {
                        self.dashed = None;
                        out(Deed::Dashed(from));
                        out(Deed::Falls(secs));
                    }
                }
                if over {
                    if let Some(from) = self.dashed.take() {
                        out(Deed::Dashed(from));
                    }
                    match at.then.as_ref().and_then(|k| index(d, k)) {
                        Some(next) if self.prey(a).is_some() => {
                            let goal = self
                                .prey(a)
                                .map_or(self.pos, |p| p.soon(d.attack(next).windup));
                            if !self.announce(d, a, next, goal, (rng, turns), &mut out) {
                                self.begin(Act::Recover, d.attack(next).recover);
                            }
                        }
                        _ => self.begin(Act::Recover, at.recover),
                    }
                    self.bouts += 1;
                    if let Some((_, secs)) = d.tires.filter(|t| self.bouts >= t.0) {
                        self.bouts = 0;
                        out(Deed::Falls(secs));
                    }
                }
            }
            Act::Move | Act::Guard => self.go(d, a, turns, rng, out),
            _ => {}
        }
    }

    fn prey(&self, a: &Around) -> Option<Prey> {
        self.target.and_then(|t| a.prey[t])
    }

    /// How much faster than usual it is just now.
    pub(crate) fn quick(&self, d: &FoeDef) -> f32 {
        let haste = if self.haste > 0.0 { 1.35 } else { 1.0 };
        let burns = d.tinder.filter(|_| self.lit.is_some());
        haste * burns.map_or(1.0, |t| t.speed)
    }

    /// (Whoever comes in the middle finds the same part of its armour left.)
    pub(crate) fn stands_against(&mut self, players: usize) {
        if self.boss {
            let stout = 1.0 + crate::run::BOSSES * players.saturating_sub(1) as f32;
            self.armour *= stout / self.stout;
            self.armour_max *= stout / self.stout;
            self.stout = stout;
        } else {
            self.stout = 1.0 + STEADY * players.saturating_sub(1) as f32;
        }
    }

    /// How much sooner a boss strikes again when there are several to strike at: each of four
    /// should have as much to do as one alone. (What is on its way is still counted, `fair.rs`.)
    fn tempo(&self, a: &Around) -> f32 {
        let more = a.prey.iter().flatten().count().saturating_sub(1);
        if self.boss {
            1.0 + CROWDED * more as f32
        } else {
            1.0 + PACKED * more as f32
        }
    }

    /// As far as walls let it. (Those that fly know none.)
    fn goes(&self, d: &FoeDef, a: &Around, by: V2) -> V2 {
        if d.flies {
            return self.pos + by;
        }
        let to = a.ground.go(self.pos, by, d.radius, a.open, d.leaps);
        // (Those who live in the water turn at the shore.)
        let lives = self.has(d, |m| matches!(m, Mind::Water {}));
        let leaves = lives && a.waters.depth(to, a.level) == Depth::Dry;
        let wet = |p| a.waters.wet(p, a.level, a.open);
        let leaves = leaves || d.soaks > 0.0 && wet(to) && !wet(self.pos);
        if leaves { self.pos } else { to }
    }

    /// Pretends to be a thing, until it is worth it.
    fn wait(&mut self, d: &FoeDef, a: &Around) {
        let near = d.mind.iter().find_map(|m| match m {
            Mind::Pose { near, .. } => Some(*near),
            _ => None,
        });
        let near = near.unwrap_or(3.0);
        // Nobody left to hide among: it gives itself away in the end.
        let alone = !a.mates.iter().any(|m| m.group == self.group && !m.posed);
        let prey = |p: &Prey| p.pos.dist(self.pos) < near;
        if a.prey.iter().flatten().any(prey) || alone && self.since > 6.0 {
            self.unmask();
        } else if !alone {
            self.since = self.since.min(5.0);
        }
    }

    /// Under the ground, on the way to the target.
    fn burrow(&mut self, d: &FoeDef, a: &Around, quick: f32) {
        let mind = d.mind.iter().find_map(|m| match m {
            Mind::Burrow { speed, .. } => Some(*speed),
            _ => None,
        });
        // (Until: it lay there from the beginning, and comes out where it is.)
        if self.until > 0.0 || mind.is_none() {
            if self.since >= self.until {
                self.begin(Act::Rise, RISE);
            }
            return;
        }
        let Some(p) = self.prey(a) else {
            return self.begin(Act::Rise, RISE);
        };
        let to = p.pos - self.pos;
        if to.len() < 2.2 || self.since > 6.0 {
            self.face = to.angle();
            self.waited = 0.0;
            self.begin(Act::Rise, RISE);
        } else {
            let way = self.way(a, p.pos) * (mind.unwrap_or(0.0) * quick * a.dt);
            let next = a.ground.slide(self.pos, way, d.radius, a.open);
            let sand = self.has(d, |m| matches!(m, Mind::Burrow { sand: true, .. }));
            if sand && !a.waters.sand(next) {
                // Stone: this is as far as it gets down there.
                // (And it goes a bit on foot before it dives again.)
                self.waited = 0.0;
                return self.begin(Act::Rise, RISE);
            }
            self.pos = next;
        }
    }

    /// Which way leads to `goal`, which is where the target is.
    pub(crate) fn way(&self, a: &Around, goal: V2) -> V2 {
        let straight = (goal - self.pos).unit();
        if self.walks {
            return straight;
        }
        let flow = self.target.and_then(|t| a.flows[t].as_ref());
        flow.and_then(|f| f.next(self.pos)).unwrap_or(straight)
    }

    fn look(&mut self, d: &FoeDef, a: &Around) {
        // The nearest, but rather the one who hurts it, and not all the same one.
        let score = |i: usize, p: &Prey| {
            let stay = if self.target == Some(i) { 1.5 } else { 0.0 };
            p.pos.dist(self.pos) - stay - (self.anger[i] / d.hp * 6.0).min(5.0)
        };
        let all = a
            .prey
            .iter()
            .enumerate()
            .filter_map(|(i, p)| Some((i, p.as_ref()?)));
        let best = all.min_by(|x, y| score(x.0, x.1).total_cmp(&score(y.0, y.1)));
        self.target = best.map(|(i, _)| i);
        if let Some((_, p)) = best {
            let water = d.swims || a.waters.dry(self.pos, p.pos, a.level);
            self.walks = d.flies || water && a.ground.clear(self.pos, p.pos, 0.3, a.open);
            self.sees = d.flies || a.ground.sees(self.pos, p.pos, a.open);
        }
    }

    /// On its feet and awake: chooses what to do and moves.
    fn go<'c>(
        &mut self,
        d: &'c FoeDef,
        a: &Around,
        turns: &mut Turns<'c>,
        rng: &mut Rng,
        out: impl FnMut(Deed),
    ) {
        self.think -= a.dt;
        if self.think <= 0.0 || self.prey(a).is_none() {
            self.think = rng.range(0.25, 0.45);
            self.look(d, a);
            if rng.unit() < 0.06 {
                self.side = -self.side;
            }
            self.turn = self.turn.filter(|_| self.target.is_some());
        }
        let (Some(t), Some(prey)) = (self.target, self.prey(a)) else {
            self.turn = None;
            return;
        };
        if let Some((i, goal)) = self.order.take() {
            self.turn = None;
            let must = d.attack(i).ends || d.startles.is_some() || d.counts.is_some();
            if !self.announce(d, a, i, goal, (rng, turns), out) && must {
                // (It has to be, a little later.)
                self.order = Some((i, goal));
            }
            return;
        }
        let to = prey.pos - self.pos;
        let dist = to.len();
        let quick = self.quick(d);
        if d.arms.is_some() {
            // For how long it has had none.
            self.filled = if self.armour > 0.0 {
                0.0
            } else {
                self.filled + a.dt
            };
        }
        if let Some((seat, face)) = self.seat {
            self.turn = None;
            let vel = (seat - self.pos).at_most(1.0) * (d.speed * SEATED);
            self.pos = self.goes(d, a, vel * a.dt);
            return self.turns_to(d, V2::from_angle(face), a.dt);
        }
        if let Some(slot) = self.slot {
            // With the others, not alone. (At a run: whoever is still on the way is no danger.)
            self.turn = None;
            let off = slot - self.pos;
            let straight = d.flies || a.ground.clear(self.pos, slot, d.radius, a.open);
            let way = if straight {
                off.at_most(1.0)
            } else {
                self.way(a, prey.pos)
            };
            let vel = way * (d.speed * quick * GATHERS) + self.room(d, a);
            self.pos = self.goes(d, a, vel * a.dt);
            return self.turns_to(d, if off.len() < 2.0 { to } else { vel }, a.dt);
        }
        if self.hops(d, a, rng) {
            return;
        }
        self.pause -= a.dt * quick * self.tempo(a);

        // Is it our turn?
        if let Some((_, for_)) = &mut self.turn {
            *for_ += a.dt;
            if *for_ > PATIENCE && a.times.iter().all(|t| t.group != self.group) {
                // (Nor does it wait for ever for what a phase begins with.)
                (self.turn, self.next) = (None, None);
                self.pause = 0.8;
            }
        }
        let heeds = self.heeds(d, &prey, dist) && !self.would_ride(d, a);
        if !heeds {
            self.turn = None;
        }
        // (Those who strike on a beat do so all together.)
        let gap =
            |turns: &Turns| turns.gap[t] <= 0.0 || a.times.iter().any(|x| x.group == self.group);
        if heeds && self.turn.is_none() && self.pause <= 0.0 && (self.boss || gap(turns)) {
            let pick = self.next.or_else(|| self.choose(d, a, dist, rng));
            if let Some(i) = pick {
                let at = d.attack(i);
                let (near, far) = (i32::from(at.near), i32::from(at.far));
                if turns.near[t] + near <= NEAR * COMING && turns.far[t] + far <= FAR * COMING {
                    turns.near[t] += near;
                    turns.far[t] += far;
                    self.turn = Some((i, 0.0));
                } else {
                    self.pause = 0.15;
                }
            }
        }
        if let Some((i, _)) = self.turn {
            let at = d.attack(i);
            // (With the wind, not at somebody.)
            let goal = if at.wind {
                self.pos + V2::from_angle(a.gale) * dist
            } else if at.wild > 0.0 {
                let by = rng.range(-0.5, 0.5) * at.wild.to_radians();
                self.pos + V2::from_angle(to.angle() + by) * dist
            } else {
                prey.soon(at.windup)
            };
            let blind = at.wind
                || matches!(
                    at.strike,
                    Strike::Turn {} | Strike::Drive { .. } | Strike::Sluice {}
                );
            let faces = blind || turn(self.face, to.angle()).abs() < 0.45;
            let reach = dist <= at.range[1] + 0.35 && dist >= at.range[0] - 0.3;
            let (near, far) = (i32::from(at.near), i32::from(at.far));
            let room = turns.now[t].0 + near <= NEAR && turns.now[t].1 + far <= FAR;
            let heavy = !self.boss && at.windup >= HEAVY && at.damage > 0.0;
            let room = room && !(heavy && turns.lull[t] > 0.0);
            // (What hurts nobody need not wait for its helpers' blows.)
            let gap = gap(turns) || self.boss && at.damage <= 0.0;
            if reach && self.sees && faces && room && gap && self.in_time(d, a, i) {
                self.turn = None;
                if !self.announce(d, a, i, goal, (rng, turns), out) {
                    // It waits a moment, or does something else. (A boss has made up its mind.)
                    let first = d.phases.get(self.phase).and_then(|p| p.first.as_ref());
                    self.next = first.filter(|k| **k == at.key).map(|_| i);
                    self.pause = rng.range(0.12, 0.3);
                    return;
                }
                turns.now[t].0 += near;
                turns.now[t].1 += far;
                turns.gap[t] = GAP;
                for (k, p) in a.prey.iter().enumerate().filter(|_| heavy) {
                    if p.is_some_and(|p| p.pos.dist(prey.pos) < TOGETHER) {
                        turns.lull[k] = HEAVIES;
                    }
                }
                return;
            }
        }
        if self.poses(d, a) {
            self.awake = false;
            self.turn = None;
            return self.begin(Act::Posed, 0.0);
        }
        if self.dives(d, a, dist) {
            self.turn = None;
            return self.begin(Act::Hidden, 0.0);
        }
        if d.speed <= 0.0 {
            let sits = self.has(d, |m| matches!(m, Mind::Perch { .. }));
            let look = if sits { V2::from_angle(a.gale) } else { to };
            return self.turns_to(d, look, a.dt);
        }
        let (slow, carried) = if d.swims || d.flies {
            let wet = d.swims && a.waters.depth(self.pos, a.level) > Depth::Dry;
            (if wet { 1.6 } else { 1.0 }, V2::ZERO)
        } else {
            a.waters.takes(self.pos, a.level, a.open)
        };
        if carried != V2::ZERO {
            self.pos = self.goes(d, a, carried * a.dt);
        }
        if self.turn.is_none()
            && let Some(vel) = self.odd_way(d, a, &prey, rng)
        {
            if self.act == Act::Riding {
                return;
            }
            let vel = vel * slow + self.room(d, a);
            self.pos = self.goes(d, a, vel * a.dt);
            return self.turns_to(d, if dist < 9.0 { to } else { vel }, a.dt);
        }
        self.walk(d, a, prey, quick * slow);
    }

    /// Whether nobody would notice if it were a thing again.
    fn poses(&self, d: &FoeDef, a: &Around) -> bool {
        let again = d.mind.iter().find_map(|m| match m {
            Mind::Pose { again, .. } => Some(*again),
            _ => None,
        });
        let near = |p: &Prey| p.pos.dist(self.pos) < 9.0;
        let alone = !a
            .mates
            .iter()
            .any(|m| m.group == self.group && !m.posed && m.id != self.id);
        again.is_some_and(|s| self.waited > s)
            && !alone
            && self.lit.is_none()
            && !a.prey.iter().flatten().any(near)
    }

    /// Whether it goes under the ground now.
    fn dives(&self, d: &FoeDef, a: &Around, dist: f32) -> bool {
        d.mind.iter().any(|m| match m {
            Mind::Burrow { again, sand, .. } => {
                self.waited > *again && dist > 3.0 && (!sand || a.waters.sand(self.pos))
            }
            _ => false,
        })
    }

    /// The next attack, if one makes sense from here.
    fn choose(&self, d: &FoeDef, a: &Around, dist: f32, rng: &mut Rng) -> Option<usize> {
        let phase = d.phases.get(self.phase);
        let keeps = d.mind.iter().any(|m| matches!(m, Mind::Keep { .. }));
        let mates = || a.mates.iter().filter(|m| m.awake && !m.buried);
        // (Things it has called keep it from harm, not others.)
        let kept = || a.mates.iter().any(|m| m.owner == Some(self.id) && m.thing);
        let own = || a.mates.iter().filter(|m| m.owner == Some(self.id)).count();
        let weight = |(i, at): (usize, &AttackDef)| {
            let mine = phase.is_none_or(|p| p.attacks.contains(&at.key));
            if at.water.is_some_and(|w| w != (a.level > 0.5)) {
                return 0.0;
            }
            if at.tied && !self.ties || at.ties.is_some() && self.ties {
                return 0.0;
            }
            if at.ward.is_some_and(|w| w != kept()) {
                return 0.0;
            }
            if !mine || self.cooldowns[i] > 0.0 || at.lit.is_some_and(|l| l != self.lit.is_some()) {
                return 0.0;
            }
            if let Some(arms) = &d.arms {
                let has = arms.count(self.armour, self.armour_max);
                let bare = has == 0 && self.filled > arms.secs;
                if has < at.needs || at.arms < 0 && !bare {
                    return 0.0;
                }
            }
            let fits = dist >= at.range[0] - 0.3 && dist <= at.range[1] + 0.35;
            // Those who chase may choose what they can reach by going closer.
            let close = !keeps && dist > at.range[1] && dist < 7.5;
            // Whether the wind blows at them.
            let blows = || {
                let to = self.prey(a).map_or(V2::ZERO, |p| p.pos - self.pos);
                turn(a.gale, to.angle()).abs() < LEE
            };
            let sense = match at.strike {
                _ if at.wind && !blows() => 0.0,
                Strike::Turn {} if blows() => 0.0,
                Strike::Drive { radius } => self.drives(a, radius),
                Strike::Aura { radius, .. } if radius > 0.0 => {
                    let near = mates().filter(|m| m.pos.dist(self.pos) < radius);
                    let (n, hurt) = near.fold((0, 0), |(n, h), m| (n + 1, h + i32::from(m.hurt)));
                    if hurt >= 1 && n >= 3 { 1.0 } else { 0.0 }
                }
                Strike::Call { most, .. } if own() >= usize::from(most) => 0.0,
                Strike::Order { .. } if own() < 2 => 0.0,
                _ if keeps && !self.sees => 0.0,
                _ => 1.0,
            };
            at.weight
                * sense
                * if fits {
                    1.0
                } else if close {
                    0.7
                } else {
                    0.0
                }
        };
        rng.pick(d.attacks.iter().enumerate().map(weight))
    }

    /// A blow as it comes at the players. One that echoes comes twice.
    fn sends<'c>(
        &self,
        at: &'c AttackDef,
        from: V2,
        dir: V2,
        marks: &[V2],
        lands: f32,
    ) -> Vec<Coming<'c>> {
        let mut all = Coming::of(at, from, dir, marks, lands);
        let again = matches!(at.strike, Strike::Shots { .. } | Strike::Wave { .. });
        if self.burden == Some(Burden::Echoing) && !again && !at.ends {
            let secs = f32::from(crate::run::ECHO) / 1000.0;
            all.extend(Coming::of(at, from, dir, marks, lands + secs));
        }
        all
    }

    /// Whether everybody near would still get away unhurt, with this one, too.
    fn fair(a: &Around, turns: &mut Turns, new: &[Coming]) -> bool {
        if new.is_empty() {
            return true;
        }
        let near = a.runners.iter().enumerate();
        let mut near = near
            .filter_map(|(i, r)| Some((i, r.as_ref()?)))
            .filter(|(_, r)| new.iter().any(|n| n.near(r.pos)))
            .peekable();
        if near.peek().is_none() {
            return true;
        }
        if turns.looked >= fair::LOOKS {
            return false;
        }
        turns.looked += 1;
        // (Whoever stands in a corner from which there is no way even from this one alone has chosen
        // that: else nobody could ever strike at them there.)
        let mut heads = vec![];
        let fair = near.all(|(i, r)| {
            let old = turns.coming.iter().filter(|c| c.near(r.pos));
            let old: Vec<Coming> = old.cloned().collect();
            let way = a.yard.leaves_a_way(r, &old, new);
            heads.extend(way.map(|go| (i, go)));
            way.is_some() || !a.yard.way_out(r, new)
        });
        if fair {
            for (i, go) in heads {
                turns.heads[i] = Some(go);
            }
        }
        fair
    }

    /// Begins attack `i`: from now on its aim is fixed. `false`: it would leave somebody no way out,
    /// and nothing has happened.
    fn announce<'c>(
        &mut self,
        d: &'c FoeDef,
        a: &Around,
        i: usize,
        goal: V2,
        (rng, turns): (&mut Rng, &mut Turns<'c>),
        mut out: impl FnMut(Deed),
    ) -> bool {
        let at = d.attack(i);
        let to = goal - self.pos;
        let dir = if to == V2::ZERO {
            V2::from_angle(self.face)
        } else {
            to.unit()
        };
        // (Not into the target.)
        let step = at.step.min((to.len() - d.radius - 0.4).max(0.0));
        let from = if d.speed > 0.0 {
            a.ground.slide(self.pos, dir * step, d.radius, a.open)
        } else {
            self.pos
        };
        let mut all = vec![];
        if matches!(at.strike, Strike::Sluice {}) {
            all.push(goal);
        }
        if let Strike::Blast {
            at: place,
            marks,
            spread,
            ..
        } = at.strike
        {
            match place {
                Where::Ahead(m) => all.push(from + dir * m),
                Where::Target => all.push(goal),
                Where::Line => {
                    // (Across the way to it, so that one can get out on both sides.)
                    let along = dir.side() * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
                    let first = -(f32::from(marks) - 1.0) / 2.0;
                    for k in 0..marks {
                        all.push(goal + along * ((first + f32::from(k)) * spread));
                    }
                }
                Where::Around => {
                    all.push(goal);
                    for _ in 1..marks {
                        let p = rng.around(from, spread);
                        all.push(a.ground.free(p, 0.6, a.open));
                    }
                }
            }
        }
        let new = self.sends(at, from, dir, &all, at.windup);
        if !Self::fair(a, turns, &new) {
            return false;
        }
        turns.coming.extend(new);
        (self.dir, self.face, self.from, self.marks) = (dir, dir.angle(), from, all);
        self.attack = i;
        let phase = d.phases.get(self.phase);
        let pause = phase.map_or(1.0, |p| p.pause);
        self.cooldowns[i] = at.cooldown * pause * rng.range(0.85, 1.25);
        self.pause = pause * rng.range(0.1, 0.4);
        self.waited = 0.0;
        self.begin(Act::Windup, at.windup);
        out(Deed::Say(ServerMsg::Telegraph {
            at: a.at,
            windup: (at.windup * 1000.0) as u16,
            enemy: self.id,
            kind: d.id,
            attack: i as u8,
            from: self.from.into(),
            dir: Angle::new(self.dir.angle()),
            marks: self.marks.iter().map(|m| (*m).into()).collect(),
        }));
        true
    }

    fn walk(&mut self, d: &FoeDef, a: &Around, prey: Prey, quick: f32) {
        let to = prey.pos - self.pos;
        let (dist, ahead) = (to.len(), to.unit());
        let mut speed = d.speed * quick * d.phases.get(self.phase).map_or(1.0, |p| p.speed);
        // (Metres a second.)
        let mut want = V2::ZERO;
        let mut goal = None;
        let mut files = None;
        if let Some((i, _)) = self.turn {
            // Whoever may strike comes at a run.
            if !d.is_boss() {
                speed *= RUSH;
            }
            let [min, max] = d.attack(i).range;
            if dist > max - 0.1 || !self.sees {
                goal = Some(prey.pos);
            } else if dist < min {
                want += -ahead * speed;
            }
        } else if d.is_boss() {
            goal = (dist > 3.0).then_some(prey.pos);
        }
        let waits = self.turn.is_none();
        for m in &d.mind {
            match m {
                Mind::Pack { each, most } => {
                    let same = |m: &&Mate| m.def == self.def && m.awake && !m.buried;
                    let n = a
                        .mates
                        .iter()
                        .filter(same)
                        .filter(|m| m.pos.dist(self.pos) < 5.0);
                    speed *= 1.0 + (each * n.count() as f32).min(*most);
                }
                Mind::File { gap } if waits && dist > 4.5 && self.lit.is_none() => {
                    // Behind the last one that was there before us.
                    let before = |m: &&Mate| {
                        m.def == self.def && m.group == self.group && m.id < self.id && m.awake
                    };
                    let before = a.mates.iter().filter(before).max_by_key(|m| m.id);
                    if let Some(m) = before.filter(|m| m.pos.dist(self.pos) < 9.0) {
                        let off = m.pos - self.pos;
                        files = Some(off.unit() * ((off.len() - gap) * 3.0).clamp(0.0, 1.4));
                    }
                }
                Mind::Circle {
                    radius,
                    speed: part,
                } if waits => {
                    let radius = radius + below(prey.pos, self.pos);
                    if dist > radius + 1.2 || !self.sees {
                        goal = Some(prey.pos);
                    } else {
                        let off = (dist - radius).clamp(-1.0, 1.0);
                        want += ahead * (off * speed) + ahead.side() * (self.side * part * speed);
                    }
                }
                Mind::Keep { min, max } => {
                    if dist > *max || !self.sees {
                        goal = Some(prey.pos);
                    } else {
                        goal = None;
                        let off = if dist < *min { -1.0 } else { 0.0 };
                        want = ahead * (off * speed) + ahead.side() * (self.side * 0.25 * speed);
                    }
                }
                Mind::Flank {} if waits && dist < 8.0 => {
                    // Towards the side of the target it does not look to.
                    let behind = turn(prey.face, (-ahead).angle());
                    if behind.abs() < 2.4 {
                        self.side = if behind > 0.0 { -1.0 } else { 1.0 };
                        want += ahead.side() * (self.side * speed * 0.4);
                    }
                }
                Mind::Tend { behind } => {
                    let near = a
                        .mates
                        .iter()
                        .filter(|m| m.awake && m.def != self.def && !m.buried);
                    let near = near.filter(|m| m.pos.dist(self.pos) < 14.0);
                    let (n, sum) = near.fold((0.0, V2::ZERO), |(n, s), m| (n + 1.0, s + m.pos));
                    if n > 0.0 {
                        let middle = sum * (1.0 / n);
                        let place = middle + (middle - prey.pos).unit() * *behind;
                        want += (place - self.pos).at_most(1.0) * (speed * 0.7);
                    }
                }
                Mind::Stay { radius } => {
                    // Up to the edge of its place and no farther.
                    let out = self.pos - self.home;
                    if out.len() > *radius {
                        goal = None;
                        want = -out.unit() * speed;
                    }
                }
                _ => {}
            }
        }
        if let Some(g) = goal {
            want += self.way(a, g) * speed;
        }
        if self.lit.is_some() && !d.is_boss() && waits {
            // Nothing but forwards.
            want = self.way(a, prey.pos) * speed;
        }
        let torn =
            |f: &(V2, V2, f32)| crate::geom::on_segment(self.pos, f.0, f.1).dist(self.pos) < f.2;
        if !d.flies && !d.is_boss() && a.furrows.iter().any(torn) {
            speed *= FURROW;
        }
        let mut vel = want.at_most(speed);
        if let Some(f) = files {
            vel = f * speed;
        }
        vel += self.room(d, a);
        self.pos = self.goes(d, a, vel * a.dt);
        // Looks where it goes, and at the target when that is near.
        let look = if (dist < 9.0 || self.turn.is_some()) && self.sees || vel.len() < 0.3 {
            ahead
        } else {
            vel
        };
        let by = turn(self.face, look.angle());
        let most = d.turn * a.dt;
        self.face += by.clamp(-most, most);
    }

    /// Keeps a little space to the others and the players.
    fn room(&self, d: &FoeDef, a: &Around) -> V2 {
        let mut push = V2::ZERO;
        let mut from = |pos: V2, gap: f32, share: f32| {
            let off = self.pos - pos;
            let l = off.len();
            // (l = 0 is this enemy itself.)
            if l < gap && l > 1e-4 {
                push += off * ((gap - l) / gap / l * 5.0 * share);
            }
        };
        for m in a.mates.iter().filter(|m| !m.buried) {
            let share = 2.0 * m.weight / (m.weight + d.weight);
            from(m.pos, d.radius + m.radius + 0.35, share);
        }
        for p in a.prey.iter().flatten() {
            from(p.pos, d.radius + 0.5 + below(p.pos, self.pos), 1.5);
        }
        push.at_most(4.0)
    }

    /// Is pushed, by a blow. (Not while it attacks: everybody has been told where that lands.)
    pub fn push(&mut self, d: &FoeDef, ground: &Ground, open: Open, by: V2) {
        self.shift(d, ground, open, by * (1.0 / d.weight.max(0.5)));
    }

    pub fn shift(&mut self, d: &FoeDef, ground: &Ground, open: Open, by: V2) {
        if !matches!(self.act, Act::Windup | Act::Strike | Act::Riding) && d.speed > 0.0 {
            self.pos = if d.flies {
                self.pos + by
            } else {
                ground.go(self.pos, by, d.radius, open, d.leaps)
            };
        }
    }
}

/// Whoever stands below the player on the screen covers them, and keeps a little more distance.
fn below(player: V2, me: V2) -> f32 {
    let south = (me - player).unit().z.max(0.0);
    0.7 * south * south
}

fn index(d: &FoeDef, key: &str) -> Option<usize> {
    d.attacks.iter().position(|a| a.key == key)
}
