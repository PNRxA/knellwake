//! Those who strike in time: while somebody beats time for a group, all blows of the others land on
//! the beat, all at once, and nothing happens in between. A Pouring while the hands go up breaks it.

use knell_protocol::{Act, EnemyId, ServerMsg};

use crate::content::{AttackDef, Content, FoeDef, Strike};
use crate::foe::{Around, Foe};
use crate::geom::V2;
use crate::run::{Blow, Run, Scope};

/// So long after a Pouring into the beat the others hit each other.
const QUARREL: f32 = 0.4;

/// How a group strikes just now.
#[derive(Debug, Clone, Copy)]
pub struct Time {
    pub group: usize,
    /// Seconds until the next beat. `None`: nobody beats time, and nobody strikes.
    pub left: Option<f32>,
    /// So many seconds before that the hands go up.
    pub upbeat: f32,
}

/// The sign before beat number `n`, for one who has `brood` of those it calls.
fn sign(d: &FoeDef, n: u32, brood: usize) -> Option<usize> {
    let signs = &d.beat.as_ref()?.signs;
    let find = |key: &String| d.attacks.iter().position(|a| a.key == *key);
    let i = find(signs.get(n as usize % signs.len().max(1))?)?;
    let vain =
        matches!(d.attacks[i].strike, Strike::Call { most, .. } if brood >= usize::from(most));
    if vain { find(&signs[0]) } else { Some(i) }
}

impl FoeDef {
    /// Whether this attack is the sign for the others.
    pub fn is_sign(&self, a: &AttackDef) -> bool {
        self.beat.as_ref().is_some_and(|b| b.signs.contains(&a.key))
    }
}

impl Foe {
    /// Whether its hands are up.
    pub(crate) fn conducts(&self, d: &FoeDef) -> bool {
        self.act == Act::Windup && d.is_sign(d.attack(self.attack))
    }

    pub(crate) fn time<'a>(&self, a: &Around<'a>) -> Option<&'a Time> {
        a.times.iter().find(|t| t.group == self.group)
    }

    /// Whether attack `i` may begin now, so that it lands when it should.
    pub(crate) fn in_time(&self, d: &FoeDef, a: &Around, i: usize) -> bool {
        let Some(t) = self.time(a) else {
            return true;
        };
        let at = d.attack(i);
        if d.beat.is_some() {
            // (Its own blows are over before its hands have to go up.)
            let takes = at.windup + at.active + at.recover;
            return t.left.is_none_or(|l| l > takes + t.upbeat);
        }
        t.left
            .is_some_and(|l| l >= at.windup && l < at.windup + 1.5 * a.dt)
    }
}

impl Run {
    /// The time each group strikes in, by the clock of the world.
    pub(crate) fn times(&mut self, c: &Content, at: u32, dt: f32) -> Vec<Time> {
        let mut all = vec![];
        let mut broods = std::collections::BTreeMap::<EnemyId, usize>::new();
        for owner in self.foes.iter().filter_map(|f| f.owner) {
            *broods.entry(owner).or_default() += 1;
        }
        for f in self.foes.iter_mut().filter(|f| f.awake) {
            let d = &c.foes[f.def];
            let Some(b) = &d.beat else {
                continue;
            };
            f.filled = (f.filled - dt).max(0.0);
            let every = (b.secs * 1000.0) as u32;
            let (n, left) = (at / every + 1, (every - at % every) as f32 / 1000.0);
            let brood = broods.get(&f.id).copied().unwrap_or(0);
            let Some(i) = sign(d, n, brood) else {
                continue;
            };
            let rests = f.filled > 0.0 || matches!(f.act, Act::Stagger | Act::Change);
            let up = d.attacks[i].windup;
            // (Each beat once, however the steps fall.)
            let due = left <= up + dt && left > up - 2.0 * dt && f.fed != n as u8;
            if !rests && due && f.act == Act::Move {
                f.fed = n as u8;
                f.order = Some((i, f.pos));
            }
            all.push(Time {
                group: f.group,
                left: (!rests).then_some(left),
                upbeat: up,
            });
        }
        all
    }

    /// The hands of number `i` have been struck down: those who were about to strike stop.
    pub(crate) fn stops(&mut self, c: &Content, at: u32, i: usize) {
        let group = self.foes[i].group;
        for k in 0..self.foes.len() {
            let f = &self.foes[k];
            if k != i && f.group == group && f.act == Act::Windup {
                self.unbalance(c, at, k, 0.6);
            }
        }
    }

    /// A Pouring into the beat: silence for a while, and what was meant for the players hits those
    /// who stand together.
    pub(crate) fn breaks(&mut self, c: &Content, at: u32, i: usize) {
        let (id, group, pos, part) = {
            let f = &mut self.foes[i];
            let b = c.foes[f.def].beat.as_ref();
            f.filled = b.map_or(0.0, |b| b.hushed);
            (f.id, f.group, f.pos, b.map_or(0.0, |b| b.part))
        };
        self.out
            .push((Scope::Near(pos), ServerMsg::Cracked { at, enemy: id }));
        self.unbalance(c, at, i, 2.0);
        let there = |f: &&Foe| f.group == group && f.awake && f.id != id && !f.untouchable();
        let there = self.foes.iter().filter(there);
        let all: Vec<(EnemyId, V2)> = there.map(|f| (f.id, f.pos)).collect();
        // Each hits the nearest who has not been hit yet, so that everybody gets one.
        let mut left = all.clone();
        for (by, from) in all {
            let near = left.iter().enumerate().filter(|(_, l)| l.0 != by);
            let near = near.min_by(|a, b| a.1.1.dist(from).total_cmp(&b.1.1.dist(from)));
            if let Some(k) = near.map(|n| n.0) {
                let (enemy, to) = left.swap_remove(k);
                self.quarrels.push((QUARREL, by, enemy, part));
                let lands = at + (QUARREL * 1000.0) as u32;
                let said = ServerMsg::Quarrel {
                    at: lands,
                    by,
                    enemy,
                };
                self.out.push((Scope::Near(from), said));
                if let Some(f) = self.foes.iter_mut().find(|f| f.id == by) {
                    f.face = (to - from).angle();
                }
            }
            if let Some(k) = self.foes.iter().position(|f| f.id == by) {
                self.unbalance(c, at, k, QUARREL + 0.3);
            }
        }
    }

    /// Blows of enemies at each other.
    pub(crate) fn quarrel(&mut self, c: &Content, at: u32, dt: f32) {
        let mut due = vec![];
        self.quarrels.retain_mut(|q| {
            q.0 -= dt;
            if q.0 <= 0.0 {
                due.push(*q);
            }
            q.0 > 0.0
        });
        for (_, _, enemy, part) in due {
            // (Whoever has died meanwhile has still struck.)
            let Some(k) = self.foes.iter().position(|f| f.id == enemy) else {
                continue;
            };
            self.unbalance(c, at, k, 1.3);
            let blow = Blow {
                damage: self.foes[k].hp_max * part,
                stagger: 0.0,
                crit: false,
                push: V2::ZERO,
                by: None,
            };
            self.blow(c, at, enemy, blow);
        }
    }
}
