//! Things of the place that break: crates and jars, tables, carts, crosses, hay. Blows of either side burst them, and what
//! was solid is in nobody's way any more. A few do something: oil and hay burn for a moment, a cart or a stack falls the way
//! it was struck, candles go out. Which they are stands in the areas (`breaks` of a prop), what they are like in
//! `breaks.json`.
//!
//! The world counts the blows, and what is broken is broken for everybody until the place begins anew ([`Run::reset`]). The
//! own hero does not wait for its word: what their blow or their dodge bursts is out of their way at once
//! ([`Hero::ways`]). Nothing ever becomes whole while somebody is about, so the two cannot disagree for long.

use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Shr};

use knell_protocol::{Angle, ClientMsg, EnemyId, List, PlayerId, ServerMsg, Zone, ZoneKind};
use serde::Deserialize;

use crate::content::{Area, AreaDef, AttackDef, Content, Strike};
use crate::geom::{Shape, V2, on_segment, v2};
use crate::hero::{Hero, Out};
use crate::mirror::Mirror;
use crate::run::{Blow, Run, Scope};

/// Most of them in one area.
pub const MOST: usize = 256;
/// A blow that puts somebody so far off balance counts twice.
const HARD: f32 = 12.0;
/// Whoever rolls or charges bursts what is so near ahead of them.
const AHEAD: f32 = 0.3;
/// Hay and oil so near to a fire catch it.
const LEAPS: f32 = 0.5;
/// The world believes in blows from no farther than this.
const FAR: f32 = 40.0;

// ---- What there is -------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreaksDef {
    pub gold: PurseDef,
    pub broth: BrothDef,
    /// How often there is a thing in one.
    pub thing: f32,
    pub fire: BlazeDef,
    pub fall: FallDef,
    pub kinds: Vec<BreakDef>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PurseDef {
    pub chance: f32,
    /// At level 1; it grows as all gold does.
    pub amount: f32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrothDef {
    pub chance: f32,
    /// Least and most, as parts of a draught.
    pub part: [f32; 2],
}

/// Spilled oil and burning hay.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlazeDef {
    pub radius: f32,
    /// It is seen for so long before it hurts.
    pub windup: f32,
    pub secs: f32,
    /// Health it costs a player every half second, at level 1.
    pub damage: f32,
    /// The part of their health it costs enemies in that time. (Bosses nothing.)
    pub foes: f32,
}

/// What a heavy thing does to enemies when it falls. Players see it coming and are not hurt.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FallDef {
    /// How far off its middle comes down.
    pub far: f32,
    pub radius: f32,
    pub secs: f32,
    /// At level 1.
    pub damage: f32,
    pub stagger: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreakDef {
    pub key: String,
    pub blows: u8,
    /// Whoever dodges into it bursts it.
    #[serde(default)]
    pub light: bool,
    /// How often something is in it, compared with the numbers above.
    #[serde(default)]
    pub holds: f32,
    pub does: Option<Does>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Does {
    /// Its light goes out.
    Dark,
    /// Burns as soon as it is broken.
    Oil,
    /// Burns if fire comes near.
    Hay,
    /// Falls the way it was struck.
    Falls,
}

/// The place something takes: a line with a thickness.
#[derive(Debug, Clone, Copy)]
pub struct Body {
    pub a: V2,
    pub b: V2,
    pub r: f32,
}

impl Body {
    pub fn new(s: &Shape) -> Self {
        match *s {
            Shape::Circle([x, z, r]) => Self {
                a: v2(x, z),
                b: v2(x, z),
                r,
            },
            Shape::Wall([x0, z0, x1, z1, w]) => Self {
                a: v2(x0, z0),
                b: v2(x1, z1),
                r: w / 2.0,
            },
            Shape::Poly(_) => unreachable!("no prop is one"),
        }
    }

    /// How far `p` is from its edge; negative inside.
    pub fn off(&self, p: V2) -> f32 {
        p.dist(on_segment(p, self.a, self.b)) - self.r
    }

    pub fn middle(&self) -> V2 {
        (self.a + self.b) * 0.5
    }

    /// Spots along it, for blows that ask for circles.
    fn spots(&self) -> impl Iterator<Item = V2> + use<> {
        let (a, by) = (self.a, self.b - self.a);
        let n = (by.len() / self.r.max(0.2)).ceil().min(8.0);
        (0..=n as usize).map(move |k| a + by * (k as f32 / n.max(1.0)))
    }
}

/// One thing that breaks, in the order of the props of its area.
#[derive(Debug, Clone, Copy)]
pub struct Thing {
    /// Index into the props of the area, and into the kinds.
    pub prop: usize,
    pub kind: usize,
    pub body: Body,
}

/// All of an area. (An unknown kind is told by the check of the content.)
pub fn things(def: &AreaDef, all: &BreaksDef) -> Vec<Thing> {
    let one = |(prop, p): (usize, &crate::content::PropDef)| {
        let key = p.breaks.as_ref()?;
        let kind = all.kinds.iter().position(|k| k.key == *key);
        Some(Thing {
            prop,
            kind: kind.unwrap_or_default(),
            body: Body::new(&p.body()),
        })
    };
    def.props.iter().enumerate().filter_map(one).collect()
}

impl Content {
    /// What the thing with this number is like.
    pub fn breaks_as(&self, area: &Area, thing: u8) -> Option<&BreakDef> {
        let t = area.things.get(usize::from(thing))?;
        self.breaks.kinds.get(t.kind)
    }
}

// ---- What is broken ------------------------------------------------------------------------------

/// One bit for each thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Broken([u64; MOST / 64]);

impl Broken {
    pub fn has(&self, i: u8) -> bool {
        self.0[usize::from(i / 64)] >> (i % 64) & 1 == 1
    }
    pub fn set(&mut self, i: u8) {
        self.0[usize::from(i / 64)] |= 1 << (i % 64);
    }
    pub fn is_none(&self) -> bool {
        self.0 == [0; MOST / 64]
    }
    pub fn meets(&self, o: &Self) -> bool {
        self.0.iter().zip(&o.0).any(|(a, b)| a & b != 0)
    }
    #[must_use]
    pub fn and(mut self, o: &Self) -> Self {
        self.0.iter_mut().zip(&o.0).for_each(|(a, b)| *a |= b);
        self
    }
    pub fn iter(&self) -> impl Iterator<Item = u8> {
        (0..=255).filter(|i| self.has(*i))
    }
    pub fn count(&self) -> u32 {
        self.0.iter().map(|b| b.count_ones()).sum()
    }
    /// For the wire: without the zeros at its end.
    pub fn bytes(&self) -> List<u8, 32> {
        let all: Vec<u8> = self.0.iter().flat_map(|b| b.to_le_bytes()).collect();
        let n = all.iter().rposition(|b| *b != 0).map_or(0, |i| i + 1);
        all[..n].iter().copied().collect()
    }
    pub fn read(bytes: &[u8]) -> Self {
        let mut all = Self::default();
        for (i, b) in bytes.iter().take(MOST / 8).enumerate() {
            all.0[i / 8] |= u64::from(*b) << (i % 8 * 8);
        }
        all
    }
}

/// What is in nobody's way: one bit for each gate (and root, and wall of books) that is open, and the things that are
/// broken. A plain number is the gates alone, with everything whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Open {
    pub gates: u32,
    pub broken: Broken,
}

impl From<u32> for Open {
    fn from(gates: u32) -> Self {
        Self {
            gates,
            broken: Broken::default(),
        }
    }
}
impl BitAnd<u32> for Open {
    type Output = u32;
    fn bitand(self, o: u32) -> u32 {
        self.gates & o
    }
}
impl Shr<usize> for Open {
    type Output = u32;
    fn shr(self, o: usize) -> u32 {
        self.gates >> o
    }
}
impl BitOr<u32> for Open {
    type Output = Self;
    fn bitor(self, o: u32) -> Self {
        Self {
            gates: self.gates | o,
            ..self
        }
    }
}
impl BitOrAssign<u32> for Open {
    fn bitor_assign(&mut self, o: u32) {
        self.gates |= o;
    }
}
impl BitAndAssign<u32> for Open {
    fn bitand_assign(&mut self, o: u32) {
        self.gates &= o;
    }
}

// ---- The world -----------------------------------------------------------------------------------

/// What the world keeps of it for one area. (What is broken: `Run::open`.)
#[derive(Debug, Default)]
pub struct Rubble {
    /// Blows each has taken.
    took: Vec<u8>,
    strokes: Vec<Stroke>,
    tumbles: Vec<Tumble>,
    blazes: Vec<Blaze>,
    /// Broken in this step: what is in them is shared out by the world.
    pub(crate) spilled: Vec<u8>,
}

/// A blow of an enemy, for as long as it lasts, or one of its shots.
#[derive(Debug)]
struct Stroke {
    foe: usize,
    attack: usize,
    from: V2,
    dir: V2,
    marks: Vec<V2>,
    /// ms
    lands: u32,
    /// A shot: how far it has come. It ends where something stops it.
    shot: Option<f32>,
    hit: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
struct Tumble {
    left: f32,
    pos: V2,
    dir: V2,
    by: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
struct Blaze {
    pos: V2,
    /// Seconds until it hurts next, and until it is out.
    next: f32,
    left: f32,
}

/// Who strikes, how often it counts, and where to.
#[derive(Debug, Clone, Copy)]
pub struct Smash {
    pub blows: u8,
    pub dir: V2,
    pub by: Option<usize>,
}

impl Run {
    fn things<'a>(&self, c: &'a Content) -> &'a [Thing] {
        &c.areas[self.area].things
    }

    /// Everything stands again.
    pub(crate) fn mend(&mut self) {
        self.open.broken = Broken::default();
        self.rubble = Rubble::default();
    }

    /// One of them takes a blow.
    pub fn smash(&mut self, c: &Content, at: u32, thing: u8, s: Smash) {
        let all = self.things(c);
        let i = usize::from(thing);
        if i >= all.len() || self.open.broken.has(thing) {
            return;
        }
        let def = &c.breaks.kinds[all[i].kind];
        self.rubble.took.resize(all.len(), 0);
        let took = &mut self.rubble.took[i];
        *took = took.saturating_add(s.blows.max(1)).min(def.blows);
        let left = def.blows - *took;
        let said = ServerMsg::Broke {
            at,
            thing,
            by: s.by.map(|b| PlayerId(b as u8)),
            dir: Angle::new(s.dir.angle()),
            left,
        };
        self.out.push((Scope::Area, said));
        if left > 0 {
            return;
        }
        self.open.broken.set(thing);
        self.rubble.spilled.push(thing);
        let middle = all[i].body.middle();
        match def.does {
            Some(Does::Oil) => self.blaze(c, at, thing, middle),
            Some(Does::Falls) => {
                let dir = if s.dir == V2::ZERO {
                    v2(0.0, 1.0)
                } else {
                    s.dir.unit()
                };
                self.rubble.tumbles.push(Tumble {
                    left: c.breaks.fall.secs,
                    pos: middle + dir * c.breaks.fall.far,
                    dir,
                    by: s.by,
                });
            }
            // (Struck, it only flies apart.)
            Some(Does::Hay | Does::Dark) | None => {}
        }
    }

    /// Everything within `radius` takes a blow, away from the middle.
    pub(crate) fn jolt(&mut self, c: &Content, at: u32, pos: V2, radius: f32, s: Smash) {
        for i in self.whole(c, |b| b.off(pos) < radius) {
            let away = (self.things(c)[usize::from(i)].body.middle() - pos).unit();
            let dir = if away == V2::ZERO { s.dir } else { away };
            self.smash(c, at, i, Smash { dir, ..s });
        }
    }

    /// Those that still stand and are touched.
    fn whole(&self, c: &Content, touched: impl Fn(&Body) -> bool) -> Vec<u8> {
        let all = self.things(c).iter().enumerate();
        let all = all.filter(|(i, t)| !self.open.broken.has(*i as u8) && touched(&t.body));
        all.map(|(i, _)| i as u8).collect()
    }

    /// It begins to burn there.
    fn blaze(&mut self, c: &Content, at: u32, thing: u8, pos: V2) {
        let f = &c.breaks.fire;
        self.rubble.blazes.push(Blaze {
            pos,
            next: f.windup,
            left: f.windup + f.secs,
        });
        self.danger(Zone {
            at,
            kind: ZoneKind::Thing(thing),
            pos: pos.into(),
            radius: (f.radius * 16.0) as u8,
            windup: (f.windup * 1000.0) as u16,
            life: (f.secs * 1000.0) as u16,
            damage: (f.damage * self.hits(c)).round() as u16,
        });
        self.spark(pos);
    }

    /// Fire comes here: hay and oil catch it.
    pub(crate) fn kindle(&mut self, c: &Content, at: u32, pos: V2, radius: f32) {
        let does = |i: u8| {
            let kind = self.things(c)[usize::from(i)].kind;
            c.breaks.kinds[kind].does
        };
        let near = self.whole(c, |b| b.off(pos) < radius);
        let catch: Vec<(u8, Option<Does>)> = near.into_iter().map(|i| (i, does(i))).collect();
        for (i, does) in catch {
            if !matches!(does, Some(Does::Hay | Does::Oil)) {
                continue;
            }
            let middle = self.things(c)[usize::from(i)].body.middle();
            let s = Smash {
                blows: u8::MAX,
                dir: middle - pos,
                by: None,
            };
            self.smash(c, at, i, s);
            if does == Some(Does::Hay) {
                self.blaze(c, at, i, middle);
            }
        }
    }

    /// An enemy's blow has begun to fall. (Those who charge: [`Run::charges`].)
    pub(crate) fn stroke(
        &mut self,
        at: u32,
        (foe, attack): (usize, usize),
        def: &AttackDef,
        from: V2,
        dir: V2,
        marks: &[V2],
    ) {
        if def.damage <= 0.0 || matches!(def.strike, Strike::Dash { .. }) {
            return;
        }
        let one = |dir: V2, shot: Option<f32>| Stroke {
            foe,
            attack,
            from,
            dir,
            marks: marks.to_vec(),
            lands: at,
            shot,
            hit: vec![],
        };
        if let Strike::Shots { count, degrees, .. } = def.strike {
            let dirs = crate::run::spread(dir, count, degrees);
            let all = dirs.map(|a| one(V2::from_angle(a), Some(0.0)));
            self.rubble.strokes.extend(all);
        } else {
            self.rubble.strokes.push(one(dir, None));
        }
    }

    /// How often a blow of this one counts.
    fn weighs(c: &Content, foe: usize, def: &AttackDef) -> u8 {
        let hard = matches!(
            def.strike,
            Strike::Dash { .. } | Strike::Blast { .. } | Strike::Ring { .. } | Strike::Wave { .. }
        );
        if hard || c.foes[foe].is_boss() { 2 } else { 1 }
    }

    /// Before enemies move: those in full charge burst what is in their way, whatever it is, and go on.
    pub(crate) fn charges(&mut self, c: &Content, at: u32) {
        if self.things(c).is_empty() {
            return;
        }
        let mut hit = vec![];
        for f in self
            .foes
            .iter()
            .filter(|f| f.act == knell_protocol::Act::Strike)
        {
            let d = &c.foes[f.def];
            if d.flies || !matches!(d.attack(f.attack).strike, Strike::Dash { .. }) {
                continue;
            }
            let front = f.pos + f.dir * (d.radius + AHEAD);
            for i in self.whole(c, |b| {
                b.off(front) < d.radius * 0.8 || b.off(f.pos) < d.radius
            }) {
                hit.push((i, f.dir));
            }
        }
        for (i, dir) in hit {
            let s = Smash {
                blows: u8::MAX,
                dir,
                by: None,
            };
            self.smash(c, at, i, s);
        }
    }

    /// Blows that go on, things that fall, fire.
    pub(crate) fn rubble_step(&mut self, c: &Content, area: &Area, at: u32, dt: f32) {
        if area.things.is_empty() {
            return;
        }
        let mut strokes = std::mem::take(&mut self.rubble.strokes);
        strokes.retain_mut(|s| self.stroke_step(c, area, at, dt, s));
        strokes.append(&mut self.rubble.strokes);
        self.rubble.strokes = strokes;

        for t in &mut self.rubble.tumbles {
            t.left -= dt;
        }
        while let Some(i) = self.rubble.tumbles.iter().position(|t| t.left <= 0.0) {
            let t = self.rubble.tumbles.swap_remove(i);
            self.comes_down(c, at, t);
        }

        let f = c.breaks.fire;
        for i in 0..self.rubble.blazes.len() {
            let b = &mut self.rubble.blazes[i];
            b.left -= dt;
            b.next -= dt;
            if b.next > 0.0 || b.left <= 0.0 {
                continue;
            }
            b.next += 0.5;
            let pos = b.pos;
            self.scorch(c, pos, f.radius, f.foes);
            self.kindle(c, at, pos, f.radius + LEAPS);
        }
        self.rubble.blazes.retain(|b| b.left > 0.0);
    }

    fn stroke_step(&mut self, c: &Content, area: &Area, at: u32, dt: f32, s: &mut Stroke) -> bool {
        let def = c.foes[s.foe].attack(s.attack);
        let t = at.saturating_sub(s.lands) as f32 / 1000.0;
        let blows = Self::weighs(c, s.foe, def);
        if let Some(gone) = &mut s.shot {
            let Strike::Shots {
                speed, size, reach, ..
            } = def.strike
            else {
                return false;
            };
            let from = s.from + s.dir * *gone;
            *gone += speed * dt;
            let (to, over) = (s.from + s.dir * *gone, *gone >= reach);
            for i in self.whole(c, |b| {
                b.spots()
                    .any(|p| on_segment(p, from, to).dist(p) < size + b.r)
            }) {
                let dir = s.dir;
                self.smash(
                    c,
                    at,
                    i,
                    Smash {
                        blows,
                        dir,
                        by: None,
                    },
                );
                if !self.open.broken.has(i) {
                    return false;
                }
            }
            return !over && area.ground.air(to, self.open) > size * 0.3;
        }
        // (Some are over in a moment: they count once all the same.)
        let now = t.min(def.active);
        let touched = |b: &Body| {
            b.spots()
                .any(|p| def.touches(s.from, s.dir, &s.marks, now, p, b.r))
        };
        for i in self.whole(c, touched) {
            if s.hit.contains(&i) {
                continue;
            }
            s.hit.push(i);
            let middle = self.things(c)[usize::from(i)].body.middle();
            let from = s
                .marks
                .iter()
                .min_by(|a, b| a.dist(middle).total_cmp(&b.dist(middle)));
            let dir = (middle - from.copied().unwrap_or(s.from)).unit();
            self.smash(
                c,
                at,
                i,
                Smash {
                    blows,
                    dir,
                    by: None,
                },
            );
        }
        t < def.active
    }

    fn comes_down(&mut self, c: &Content, at: u32, t: Tumble) {
        let f = &c.breaks.fall;
        let r = |d: usize| c.foes[d].radius;
        let hit = self
            .foes
            .iter()
            .filter(|m| m.awake && m.pos.dist(t.pos) < f.radius + r(m.def) * 0.5);
        let hit: Vec<EnemyId> = hit.map(|m| m.id).collect();
        for id in hit {
            let blow = Blow {
                damage: f.damage * c.foe_times(self.level).1,
                stagger: f.stagger,
                crit: false,
                push: t.dir * 0.8,
                by: t.by,
            };
            self.blow(c, at, id, blow);
        }
        let s = Smash {
            blows: 1,
            dir: t.dir,
            by: t.by,
        };
        self.jolt(c, at, t.pos, f.radius * 0.8, s);
    }

    /// Fire at this place, for enemies.
    fn scorch(&mut self, c: &Content, pos: V2, radius: f32, part: f32) {
        let mut dead = vec![];
        for f in &mut self.foes {
            let d = &c.foes[f.def];
            if d.flies || d.is_boss() || f.friend || f.untouchable() || f.pos.dist(pos) > radius {
                continue;
            }
            f.hp -= f.hp_max * part;
            if f.lit.is_none() {
                f.lit = d.tinder.map(|t| t.secs);
            }
            if f.hp <= 0.0 {
                dead.push(f.id);
            }
        }
        for id in dead {
            self.burnt(c, id);
        }
    }

    /// For somebody who comes: what is broken, and what has taken blows.
    pub(crate) fn rubble_msg(&self) -> Option<ServerMsg> {
        let cracked = self.rubble.took.iter().enumerate();
        let cracked = cracked.filter(|(i, n)| **n > 0 && !self.open.broken.has(*i as u8));
        let cracked: List<(u8, u8), 64> = cracked.map(|(i, n)| (i as u8, *n)).collect();
        let none = self.open.broken.is_none() && cracked.is_empty();
        (!none).then(|| ServerMsg::Rubble {
            broken: self.open.broken.bytes(),
            cracked,
        })
    }

    /// Goes on with what was broken in a world that is lost.
    pub(crate) fn wreck(&mut self, c: &Content, broken: Broken) {
        let n = self.things(c).len();
        for i in broken.iter().filter(|i| usize::from(*i) < n) {
            self.open.broken.set(i);
        }
    }

    /// Whether a player at `pos` can have struck this one.
    pub(crate) fn within_reach(&self, c: &Content, thing: u8, pos: V2) -> bool {
        let t = self.things(c).get(usize::from(thing));
        t.is_some_and(|t| t.body.off(pos) < FAR)
    }
}

// ---- The own hero --------------------------------------------------------------------------------

/// What we have burst ourselves and the world has not told us yet.
#[derive(Debug, Clone, Default)]
pub(crate) struct Mine {
    /// Blows of ours, by thing.
    blows: std::collections::BTreeMap<u8, u8>,
    broken: Broken,
    /// Struck by the blow we are at.
    struck: Vec<u8>,
}

impl Hero {
    /// What is in nobody's way, as we know it.
    pub fn ways(&self, m: &Mirror) -> Open {
        let mut open = m.open();
        open.broken = open.broken.and(&self.mine.broken);
        open
    }

    /// A new blow strikes everything again.
    pub(crate) fn winds_up(&mut self) {
        self.mine.struck.clear();
    }

    /// The one place where a blow of ours, whatever it is, asks what else it covers: `touches` a circle. Each thing is
    /// struck once by it (`once`), away from `from`. `stagger`: how hard.
    pub(crate) fn bursts(
        &mut self,
        m: &Mirror,
        stagger: f32,
        once: bool,
        from: V2,
        touches: impl Fn(V2, f32) -> bool,
        out: &mut Vec<Out>,
    ) -> bool {
        let c = self.content.clone();
        let Some(area) = c.area(m.area.area).filter(|a| !a.things.is_empty()) else {
            return false;
        };
        let open = self.ways(m);
        let mut any = false;
        for (i, t) in area.things.iter().enumerate() {
            let i = i as u8;
            if open.broken.has(i) || once && self.mine.struck.contains(&i) {
                continue;
            }
            if !t.body.spots().any(|p| touches(p, t.body.r)) {
                continue;
            }
            any = true;
            if once {
                self.mine.struck.push(i);
            }
            let dir = (t.body.middle() - from).unit();
            self.smashes(m, i, if stagger >= HARD { 2 } else { 1 }, dir, out);
        }
        any
    }

    fn smashes(&mut self, m: &Mirror, thing: u8, blows: u8, dir: V2, out: &mut Vec<Out>) {
        let c = self.content.clone();
        let def = c.area(m.area.area).and_then(|a| c.breaks_as(a, thing));
        let most = def.map_or(1, |d| d.blows);
        let mine = self.mine.blows.entry(thing).or_default();
        // (What the world knows of has ours in it, or soon will.)
        *mine = mine.saturating_add(blows).max(m.took(thing));
        if *mine >= most || m.took(thing).saturating_add(blows) >= most {
            self.mine.broken.set(thing);
        }
        let left = most.saturating_sub(*mine);
        out.push(Out::Smashed { thing, left, dir });
        out.push(Out::Send(ClientMsg::Smash {
            area: m.area.area,
            thing,
            blows,
            dir: Angle::new(dir.angle()),
        }));
    }

    /// Whoever rolls goes through what is light. What is in nobody's way after that.
    pub(crate) fn rolls_through(&mut self, m: &Mirror, out: &mut Vec<Out>) -> Open {
        let Some(dir) = self.rolls_to() else {
            return self.ways(m);
        };
        let c = self.content.clone();
        let Some(area) = c.area(m.area.area).filter(|a| !a.things.is_empty()) else {
            return self.ways(m);
        };
        let (pos, r) = (self.pos, c.hero.radius);
        let open = self.ways(m);
        for (i, t) in area.things.iter().enumerate() {
            let ahead = |far: f32| t.body.off(pos + dir * far) < r + 0.1;
            let (i, light) = (i as u8, c.breaks.kinds[t.kind].light);
            if light && !open.broken.has(i) && (ahead(AHEAD) || ahead(AHEAD * 2.5)) {
                self.smashes(m, i, 1, dir, out);
            }
        }
        self.ways(m)
    }

    /// A shot of ours on its way from `a` to `b`: whether something has stopped it.
    pub(crate) fn shot_stops(
        &mut self,
        m: &Mirror,
        (a, b): (V2, V2),
        size: f32,
        stagger: f32,
        out: &mut Vec<Out>,
    ) -> bool {
        let near = |p: V2, r: f32| on_segment(p, a, b).dist(p) < size + r;
        if !self.bursts(m, stagger, false, a, near, out) {
            return false;
        }
        // (Light things fly apart and it goes on; what stands holds it.)
        let c = self.content.clone();
        let area = c.area(m.area.area);
        let open = self.ways(m);
        area.is_some_and(|a| {
            let all = a.things.iter().enumerate();
            let mut left = all.filter(|(i, _)| !open.broken.has(*i as u8));
            left.any(|(_, t)| t.body.spots().any(|p| near(p, t.body.r)))
        })
    }

    pub(crate) fn mine_anew(&mut self) {
        self.mine = Mine::default();
    }
}
