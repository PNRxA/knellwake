//! A piece of a fight, written down: what the world said and what the player did in every step of 1/60 s. Played back it is the
//! same fight each time, whatever has become of enemies and bots since. For `logic::readable`, which compares pictures.
//!
//! A tape is tied to the protocol: after a change of [`knell_protocol::PROTOCOL_VERSION`] it has to be recorded again
//! (`scripts/smoke.sh tapes`).

use std::collections::VecDeque;

use knell_protocol::{PROTOCOL_VERSION, PlayerId, ServerMsg, decode, encode};
use knell_sim::{Hero, Input, Mirror, Save, V2};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Step {
    go: [f32; 2],
    aim: [f32; 2],
    /// attack, dodge, pour, help, drink
    held: [bool; 5],
    skill: Option<u8>,
    keep: [bool; 4],
    said: Vec<ServerMsg>,
}

#[derive(Serialize, Deserialize)]
pub struct Tape {
    version: u16,
    /// As JSON, like a saved game.
    save: String,
    hp: f32,
    bowl: f32,
    face: f32,
    steps: VecDeque<Step>,
}

impl Tape {
    /// Begins to record in the middle of a fight.
    pub fn begin(hero: &Hero, m: &Mirror) -> Result<Self, String> {
        let (at, snap) = m.last();
        let zones = m.dangers.iter().take(32).map(|d| d.zone).collect();
        let mut said = vec![
            ServerMsg::Welcome {
                you: PlayerId(0),
                at,
                pos: hero.pos.into(),
                area: m.area,
                players: std::iter::empty().collect(),
                zones,
            },
            ServerMsg::Realm {
                tier: m.tier,
                ease: m.ease,
                areas: m.realm.iter().copied().take(16).collect(),
            },
            ServerMsg::Snapshot(snap),
        ];
        // (Squares that burn already.)
        for (cell, at) in &m.fires {
            said.push(ServerMsg::Fire {
                at: *at,
                cells: std::iter::once(*cell).collect(),
            });
        }
        let mut t = Self {
            version: PROTOCOL_VERSION,
            save: serde_json::to_string(&hero.save).map_err(|e| e.to_string())?,
            hp: hero.hp,
            bowl: hero.bowl,
            face: hero.face,
            steps: VecDeque::new(),
        };
        t.push(&Input::default(), said);
        Ok(t)
    }

    pub fn push(&mut self, i: &Input, said: Vec<ServerMsg>) {
        self.steps.push_back(Step {
            go: [i.go.x, i.go.z],
            aim: [i.aim.x, i.aim.z],
            held: [i.attack, i.dodge, i.pour, i.help, i.drink],
            skill: i.skill.map(|s| s as u8),
            keep: i.keep,
            said,
        });
    }

    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        encode(self).map_err(|e| e.to_string())
    }

    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        let old = || "the tape is from another version: record it again".to_string();
        let t: Self = decode(bytes, bytes.len()).map_err(|_| old())?;
        if t.version != PROTOCOL_VERSION {
            return Err(old());
        }
        Ok(t)
    }

    pub fn save(&self) -> Result<Save, String> {
        serde_json::from_str(&self.save).map_err(|e| e.to_string())
    }

    /// The warden as they were when it began.
    pub fn dress(&self, hero: &mut Hero) {
        hero.dress();
        (hero.hp, hero.bowl, hero.face) = (self.hp, self.bowl, self.face);
    }

    /// What the player does and what the world says, step by step.
    pub fn split(self) -> (VecDeque<Input>, VecDeque<Vec<ServerMsg>>) {
        let v = |a: [f32; 2]| V2 { x: a[0], z: a[1] };
        self.steps
            .into_iter()
            .map(|s| {
                let [attack, dodge, pour, help, drink] = s.held;
                let i = Input {
                    go: v(s.go),
                    aim: v(s.aim),
                    attack,
                    skill: s.skill.map(usize::from),
                    keep: s.keep,
                    dodge,
                    pour,
                    help,
                    drink,
                };
                (i, s.said)
            })
            .unzip()
    }
}
