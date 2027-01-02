//! Plays out the rules of tree and relics ([`Rule`]): what happens, and what is done about it.

use knell_protocol::{ClientMsg, EnemyId, Item};

use crate::content::{Content, Do, On, Rule};
use crate::geom::V2;
use crate::growth::Effect;
use crate::hero::{Burning, Flying, Hero, Out, Works};
use crate::mirror::Mirror;
use crate::save::Save;

/// Patches of our own ground at once, and things that are still to come.
const PATCHES: usize = 16;
const PENDING: usize = 40;

#[derive(Debug, Clone)]
pub(crate) struct Power {
    pub rule: Rule,
    count: u32,
    /// What has come so far, for a rule that wants several different ones.
    row: Vec<String>,
    ready_in: f32,
    /// Seconds until it is said again that it works: some do many times a second.
    pub(crate) quiet: f32,
    /// Of what it is, if it is worn.
    pub(crate) by: Option<String>,
}

/// Something that comes a moment later.
#[derive(Debug, Clone)]
pub(crate) struct Pending {
    left: f32,
    at: V2,
    what: Do,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Boost {
    pub left: f32,
    pub power: f32,
    pub speed: f32,
    pub guard: f32,
}

impl Boost {
    /// Of a shrine.
    pub fn blessing() -> Self {
        Self {
            left: 45.0,
            power: 0.2,
            speed: 0.08,
            guard: 0.1,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Bleed {
    enemy: EnemyId,
    left: f32,
    next: f32,
    /// Every half second, as part of our power.
    part: f32,
}

impl Power {
    /// The rules of all that is learned and worn, each with whose it is, if it is of something worn.
    pub(crate) fn of(c: &Content, save: &Save, rules: Vec<Rule>) -> Vec<Self> {
        let relic = |i: &Item| {
            c.loot
                .relics
                .iter()
                .find(|r| i.relic != 0 && r.id == i.relic)
        };
        let base = |i: &Item| c.loot.bases.iter().find(|b| b.id == i.base);
        let relics = save.worn.iter().filter_map(relic);
        let mut worn: Vec<(&str, &[Effect])> =
            relics.map(|r| (r.key.as_str(), &r.effects[..])).collect();
        let bases = save.worn.iter().filter_map(base);
        worn.extend(bases.map(|b| (b.key.as_str(), &b.effects[..])));
        let is = |e: &Effect, rule: &Rule| matches!(e, Effect::When(r) if r == rule);
        let whose = |rule: &Rule| {
            let one = worn.iter().find(|w| w.1.iter().any(|e| is(e, rule)));
            one.map(|w| w.0.to_owned())
        };
        let one = |rule: Rule| Self {
            by: whose(&rule),
            rule,
            count: 0,
            row: Vec::new(),
            ready_in: 0.0,
            quiet: 0.0,
        };
        rules.into_iter().map(one).collect()
    }
}

/// What there is to hear of it. (A blast and a splash say so when they come.)
fn heard(what: &Do) -> Option<Works> {
    Some(match what {
        Do::Blast { push, .. } if *push < 0.0 => Works::Draws,
        Do::Shots { .. } => Works::Shots,
        Do::Grow { .. } => Works::Grow,
        Do::Bloom { .. } => Works::Bloom,
        Do::Bleed { .. } => Works::Bleed,
        Do::Heal { .. } => Works::Heal,
        Do::Boost { .. } => Works::Boost,
        Do::Cool { .. } => Works::Cool,
        Do::Spark {} => Works::Spark,
        Do::Blast { .. } | Do::Splash { .. } | Do::Charge { .. } => return None,
    })
}

impl Hero {
    pub(crate) fn boosted(&self, of: impl Fn(&Boost) -> f32) -> f32 {
        self.boosts.iter().map(of).sum()
    }

    /// Something has happened: `of` is the key of the attack it was about, `victim` who was hit.
    pub(crate) fn happens(
        &mut self,
        on: On,
        of: &str,
        at: V2,
        victim: Option<EnemyId>,
        out: &mut Vec<Out>,
    ) {
        let part = self.hp / self.stats.hp;
        let up = self.blow.as_ref().map_or(0.0, |b| b.since);
        let mut all = Vec::new();
        for p in &mut self.powers {
            let r = &p.rule;
            let about = r.of.is_empty() || r.of.iter().any(|o| o == of);
            if r.on != on || !about || p.ready_in > 0.0 || part > r.below {
                continue;
            }
            if r.chance < 1.0 && self.rng.unit() >= r.chance {
                continue;
            }
            if r.early > 0.0 && up > r.early {
                continue;
            }
            if r.turns > 1 {
                if p.row.iter().any(|o| o == of) {
                    p.row.clear();
                }
                p.row.push(of.to_owned());
                if p.row.len() < usize::from(r.turns) {
                    continue;
                }
                p.row.clear();
            }
            p.count += 1;
            if r.nth > 1 && !p.count.is_multiple_of(r.nth) {
                continue;
            }
            p.ready_in = r.every;
            if p.quiet <= 0.0 {
                p.quiet = 0.6;
                out.extend(p.by.clone().map(|by| Out::Worn { at, by }));
                out.extend(
                    r.does
                        .iter()
                        .filter_map(heard)
                        .map(|how| Out::Works { at, how }),
                );
            }
            all.extend(r.does.iter().cloned());
        }
        for d in all {
            self.perform(d, at, victim, out);
        }
    }

    /// Which of the slots count already for a rule that wants several different skills in a row.
    pub fn in_a_row(&self) -> [bool; 4] {
        let has = |k: &str| self.powers.iter().any(|p| p.row.iter().any(|o| o == k));
        [0, 1, 2, 3].map(|i| has(&self.kit.skills[i].key))
    }

    fn perform(&mut self, what: Do, at: V2, victim: Option<EnemyId>, out: &mut Vec<Out>) {
        match what {
            Do::Blast { after, .. } | Do::Splash { after, .. } => {
                if self.pending.len() < PENDING {
                    self.pending.push(Pending {
                        left: after,
                        at,
                        what,
                    });
                }
            }
            Do::Shots {
                count,
                degrees,
                damage,
                reach,
            } => {
                let n = f32::from(count);
                let gap = if degrees >= 360.0 {
                    degrees / n
                } else {
                    degrees / (n - 1.0).max(1.0)
                };
                let first = if degrees >= 360.0 {
                    self.rng.range(0.0, 6.0)
                } else {
                    self.face - (degrees / 2.0).to_radians()
                };
                for i in 0..count {
                    let dir = V2::from_angle(first + (gap * f32::from(i)).to_radians());
                    self.throws(Flying {
                        id: 0,
                        pos: at,
                        dir,
                        left: reach,
                        speed: 17.0,
                        size: 0.3,
                        damage,
                        stagger: 12.0,
                        push: 0.6,
                        stops: false,
                        returns: None,
                        home: false,
                        by: None,
                        // (Not the one it comes from.)
                        hit: victim.into_iter().collect(),
                    });
                }
            }
            Do::Grow {
                radius,
                secs,
                damage,
            } => {
                self.grow(Burning {
                    pos: at,
                    left: secs,
                    radius,
                    damage,
                    next: 0.25,
                    number: 0,
                    follows: false,
                });
            }
            Do::Bloom {
                reach,
                radius,
                damage,
            } => {
                let here = self.pos;
                let (burst, rest): (Vec<_>, Vec<_>) = self
                    .burning
                    .drain(..)
                    .partition(|b| b.pos.dist(here) < reach);
                self.burning = rest;
                for (i, b) in burst.into_iter().enumerate() {
                    let what = Do::Blast {
                        radius,
                        damage,
                        stagger: 12.0,
                        after: 0.0,
                        push: 0.6,
                    };
                    // One after the other, like a string of crackers.
                    self.pending.push(Pending {
                        left: i as f32 * 0.05,
                        at: b.pos,
                        what,
                    });
                }
            }
            Do::Bleed { secs, damage } => {
                let Some(enemy) = victim else { return };
                let part = damage / (secs * 2.0).max(1.0);
                self.bleeds.retain(|b| b.enemy != enemy);
                self.bleeds.push(Bleed {
                    enemy,
                    left: secs,
                    next: 0.5,
                    part,
                });
            }
            Do::Heal { part } => {
                if !self.downed {
                    self.hp = (self.hp + self.stats.hp * part).min(self.stats.hp);
                }
            }
            Do::Charge { bowl } => self.charge(bowl),
            Do::Cool { secs, of } => {
                for (i, c) in self.cooldowns.iter_mut().enumerate() {
                    if of.is_empty() || of.contains(&self.kit.skills[i].key) {
                        *c = (*c - secs).max(0.0);
                    }
                }
            }
            Do::Boost {
                secs,
                power,
                speed,
                guard,
            } => {
                let new = Boost {
                    left: secs,
                    power,
                    speed,
                    guard,
                };
                // (The same one again only lasts longer.)
                self.boosts
                    .retain(|b| (b.power, b.speed, b.guard) != (power, speed, guard));
                self.boosts.push(new);
            }
            Do::Spark {} => out.push(Out::Send(ClientMsg::Spark { pos: at.into() })),
        }
    }

    pub(crate) fn grow(&mut self, b: Burning) {
        self.burning.push(b);
        if self.burning.len() > PATCHES {
            self.burning.remove(0);
        }
    }

    /// Lets time pass for all of it.
    pub(crate) fn powers_step(&mut self, dt: f32, c: &Content, m: &Mirror, out: &mut Vec<Out>) {
        for p in &mut self.powers {
            p.ready_in -= dt;
            p.quiet -= dt;
        }
        self.boosts.retain_mut(|b| {
            b.left -= dt;
            b.left > 0.0
        });
        for p in &mut self.pending {
            p.left -= dt;
        }
        let (due, later): (Vec<_>, Vec<_>) = self.pending.drain(..).partition(|p| p.left <= 0.0);
        self.pending = later;
        for p in due {
            match p.what {
                Do::Blast {
                    radius,
                    damage,
                    stagger,
                    push,
                    ..
                } => {
                    out.push(Out::Burst { at: p.at, radius });
                    let near = |q: V2, r: f32| q.dist(p.at) < radius + r * 0.5;
                    self.bursts(m, stagger, false, p.at, near, out);
                    for (id, f) in m.foes.iter().filter(|f| f.1.can_be_hit()) {
                        let r = c.foe(f.snap.kind).map_or(0.4, |d| d.radius);
                        let off = f.pos - p.at;
                        if off.len() < radius + r * 0.5 {
                            // (Together, but not past each other.)
                            let to = off.unit() * push.max(-off.len() * 0.8);
                            self.wound(None, damage, stagger, to, *id, f.pos, out);
                        }
                    }
                }
                Do::Splash {
                    radius,
                    damage,
                    crack,
                    ..
                } => {
                    out.push(Out::Splash { at: p.at, radius });
                    out.push(Out::Send(ClientMsg::Pour {
                        pos: p.at.into(),
                        radius: (radius * 8.0).min(112.0) as u8,
                        damage: (damage * self.power()).round() as u16,
                        crack: crack as u16,
                        small: true,
                    }));
                }
                _ => {}
            }
        }
        let mut bleeds = std::mem::take(&mut self.bleeds);
        bleeds.retain_mut(|b| {
            b.left -= dt;
            b.next -= dt;
            let Some(f) = m.foes.get(&b.enemy) else {
                return false;
            };
            if b.next <= 0.0 {
                b.next += 0.5;
                self.wound(None, b.part, 0.0, V2::ZERO, b.enemy, f.pos, out);
            }
            b.left > 0.0
        });
        self.bleeds = bleeds;
    }
}
