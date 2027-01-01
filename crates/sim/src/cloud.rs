//! Things that drift: spores, bees. The world says where a cloud is and how it goes whenever that
//! changes; in between both sides know it.

use knell_protocol::PlayerId;
use serde::Deserialize;

use crate::geom::V2;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloudDef {
    pub radius: f32,
    pub secs: f32,
    /// Metres a second.
    pub speed: f32,
    /// Every half second, for whoever is in it.
    pub damage: f32,
    /// Goes after somebody.
    #[serde(default)]
    pub seeks: bool,
    /// Fire makes it go off at once: health it costs then, also of enemies.
    #[serde(default)]
    pub flash: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cloud {
    pub id: u16,
    /// The kind of enemy it comes from; 0: the place itself.
    pub kind: u8,
    pub pos: V2,
    pub vel: V2,
    pub radius: f32,
    /// World time in ms.
    pub at: u32,
    pub until: u32,
    pub damage: f32,
    pub flash: f32,
    pub seeks: Option<PlayerId>,
    /// Scattered by a Pouring until then: hurts nobody.
    pub stunned: u32,
}

impl Cloud {
    pub fn pos(&self, now: f64) -> V2 {
        self.pos + self.vel * (((now - f64::from(self.at)) / 1000.0).max(0.0) as f32)
    }

    /// Whether it hurts at `p`.
    pub fn holds(&self, p: V2, now: f64) -> bool {
        now >= f64::from(self.stunned) && self.pos(now).dist(p) < self.radius
    }
}

impl From<Cloud> for knell_protocol::Cloud {
    fn from(c: Cloud) -> Self {
        let speed = |v: f32| (v * 16.0).round() as i8;
        Self {
            id: c.id,
            at: c.at,
            until: c.until,
            kind: c.kind,
            pos: c.pos.into(),
            vel: [speed(c.vel.x), speed(c.vel.z)],
            radius: (c.radius * 16.0) as u8,
            damage: c.damage.round() as u16,
            flash: c.flash.round() as u16,
            seeks: c.seeks,
            stunned: c.stunned,
        }
    }
}

impl From<knell_protocol::Cloud> for Cloud {
    fn from(c: knell_protocol::Cloud) -> Self {
        let speed = |v: i8| f32::from(v) / 16.0;
        Self {
            id: c.id,
            at: c.at,
            until: c.until,
            kind: c.kind,
            pos: c.pos.into(),
            vel: crate::geom::v2(speed(c.vel[0]), speed(c.vel[1])),
            radius: f32::from(c.radius) / 16.0,
            damage: f32::from(c.damage),
            flash: f32::from(c.flash),
            seeks: c.seeks,
            stunned: c.stunned,
        }
    }
}
