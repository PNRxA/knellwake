//! A simple player for tests, benchmarks and trying things out: goes from group to group, fights,
//! steps out of the way of what it sees coming, helps friends up.

use knell_protocol::{Act, ClientMsg, Item};

use crate::content::{Branch, Content, Strike};
use crate::geom::{Rng, V2, v2};
use crate::ground::Flow;
use crate::growth::open_nodes;
use crate::hero::{Hero, Input, Stats};
use crate::mirror::{Mirror, attack_def};

#[derive(Debug)]
pub struct Bot {
    rng: Rng,
    /// Notices a danger only so many ms before it lands.
    pub reaction: f64,
    way: Option<(V2, Flow)>,
    side: f32,
    turn_in: f32,
    /// Which way to play: what it learns first, and what it uses most.
    pub branch: Option<Branch>,
    /// Never gets out of the way of anything.
    pub careless: bool,
    /// How often it overlooks a blow, 0..1, when that is the only one; more often when there are several, as people do.
    /// (Whoever sees everything is never hurt: there is a way out of every blow.)
    pub lapse: f32,
}

impl Bot {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed),
            reaction: 420.0,
            way: None,
            side: 1.0,
            turn_in: 0.0,
            branch: None,
            careless: false,
            lapse: 0.0,
        }
    }

    /// Spends all points, those of its own branch first.
    pub fn learn(&mut self, c: &Content, h: &mut Hero) {
        while let Some(branch) = self.branch.filter(|_| h.save.free_points() > 0) {
            let mine = |n: &&crate::content::NodeDef| n.branch == branch;
            let node = open_nodes(c, &h.save.learned)
                .filter(mine)
                .map(|n| n.id)
                .next();
            // (Its own branch is learned: from the others, too.)
            let node = node.or_else(|| open_nodes(c, &h.save.learned).map(|n| n.id).next());
            if !node.is_some_and(|n| h.learn(n)) {
                break;
            }
        }
    }

    /// Between fights: spends points, and wears what is better. (`found`: what it has picked up.)
    pub fn tidy(&mut self, c: &Content, h: &mut Hero, found: Vec<Item>) {
        self.learn(c, h);
        for item in found {
            let worth = |s: Stats| {
                s.power * (1.0 + s.crit) * s.hp / (1.0 - s.guard) * (1.0 + s.haste) + s.leech * 40.0
            };
            let (before, had) = (worth(h.stats), h.save.worn.clone());
            if let Some(old) = h.wear(item) {
                h.save.pack.push(old);
            }
            if worth(h.stats) < before {
                h.save.worn = had;
                h.dress();
            }
        }
        h.save.pack.clear();
    }

    pub fn think(&mut self, dt: f32, c: &Content, h: &Hero, m: &Mirror) -> Input {
        let mut input = Input::default();
        let Some(area) = c.area(m.area.area) else {
            return input;
        };
        self.turn_in -= dt;
        if self.turn_in < 0.0 {
            self.turn_in = self.rng.range(0.8, 2.5);
            self.side = -self.side;
        }
        let up = |k: &u8| !matches!(k, 255);
        let foes = m.foes.values().filter(|f| up(&f.snap.kind));
        let foes = foes.filter(|f| !matches!(f.snap.act, Act::Hidden | Act::Change | Act::Posed));
        let near = foes.min_by(|a, b| a.pos.dist(h.pos).total_cmp(&b.pos.dist(h.pos)));
        input.aim = near.map_or(h.pos + h.vel, |f| f.pos);

        if let Some(away) = self.danger(c, h, m).filter(|_| !self.careless) {
            // Out of it: at a run if there is time, else with a dodge.
            input.go = away;
            input.dodge = h.dodge_in <= 0.0 && self.soon(c, h, m);
            return input;
        }
        let down = m
            .friends
            .values()
            .find(|f| f.info.downed && f.state.is_some());
        if let Some(f) = down.filter(|f| near.is_none_or(|n| n.pos.dist(f.pos) > 3.5)) {
            input.help = true;
            if f.pos.dist(h.pos) > 1.5 {
                input.go = self.towards(c, h, m, f.pos);
            }
            return input;
        }
        let Some(foe) = near.filter(|f| f.pos.dist(h.pos) < 16.0) else {
            // On to the next group.
            let left = area.def.groups.iter().enumerate();
            let next = left
                .filter(|(i, _)| m.area.cleared >> i & 1 == 0)
                .map(|(_, g)| g)
                .next();
            if let Some(g) = next {
                input.go = self.towards(c, h, m, v2(g.zone[0], g.zone[1]));
            } else if let Some((_, e)) = onward(c, m) {
                input.go = self.towards(c, h, m, v2(e.at[0], e.at[1]));
            }
            return input;
        };
        let to = foe.pos - h.pos;
        let radius = c.foe(foe.snap.kind).map_or(0.4, |f| f.radius);
        let reach = 1.6 + radius;
        let crowd = m.foes.values().filter(|f| f.pos.dist(h.pos) < 5.0).count();
        let tough = foe.snap.armour > 0 && to.len() < 5.0;
        let few = if self.branch == Some(Branch::Bell) {
            2
        } else {
            4
        };
        input.toll = h.bell >= 100.0 && (crowd >= few || tough);
        if to.len() > reach {
            input.go = self.towards(c, h, m, foe.pos);
            if h.ready(1) && to.len() < 11.0 {
                input.skill = Some(1);
            }
        } else {
            input.attack = true;
            input.go = to.unit().side() * (self.side * 0.5);
            let close = m.foes.values().filter(|f| f.pos.dist(h.pos) < 2.8).count();
            let big = c.foe(foe.snap.kind).is_some_and(|f| f.is_boss());
            let rose = self.branch == Some(Branch::Rose);
            if h.ready(2) && (close >= 3 || big || rose) {
                input.skill = Some(2);
            } else if h.ready(0) && (close >= 2 || big || rose && h.burning.len() > 1) {
                input.skill = Some(0);
            } else if h.ready(3) && close >= 2 && !big {
                input.skill = Some(3);
            }
        }
        input
    }

    /// What it says to the world: on to the next area, once this one is done.
    pub fn say(&self, c: &Content, h: &Hero, m: &Mirror) -> Option<ClientMsg> {
        let (exit, e) = onward(c, m)?;
        let near = h.pos.dist(v2(e.at[0], e.at[1])) < e.at[2] + 0.8;
        (near && !h.downed).then_some(ClientMsg::Exit { exit })
    }

    /// Whether this one is not noticed. Always the same answer for the same blow.
    fn overlooks(&self, m: &Mirror, enemy: u16, at: u32) -> bool {
        let others = m.threats.iter().filter(|t| !t.spent).count() + m.shots.len();
        let part = self.lapse * (0.6 + 0.4 * others as f32);
        let dice = crate::geom::mix(&[u64::from(enemy), u64::from(at)]) % 1000;
        (dice as f32) < part.min(0.7) * 1000.0
    }

    /// The way out of whatever is about to hit us.
    fn danger(&self, c: &Content, h: &Hero, m: &Mirror) -> Option<V2> {
        let r = c.hero.radius + 0.35;
        for t in &m.threats {
            let left = f64::from(t.lands) - m.now;
            let Some(d) = attack_def(c, t.kind, t.attack) else {
                continue;
            };
            if left > self.reaction
                || t.spent
                || t.until.is_some()
                || self.overlooks(m, t.enemy.0, t.at)
            {
                continue;
            }
            // Anywhere on the way of a dash or wave.
            let mut hits = false;
            for i in 0..=6 {
                let at = d.active * i as f32 / 6.0;
                hits |= d.touches(t.from, t.dir, &t.marks, at, h.pos, r);
            }
            if !hits {
                continue;
            }
            let off = h.pos - t.from;
            return Some(match d.strike {
                Strike::Dash { .. } | Strike::Lane { .. } => {
                    t.dir.side()
                        * if off.dot(t.dir.side()) < 0.0 {
                            -1.0
                        } else {
                            1.0
                        }
                }
                Strike::Blast { .. } => {
                    let near = |a: &&V2, b: &&V2| a.dist(h.pos).total_cmp(&b.dist(h.pos));
                    let mark = t.marks.iter().min_by(near).copied().unwrap_or(t.from);
                    let d = (h.pos - mark).unit();
                    if d == V2::ZERO { t.dir.side() } else { d }
                }
                // Through a wave, towards where it comes from.
                Strike::Wave { .. } => -off.unit(),
                _ => off.unit(),
            });
        }
        for s in &m.shots {
            let to = h.pos - s.pos(m.now);
            let ahead = to.dot(s.dir);
            let aside = to.cross(s.dir);
            if self.overlooks(m, s.enemy.0, s.at) {
                continue;
            }
            if !s.spent && ahead > 0.0 && ahead < s.speed * 0.4 && aside.abs() < s.size + r {
                return Some(s.dir.side() * if aside > 0.0 { -1.0 } else { 1.0 });
            }
        }
        if m.hot(c, h.pos) || self.near_fire(c, h, m) {
            return self.out_of_fire(c, h, m);
        }
        for d in &m.dangers {
            let z = &d.zone;
            if z.damage == 0 {
                continue;
            }
            let off = h.pos - z.pos.into();
            let left = f64::from(z.at) + f64::from(z.windup) - m.now;
            if off.len() < f32::from(z.radius) / 16.0 + r && left < 900.0 {
                return Some(if off.len() < 0.01 {
                    v2(1.0, 0.0)
                } else {
                    off.unit()
                });
            }
        }
        None
    }

    fn near_fire(&self, c: &Content, h: &Hero, m: &Mirror) -> bool {
        let Some(a) = c.area(m.area.area) else {
            return false;
        };
        m.fires.keys().any(|f| a.stubble.at(*f).dist(h.pos) < 1.2)
    }

    /// Where there is least fire, and rather nothing that burns.
    fn out_of_fire(&self, c: &Content, h: &Hero, m: &Mirror) -> Option<V2> {
        let a = c.area(m.area.area)?;
        let bad = |d: V2| {
            let mut sum: f32 = 0.0;
            for k in 1..=4 {
                let p = h.pos + d * (k as f32 * 1.1);
                sum += if m.hot(c, p) { 3.0 } else { 0.0 };
                sum += if a.stubble.cell(p).is_some() {
                    0.7
                } else {
                    0.0
                };
                sum += if a.ground.clearance(p, m.area.open) < 0.4 {
                    4.0
                } else {
                    0.0
                };
            }
            sum
        };
        let ways = (0..12).map(|i| V2::from_angle(i as f32 * std::f32::consts::FRAC_PI_6));
        ways.min_by(|a, b| bad(*a).total_cmp(&bad(*b)))
    }

    fn soon(&self, c: &Content, h: &Hero, m: &Mirror) -> bool {
        let lands = |t: &crate::mirror::Threat| {
            let wave = attack_def(c, t.kind, t.attack)
                .is_some_and(|d| matches!(d.strike, Strike::Wave { .. }));
            // (A wave takes a while to arrive.)
            let off = if wave {
                t.from.dist(h.pos) / 8.7 * 1000.0
            } else {
                0.0
            };
            f64::from(t.lands) + f64::from(off) - m.now
        };
        let shot = |s: &crate::mirror::Shot| s.pos(m.now).dist(h.pos) < 1.8;
        m.threats.iter().any(|t| (0.0..170.0).contains(&lands(t))) || m.shots.iter().any(shot)
    }

    fn towards(&mut self, c: &Content, h: &Hero, m: &Mirror, goal: V2) -> V2 {
        let Some(area) = c.area(m.area.area) else {
            return V2::ZERO;
        };
        let (g, open) = (&area.ground, m.area.open);
        if g.clear(h.pos, goal, 0.35, open) {
            return (goal - h.pos).unit();
        }
        let old = self
            .way
            .as_ref()
            .filter(|(to, f)| to.dist(goal) < 0.7 && f.open == open);
        if old.is_none() {
            self.way = Some((goal, g.flow(goal, open, 400.0)));
        }
        self.way
            .as_ref()
            .and_then(|(_, f)| f.next(h.pos))
            .unwrap_or_default()
    }
}

/// The exit to a harder area, if everything here is cleared.
fn onward<'a>(c: &'a Content, m: &Mirror) -> Option<(u8, &'a crate::content::ExitDef)> {
    let here = &c.area(m.area.area)?.def;
    let all = (1u64 << here.groups.len()) - 1;
    let harder = |to: &str| c.area_by_key(to).is_some_and(|a| a.def.level > here.level);
    let mut exits = here.exits.iter().enumerate().filter(|(_, e)| harder(&e.to));
    let next = exits.next().filter(|_| u64::from(m.area.cleared) == all);
    next.map(|(i, e)| (i as u8, e))
}
