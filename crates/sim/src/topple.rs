//! Walls that lean, and come down once on whoever passes: a mark on the floor for as long as they
//! creak, then a blow, for friend and foe; then they lie there and are in the way.
//! (The same numbers as in the picture, `view/topple.rs`.)

use knell_protocol::{Zone, ZoneKind};

use crate::content::{Area, Content, ToppleDef};
use crate::foe::Prey;
use crate::geom::{Shape, V2};
use crate::run::{Falling, Run};

/// Length of one part, and how far in front of its foot it comes down.
pub const PART: f32 = 2.25;
pub const FALLS: f32 = 3.4;
/// Seconds from the last creak until it hits, and for each part after the first.
pub const DOWN: f32 = 0.55;
pub const NEXT: f32 = 0.07;

impl ToppleDef {
    /// The way it falls, and the way it is long.
    fn ways(&self) -> (V2, V2) {
        let (s, c) = self.turn.to_radians().sin_cos();
        (V2 { x: s, z: c }, V2 { x: c, z: -s })
    }

    /// What lies there in the end, as a wall: from, to and thickness.
    pub fn lies(&self) -> [f32; 5] {
        let along = self.ways().1;
        // (Its ends are round: a little shorter, then.)
        let half = (PART * f32::from(self.many) - FALLS).max(0.0) / 2.0;
        let middle = self.middle();
        let (a, b) = (middle - along * half, middle + along * half);
        [a.x, a.z, b.x, b.z, FALLS]
    }

    /// What stands there until it falls, and also afterwards.
    pub fn foot(&self) -> Shape {
        let along = self.ways().1 * (PART * f32::from(self.many) / 2.0 - 0.25);
        let (a, b) = (self.at - along, self.at + along);
        Shape::Wall([a.x, a.z, b.x, b.z, 0.5])
    }

    pub fn middle(&self) -> V2 {
        self.at + self.ways().0 * (FALLS / 2.0)
    }

    /// Where it hits: circles beside each other, one for each part.
    fn hits(&self) -> impl Iterator<Item = V2> + use<> {
        let (middle, along) = (self.middle(), self.ways().1);
        let n = self.many;
        (0..n).map(move |k| {
            let off = (f32::from(k) - (f32::from(n) - 1.0) / 2.0) * PART;
            middle + along * off
        })
    }
}

impl Run {
    /// The gate bit of number `i`: open while it stands.
    fn topple_bit(area: &Area, i: usize) -> u32 {
        1 << (area.def.gates.len() + area.def.roots.len() + i)
    }

    /// All of them stand.
    pub(crate) fn stand(&mut self, area: &Area) {
        self.creaks = vec![None; area.def.topples.len()];
        for i in 0..area.def.topples.len() {
            self.open |= Self::topple_bit(area, i);
        }
    }

    pub(crate) fn topple(
        &mut self,
        c: &Content,
        area: &Area,
        at: u32,
        dt: f32,
        prey: &[Option<Prey>; 8],
    ) {
        for (i, t) in area.def.topples.iter().enumerate() {
            let bit = Self::topple_bit(area, i);
            if self.open & bit == 0 {
                continue;
            }
            if let Some(left) = &mut self.creaks[i] {
                *left -= dt;
                if *left <= 0.0 {
                    self.open &= !bit;
                    // (Nobody is left inside of it, or in a chink beside it.)
                    let r = c.hero.radius;
                    for (seat, p) in prey.iter().enumerate() {
                        let Some(p) = p.map(|p| p.pos) else { continue };
                        let near = p.dist(t.middle()) < PART * f32::from(t.many) + FALLS;
                        if near && area.ground.clearance(p, self.open) < r {
                            let to = area.ground.free(p, r + 0.05, self.open);
                            self.shoved.push((seat, to));
                        }
                    }
                }
                continue;
            }
            let near = |p: &Prey| p.pos.dist(t.middle()) < t.near;
            if !prey.iter().flatten().any(near) {
                continue;
            }
            let secs = t.wait + DOWN;
            self.creaks[i] = Some(secs + NEXT * f32::from(t.many - 1));
            let damage = t.damage * self.hits(c);
            for (k, pos) in t.hits().enumerate() {
                let secs = secs + NEXT * k as f32;
                // (Enemies are under it as well.)
                self.falling.push(Falling {
                    left: secs,
                    pos,
                    radius: FALLS / 2.0,
                    damage: damage * 2.0,
                    fire: false,
                });
                self.danger(Zone {
                    at,
                    kind: ZoneKind::Topple(i as u8),
                    pos: pos.into(),
                    radius: (FALLS / 2.0 * 16.0) as u8,
                    windup: (secs * 1000.0) as u16,
                    life: 0,
                    damage: damage as u16,
                });
            }
        }
    }
}
