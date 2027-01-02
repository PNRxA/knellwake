//! A simple player for tests, benchmarks and trying things out: goes from group to group, fights,
//! steps out of the way of what it sees coming, helps friends up.

use knell_protocol::{Act, ClientMsg, EventState, Item};

use crate::content::{Branch, Content, FindKind, Strike};
use crate::geom::{Rng, V2, turn, v2};
use crate::ground::Flow;
use crate::growth::{idle, open_nodes};
use crate::hero::{Hero, Input, Stats};
use crate::mirror::{Mirror, attack_def};
use crate::tide::Depth;

/// Things are noticed from so far: about as far as the camera shows.
const SEES: f32 = 13.0;

/// Area, open gates, cleared groups, water.
type Now = (u8, u32, u32, u8);

#[derive(Debug)]
pub struct Bot {
    rng: Rng,
    /// Notices a danger only so many ms before it lands.
    pub reaction: f64,
    /// The ways to the last two goals.
    ways: Vec<(V2, Flow)>,
    side: f32,
    turn_in: f32,
    /// Which way to play: what it learns first, and what it uses most.
    pub branch: Option<Branch>,
    /// Never gets out of the way of anything.
    pub careless: bool,
    /// The level of the water when the way was found.
    water: u8,
    /// How far away it goes after somebody.
    sees: f32,
    /// Looks at everything it sees on its way, as people do. Else it goes straight on.
    pub explore: bool,
    /// Goes to every pack there is, also those off the way.
    pub thorough: bool,
    /// Somebody has told it to go there first, when nobody is after it.
    pub errand: Option<V2>,
    /// What it is going to have a look at, for how long; and what it has given up.
    wants: Option<(u8, f32)>,
    leaves: Vec<(u8, u8)>,
    /// What it says when it is asked something.
    pub answer: u8,
    /// Whom it is after: also round a corner, for a while.
    after: Option<(knell_protocol::EnemyId, f32)>,
    /// Where somebody sleeps whom it was after and did not get to: it lets them be for a while. (Or it would go to and fro for
    /// ever between two places, from one of which they are seen.)
    bored: Option<(V2, f32)>,
    /// Where it goes next, and what was so when it chose that.
    plan: Option<(Now, Option<usize>)>,
    /// The same for the next step of the story.
    step: Option<(Now, Option<usize>)>,
    /// Which place of that it is going to: not to and fro between two that are as near.
    spot: Option<(usize, usize)>,
    /// How often it overlooks a blow, 0..1, when that is the only one; more often when there are several, as people do.
    /// (Whoever sees everything is never hurt: there is a way out of every blow.)
    pub lapse: f32,
    /// It takes so many ms until it does something about what is announced.
    pub slow: f64,
}

/// So far around a friend who is down no enemy may stand when one kneels there.
const CLEAR: f32 = 3.5;

impl Bot {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng::new(seed),
            reaction: 420.0,
            ways: vec![],
            side: 1.0,
            turn_in: 0.0,
            branch: None,
            careless: false,
            water: 0,
            sees: 16.0,
            explore: false,
            thorough: false,
            errand: None,
            wants: None,
            leaves: vec![],
            answer: 0,
            after: None,
            bored: None,
            plan: None,
            step: None,
            spot: None,
            lapse: 0.0,
            slow: 0.0,
        }
    }

    /// Spends all points, those of its own branch first.
    pub fn learn(&mut self, c: &Content, h: &mut Hero) {
        while let Some(branch) = self.branch.filter(|_| h.save.free_points() > 0) {
            let mine = |n: &&crate::content::NodeDef| n.branch == branch;
            // (What is about a skill in no slot comes last.)
            let works = |n: &&crate::content::NodeDef| idle(c, &h.save, &n.effects).is_none();
            let all = || open_nodes(c, &h.save.learned);
            let node = all().filter(works).find(mine);
            // (Its own branch is learned: from the others, too.)
            let node = node.or_else(|| all().find(works));
            let node = node.or_else(|| all().next()).map(|n| n.id);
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
        let part = h.hp / h.stats.hp;
        // (As people do: when it looks bad; and between two fights a little earlier, if there is more than one left.)
        let low = part < 0.4 || part < 0.6 && h.flask().left > 1 && h.at_ease(m);
        let mut input = self.decide(dt, c, h, m);
        input.drink = low && !h.drinks.heals() && h.flask().left > 0;
        // (The button of what goes on stays down as long as there is somebody it reaches.)
        if let Some(slot) = h.holding() {
            let d = &h.kit.skills[slot];
            let far = d.reach() + 0.6;
            let near = |f: &&crate::mirror::FoeView| f.can_be_hit() && f.pos.dist(h.pos) < far;
            let whole = d.own.gathers.is_some() && h.since < d.windup + d.active;
            // (A lid: as long as somebody is about to strike.)
            let lid = d.own.guards.is_some();
            input.keep[slot] = whole
                || !lid && m.foes.values().any(|f| near(&f))
                || lid && Self::strikes_soon(h, m, 500.0);
        }
        input
    }

    fn decide(&mut self, dt: f32, c: &Content, h: &Hero, m: &Mirror) -> Input {
        let mut input = Input::default();
        let Some(area) = c.area(m.area.area) else {
            return input;
        };
        self.turn_in -= dt;
        if self.turn_in < 0.0 {
            self.turn_in = self.rng.range(0.8, 2.5);
            self.side = -self.side;
        }
        // Full hands, or something behind us: nothing else counts.
        if let Some(to) = self.hurry(c, m) {
            input.go = self.towards(c, h, m, to);
            input.aim = h.pos + input.go;
            return input;
        }
        let level = m.level(c);
        let warded = m.foes.values().any(|f| {
            c.foe(f.snap.kind)
                .is_some_and(|d| ["heartroot", "nest_root"].contains(&d.key.as_str()))
        });
        self.bored = self.bored.map(|b| (b.0, b.1 - dt)).filter(|b| b.1 > 0.0);
        let bored = self.bored.map(|b| b.0);
        // How far away it seems: what matters comes first, what does not is no target.
        let far = |f: &&crate::mirror::FoeView| {
            let d = c.foe(f.snap.kind)?;
            let off = f.pos.dist(h.pos);
            let hides = !f.can_be_hit() || f.snap.act == Act::Posed;
            // (Those in deep water have to wait.)
            let wet = area.waters.depth(f.pos, level) == Depth::Deep && off > 3.0;
            let seems = match d.key.as_str() {
                _ if hides || wet => return None,
                // (Nobody goes round a hill to wake somebody behind it.)
                _ if f.snap.act == Act::Idle
                    && off > 5.0
                    && self.after.is_none_or(|a| a.0 != f.snap.id)
                    && !area.ground.sees(h.pos, f.pos, m.open()) =>
                {
                    return None;
                }
                _ if f.snap.act == Act::Idle
                    && off > 5.0
                    && bored.is_some_and(|b| b.dist(f.pos) < 9.0) =>
                {
                    return None;
                }
                "candle" | "boxstump" => off - 6.0,
                "heartroot" | "nest_root" => off - 12.0,
                "root" if off > 3.4 => return None,
                "creel" if off > 2.6 => return None,
                "shriekroot" | "wine_barrel" => return None,
                // (Better left alone.)
                _ if d.startles.is_some() || d.key == "windfall" => return None,
                // Whoever fetches others, and whoever keeps others from dying, comes first.
                "novice" => off - 7.0,
                "chorister" => off - 9.0,
                "open_grave" if off > 12.0 => return None,
                "open_grave" => off - 4.0,
                _ if d.is_boss() && d.warded.is_some() && warded => off + 14.0,
                _ => off,
            };
            Some(seems)
        };
        // Whoever stands beside a friend who is down has to go first.
        let lies = m.friends.values();
        let lies = lies.filter(|f| f.info.downed && f.state.is_some());
        let lies = lies.map(|f| f.pos).filter(|p| p.dist(h.pos) < 14.0);
        let lies = lies.min_by(|a, b| a.dist(h.pos).total_cmp(&b.dist(h.pos)));
        let far = |f: &&crate::mirror::FoeView| {
            let beside = lies.is_some_and(|p| f.pos.dist(p) < CLEAR) && !f.is_calm();
            Some(far(f)? - if beside { 12.0 } else { 0.0 })
        };
        let near = m.foes.values().filter_map(|f| Some((far(&f)?, f)));
        let near = near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1);
        self.after = match (near.map(|f| f.snap.id), self.after) {
            (Some(id), Some((old, left))) if id == old => Some((id, left - dt)),
            (Some(id), _) => Some((id, 6.0)),
            (None, _) => None,
        };
        if self.after.is_some_and(|a| a.1 <= 0.0) {
            let asleep = near.filter(|f| f.snap.act == Act::Idle);
            self.bored = asleep.map(|f| (f.pos, 30.0)).or(self.bored);
        }
        self.after = self.after.filter(|a| a.1 > 0.0);
        input.aim = near.map_or(h.pos + h.vel, |f| f.pos);

        if let Some(away) = self.danger(c, h, m).filter(|_| !self.careless) {
            // Out of it: at a run if there is time, else with a dodge.
            input.go = away;
            let soon = self.soon(c, h, m);
            // (Whoever has a lid holds it up, and need not go anywhere.)
            let lid = h.kit.skills.iter().position(|s| s.own.guards.is_some());
            let near = m.foes.values().filter(|f| f.pos.dist(h.pos) < 3.4);
            let pays = h.dodge_in > 0.0 || near.count() >= 2;
            if let Some(slot) = lid.filter(|s| soon && pays && h.ready(*s) && !m.hot(c, h.pos)) {
                input.skill = Some(slot);
                return input;
            }
            if h.guards() {
                input.go = V2::ZERO;
                return input;
            }
            input.dodge = h.dodge_in <= 0.0 && soon;
            return input;
        }
        let down = m
            .friends
            .values()
            .find(|f| f.info.downed && f.state.is_some());
        if let Some(f) = down.filter(|f| near.is_none_or(|n| n.pos.dist(f.pos) > CLEAR)) {
            input.help = true;
            if f.pos.dist(h.pos) > 1.5 {
                input.go = self.towards(c, h, m, f.pos);
            }
            return input;
        }
        // Somebody hangs up there on a buoy of his own: it answers ours.
        let hangs = m.foes.values().filter(|f| {
            let d = c.foe(f.snap.kind);
            f.aloft && !f.is_calm() && d.is_some_and(|d| d.aloft)
        });
        let hangs = hangs.min_by(|a, b| a.pos.dist(h.pos).total_cmp(&b.pos.dist(h.pos)));
        let alone = near.is_none_or(|n| n.pos.dist(h.pos) > 6.0);
        if let Some(f) = hangs.filter(|f| h.bowl >= 100.0 && f.pos.dist(h.pos) < 16.0) {
            input.pour = f.pos.dist(h.pos) < c.hero.pour.radius - 1.0;
            if input.pour || alone {
                input.go = self.towards(c, h, m, f.pos);
                return input;
            }
        }
        // (Not to and fro at the edge.)
        let up = |f: &&crate::mirror::FoeView| f.snap.act != Act::Idle;
        let chased = near
            .filter(up)
            .is_some_and(|f| f.pos.dist(h.pos) < self.sees);
        self.sees = if chased { 22.0 } else { 16.0 };
        // Not if there is no way to them.
        let near =
            near.filter(|f| f.pos.dist(h.pos) < 4.0 || self.towards(c, h, m, f.pos) != V2::ZERO);
        let Some(foe) = near.filter(|f| f.pos.dist(h.pos) < self.sees || warded) else {
            if let Some((i, at, kind)) = self.sees_a_thing(c, h, m) {
                // (Not for ever: some things are not worth it.)
                let since = self.wants.filter(|w| w.0 == i).map_or(0.0, |w| w.1);
                self.wants = Some((i, since + dt));
                if since > 9.0 {
                    self.leaves.push((m.area.area, i));
                }
                input.go = self.towards(c, h, m, at);
                input.aim = at;
                input.attack = kind == FindKind::Pot && at.dist(h.pos) < 1.9;
                if at.dist(h.pos) < 1.0 {
                    input.go = V2::ZERO;
                }
                return input;
            }
            // On to the next group.
            let left = area.def.groups.iter().enumerate();
            // (Those the water lets us get to.)
            let dry = |g: &crate::content::GroupDef| {
                area.waters.depth(v2(g.zone[0], g.zone[1]), level) < Depth::Deep
            };
            let left: Vec<_> = left
                .filter(|(i, g)| m.area.cleared >> i & 1 == 0 && (!g.side || self.thorough))
                .map(|(_, g)| g)
                .collect();
            let shut = |g: &crate::content::GroupDef| {
                let last = area.def.groups.last().is_some_and(|l| l.key == g.key);
                last && left.len() > 1
            };
            if let Some(to) = self.errand.filter(|p| p.dist(h.pos) > 1.2) {
                input.go = self.towards(c, h, m, to);
                return input;
            }
            // (Which of them can be got to is only looked at when something has changed.)
            let now = (
                m.area.area,
                m.area.open,
                m.area.cleared,
                (level * 8.0) as u8,
            );
            if self.plan.is_none_or(|(at, _)| at != now) {
                let all = area.ground.flow(h.pos, m.area.open, 2000.0);
                let to =
                    |g: &&&crate::content::GroupDef| all.next(v2(g.zone[0], g.zone[1])).is_some();
                let some = left.iter().find(|g| dry(g) && !shut(g) && to(g));
                let some = some.and_then(|s| area.def.groups.iter().position(|g| g.key == s.key));
                self.plan = Some((now, some));
            }
            let plan = self.plan.and_then(|p| p.1).map(|i| &area.def.groups[i]);
            if plan.is_none()
                && let Some((to, stay)) = self.errand(c, h, m)
            {
                if to.dist(h.pos) > stay {
                    input.go = self.towards(c, h, m, to);
                }
                input.pour = to.dist(h.pos) < stay + 1.0 && self.waits(c, h, m);
                return input;
            }
            let next = plan
                .or_else(|| left.iter().copied().find(|g| dry(g) && !shut(g)))
                .or(left.first().copied());
            if let Some(g) = next {
                // (It is there and sees nobody: whoever is left is farther away.)
                if v2(g.zone[0], g.zone[1]).dist(h.pos) < 3.0 {
                    self.sees = 30.0;
                }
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
        let few = if self.branch == Some(Branch::Bowl) {
            2
        } else {
            4
        };
        let bees = m
            .clouds
            .iter()
            .any(|c| c.seeks.is_some() && c.holds(h.pos, m.now));
        // Somebody beats time: the bowl is for the moment the hands go up.
        let times = m.foes.values().filter_map(|f| {
            let d = c.foe(f.snap.kind)?;
            d.beat.as_ref().filter(|_| f.pos.dist(h.pos) < 16.0)?;
            let up = f.snap.act == Act::Windup && d.is_sign(d.attack(f.snap.attack as usize));
            Some(up && f.pos.dist(h.pos) < c.hero.pour.radius)
        });
        let now = times.max().unwrap_or(crowd >= few || tough);
        input.pour = h.bowl >= 100.0 && (now || bees);
        let closes = c.foe(foe.snap.kind).is_some_and(|d| d.closes > 0.0);
        if to.len() > reach {
            input.go = self.towards(c, h, m, foe.pos);
        } else if closes {
            // Blows do nothing to a hole: into it.
            input.go = to.at_most(1.0);
            input.attack = crowd > 1;
        } else {
            input.attack = true;
            input.go = to.unit().side() * (self.side * 0.5);
        }
        // (In the order in which they are most worth it; the first one that is ready and fits.)
        let slots = (0..h.kit.skills.len()).filter(|s| h.ready(*s));
        let good =
            slots.filter_map(|s| Some((self.worth(c, h, m, (s, foe, to.len() > reach))?, s)));
        // A ribbon is pulled open when there is enough in it, or nobody far from it.
        let opens = (0..h.kit.skills.len()).find(|s| h.unties(*s));
        let opens = opens.filter(|_| {
            h.ribbon.as_ref().is_some_and(|r| {
                // (What ties others is worth more tied.)
                if r.others.iter().any(|o| m.foes.contains_key(o)) {
                    return false;
                }
                let near = m.foes.values().filter(|f| f.can_be_hit());
                let near = near.filter(|f| f.pos.dist(r.pos) < r.def.radius).count();
                near >= 3 || near >= 2 && r.full(h.stats.power) > 0.3
            })
        });
        if let Some(s) = opens {
            input.skill = Some(s);
        } else if !closes && let Some((_, s)) = good.min_by_key(|g| g.0) {
            input.skill = Some(s);
            input.keep[s] = true;
        }
        input
    }

    /// Whether this skill is worth using now on this one; the smaller the number the sooner. `far`: they are out of reach
    /// of the blade.
    fn worth(
        &self,
        c: &Content,
        h: &Hero,
        m: &Mirror,
        (slot, foe, far): (usize, &crate::mirror::FoeView, bool),
    ) -> Option<u8> {
        let d = &h.kit.skills[slot];
        let own = &d.own;
        let off = foe.pos.dist(h.pos);
        let def = c.foe(foe.snap.kind);
        let big = def.is_some_and(|f| f.is_boss());
        let tough = big || foe.snap.elite || foe.snap.armour > 0;
        let up = |f: &&crate::mirror::FoeView| f.can_be_hit() && !f.is_calm();
        let around = |p: V2, r: f32| {
            let all = m.foes.values().filter(up);
            all.filter(|f| f.pos.dist(p) < r).count()
        };
        // (Nobody who sleeps is woken from afar but with a nail.)
        let asleep = foe.is_calm();
        let nail = matches!(d.strike, Strike::Shots { .. });
        if asleep && !nail {
            return None;
        }
        if own.guards.is_some() {
            // (A lid that slams is also a blow; the others are for when somebody strikes.)
            // (In a crowd it is up before one has seen every blow.)
            let slams = own.ends.is_some() && off < 3.2;
            let crowd = around(h.pos, 3.5) >= 2;
            // (If it pays to be late, it is late.)
            let pays = h.powers.iter().any(|p| p.rule.early > 0.0);
            let soon = if pays { 290.0 } else { 700.0 };
            return (crowd && (slams || Self::strikes_soon(h, m, soon))).then_some(3);
        }
        if own.ribbon.is_some() {
            let some = around(foe.pos, 5.0) >= 3;
            return (off < d.range[1] - 0.5 && (tough || some)).then_some(1);
        }
        if own.stands.is_some() {
            let some = around(h.pos, 8.0) >= 2 || tough;
            return (off < d.range[1] && some).then_some(2);
        }
        if nail {
            return (far && off < (d.reach() - 2.0).min(11.0)).then_some(6);
        }
        if d.push < -1.0 || own.hauls {
            let far = d.reach() - 1.0;
            return if own.hauls {
                (off > 3.0 && off < far).then_some(3)
            } else if d.is_placed() {
                (off < d.range[1] && around(foe.pos, d.wide()) >= 2 || big && off < 4.0)
                    .then_some(3)
            } else {
                let lane = |f: &&crate::mirror::FoeView| {
                    let to = (foe.pos - h.pos).unit();
                    let p = f.pos - h.pos;
                    p.dot(to) > 0.0 && p.dot(to) < far && p.cross(to).abs() < d.wide()
                };
                let some = m.foes.values().filter(up).filter(lane).count();
                (off < far && (some >= 2 || big && off < 4.0)).then_some(3)
            };
        }
        let near = around(h.pos, 2.8);
        if own.held {
            let reach = d.reach() - 0.8;
            let ahead = if matches!(d.strike, Strike::Ring { .. }) {
                around(h.pos, d.reach() + 0.3)
            } else {
                around(h.pos + (foe.pos - h.pos).unit() * 2.2, 2.4)
            };
            return (off < reach && (ahead >= 2 || tough)).then_some(5);
        }
        let rose = self.branch == Some(Branch::Rose);
        match d.strike {
            Strike::Dash { length, .. } => {
                if own.ends.is_some() {
                    // (Onto them, not over them.)
                    let to = h.pos + (foe.pos - h.pos).unit() * length;
                    (around(to, 3.0) >= 2 && !big).then_some(7)
                } else {
                    (!far && near >= 2 && !big).then_some(7)
                }
            }
            _ if d.leaves.is_some() => {
                let far = off < d.range[1].max(d.wide());
                (far && off < 4.0 && (near >= 3 || big || rose)).then_some(4)
            }
            _ => {
                let some = near.max(around(h.pos, d.reach()));
                (off < d.reach() && (some >= 2 || big || rose && h.burning.len() > 1)).then_some(5)
            }
        }
    }

    /// Somebody close by strikes within so many ms, whether it was noticed or not.
    fn strikes_soon(h: &Hero, m: &Mirror, ms: f64) -> bool {
        m.threats.iter().any(|t| {
            let left = f64::from(t.lands) - m.now;
            !t.spent && (0.0..ms).contains(&left) && t.from.dist(h.pos) < 4.0
        })
    }

    /// Something to find that is not far, and not behind a wall.
    fn sees_a_thing(&self, c: &Content, h: &Hero, m: &Mirror) -> Option<(u8, V2, FindKind)> {
        let area = c.area(m.area.area).filter(|_| self.explore)?;
        let all = area.def.finds.iter().enumerate();
        let left = all.filter(|(i, f)| {
            let i = *i as u8;
            f.after.is_empty() && !m.found.contains(&i) && !self.leaves.contains(&(area.def.id, i))
        });
        let open = m.open();
        let seen = left.filter(|(_, f)| {
            let off = f.at.dist(h.pos);
            off < SEES
                && (off < 3.0
                    || area
                        .ground
                        .sees(h.pos, area.ground.free(f.at, 0.4, open), open))
        });
        // (Rather the one it is going to already, or it stands between two for ever.)
        let far = |(i, f): &(usize, &crate::content::FindDef)| {
            let same = self.wants.is_some_and(|w| usize::from(w.0) == *i);
            f.at.dist(h.pos) - if same { 2.0 } else { 0.0 }
        };
        let near = seen.min_by(|a, b| far(a).total_cmp(&far(b)))?;
        let at = area.ground.free(near.1.at, 0.5, open);
        Some((near.0 as u8, at, near.1.kind))
    }

    /// Where to, when something is in our hands or behind us.
    fn hurry(&self, c: &Content, m: &Mirror) -> Option<V2> {
        let events = &c.area(m.area.area)?.def.events;
        let runs = |i: usize| m.events.get(i).is_some_and(|e| e.0 == EventState::Running);
        let mine = |i: usize| {
            m.errands
                .get(&(i as u8))
                .is_some_and(|e| e.by == Some(m.me))
        };
        events.iter().enumerate().find_map(|(i, e)| {
            let carried = e.carry.filter(|_| runs(i) && mine(i)).map(|c| c.to);
            carried.or(e.outrun.filter(|_| runs(i)).map(|o| o.to))
        })
    }

    /// The next step of the story here: where to go, and how near is near enough.
    fn errand(&mut self, c: &Content, h: &Hero, m: &Mirror) -> Option<(V2, f32)> {
        let area = c.area(m.area.area)?;
        let events = area.def.events.iter().enumerate();
        let open: Vec<_> = events
            .filter(|(i, e)| e.story && (!e.side || self.thorough) && m.ready(c, *i))
            .collect();
        // (One flow for all, and only when something has changed.)
        let bits = open.iter().fold(0u32, |b, (i, _)| b | 1 << i);
        let now = (m.area.area, m.area.open, bits, 0);
        if self.step.is_none_or(|(at, _)| at != now) {
            let all = area.ground.flow(h.pos, m.area.open, 2000.0);
            let to = |(_, e): &&(usize, &crate::content::EventDef)| {
                all.next(area.ground.free(e.points[0], 0.5, m.area.open))
                    .is_some()
            };
            self.step = Some((now, open.iter().find(to).map(|(i, _)| *i)));
        }
        let i = self.step.and_then(|s| s.1)?;
        let e = &area.def.events[i];
        let runs = m.events.get(i).filter(|g| g.0 == EventState::Running);
        if e.carry.is_some() {
            let more = m.errands.get(&(i as u8));
            return Some(match more.filter(|x| runs.is_some() && x.by.is_some()) {
                // (Beside whoever has it.)
                Some(x) => (x.at, 3.0),
                None => (
                    more.filter(|_| runs.is_some())
                        .map_or(e.points[0], |x| x.at),
                    0.3,
                ),
            });
        }
        if let Some(l) = &e.lead {
            // (Where they were last, if they are out of sight.)
            let last = m.errands.get(&(i as u8));
            let last = last.map_or(e.points[0], |x| x.at);
            let kind = c.foe_index(&l.foe).map(|k| c.foes[k].id);
            let who = m.foes.values().filter(|f| Some(f.snap.kind) == kind);
            let who = who.min_by(|a, b| a.pos.dist(last).total_cmp(&b.pos.dist(last)));
            let Some(f) = who.filter(|f| f.pos.dist(last) < 20.0) else {
                return Some((last, 1.0));
            };
            let off = f.pos.dist(h.pos);
            let waits = f.snap.act == Act::Stagger || off > l.near * 0.7;
            return Some(if l.ahead || waits {
                (f.pos, 1.5)
            } else {
                (l.to, e.radius * 0.5)
            });
        }
        // (Not where somebody stands already.)
        let full = |k: usize| runs.and_then(|g| g.1.get(k)).is_some_and(|p| *p >= 0.99);
        let taken = |p: &V2| {
            m.friends
                .values()
                .any(|f| f.state.is_some() && f.pos.dist(*p) < e.radius)
        };
        let left = e.points.iter().enumerate();
        let left = left.filter(|(k, _)| e.defend > 0.0 || !full(*k));
        let near = |a: &(usize, &V2), b: &(usize, &V2)| a.1.dist(h.pos).total_cmp(&b.1.dist(h.pos));
        let free = left.clone().filter(|p| !taken(p.1));
        let same = free.clone().find(|(k, _)| self.spot == Some((i, *k)));
        let to = same.or(free.min_by(near)).or(left.min_by(near));
        self.spot = to.map(|(k, _)| (i, k));
        let p = to.map_or(&e.points[0], |t| t.1);
        Some((area.ground.free(*p, 0.5, m.open()), e.radius * 0.6))
    }

    /// Whether something here waits for a Pouring that has not been given.
    fn waits(&self, c: &Content, h: &Hero, m: &Mirror) -> bool {
        let Some(area) = c.area(m.area.area) else {
            return false;
        };
        h.bowl >= 100.0
            && area.def.events.iter().enumerate().any(|(i, e)| {
                let near = |(k, p): (usize, &V2)| {
                    let full = m.events.get(i).and_then(|g| g.1.get(k));
                    p.dist(h.pos) < e.radius + 1.0 && full.is_none_or(|f| *f < 0.99)
                };
                let wet = e.dry && m.depth(c, h.pos) > Depth::Dry;
                e.pour > 0.0 && !wet && m.ready(c, i) && e.points.iter().enumerate().any(near)
            })
    }

    /// What it says to the world: an answer if it is asked, and on to the next area once this one
    /// is done.
    pub fn say(&self, c: &Content, h: &Hero, m: &Mirror) -> Option<ClientMsg> {
        let events = &c.area(m.area.area)?.def.events;
        let asked = events.iter().enumerate().find(|(i, e)| {
            e.choose > 0 && m.ready(c, *i) && e.points[0].dist(h.pos) < e.radius + 1.0
        });
        if let Some((i, _)) = asked {
            return Some(ClientMsg::Choose {
                event: i as u8,
                option: self.answer,
            });
        }
        // (Whoever looks at everything does what is to be done here first.)
        let left = events
            .iter()
            .enumerate()
            .any(|(i, e)| e.story && (!e.side || self.thorough) && m.ready(c, i));
        if self.explore && left {
            return None;
        }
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
                || m.now - f64::from(t.at) < self.slow
                || t.spent
                || t.until.is_some()
                || self.overlooks(m, t.enemy.0, t.at)
            {
                continue;
            }
            // Anywhere on the way of a dash or wave.
            if d.active > 0.6 && !matches!(d.strike, Strike::Dash { .. }) {
                // It comes by: only the next moment counts.
                let now = (-left / 1000.0) as f32;
                let soon = (0..=5).any(|i| {
                    let at = now + i as f32 * 0.07;
                    d.touches(t.from, t.dir, &t.marks, at, h.pos, r)
                });
                if !soon {
                    continue;
                }
                let off = h.pos - t.from;
                return Some(match d.strike {
                    // Through the hand, against its way.
                    Strike::Sweep { degrees, .. } => off.unit().side() * -degrees.signum(),
                    _ => -off.unit(),
                });
            }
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
                Strike::Ring { inner, radius }
                    if off.len() - inner < radius - off.len() && inner > 0.0 =>
                {
                    -off.unit()
                }
                _ => off.unit(),
            });
        }
        for (a, b, net) in m.nets(c) {
            let at = crate::geom::on_segment(h.pos, a, b);
            if at.dist(h.pos) < net.width / 2.0 + r + 0.5 {
                return Some((h.pos - at).unit());
            }
        }
        if let Some(cloud) = m.clouds.iter().find(|c| c.holds(h.pos, m.now)) {
            let off = (h.pos - cloud.pos(m.now)).unit();
            return Some(if off == V2::ZERO { v2(1.0, 0.0) } else { off });
        }
        for f in m.foes.values() {
            let Some((at, o)) = m.orbit(c, f) else {
                continue;
            };
            // It comes by: inside of its ring if we are after somebody there, else out of it.
            let off = h.pos - f.pos;
            let ahead = turn((at - f.pos).angle(), off.angle()).rem_euclid(std::f32::consts::TAU);
            let soon = ahead / std::f32::consts::TAU * o.secs < 0.45;
            if (off.len() - o.radius).abs() < o.size + r && soon {
                let far = if off.len() < o.radius + 0.4 {
                    -1.0
                } else {
                    1.0
                };
                return Some(off.unit() * far);
            }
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
            let seen = m.now - f64::from(z.at) >= self.slow;
            if seen && off.len() < f32::from(z.radius) / 16.0 + r && left < 900.0 {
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
                sum += if a.ground.clearance(p, m.open()) < 0.4 {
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
        let passes = |t: &&crate::mirror::Threat| {
            attack_def(c, t.kind, t.attack).is_some_and(|d| {
                let long = d.active > 0.6 && !matches!(d.strike, Strike::Dash { .. });
                let now = ((m.now - f64::from(t.lands)) / 1000.0) as f32;
                long && [0.0, 0.08, 0.16]
                    .iter()
                    .any(|k| d.touches(t.from, t.dir, &t.marks, now + k, h.pos, 0.5))
            })
        };
        if m.threats.iter().any(|t| passes(&t)) {
            return true;
        }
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
        let (g, open, level) = (&area.ground, m.open(), m.level(c));
        if g.clear(h.pos, goal, 0.35, open) && area.waters.dry(h.pos, goal, level) {
            return (goal - h.pos).unit();
        }
        let water = (level * 8.0) as u8;
        if self.water != water {
            self.water = water;
            self.ways.clear();
        }
        self.ways.retain(|(_, f)| f.open == open);
        let old = self.ways.iter().position(|(to, _)| to.dist(goal) < 0.7);
        let i = old.unwrap_or_else(|| {
            let dry = |p| area.waters.depth(p, level) < Depth::Deep;
            let mut way = g.flow_where(goal, open, 400.0, dry);
            if way.next(h.pos).is_none() {
                // Roots can be cut: up to them, then.
                let roots = (1u64 << area.def.roots.len()) - 1;
                let roots = (roots as u32) << area.def.gates.len();
                way = g.flow_where(goal, open | roots, 400.0, dry);
                way.open = open;
            }
            self.ways.truncate(1);
            self.ways.insert(0, (goal, way));
            0
        });
        self.ways[i].1.next(h.pos).unwrap_or_default()
    }
}

/// The exit to the next area of the campaign, if everything here is cleared.
fn onward<'a>(c: &'a Content, m: &Mirror) -> Option<(u8, &'a crate::content::ExitDef)> {
    let here = &c.area(m.area.area)?.def;
    let main = here.groups.iter().enumerate().filter(|(_, g)| !g.side);
    let all = main.fold(0u64, |b, (i, _)| b | 1 << i);
    // (They are in the order in which one comes through them.)
    let place = |key: &str| c.areas.iter().position(|a| a.def.key == key);
    let harder = |to: &str| c.leads(to).is_some() && place(to) > place(&here.key);
    let mut exits = here.exits.iter().enumerate().filter(|(_, e)| harder(&e.to));
    let next = exits
        .next()
        .filter(|_| u64::from(m.area.cleared) & all == all);
    next.map(|(i, e)| (i as u8, e))
}
