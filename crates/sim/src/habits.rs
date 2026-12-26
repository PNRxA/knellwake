//! The odd ones: habits that decide by themselves where somebody goes, instead of adding to the
//! ordinary way of hunting (`foe.rs`).

use knell_protocol::Act;

use crate::content::{FoeDef, Mind};
use crate::foe::{Around, Foe, Mate, Prey};
use crate::geom::{Rng, V2, turn};
use crate::tide::Depth;

/// Off the back of a dead host: so long it lies there.
pub const THROWN: f32 = 2.6;
/// From post to post, seconds.
pub const HOP: f32 = 0.55;
/// A net has gone over somebody so far when it turns back.
const PAST: f32 = 3.2;

impl Foe {
    pub(crate) fn has(&self, d: &FoeDef, f: impl Fn(&Mind) -> bool) -> bool {
        d.mind.iter().any(f)
    }

    /// Whether it could begin an attack on this one at all.
    pub(crate) fn heeds(&self, d: &FoeDef, prey: &Prey, dist: f32) -> bool {
        d.mind.iter().all(|m| match m {
            Mind::Heed {} => prey.vel.len() > 1.0,
            Mind::Twin { near } => prey.strikes && dist < *near,
            _ => true,
        })
    }

    /// Those who ride look for somebody first.
    pub(crate) fn would_ride(&self, d: &FoeDef, a: &Around) -> bool {
        self.has(
            d,
            |m| matches!(m, Mind::Ride { reach } if host(self, a, *reach).is_some()),
        )
    }

    /// The velocity such a habit wants. `None`: it has none, or none that applies now.
    pub(crate) fn odd_way(
        &mut self,
        d: &FoeDef,
        a: &Around,
        prey: &Prey,
        rng: &mut Rng,
    ) -> Option<V2> {
        let to = prey.pos - self.pos;
        let (dist, speed) = (to.len(), d.speed * self.quick(d));
        if let Some(arms) = d.arms.filter(|_| self.armour <= 0.0) {
            return Some(self.flees(d, a, prey.pos) * (speed * arms.speed));
        }
        for m in &d.mind {
            match m {
                Mind::Twin { .. } => {
                    // Never too far to answer, never in one's face.
                    let keep = if dist > 5.5 {
                        1.0
                    } else if dist < 2.0 {
                        -1.0
                    } else {
                        0.0
                    };
                    return Some((-prey.vel + to.unit() * (keep * speed * 0.6)).at_most(speed));
                }
                Mind::Hug {} => return Some(self.along_walls(d, a, to) * speed),
                Mind::Heed {} => {
                    // One long step now and then, and else not a feather moves.
                    let steps = (a.at / 100 + u32::from(self.id.0) * 7) % 32 < 7;
                    let near = dist < 4.5;
                    return Some(if steps && !near {
                        self.way(a, prey.pos) * speed
                    } else {
                        V2::ZERO
                    });
                }
                Mind::Reel {} => {
                    // (Every half second anew, and for each of them otherwise.)
                    let k = a.at / 500 + u32::from(self.id.0) * 7;
                    let dice = crate::geom::mix(&[u64::from(k), u64::from(self.id.0)]) % 628;
                    let way = if k.is_multiple_of(3) {
                        self.way(a, prey.pos)
                    } else {
                        V2::from_angle(dice as f32 / 100.0)
                    };
                    return Some(way * speed);
                }
                Mind::Potter {} => {
                    let back = self.home - self.pos;
                    if back.len() > 6.0 {
                        self.aim = back.unit();
                    } else if rng.unit() < 0.7 * a.dt {
                        self.aim = V2::from_angle(rng.range(0.0, std::f32::consts::TAU));
                    }
                    return Some(self.aim * speed);
                }
                Mind::Pair { apart } => {
                    let Some(other) = self.partner(a) else {
                        continue;
                    };
                    let middle = (self.pos + other.pos) * 0.5;
                    let left = prey.pos - middle;
                    if self.aim == V2::ZERO || left.dot(self.aim) < -PAST {
                        self.aim = left.unit();
                    }
                    let side = self.aim.side() * if self.id < other.id { 0.5 } else { -0.5 };
                    let goal = middle + self.aim * 3.0 + side * *apart;
                    return Some((goal - self.pos).at_most(1.0) * speed);
                }
                Mind::Ride { reach } => {
                    let Some(host) = host(self, a, *reach) else {
                        continue;
                    };
                    if host.pos.dist(self.pos) < 0.9 {
                        self.host = Some(host.id);
                        self.begin(Act::Riding, 0.0);
                    }
                    return Some((host.pos - self.pos).unit() * (speed * 1.5));
                }
                _ => {}
            }
        }
        None
    }

    /// From one post to another, if it was hurt too much on this one, or stands on none.
    pub(crate) fn hops(&mut self, d: &FoeDef, a: &Around, rng: &mut Rng) -> bool {
        let sits = d.mind.iter().find_map(|m| match m {
            Mind::Perch { radius, hurt } => Some((*radius, *hurt)),
            _ => None,
        });
        let Some((radius, hurt)) = sits else {
            return false;
        };
        let here = a.perches.iter().any(|p| p.dist(self.pos) < 0.3);
        if here && self.sat - self.hp < self.hp_max * hurt {
            return false;
        }
        let taken = |p: V2| {
            let mut all = a.mates.iter().filter(|m| m.id != self.id);
            all.any(|m| m.pos.dist(p) < 0.8)
        };
        let fits = |p: &&V2| {
            let far = p.dist(self.pos);
            far > 0.3 && (!here || far < radius) && !taken(**p)
        };
        let all: Vec<V2> = a.perches.iter().filter(fits).copied().collect();
        let near = |p: &&V2| p.dist(self.pos);
        let next = if here {
            (!all.is_empty()).then(|| all[rng.below(all.len())])
        } else {
            // (Fallen from it: back to the nearest.)
            all.iter()
                .min_by(|x, y| near(x).total_cmp(&near(y)))
                .filter(|p| p.dist(self.pos) < radius)
                .copied()
        };
        let Some(next) = next else {
            self.sat = self.hp;
            return false;
        };
        self.turn = None;
        self.aim = next;
        self.begin(Act::Hopping, HOP);
        true
    }

    fn partner<'a>(&self, a: &'a Around) -> Option<&'a Mate> {
        let other = a.nets.iter().find_map(|(x, y)| match self.id {
            i if i == *x => Some(*y),
            i if i == *y => Some(*x),
            _ => None,
        });
        a.mates.iter().find(|m| Some(m.id) == other)
    }

    /// Along the wall to where it is nearest to the target. A direction, at most 1 long.
    fn along_walls(&mut self, d: &FoeDef, a: &Around, to: V2) -> V2 {
        let room = a.ground.clearance(self.pos, a.open);
        let out = a.ground.away(self.pos, a.open);
        if out == V2::ZERO {
            // In the middle of a hall: to any wall, but not past the target.
            return -to.unit();
        }
        let along = out.side();
        let ahead = to.unit().dot(along);
        if ahead.abs() > 0.25 {
            self.side = ahead.signum();
        }
        let back = (d.radius + 0.2 - room).clamp(-0.5, 0.5) * 2.0;
        (along * (self.side * (ahead.abs() * 2.5).min(1.0)) + out * back).at_most(1.0)
    }

    /// Away from `from`, where there is room, and not too far from home.
    fn flees(&self, d: &FoeDef, a: &Around, from: V2) -> V2 {
        const STEP: f32 = 3.0;
        let worth = |way: V2| {
            let to = self.pos + way * STEP;
            let shut = !a.ground.clear(self.pos, to, d.radius, a.open);
            let far = (to.dist(self.home) - 7.0).max(0.0);
            // (And it does not turn at every step.)
            to.dist(from) - far * 3.0 - if shut { 9.0 } else { 0.0 }
                + way.dot(V2::from_angle(self.face)) * 0.8
        };
        let ways = (0..16).map(|i| V2::from_angle(i as f32 * std::f32::consts::FRAC_PI_8));
        ways.max_by(|x, y| worth(*x).total_cmp(&worth(*y)))
            .unwrap_or_default()
    }

    /// On somebody's back.
    pub(crate) fn ride(&mut self, a: &Around) {
        match a.mates.iter().find(|m| Some(m.id) == self.host) {
            Some(h) => (self.pos, self.face) = (h.pos, h.face),
            None => {
                self.host = None;
                self.begin(Act::Stagger, THROWN);
            }
        }
    }

    /// What dry ground does to those who need water. `true`: it lies there and can do nothing.
    pub(crate) fn gasps(&mut self, d: &FoeDef, a: &Around) -> bool {
        if !self.has(d, |m| matches!(m, Mind::Water {})) || !self.awake {
            return false;
        }
        let dry = a.waters.depth(self.pos, a.level) == Depth::Dry;
        let lies = self.act == Act::Stagger && self.until == f32::MAX;
        if dry && !lies && !matches!(self.act, Act::Rise | Act::Strike) {
            self.stagger(f32::MAX);
        } else if !dry && lies {
            self.begin(Act::Move, 0.0);
        }
        dry
    }

    /// Is somewhere else once the water has been over it.
    pub(crate) fn moves(&mut self, d: &FoeDef, a: &Around, rng: &mut Rng) {
        if a.level < 0.5 {
            self.moved = false;
        }
        let rests = matches!(self.act, Act::Idle | Act::Move);
        if a.level < 0.97 || self.moved || !rests {
            return;
        }
        self.moved = true;
        for _ in 0..8 {
            let p = a
                .ground
                .free(rng.around(self.home, d.moves), d.radius + 0.2, a.open);
            let near = |x: &Prey| x.pos.dist(p) < 4.0;
            if !a.prey.iter().flatten().any(near) {
                self.pos = p;
                return;
            }
        }
    }

    /// Turns towards `look` as fast as it can.
    pub(crate) fn turns_to(&mut self, d: &FoeDef, look: V2, dt: f32) {
        let most = d.turn * dt;
        self.face += turn(self.face, look.angle()).clamp(-most, most);
    }
}

/// Whom to ride: the nearest one who carries nobody.
fn host<'a>(me: &Foe, a: &'a Around, reach: f32) -> Option<&'a Mate> {
    let fits = |m: &&Mate| m.carries && m.awake && !m.buried && m.pos.dist(me.pos) < reach;
    let near = |m: &&Mate| m.pos.dist(me.pos);
    a.mates
        .iter()
        .filter(fits)
        .min_by(|x, y| near(x).total_cmp(&near(y)))
}
