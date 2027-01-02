//! Shows a session: who is there, what they do, what is announced, what lies around.
//!
//! Decides nothing. World things keep the time of `mirror.now`, the own warden the time of this frame.

use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use godot::classes::MeshInstance3D;
use godot::prelude::*;
use knell_protocol::{
    Act as Does, EnemyId, EventState, HeroAct, Item, PlayerId, ServerMsg, ZoneKind,
};
use knell_sim::{Burden, Content, FindKind, Hero, Mirror, Out, Strike, V2, Works, attack_def};

use super::poses::{self, Shown};
use crate::logic::bag::Around;
use crate::logic::errands;
use crate::logic::feel::Feel;
use crate::logic::sounds::{self, Throat, Voice};
use crate::logic::talk::Line;
use crate::view::fx::Poured;
use crate::view::hud::{BONE, CLOAKS, DIM, GOLD, GREEN, HOT, Hud, Label, Mate, STRIKES};
use crate::view::lights::Hue;
use crate::view::outfit::Outfit;
use crate::view::topple::{State, Wall};
use crate::view::ways::Door;
use crate::view::{Act, Death, Id, Kind, View, moves};

/// Numbers of the barrels among what rolls.
const BARRELS: u32 = 70_000;
/// The coffin lid, by its `id` in `hero.json`.
const LID_ID: u8 = 5;

pub fn v3(p: V2) -> Vector3 {
    Vector3::new(p.x, 0.0, p.z)
}
/// The simulation turns from +x towards +z, the view from +z towards +x.
pub fn yaw(face: f32) -> f32 {
    FRAC_PI_2 - face
}
pub fn up(p: V2, y: f32) -> Vector3 {
    Vector3::new(p.x, y, p.z)
}

/// What one feels of what happens to oneself.
fn felt(hero: &Hero, o: &Out) -> Option<Feel> {
    /// Skills that come down with weight. (Not those that are thrown, set down or go on for a while.)
    const WEIGHTY: [&str; 3] = ["scythe_turn", "warden_leap", "coffin_lid"];
    let key = |s: usize| hero.kit.skills.get(s).map_or("", |k| k.key.as_str());
    match o {
        Out::Hurt { amount } => Some(Feel::Hurt(amount / hero.stats.hp.max(1.0))),
        Out::Struck { burns: true, .. } | Out::Struck { light: true, .. } => None,
        Out::Struck { crit: true, .. } => Some(Feel::Critical),
        Out::Struck { skill: None, .. } if hero.act == HeroAct::Swing3 => Some(Feel::Heavy),
        Out::Falls { skill: Some(s), .. } if WEIGHTY.contains(&key(*s)) => Some(Feel::Skill),
        // (What comes later and wide: the end of a leap, the answer of a lid, the earth that heaves.)
        Out::Bursts { radius, .. } if *radius >= 1.5 => Some(Feel::Skill),
        Out::Caught { .. } => Some(Feel::Skill),
        Out::Pour => Some(Feel::Special),
        Out::Down => Some(Feel::Down),
        Out::Up => Some(Feel::Up),
        _ => None,
    }
}

/// How far a blow reaches that shakes the ground.
fn reach(s: &Strike) -> Option<f32> {
    match s {
        Strike::Blast { radius, .. } if *radius > 2.0 => Some(*radius),
        Strike::Wave { .. } => Some(0.0),
        _ => None,
    }
}

/// Something to hear: name, pitch, and where (`None`: everywhere).
#[derive(Debug, Clone, PartialEq)]
pub struct Heard {
    pub name: String,
    pub pitch: f32,
    pub at: Option<Vector3>,
}

struct Body {
    id: Id,
    kind: u8,
    act: Does,
    /// Seconds since it does so.
    since: f32,
    /// The last blow: where it pushed, and how hard.
    last: (Vector3, f32),
    elite: bool,
    asleep: bool,
    /// A rare one: whether one has heard it, and seconds until its burden sways.
    met: bool,
    sways: f32,
}

struct Person {
    id: Id,
    act: HeroAct,
    since: u8,
    /// Seconds until the blow lands, seconds after it, time since it began.
    pace: Option<(f32, f32, f32)>,
    look: Outfit,
}

#[derive(Debug, Clone, Copy)]
pub struct Sea {
    pub level: f32,
    turns: Option<bool>,
    pub moves: bool,
}

struct Told {
    marks: Vec<u32>,
    lands: f64,
    landed: bool,
    /// Something thrown leaves the hand so many seconds before it lands. 0: nothing is, or it has.
    flies: f32,
    /// Letters of a line that have been heard.
    letters: u8,
}

/// A friend's bolt. Only for the eye.
pub(super) struct Bolt {
    pub id: u32,
    pub pos: V2,
    pub dir: V2,
    pub left: f32,
    /// It turns round and goes back there, as far as it came.
    pub back: Option<(V2, f32)>,
}

pub struct Pointed {
    pub at: V2,
    pub by: PlayerId,
    pub left: f32,
}

type ShotKey = (EnemyId, u32, i32);

/// Something on the ground: its light, and whether it is nobody's, so that the rules for selling count.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lies {
    pub beam: u32,
    pub free: bool,
}

#[derive(Default)]
pub struct Stage {
    pub me: Option<Id>,
    /// For pictures: all doors stand like this.
    pub doors_are: Option<Door>,
    foes: BTreeMap<EnemyId, Body>,
    friends: BTreeMap<PlayerId, Person>,
    /// Things that lie around, by number, as long as they are near: whether they are done, and what one sees of them.
    finds: BTreeMap<usize, (bool, Vec<Gd<MeshInstance3D>>)>,
    barrels: BTreeMap<EnemyId, V2>,
    /// One of them rolls.
    pub rolls: bool,
    /// One of the lesser bosses is awake.
    pub lesser: Option<EnemyId>,
    /// Somebody is carried out of a fire that comes after them: their figure, and where the fire was.
    pub flight: bool,
    /// What is worn has just been heard: nothing else of the same moment.
    own_sound: f32,
    /// What lands in so many seconds, and what one hears of it.
    lands: Vec<(f32, &'static str, Vector3)>,
    /// The swarms of wasps that were there.
    swarms: Vec<(u32, Vector3)>,
    rider: Option<Id>,
    pub front: Option<V2>,
    /// The mill grinds: by how near it is.
    pub mill: f32,
    full: u8,
    /// How loud the glowing iron is, and the lantern in the dark.
    /// The three notes of the choir, and the censer of a Thurifer.
    pub notes: [f32; 3],
    pub censer: f32,
    /// Wasps, and apples that roll.
    pub wasps: f32,
    pub apples: f32,
    pub glowing: f32,
    pub lantern: f32,
    /// Places of each task that are done, and in whose hands a thing is.
    filled: BTreeMap<usize, usize>,
    /// How far the dry cup is.
    answer: f32,
    hands: BTreeMap<usize, bool>,
    /// Walls that have been seen falling: which, and when.
    falls: BTreeSet<(u8, u32)>,
    /// By kind: the figure, and where they stand.
    people: BTreeMap<String, (Id, V2, f32)>,
    told: BTreeMap<(EnemyId, u32), Told>,
    shots: BTreeMap<ShotKey, (u32, bool, V2)>,
    own_shots: BTreeMap<u32, (u32, V2)>,
    pub(super) bolts: Vec<Bolt>,
    /// Skills of friends that go on.
    pub(super) theirs: Vec<super::crafts::Theirs>,
    /// Of our own hand while it throws again and again.
    pub(super) throws: bool,
    zones: BTreeSet<(u32, i32, i32)>,
    /// Puddles that are drawn; squares of stubble (picture, when it caught fire); furrows.
    wet: BTreeSet<(u32, i32, i32)>,
    burnt: BTreeMap<u16, (u32, u32)>,
    furrows: Vec<(V2, V2, u32)>,
    /// What the own warden wears, as it is drawn.
    pub wears: Option<Outfit>,
    pub loot: Around<Lies>,
    /// Things that have dropped in this world, and those that stayed behind with a place one has left.
    pub found: u32,
    pub left: u32,
    pub pings: Vec<Pointed>,
    pub sounds: Vec<Heard>,
    /// What is felt in the hands.
    pub feels: Vec<Feel>,
    throat: Throat,
    /// Whose voice the own warden has.
    pub voice: Voice,
    /// Things to say at the side.
    pub news: Vec<(String, u32)>,
    pace: Option<(f32, f32, f32)>,
    own_act: HeroAct,
    /// The hint about the flask has been given, or is to be given now.
    pub(super) taught: bool,
    pub(super) wants_hint: bool,
    /// There is a new skill: how one gets to them is said once.
    pub(super) learned: bool,
    rolling: Option<u32>,
    /// The wheel on its way back: from where, seconds.
    homing: Option<(Vector3, f32)>,
    next: u32,
    open: Option<u32>,
    lead: Vector3,
    /// Seconds since a boss got up, for its card.
    pub card: Option<f32>,
    pub cleared: u32,
    /// Waystones that are awake, as last seen; the wind that has been told of.
    ways: Option<u32>,
    gust: Option<u32>,
    /// The sea; events as last seen, the one that is near (name, what to do, how far), seconds until the dry cup stirs.
    pub sea: Option<Sea>,
    tasks: Vec<EventState>,
    pub task: Option<(String, String, f32)>,
    strain: f32,
    /// How strong it blows, how many squares burn nearby, whether a boss does.
    pub wind: f32,
    pub blaze: f32,
    pub burning_boss: bool,
    dreads: f32,
    /// Hits of the blow that is landing, and seconds until the next counts as another.
    many: (u32, f32),
    /// Numbers of one blow, shown together: where, how much, critical.
    tally: Vec<(Vector3, u32, bool)>,
    tally_in: f32,
}

impl Stage {
    /// The own warden's voice, on top of what the body does.
    pub(super) fn speak(&mut self, what: &str) {
        if let Some(name) = self.throat.says(self.voice, what) {
            self.hear(name, 1.0, None);
        }
    }

    pub fn hear(&mut self, name: impl Into<String>, pitch: f32, at: Option<Vector3>) {
        self.sounds.push(Heard {
            name: name.into(),
            pitch,
            at,
        });
    }

    pub fn is_rolling(&self) -> bool {
        self.rolling.is_some() && self.homing.is_none()
    }

    pub(super) fn id(&mut self) -> u32 {
        self.next += 1;
        5000 + self.next
    }

    /// Everything goes; a new world or area begins.
    pub fn clear(&mut self, view: &mut View, with_loot: bool) {
        for b in std::mem::take(&mut self.foes).into_values() {
            view.despawn(b.id);
        }
        for f in std::mem::take(&mut self.friends).into_values() {
            view.despawn(f.id);
        }
        for mut m in std::mem::take(&mut self.finds)
            .into_values()
            .flat_map(|f| f.1)
        {
            m.queue_free();
        }
        for (id, ..) in std::mem::take(&mut self.people).into_values() {
            view.despawn(id);
        }
        for t in std::mem::take(&mut self.told).into_values() {
            t.marks.iter().for_each(|m| view.fx.unwarn(*m));
        }
        for (key, wheel, _) in std::mem::take(&mut self.shots).into_values() {
            if wheel {
                view.fx.wheel_end(key);
            } else {
                view.fx.bolt_end(key, false);
            }
        }
        for (key, _) in std::mem::take(&mut self.own_shots).into_values() {
            view.fx.bolt_end(key, false);
        }
        for b in std::mem::take(&mut self.bolts) {
            view.fx.bolt_end(b.id, false);
        }
        if let Some(w) = self.homing.take().and(self.rolling) {
            view.fx.wheel_end(w);
        }
        self.rolling = None;
        for (k, _) in std::mem::take(&mut self.barrels) {
            view.fx.barrel_end(BARRELS + u32::from(k.0), false);
        }
        self.falls.clear();
        (self.flight, self.front, self.full) = (false, None, 0);
        if let Some(id) = self.rider.take() {
            view.despawn(id);
        }
        self.filled.clear();
        self.answer = 0.0;
        self.hands.clear();
        self.theirs.clear();
        self.zones.clear();
        self.wet.clear();
        for (id, _) in std::mem::take(&mut self.burnt).into_values() {
            view.fx.regrow(id);
        }
        for f in std::mem::take(&mut self.furrows) {
            view.fx.mend(f.2);
        }
        self.gust = None;
        (self.sea, self.task) = (None, None);
        self.tasks.clear();
        self.pings.clear();
        (self.open, self.card, self.ways) = (None, None, None);
        if with_loot {
            self.left += self.loot.things.len() as u32;
            for (_, _, t) in std::mem::take(&mut self.loot.things) {
                view.fx.loot_taken(t.beam);
            }
        }
    }

    /// Puts the own warden there and looks at them.
    pub fn enter(&mut self, view: &mut View, hero: &Hero) {
        if let Some(id) = self.me.take() {
            view.despawn(id);
        }
        let outfit = outfit(hero);
        self.wears = Some(outfit);
        let id = view.spawn(Kind::Warden(outfit), v3(hero.pos), yaw(hero.face));
        view.follow(id);
        view.cut_to(v3(hero.pos));
        self.me = Some(id);
        (self.pace, self.own_act) = (None, HeroAct::Idle);
    }

    // ---- What the own warden does --------------------------------------------------------------

    pub fn own(
        &mut self,
        view: &mut View,
        hud: &mut Hud,
        c: &Content,
        hero: &Hero,
        m: &Mirror,
        o: &Out,
        numbers: bool,
    ) {
        let Some(me) = self.me else { return };
        let here = v3(hero.pos);
        self.feels.extend(felt(hero, o));
        match o {
            Out::Send(_) | Out::SaveThen(_) | Out::Save => {}
            // (A place of its own for this is still to come.)
            Out::Shoved => {
                view.hit(me, Vector3::UP, 1.0, true);
                self.hear("hero/hurt", 1.0, None);
            }
            Out::Swing(i) => {
                self.begin_own(view, hero, hero.act);
                let name = ["hero/blade_1", "hero/blade_2", "hero/blade_3"][(*i).min(2)];
                self.hear(name, 1.0, None);
                if *i == 2 {
                    self.speak("effort");
                    self.hear("hero/cloak", 1.0, None);
                }
            }
            Out::Skill(s) => self.begins_skill(view, hero, *s),
            Out::Falls { skill, at, dir } => {
                if let Some(s) = skill {
                    self.falls_skill(view, hero, *s, (*at, *dir));
                }
            }
            Out::Again { slot, dir, .. } => self.again_skill(view, hero, *slot, *dir),
            Out::Bursts { slot, at, radius } => {
                let key = hero.kit.skills[*slot].key.clone();
                self.bursts_skill(view, &key, *at, *radius);
            }
            Out::Flame { from, to } => {
                view.fx.flame_leaps(up(*from, 0.9), up(*to, 1.0));
                self.hear("skill/candle_leap", 1.0, Some(v3(*from)));
            }
            Out::Caught { at } => {
                let dir = Vector3::new(hero.face.cos(), 0.4, hero.face.sin());
                view.fx.knocks(up(*at, 1.0), dir);
                self.hear("skill/lid_catch", 1.0, Some(v3(*at)));
            }
            Out::Passes { from, to } => {
                view.fx.thread(up(*from, 1.0), up(*to, 1.0));
                self.hear("hero/cloak", 1.5, Some(v3(*to)));
            }
            Out::Nobody => {
                self.news.push(("Nobody near to tie it to".into(), DIM));
                self.hear("ui/error", 1.0, None);
            }
            Out::Learned(id, way) => {
                let name = super::skills::title(c, *id, *way);
                let what = if *way == 0 { "New skill" } else { "New way" };
                self.news.push((format!("{what}: {name}"), GOLD));
                self.learned = true;
                // (A new level speaks first. Several at once are one.)
                if self.lands.iter().all(|l| l.1 != "ui/skill_learned") {
                    self.lands.push((1.1, "ui/skill_learned", v3(hero.pos)));
                }
            }
            Out::Struck {
                enemy,
                pos,
                crit,
                skill,
                burns,
                light,
                ..
            } => {
                let of = skill.map_or("", |s| hero.kit.skills[s].key.as_str());
                let dir = v3(*pos - hero.pos).normalized_or_zero();
                let foe = m.foes.get(enemy);
                let kind = foe.map_or(0, |f| f.snap.kind);
                let armoured = foe.is_some_and(|f| f.snap.armour > 0);
                let turned = foe.is_some_and(|f| {
                    let off = knell_sim::geom::turn(f.face, (hero.pos - f.pos).angle());
                    f.snap.act == Does::Guard && off.abs() < 1.3
                });
                let power: f32 = match of {
                    _ if *burns => 0.3,
                    _ if *light => 0.8,
                    "" if hero.act == HeroAct::Swing3 => 2.0,
                    "" => 1.0,
                    "warden_leap" => 2.6,
                    "scythe_turn" | "coffin_lid" => 1.8,
                    _ => 1.5,
                };
                let power = power + if *crit { 0.6 } else { 0.0 };
                let Some(b) = self.foes.get_mut(enemy) else {
                    return;
                };
                b.last = (dir, power);
                let id = b.id;
                if *burns {
                    if let Some(f) = view.figure_mut(id) {
                        f.flash(false);
                    }
                    let at = up(*pos, 0.9);
                    view.fx
                        .sparks(at, Vector3::UP, 5, 3.0, view.assets.ramp.soul, 0.8);
                    return;
                }
                self.many = if self.many.1 > 0.0 {
                    (self.many.0 + 1, 0.12)
                } else {
                    (1, 0.12)
                };
                if self.many.0 > 2 || *light {
                    view.graze(id, dir, power);
                    return;
                }
                if turned && skill.is_none() {
                    view.clang(id, dir);
                    view.hitstop(&[id], 0.04);
                } else {
                    view.hit(id, dir, power, true);
                    if armoured {
                        view.clang(id, dir);
                    }
                }
                let at = Some(v3(*pos));
                let name = c.foe(kind).map_or("", |f| f.key.as_str());
                self.hear(sounds::of_blow(name, armoured, turned), 1.0, at);
                if *crit {
                    self.hear("hero/crit", 1.0, at);
                }
                if of == "coffin_nail" {
                    self.hear("hero/proj_impact", 1.0, at);
                }
            }
            Out::Smashed { thing, left, dir } => {
                self.smashes(view, hero, me, (*thing, *left, *dir));
            }
            Out::Hurt { amount } => {
                let heavy = *amount > hero.stats.hp * 0.12;
                let dir = -Vector3::new(hero.face.cos(), 0.0, hero.face.sin());
                view.hit(me, dir, if heavy { 1.6 } else { 0.7 }, heavy);
                if numbers {
                    hud.number(up(hero.pos, 2.0), &format!("-{amount:.0}"), 2);
                }
                self.hear("hero/hurt", 1.0, None);
                self.speak("hurt");
                self.teaches(hero);
            }
            Out::Burst { at, radius } => {
                let ramp = view.assets.ramp.slash;
                view.fx.dust(v3(*at), 8, radius * 0.5, 2.5 * radius, false);
                view.fx
                    .sparks(up(*at, 0.6), Vector3::UP, 12, 3.0 * radius, ramp, 1.5);
                view.fx.rays(up(*at, 0.5), 9, 0.2, *radius, 2.0, ramp, 0.16);
                view.fx
                    .glow(up(*at, 0.7), radius + 0.6, 2.0, Hue::Candle, 0.25);
                if self.own_sound <= 0.0 {
                    self.hear("hero/after_blow", 1.0, Some(v3(*at)));
                }
            }
            Out::Splash { at, radius } => {
                view.fx.pour(v3(*at), *radius, Poured::Splash);
                self.hear(splash(*radius), 1.0, Some(v3(*at)));
            }
            // What skills and relics do of their own accord, and what one hears of it.
            // (What is worn has a sound of its own, and that instead of the one of its rule.)
            Out::Worn { at, by } => {
                if let Some(s) = sounds::of_worn(by) {
                    self.hear(s, 1.0, Some(v3(*at)));
                    self.own_sound = 0.1;
                }
            }
            Out::Works { .. } if self.own_sound > 0.0 => {}
            Out::Works { at, how } => {
                // (Caught at the last moment: one has to see that it was.)
                if *how == Works::Cool && hero.act.skill_id() == Some(LID_ID) {
                    let bone = view.assets.ramp.bone;
                    view.fx.twinkle(up(*at, 1.1), 14, 0.6, bone);
                }
                self.hear(sounds::of_rule(*how), 1.0, Some(v3(*at)));
            }
            Out::Evaded => self.hear("hero/dodge", 1.3, None),
            Out::Drink => self.drinks(view, hud, hero, numbers),
            Out::Dry(why) => self.refuses(hud, hero, *why),
            Out::Dodge => {
                self.begin_own(view, hero, HeroAct::Dodge);
                self.hear("hero/dodge", 1.0, None);
                self.speak("dodge");
            }
            Out::Pour => {
                self.begin_own(view, hero, HeroAct::Pour);
                view.fx.pour(here, hero.kit.pour.radius, Poured::Own);
                self.hear("bowl/pour", 1.0, None);
            }
            Out::Level(l) => {
                let gold = view.assets.ramp.gold;
                view.fx.twinkle(up(hero.pos, 1.0), 26, 1.1, gold);
                view.fx
                    .rays(up(hero.pos, 1.0), 12, 0.5, 2.2, 2.0, gold, 0.3);
                view.fx.glow(up(hero.pos, 1.2), 4.0, 2.4, Hue::Candle, 0.9);
                hud.number(up(hero.pos, 2.4), &format!("Level {l}"), 1);
                self.news
                    .push((format!("Level {l}: stronger and fully healed"), GOLD));
                self.hear("hero/level_up", 1.0, None);
                self.speak("cheer");
            }
            Out::Spared => {
                let soul = view.assets.ramp.soul;
                view.fx.twinkle(up(hero.pos, 1.0), 20, 0.9, soul);
                view.fx.glow(up(hero.pos, 1.0), 3.0, 2.0, Hue::Soul, 0.6);
                self.news
                    .push(("Not yet. There is still some in the bowl".into(), GOLD));
                self.hear("hero/revive", 1.0, None);
            }
            Out::Down => {
                self.begin_own(view, hero, HeroAct::Downed);
                view.shake(0.6);
                self.hear("hero/downed", 1.0, None);
                self.speak("downed");
            }
            Out::Up => {
                view.act(me, Act::GetUp, 1.2);
                self.pace = None;
                self.own_act = HeroAct::Idle;
                self.hear("hero/revive", 1.0, None);
                self.speak("revive");
            }
        }
    }

    pub(super) fn begin_own(&mut self, view: &mut View, hero: &Hero, act: HeroAct) {
        let Some(me) = self.me else { return };
        let id = act.skill_id();
        let slot = id.and_then(|id| hero.save.skills.slots.iter().position(|s| *s == id));
        let skill = slot.map(|s| &hero.kit.skills[s]);
        if let Some((a, lands, after)) = poses::of_hero(&hero.kit, act, skill) {
            view.act(me, a, moves::get(a).contact.max(0.05) / lands);
            self.pace = Some((lands, after, 0.0));
        }
        self.own_act = act;
    }

    // ---- What the world says -------------------------------------------------------------------

    pub fn world(
        &mut self,
        view: &mut View,
        hud: &mut Hud,
        c: &Content,
        hero: &Hero,
        m: &Mirror,
        msg: &ServerMsg,
        numbers: bool,
    ) {
        match msg {
            ServerMsg::Welcome { .. } | ServerMsg::Enter { .. } => {
                self.clear(view, true);
                // (The area may have been there already, from the last world. What is broken in this one is said next.)
                view.mend();
                self.enter(view, hero);
                self.cleared = m.area.cleared;
            }
            ServerMsg::Wake { .. } => {
                self.clear(view, false);
                view.mend();
                self.enter(view, hero);
                hud.banner = Some((
                    "You wake".into(),
                    "Areas you have cleared stay cleared.".into(),
                    0.0,
                ));
            }
            ServerMsg::Hit {
                enemy,
                by,
                damage,
                kind,
                ..
            } => {
                let Some(b) = self.foes.get(enemy) else {
                    return;
                };
                let (id, foe) = (b.id, b.kind);
                let Some(f) = m.foes.get(enemy) else { return };
                if *by != m.me {
                    let from = m.friends.get(by).map_or(f.pos, |x| x.pos);
                    if numbers && let Some(x) = m.friends.get(by) {
                        let c = STRIKES[usize::from(x.info.sheet.look[0] & 3)];
                        hud.number_in(up(f.pos, 2.3), &damage.to_string(), 0, c);
                    }
                    let dir = v3(f.pos - from).normalized_or_zero();
                    view.hit(id, dir, 1.0, false);
                    let name = c.foe(foe).map_or("", |x| x.key.as_str());
                    self.hear(
                        sounds::of_blow(name, kind.armoured, kind.blocked),
                        1.0,
                        Some(v3(f.pos)),
                    );
                } else if numbers {
                    let high = if view.figure(id).is_some_and(|x| x.scale() > 1.4) {
                        2.6
                    } else {
                        1.9
                    };
                    if kind.blocked {
                        hud.number(up(f.pos, high), &format!("{damage} blocked"), 0);
                    } else {
                        if self.tally.is_empty() {
                            self.tally_in = 0.05;
                        }
                        self.tally
                            .push((up(f.pos, high), u32::from(*damage), kind.crit));
                    }
                }
                // Whoever is not busy flinches.
                let busy = !matches!(
                    f.snap.act,
                    Does::Idle | Does::Move | Does::Guard | Does::Recover
                );
                let boss = c.foe(foe).is_some_and(knell_sim::FoeDef::is_boss);
                if !busy && !boss && !kind.blocked && !kind.armoured {
                    view.act(id, Act::Hit, 1.1);
                    if self.next.is_multiple_of(3) {
                        let name = c.foe(foe).map_or("", |x| x.key.as_str());
                        let (s, p) = sounds::of_foe(name, "hurt");
                        self.hear(s, p, Some(v3(f.pos)));
                    }
                    self.next += 1;
                }
            }
            ServerMsg::Cracked { enemy, .. } => {
                if let Some(id) = self.foes.get(enemy).map(|b| b.id)
                    && let Some(p) = view.figure(id).map(|f| f.center())
                {
                    let steel = view.assets.ramp.steel;
                    view.fx.sparks(p, Vector3::UP, 34, 9.0, steel, 1.6);
                    view.fx.rays(p, 10, 0.4, 1.9, 2.4, steel, 0.18);
                    view.fx.toss("rock", p, 7, 3.4, 4.5);
                    hud.number(p + Vector3::new(0.0, 0.9, 0.0), "armour broken", 1);
                    view.shake(0.3);
                    self.hear("hero/hit_iron", 0.62, Some(p));
                    let kind = m.foes.get(enemy).and_then(|f| c.foe(f.snap.kind));
                    if let Some(s) = kind.and_then(|d| sounds::of_break(&d.key)) {
                        self.hear(s, 1.1, Some(p));
                    }
                }
            }
            ServerMsg::Death {
                enemy,
                kind,
                pos,
                by,
                xp,
                ..
            } => {
                let at: V2 = (*pos).into();
                if self.barrels.remove(enemy).is_some() {
                    view.fx.barrel_end(BARRELS + u32::from(enemy.0), true);
                    self.hear("thing/barrel_burst", 1.0, Some(v3(at)));
                    return;
                }
                let Some(b) = self.foes.remove(enemy) else {
                    return;
                };
                let def = c.foe(*kind);
                let boss = def.is_some_and(knell_sim::FoeDef::is_boss);
                let (mut dir, power) = b.last;
                if *by != Some(m.me) {
                    let from = by.and_then(|p| m.friends.get(&p)).map(|f| f.pos);
                    dir = from.map_or(dir, |f| v3(at - f).normalized_or_zero());
                }
                let dice = view.fx.rng.unit();
                let lesser = def.is_some_and(|d| d.is_boss() && !d.has_cup());
                let how = if lesser {
                    Death::Burst
                } else if boss {
                    Death::Wheel
                } else if power >= 2.4 || power >= 1.7 && dice < 0.4 {
                    Death::Burst
                } else if power == 1.5 && dice < 0.6 {
                    Death::Dissolve
                } else if dice < 0.75 {
                    Death::Thrown
                } else {
                    Death::Fold
                };
                view.kill(b.id, how, dir, power.max(0.8));
                let (s, p) = sounds::of_foe(def.map_or("", |d| d.key.as_str()), "death");
                self.hear(s, p, Some(v3(at)));
                if *xp > 0 && numbers {
                    hud.number(up(at, 1.3), &format!("+{xp} xp"), 0);
                }
                if boss {
                    view.shake(1.0);
                    self.card = None;
                }
            }
            ServerMsg::Loot {
                pos, item, gift, ..
            } => {
                let p: V2 = (*pos).into();
                // Several things of one enemy lie beside each other.
                let n = self
                    .loot
                    .things
                    .iter()
                    .filter(|t| t.0.dist(p) < 0.5)
                    .count();
                let p = p + V2::from_angle(n as f32 * 2.4) * (0.75 * (n as f32).sqrt());
                let ground = c.area(m.area.area).map(|a| &a.ground);
                let p = ground.map_or(p, |g| g.free(p, 0.4, m.area.open));
                let beam = view.fx.loot(v3(p), tier(item));
                self.found += 1;
                let free = !gift;
                let lies = Lies { beam, free };
                self.loot.things.push((p, item.clone(), lies));
                self.hear(sounds::of_drop(item.rarity), 1.0, Some(v3(p)));
            }
            ServerMsg::Pour {
                by,
                pos,
                radius,
                small,
                ..
            } if *by != m.me => {
                let (p, r) = (v3((*pos).into()), f32::from(*radius) / 8.0);
                if *small {
                    view.fx.pour(p, r, Poured::Splash);
                    self.hear(splash(r), 1.0, Some(p));
                } else {
                    view.fx.pour(p, r, Poured::Friend);
                    self.hear("bowl/pour_friend", 1.0, Some(p));
                }
            }
            ServerMsg::Feast {
                by,
                with,
                pos,
                other,
                ..
            } => {
                let (a, b) = (v3((*pos).into()), v3((*other).into()));
                view.fx.feast(a, b, c.hero.pour.feast_radius);
                self.hear("bowl/feast", 1.0, None);
                self.speak("cheer");
                let name = |p: &PlayerId| {
                    let f = m.friends.get(p).map(|f| f.info.sheet.name.to_string());
                    f.unwrap_or_else(|| "You".into())
                };
                let who = match (*by == m.me, *with == m.me) {
                    (true, _) => format!("You and {} shared a table", name(with)),
                    (_, true) => format!("You and {} shared a table", name(by)),
                    _ => format!("{} and {} shared a table", name(by), name(with)),
                };
                hud.banner = Some(("A feast!".into(), who, 0.0));
            }
            ServerMsg::Cast { by, cast, .. } => self.cast(view, c, *by, cast),
            ServerMsg::Drink { by } => {
                if let Some(id) = self.friends.get(by).map(|f| f.id) {
                    self.sips(view, id, c.hero.flask.sip, false);
                }
            }
            ServerMsg::Hurt { player, .. } => {
                if let Some(f) = self.friends.get(player) {
                    view.hit(f.id, Vector3::new(0.0, 0.0, 1.0), 0.6, false);
                    let v = sounds::voice(f.look.first(), 0);
                    let at = view.figure(f.id).map(|x| x.pose.pos);
                    if let Some(n) = self.throat.says(v, "hurt") {
                        self.hear(n, 1.0, at);
                    }
                }
            }
            ServerMsg::Downed { player } => {
                if let Some(f) = m.friends.get(player) {
                    self.news.push((
                        format!("{} is down. Stand beside them and help", f.info.sheet.name),
                        HOT,
                    ));
                    self.hear("hero/downed", 1.0, None);
                    let v = sounds::voice(f.info.sheet.look[0], 0);
                    if let Some(n) = self.throat.says(v, "downed") {
                        self.hear(n, 1.0, Some(v3(f.pos)));
                    }
                }
            }
            ServerMsg::Lifted { player, .. } => {
                if let Some(f) = self.friends.get_mut(player) {
                    f.act = HeroAct::Idle;
                    view.act(f.id, Act::GetUp, 1.2);
                    self.hear("hero/revive", 1.0, None);
                }
            }
            ServerMsg::Phase { enemy, phase, .. } if *phase > 0 => {
                let Some(b) = self.foes.get(enemy) else {
                    return;
                };
                let (id, key) = (b.id, c.foe(b.kind).map_or("", |d| d.key.as_str()));
                // (The others go on with what they do next.)
                let act = match (key, phase) {
                    ("wheelbearer", _) => Some(Act::WheelPhase),
                    ("old_harrow", 1) => Some(Act::Rear),
                    ("old_harrow", _) => Some(Act::Kindle),
                    _ => None,
                };
                if let Some(a) = act {
                    view.act(id, a, 1.0);
                }
                let fame = c.foe(b.kind).and_then(|d| d.fame.as_ref());
                if let Some(x) = fame.and_then(|f| f.changes.get(usize::from(*phase) - 1)) {
                    self.hear(x.sound.as_str(), 1.0, None);
                    self.news.push((x.line.clone(), GOLD));
                }
            }
            ServerMsg::Spill { enemy, .. } => {
                let at = m.foes.get(enemy).map(|f| f.pos);
                if let Some(p) = at {
                    view.fx.twinkle(up(p, 1.2), 26, 1.4, view.assets.ramp.gold);
                }
                self.hear("the_reeve/spill", 1.0, at.map(v3));
                self.news
                    .push(("All he has taken falls out of his scales".into(), GOLD));
            }
            ServerMsg::Area(a) => {
                let new = a.cleared & !self.cleared;
                self.cleared = a.cleared;
                if new != 0 {
                    self.news.push(("All clear".into(), GREEN));
                }
            }
            // They hit each other: no mark on the floor, it is nothing to us.
            ServerMsg::Quarrel { by, .. } => {
                let kind = m.foes.get(by).and_then(|f| c.foe(f.snap.kind));
                if let (Some(b), Some(k)) = (self.foes.get(by), kind)
                    && let Some(a) = k.attacks.first()
                {
                    view.act(b.id, poses::of_attack(&k.key, &a.key), 1.0);
                }
            }
            ServerMsg::Gold { pos, amount } => {
                let p: V2 = (*pos).into();
                view.fx.twinkle(up(p, 0.4), 5, 0.4, view.assets.ramp.gold);
                if numbers {
                    hud.number_in(up(p, 0.8), &format!("+{amount} gold"), 0, GOLD);
                }
                self.hear("world/gold", 1.0, Some(v3(p)));
            }
            ServerMsg::Broth { pos, .. } => self.trickles(view, hud, (*pos).into(), numbers),
            ServerMsg::No(why) => {
                let s = match why {
                    knell_protocol::No::Fighting => "Not while enemies are near",
                    knell_protocol::No::Unknown => "Nobody has been there yet",
                    knell_protocol::No::Unable => "Not now",
                };
                self.news.push((s.into(), HOT));
                self.hear("ui/error", 1.0, None);
            }
            ServerMsg::TierOpen { .. } => {
                self.news
                    .push(("You can start a harder night at any waystone".into(), GREEN));
                self.hear("hero/level_up", 0.8, None);
            }
            ServerMsg::Joined(p) => {
                self.news
                    .push((format!("{} has come", p.sheet.name), GREEN));
                self.hear("world/player_joined", 1.0, None);
            }
            ServerMsg::Left { .. } => self.hear("world/player_left", 1.0, None),
            ServerMsg::Ping { from, pos, .. } => {
                let at: V2 = (*pos).into();
                self.pings.retain(|p| p.by != *from);
                self.pings.push(Pointed {
                    at,
                    by: *from,
                    left: 5.0,
                });
                view.fx
                    .rays(up(at, 0.3), 8, 0.2, 1.4, 2.0, view.assets.ramp.gold, 0.3);
                self.hear("bowl/point", 1.0, None);
            }
            ServerMsg::Chat { from, text } => {
                let who = m
                    .friends
                    .get(from)
                    .map_or("You".into(), |f| f.info.sheet.name.to_string());
                self.news.push((format!("{who}: {}", &**text), BONE));
            }
            _ => {}
        }
    }

    // ---- Every frame ---------------------------------------------------------------------------

    pub fn sync(
        &mut self,
        view: &mut View,
        c: &Content,
        hero: &Hero,
        m: &Mirror,
        dt: f32,
        still: bool,
    ) {
        self.sync_own(view, hero, m, dt);
        self.sync_foes(view, c, hero, m, dt);
        self.sync_threats(view, c, hero, m, still);
        self.sync_shots(view, c, hero, m, dt, still);
        self.sync_breaks(view, c, hero, m);
        self.sync_ground(view, c, hero, m, dt, still);
        self.sync_friends(view, c, m, dt);
        self.sync_water(view, c, m);
        self.sync_events(view, c, hero, m, dt);
        if self.open != Some(m.area.open) {
            let first = self.open.is_none();
            view.gates(m.area.open, first);
            if !first && let Some(a) = c.area(m.area.area) {
                let new = m.area.open & !self.open.unwrap_or(0);
                for (i, g) in a
                    .def
                    .gates
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| new >> i & 1 == 1)
                {
                    let _ = i;
                    let [x0, z0, x1, z1, _] = g.wall;
                    let at = Vector3::new((x0 + x1) / 2.0, 0.0, (z0 + z1) / 2.0);
                    // (Heard from far away: it says that there is a way on.)
                    let near = v3(hero.pos) + (at - v3(hero.pos)).limit_length(Some(9.0));
                    // (One of them is a wall of straw.)
                    let (s, line) = match g.key.as_str() {
                        "straw_wall" => ("world/fire_start", "The wall of straw burns"),
                        _ => ("world/gate", "A gate opens"),
                    };
                    self.hear(s, 1.0, Some(near));
                    self.news.push((line.into(), GOLD));
                }
            }
            self.open = Some(m.area.open);
        }
        for p in &mut self.pings {
            p.left -= dt;
        }
        self.pings.retain(|p| p.left > 0.0);
        if let Some(t) = &mut self.card {
            *t += dt;
            if *t > 3.0 {
                self.card = None;
            }
        }
        self.look_at(view, c, hero, m, dt);
    }

    /// What is shut says why, and rattles.
    pub fn shut(&mut self, why: String) {
        self.news.push((why, HOT));
        self.hear("thing/hurdle_rattle", 1.0, None);
        self.feels.push(Feel::Shut);
    }

    /// The doors to other maps, as they stand now. `opening`: that one is being gone through.
    pub fn doors(&mut self, view: &mut View, c: &Content, m: &Mirror, opening: Option<u8>) {
        let Some(a) = c.area(m.area.area) else { return };
        let exits = a.def.exits.iter().enumerate();
        let all: Vec<_> = exits
            .filter_map(|(i, e)| {
                let door = if let Some(d) = self.doors_are {
                    d
                } else if opening == Some(i as u8) {
                    Door::Open
                } else if c.leads(&e.to).is_none() || !m.all_done(c, &e.after) {
                    Door::Barred
                } else {
                    Door::Shut
                };
                Some((e.door?, [e.at[0], e.at[1]], door))
            })
            .collect();
        view.ways(&all);
    }

    /// One blow on many is one number: the sum, and how many it hit.
    /// With friends about, everybody's numbers have the colour of their cloak.
    pub fn numbers(&mut self, hud: &mut Hud, dt: f32, cloak: Option<u8>) {
        self.many.1 -= dt;
        self.tally_in -= dt;
        if self.tally.is_empty() || self.tally_in > 0.0 {
            return;
        }
        let all = std::mem::take(&mut self.tally);
        if all.len() <= 2 {
            for (p, n, crit) in all {
                let own = if crit { GOLD } else { BONE };
                let c = cloak.map_or(own, |c| STRIKES[usize::from(c & 3)]);
                hud.number_in(p, &n.to_string(), u8::from(crit), c);
            }
            return;
        }
        let sum: u32 = all.iter().map(|a| a.1).sum();
        let mid = all.iter().fold(Vector3::ZERO, |s, a| s + a.0) / all.len() as f32;
        let c = cloak.map_or(GOLD, |c| STRIKES[usize::from(c & 3)]);
        let at = mid + Vector3::new(0.0, 0.5, 0.0);
        hud.number_in(at, &format!("{sum}  x{}", all.len()), 1, c);
    }

    fn sync_own(&mut self, view: &mut View, hero: &Hero, m: &Mirror, dt: f32) {
        let Some(me) = self.me else { return };
        self.own_sound = (self.own_sound - dt).max(0.0);
        // What was announced a moment ago lands.
        let mut now = Vec::new();
        self.lands.retain_mut(|(left, name, at)| {
            *left -= dt;
            if *left <= 0.0 {
                now.push((*name, *at));
            }
            *left > 0.0
        });
        for (name, at) in now {
            self.hear(name, 1.0, Some(at));
        }
        view.place(me, v3(hero.pos), yaw(hero.face));
        // What no message has told of: a flinch, kneeling, or that the hero is free again.
        if hero.act != self.own_act {
            match hero.act {
                HeroAct::Idle | HeroAct::Run => {
                    let ends = matches!(hero.act, HeroAct::Run) || self.own_act == HeroAct::Help;
                    if ends {
                        view.settle(me);
                    }
                    self.own_act = hero.act;
                    self.pace = None;
                }
                HeroAct::Flinch | HeroAct::Help => {
                    self.begin_own(view, hero, hero.act);
                }
                a => self.own_act = a,
            }
        }
        if hero.act == HeroAct::Help && view.figure(me).is_some_and(|f| f.act.is_none()) {
            view.act(me, Act::Kneel, 1.0);
        }
        if let Some((lands, after, t)) = &mut self.pace {
            *t += dt;
            keep(view, me, *lands - *t, *after);
        }
        let near = m.foes.values().filter(|f| f.can_be_hit());
        let near = near.filter(|f| f.pos.dist(hero.pos) < 7.0);
        let near = near.min_by(|a, b| a.pos.dist(hero.pos).total_cmp(&b.pos.dist(hero.pos)));
        let near = near.and_then(|f| self.foes.get(&f.snap.id)).map(|b| b.id);
        view.watch(me, near);
    }

    fn sync_foes(&mut self, view: &mut View, c: &Content, hero: &Hero, m: &Mirror, dt: f32) {
        let gone: Vec<EnemyId> = self
            .foes
            .keys()
            .filter(|k| !m.foes.contains_key(k))
            .copied()
            .collect();
        for k in gone {
            if let Some(b) = self.foes.remove(&k) {
                view.despawn(b.id);
            }
        }
        self.rolls = false;
        self.lesser = m.foes.iter().find_map(|(id, f)| {
            let awake = !matches!(f.snap.act, Does::Idle | Does::Hidden);
            let d = c.foe(f.snap.kind);
            let up = awake && d.is_some_and(|d| d.is_boss() && !d.has_cup());
            up.then_some(*id)
        });
        // (Out of sight, not broken.)
        self.barrels.retain(|k, _| {
            let there = m.foes.contains_key(k);
            if !there {
                view.fx.barrel_end(BARRELS + u32::from(k.0), false);
            }
            there
        });
        for (key, f) in &m.foes {
            let Some(def) = c.foe(f.snap.kind) else {
                continue;
            };
            // A barrel is a thing: it lies there, or it rolls.
            // (A kind without a figure would be a mistake of ours; the tests look for it.)
            let shown = poses::shown(&def.key).unwrap_or(Shown::Figure(Kind::Gaunt));
            let Shown::Figure(kind) = shown else {
                let id = BARRELS + u32::from(key.0);
                view.barrel(id, v3(f.pos), yaw(f.face));
                let before = self.barrels.insert(*key, f.pos);
                self.rolls |= before.is_some_and(|p| p.dist(f.pos) > 0.01);
                continue;
            };
            // Under the sand one still sees where it lies.
            let sand = def.key == "cockler";
            if f.snap.act == Does::Hidden && !sand {
                if let Some(b) = self.foes.remove(key) {
                    view.fx.dust(v3(f.pos), 14, 0.5, 3.0, true);
                    view.despawn(b.id);
                    if def.key == "delver" {
                        self.hear("delver/dive", 1.0, Some(v3(f.pos)));
                    }
                }
                continue;
            }
            if !self.foes.contains_key(key) {
                let id = view.spawn(kind, v3(f.pos), yaw(f.face));
                if f.snap.elite
                    && let Some(x) = view.figure_mut(id)
                {
                    x.pose.scale *= 1.16;
                }
                let asleep = def.is_boss() && f.snap.act == Does::Idle;
                if asleep && def.key == "wheelbearer" {
                    view.act(id, Act::WheelIntro, 1.0);
                }
                if f.snap.act == Does::Rise {
                    view.fx.dust(v3(f.pos), 16, 0.4, 3.4, true);
                    view.fx.toss("rock", v3(f.pos), 5, 1.6, 4.0);
                    view.fx
                        .floor_cracks(v3(f.pos), 5, 0.9, 0.0, view.assets.ramp.ember);
                    // (The roots of the nest tree grow again.)
                    let (s, p) = match def.key.as_str() {
                        "nest_root" => ("nest_root/grow".into(), 1.0),
                        key => sounds::of_foe(key, "idle"),
                    };
                    self.hear(s, p, Some(v3(f.pos)));
                    if f.comes {
                        // (The earth opens: one hears where, before one sees who.)
                        self.hear("delver/dig", 0.9, Some(v3(f.pos)));
                    }
                }
                let body = Body {
                    id,
                    kind: f.snap.kind,
                    act: f.snap.act,
                    since: f32::from(f.snap.since) / 50.0,
                    last: (Vector3::new(0.0, 0.0, -1.0), 1.0),
                    elite: f.snap.elite,
                    asleep,
                    met: false,
                    sways: 0.0,
                };
                self.foes.insert(*key, body);
            }
            let Some(b) = self.foes.get_mut(key) else {
                continue;
            };
            b.since += dt;
            // One hears a rare one before one knows it, once; and the cauldron on whoever is gorged.
            let awake = !matches!(f.snap.act, Does::Hidden | Does::Idle);
            if f.snap.elite && awake && f.pos.dist(hero.pos) < 13.0 {
                b.sways -= dt;
                let gorged = f.snap.burden == Burden::Gorged as u8 && f.snap.act == Does::Move;
                let s = match b.met {
                    false => Some("elite/appear"),
                    true if gorged && b.sways < 0.0 => Some("elite/cauldron_sway"),
                    true => None,
                };
                if let Some(s) = s {
                    (b.met, b.sways) = (true, 2.6);
                    self.sounds.push(Heard {
                        name: s.into(),
                        pitch: 1.0,
                        at: Some(v3(f.pos)),
                    });
                }
            }
            if b.act != f.snap.act {
                let before = std::mem::replace(&mut b.act, f.snap.act);
                // A voice of the choir breaks off; somebody whose candle nobody snuffed gets up again;
                // and whoever is gorged gives a Pouring on to all around.
                let burden = f.snap.burden;
                let s = match f.snap.act {
                    Does::Stagger if def.key == "chorister" => Some("chorister/silenced"),
                    Does::Stagger if burden == Burden::Gorged as u8 => Some("elite/cauldron_burst"),
                    Does::Rise if burden == Burden::Candlebound as u8 => Some("elite/stand_up"),
                    _ => None,
                };
                if let Some(s) = s {
                    self.sounds.push(Heard {
                        name: s.into(),
                        pitch: 1.0,
                        at: Some(v3(f.pos)),
                    });
                }
                if sand && before == Does::Hidden {
                    view.act(b.id, Act::Emerge, 1.0);
                    self.sounds.push(Heard {
                        name: "cockler/rise".into(),
                        pitch: 1.0,
                        at: Some(v3(f.pos)),
                    });
                }
                b.since = 0.0;
                match f.snap.act {
                    Does::Stagger => {
                        view.act(b.id, Act::Stagger, 0.8);
                        // (With the last of its roots the tree goes, and she with it.)
                        let root = |f: &knell_sim::FoeView| {
                            c.foe(f.snap.kind).is_some_and(|d| d.key == "nest_root")
                        };
                        let tree = def.key == "mother_rook" && !m.foes.values().any(root);
                        let fall = tree
                            .then_some("mother_rook/fall")
                            .or(sounds::of_fall(&def.key));
                        if let Some(s) = fall {
                            self.sounds.push(Heard {
                                name: s.into(),
                                pitch: 1.0,
                                at: Some(v3(f.pos)),
                            });
                        }
                    }
                    _ if before == Does::Posed => {
                        view.settle(b.id);
                        self.sounds.push(Heard {
                            name: "tatterjack/reveal".into(),
                            pitch: 1.0,
                            at: Some(v3(f.pos)),
                        });
                    }
                    Does::Change if b.asleep => {
                        b.asleep = false;
                        self.card = Some(0.0);
                        let (id, at) = (b.id, v3(f.pos));
                        if def.key == "wheelbearer" {
                            view.pace(id, 2.6, 1.0);
                        } else {
                            view.act(id, Act::Rear, 0.7);
                        }
                        self.sounds.push(Heard {
                            name: format!("{}/intro", def.key),
                            pitch: 1.0,
                            at: None,
                        });
                        view.fx
                            .glow(at + Vector3::new(0.0, 2.0, 1.0), 5.0, 2.0, Hue::White, 2.4);
                        continue;
                    }
                    Does::Move | Does::Guard
                        if before == Does::Stagger || before == Does::Change =>
                    {
                        if def.key == "mother_rook" && before == Does::Stagger {
                            self.sounds.push(Heard {
                                name: "mother_rook/rise".into(),
                                pitch: 1.0,
                                at: Some(v3(f.pos)),
                            });
                        }
                        view.settle(b.id);
                    }
                    _ => {}
                }
            }
            if b.asleep {
                view.pace(b.id, 0.0, 0.0);
            }
            let kindles = view
                .figure(b.id)
                .and_then(|x| x.act)
                .is_some_and(|a| matches!(a.0, Act::Kindle | Act::WheelPhase));
            if let Some(x) = view.figure_mut(b.id) {
                x.posed = f.snap.act == Does::Posed || sand && f.snap.act == Does::Hidden;
                // (Whoever comes later finds him burning already.)
                if f.snap.lit && !x.lit && !kindles {
                    x.ignite();
                }
            }
            if let Some(x) = view.figure_mut(b.id) {
                x.swing = m.orbit(c, f).map(|o| up(o.0, 1.0));
                let (had, has) = (x.arms, m.arms(c, f).map_or(x.arms, usize::from));
                x.arms = has;
                if def.key == "the_heap" && had != has && had > 0 {
                    let s = match has {
                        0 => Some("the_heap/small"),
                        n if n > had => Some("the_heap/arm_on"),
                        _ => None,
                    };
                    if let Some(s) = s {
                        self.sounds.push(Heard {
                            name: s.into(),
                            pitch: 1.0,
                            at: Some(v3(f.pos)),
                        });
                    }
                }
            }
            if def.key == "rookwife" {
                let out = m.foes.values().filter(|o| {
                    c.foe(o.snap.kind).is_some_and(|d| d.key == "rook")
                        && o.snap.act != Does::Hidden
                });
                let home = 7usize.saturating_sub(out.count());
                if let Some(x) = view.figure_mut(b.id) {
                    x.flock = home;
                }
            }
            let mut p = v3(f.pos);
            if f.snap.act == Does::Rise {
                // Out of the ground, quickly at first.
                let u = (b.since / 0.85).clamp(0.0, 1.0);
                // (Deep enough that nothing of them sticks out before they come.)
                let tall = if c.foe(f.snap.kind).is_some_and(|d| d.is_boss()) {
                    3.8
                } else if f.snap.elite {
                    2.7
                } else {
                    2.3
                };
                p.y = -tall * (1.0 - u) * (1.0 - u);
                if view.fx.rng.unit() < dt * 20.0 {
                    view.fx.dust(v3(f.pos), 1, 0.4, 1.6, false);
                }
            }
            view.place(b.id, p, yaw(f.face));
        }
        // The Reeve's scales: what he takes makes them full, and at the end all of it falls out.
        for (id, full) in &m.scales {
            if let Some(f) = self.foes.get(id).and_then(|b| view.figure_mut(b.id)) {
                f.scales = usize::from(*full);
            }
            if *full != self.full {
                let at = m.foes.get(id).map(|f| v3(f.pos));
                if *full > self.full {
                    let brim = *full >= knell_protocol::SCALES;
                    self.sounds.push(Heard {
                        name: if brim {
                            "the_reeve/full"
                        } else {
                            "the_reeve/tithe"
                        }
                        .into(),
                        pitch: 1.0,
                        at,
                    });
                }
                self.full = *full;
            }
        }
        // A reflection wears what one wears oneself.
        if let Some(o) = self.wears {
            for b in self.foes.values() {
                let twin = view
                    .figure(b.id)
                    .is_some_and(|x| x.kind.is_reflection() && x.kind.outfit() != Some(o));
                if twin {
                    view.dress(b.id, o);
                }
            }
        }
        // Whoever stands near enough of those who sing cannot die. (Which group they are of is not told: a short distance is
        // the same, or nearly.)
        let sings = |f: &&knell_sim::FoeView| {
            let d = c.foe(f.snap.kind);
            let silent = matches!(
                f.snap.act,
                Does::Stagger | Does::Rise | Does::Hidden | Does::Idle
            );
            d.is_some_and(|d| d.choir > 0) && !silent
        };
        let singers: Vec<_> = m.foes.values().filter(sings).collect();
        let kept = |f: &&knell_sim::FoeView| {
            let near = singers.iter().filter(|s| s.pos.dist(f.pos) < 14.0);
            let needed = singers.first().and_then(|s| c.foe(s.snap.kind));
            let up = !matches!(f.snap.act, Does::Idle | Does::Hidden) && !f.friend;
            up && near.count() >= needed.map_or(usize::MAX, |d| usize::from(d.choir))
        };
        let ids = |all: Vec<&knell_sim::FoeView>| -> Vec<Id> {
            let id = |f: &&knell_sim::FoeView| Some(self.foes.get(&f.snap.id)?.id);
            all.iter().filter_map(id).collect()
        };
        let kept: Vec<_> = if singers.is_empty() {
            Vec::new()
        } else {
            m.foes.values().filter(kept).collect()
        };
        view.choir(&ids(singers), &ids(kept));
        // Nets: whose, by where they are held.
        let holds = |p: V2| {
            let near = |f: &&knell_sim::FoeView| f.pos.dist(p) < 0.01;
            let f = m.foes.values().find(near)?;
            Some(self.foes.get(&f.snap.id)?.id)
        };
        let nets: Vec<_> = m
            .nets(c)
            .filter_map(|(a, b, _)| Some((holds(a)?, holds(b)?)))
            .collect();
        view.nets(&nets);
        self.burning_boss = m
            .foes
            .values()
            .any(|f| f.snap.lit && c.foe(f.snap.kind).is_some_and(knell_sim::FoeDef::is_boss));
        // Heads turn to the nearest warden.
        let boss = self
            .foes
            .values()
            .find(|b| c.foe(b.kind).is_some_and(knell_sim::FoeDef::is_boss));
        if let Some(id) = boss.map(|b| b.id) {
            view.watch(id, self.me);
        }
        // Somebody nearby moans now and then.
        self.dreads -= dt;
        if self.dreads < 0.0 {
            self.dreads = view.fx.rng.range(2.5, 6.0);
            let near: Vec<_> = m
                .foes
                .values()
                .filter(|f| f.snap.act != Does::Hidden && f.pos.dist(hero.pos) < 13.0)
                .filter(|f| {
                    let up = f.snap.act != Does::Idle;
                    c.foe(f.snap.kind)
                        .is_some_and(|d| !d.is_boss() || up && d.key == "the_reeve")
                })
                .collect();
            if !near.is_empty() {
                let f = near[view.fx.rng.below(near.len())];
                let key = c.foe(f.snap.kind).map_or("", |d| d.key.as_str());
                let posed = f.snap.act == Does::Posed;
                // (The Reeve's scales swing while he thinks.)
                let sways = key == "the_reeve" && view.fx.rng.unit() < 0.5;
                let what = match () {
                    () if posed => "pose",
                    () if sways => "sway",
                    () => "idle",
                };
                let (s, p) = sounds::of_foe(key, what);
                self.hear(s, p, Some(v3(f.pos)));
            }
        }
    }

    fn sync_threats(&mut self, view: &mut View, c: &Content, hero: &Hero, m: &Mirror, still: bool) {
        let mut seen = BTreeSet::new();
        for t in m.threats.iter().filter(|t| m.now >= f64::from(t.at)) {
            let Some(def) = attack_def(c, t.kind, t.attack) else {
                continue;
            };
            let Some(foe) = c.foe(t.kind) else { continue };
            let key = (t.enemy, t.at);
            seen.insert(key);
            let secs = ((f64::from(t.lands) - m.now) / 1000.0) as f32;
            let body = self.foes.get(&t.enemy).map(|b| b.id);
            let turn = yaw(t.dir.angle());
            let from = v3(t.from);
            if !self.told.contains_key(&key) && secs > 0.0 {
                if let Some(id) = body {
                    if view.figure(id).is_some_and(|f| f.wheel_away()) {
                        self.wheel_home(view, id);
                    }
                    view.act(id, poses::of_attack(&foe.key, &def.key), 1.0);
                }
                let mut marks = Vec::new();
                if let Some((shape, at_marks)) = poses::warning(def) {
                    if at_marks {
                        for p in &t.marks {
                            marks.push(view.warn(shape, v3(*p), 0.0, secs));
                        }
                    } else {
                        marks.push(view.warn(shape, from, turn, secs));
                    }
                }
                match &def.strike {
                    Strike::Blast { marks: n, .. } if *n > 1 => {
                        for p in &t.marks {
                            view.fx.fall("skull", v3(*p), 3.4, secs, true);
                        }
                    }
                    Strike::Shots { .. } | Strike::Aura { .. } if !foe.is_boss() => {
                        if let Some(id) = body {
                            view.charge(id, secs);
                        }
                    }
                    // Where the spokes will fly: short lanes all around.
                    Strike::Shots { count, degrees, .. } if *count > 1 => {
                        for i in 0..*count {
                            let n = f32::from(*count);
                            let off = degrees.to_radians() * (f32::from(i) / n);
                            let shape = crate::view::Shape::Lane(0.3, 3.4);
                            marks.push(view.warn(shape, from, turn + off, secs));
                        }
                    }
                    _ => {}
                }
                let ((s, p), _) = sounds::of_attack(&foe.key, &def.key);
                // (What falls a second time on the same place is announced as short as this, and sounds like it.)
                let echoes =
                    m.foes.get(&t.enemy).map(|f| f.snap.burden) == Some(Burden::Echoing as u8);
                let again = echoes && t.lands - t.at == u32::from(knell_sim::ECHO);
                self.hear(s, p, Some(from));
                if again {
                    self.hear("elite/echo", 1.0, Some(from));
                }
                self.told.insert(
                    key,
                    Told {
                        marks,
                        lands: f64::from(t.lands),
                        landed: false,
                        flies: if matches!(def.key.as_str(), "cask" | "throw_arm") {
                            0.75f32.min(secs * 0.6)
                        } else {
                            0.0
                        },
                        letters: 0,
                    },
                );
            }
            let Some(told) = self.told.get_mut(&key) else {
                continue;
            };
            if let Some(id) = body {
                if told.flies > 0.0 && secs <= told.flies {
                    if let Some(hand) = view.figure(id).map(|f| f.pose.pos)
                        && let Some(to) = t.marks.first()
                    {
                        let from = hand + Vector3::new(0.0, 2.0, 0.0);
                        if def.key == "throw_arm" {
                            view.fx.arm(from, v3(*to), secs);
                        } else {
                            view.fx.lob("pm_cask", from, v3(*to), secs);
                            self.sounds.push(Heard {
                                name: "pressman/cask_throw".into(),
                                pitch: 1.0,
                                at: Some(from),
                            });
                        }
                    }
                    told.flies = 0.0;
                } else if told.flies > 0.0 {
                    keep(view, id, secs - told.flies, told.flies + def.recover);
                } else if !matches!(def.key.as_str(), "cask" | "throw_arm") {
                    keep(view, id, secs, def.active + def.recover);
                }
            }
            // A line of letters: one note for each, the scale tells how near the end is.
            if foe.key == "scrivener" && def.key == "line" && !told.landed {
                let n = (((m.now - f64::from(t.at)) / 200.0).max(0.0) as u8).min(8);
                if n > told.letters {
                    told.letters = n;
                    self.sounds.push(Heard {
                        name: format!("scrivener/letter_{n}"),
                        pitch: 1.0,
                        at: Some(from),
                    });
                }
            }
            if secs <= 0.0 && !told.landed {
                told.landed = true;
                if let ("spouts", Strike::Blast { radius, .. }) = (def.key.as_str(), &def.strike) {
                    t.marks.iter().for_each(|p| view.fx.spout(v3(*p), *radius));
                }
                if foe.is_boss()
                    && let Some(r) = reach(&def.strike)
                {
                    let all = t
                        .marks
                        .iter()
                        .copied()
                        .chain(t.marks.is_empty().then_some(t.from));
                    let far = all.map(|p| p.dist(hero.pos) - r).fold(f32::MAX, f32::min);
                    self.feels.push(Feel::Boss(far));
                }
                let (_, lands) = sounds::of_attack(&foe.key, &def.key);
                if let Some((s, p)) = lands {
                    self.hear(s, p, Some(from));
                }
                match &def.strike {
                    Strike::Blast {
                        radius, marks: n, ..
                    } if *n <= 1 => {
                        for p in &t.marks {
                            if *radius > 2.0 {
                                view.fx.quake(v3(*p), 0.8, true);
                            } else {
                                view.fx.dust(v3(*p), 8, 0.5, 3.4, *radius > 1.5);
                                view.fx.floor_cracks(
                                    v3(*p),
                                    4,
                                    radius * 0.7,
                                    0.0,
                                    view.assets.ramp.ember,
                                );
                            }
                        }
                    }
                    Strike::Wave { radius, .. } => {
                        view.fx.quake(from, 1.1, true);
                        if foe.key != "wheelbearer" {
                            view.fx.tremor(from, *radius, def.active);
                        }
                    }
                    Strike::Aura { radius, .. } => {
                        let soul = view.assets.ramp.soul;
                        for f in m.foes.values().filter(|f| f.pos.dist(t.from) < *radius) {
                            view.fx.twinkle(up(f.pos, 0.9), 9, 0.5, soul);
                            view.fx.glow(up(f.pos, 1.0), 1.8, 1.6, Hue::Soul, 0.6);
                        }
                    }
                    Strike::Shots { count, .. } if *count > 2 && foe.is_boss() => {
                        view.fx.sparks(
                            up(t.from, 1.5),
                            Vector3::UP,
                            40,
                            10.0,
                            view.assets.ramp.ember,
                            1.6,
                        );
                    }
                    _ => {}
                }
            }
            if let (Strike::Wave { radius, width }, true) = (&def.strike, secs <= 0.0) {
                let part = (-secs / def.active).min(1.0);
                let r = radius * part + width / 2.0;
                let ember = view.assets.ramp.ember;
                view.fx.wave(u32::from(t.enemy.0), from, r, *width, ember);
            }
        }
        // Called off: the marks go out at once, and so does the pose.
        let over: Vec<_> = self
            .told
            .keys()
            .filter(|k| !seen.contains(k))
            .copied()
            .collect();
        for k in over {
            let Some(t) = self.told.remove(&k) else {
                continue;
            };
            if !t.landed && m.now < t.lands {
                if t.letters > 0 {
                    self.hear("scrivener/wipe", 1.0, None);
                }
                t.marks.iter().for_each(|w| view.fx.unwarn(*w));
                if let Some(b) = self.foes.get(&k.0).filter(|b| b.act != Does::Stagger) {
                    view.settle(b.id);
                }
            }
        }
        let _ = still;
    }

    /// The wheel is back on the back at once: he needs it now.
    fn wheel_home(&mut self, view: &mut View, id: Id) {
        if self.homing.take().is_some()
            && let Some(w) = self.rolling.take()
        {
            view.fx.wheel_end(w);
        }
        if let Some(f) = view.figure_mut(id) {
            f.wheel_home();
        }
    }

    fn sync_shots(
        &mut self,
        view: &mut View,
        c: &Content,
        hero: &Hero,
        m: &Mirror,
        dt: f32,
        still: bool,
    ) {
        let mut seen = BTreeSet::new();
        for s in m.shots.iter().filter(|s| m.now >= f64::from(s.at)) {
            let key = (s.enemy, s.at, (s.dir.angle() * 100.0) as i32);
            seen.insert(key);
            let p = s.pos(m.now);
            let wheel = s.size > 0.8;
            let id = match self.shots.get(&key) {
                Some(x) => x.0,
                None => self.id(),
            };
            self.shots.insert(key, (id, wheel, p));
            if wheel {
                let lit = self
                    .foes
                    .get(&s.enemy)
                    .and_then(|b| view.figure(b.id))
                    .is_some_and(|f| f.lit);
                view.fx.wheel(id, v3(p), yaw(s.dir.angle()), lit);
                self.rolling = Some(id);
                if view.fx.rng.unit() < dt * 40.0 {
                    let ember = view.assets.ramp.ember;
                    view.fx.sparks(v3(p), Vector3::UP, 2, 4.0, ember, 0.8);
                }
            } else {
                view.fx.bolt(id, up(p, 1.05), v3(s.dir), true);
            }
        }
        let over: Vec<_> = self
            .shots
            .keys()
            .filter(|k| !seen.contains(k))
            .copied()
            .collect();
        for k in over {
            let Some((id, wheel, p)) = self.shots.remove(&k) else {
                continue;
            };
            if wheel {
                view.fx.dust(v3(p), 10, 0.6, 4.0, true);
                if self.foes.contains_key(&k.0) {
                    self.homing = Some((v3(p), 0.0));
                } else {
                    view.fx.wheel_end(id);
                    self.rolling = None;
                }
            } else {
                view.fx.bolt_end(id, true);
            }
        }
        // The wheel leaps back to him through the air, where it hurts nobody.
        if let Some((from, t)) = self.homing {
            let boss = self
                .foes
                .values()
                .find(|b| view.figure(b.id).is_some_and(|f| f.wheel_away()));
            let boss = boss.and_then(|b| Some((b.id, view.figure(b.id)?.pose.pos)));
            match (boss, self.rolling) {
                (Some((id, to)), Some(w)) => {
                    let u = ((t + dt) / 0.75).min(1.0);
                    let p = from.lerp(to, u) + Vector3::new(0.0, 14.0 * u * (1.0 - u), 0.0);
                    let way = to - from;
                    view.fx.wheel(w, p, way.x.atan2(way.z), true);
                    self.homing = Some((from, t + dt));
                    if u >= 1.0 {
                        view.fx.wheel_end(w);
                        (self.homing, self.rolling) = (None, None);
                        view.act(id, Act::WheelCatch, 1.1);
                    }
                }
                (_, w) => {
                    if let Some(w) = w {
                        view.fx.wheel_end(w);
                    }
                    (self.homing, self.rolling) = (None, None);
                }
            }
        }
        // Our own, and our friends'.
        let mut mine = BTreeSet::new();
        for f in &hero.flying {
            let key = f.id;
            mine.insert(key);
            let id = match self.own_shots.get(&key) {
                Some(x) => x.0,
                None => self.id(),
            };
            self.own_shots.insert(key, (id, f.pos));
            view.fx.bolt(id, up(f.pos, 1.1), v3(f.dir), false);
            if hero.flying.len() > 2 {
                view.fx.bolt_small(id);
            }
        }
        let over: Vec<_> = self
            .own_shots
            .keys()
            .filter(|k| !mine.contains(k))
            .copied()
            .collect();
        for k in over {
            if let Some((id, _)) = self.own_shots.remove(&k) {
                view.fx.bolt_end(id, true);
            }
        }
        let ground = c.area(m.area.area).map(|a| &a.ground);
        let many = self.bolts.len() > 2;
        for b in &mut self.bolts {
            b.pos += b.dir * (19.0 * dt);
            b.left -= 19.0 * dt;
            let wall = ground.is_some_and(|g| g.clearance(b.pos, m.open()) < 0.0);
            if wall {
                b.left = 0.0;
            }
            if b.left <= 0.0
                && let Some((home, _)) = b.back.take()
            {
                b.pos = b.pos - b.dir * (19.0 * dt);
                (b.dir, b.left) = ((home - b.pos).unit(), home.dist(b.pos));
            }
            if b.left > 0.0 {
                view.fx.bolt(b.id, up(b.pos, 1.1), v3(b.dir), false);
                if many {
                    view.fx.bolt_small(b.id);
                }
            } else {
                view.fx.bolt_end(b.id, true);
            }
        }
        self.bolts.retain(|b| b.left > 0.0);
        let _ = still;
    }

    fn sync_ground(
        &mut self,
        view: &mut View,
        c: &Content,
        hero: &Hero,
        m: &Mirror,
        dt: f32,
        still: bool,
    ) {
        let mut on = BTreeSet::new();
        for d in &m.dangers {
            let z = &d.zone;
            let p: V2 = z.pos.into();
            let (at, radius) = (f64::from(z.at), f32::from(z.radius) / 16.0);
            let lands = at + f64::from(z.windup);
            let key = (z.at, (p.x * 8.0) as i32, (p.z * 8.0) as i32);
            if m.now < at {
                continue;
            }
            on.insert(key);
            let left = ((lands - m.now) / 1000.0) as f32;
            let first = self.zones.insert(key);
            if let ZoneKind::Topple(i) = z.kind
                && first
                && self.falls.insert((i, z.at))
                && let Some(t) = c
                    .area(m.area.area)
                    .and_then(|a| a.def.topples.get(usize::from(i)))
            {
                self.hear("thing/shelf_fall", 1.0, Some(v3(t.at)));
            }
            if first && left > 0.0 {
                view.warn(crate::view::Shape::Circle(radius), v3(p), 0.0, left);
                if matches!(z.kind, ZoneKind::Hazard(_)) {
                    let area = c.area(m.area.area);
                    let of = |i: u8| area?.def.hazards.get(usize::from(i));
                    let beam = matches!(z.kind, ZoneKind::Hazard(i) if of(i).is_some_and(|h| h.key == "beam"));
                    if beam {
                        view.fx.beam(v3(p), left);
                        self.hear("thing/beam_crack", 1.0, Some(v3(p)));
                        self.lands.push((left, "thing/beam_land", v3(p)));
                    } else {
                        view.fx.fall("rock", v3(p), 6.0, left, false);
                        view.fx.dust(up(p, 5.0), 3, 0.6, 0.6, false);
                        self.hear("thing/stone_loose", 1.0, Some(v3(p)));
                        self.lands.push((left, "thing/stone_land", v3(p)));
                    }
                }
            }
            let slick = matches!(z.kind, ZoneKind::Attack { kind, attack } if attack_def(c, kind, attack)
                .and_then(|a| a.leaves.as_ref())
                .is_some_and(|l| l.slick));
            if left <= 0.0 && slick {
                // Must on the ground: it does not hurt.
                if self.wet.insert(key) {
                    let secs = (f32::from(z.life) / 1000.0 + left).max(0.3);
                    view.fx.slick(v3(p), radius, secs);
                }
                continue;
            }
            if left <= 0.0 && z.life > 0 {
                let id = 20_000
                    + (key.1.unsigned_abs() * 131 + key.2.unsigned_abs() * 7 + z.at) % 10_000;
                burn(view, id, p, radius, false, still);
                if matches!(z.kind, ZoneKind::Thing(_)) {
                    // (Spilled oil and hay: real flames, which come and go down quickly but not at once.)
                    let over = f32::from(z.life) / 1000.0 + left;
                    let k = (-left / 0.3).min(over / 0.5).clamp(0.0, 1.0);
                    view.fx.blaze(v3(p), radius * 0.6, 1.0 * k, 12, 0.4);
                }
            }
        }
        self.zones.retain(|k| on.contains(k));
        self.wet.retain(|k| on.contains(k));
        self.sync_field(view, c, hero, m, dt, still);
        self.sync_crafts(view, hero, m, still);
        self.sync_theirs(view, c, m, dt, still);
    }

    /// The sea, where there is one: how high it stands, and that it is about to turn.
    fn sync_water(&mut self, view: &mut View, c: &Content, m: &Mirror) {
        let Some(t) = m.tide(c) else {
            self.sea = None;
            return;
        };
        view.tide(t.level, m.turns(c));
        let was = self.sea.replace(Sea {
            level: t.level,
            turns: m.turns(c),
            moves: false,
        });
        let Some(was) = was else { return };
        let moves = (t.level - was.level).abs() > 1e-5;
        self.sea = Some(Sea {
            level: t.level,
            turns: m.turns(c),
            moves,
        });
        if was.turns.is_none() && m.turns(c).is_some() {
            self.hear("world/tide_warn", 1.0, None);
            let s = if t.rises {
                "The tide is about to rise"
            } else {
                "The tide is about to fall"
            };
            self.news.push((s.into(), GOLD));
        }
        if moves && !was.moves {
            let rises = t.level > was.level;
            self.hear(
                if rises {
                    "world/tide_in"
                } else {
                    "world/tide_out"
                },
                1.0,
                None,
            );
        }
    }

    /// Whoever lives here, and what each of them would say now. Notes speak, too: for whoever stands before them.
    pub fn sync_people(&mut self, view: &mut View, c: &Content, at: V2, m: &Mirror) -> Vec<Line> {
        self.sync_finds(view, c, at, m);
        self.sync_clouds(view, c, at, m);
        self.voices(c, at, m);
        Self::sync_walls(view, c, m);
        // (A candle in the gatehouse for each place of the act that lies behind us.)
        view.tables(m.behind(c, 1) as u8);
        view.mended(m.behind(c, 2) as u8);
        let mut here = m.people(c, at);
        // (Whoever is on somebody's back stands nowhere.)
        here.retain(|(p, _)| !(self.flight && p.who == "jory"));
        let gone: Vec<String> = self
            .people
            .keys()
            .filter(|w| !here.iter().any(|(p, _)| p.who == **w))
            .cloned()
            .collect();
        for w in gone {
            if let Some((id, ..)) = self.people.remove(&w) {
                view.despawn(id);
            }
        }
        let mut lines = Vec::new();
        for (p, say) in here {
            let id = match self.people.get(&p.who) {
                // (The same one at another place: they are there, nobody sees them walk.)
                Some((id, was, _)) if *was == p.at => Some(*id),
                other => {
                    if let Some((id, ..)) = other {
                        view.despawn(*id);
                    }
                    // (Somebody without a figure of their own is a hooded traveller.)
                    // (The novices at home are the ones that were freed.)
                    let kind = Kind::by_name(&p.who).unwrap_or(Kind::Warden(Outfit::plain(3)));
                    let id = view.spawn(kind, v3(p.at), p.yaw.to_radians());
                    self.people
                        .insert(p.who.clone(), (id, p.at, p.yaw.to_radians()));
                    Some(id)
                }
            };
            // (Aunt Haw sits in her tree as long as she asks for help; the scarecrow has got a hat.)
            let posed = match p.who.as_str() {
                "villager_a" => say.is_some_and(|s| s.text == "act2/aunt_up"),
                "scarecrow" => m.all_done(c, &["hat".to_owned()]),
                // (They hold out their hands until somebody has been at their door.)
                "hungry_1" | "hungry_2" | "hungry_3" | "hungry_4" => {
                    let house = p.who.replace("hungry", "rowanfall/house");
                    !m.all_done(c, &[house])
                }
                "nine_rooks" => m.all_done(c, &["rookery/nine_rooks=2".to_owned()]),
                _ => false,
            };
            if let Some(f) = id.and_then(|i| view.figure_mut(i)) {
                f.posed = posed;
            }
            let said = say.and_then(|s| Some((s, c.said(&s.text)?)));
            if let (Some(_), Some((s, said))) = (id, said) {
                lines.push(Line {
                    who: p.who.clone(),
                    at: p.at,
                    key: s.text.clone(),
                    name: said.who.clone(),
                    text: said.text.clone(),
                    hint: c.words(&s.hint).to_owned(),
                    does: p.does.clone(),
                });
            }
        }
        let finds = c.area(m.area.area).map_or(&[][..], |a| &a.def.finds);
        for f in finds.iter().filter(|f| f.at.dist(at) < 8.0) {
            if let Some(said) = c.said(&f.text) {
                lines.push(Line {
                    who: f.text.clone(),
                    at: f.at,
                    key: f.text.clone(),
                    name: said.who.clone(),
                    text: said.text.clone(),
                    hint: String::new(),
                    does: String::new(),
                });
            }
        }
        lines
    }

    /// Chests, pots, gold, shrines and notes. Only those nearby are there at all: a map may have a hundred.
    fn sync_finds(&mut self, view: &mut View, c: &Content, at: V2, m: &Mirror) {
        const SEEN: f32 = 24.0;
        let finds = c.area(m.area.area).map_or(&[][..], |a| &a.def.finds);
        for (i, f) in finds.iter().enumerate() {
            let done = m.found.contains(&(i as u8));
            let far = f.at.dist(at);
            let is = self.finds.get(&i).map(|x| x.0);
            let keep = far < SEEN + if is.is_some() { 4.0 } else { 0.0 };
            if is == Some(done) && keep || is.is_none() && !keep {
                continue;
            }
            for mut old in self.finds.remove(&i).into_iter().flat_map(|x| x.1) {
                old.queue_free();
            }
            if !keep {
                continue;
            }
            let yaw = (i as f32 * 2.4).sin() * 0.5;
            let names: &[&[&str]] = match (f.kind, done) {
                (FindKind::Chest, false) => &[&["find_chest", "coffin"]],
                (FindKind::Chest, true) => &[&["find_chest_open", "coffin_open"]],
                (FindKind::Pot, false) => &[&["find_pot", "cask"]],
                (FindKind::Gold, false) => &[&["find_gold", "offering"]],
                (FindKind::Pot | FindKind::Gold, true) => &[],
                (FindKind::Shrine, false) => &[&["wayside_shrine", "shrine"]],
                (FindKind::Shrine, true) => &[&["wayside_shrine", "shrine"], &["shrine_flames"]],
                (FindKind::Note, _) => &[&["find_note", "milestone"]],
            };
            let there = names.iter().filter_map(|n| view.prop(n, v3(f.at), yaw));
            self.finds.insert(i, (done, there.collect()));
            // It happened just now, before our eyes.
            if done && is == Some(false) {
                let p = up(f.at, 0.5);
                let gold = view.assets.ramp.gold;
                match f.kind {
                    FindKind::Chest => {
                        view.fx.twinkle(p, 16, 0.6, gold);
                        self.hear("world/chest", 1.0, Some(p));
                    }
                    FindKind::Pot => {
                        view.fx.toss("rock", p, 6, 2.5, 3.0);
                        self.hear("thing/pot_break", 1.0, Some(p));
                    }
                    FindKind::Gold => view.fx.twinkle(p, 8, 0.4, gold),
                    FindKind::Shrine => {
                        view.fx.twinkle(up(f.at, 1.2), 24, 1.0, gold);
                        self.hear("world/shrine_light", 1.0, Some(p));
                        self.news
                            .push(("You feel stronger for a while".into(), GREEN));
                    }
                    FindKind::Note => {}
                }
            }
        }
        // The shrines on the road, once they burn.
        let area = c.area(m.area.area);
        let events = area.map_or(&[][..], |a| &a.def.events);
        for (i, e) in events.iter().enumerate() {
            let on = m.events.get(i).map(|x| x.0) == Some(EventState::Done);
            let props = area.map_or(&[][..], |a| &a.def.props);
            let Some(p) = e.points.first().filter(|_| on) else {
                continue;
            };
            let shrines = props.iter().filter(|s| s.mesh == "wayside_shrine");
            let Some(s) = shrines
                .filter(|s| s.at.dist(*p) < 4.0)
                .min_by(|a, b| a.at.dist(*p).total_cmp(&b.at.dist(*p)))
            else {
                continue;
            };
            // (Numbers beyond those of the finds.)
            let (key, near) = (1000 + i, s.at.dist(at) < SEEN + 4.0);
            if near && !self.finds.contains_key(&key) {
                let flames = view.prop(&["shrine_flames"], v3(s.at), s.yaw.to_radians());
                self.finds.insert(key, (true, flames.into_iter().collect()));
            } else if !near {
                for mut old in self.finds.remove(&key).into_iter().flat_map(|x| x.1) {
                    old.queue_free();
                }
            }
            if near {
                view.fx.steady.push((up(s.at, 1.2), 4.5, 1.3, Hue::Candle));
            }
        }
        let alive = |x: (&usize, &(bool, Vec<Gd<MeshInstance3D>>))| (*x.0, x.1.0);
        for (i, done) in self.finds.iter().map(alive) {
            let Some(f) = finds.get(i) else { continue };
            if done && f.kind == FindKind::Shrine {
                view.fx.steady.push((up(f.at, 1.2), 3.0, 1.0, Hue::Candle));
            } else if !done && f.kind == FindKind::Gold {
                view.fx.steady.push((up(f.at, 0.4), 0.8, 0.5, Hue::Candle));
            }
        }
    }

    /// Whoever talks moves their hands.
    pub fn gestures(&self, view: &mut View, talks: Option<&str>) {
        for (who, (id, _, yaw)) in &self.people {
            if let Some(x) = view.figure_mut(*id) {
                x.talking = talks == Some(who.as_str());
                // (And turns to us, the shorter way round; not in a tree.)
                let to = if x.talking && !x.posed { 0.25 } else { *yaw };
                let off = (to - x.pose.yaw + PI).rem_euclid(TAU) - PI;
                x.pose.yaw += off * 0.12;
            }
        }
    }

    /// Walls that stand, fall or lie: all of them, every frame.
    fn sync_walls(view: &mut View, c: &Content, m: &Mirror) {
        let area = c.area(m.area.area);
        let walls = area.map_or(&[][..], |a| &a.def.topples);
        // (Their bits come after those of the gates and the roots.)
        let first = area.map_or(0, |a| a.def.gates.len() + a.def.roots.len());
        let state = |i: usize| {
            // The first part of it that comes down.
            let falls = m
                .dangers
                .iter()
                .filter(|d| d.zone.kind == ZoneKind::Topple(i as u8));
            let lands = falls.map(|d| f64::from(d.zone.at) + f64::from(d.zone.windup));
            if let Some(at) = lands.min_by(f64::total_cmp) {
                let left = ((at - m.now) / 1000.0) as f32;
                return State::Falls { left };
            }
            if m.area.open >> (first + i) & 1 == 1 {
                State::Stands
            } else {
                State::Lies
            }
        };
        let all: Vec<_> = walls
            .iter()
            .enumerate()
            .map(|(i, t)| Wall {
                at: v3(t.at),
                turn: t.turn,
                many: usize::from(t.many),
                state: state(i),
            })
            .collect();
        view.walls(&all);
    }

    fn voices(&mut self, c: &Content, at: V2, m: &Mirror) {
        // Voices and the censer: by how near the nearest of them is.
        let near = |f: &knell_sim::FoeView| (1.0 - f.pos.dist(at) / 16.0).clamp(0.0, 1.0);
        self.notes = [0.0; 3];
        (self.censer, self.apples) = (0.0, 0.0);
        for f in m.foes.values() {
            let key = c.foe(f.snap.kind).map_or("", |d| d.key.as_str());
            let up = !matches!(
                f.snap.act,
                Does::Idle | Does::Hidden | Does::Rise | Does::Stagger
            );
            if key == "chorister" && up {
                let n = &mut self.notes[usize::from(f.snap.id.0) % 3];
                *n = n.max(near(f));
            } else if key == "thurifer" && m.orbit(c, f).is_some() {
                self.censer = self.censer.max(near(f));
            } else if key == "windfall" && f.snap.act == Does::Move {
                self.apples = self.apples.max(near(f));
            }
        }
    }

    /// Smoke and swarms that drift, with the edge of where they hurt.
    fn sync_clouds(&mut self, view: &mut View, all: &Content, me: V2, m: &Mirror) {
        self.wasps = 0.0;
        let of = |c: &knell_sim::Cloud| all.foe(c.kind).is_some_and(|f| f.key == "windfall");
        let swarms = m
            .clouds
            .iter()
            .filter(|c| of(c))
            .map(|c| (u32::from(c.id), v3(c.pos(m.now))));
        let swarms: Vec<(u32, Vector3)> = swarms.collect();
        for (id, at) in &swarms {
            if !self.swarms.iter().any(|s| s.0 == *id) {
                self.hear("windfall/wasps_out", 1.0, Some(*at));
            }
        }
        for (id, at) in std::mem::replace(&mut self.swarms, swarms.clone()) {
            if !swarms.iter().any(|s| s.0 == id) {
                self.hear("windfall/wasps_gone", 1.0, Some(at));
            }
        }
        for c in &m.clouds {
            let wasps = all.foe(c.kind).is_some_and(|f| f.key == "windfall");
            let at = c.pos(m.now);
            let hurts = m.now >= f64::from(c.stunned);
            let ramp = if hurts {
                view.assets.ramp.ember
            } else {
                view.assets.ramp.dust
            };
            view.fx
                .wave(64_000 + u32::from(c.id), v3(at), c.radius, 0.10, ramp);
            if wasps {
                let mood = if hurts { 1 } else { 2 };
                self.wasps = self.wasps.max(1.0 - at.dist(me) / 16.0);
                if hurts && at.dist(me) < c.radius {
                    self.hear("windfall/sting", 1.0, None);
                }
                view.fx.swarm(u32::from(c.id), v3(at), c.radius, 40, mood);
            } else {
                view.fx.dust(up(at, 0.4), 2, c.radius * 0.6, 0.3, true);
            }
        }
    }

    /// Something that is carried, or somebody who is led: the thing itself, and where to.
    fn sync_errand(
        &mut self,
        view: &mut View,
        (i, e): (usize, &knell_sim::EventDef),
        hero: &Hero,
        m: &Mirror,
        runs: bool,
    ) {
        let id = 62_500 + i as u32;
        let to = e.carry.map(|d| d.to).or(e.lead.as_ref().map(|d| d.to));
        let near = |p: V2| (1.0 - p.dist(hero.pos) / 20.0).clamp(0.0, 1.0);
        if let Some(x) = m.errands.get(&(i as u8)).filter(|_| runs)
            && e.lead.as_ref().is_some_and(|l| l.ahead)
        {
            self.lantern = near(x.at);
        }
        let gold = view.assets.ramp.gold;
        if let Some(to) = to.filter(|t| runs && t.dist(hero.pos) < 24.0) {
            view.fx.wave(id, v3(to), 1.6, 0.12, gold);
            view.fx.steady.push((up(to, 0.8), 2.6, 1.2, Hue::Candle));
        }
        let Some(carry) = &e.carry else { return };
        let errand = m.errands.get(&(i as u8)).filter(|_| runs);
        let by = errand.and_then(|x| x.by);
        // (Before the breast of whoever has it, or on the ground.)
        let at = match by {
            Some(p) if p == m.me => up(hero.pos, 1.0),
            Some(p) => m
                .friends
                .get(&p)
                .map_or(v3(e.points[0]), |f| up(f.pos, 1.0)),
            None => up(errand.map_or(e.points[0], |x| x.at), 0.1),
        };
        let key = 2000 + i;
        let names: &[&str] = match e.key.as_str() {
            "iron" => &["find_iron", "kettle"],
            "dog" => &["find_bone", "bone"],
            "needle" => &["needle"],
            "hat" => &["hat"],
            "flour" => &["flour_sack"],
            _ => &["find_note"],
        };
        let make = || (false, view.prop(names, at, 0.4).into_iter().collect());
        for t in &mut self.finds.entry(key).or_insert_with(make).1 {
            t.set_position(at);
        }
        if carry.secs <= 0.0 {
            let held = by.is_some();
            if self.hands.insert(i, held).unwrap_or(false) != held && held {
                self.hear("thing/take", 1.0, Some(at));
            }
        }
        if carry.secs > 0.0 {
            // It glows, and less and less.
            let left = errand.map_or(1.0, |x| (x.left / carry.secs).clamp(0.0, 1.0));
            if let Some(x) = errand {
                self.glowing = near(x.at) * left;
            }
            // Taken, or cold again and back where it was.
            let held = by.is_some();
            if self.hands.insert(i, held).unwrap_or(held) != held {
                let s = if held {
                    "step/iron_take"
                } else {
                    "step/iron_cold"
                };
                self.hear(s, 1.0, Some(at));
            }
            view.fx
                .steady
                .push((at, 1.0 + 2.0 * left, 0.4 + 1.6 * left, Hue::Candle));
        }
    }

    /// Somebody hangs on the back of whoever was nearest, and a wall of fire comes after all of them.
    fn sync_flight(
        &mut self,
        view: &mut View,
        (i, e): (usize, &knell_sim::EventDef),
        m: &Mirror,
        runs: bool,
        dt: f32,
    ) {
        if e.outrun.is_none() {
            return;
        }
        let errand = m.errands.get(&(i as u8)).filter(|_| runs);
        self.flight = errand.is_some();
        let Some(x) = errand else {
            if let Some(id) = self.rider.take() {
                view.despawn(id);
            }
            self.front = None;
            return;
        };
        let by = x.by.and_then(|p| {
            let other = self.friends.get(&p).map(|f| f.id);
            if p == m.me { self.me } else { other }
        });
        if e.outrun.is_some_and(|o| o.load) {
            let id = *self
                .rider
                .get_or_insert_with(|| view.spawn(Kind::Jory, v3(x.at), 0.0));
            if let Some(f) = view.figure_mut(id) {
                f.rides = by;
            }
        }
        // (It stands still at first; then it goes where it has gone.)
        let was = self.front.unwrap_or(x.at);
        let way = x.at - was;
        if way.len() > 0.02 || self.front.is_none() {
            self.front = Some(x.at);
        }
        if way.len() > 1.0 {
            self.hear("world/fire_wall_surge", 1.0, Some(v3(x.at)));
        }
        let to = e.outrun.map_or(x.at, |o| o.to);
        let dir = if way.len() > 0.02 { way } else { to - x.at };
        view.fx.fire_front(v3(x.at), v3(dir.unit()), 3.0, dt);
        self.blaze = self.blaze.max(8.0);
    }

    /// Things that stand for how far a task is: the posts for the harrow, the cup it has left, and what is on the three
    /// tables of the high court while they are laid.
    fn sync_marks(&mut self, view: &mut View, c: &Content, m: &Mirror) {
        let events = c.area(m.area.area).map_or(&[][..], |a| &a.def.events);
        for (i, e) in events.iter().enumerate() {
            let kinds: [&[&str]; 2] = match e.key.as_str() {
                "posts" => [&["harrow_post"], &["harrow_post_in"]],
                "cup" => [&["second_cup"], &[]],
                "trestles" => [&[], &["trestle_laid"]],
                _ => continue,
            };
            let (state, full) = m
                .events
                .get(i)
                .map_or((EventState::Waiting, &[][..]), |x| (x.0, &x.1[..]));
            let over = state == EventState::Done || m.all_done(c, std::slice::from_ref(&e.key));
            for (k, p) in e.points.iter().enumerate() {
                // (A table stays laid until it is dry again, a post is either in the ground or not.)
                let table = e.key == "trestles";
                let least = if table { 0.02 } else { 1.0 };
                let done = over || full.get(k).is_some_and(|x| *x >= least);
                // (The cup lies there from the end of the fight on.)
                let there = e.key != "cup" || m.ready(c, i) || over;
                let names = kinds[usize::from(done)];
                let key = 3000 + i * 8 + k;
                if self.finds.get(&key).is_some_and(|x| x.0 == done) || !there {
                    continue;
                }
                for mut old in self.finds.remove(&key).into_iter().flat_map(|x| x.1) {
                    old.queue_free();
                }
                // (What is laid lies on the table nearest to where one pours.)
                let tables = c.area(m.area.area).map_or(&[][..], |a| &a.def.props);
                let tables = tables.iter().filter(|t| table && t.mesh == "trestle");
                let on = tables.min_by(|a, b| a.at.dist(*p).total_cmp(&b.at.dist(*p)));
                let (at, yaw) = on.map_or((*p, 0.3), |t| (t.at, t.yaw.to_radians()));
                let new = (!names.is_empty()).then(|| view.prop(names, v3(at), yaw));
                let new = new.flatten().into_iter().collect();
                self.finds.insert(key, (done, new));
            }
        }
    }

    /// The figure of somebody who talks.
    pub fn place_of(&self, who: &str) -> Option<V2> {
        self.people.get(who).map(|p| p.1)
    }

    pub fn person(&self, who: &str) -> Option<Id> {
        self.people.get(who).map(|p| p.0)
    }

    /// Things to do that are no fight: rings at their places, how far they are, and a line about them for whoever is near.
    fn sync_events(&mut self, view: &mut View, c: &Content, hero: &Hero, m: &Mirror, dt: f32) {
        (self.glowing, self.lantern, self.mill) = (0.0, 0.0, 0.0);
        self.sync_marks(view, c, m);
        self.task = errands::task(c, m, m.me, hero.pos).map(|t| {
            let text = match t.left {
                Some(s) => format!("{}. {} left", t.text, errands::clock(s)),
                None => t.text,
            };
            (t.name, text, t.part)
        });
        let Some(area) = c.area(m.area.area) else {
            return;
        };
        let mut now = Vec::new();
        for (i, e) in area.def.events.iter().enumerate() {
            let state = m.events.get(i).map_or(EventState::Waiting, |x| x.0);
            let was = self.tasks.get(i).copied().unwrap_or(state);
            now.push(state);
            if was != state {
                let (s, line) = match state {
                    // (What there is to do stands at the top.)
                    EventState::Running => ("event/begin", String::new()),
                    EventState::Done => ("event/done", format!("{}: done", c.words(&e.name))),
                    EventState::Waiting => (
                        "event/lost",
                        format!("{}: you ran out of time", c.words(&e.name)),
                    ),
                };
                // (The dry cup answers for itself.)
                let dry_cup = e.key == "dry_cup" && state == EventState::Done;
                // (The shrines are three notes of one chord, in the order in which they are lit.)
                let lit = |i: &usize| {
                    let d = &area.def.events[*i];
                    let on = m.events.get(*i).map(|x| x.0) == Some(EventState::Done);
                    d.key.starts_with("shrine_") && on
                };
                let nth = (0..area.def.events.len()).filter(lit).count();
                // (The last place of a task is done in the same moment as the task, and is heard as well.)
                let last = sounds::of_point(&e.key, e.points.len());
                let last = last.filter(|_| state == EventState::Done);
                if let Some(s) = last {
                    self.hear(s, 1.0, None);
                }
                let s = if e.key.starts_with("shrine_") && state == EventState::Done {
                    ["step/shrine_1", "step/shrine_2", "step/shrine_3"][nth.clamp(1, 3) - 1]
                } else if dry_cup {
                    "event/dry_feast"
                } else if e.key == "dry_cup" && state == EventState::Waiting {
                    "event/dry_silent"
                } else if e.key == "trestles" && state == EventState::Waiting {
                    "step/trestles_lost"
                } else if e.lead.as_ref().is_some_and(|l| l.ahead) && state == EventState::Done {
                    "step/lantern_out"
                } else if e.lead.is_some() && state == EventState::Running {
                    "step/freed"
                } else if e.key.starts_with("house_") && state == EventState::Done {
                    "step/bread"
                } else if e.key == "bar" && state == EventState::Done {
                    "thing/field_gate"
                } else if e.key == "grind" && state != EventState::Running {
                    "thing/mill_stop"
                } else if e.key.starts_with("cow_") && state == EventState::Done {
                    "step/cow_home"
                } else if e.key == "needle" && state == EventState::Done {
                    // (She has what she wanted, and climbs down.)
                    self.hear("thing/put", 1.0, None);
                    "people/tree_down"
                } else if e.key == "cup" && state == EventState::Done {
                    "step/cup_2"
                } else if e.key != "dog"
                    && e.carry.is_some_and(|x| x.secs <= 0.0)
                    && state == EventState::Done
                {
                    "thing/put"
                } else if e.key == "dog" && state == EventState::Done {
                    "dog/eat"
                } else if e.story && state == EventState::Done {
                    if e.side {
                        "ui/side_done"
                    } else {
                        "ui/step_done"
                    }
                } else {
                    s
                };
                self.hear(s, 1.0, None);
                if !line.is_empty() {
                    self.news.push((line, GOLD));
                }
            }
            if state == EventState::Done || !m.ready(c, i) {
                for mut t in self.finds.remove(&(2000 + i)).into_iter().flat_map(|f| f.1) {
                    t.queue_free();
                }
                continue;
            }
            let full = m.events.get(i).map_or(&[][..], |x| &x.1);
            let n = full.iter().filter(|p| **p >= 0.99).count();
            let before = self.filled.insert(i, n).unwrap_or(n);
            // (The dry cup answers each Pouring: a dead blow, half a note, and at last all of it.)
            if e.key == "dry_cup" {
                let part = full.first().copied().unwrap_or(0.0);
                let was = std::mem::replace(&mut self.answer, part);
                if part > was + 0.2 {
                    let n = ((part * 3.0).round() as usize).clamp(1, 3);
                    self.hear(format!("event/dry_answer_{n}"), 1.0, None);
                }
            }
            if n > before
                && let Some(s) = sounds::of_point(&e.key, n)
            {
                self.hear(s, 1.0, None);
            }
            for (k, p) in e
                .points
                .iter()
                .enumerate()
                .filter(|(_, p)| p.dist(hero.pos) < 20.0)
            {
                let part = full.get(k).copied().unwrap_or(0.0);
                let id = 62_000 + (i * 16 + k) as u32;
                let gold = view.assets.ramp.gold;
                view.fx.wave(id, v3(*p), e.radius, 0.10, gold);
                if part > 0.02 {
                    view.fx.wave(id + 1000, v3(*p), e.radius * part, 0.16, gold);
                }
                view.fx
                    .steady
                    .push((up(*p, 0.8), e.radius + 0.6, 0.8 + part, Hue::Candle));
            }
            let runs = state == EventState::Running;
            self.sync_errand(view, (i, e), hero, m, runs);
            self.sync_flight(view, (i, e), m, runs, dt);
            if e.key == "grind" && runs {
                let far = e.points.first().map_or(99.0, |p| p.dist(hero.pos));
                self.mill = (1.0 - far / 40.0).max(0.2);
            }
            // The dry cup stirs while it waits for its answer.
            if e.key == "dry_cup" && state == EventState::Running {
                self.strain -= dt;
                if self.strain < 0.0 {
                    self.strain = view.fx.rng.range(6.0, 10.0);
                    self.hear("event/dry_strain", 1.0, e.points.first().map(|p| v3(*p)));
                }
            }
        }
        self.tasks = now;
    }

    /// Burning stubble, torn ground, wind, and the stones one can travel from.
    fn sync_field(
        &mut self,
        view: &mut View,
        c: &Content,
        hero: &Hero,
        m: &Mirror,
        dt: f32,
        still: bool,
    ) {
        let Some(area) = c.area(m.area.area) else {
            return;
        };
        let near = |p: V2| (p.x - hero.pos.x).abs() < 14.0 && (p.z - hero.pos.z).abs() < 13.5;
        // (The fires of the waystones flicker.)
        let tick = if still {
            0.0
        } else {
            (view.time * 12.0).floor()
        };
        let before = std::mem::take(&mut self.blaze);
        for (cell, at) in &m.fires {
            let since = ((m.now - f64::from(*at)) / 1000.0) as f32;
            if !(0.0..knell_sim::BURNS).contains(&since) {
                continue;
            }
            let p = area.stubble.at(*cell);
            self.blaze += if near(p) { 1.0 } else { 0.0 };
            if self.burnt.get(cell).is_none_or(|b| b.1 != *at) {
                let id = view.fx.burn(v3(p), 0.5, knell_sim::BURNS - since);
                if let Some(old) = self.burnt.insert(*cell, (id, *at)) {
                    view.fx.mend(old.0);
                }
            }
        }
        self.burnt.retain(|_, (id, at)| {
            let bare = m.now < f64::from(*at) + f64::from(knell_sim::BARE) * 1000.0;
            if !bare {
                view.fx.regrow(*id);
            }
            bare
        });
        if before == 0.0 && self.blaze > 0.0 {
            self.hear("world/fire_start", 1.0, None);
        }
        if before > 0.0 && self.blaze == 0.0 {
            self.hear("world/fire_out", 1.0, None);
        }
        self.wind = (self.wind - dt * 1.5).max(0.0);
        let there = |f: &(V2, V2, u32)| m.furrows.iter().any(|x| x.from == f.0 && x.to == f.1);
        self.furrows.retain(|f| {
            let stays = there(f);
            if !stays {
                view.fx.mend(f.2);
            }
            stays
        });
        for f in &m.furrows {
            if !self.furrows.iter().any(|x| x.0 == f.from && x.1 == f.to) {
                let glows = if self.burning_boss { 4.0 } else { 0.0 };
                let (a, b) = (v3(f.from), v3(f.to));
                let id = view.fx.furrow(a, b, f.width / 2.0, 0.9, glows);
                self.furrows.push((f.from, f.to, id));
            }
        }
        if let Some((g, h)) = m
            .gust
            .and_then(|g| Some((g, area.def.hazards.get(usize::from(g.hazard))?)))
            && let Some(blow) = &h.gust
        {
            let since = ((m.now - f64::from(g.at)) / 1000.0) as f32 - h.windup;
            if since < blow.secs {
                let strong = since >= 0.0;
                if strong && self.wind < 1.0 {
                    self.hear("world/gust", 1.0, None);
                }
                self.wind = if strong { 1.0 } else { 0.0 };
                if self.gust != Some(g.at) {
                    self.gust = Some(g.at);
                    let before = (-since).max(0.05);
                    view.fx.gust(v3(g.dir), before, blow.secs);
                    self.news
                        .push(("Strong wind is coming: take cover".into(), GOLD));
                    self.hear("world/gust_warn", 1.0, None);
                }
            }
        }
        for (i, w) in area
            .def
            .waypoints
            .iter()
            .enumerate()
            .filter(|(_, w)| near(w.at))
        {
            let open = m.area.ways >> i & 1 == 1;
            let ramp = &view.assets.ramp;
            let ramp = if open { ramp.soul } else { ramp.dust };
            view.fx.wave(60_000 + i as u32, v3(w.at), 1.15, 0.10, ramp);
            if open {
                view.fx.steady.push((up(w.at, 0.7), 2.2, 1.5, Hue::Soul));
                let soul = view.assets.ramp.soul;
                for k in 0..4 {
                    let q = w.at + V2::from_angle(k as f32 * 1.571 + 0.785) * 1.1;
                    let h = 9.0 + 3.0 * (tick * 0.7 + k as f32).sin();
                    view.fx.flame(v3(q), h, 2.4, k as f32 * 0.3, soul, 0.4);
                }
            }
        }
        let new = m.area.ways & !self.ways.unwrap_or(m.area.ways);
        if new != 0 {
            self.news
                .push(("Waystone found. You can travel back here".into(), GREEN));
            self.hear("world/waypoint", 1.0, None);
        }
        self.ways = Some(m.area.ways);
    }

    fn sync_friends(&mut self, view: &mut View, c: &Content, m: &Mirror, dt: f32) {
        let here = |p: &PlayerId| m.friends.get(p).is_some_and(|f| f.state.is_some());
        let gone: Vec<PlayerId> = self.friends.keys().filter(|p| !here(p)).copied().collect();
        for p in gone {
            if let Some(f) = self.friends.remove(&p) {
                if let Some(x) = view.figure(f.id) {
                    let at = x.center();
                    view.fx.twinkle(at, 12, 0.6, view.assets.ramp.gold);
                }
                view.despawn(f.id);
            }
        }
        for (key, f) in &m.friends {
            let Some(s) = &f.state else { continue };
            let look = Outfit::unpack(&f.info.sheet.look);
            if let Some(x) = self.friends.get_mut(key).filter(|x| x.look != look) {
                x.look = look;
                view.dress(x.id, look);
            }
            if !self.friends.contains_key(key) {
                let id = view.spawn(Kind::Warden(look), v3(f.pos), yaw(f.face));
                view.fx
                    .twinkle(up(f.pos, 1.0), 14, 0.7, view.assets.ramp.gold);
                let act = HeroAct::Idle;
                self.friends.insert(
                    *key,
                    Person {
                        id,
                        act,
                        since: 0,
                        pace: None,
                        look,
                    },
                );
            }
            let Some(x) = self.friends.get_mut(key) else {
                continue;
            };
            view.place(x.id, v3(f.pos), yaw(f.face));
            let act = if f.info.downed {
                HeroAct::Downed
            } else {
                s.act
            };
            let again = act == x.act && s.since < x.since;
            if act != x.act || again && act != HeroAct::Downed {
                let id = act.skill_id().and_then(|id| c.hero.skill(id));
                let skill = id.map(|d| d.with(s.way));
                match poses::of_hero(&c.hero, act, skill) {
                    Some((a, lands, after)) => {
                        view.act(x.id, a, moves::get(a).contact.max(0.05) / lands);
                        x.pace = Some((lands, after, 0.0));
                    }
                    None => {
                        if act == HeroAct::Run || x.act == HeroAct::Help {
                            view.settle(x.id);
                        }
                        x.pace = None;
                    }
                }
            }
            (x.act, x.since) = (act, s.since);
            if f.info.downed {
                // Who lies there: a ring in the colour of the cloak, and a light on them.
                let r = &view.assets.ramp;
                let ramp = [r.red, r.gold, r.ice, r.bone][usize::from(look.cloak & 3)];
                view.fx
                    .wave(61_000 + u32::from(key.0), v3(f.pos), 1.05, 0.14, ramp);
                view.fx.steady.push((up(f.pos, 1.0), 2.0, 1.4, Hue::White));
            }
            if act == HeroAct::Help && view.figure(x.id).is_some_and(|f| f.act.is_none()) {
                view.act(x.id, Act::Kneel, 1.0);
            }
            if let Some((lands, after, t)) = &mut x.pace {
                *t += dt;
                keep(view, x.id, *lands - *t, *after);
            }
        }
    }

    /// The camera leads a little: to where one runs, aims, and to where the fight is.
    fn look_at(&mut self, view: &mut View, c: &Content, hero: &Hero, m: &Mirror, dt: f32) {
        let mut want = v3(hero.vel) * 0.16 + v3((hero.aim - hero.pos).at_most(6.0)) * 0.09;
        let near = m
            .foes
            .values()
            .filter(|f| f.can_be_hit() && f.pos.dist(hero.pos) < 9.0);
        let (n, sum) = near.fold((0.0, Vector3::ZERO), |(n, s), f| {
            let boss = c.foe(f.snap.kind).is_some_and(knell_sim::FoeDef::is_boss);
            let w = if boss { 4.0 } else { 1.0 };
            (n + w, s + v3(f.pos - hero.pos) * w)
        });
        if n > 0.0 {
            want += sum / n * 0.22;
        }
        // While he gets up, one sees both.
        if self.card.is_some()
            && let Some(f) = m.area.boss.and_then(|b| m.foes.get(&b.enemy))
        {
            self.lead = self
                .lead
                .lerp(v3(f.pos - hero.pos) * 0.55, 1.0 - (-3.5 * dt).exp());
            return view.frame(v3(hero.pos) + self.lead);
        }
        // Never so far that the hero is near the edge.
        want = Vector3::new(want.x.clamp(-2.6, 2.6), 0.0, want.z.clamp(-2.2, 2.2));
        self.lead = self.lead.lerp(want, 1.0 - (-3.5 * dt).exp());
        view.frame(v3(hero.pos) + self.lead);
    }

    // ---- For the gauges ------------------------------------------------------------------------

    pub(super) fn friends_figure(&self, p: PlayerId) -> Option<Id> {
        self.friends.get(&p).map(|f| f.id)
    }

    /// The figure and state of an enemy, for its name plate.
    pub fn figure_of(&self, e: EnemyId) -> Option<Id> {
        self.foes.get(&e).map(|b| b.id)
    }

    pub fn labels(&self, c: &Content, m: &Mirror) -> Vec<Label> {
        let mut all = Vec::new();
        for (key, f) in &m.friends {
            if !self.friends.contains_key(key) {
                continue;
            }
            let color = CLOAKS[usize::from(f.info.sheet.look[0] & 3)];
            let lifting = m.lifts.get(key).copied().filter(|part| *part > 0.0);
            all.push(Label {
                at: up(f.pos, if f.info.downed { 1.2 } else { 2.35 }),
                text: f.info.sheet.name.to_string(),
                color,
                bar: lifting,
                plate: false,
            });
        }
        for (key, b) in self.foes.iter().filter(|b| b.1.elite) {
            if let (Some(f), Some(d)) = (m.foes.get(key), c.foe(b.kind)) {
                all.push(Label {
                    at: up(f.pos, 2.5),
                    text: format!("Sworn {}", d.name),
                    color: GOLD,
                    bar: Some(f32::from(f.snap.hp) / 255.0),
                    plate: false,
                });
            }
        }
        for p in &self.pings {
            let who = m.friends.get(&p.by).map(|f| f.info.sheet.name.to_string());
            all.push(Label {
                at: up(p.at, 0.6 + 0.12 * (p.left * 5.0).sin()),
                text: who.unwrap_or_else(|| "Here".into()),
                color: GOLD,
                bar: None,
                plate: true,
            });
        }
        all
    }

    pub fn mates(m: &Mirror) -> Vec<Mate> {
        let of = |f: &knell_sim::Friend| {
            let s = f.state;
            Mate {
                name: f.info.sheet.name.to_string(),
                level: f.info.sheet.level,
                cloak: f.info.sheet.look[0] & 3,
                health: s.map_or(0.0, |s| f32::from(s.hp) / f32::from(s.hp_max.max(1))),
                down: f.info.downed,
                away: s.is_none(),
                bowl: s.is_some_and(|s| s.bowl >= 100),
            }
        };
        m.friends.values().map(of).collect()
    }

    pub fn arrows(&self, m: &Mirror) -> Vec<(Vector3, u32, String)> {
        let friends = m.friends.values().filter(|f| f.state.is_some());
        let mut all: Vec<_> = friends
            .map(|f| {
                let color = CLOAKS[usize::from(f.info.sheet.look[0] & 3)];
                let color = if f.info.downed { HOT } else { color };
                (up(f.pos, 1.0), color, f.info.sheet.name.to_string())
            })
            .collect();
        all.extend(
            self.pings
                .iter()
                .map(|p| (up(p.at, 0.5), GOLD, "!".to_string())),
        );
        all
    }
}

/// A handful out of the bowl, or the whole Pouring once more (Second Helping), by how far it goes.
fn splash(radius: f32) -> &'static str {
    if radius > 5.0 {
        "bowl/again"
    } else {
        "bowl/splash"
    }
}

/// Keeps an action in time: it lands in `left` seconds, and what follows takes `after`.
/// What the warden wears, as others see it.
pub fn outfit(hero: &Hero) -> Outfit {
    let save = &hero.save;
    Outfit::of(&hero.content().loot, save.sheet.look[0], &save.worn)
}

fn keep(view: &mut View, id: Id, left: f32, after: f32) {
    let Some((act, _, _)) = view.figure(id).and_then(|f| f.act) else {
        return;
    };
    let m = moves::get(act);
    let rest = if m.len > 100.0 {
        1.0
    } else {
        (m.len - m.contact) / after.max(0.15)
    };
    view.pace(id, left, rest.clamp(0.5, 3.0));
}

/// Ground that burns: a hatched patch with small flames and a light of its own.
pub(super) fn burn(view: &mut View, id: u32, p: V2, r: f32, ours: bool, still: bool) {
    let ramps = &view.assets.ramp;
    let (edge, ramp) = if ours {
        (ramps.soul, ramps.soul)
    } else {
        (ramps.ember, ramps.fire)
    };
    // (Ours is a ring with a few flames: whatever happens inside is to be seen.)
    view.fx
        .wave(id, v3(p), r, if ours { 0.12 } else { r }, edge);
    let tick = if still {
        0.0
    } else {
        (view.time * 12.0).floor()
    };
    for i in 0..11 {
        let k = i as f32;
        let a = k * TAU * 0.381_966;
        let out = if ours {
            0.95
        } else {
            ((k + 0.5) / 11.0).sqrt() * 0.92
        };
        let q = p + V2::from_angle(a) * (r * out);
        let h = if ours { 7.0 } else { 11.0 } + 5.0 * (tick * 0.8 + k * 1.7).sin();
        view.fx.flame(v3(q), h, 3.0, k * 0.37, ramp, 0.3);
    }
    let hue = if ours { Hue::Soul } else { Hue::Candle };
    let strong = if ours { 0.9 } else { 1.9 };
    view.fx.steady.push((up(p, 0.7), r + 1.2, strong, hue));
}

/// How a thing shines on the floor.
pub fn tier(i: &Item) -> u8 {
    match i.rarity {
        0 | 1 => 0,
        2 => 1,
        _ => 2,
    }
}
