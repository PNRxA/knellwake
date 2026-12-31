//! A recipe: which courts a map has, in which order, and what happens in each.

use knell_sim::V2;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::Fault;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub id: u8,
    pub key: String,
    pub name: String,
    /// Stands under the name when one comes there.
    #[serde(default)]
    pub line: String,
    pub level: u8,
    /// The file of pieces to draw from.
    pub pieces: String,
    /// The seed that was chosen, after looking at what came out.
    pub seed: u64,
    /// Metres between two courts.
    #[serde(default = "gap")]
    pub gap: [f32; 2],
    /// The first ones are the main way, those with `from` are branches off it.
    pub courts: Vec<CourtDef>,
    #[serde(default)]
    pub ways: Vec<WayOut>,
    /// How long bots may need, alone: least and most seconds.
    pub secs: [f32; 2],
    pub tide: Option<Value>,
    /// Into the art as it is: `look`, `fog`, `weather`, `wetness`, `moon`.
    #[serde(default)]
    pub art: Map<String, Value>,
    /// How passages look: `floor`, `north`, `south`.
    #[serde(default)]
    pub passage: Map<String, Value>,
}

fn gap() -> [f32; 2] {
    [5.0, 9.0]
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CourtDef {
    pub key: String,
    /// The piece has all of these tags. Or it is this piece.
    #[serde(default)]
    pub tags: Vec<String>,
    pub piece: Option<String>,
    /// A branch off this court.
    pub from: Option<String>,
    /// The way in is shut until these courts are cleared.
    #[serde(default)]
    pub after: Vec<String>,
    pub group: Option<GroupPlan>,
    /// A place to come back to.
    #[serde(default)]
    pub fire: bool,
    pub event: Option<Map<String, Value>>,
    /// Hazards over the whole court; `zone` is filled in.
    #[serde(default)]
    pub hazards: Vec<Map<String, Value>>,
    /// What there is besides a fight, for the check of variety.
    #[serde(default)]
    pub new: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupPlan {
    pub waves: Vec<Vec<Plan>>,
    #[serde(default)]
    pub left: usize,
    #[serde(default)]
    pub new: Vec<String>,
}

/// Some enemies of a wave: as in an area, but where they stand is said in words.
#[derive(Debug, Clone, Deserialize)]
pub struct Plan {
    #[serde(default)]
    pub place: Place,
    #[serde(flatten)]
    pub spawn: Map<String, Value>,
}

/// Seen from where players come in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    #[default]
    Middle,
    Far,
    Left,
    Right,
    Near,
    /// Between the players and the way they came.
    Behind,
}

impl Place {
    /// Part of the radius: ahead, and to the right.
    pub fn off(self) -> V2 {
        let (x, z) = match self {
            Place::Middle => (0.0, 0.0),
            Place::Far => (0.65, 0.0),
            Place::Left => (0.1, -0.65),
            Place::Right => (0.1, 0.65),
            Place::Near => (-0.4, 0.0),
            Place::Behind => (-0.85, 0.0),
        };
        V2 { x, z }
    }
}

/// A way to another map.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WayOut {
    #[serde(alias = "place")]
    pub court: String,
    pub to: String,
    pub arrive: V2,
    #[serde(default)]
    pub after: Vec<String>,
    /// The door there, on the map as it has become: x1, z1, x2, z2, thickness.
    pub door: Option<[f32; 5]>,
}

impl WayOut {
    /// The exit at `at` (x, z, radius).
    pub fn exit(&self, at: serde_json::Value) -> serde_json::Value {
        let arrive = crate::write::at(self.arrive);
        let mut e =
            serde_json::json!({ "at": at, "to": self.to, "arrive": arrive, "after": self.after });
        if let Some(d) = self.door {
            e["door"] = d.into_iter().map(crate::write::short).collect();
        }
        e
    }
}

impl Recipe {
    pub fn read(text: &str) -> Result<Recipe, Fault> {
        let r: Recipe = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let at = |k: &str| r.courts.iter().position(|c| c.key == k);
        for (i, c) in r.courts.iter().enumerate() {
            if at(&c.key) != Some(i) {
                return Err(format!("{}: twice", c.key));
            }
            if c.from
                .as_ref()
                .is_some_and(|f| at(f).is_none_or(|j| j >= i))
            {
                return Err(format!("{}: branches off what comes later", c.key));
            }
            if c.from.is_none() && i > 0 && r.courts[i - 1].from.is_some() {
                return Err(format!("{}: the main way comes before branches", c.key));
            }
            for a in &c.after {
                if !r.courts.iter().any(|c| c.key == *a && c.group.is_some()) {
                    return Err(format!("{}: after which fight is {a}?", c.key));
                }
            }
        }
        if r.gap[0] < 5.0 {
            return Err("courts too close to each other: walls stand in the north".into());
        }
        Ok(r)
    }
}
