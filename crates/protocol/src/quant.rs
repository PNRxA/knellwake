//! Numbers as they travel.

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

/// A place on the ground in 1/64 m: x to the right, z down the screen. Reaches 511 m.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(into = "[u8; 4]", from = "[u8; 4]")]
pub struct Pos {
    pub x: i16,
    pub z: i16,
}

impl Pos {
    const STEPS: f32 = 64.0;

    /// (`as` cuts what is too large, and makes 0 of a NaN.)
    pub fn new(x: f32, z: f32) -> Self {
        let q = |v: f32| (v * Self::STEPS).round() as i16;
        Self { x: q(x), z: q(z) }
    }

    pub fn x(self) -> f32 {
        f32::from(self.x) / Self::STEPS
    }

    pub fn z(self) -> f32 {
        f32::from(self.z) / Self::STEPS
    }
}

impl From<Pos> for [u8; 4] {
    fn from(p: Pos) -> Self {
        let ([a, b], [c, d]) = (p.x.to_le_bytes(), p.z.to_le_bytes());
        [a, b, c, d]
    }
}

impl From<[u8; 4]> for Pos {
    fn from([a, b, c, d]: [u8; 4]) -> Self {
        Self {
            x: i16::from_le_bytes([a, b]),
            z: i16::from_le_bytes([c, d]),
        }
    }
}

/// A direction on the ground in 1/256 of a turn: 0 looks along +x, 64 along +z.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Angle(pub u8);

impl Angle {
    pub fn new(radians: f32) -> Self {
        Self((radians.rem_euclid(TAU) / TAU * 256.0).round() as u16 as u8)
    }

    pub fn radians(self) -> f32 {
        f32::from(self.0) * TAU / 256.0
    }
}
