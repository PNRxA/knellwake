//! A piece: a court made by hand, around its own origin, with places where others can be joined.

use knell_sim::geom::Shape;
use knell_sim::{V2, v2};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::Fault;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    North,
    South,
    East,
    West,
}

impl Side {
    /// Metres, x to the right, z down the screen.
    pub fn way(self) -> V2 {
        match self {
            Side::North => v2(0.0, -1.0),
            Side::South => v2(0.0, 1.0),
            Side::East => v2(1.0, 0.0),
            Side::West => v2(-1.0, 0.0),
        }
    }

    pub fn back(self) -> Side {
        match self {
            Side::North => Side::South,
            Side::South => Side::North,
            Side::East => Side::West,
            Side::West => Side::East,
        }
    }

    fn mirrored(self) -> Side {
        match self {
            Side::East | Side::West => self.back(),
            up => up,
        }
    }
}

/// Where a way out can be: the middle of a straight part of the edge.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Socket {
    pub at: V2,
    pub out: Side,
    pub width: f32,
}

/// Where something can be put.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Spots {
    /// x, z, radius: a fight.
    pub fight: Vec<[f32; 3]>,
    pub start: Option<V2>,
    /// A way to another map: x, z, radius.
    pub exit: Vec<[f32; 3]>,
    pub fire: Option<V2>,
    pub event: Vec<V2>,
    /// Things to find, people to meet.
    pub find: Vec<V2>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub key: String,
    pub tags: Vec<String>,
    /// The ground in one word, for the check of variety.
    pub ground: String,
    #[serde(default)]
    pub mirror: bool,
    /// A place in a landscape: it needs free ground of this radius around its origin, and has
    /// neither ground of its own nor sockets.
    pub land: Option<f32>,
    #[serde(default)]
    pub sockets: Vec<Socket>,
    #[serde(default)]
    pub spots: Spots,
    /// As in an area: `walk`, `block`, `props`, `rails`, `water`, `patches`, `flats`, `rafts`, `flames`.
    pub area: Map<String, Value>,
    /// As in the art of an area: `courts`, `features`, `windows`, `props`, `lights`.
    #[serde(default)]
    pub art: Map<String, Value>,
}

/// By name, as in the files.
pub type Parts = Map<String, Value>;

/// Where a piece lies in a map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Put {
    pub by: V2,
    pub mirrored: bool,
}

impl Put {
    pub fn at(&self, p: V2) -> V2 {
        let x = if self.mirrored { -p.x } else { p.x };
        v2(x, p.z) + self.by
    }

    pub fn side(&self, s: Side) -> Side {
        if self.mirrored { s.mirrored() } else { s }
    }
}

/// The parts of an area that lie on the ground, and so move with a piece.
pub const AREA: [&str; 10] = [
    "walk", "block", "props", "rails", "water", "patches", "flats", "rafts", "flames", "perches",
];
/// `homes`: name, x, z, yaw, side (-1: mirrored), see `tools/artgen/oldhouses.py`. What stops feet
/// and shots is in the area's `block`, as for everything else.
pub const ART: [&str; 5] = ["courts", "windows", "props", "lights", "homes"];
const FEATURES: [&str; 3] = ["roses", "ledgers", "puddles"];

pub fn round(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}

fn num(v: &Value) -> Option<f32> {
    v.as_f64().map(|f| f as f32)
}

fn set(v: &mut Value, to: f32) {
    // (Through the text, or 0.1 would become 0.10000000149.)
    let short: f64 = format!("{:.2}", round(to)).parse().unwrap_or(0.0);
    *v = if short.fract() == 0.0 {
        Value::from(short as i64)
    } else {
        Value::from(short)
    };
}

/// Moves the pair of numbers at `i` and `i + 1`.
fn shift(v: &mut [Value], i: usize, put: &Put) -> Option<()> {
    let p = put.at(v2(num(v.get(i)?)?, num(v.get(i + 1)?)?));
    set(&mut v[i], p.x);
    set(&mut v[i + 1], p.z);
    Some(())
}

fn turned(v: &mut Value, put: &Put) {
    if put.mirrored
        && let Some(yaw) = num(v)
    {
        set(v, -yaw);
    }
}

/// Moves everything in a value that is a shape, or lies somewhere.
pub(crate) fn move_shape(v: &mut Value, put: &Put) -> Option<()> {
    let o = v.as_object_mut()?;
    for (k, v) in o.iter_mut() {
        match k.as_str() {
            "poly" => {
                for p in v.as_array_mut()? {
                    shift(p.as_array_mut()?, 0, put)?;
                }
            }
            "circle" => shift(v.as_array_mut()?, 0, put)?,
            "wall" => {
                shift(v.as_array_mut()?, 0, put)?;
                shift(v.as_array_mut()?, 2, put)?;
            }
            "shape" => move_shape(v, put)?,
            "without" => {
                for s in v.as_array_mut()? {
                    move_shape(s, put)?;
                }
            }
            "at" => shift(v.as_array_mut()?, 0, put)?,
            "yaw" => turned(v, put),
            "to" => {
                // (A direction of its own.)
                let a = v.as_array_mut()?;
                if put.mirrored {
                    let x = num(a.first()?)?;
                    set(&mut a[0], -x);
                }
            }
            _ => {}
        }
    }
    Some(())
}

fn move_art(key: &str, v: &mut Value, put: &Put) -> Option<()> {
    match key {
        "courts" => {
            let r = v.get_mut("rect")?.as_array_mut()?;
            shift(r, 0, put)?;
            shift(r, 2, put)?;
            if put.mirrored {
                r.swap(0, 2);
            }
        }
        "windows" => {
            let p = put.at(v2(num(v.get("x")?)?, num(v.get("z")?)?));
            set(v.get_mut("x")?, p.x);
            set(v.get_mut("z")?, p.z);
        }
        "props" => {
            let a = v.as_array_mut()?;
            shift(a, 1, put)?;
            if let Some(yaw) = a.get_mut(3) {
                turned(yaw, put);
            }
        }
        "homes" => {
            let a = v.as_array_mut()?;
            shift(a, 1, put)?;
            turned(a.get_mut(3)?, put);
            turned(a.get_mut(4)?, put);
        }
        "lights" => {
            for (k, v) in v.as_object_mut()?.iter_mut() {
                if matches!(k.as_str(), "candles" | "lantern" | "brazier") {
                    shift(v.as_array_mut()?, 0, put)?;
                }
            }
        }
        _ => shift(v.as_array_mut()?, 0, put)?,
    }
    Some(())
}

impl Piece {
    pub fn read(text: &str) -> Result<Vec<Piece>, Fault> {
        let all: Vec<Piece> = serde_json::from_str(text).map_err(|e| e.to_string())?;
        for p in &all {
            p.check().map_err(|e| format!("{}: {e}", p.key))?;
        }
        Ok(all)
    }

    pub fn walk(&self) -> Vec<Shape> {
        self.shapes("walk")
    }

    fn shapes(&self, key: &str) -> Vec<Shape> {
        let all = self.area.get(key).cloned().unwrap_or(Value::Array(vec![]));
        serde_json::from_value(all).unwrap_or_default()
    }

    fn check(&self) -> Result<(), Fault> {
        let walk = self.walk();
        if walk.is_empty() && self.land.is_none() {
            return Err("no ground".into());
        }
        if let Some(k) = self.area.keys().find(|k| !AREA.contains(&k.as_str())) {
            return Err(format!("what is {k}?"));
        }
        if let Some(k) = self.art.keys().find(|k| {
            !ART.contains(&k.as_str()) && !["features", "ground", "masses"].contains(&k.as_str())
        }) {
            return Err(format!("what is {k} in the art?"));
        }
        let inside = |p: V2| walk.iter().any(|s| s.contains(p));
        for s in &self.sockets {
            let (out, along) = (s.out.way(), s.out.way().side());
            let fits = [-0.45, 0.0, 0.45].iter().all(|k| {
                let p = s.at + along * (s.width * k);
                inside(p - out * 0.1) && !inside(p + out * 0.1)
            });
            if !fits {
                return Err(format!("the way out at {:?} is not on the edge", s.at));
            }
            if s.width < 3.0 {
                return Err(format!("the way out at {:?} is too narrow", s.at));
            }
        }
        let zero = Put {
            by: V2::ZERO,
            mirrored: false,
        };
        self.placed(&zero).map(|_| ())
    }

    /// Its parts, moved to where it lies: those of the area and those of the art.
    pub fn placed(&self, put: &Put) -> Result<(Parts, Parts), Fault> {
        let bad = |k: &str, v: &Value| format!("{}: something is wrong in {k}: {v}", self.key);
        let mut area = self.area.clone();
        for (k, all) in &mut area {
            for v in all.as_array_mut().into_iter().flatten() {
                let done = match k.as_str() {
                    "flames" | "perches" => v.as_array_mut().and_then(|a| shift(a, 0, put)),
                    _ => move_shape(v, put),
                };
                done.ok_or_else(|| bad(k, v))?;
            }
        }
        let mut art = self.art.clone();
        if let Some(Value::Object(f)) = art.get_mut("features") {
            for (k, all) in f {
                for v in all.as_array_mut().into_iter().flatten() {
                    move_art(k, v, put).ok_or_else(|| bad(k, v))?;
                }
            }
        }
        for k in ["ground", "masses"] {
            for v in art
                .get_mut(k)
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                move_shape(v, put).ok_or_else(|| bad(k, v))?;
            }
        }
        for k in ART {
            for v in art
                .get_mut(k)
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                move_art(k, v, put).ok_or_else(|| bad(k, v))?;
            }
        }
        Ok((area, art))
    }

    pub fn features() -> [&'static str; 3] {
        FEATURES
    }
}
