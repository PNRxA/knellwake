//! Shows the skills: one's own, by what the hero says, and those of friends, by the [`Cast`] their game sends. What they do is
//! decided elsewhere; here is only what one sees and hears of it.

use godot::prelude::*;
use knell_protocol::{Cast, EnemyId, PlayerId};
use knell_sim::{AttackDef, Content, Hero, LINKED, Mirror, Strike, V2, linked};

use super::stage::{Bolt, Stage, burn, up, v3, yaw};
use crate::logic::casts;
use crate::view::View;
use crate::view::lights::Hue;

/// Numbers of things in the picture: those of ours, and of friends.
const OWN: u32 = 42_000;
const THEIRS: u32 = 43_000;

/// Something a friend has begun that goes on for a while. Only for the eye.
pub struct Theirs {
    by: PlayerId,
    cast: Cast,
    at: V2,
    /// Places, for what has several.
    marks: Vec<V2>,
    t: f32,
    /// Until the hand is done, then until it is over.
    wait: f32,
    secs: f32,
    /// Until it does something the next time.
    next: f32,
    trail: casts::Trail,
}

fn known<'a>(c: &'a Content, cast: &Cast) -> Option<&'a AttackDef> {
    Some(c.hero.skill(cast.skill)?.with(cast.way))
}

/// How wide it goes to both sides: half an angle.
fn half(d: &AttackDef) -> f32 {
    match d.strike {
        Strike::Arc { degrees, .. } => (degrees * 0.5).to_radians(),
        _ => std::f32::consts::PI,
    }
}

impl Stage {
    // ---- One's own ---------------------------------------------------------------------------

    /// The skill in this slot begins.
    pub(super) fn begins_skill(&mut self, view: &mut View, hero: &Hero, slot: usize) {
        let Some(me) = self.me else { return };
        self.begin_own(view, hero, hero.act);
        let d = &hero.kit.skills[slot];
        let own = &d.own;
        let (sound, pitch) = match d.key.as_str() {
            "scythe_turn" => ("hero/swing_heavy", 0.9),
            "coffin_nail" => ("hero/proj_shoot", 1.0),
            "hallowed_ground" => ("hero/area_cast", 1.0),
            "coffin_lid" => ("skill/lid_up", 1.0),
            "winding_sheet" => ("skill/sheet_out", 1.0),
            "grave_candle" => ("skill/candle_set", 1.0),
            "grave_salt" => ("hero/cloak", 1.3),
            "black_ribbon" => ("skill/ribbon_tie", 1.0),
            _ => ("hero/swing_heavy", 1.0),
        };
        self.hear(sound, pitch, None);
        if matches!(d.key.as_str(), "scythe_turn" | "warden_leap") {
            self.speak("effort");
        }
        if matches!(d.strike, Strike::Shots { .. }) || own.ribbon.is_some() {
            view.charge(me, d.windup);
        }
        if d.key == "hallowed_ground" {
            let bases = &hero.content().loot.bases;
            let is = |i: &knell_protocol::Item| {
                let mut all = bases.iter();
                all.any(|b| b.id == i.base && b.key == "stove_door")
            };
            if hero.save.worn.iter().any(is) {
                self.hear("relic/stove", 1.0, None);
            }
            // (The window on the floor belongs to the one that comes down at once and in one place.)
            if own.row <= 1 && own.later <= 0.0 {
                let far = (hero.aim - hero.pos).at_most(d.range[1]);
                let at = if d.is_placed() {
                    hero.pos + far
                } else {
                    hero.pos
                };
                view.fx.nova(v3(at), d.wide(), d.windup);
            }
        }
    }

    /// It falls. `at`: where; `dir`: where to.
    pub(super) fn falls_skill(
        &mut self,
        view: &mut View,
        hero: &Hero,
        slot: usize,
        (at, dir): (V2, V2),
    ) {
        let d = hero.kit.skills[slot].clone();
        self.falls(view, &d, (at, dir), hero.pos, true);
        let kneels = d.key == "hallowed_ground" && d.own.later <= 0.0;
        if kneels {
            self.hear("hero/area_release", 1.0, Some(v3(at)));
        }
        if matches!(d.strike, Strike::Dash { .. }) {
            self.hear("hero/cloak", 0.9, None);
        }
    }

    /// What is to be seen when a skill falls, whoever uses it.
    fn falls(&mut self, view: &mut View, d: &AttackDef, (at, dir): (V2, V2), from: V2, ours: bool) {
        let own = &d.own;
        let turn = yaw(dir.angle());
        let much = if ours { 1.0 } else { 0.6 };
        match (d.key.as_str(), &d.strike) {
            ("scythe_turn", Strike::Arc { reach, .. }) => {
                view.fx.wide_stroke(v3(from), turn, half(d), *reach);
            }
            ("winding_sheet", Strike::Lane { length, width }) => {
                let to = from + dir * *length;
                view.fx.sheet(v3(from), v3(to), width / 2.0);
                self.hear("skill/sheet_pull", 1.0, Some(v3(from)));
            }
            ("winding_sheet", Strike::Blast { radius, .. }) => {
                view.fx.folds(v3(at), *radius);
                self.hear("skill/sheet_pull", 1.0, Some(v3(at)));
            }
            ("grave_salt", _) => {
                let handful = if own.gathers.is_some() { 3.2 } else { 1.0 };
                view.fx
                    .salt(v3(from), turn, half(d), d.reach(), handful * much);
                self.hear("skill/salt", 1.0, Some(v3(from)));
            }
            ("hallowed_ground", _) if own.row > 1 => {
                let r = d.wide();
                for i in 0..own.row {
                    let p = from + dir * (r * 1.7 * (0.75 + f32::from(i)));
                    view.fx.heaves(v3(p), r);
                }
            }
            _ => {}
        }
    }

    /// One that goes on falls once more.
    pub(super) fn again_skill(&mut self, view: &mut View, hero: &Hero, slot: usize, dir: V2) {
        let d = hero.kit.skills[slot].clone();
        self.falls(view, &d, (hero.pos, dir), hero.pos, true);
        // (The arm throws with every second handful; the blade turns with every stroke.)
        self.throws = !self.throws;
        if d.key == "scythe_turn" || self.throws {
            self.begin_own(view, hero, hero.act);
        }
        if d.key == "scythe_turn" {
            self.hear("hero/swing_heavy", 1.05, None);
        }
    }

    /// Something of it bursts.
    pub(super) fn bursts_skill(&mut self, view: &mut View, key: &str, at: V2, r: f32) {
        let ramp = view.assets.ramp;
        let p = v3(at);
        match key {
            "hallowed_ground" | "warden_leap" => {
                view.fx.heaves(p, r);
                self.hear("skill/earth_heaves", 1.0, Some(p));
            }
            "coffin_lid" => {
                view.fx.runs_out(p, r, ramp.bone);
                self.hear("hero/after_blow", 0.9, Some(p));
            }
            "grave_candle" => {
                view.fx.runs_out(p, r, ramp.fire);
                view.fx.glow(up(at, 0.7), r + 0.6, 2.0, Hue::Candle, 0.3);
                self.hear("hero/after_blow", 1.1, Some(p));
            }
            _ => {
                view.fx.runs_out(p, r, ramp.soul);
                self.hear("skill/ribbon_burst", 1.0, Some(p));
            }
        }
    }

    /// Whatever of ours stands, stirs, burns or is tied, every frame.
    pub(super) fn sync_crafts(&mut self, view: &mut View, hero: &Hero, m: &Mirror, still: bool) {
        for (i, s) in hero.standing.iter().enumerate() {
            let id = OWN + i as u32;
            let sleeps = s.def.every <= 0.0;
            let left = s.left / s.def.secs;
            view.fx
                .grave_candle(id, v3(s.pos), left, s.def.many > 1, sleeps);
            if s.def.heals > 0.0 && !hero.downed {
                self.shines(view, id, s.pos, s.def.near);
            }
        }
        if let Some((a, b)) = hero.linked() {
            view.fx.fire_between(v3(a), v3(b));
        }
        if hero.guards()
            && let Some(id) = self.me
            && let Some(f) = view.figure(id)
        {
            let (p, turn) = (f.shown.origin, f.pose.yaw);
            view.fx
                .coffin_lid(OWN + 90, Vector3::new(p.x, 0.0, p.z), turn);
        }
        for (i, (at, r, part)) in hero.stirring().enumerate() {
            view.fx.stirs(OWN + 60 + i as u32, v3(at), r, part);
        }
        if let Some(r) = &hero.ribbon {
            let others: Vec<EnemyId> = r.others.clone();
            self.shows_ribbon(view, m, r.enemy, r.full(hero.stats.power), &others);
        }
        for (i, b) in hero.burning.iter().enumerate() {
            burn(view, 40_000 + i as u32, b.pos, b.radius, true, still);
        }
    }

    /// Where a light heals: a thin ring.
    fn shines(&self, view: &mut View, id: u32, at: V2, r: f32) {
        let gold = view.assets.ramp.gold;
        view.fx.wave(id + 30, v3(at), r, 0.06, gold);
    }

    fn shows_ribbon(
        &self,
        view: &mut View,
        m: &Mirror,
        on: EnemyId,
        full: f32,
        others: &[EnemyId],
    ) {
        let Some(id) = self.figure_of(on) else { return };
        let Some(f) = view.figure(id) else { return };
        let (p, k, mid) = (f.shown.origin, f.scale(), f.center());
        let p = Vector3::new(p.x, 0.0, p.z);
        view.fx.ribbon(p, 1.75 * k, 0.5 * k, full);
        for o in others.iter().filter(|o| m.foes.contains_key(o)) {
            let to = self.figure_of(*o).and_then(|i| view.figure(i));
            if let Some(to) = to.map(|f| f.center()) {
                view.fx.thread(mid, to);
            }
        }
    }

    // ---- Friends -----------------------------------------------------------------------------

    pub(super) fn cast(&mut self, view: &mut View, c: &Content, by: PlayerId, cast: &Cast) {
        let Some(d) = known(c, cast).cloned() else {
            return;
        };
        let (pos, aim): (V2, V2) = (cast.pos.into(), cast.aim.into());
        let size = f32::from(cast.size) / 16.0;
        if cast.then {
            let theirs = |x: &Theirs| x.by == by && x.cast.skill == cast.skill;
            if d.own.gathers.is_some() {
                let dir = (aim - pos).unit();
                return self.falls(view, &d, (pos, dir), pos, false);
            }
            if d.own.stands.is_some() {
                self.theirs
                    .retain(|x| !theirs(x) || x.marks.iter().all(|p| p.dist(pos) > 0.6));
            } else if d.own.ribbon.is_some() {
                self.theirs.retain(|x| !theirs(x));
            }
            if let Some(g) = d.own.guards.filter(|g| g.nails > 0) {
                for i in 0..g.nails {
                    let a = (aim - pos).angle();
                    let a = a + f32::from(i) * std::f32::consts::TAU / f32::from(g.nails);
                    self.nail(pos, V2::from_angle(a), 7.0, false);
                }
                return;
            }
            if d.own.guards.is_some_and(|g| g.heals > 0.0) {
                return view.fx.knocks(up(pos, 1.0), Vector3::UP);
            }
            return self.bursts_skill(view, &d.key, pos, size);
        }
        let sound = match d.key.as_str() {
            "coffin_nail" => "hero/proj_shoot",
            "hallowed_ground" => "hero/area_cast",
            "grave_candle" => "skill/candle_set",
            "coffin_lid" => "skill/lid_up",
            "winding_sheet" => "skill/sheet_out",
            "black_ribbon" => "skill/ribbon_tie",
            _ => "hero/cloak",
        };
        self.hear(sound, 1.0, Some(v3(pos)));
        let dir = if d.own.back { pos - aim } else { aim - pos }.unit();
        let far = (aim - pos).at_most(d.range[1]);
        let at = if d.is_placed() { pos + far } else { pos };
        let mut marks = vec![at];
        let secs = f32::from(cast.secs) / 10.0;
        if let Some(s) = d.own.stands.filter(|s| s.many > 1) {
            let many = casts::many(cast);
            marks = (0..many)
                .map(|i| {
                    let a = f32::from(i) * std::f32::consts::TAU / f32::from(many);
                    at + V2::from_angle(dir.angle() + a) * s.apart
                })
                .collect();
        }
        if d.own.row > 1 {
            let gap = size * 1.7;
            marks = (0..d.own.row)
                .map(|i| pos + dir * (gap * (0.75 + f32::from(i))))
                .collect();
        }
        if d.key == "hallowed_ground" && d.own.row <= 1 && d.own.later <= 0.0 {
            view.fx.nova_of_friend(v3(at), size, d.windup);
        }
        // (A ribbon that goes on, a candle set anew: there is only one of each, or this one and the last.)
        let one = d.own.ribbon.is_some() || d.own.stands.is_some();
        let mut stay = usize::from(d.own.stands.is_some() && cast.many & LINKED != 0);
        let mut i = self.theirs.len();
        while i > 0 {
            i -= 1;
            let x = &self.theirs[i];
            if one && x.by == by && x.cast.skill == cast.skill {
                if stay == 0 {
                    self.theirs.remove(i);
                } else {
                    stay -= 1;
                }
            }
        }
        let last = self.theirs.iter().filter(|x| x.by == by);
        let before = last.map(|x| x.trail.before + x.trail.n).max().unwrap_or(0);
        let whole = if d.own.again > 0.0 { d.active } else { secs };
        self.theirs.push(Theirs {
            by,
            cast: *cast,
            at,
            marks,
            t: 0.0,
            wait: if d.own.ribbon.is_some() {
                0.0
            } else {
                d.windup
            },
            secs: whole + d.own.later,
            next: 0.0,
            trail: casts::Trail {
                before,
                ..Default::default()
            },
        });
    }

    /// What friends have begun goes on.
    pub(super) fn sync_theirs(
        &mut self,
        view: &mut View,
        c: &Content,
        m: &Mirror,
        dt: f32,
        still: bool,
    ) {
        let mut all = std::mem::take(&mut self.theirs);
        // (Two sets of candles of one friend have numbers of their own.)
        let mut sets: Vec<PlayerId> = Vec::new();
        all.retain_mut(|x| {
            let Some(d) = known(c, &x.cast).cloned() else {
                return false;
            };
            let friend = m.friends.get(&x.by).filter(|f| f.state.is_some());
            let Some((pos, state)) = friend.map(|f| (f.pos, f.state)) else {
                return false;
            };
            let (before, own) = (x.t, &d.own);
            x.t += dt;
            let since = x.t - x.wait;
            if since < 0.0 {
                return true;
            }
            let from: V2 = x.cast.pos.into();
            let dir = (V2::from(x.cast.aim) - from).unit();
            let size = f32::from(x.cast.size) / 16.0;
            if before < x.wait || x.wait == 0.0 && before == 0.0 {
                self.first(view, &d, x, (from, dir), size);
            }
            // As long as they do it, or it stands there.
            let still_does = state.is_some_and(|s| s.act.skill_id() == Some(x.cast.skill));
            if own.guards.is_some() {
                if let Some(f) = self.friends_figure(x.by).and_then(|i| view.figure(i)) {
                    let (p, turn) = (f.shown.origin, f.pose.yaw);
                    let p = Vector3::new(p.x, 0.0, p.z);
                    let id = THEIRS + 90 + u32::from(x.by.0);
                    view.fx.coffin_lid(id, p, turn);
                }
                return still_does && since < d.active;
            }
            if own.again > 0.0 {
                x.next -= dt;
                if x.next <= 0.0 && since > 0.0 && still_does {
                    x.next = own.again;
                    let aim = state.map_or(dir, |s| V2::from(s.aim));
                    self.falls(view, &d, (pos, aim), pos, false);
                    if let (Some(id), "scythe_turn") = (self.friends_figure(x.by), d.key.as_str()) {
                        view.act(id, crate::view::Act::Mow, 2.0);
                    }
                }
                let goes_on = since < d.active && (still_does || since < 0.3);
                if let (Some([every, ahead]), Some(l)) = (own.trail, d.leaves) {
                    let aim = state.map_or(dir, |s| V2::from(s.aim));
                    let at = (goes_on && still_does).then(|| pos + aim * ahead);
                    x.trail.step(dt, since, at, (every, l.secs));
                    for (n, p, _) in &x.trail.all {
                        let id = 41_000 + u32::from(x.by.0) * 20 + n % 20;
                        burn(view, id, *p, l.radius, true, still);
                    }
                    return goes_on || !x.trail.all.is_empty();
                }
                return goes_on;
            }
            if own.later > since {
                for (i, p) in x.marks.iter().enumerate() {
                    let id = THEIRS + 200 + u32::from(x.by.0) * 8 + i as u32;
                    view.fx.stirs(id, v3(*p), size, since / own.later);
                }
                return true;
            }
            if own.later > 0.0 && since - dt < own.later {
                for p in x.marks.clone() {
                    self.bursts_skill(view, &d.key, p, size);
                }
            }
            if let Some(s) = own.stands {
                let left = 1.0 - since / x.secs.max(0.1);
                let set = sets.iter().filter(|b| **b == x.by).count() as u32;
                sets.push(x.by);
                for (i, p) in x.marks.iter().enumerate() {
                    let id = THEIRS + u32::from(x.by.0) * 10 + set.min(1) * 5 + i as u32;
                    let sleeps = s.every <= 0.0;
                    view.fx.grave_candle(id, v3(*p), left, s.many > 1, sleeps);
                }
                x.next -= dt;
                if s.every > 0.0 && x.next <= 0.0 {
                    // (Whom it really strikes is said by the wounds; this is where the flame goes.)
                    x.next = s.every / x.marks.len().max(1) as f32;
                    let k = (since / x.next) as usize % x.marks.len().max(1);
                    let p = x.marks.get(k).copied().unwrap_or(x.at);
                    let near = m.foes.values().filter(|f| f.can_be_hit() && !f.is_calm());
                    let near = near.filter(|f| f.pos.dist(p) < s.reach);
                    let near = near.min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)));
                    if let Some(f) = near {
                        view.fx.flame_leaps(up(p, 0.9), up(f.pos, 1.0));
                    }
                }
                return since < x.secs;
            }
            if let Some(on) = x.cast.on {
                self.shows_ribbon(view, m, on, 0.3, &[]);
                return since < x.secs && m.foes.contains_key(&on);
            }
            if d.leaves.is_some() && since < x.secs {
                let r = d.leaves.map_or(size, |l| l.radius).max(size);
                for (i, p) in x.marks.iter().enumerate() {
                    let p = if own.follows { pos } else { *p };
                    let id = 41_000 + u32::from(x.by.0) * 20 + i as u32;
                    burn(view, id, p, r, true, still);
                }
                return true;
            }
            false
        });
        for by in sets
            .iter()
            .enumerate()
            .filter(|(i, b)| sets[..*i].contains(b))
        {
            let theirs = all.iter().filter(|x| x.by == *by.1 && x.t > x.wait);
            let theirs = theirs.filter(|x| x.cast.many & LINKED != 0);
            let places = theirs
                .enumerate()
                .flat_map(|(i, x)| x.marks.iter().map(move |p| (i as u32, *p)));
            if let Some((a, b)) = linked(places) {
                view.fx.fire_between(v3(a), v3(b));
            }
        }
        self.theirs = all;
    }

    /// A friend's hand is done.
    fn first(
        &mut self,
        view: &mut View,
        d: &AttackDef,
        x: &mut Theirs,
        (from, dir): (V2, V2),
        size: f32,
    ) {
        match d.strike {
            Strike::Shots { degrees, .. } => {
                let many = casts::many(&x.cast);
                let n = f32::from(many);
                // (Tree and relics may have added some: then they fly at least so far apart.)
                let degrees = degrees.max(if n > 1.0 { 26.0 } else { 0.0 });
                for i in 0..many {
                    let off = (f32::from(i) - (n - 1.0) / 2.0) * degrees / (n - 1.0).max(1.0);
                    let dir = V2::from_angle(dir.angle() + off.to_radians());
                    self.nail(from, dir, size, d.own.returns);
                }
            }
            Strike::Dash { .. } if d.own.starts.is_some() => {
                let r = d.own.starts.map_or(2.0, |b| b.radius);
                self.bursts_skill(view, &d.key, from, r);
            }
            _ if d.own.again <= 0.0 && d.own.gathers.is_none() => {
                self.falls(view, d, (x.at, dir), from, false);
            }
            _ => {}
        }
    }

    fn nail(&mut self, pos: V2, dir: V2, left: f32, back: bool) {
        let id = self.id();
        self.bolts.push(Bolt {
            id,
            pos,
            dir,
            left,
            back: back.then_some((pos, left)),
        });
    }
}
