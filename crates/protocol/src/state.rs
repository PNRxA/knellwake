//! What is sent many times a second: the newest counts, older ones are left out.

use serde::{Deserialize, Serialize};

use crate::{Angle, EnemyId, List, MAX_PLAYERS, MAX_SNAPSHOT_ENEMIES, PlayerId, Pos};

macro_rules! numbered {
    ($(#[$m:meta])* $name:ident { $first:ident, $($(#[$v:meta])* $rest:ident),* $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        #[repr(u8)]
        pub enum $name { #[default] $first, $($(#[$v])* $rest),* }
        impl $name {
            const ALL: &[$name] = &[$name::$first, $($name::$rest),*];
            /// An unknown number is the first one.
            fn from_u8(n: u8) -> Self {
                Self::ALL.get(usize::from(n)).copied().unwrap_or_default()
            }
        }
    };
}

numbered! {
    /// What an enemy is doing. At most 16 of them (4 bits).
    Act {
        Idle,
        Move,
        /// The attack in `EnemySnap::attack` is announced, and has not happened yet.
        Windup,
        /// It is happening.
        Strike,
        /// After it: open to blows.
        Recover,
        /// Off balance, after a hard blow or a Pouring.
        Stagger,
        /// Under the ground. Can't be hit.
        Hidden,
        /// Coming out of the ground.
        Rise,
        /// Shield up: blows from the front do little.
        Guard,
        /// A boss between two phases. Can't be hit.
        Change,
        /// Pretends to be a thing of the place. Can be hit, and hard.
        Posed,
        /// On the back of another. Can't be hit.
        Riding,
        /// From one post to another.
        Hopping,
    }
}

numbered! {
    /// What a player is doing, for the others' screens.
    HeroAct {
        Idle,
        Run,
        Dodge,
        /// Blow 1-3 of the chain.
        Swing1,
        Swing2,
        Swing3,
        /// A skill, by its `id` in `hero.json` and not by the button it is on ([`HeroAct::skill`]).
        Skill1,
        Skill2,
        Skill3,
        Skill4,
        Skill5,
        Skill6,
        Skill7,
        Skill8,
        Skill9,
        Pour,
        Flinch,
        Downed,
        /// Kneeling beside a downed friend.
        Help,
    }
}

impl HeroAct {
    /// Using the skill with this `id`, from 1 on.
    pub fn skill(id: u8) -> Self {
        let n = (Self::Skill1 as u8).saturating_add(id.saturating_sub(1));
        Self::from_u8(n.min(Self::Skill9 as u8))
    }

    pub fn skill_id(self) -> Option<u8> {
        let n = self as u8;
        let all = Self::Skill1 as u8..=Self::Skill9 as u8;
        all.contains(&n).then(|| n - Self::Skill1 as u8 + 1)
    }
}

/// One enemy in 13 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "[u8; 13]", from = "[u8; 13]")]
pub struct EnemySnap {
    pub id: EnemyId,
    /// `id` in `foes.json`.
    pub kind: u8,
    /// What makes an elite fight differently (`Burden` in knell-sim), 0: nothing.
    pub burden: u8,
    pub pos: Pos,
    pub face: Angle,
    /// Health left, of 255. Never 0: the dead are not sent.
    pub hp: u8,
    pub act: Act,
    /// Index into the attacks of its kind, for `Windup`, `Strike` and `Recover`. Below 16.
    pub attack: u8,
    /// Since when it does so, in 1/50 s, at most 255.
    pub since: u8,
    /// Armour left, of 126.
    pub armour: u8,
    /// On fire.
    pub lit: bool,
    /// Larger and stronger than its kind.
    pub elite: bool,
}

impl From<EnemySnap> for [u8; 13] {
    fn from(e: EnemySnap) -> Self {
        let [i, j] = e.id.0.to_le_bytes();
        let [a, b, c, d] = e.pos.into();
        [
            i,
            j,
            e.kind,
            a,
            b,
            c,
            d,
            e.face.0,
            e.hp,
            e.act as u8 | e.attack << 4,
            e.since,
            (e.armour.min(126) / 2) | (u8::from(e.lit) << 6) | (u8::from(e.elite) << 7),
            e.burden,
        ]
    }
}

impl From<[u8; 13]> for EnemySnap {
    fn from([i, j, kind, a, b, c, d, face, hp, act, since, armour, burden]: [u8; 13]) -> Self {
        Self {
            id: EnemyId(u16::from_le_bytes([i, j])),
            kind,
            burden,
            pos: [a, b, c, d].into(),
            face: Angle(face),
            hp,
            act: Act::from_u8(act & 15),
            attack: act >> 4,
            since,
            armour: (armour & 63) * 2,
            lit: armour & 64 != 0,
            elite: armour > 127,
        }
    }
}

/// What a player tells about themselves, in 16 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(into = "[u8; 16]", from = "[u8; 16]")]
pub struct PlayerState {
    pub pos: Pos,
    /// Velocity in 1/8 m/s.
    pub vel: [i8; 2],
    pub face: Angle,
    pub aim: Angle,
    pub act: HeroAct,
    /// Since when, in 1/50 s, at most 255.
    pub since: u8,
    pub hp: u16,
    pub hp_max: u16,
    /// How full the bowl is; 100 for one Pouring, at most 200.
    pub bowl: u8,
    /// Which variant of the skill in `act`, 0: the plain one.
    pub way: u8,
}

impl From<PlayerState> for [u8; 16] {
    fn from(p: PlayerState) -> Self {
        let [a, b, c, d] = p.pos.into();
        let ([h0, h1], [m0, m1]) = (p.hp.to_le_bytes(), p.hp_max.to_le_bytes());
        [
            a,
            b,
            c,
            d,
            p.vel[0] as u8,
            p.vel[1] as u8,
            p.face.0,
            p.aim.0,
            p.act as u8,
            p.since,
            h0,
            h1,
            m0,
            m1,
            p.bowl,
            p.way,
        ]
    }
}

impl From<[u8; 16]> for PlayerState {
    fn from(b: [u8; 16]) -> Self {
        Self {
            pos: [b[0], b[1], b[2], b[3]].into(),
            vel: [b[4] as i8, b[5] as i8],
            face: Angle(b[6]),
            aim: Angle(b[7]),
            act: HeroAct::from_u8(b[8]),
            since: b[9],
            hp: u16::from_le_bytes([b[10], b[11]]),
            hp_max: u16::from_le_bytes([b[12], b[13]]),
            bowl: b[14].min(200),
            way: b[15].min(3),
        }
    }
}

/// Everything that moves near one player.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Snapshot {
    /// World time in ms.
    pub at: u32,
    /// Belongs to this area: one from before a change of area is to be ignored.
    pub area: u8,
    /// Everybody else in the area, however far away.
    pub players: List<(PlayerId, PlayerState), MAX_PLAYERS>,
    /// Those near enough to be seen. One that is missing has gone out of sight (or died: then
    /// `ServerMsg::Death` says so).
    pub enemies: List<EnemySnap, MAX_SNAPSHOT_ENEMIES>,
}
