//! The own character: moves, fights, is hurt. All of this is decided here, at once, on the
//! computer of the player; the world hears of it.
//!
//! No engine: the client's glue feeds [`Input`] and shows [`Out`]. The bot of the tests plays with
//! the same code.

use std::collections::BTreeMap;
use std::sync::Arc;

use knell_protocol::{
    Angle, ClientMsg, EnemyId, HeroAct, Item, PlayerId, PlayerState, ServerMsg, Sheet,
};

use crate::content::{AttackDef, Content, Slot, Stat, Strike, Where};
use crate::geom::{Rng, V2, turn, v2};
use crate::ground::Ground;
use crate::loot;
use crate::mirror::Mirror;

/// After a wound nothing else hits for so long.
const MERCY: f32 = 0.35;
/// A button pressed so shortly before it is possible still counts.
const EARLY: f32 = 0.18;
const FLINCH: f32 = 0.22;
/// States a second.
const STATES: f32 = 15.0;

/// What the player wants in this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    /// Direction on the ground, at most 1 long.
    pub go: V2,
    /// Place on the ground the player aims at.
    pub aim: V2,
    /// Held down.
    pub attack: bool,
    /// Pressed now.
    pub skill: Option<usize>,
    pub dodge: bool,
    pub toll: bool,
    /// Held down: help the friend next to us.
    pub help: bool,
}

/// What there is to show, and to send.
#[derive(Debug, Clone, PartialEq)]
pub enum Out {
    Send(ClientMsg),
    /// The chain (0-2) or a skill (0-3) begins: `AttackDef` in `Content::hero`.
    Swing(usize),
    Skill(usize),
    /// Its blow falls now (for the effect on the ground).
    Falls {
        skill: Option<usize>,
        at: V2,
        dir: V2,
    },
    Struck {
        enemy: EnemyId,
        pos: V2,
        damage: f32,
        crit: bool,
        /// `None`: the chain.
        skill: Option<usize>,
        /// Not a blow, only burning ground.
        burns: bool,
    },
    Hurt {
        amount: f32,
    },
    /// The dodge has saved us from something: worth a sound.
    Evaded,
    Dodge,
    Toll,
    Level(u8),
    Down,
    Up,
}

/// Everything worn and learned, summed up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub hp: f32,
    pub power: f32,
    /// Parts, not percent.
    pub guard: f32,
    pub speed: f32,
    pub haste: f32,
    pub crit: f32,
    pub bell: f32,
    pub leech: f32,
}

/// What is saved of a character (by the client).
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
pub struct Save {
    pub sheet: Sheet,
    pub xp: f32,
    pub worn: Vec<Item>,
    pub pack: Vec<Item>,
}

#[derive(Debug)]
struct Swing<'a> {
    def: &'a AttackDef,
    skill: Option<usize>,
}

/// A blow in the making or falling.
#[derive(Debug, Clone)]
struct Blow {
    skill: Option<usize>,
    /// Which of the chain.
    link: usize,
    since: f32,
    /// Where it starts, once it falls.
    from: Option<V2>,
    dir: V2,
    aim: V2,
    hit: Vec<EnemyId>,
}

/// Our own shots, and ground that burns for us.
#[derive(Debug, Clone)]
pub struct Flying {
    pub skill: usize,
    pub pos: V2,
    pub dir: V2,
    left: f32,
    hit: Vec<EnemyId>,
}

#[derive(Debug, Clone)]
pub struct Burning {
    pub skill: usize,
    pub pos: V2,
    pub left: f32,
    next: f32,
}

pub struct Hero {
    content: Arc<Content>,
    pub save: Save,
    pub stats: Stats,
    pub pos: V2,
    pub vel: V2,
    /// Radians.
    pub face: f32,
    pub aim: V2,
    pub hp: f32,
    /// 0 to 100.
    pub bell: f32,
    pub act: HeroAct,
    pub since: f32,
    /// Seconds left.
    pub cooldowns: [f32; 4],
    pub dodge_in: f32,
    pub downed: bool,
    pub flying: Vec<Flying>,
    pub burning: Vec<Burning>,
    /// Seconds beside the friend we are helping, and who it is.
    pub lifting: Option<(PlayerId, f32)>,
    blow: Option<Blow>,
    link: usize,
    chain_left: f32,
    dodging: Option<(V2, f32)>,
    mercy: f32,
    unhurt: f32,
    /// Groups that were cleared, as last heard.
    cleared: u32,
    /// A skill or dodge that was asked for a little early.
    wants: Option<(Want, f32)>,
    tell_in: f32,
    rng: Rng,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Want {
    Skill(usize),
    Dodge,
    Toll,
}

impl Hero {
    pub fn new(content: Arc<Content>, mut save: Save, seed: u64) -> Self {
        save.sheet.level = save.sheet.level.max(1);
        let stats = stats(&content, save.sheet.level, &save.worn);
        Self {
            save,
            pos: V2::ZERO,
            vel: V2::ZERO,
            face: 0.0,
            aim: V2::ZERO,
            hp: stats.hp,
            bell: 0.0,
            act: HeroAct::Idle,
            since: 0.0,
            cooldowns: [0.0; 4],
            dodge_in: 0.0,
            downed: false,
            flying: Vec::new(),
            burning: Vec::new(),
            lifting: None,
            blow: None,
            link: 0,
            chain_left: 0.0,
            dodging: None,
            mercy: 0.0,
            unhurt: 0.0,
            cleared: 0,
            wants: None,
            tell_in: 0.0,
            rng: Rng::new(seed),
            stats,
            content,
        }
    }

    /// First words to a world.
    pub fn hello(&self) -> ClientMsg {
        ClientMsg::Hello {
            version: knell_protocol::PROTOCOL_VERSION,
            content: self.content.hash,
            sheet: self.save.sheet.clone(),
            token: None,
        }
    }

    /// Takes in what the world says about us.
    pub fn take(&mut self, m: &Mirror, msg: &ServerMsg) -> Vec<Out> {
        let mut out = Vec::new();
        match msg {
            ServerMsg::Welcome { pos, area, .. } | ServerMsg::Enter { pos, area, .. } => {
                self.cleared = area.cleared;
                self.place((*pos).into());
            }
            ServerMsg::Wake { pos, .. } => {
                self.place((*pos).into());
                self.rise(1.0);
                out.push(Out::Up);
            }
            ServerMsg::Downed { player } if *player == m.me => self.downed = true,
            ServerMsg::Lifted { player, .. } if *player == m.me && self.downed => {
                self.rise(self.content.hero.lifted_hp);
                out.push(Out::Up);
            }
            ServerMsg::Death { xp, .. } => self.gain(f32::from(*xp), &mut out),
            ServerMsg::Area(a) => {
                // A place that is quiet again gives strength.
                if a.cleared & !self.cleared != 0 && !self.downed {
                    self.hp = (self.hp + self.stats.hp * 0.5).min(self.stats.hp);
                }
                self.cleared = a.cleared;
            }
            _ => {}
        }
        out
    }

    fn place(&mut self, pos: V2) {
        self.pos = pos;
        self.vel = V2::ZERO;
        (self.blow, self.dodging, self.wants) = (None, None, None);
        self.flying.clear();
        self.burning.clear();
    }

    fn rise(&mut self, part: f32) {
        self.downed = false;
        self.hp = self.stats.hp * part;
        self.mercy = 1.5;
        self.begin(HeroAct::Idle);
    }

    fn gain(&mut self, xp: f32, out: &mut Vec<Out>) {
        self.save.xp += xp;
        while self.save.sheet.level < self.content.hero.xp.most_level
            && self.save.xp >= self.needed()
        {
            self.save.xp -= self.needed();
            self.save.sheet.level += 1;
            self.dress();
            if !self.downed {
                self.hp = self.stats.hp;
            }
            out.push(Out::Level(self.save.sheet.level));
            out.push(Out::Send(ClientMsg::Sheet(self.save.sheet.clone())));
        }
    }

    /// Experience from this level to the next.
    pub fn needed(&self) -> f32 {
        let x = &self.content.hero.xp;
        (x.first * x.grow.powi(i32::from(self.save.sheet.level) - 1)).round()
    }

    /// Puts an item on; returns what it replaces.
    pub fn wear(&mut self, item: Item) -> Option<Item> {
        let c = self.content.clone();
        let slot = |i: &Item| loot::describe(&c.loot, i).map(|d| d.slot);
        let new: Slot = slot(&item)?;
        let old = self.save.worn.iter().position(|w| slot(w) == Some(new));
        let old = old.map(|i| self.save.worn.remove(i));
        self.save.worn.push(item);
        self.dress();
        old
    }

    pub fn content(&self) -> &Arc<Content> {
        &self.content
    }

    /// After a change of what is worn.
    pub fn dress(&mut self) {
        let part = self.hp / self.stats.hp;
        self.stats = stats(&self.content, self.save.sheet.level, &self.save.worn);
        self.hp = self.stats.hp * part;
    }

    fn begin(&mut self, act: HeroAct) {
        (self.act, self.since) = (act, 0.0);
    }

    /// Nothing hits us now.
    pub fn safe(&self) -> bool {
        let d = &self.content.hero.dodge;
        self.dodging.is_some_and(|(_, t)| t < d.safe)
    }

    /// One frame: moves, fights, is hurt. Call `Mirror::step` before.
    pub fn step(&mut self, dt: f32, input: &Input, m: &mut Mirror) -> Vec<Out> {
        let mut out = Vec::new();
        let content = self.content.clone();
        let Some(area) = content.area(m.area.area) else {
            return out;
        };
        let (ground, open) = (&area.ground, m.area.open);
        self.since += dt;
        self.unhurt += dt;
        self.mercy -= dt;
        self.dodge_in -= dt;
        self.chain_left -= dt;
        for c in &mut self.cooldowns {
            *c = (*c - dt).max(0.0);
        }
        if self.downed {
            self.vel = V2::ZERO;
        } else {
            self.aim = input.aim;
            self.want(dt, input);
            self.start(input.attack, m, &mut out);
            self.help(dt, input, m, &mut out);
            self.walk(dt, input, ground, open);
            self.stay_out(dt, m, ground, open);
            self.strike(dt, m, ground, open, &mut out);
            self.suffer(m, ground, open, &mut out);
            let [after, part] = content.hero.mend;
            if self.unhurt > after {
                self.hp = (self.hp + self.stats.hp * part * dt).min(self.stats.hp);
            }
        }
        self.fly(dt, m, ground, open, &mut out);
        self.tell_in -= dt;
        if self.tell_in <= 0.0 {
            self.tell_in = (self.tell_in + 1.0 / STATES).max(0.0);
            out.push(Out::Send(ClientMsg::State(self.state())));
        }
        out
    }

    pub fn state(&self) -> PlayerState {
        PlayerState {
            pos: self.pos.into(),
            vel: [(self.vel.x * 8.0) as i8, (self.vel.z * 8.0) as i8],
            face: Angle::new(self.face),
            aim: Angle::new((self.aim - self.pos).angle()),
            act: self.act,
            since: (self.since * 50.0).min(255.0) as u8,
            hp: self.hp.ceil().max(0.0) as u16,
            hp_max: self.stats.hp as u16,
            bell: self.bell as u8,
        }
    }

    fn want(&mut self, dt: f32, input: &Input) {
        if let Some((_, left)) = &mut self.wants {
            *left -= dt;
        }
        self.wants = self.wants.filter(|w| w.1 > 0.0);
        let new = if input.dodge {
            Some(Want::Dodge)
        } else if input.toll {
            Some(Want::Toll)
        } else {
            input.skill.filter(|s| *s < 4).map(Want::Skill)
        };
        if let Some(w) = new {
            self.wants = Some((w, EARLY));
        }
    }

    fn def<'a>(&self, c: &'a Content, b: &Blow) -> Swing<'a> {
        let def = match b.skill {
            Some(s) => &c.hero.skills[s],
            None => &c.hero.chain[b.link],
        };
        Swing {
            def,
            skill: b.skill,
        }
    }

    /// Begins what is wanted, if it can begin now.
    fn start(&mut self, attack: bool, m: &Mirror, out: &mut Vec<Out>) {
        let c = self.content.clone();
        if self.dodging.is_some() {
            return;
        }
        // A dodge breaks off everything, other things wait until the blow has fallen.
        let busy = self.blow.as_ref().is_some_and(|b| {
            let d = self.def(&c, b).def;
            b.since < d.windup + d.active.max(d.recover * 0.7)
        });
        let flinches = self.act == HeroAct::Flinch && self.since < FLINCH;
        match self.wants.map(|w| w.0) {
            Some(Want::Dodge) if self.dodge_in <= 0.0 => {
                self.wants = None;
                self.blow = None;
                let to = if self.vel.len() > 0.5 {
                    self.vel.unit()
                } else {
                    V2::from_angle(self.face)
                };
                self.dodging = Some((to, 0.0));
                self.dodge_in = c.hero.dodge.cooldown;
                self.face = to.angle();
                self.begin(HeroAct::Dodge);
                out.push(Out::Dodge);
            }
            Some(Want::Toll) if self.bell >= 100.0 && !busy => {
                self.wants = None;
                self.bell = 0.0;
                self.blow = None;
                self.begin(HeroAct::Toll);
                out.push(Out::Toll);
                out.push(Out::Send(ClientMsg::Toll {
                    pos: self.pos.into(),
                }));
            }
            Some(Want::Skill(s)) if self.cooldowns[s] <= 0.0 && !busy && !flinches => {
                self.wants = None;
                self.cooldowns[s] = c.hero.skills[s].cooldown * (1.0 - self.stats.haste);
                self.swing(Some(s), m, out);
            }
            _ if attack && self.blow.is_none() && !flinches => self.swing(None, m, out),
            _ => {}
        }
    }

    fn swing(&mut self, skill: Option<usize>, m: &Mirror, out: &mut Vec<Out>) {
        let to = self.aim - self.pos;
        let dir = if to.len() < 0.05 {
            V2::from_angle(self.face)
        } else {
            to.unit()
        };
        self.face = dir.angle();
        let link = if self.chain_left > 0.0 { self.link } else { 0 };
        let b = Blow {
            skill,
            link,
            since: 0.0,
            from: None,
            dir,
            aim: self.aim,
            hit: Vec::new(),
        };
        self.blow = Some(b);
        let (act, source) = match skill {
            Some(s) => {
                out.push(Out::Skill(s));
                let acts = [
                    HeroAct::Skill1,
                    HeroAct::Skill2,
                    HeroAct::Skill3,
                    HeroAct::Skill4,
                ];
                (acts[s], s as u8 + 1)
            }
            None => {
                out.push(Out::Swing(link));
                ([HeroAct::Swing1, HeroAct::Swing2, HeroAct::Swing3][link], 0)
            }
        };
        self.begin(act);
        // (Nobody else there: nobody to tell.)
        if skill.is_some() && !m.friends.is_empty() {
            let (pos, aim) = (self.pos.into(), self.aim.into());
            out.push(Out::Send(ClientMsg::Cast { source, pos, aim }));
        }
    }

    fn help(&mut self, dt: f32, input: &Input, m: &Mirror, out: &mut Vec<Out>) {
        let near = |f: &&crate::mirror::Friend| {
            f.info.downed && f.state.is_some() && f.pos.dist(self.pos) < 2.2
        };
        let friend = m.friends.values().find(near).map(|f| f.info.id);
        let free = self.blow.is_none() && self.dodging.is_none() && input.go.len() < 0.1;
        let Some(id) = friend.filter(|_| input.help && free) else {
            self.lifting = None;
            return;
        };
        let since = self.lifting.filter(|l| l.0 == id).map_or(0.0, |l| l.1) + dt;
        self.lifting = Some((id, since));
        if self.act != HeroAct::Help {
            self.begin(HeroAct::Help);
        }
        if since >= self.content.hero.lift {
            self.lifting = None;
            out.push(Out::Send(ClientMsg::Lift { friend: id }));
        }
    }

    fn walk(&mut self, dt: f32, input: &Input, ground: &Ground, open: u32) {
        let c = self.content.clone();
        let (h, r) = (&c.hero, c.hero.radius);
        let before = self.pos;
        if let Some((dir, t)) = &mut self.dodging {
            // Fast at first, and slower towards the end.
            let part = |t: f32| {
                let k = (t / h.dodge.secs).min(1.0);
                k * (1.6 - 0.6 * k)
            };
            let by = *dir * (h.dodge.length * (part(*t + dt) - part(*t)));
            *t += dt;
            let over = *t >= h.dodge.secs;
            self.pos = ground.slide(self.pos, by, r, open);
            if over {
                self.dodging = None;
                self.begin(HeroAct::Idle);
            }
        } else if let Some(b) = &self.blow {
            let d = self.def(&c, b).def;
            if let (Strike::Dash { length, .. }, true) = (d.strike, b.since >= d.windup) {
                if b.since < d.windup + d.active {
                    let by = b.dir * (length / d.active * dt);
                    self.pos = ground.slide(self.pos, by, r, open);
                }
            } else if b.since < d.windup {
                let by = b.dir * (d.step / d.windup * dt);
                self.pos = ground.slide(self.pos, by, r, open);
            }
        } else if self.lifting.is_none() {
            let slow = if self.act == HeroAct::Toll && self.since < 0.35 {
                0.35
            } else {
                1.0
            };
            let v = input.go.at_most(1.0) * (h.speed * self.stats.speed * slow);
            self.pos = ground.slide(self.pos, v * dt, r, open);
            if v.len() > 0.2 {
                self.face += turn(self.face, v.angle()) * (dt * 18.0).min(1.0);
            }
            let holds = match self.act {
                HeroAct::Toll => self.since < 0.5,
                HeroAct::Flinch => self.since < FLINCH,
                _ => false,
            };
            let act = if v.len() > 0.2 {
                HeroAct::Run
            } else {
                HeroAct::Idle
            };
            if !holds && self.act != act {
                self.begin(act);
            }
        }
        self.vel = (self.pos - before) * (1.0 / dt.max(1e-3));
    }

    /// Nobody stands inside a boss. (Smaller ones make room by themselves.)
    fn stay_out(&mut self, dt: f32, m: &Mirror, ground: &Ground, open: u32) {
        for f in m.foes.values() {
            let Some(d) = self.content.foe(f.snap.kind).filter(|d| d.is_boss()) else {
                continue;
            };
            let off = self.pos - f.pos;
            let gap = d.radius + self.content.hero.radius - off.len();
            if gap > 0.0 {
                let way = if off.len() < 0.01 {
                    v2(0.0, 1.0)
                } else {
                    off.unit()
                };
                // (Shoved aside, not thrown: he may run into us.)
                let by = way * gap.min(14.0 * dt);
                self.pos = ground.slide(self.pos, by, self.content.hero.radius, open);
            }
        }
    }

    /// Our own blow goes on, and lands on whom it touches.
    fn strike(&mut self, dt: f32, m: &Mirror, ground: &Ground, open: u32, out: &mut Vec<Out>) {
        let c = self.content.clone();
        let Some(mut b) = self.blow.take() else {
            return;
        };
        let Swing { def, skill } = self.def(&c, &b);
        b.since += dt;
        if b.since >= def.windup {
            let from = *b.from.get_or_insert_with(|| {
                let at = match def.strike {
                    Strike::Blast {
                        at: Where::Target, ..
                    } => {
                        // Not farther than it reaches, and never into a wall.
                        let far = (b.aim - self.pos).at_most(def.range[1]);
                        ground.free(self.pos + far, 0.3, open)
                    }
                    Strike::Blast {
                        at: Where::Ahead(m),
                        ..
                    } => self.pos + b.dir * m,
                    _ => self.pos,
                };
                out.push(Out::Falls {
                    skill,
                    at,
                    dir: b.dir,
                });
                if let (
                    Strike::Shots {
                        count,
                        degrees,
                        reach,
                        ..
                    },
                    Some(skill),
                ) = (def.strike, skill)
                {
                    for i in 0..count {
                        let n = f32::from(count);
                        let off = (f32::from(i) - (n - 1.0) / 2.0) * degrees / (n - 1.0).max(1.0);
                        let dir = V2::from_angle(b.dir.angle() + off.to_radians());
                        let f = Flying {
                            skill,
                            pos: self.pos,
                            dir,
                            left: reach,
                            hit: Vec::new(),
                        };
                        self.flying.push(f);
                    }
                }
                if let (Some(l), Some(skill)) = (def.leaves, skill) {
                    self.burning.push(Burning {
                        skill,
                        pos: at,
                        left: l.secs,
                        next: 0.5,
                    });
                }
                at
            });
            let t = b.since - def.windup;
            let hits: Vec<(EnemyId, V2)> = m
                .foes
                .iter()
                .filter(|(id, f)| {
                    let r = c.foe(f.snap.kind).map_or(0.4, |d| d.radius);
                    f.can_be_hit()
                        && !b.hit.contains(id)
                        && def.touches(from, b.dir, &[from], t, f.pos, r)
                })
                .map(|(id, f)| (*id, f.pos))
                .collect();
            for (id, pos) in hits {
                b.hit.push(id);
                self.land(def, 1.0, skill, id, pos, out);
            }
        }
        if b.since < def.windup + def.active.max(def.recover) {
            self.blow = Some(b);
        } else {
            if skill.is_none() {
                self.link = (b.link + 1) % 3;
                self.chain_left = c.hero.chain_gap;
            }
            self.begin(HeroAct::Idle);
        }
    }

    fn land(
        &mut self,
        def: &AttackDef,
        times: f32,
        skill: Option<usize>,
        enemy: EnemyId,
        pos: V2,
        out: &mut Vec<Out>,
    ) {
        let h = &self.content.hero;
        let crit = self.rng.unit() < self.stats.crit;
        let k = times * self.rng.range(0.92, 1.08) * if crit { h.crit[1] } else { 1.0 };
        let damage = (self.stats.power * def.damage * k).round().max(1.0);
        let off = (pos - self.pos).unit();
        out.push(Out::Struck {
            enemy,
            pos,
            damage,
            crit,
            skill,
            burns: times < 1.0,
        });
        out.push(Out::Send(ClientMsg::Hit {
            enemy,
            source: skill.map_or(0, |s| s as u8 + 1),
            damage: damage as u16,
            stagger: (def.stagger * times) as u8,
            crit,
            dir: Angle::new(off.angle()),
            push: (def.push * times * 8.0) as u8,
        }));
        self.bell = (self.bell + h.toll.charge_hit * times * self.stats.bell).min(100.0);
        self.hp = (self.hp + self.stats.leech * times).min(self.stats.hp);
    }

    /// Our shots and burning ground.
    fn fly(&mut self, dt: f32, m: &Mirror, ground: &Ground, open: u32, out: &mut Vec<Out>) {
        let c = self.content.clone();
        let radius = |kind: u8| c.foe(kind).map_or(0.4, |d| d.radius);
        let mut flying = std::mem::take(&mut self.flying);
        flying.retain_mut(|f| {
            let def = &c.hero.skills[f.skill];
            let Strike::Shots { speed, size, .. } = def.strike else {
                return false;
            };
            let before = f.pos;
            f.pos += f.dir * (speed * dt);
            f.left -= speed * dt;
            for (id, foe) in m.foes.iter().filter(|f| f.1.can_be_hit()) {
                let near = crate::geom::on_segment(foe.pos, before, f.pos).dist(foe.pos);
                if near < size + radius(foe.snap.kind) && !f.hit.contains(id) {
                    f.hit.push(*id);
                    self.land(def, 1.0, Some(f.skill), *id, foe.pos, out);
                }
            }
            f.left > 0.0 && ground.clearance(f.pos, open) > 0.0
        });
        self.flying = flying;
        let mut burning = std::mem::take(&mut self.burning);
        for b in &mut burning {
            b.left -= dt;
            b.next -= dt;
            let def = &c.hero.skills[b.skill];
            let Some(l) = def.leaves.filter(|_| b.next <= 0.0) else {
                continue;
            };
            b.next += 0.5;
            let share = l.damage / def.damage.max(0.01);
            for (id, foe) in m.foes.iter().filter(|f| f.1.can_be_hit()) {
                if foe.pos.dist(b.pos) < l.radius + radius(foe.snap.kind) * 0.5 {
                    self.land(def, share, Some(b.skill), *id, foe.pos, out);
                }
            }
        }
        burning.retain(|b| b.left > 0.0);
        self.burning = burning;
    }

    /// Whatever touches us now.
    fn suffer(&mut self, m: &mut Mirror, ground: &Ground, open: u32, out: &mut Vec<Out>) {
        let c = self.content.clone();
        let now = m.now;
        // (Kind to the player: a little thinner than the body.)
        let (pos, r) = (self.pos, c.hero.radius * 0.7);
        let mut wounds: Vec<(f32, V2)> = Vec::new();
        let mut evaded = false;
        let safe = self.safe();
        let mercy = self.mercy > 0.0;
        for i in 0..m.threats.len() {
            let t = &m.threats[i];
            let Some(def) = crate::mirror::attack_def(&c, t.kind, t.attack) else {
                continue;
            };
            let since = ((now - f64::from(t.lands)) / 1000.0) as f32;
            if t.spent || !def.touches(t.from, t.dir, &t.marks, since, pos, r) {
                continue;
            }
            // (A dash stops at walls.)
            let dash = matches!(def.strike, Strike::Dash { .. });
            if dash && !ground.clear(t.from, pos, 0.02, open) {
                continue;
            }
            let damage = m.damage(&c, t.enemy, t.kind, t.attack);
            let away = if dash { t.dir } else { (pos - t.from).unit() };
            let push = away * def.push;
            evaded |= safe;
            // Dodged once is dodged, but for those that go on: they get another try.
            let goes_on = def.active > 0.4;
            m.threats[i].spent = !(safe && goes_on);
            if !safe && damage > 0.0 {
                wounds.push((damage, push));
            }
        }
        for i in 0..m.shots.len() {
            let s = &m.shots[i];
            let near = now >= f64::from(s.at) && s.pos(now).dist(pos) < s.size + r;
            if s.spent || !near {
                continue;
            }
            if safe {
                evaded = true;
                continue;
            }
            let push = crate::mirror::attack_def(&c, s.kind, s.attack).map_or(0.0, |d| d.push);
            wounds.push((m.damage(&c, s.enemy, s.kind, s.attack), s.dir * push));
            m.shots[i].spent = true;
        }
        let mut burns = 0.0;
        for d in &mut m.dangers {
            let z = &d.zone;
            let from = f64::from(z.at) + f64::from(z.windup);
            let until = from + f64::from(z.life).max(90.0);
            let radius = f32::from(z.radius) / 16.0;
            if now < from.max(d.next) || now > until || V2::from(z.pos).dist(pos) > radius + r * 0.5
            {
                continue;
            }
            d.next = if z.life == 0 { f64::MAX } else { now + 500.0 };
            if safe {
                evaded = true;
            } else if z.life == 0 {
                wounds.push((f32::from(z.damage), (pos - z.pos.into()).unit()));
            } else {
                burns += f32::from(z.damage);
            }
        }
        if evaded && !out.contains(&Out::Evaded) {
            out.push(Out::Evaded);
        }
        // Several at once count as the worst of them.
        let worst = wounds
            .into_iter()
            .filter(|_| !mercy)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let (amount, push) = worst.unwrap_or_default();
        let total = (amount + burns) * (1.0 - self.stats.guard);
        if total <= 0.0 {
            return;
        }
        let total = total.round().max(1.0);
        self.unhurt = 0.0;
        self.hp -= total;
        out.push(Out::Hurt { amount: total });
        if amount > 0.0 {
            self.mercy = MERCY;
            self.pos = ground.slide(self.pos, push, c.hero.radius, open);
            let charge = c.hero.toll.charge_hurt * self.stats.bell;
            self.bell = (self.bell + charge).min(100.0);
            self.lifting = None;
            // Light blows don't stop us.
            if amount > self.stats.hp * 0.12 {
                self.blow = None;
                self.begin(HeroAct::Flinch);
            }
        }
        if !m.friends.is_empty() {
            out.push(Out::Send(ClientMsg::Hurt {
                amount: total as u16,
            }));
        }
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.downed = true;
            (self.blow, self.dodging, self.lifting, self.wants) = (None, None, None, None);
            self.begin(HeroAct::Downed);
            out.push(Out::Down);
            out.push(Out::Send(ClientMsg::Downed));
        }
    }
}

/// What a level and these items make.
pub fn stats(c: &Content, level: u8, worn: &[Item]) -> Stats {
    let h = &c.hero;
    let more = f32::from(level.max(1) - 1);
    let sum: BTreeMap<Stat, f32> = loot::total(&c.loot, worn);
    let of = |s: Stat| sum.get(&s).copied().unwrap_or(0.0);
    let part = |s: Stat, most: f32| (of(s) / 100.0).min(most);
    Stats {
        hp: h.hp + h.hp_per_level * more + of(Stat::Health),
        power: (h.power + h.power_per_level * more + of(Stat::Power))
            * (1.0 + part(Stat::Might, 9.0)),
        guard: part(Stat::Guard, 0.6),
        speed: 1.0 + part(Stat::Speed, 0.35),
        haste: part(Stat::Haste, 0.4),
        crit: h.crit[0] + part(Stat::Crit, 0.6),
        bell: 1.0 + part(Stat::Bell, 1.5),
        leech: of(Stat::Leech),
    }
}
