//! There is always a way out. Before an enemy announces a blow it is looked at whether everybody
//! near could still get away unhurt from this and from all that is on its way already, if they begin
//! to react [`REACT`] seconds from now, from where they are and with the dodge they have. If not,
//! the enemy waits.

use crate::breaks::Open;
use crate::content::{AttackDef, HeroDef, OrbitDef, Strike};
use crate::geom::V2;
use crate::ground::Ground;

/// So long somebody needs until they do something about what they see.
pub const REACT: f32 = 0.3;
/// Steps in which it is looked ahead.
const STEP: f32 = 1.0 / 30.0;
/// A little more room than the hero really needs: networks are late, and people not exact.
const MARGIN: f32 = 0.08;
/// So many blows are looked at in one step of the world; the others come a moment later.
pub const LOOKS: u32 = 3;

/// Something that will hurt. Times are seconds from now; what has begun already is negative.
#[derive(Debug, Clone)]
pub enum Coming<'a> {
    Blow {
        def: &'a AttackDef,
        from: V2,
        dir: V2,
        marks: Vec<V2>,
        lands: f32,
    },
    Shot {
        from: V2,
        dir: V2,
        speed: f32,
        size: f32,
        reach: f32,
        leaves: f32,
    },
    /// A place on the ground, from when until when.
    Spot {
        pos: V2,
        radius: f32,
        from: f32,
        to: f32,
    },
    /// Goes round somebody: where it is now.
    Orbit {
        middle: V2,
        def: &'a OrbitDef,
        angle: f32,
    },
}

impl<'a> Coming<'a> {
    /// What a blow is, for whoever has to get out of its way: shots are one each.
    pub fn of(def: &'a AttackDef, from: V2, dir: V2, marks: &[V2], lands: f32) -> Vec<Self> {
        match def.strike {
            Strike::Shots {
                count,
                degrees,
                speed,
                size,
                reach,
            } => {
                let n = f32::from(count);
                let gap = if degrees >= 360.0 {
                    degrees / n
                } else {
                    degrees / (n - 1.0).max(1.0)
                };
                let first = dir.angle() - (gap * (n - 1.0) / 2.0).to_radians();
                let one = |k: u8| Coming::Shot {
                    from,
                    dir: V2::from_angle(first + (gap * f32::from(k)).to_radians()),
                    speed,
                    size,
                    reach,
                    leaves: lands,
                };
                (0..count).map(one).collect()
            }
            _ if def.damage <= 0.0 => vec![],
            Strike::Aura { .. }
            | Strike::Call { .. }
            | Strike::Order { .. }
            | Strike::Water { .. }
            | Strike::Roots {}
            | Strike::Alarm { .. }
            | Strike::Drive { .. }
            | Strike::Turn {}
            | Strike::Sluice {}
            | Strike::Beat {} => vec![],
            _ => vec![Coming::Blow {
                def,
                from,
                dir,
                marks: marks.to_vec(),
                lands,
            }],
        }
    }

    pub fn ends(&self) -> f32 {
        match self {
            Coming::Blow { def, lands, .. } => lands + def.active,
            Coming::Shot {
                speed,
                reach,
                leaves,
                ..
            } => leaves + reach / speed.max(0.1),
            // (What stays there one sees: it is no reason to look farther ahead.)
            Coming::Spot { from, to, .. } => to.min(from + 0.2),
            Coming::Orbit { .. } => 0.0,
        }
    }

    /// Whether it could matter at all to somebody at `p`, who can be a few metres farther by then.
    pub fn near(&self, p: V2) -> bool {
        const RUNS: f32 = 10.0;
        match self {
            Coming::Blow {
                def, from, marks, ..
            } => {
                let reach = match def.strike {
                    Strike::Blast { radius, .. } => {
                        return marks.iter().any(|m| m.dist(p) < radius + RUNS);
                    }
                    Strike::Arc { reach, .. } | Strike::Sweep { reach, .. } => reach,
                    Strike::Dash { length, .. } | Strike::Lane { length, .. } => length,
                    Strike::Ring { radius, .. } | Strike::Wave { radius, .. } => radius,
                    _ => return true,
                };
                from.dist(p) < reach + RUNS
            }
            Coming::Shot { from, reach, .. } => from.dist(p) < reach + RUNS,
            Coming::Spot { pos, radius, .. } => pos.dist(p) < radius + RUNS,
            Coming::Orbit { middle, def, .. } => middle.dist(p) < def.radius + RUNS,
        }
    }

    /// Whether it touches a body of radius `r` at `p`, `t` seconds from now.
    fn touches(&self, t: f32, p: V2, r: f32) -> bool {
        match self {
            Coming::Blow {
                def,
                from,
                dir,
                marks,
                lands,
            } => def.touches(*from, *dir, marks, t - lands, p, r),
            Coming::Shot {
                from,
                dir,
                speed,
                size,
                reach,
                leaves,
            } => {
                let far = (t - leaves) * speed;
                far >= 0.0 && far <= *reach && (*from + *dir * far).dist(p) < size + r
            }
            Coming::Spot {
                pos,
                radius,
                from,
                to,
            } => t >= *from && t <= *to && pos.dist(p) < radius + r * 0.5,
            Coming::Orbit { middle, def, angle } => {
                let a = angle + t / def.secs * std::f32::consts::TAU;
                (*middle + V2::from_angle(a) * def.radius).dist(p) < def.size + r
            }
        }
    }
}

/// Somebody who wants to get away.
#[derive(Debug, Clone, Copy)]
pub struct Runner {
    pub pos: V2,
    /// Metres a second.
    pub vel: V2,
    /// Seconds until they can dodge again.
    pub dodge_in: f32,
    /// They are dodging, and have been for so many seconds.
    pub rolls: Option<f32>,
    /// How fast the ground lets them walk.
    pub slow: f32,
    /// Seconds until a blow of their own lets them walk again. A dodge breaks it off at once.
    pub busy: f32,
    /// Where they are about to go because of what they have just seen, if the world can tell.
    pub about: V2,
}

pub struct Yard<'a> {
    pub hero: &'a HeroDef,
    pub ground: &'a Ground,
    pub open: Open,
    /// Seconds until they begin to do something ([`REACT`]).
    pub react: f32,
}

impl Yard<'_> {
    /// Whether they can get away from all of it, also if they stop before they have seen it, or
    /// turn round: nobody knows what they are about to do.
    pub fn way_out(&self, me: &Runner, coming: &[Coming]) -> bool {
        let goes = me.vel.len() > 1.0 && me.rolls.is_none();
        let vels = [me.vel, V2::ZERO, -me.vel];
        let vels = &vels[..if goes { 3 } else { 1 }];
        vels.iter()
            .all(|v| self.answer(&Runner { vel: *v, ..*me }, coming).is_some())
    }

    /// The same for what comes `new` besides what is on its way already, also if they do what they
    /// are about to do. Where they would go then.
    pub fn leaves_a_way(&self, me: &Runner, old: &[Coming], new: &[Coming]) -> Option<V2> {
        let all: Vec<Coming> = old.iter().chain(new).cloned().collect();
        if !self.way_out(me, &all) {
            return None;
        }
        // (Whoever stands still while something comes is about to go, too.)
        let stands = me.vel.len() <= 1.0 && !old.is_empty();
        let about = match me.about {
            _ if me.rolls.is_some() => V2::ZERO,
            V2::ZERO if stands => self.answer(me, old).map_or(V2::ZERO, |w| w.0),
            go => go,
        };
        let vel = if about == V2::ZERO {
            me.vel
        } else {
            about * self.hero.speed
        };
        let way = self.answer(&Runner { vel, ..*me }, &all);
        way.map(|(go, _)| go)
    }

    /// Whether not even this alone can be got away from, by dodging twice either. (On open ground
    /// that must not be: for the tests.)
    pub fn cornered(&self, me: &Runner, new: &[Coming]) -> bool {
        let vels = [me.vel, V2::ZERO, -me.vel];
        let hit = |v: &V2| {
            let me = Runner { vel: *v, ..*me };
            self.answer(&me, new).is_none() && self.dodges(&me, new, true).is_none()
        };
        vels.iter().any(hit)
    }

    /// Which way they can go, and when they have to dodge.
    pub fn answer(&self, me: &Runner, coming: &[Coming]) -> Option<(V2, Option<f32>)> {
        self.dodges(me, coming, false)
    }

    /// `twice`: and once more, as soon as they can.
    fn dodges(&self, me: &Runner, coming: &[Coming], twice: bool) -> Option<(V2, Option<f32>)> {
        let end = coming.iter().map(Coming::ends).fold(self.react, f32::max);
        // (What comes later than that is seen in time.)
        let end = end.min(4.0) + STEP;
        // Until then they go on as they do.
        let d = &self.hero.dodge;
        let walk = me.vel.at_most(self.hero.speed);
        let going = match me.rolls {
            Some(t) => {
                let rolls = me.vel.unit() * (d.length * (1.0 - d.part(t)));
                rolls + walk * (self.react - (d.secs - t)).clamp(0.0, self.react)
            }
            None => walk * self.react,
        };
        let from = self.slide(me.pos, going);
        // (Whoever stands in a fire has that already.)
        let burns = |c: &&Coming| {
            let there = matches!(c, Coming::Spot { from, .. } if *from <= 0.0);
            !(there && c.touches(self.react, from, self.hero.radius + MARGIN))
        };
        let coming: Vec<Coming> = coming.iter().filter(burns).cloned().collect();
        let gets = |go: V2, at: Option<f32>| {
            let ok = self.gets_away(from, go, (at, twice), me, &coming, end);
            ok.then_some((go, at))
        };
        // To stay is an answer as well; then to walk, and only then to dodge.
        let ways = || (0..12).map(|k| V2::from_angle(k as f32 * std::f32::consts::FRAC_PI_6));
        let walks = gets(V2::ZERO, None).or_else(|| ways().find_map(|go| gets(go, None)));
        walks.or_else(|| {
            let first = me.dodge_in.max(self.react);
            let times = (0..).map(|k| first + 0.14 * k as f32);
            let mut times = times.take_while(|t| *t < end);
            times.find_map(|at| ways().find_map(|go| gets(go, Some(at))))
        })
    }

    fn slide(&self, p: V2, by: V2) -> V2 {
        self.ground.slide(p, by, self.hero.radius, self.open)
    }

    fn gets_away(
        &self,
        from: V2,
        go: V2,
        (dodge, twice): (Option<f32>, bool),
        me: &Runner,
        coming: &[Coming],
        end: f32,
    ) -> bool {
        let d = &self.hero.dodge;
        let r = self.hero.radius + MARGIN;
        let (mut p, mut t) = (from, self.react);
        while t < end {
            let since = dodge.map_or(-1.0, |at| t - at);
            let since = if twice && since >= d.cooldown {
                since - d.cooldown
            } else {
                since
            };
            let rolls = (0.0..d.secs).contains(&since);
            // (Safe a little shorter than it says: steps are coarse.)
            let safe = since >= 0.0 && since < d.safe - STEP / 2.0;
            if !safe && coming.iter().any(|c| c.touches(t, p, r)) {
                return false;
            }
            if go != V2::ZERO {
                let by = if rolls {
                    d.length * (d.part(since + STEP) - d.part(since))
                } else if since < 0.0 && t < me.busy {
                    0.0
                } else {
                    self.hero.speed * me.slow * STEP
                };
                p = self.slide(p, go * by);
            }
            t += STEP;
        }
        true
    }
}
