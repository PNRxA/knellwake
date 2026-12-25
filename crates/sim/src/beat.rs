//! Those who strike in time: while somebody beats time for a group, all blows of the others land on
//! the beat, all at once, and nothing happens in between. A Toll while the hands go up breaks it.

use knell_protocol::{Act, ServerMsg};

use crate::content::{AttackDef, Content, FoeDef};
use crate::foe::{Around, Foe};
use crate::run::{Blow, Run, Scope};

/// How a group strikes just now.
#[derive(Debug, Clone, Copy)]
pub struct Time {
    pub group: usize,
    /// Seconds until the next beat. `None`: nobody beats time, and nobody strikes.
    pub left: Option<f32>,
    /// So many seconds before that the hands go up.
    pub upbeat: f32,
}

/// Which attack a kind that beats time does before beat number `n`.
fn upbeat(d: &FoeDef, n: u32) -> Option<usize> {
    let b = d.beat.as_ref()?;
    let holds = n % u32::from(b.each.max(1)) == u32::from(b.each.max(1)) - 1;
    let key = if holds { &b.holds } else { &b.key };
    d.attacks.iter().position(|a| a.key == *key)
}

impl FoeDef {
    /// Whether this attack is the sign for the others.
    pub fn is_upbeat(&self, a: &AttackDef) -> bool {
        self.beat
            .as_ref()
            .is_some_and(|b| b.key == a.key || b.holds == a.key)
    }
}

impl Foe {
    /// Whether its hands are up.
    pub(crate) fn conducts(&self, d: &FoeDef) -> bool {
        self.act == Act::Windup && d.is_upbeat(d.attack(self.attack))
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
        for f in self.foes.iter_mut().filter(|f| f.awake) {
            let d = &c.foes[f.def];
            let Some(b) = &d.beat else {
                continue;
            };
            f.filled = (f.filled - dt).max(0.0);
            let every = (b.secs * 1000.0) as u32;
            let (n, left) = (at / every + 1, (every - at % every) as f32 / 1000.0);
            let Some(i) = upbeat(d, n) else {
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

    /// A Toll into the beat: silence for a while, and what was meant for the players hits those
    /// who stand together.
    pub(crate) fn breaks(&mut self, c: &Content, at: u32, i: usize) {
        let (id, group, pos) = {
            let f = &mut self.foes[i];
            let b = c.foes[f.def].beat.as_ref();
            f.filled = b.map_or(0.0, |b| b.hushed);
            (f.id, f.group, f.pos)
        };
        self.out
            .push((Scope::Near(pos), ServerMsg::Cracked { at, enemy: id }));
        self.unbalance(c, at, i, 2.0);
        let part = c.foes[self.foes[i].def]
            .beat
            .as_ref()
            .map_or(0.0, |b| b.part);
        let others = self.foes.iter().filter(|f| f.group == group && f.awake);
        let others: Vec<_> = others
            .filter(|f| f.id != id && !f.untouchable())
            .map(|f| (f.id, f.hp_max * part))
            .collect();
        for (id, damage) in others {
            if let Some(k) = self.foes.iter().position(|f| f.id == id) {
                self.unbalance(c, at, k, 1.3);
                let blow = Blow {
                    damage,
                    stagger: 0.0,
                    crit: false,
                    push: crate::geom::V2::ZERO,
                    by: None,
                };
                self.blow(c, at, id, blow);
            }
        }
    }
}
