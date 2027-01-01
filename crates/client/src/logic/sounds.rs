//! Which sound, which variant, how loud, and whether at all; and when the music changes. The engine only plays.

use std::collections::{BTreeMap, HashMap};

use knell_sim::Works;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Sound {
    pub files: Vec<String>,
    pub seconds: Vec<f32>,
    pub volume_db: f32,
    #[serde(default, rename = "loop")]
    pub loops: bool,
    #[serde(default)]
    pub loop_start_s: f64,
    #[serde(default)]
    pub bpm: Option<f64>,
    #[serde(default)]
    pub first_beat_s: Option<f64>,
    /// The strong beat of a piece somebody beats time to: the first, and from one to the next.
    pub count_first_s: Option<f64>,
    pub count_every_s: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub sounds: BTreeMap<String, Sound>,
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }
}

/// The sliders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Effects,
    World,
    Menu,
    Music,
}

pub fn group(name: &str) -> Group {
    match name.split('/').next().unwrap_or_default() {
        "music" => Group::Music,
        "ui" => Group::Menu,
        "world" => Group::World,
        _ => Group::Effects,
    }
}

/// The two voices a warden can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Voice {
    A,
    #[default]
    B,
}

/// The one place where it is decided who speaks. `body`: the first byte of `Sheet::look`; `chosen`: the setting, 0 = the one
/// that goes with the body, 1 and 2 = the first or second whatever the body is.
pub fn voice(first: u8, chosen: u8) -> Voice {
    match chosen {
        1 => Voice::A,
        2 => Voice::B,
        // (Bit 2: the woman's body.)
        _ if first >> 2 & 1 == 1 => Voice::A,
        _ => Voice::B,
    }
}

/// When a warden makes a sound with their voice. Not with every blow: that wears off quickly.
#[derive(Debug, Default)]
pub struct Throat {
    blows: u32,
    dodges: u32,
}

impl Throat {
    /// `what`: hurt, effort, dodge, downed, revive, cough, cheer. The name of the sound, if it is to be heard.
    pub fn says(&mut self, v: Voice, what: &str) -> Option<String> {
        let now = match what {
            "effort" => {
                self.blows += 1;
                // The first, third, sixth, eighth ...: every second or third.
                matches!(self.blows % 5, 1 | 3)
            }
            "dodge" => {
                self.dodges += 1;
                self.dodges % 3 == 1
            }
            _ => true,
        };
        let who = if v == Voice::A { "voice_a" } else { "voice_b" };
        now.then(|| format!("{who}/{what}"))
    }
}

/// While this sounds, everything else (or only the music) steps back by so many decibels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hush {
    pub db: f32,
    pub music_only: bool,
}

pub fn hush(name: &str) -> Option<Hush> {
    match name {
        "event/dry_feast" => Some(Hush {
            db: 8.0,
            music_only: false,
        }),
        // (Only the music: what the enemies announce has to be heard as well.)
        "bowl/feast" => Some(Hush {
            db: 5.0,
            music_only: true,
        }),
        "mother_vetch/hum" => Some(Hush {
            db: 8.0,
            music_only: true,
        }),
        _ => None,
    }
}

/// The sound with this name. The first boss has other words for what the rest calls telegraph, attack and hurt.
pub fn find(m: &Manifest, name: &str) -> Option<String> {
    if m.sounds.contains_key(name) {
        return Some(name.to_owned());
    }
    let name = match name {
        "wheelbearer/telegraph" => "wheelbearer/windup",
        "wheelbearer/attack" => "wheelbearer/sweep",
        "wheelbearer/hurt" | "wheelbearer/idle" => "wheelbearer/stagger",
        _ => return None,
    };
    m.sounds.contains_key(name).then(|| name.to_owned())
}

/// `what`: telegraph, attack, hurt, death or idle. With the pitch it is to be played at.
pub fn of_foe(kind: &str, what: &str) -> (String, f32) {
    // Things that belong to somebody sound like their owner, or like what happens to them.
    let own = match (kind, what) {
        ("creel", "hurt" | "death") => "creelman/hurt",
        ("creel", "attack") => "creelman/snap",
        ("creel", _) => "creelman/telegraph",
        ("boxstump", "death") => "boxhound/stump",
        ("boxstump", _) => "boxhound/grow",
        ("root", "death") => "root/death",
        ("root", _) => "root/hurt",
        // (Its scream is its death.)
        ("shriekroot", "death") => "shriekroot/attack",
        ("windfall", "attack" | "death") => "windfall/burst",
        ("toper_home", _) => "toper/home",
        ("candle", "death") => "elite/snuff",
        ("candle", _) => "elite/candle_loop",
        ("open_grave", "death") => "thing/grave_close",
        ("open_grave", _) => "thing/grave_open",
        // (Struck, it creaks and begins to roll: the rolling is a loop of its own.)
        ("wine_barrel", "death" | "attack") => "thing/barrel_burst",
        ("wine_barrel", _) => "thing/coffin_open",
        ("chorister", "idle") => "chorister/note_1_loop",
        ("novice", "attack") => "novice/alarm",
        ("ribbon_cow", what) => return (format!("strawbeast/{what}"), 1.1),
        ("novice_free", _) => "people/novice",
        ("grey_cloak", _) => "people/grey",
        // (Led home: they speak on the way as they do elsewhere.)
        ("villager_a", _) => "people/haw",
        _ => return (format!("{kind}/{what}"), 1.0),
    };
    (own.to_owned(), 1.0)
}

/// What an attack sounds like when it is announced, and when it lands.
pub fn of_attack(kind: &str, attack: &str) -> ((String, f32), Option<(String, f32)>) {
    let own = |s: &str| (s.to_owned(), 1.0);
    // Some attacks have a sound of their own, others the common one of their kind.
    let warns = match (kind, attack) {
        ("old_harrow", "stamp" | "stamp_hard" | "tremor") => own("old_harrow/rear"),
        ("tidewife", "spouts") => own("tidewife/spout_warn"),
        ("pitcher_monk", "burst") => own("pitcher_monk/swell"),
        // (He beats time: the upbeat fills the time until the blow exactly, the fermata as well.)
        ("choirmaster", "downbeat" | "voices") => own("choirmaster/upbeat"),
        ("choirmaster", "fermata") => own("choirmaster/fermata"),
        ("the_heap", "throw_arm") => own("the_heap/throw"),
        ("the_heap", "gather") => own("the_heap/gather"),
        ("drover", "whistle") => own("drover/whistle"),
        ("weathercock", "crow") => own("weathercock/crow"),
        ("the_reeve", "count") => own("the_reeve/count"),
        ("mother_rook", "send") => own("mother_rook/send_warn"),
        ("the_reeve", "collection") => own("the_reeve/collection_warn"),
        ("old_harrow", "gather") => own("old_harrow/gather_warn"),
        _ => of_foe(kind, "telegraph"),
    };
    let lands = match (kind, attack) {
        ("candler", "spill" | "rekindle") => own(&format!("candler/{attack}")),
        ("pallbearer", "lid") => own("pallbearer/lid"),
        ("wheelbearer", "stamp" | "stamp_twice") => own("wheelbearer/slam"),
        ("wheelbearer", "quake" | "skulls" | "summons") => own(&format!("wheelbearer/{attack}")),
        // (The wheel has a loop of its own.)
        ("wheelbearer", _) => own("wheelbearer/sweep"),
        ("stookling", "flare") => own("stookling/flare"),
        ("windfall", "bump") => own("windfall/bump"),
        ("the_reeve", "collection") => own("the_reeve/collection"),
        ("the_reeve", "seize" | "reckoning" | "summon") => own(&format!("the_reeve/{attack}")),
        ("mother_rook", "wing" | "branches" | "flap" | "roots" | "send") => {
            own(&format!("mother_rook/{attack}"))
        }
        ("toper", "fall") => own("toper/fall"),
        ("hurdle_ram", "charge") => own("hurdle_ram/charge"),
        ("gleaner", "sweep") => own("gleaner/sweep"),
        ("pressman", "cask") => own("pressman/cask_burst"),
        ("pressman", "tread") => own("pressman/tread"),
        ("rookwife", "send" | "call_home") => own(&format!("rookwife/{attack}")),
        ("tatterjack", "leap") => own("tatterjack/leap"),
        ("old_harrow", "plough" | "fire_plough") => own("old_harrow/plough"),
        ("old_harrow", "stamp" | "stamp_hard" | "tremor") => own("old_harrow/stamp"),
        ("old_harrow", "chaff" | "blaze" | "gather") => own(&format!("old_harrow/{attack}")),
        ("creelman", "set") => own("creelman/set"),
        ("tidewife", "anchor") => own("tidewife/anchor"),
        ("tidewife", "drag" | "undertow") => own("tidewife/drag"),
        ("tidewife", "spouts") => own("tidewife/spout"),
        ("tidewife", "breaker") => own("tidewife/wave"),
        ("tidewife", "call_flood" | "call_ebb" | "drowned") => own("tidewife/call"),
        ("delver", "dig") => own("delver/dig"),
        ("choirmaster", "downbeat" | "voices") => own("choirmaster/downbeat"),
        ("the_heap", "embrace") => own("the_heap/embrace"),
        ("the_heap", "gather") => own("the_heap/arm_on"),
        ("weathercock", "crow") => own("world/wind_turn"),
        ("scrivener", "line") => own("scrivener/burst"),
        ("boxhound", "pounce") => own("boxhound/pounce"),
        ("pitcher_monk", "spit" | "burst") => own(&format!("pitcher_monk/{attack}")),
        ("skepbearer", "bees") => own("skepbearer/bees"),
        ("mother_vetch", "embrace" | "part" | "breath" | "children") => {
            own(&format!("mother_vetch/{attack}"))
        }
        ("mother_vetch", "hearts") => own("mother_vetch/children"),
        ("mother_vetch", "inner" | "outer") => own("mother_vetch/bloom"),
        ("mother_vetch", "hand" | "hand_back") => own("mother_vetch/hand_loop"),
        _ => of_foe(kind, "attack"),
    };
    (warns, Some(lands))
}

/// What one hears when an enemy is thrown off balance, if that is a moment of its own.
pub fn of_fall(kind: &str) -> Option<&'static str> {
    match kind {
        "hurdle_ram" => Some("hurdle_ram/crash"),
        "gleaner" => Some("gleaner/topple"),
        "old_harrow" => Some("old_harrow/stumble"),
        "wheelbearer" => Some("wheelbearer/stagger"),
        "mother_rook" => Some("mother_rook/grounded"),
        _ => None,
    }
}

/// And when its armour breaks.
pub fn of_break(kind: &str) -> Option<&'static str> {
    match kind {
        "choirmaster" => Some("choirmaster/broken"),
        _ => of_fall(kind),
    }
}

/// What a rule of a skill or a relic sounds like (docs/AUDIO.md, "Skills and relics").
pub fn of_rule(how: Works) -> &'static str {
    match how {
        Works::Grow => "hero/thorns_grow",
        Works::Bloom => "hero/bloom",
        Works::Shots => "hero/nails",
        Works::Spark => "hero/spark",
        Works::Draws => "hero/draw_in",
        Works::Bleed => "hero/bleed",
        Works::Heal => "hero/heal",
        Works::Boost => "hero/boost",
        Works::Cool => "hero/cool",
    }
}

/// What is worn has a sound of its own when its rule plays (docs/AUDIO.md, "What wardens wear"). By its key.
pub fn of_worn(key: &str) -> Option<&'static str> {
    Some(match key {
        "reeves_scale" => "relic/scale",
        "rooks_quill" => "relic/quill",
        "windfall_core" => "relic/fruit",
        "jorys_button" => "relic/button",
        "ember_tin" => "relic/ember",
        "weathercock" => "relic/gust",
        "stove_door" => "relic/stove",
        "straw_man" => "relic/straw_man",
        "bellows_charm" => "relic/bellows",
        "bag_of_chaff" => "relic/chaff",
        _ => return None,
    })
}

pub fn of_blow(kind: &str, armoured: bool, blocked: bool) -> &'static str {
    match kind {
        "pallbearer" if blocked => "pallbearer/block",
        _ if armoured || blocked => "hero/hit_iron",
        "gaunt" | "the_heap" | "delver" => "hero/hit_bone",
        "stookling" | "gleaner" | "tatterjack" | "drover" | "strawbeast" | "ribbon_cow"
        | "toper" | "old_harrow" => "hero/hit_straw",
        "hurdle_ram" | "wine_barrel" | "candle" | "root" | "nest_root" => "hero/hit_wood",
        "mourner" | "candler" | "novice" | "scrivener" | "thurifer" | "chorister"
        | "choirmaster" => "hero/hit_cloth",
        _ => "hero/hit_flesh",
    }
}

pub fn of_drop(rarity: u8) -> &'static str {
    match rarity {
        0 => "world/drop_common",
        1 => "world/drop_magic",
        2 => "world/drop_rare",
        _ => "world/drop_relic",
    }
}

/// How important a sound is: a less important one makes room.
fn rank(name: &str) -> u8 {
    match name {
        n if n.starts_with("voice_") && !n.ends_with("/effort") && !n.ends_with("/dodge") => 3,
        // (The handful out of the bowl comes often, the Pouring, the Feast and the full bowl are to be heard.)
        "bowl/splash" => 1,
        n if n.starts_with("event/") || n.starts_with("elite/") => 2,
        n if n.starts_with("bowl/") || n.ends_with("/telegraph") || n.ends_with("/windup") => 3,
        "hero/hurt" | "hero/downed" | "hero/revive" | "wheelbearer/intro" | "wheelbearer/phase" => {
            3
        }
        n if n.starts_with("ui/") || n.starts_with("wheelbearer/") => 2,
        n if n.ends_with("/idle") || n.contains("step") || n == "hero/cloak" => 0,
        _ => 1,
    }
}

const VOICES: usize = 26;
const SAME: usize = 4;
/// Two of the same within so many seconds are one.
const GAP: f64 = 0.045;
/// The rules of tree and relics can go off many times a second. That is seen, but not heard each time.
fn gap(name: &str) -> f64 {
    match name {
        "voice_a/hurt" | "voice_b/hurt" => 0.6,
        "voice_a/cough" | "voice_b/cough" => 2.0,
        "hero/after_blow" | "hero/burst" => 0.15,
        "bowl/splash" | "world/gold" => 0.25,
        "skill/salt" => 0.18,
        "skill/candle_leap" => 0.3,
        "windfall/sting" => 0.5,
        "relic/scale" | "relic/quill" | "relic/chaff" => 0.6,
        "ui/trade_lay" => 0.15,
        n if n.starts_with("relic/") => 1.0,
        "hero/heal" | "hero/cool" | "hero/bleed" | "hero/boost" | "world/fire_start" => 1.0,
        _ => GAP,
    }
}
/// Beyond this nothing is heard.
pub const FAR: f32 = 17.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Playing {
    slot: usize,
    ends: f64,
    rank: u8,
    name: u32,
}

/// What is to be played.
#[derive(Debug, Clone, PartialEq)]
pub struct Play {
    pub file: String,
    pub db: f32,
    pub pitch: f32,
    /// The player to use. Whatever it is playing ends.
    pub slot: usize,
}

/// Picks variants and keeps the number of voices small.
#[derive(Debug, Default)]
pub struct Chooser {
    last: HashMap<String, (usize, f64)>,
    names: HashMap<String, u32>,
    voices: Vec<Playing>,
    seed: u64,
}

impl Chooser {
    fn dice(&mut self) -> usize {
        self.seed = knell_sim::mix(&[self.seed, 11]);
        (self.seed >> 20) as usize
    }

    /// `far`: metres from the listener. `None` if it is not worth playing.
    pub fn pick(
        &mut self,
        m: &Manifest,
        name: &str,
        now: f64,
        far: f32,
        pitch: f32,
    ) -> Option<Play> {
        let name = find(m, name)?;
        let name = name.as_str();
        let s = m.sounds.get(name)?;
        let rank = rank(name);
        if far > FAR && rank < 3 {
            return None;
        }
        let before = self.last.get(name).copied();
        if before.is_some_and(|b| now - b.1 < gap(name)) {
            return None;
        }
        let n = self.names.len() as u32;
        let id = *self.names.entry(name.to_owned()).or_insert(n);
        self.voices.retain(|v| v.ends > now);
        let same = self.voices.iter().filter(|v| v.name == id).count();
        let slot = if same >= SAME {
            // The oldest of its kind makes room.
            let i = self.voices.iter().position(|v| v.name == id)?;
            self.voices.remove(i).slot
        } else if self.voices.len() < VOICES {
            (0..VOICES).find(|s| self.voices.iter().all(|v| v.slot != *s))?
        } else {
            let i = (0..VOICES).min_by_key(|i| self.voices[*i].rank)?;
            if self.voices[i].rank > rank {
                return None;
            }
            self.voices.remove(i).slot
        };
        let count = s.files.len();
        let roll = self.dice();
        let i = match before {
            Some((b, _)) if count > 1 => (b + 1 + roll % (count - 1)) % count,
            _ => roll % count.max(1),
        };
        self.last.insert(name.to_owned(), (i, now));
        // (Steps and blows of the same file still differ a little; those with a note are in tune.)
        let tuned = name.starts_with("ui/") || rank == 3;
        let wobble = if tuned {
            1.0
        } else {
            0.95 + 0.1 * (self.dice() % 1000) as f32 / 1000.0
        };
        let pitch = pitch * wobble;
        self.voices.push(Playing {
            slot,
            ends: now + f64::from(s.seconds.get(i).copied().unwrap_or(1.0) / pitch),
            rank,
            name: id,
        });
        Some(Play {
            file: s.files.get(i)?.clone(),
            db: s.volume_db,
            pitch,
            slot,
        })
    }

    pub fn voices() -> usize {
        VOICES
    }
}

/// The piece that fits what goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Title,
    Explore,
    Combat,
    /// One of those who stand between.
    Lesser,
    Boss,
    BossLate,
    Victory,
    Defeat,
}

/// What an area sounds like: docs/AUDIO.md has the reasons.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    /// All the time, from everywhere, and how loud. (Rain is outside; behind walls there is little left of it, and under
    /// the ground it drips.)
    pub loops: BTreeMap<String, f32>,
    /// One or two of each, which take turns.
    pub explore: Vec<String>,
    pub combat: Vec<String>,
    /// What one walks on: `hero/step_...`.
    pub steps: String,
}

#[derive(Deserialize)]
struct Table {
    places: BTreeMap<String, Place>,
    /// By kind of figure.
    people: BTreeMap<String, String>,
}

/// `godot/assets/audio/places.json`: a new map or person is one line there.
fn table() -> &'static Table {
    static TABLE: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let text = include_str!("../../../../godot/assets/audio/places.json");
        serde_json::from_str(text).expect("the tests read it, too")
    })
}

/// `None` for an area nobody has thought of: a test notices.
pub fn place(area: &str) -> Option<&'static Place> {
    table().places.get(area)
}

/// Every loop that belongs to some area.
pub fn ambience() -> std::collections::BTreeSet<&'static str> {
    let all = table().places.values().flat_map(|p| p.loops.keys());
    all.map(String::as_str).collect()
}

/// The piece for this mood in this area, with this boss (the first one of an area's data).
/// `mended`: how many steps of the inn are done. When the first has come home it has a piece of its own.
pub fn piece(
    mood: Mood,
    area: &str,
    (boss, cup): (&str, bool),
    mended: usize,
    turns: &Turns,
) -> String {
    // (An area without a place asks for what cannot be there: that is heard of in the log.)
    let own = |f: fn(&Place) -> &Vec<String>, n: usize| {
        let all = place(area).map_or(&[][..], |p| f(p));
        let one = all.get(n % all.len().max(1));
        one.map_or(format!("music/of {area}"), String::clone)
    };
    match mood {
        Mood::Title => "music/title".into(),
        Mood::Explore if area == "rowan_inn" && mended > 0 => "music/rowan_inn".into(),
        Mood::Explore => own(|p| &p.explore, turns.explore),
        Mood::Combat => own(|p| &p.combat, turns.combat),
        Mood::Lesser => "music/mini_boss".into(),
        Mood::Boss | Mood::BossLate if !cup => "music/mini_boss".into(),
        Mood::Boss => format!("music/{boss}"),
        // (Hers follows the water, not her wounds.)
        Mood::BossLate if boss == "tidewife" => "music/tidewife".into(),
        Mood::BossLate => format!("music/{boss}_phase2"),
        Mood::Victory => "music/victory".into(),
        Mood::Defeat => "music/defeat".into(),
    }
}

/// Which of the two tunes of a map it is just now: three times round the one, then the other; and after each fight the other one,
/// too. In fights they take turns.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Turns {
    pub explore: usize,
    pub combat: usize,
    played: f32,
    fought: bool,
}

impl Turns {
    const ROUNDS: f32 = 3.0;

    /// `long`: seconds that one round of the tune played now takes.
    pub fn step(&mut self, dt: f32, mood: Mood, long: f32) {
        match mood {
            Mood::Explore => {
                if std::mem::take(&mut self.fought) {
                    self.explore += 1;
                    self.combat += 1;
                    self.played = 0.0;
                }
                self.played += dt;
                if long > 1.0 && self.played > long * Self::ROUNDS {
                    self.explore += 1;
                    self.played = 0.0;
                }
            }
            Mood::Combat => self.fought = true,
            _ => {}
        }
    }
}

/// How somebody sounds when a text of theirs opens; a thing that is read is a page. `key`: of the text.
pub fn murmur(who: &str, key: &str) -> &'static str {
    // (The novices have numbers.)
    let who = if who.starts_with("novice") {
        "novice"
    } else {
        who
    };
    if who == "dog" && key.ends_with("_1") {
        return "dog/whine";
    }
    table().people.get(who).map_or("ui/page", String::as_str)
}

/// What is heard when a place of a task is done (the `n`th, from 1 on); `None`: the mark alone tells.
pub fn of_point(event: &str, n: usize) -> Option<String> {
    match event {
        "trestles" => Some(format!("step/trestle_{}", n.clamp(1, 3))),
        "spoons" => Some("thing/spoon".into()),
        "hoist" => Some("thing/rope_tie".into()),
        "posts" => Some("step/post_in".into()),
        _ => None,
    }
}

/// Seconds until the next beat of a piece that is at `pos`.
pub fn to_beat(pos: f64, first: f64, bpm: f64) -> f64 {
    let beat = 60.0 / bpm;
    let into = (pos - first).rem_euclid(beat);
    if into < 1e-6 { 0.0 } else { beat - into }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub to: String,
    /// Where the new piece begins, so that its beat falls on the beat of the old one.
    pub from: f64,
    /// Seconds for the change.
    pub over: f32,
}

/// When which piece is played. A fight has to be over for a while before it is quiet again.
#[derive(Debug, Default)]
pub struct Director {
    pub now: String,
    want: String,
    since: f32,
}

/// By how many seconds a piece is late (below 0: early) for whoever strikes each time the clock of the world is a multiple of
/// `every`. `heard`: which place of the piece is heard at the time `now`.
pub fn off_beat(heard: f64, first: f64, every: f64, now: f64) -> f64 {
    let off = (now - (heard - first)).rem_euclid(every);
    if off > every / 2.0 { off - every } else { off }
}

impl Director {
    /// `pos`: where the piece that is playing is. A change comes on a beat.
    pub fn step(&mut self, dt: f32, want: &str, m: &Manifest, pos: f64) -> Option<Change> {
        if want != self.want {
            (self.want, self.since) = (want.to_owned(), 0.0);
        }
        self.since += dt;
        if want == self.now {
            return None;
        }
        // (Some places have a second tune: `cloister_explore_2`.)
        let quiet = |x: &str| x.contains("_explore");
        let calm = self.now.ends_with("_combat") && quiet(want);
        // One tune follows on the other, slowly.
        let turns = quiet(&self.now) && quiet(want);
        if calm && self.since < 5.0 {
            return None;
        }
        // Whoever has a name is announced by the music, too: at once, from the beginning of the piece.
        let plain = |x: &str| {
            let others = [
                "title",
                "safe_place",
                "rowan_inn",
                "harvest_home",
                "victory",
                "defeat",
            ];
            let x = x.trim_start_matches("music/");
            x.contains("_explore") || x.ends_with("_combat") || others.contains(&x)
        };
        if plain(&self.now) && !plain(want) {
            self.now = want.to_owned();
            return Some(Change {
                to: want.to_owned(),
                from: 0.0,
                over: 0.4,
            });
        }
        let beats = |m: &Sound| Some((m.first_beat_s?, m.bpm?));
        let of = |x: &str| m.sounds.get(x).and_then(beats);
        let (mut from, mut over) = (0.0, 1.6);
        if let (Some((first, bpm)), Some((to, _))) = (of(&self.now), of(want)) {
            let left = to_beat(pos, first, bpm);
            // (Slow frames can miss every beat: it does not wait for ever.)
            if left > f64::from(dt) && self.since < 2.0 {
                return None;
            }
            from = (to - left).max(0.0);
            over = match () {
                () if turns => 4.0,
                () if calm => 3.0,
                () => 0.8,
            };
        } else if matches!(want, "music/victory" | "music/defeat") {
            over = 0.4;
        }
        self.now = want.to_owned();
        Some(Change {
            to: want.to_owned(),
            from,
            over,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::Content;

    fn manifest() -> Manifest {
        let p = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../godot/assets/audio/manifest.json"
        );
        Manifest::parse(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    /// All that stands between quotes in the parts of the game that make sounds.
    fn quoted() -> std::collections::BTreeSet<String> {
        let code = [
            include_str!("sounds.rs")
                .split("#[cfg(test)]")
                .next()
                .unwrap(),
            include_str!("../game/mod.rs"),
            include_str!("../game/stage.rs"),
            include_str!("../game/crafts.rs"),
            include_str!("../game/audio.rs"),
            include_str!("../game/menus.rs"),
            include_str!("../game/between.rs"),
            include_str!("../game/ui.rs"),
            include_str!("../game/trade.rs"),
            include_str!("../game/flask.rs"),
            include_str!("../game/breaks.rs"),
            include_str!("../view/breaks.rs"),
        ];
        let lines = code.iter().flat_map(|c| c.lines());
        let lines = lines.filter(|l| !l.trim_start().starts_with("//"));
        lines
            .flat_map(|l| l.split('"').skip(1).step_by(2))
            .map(str::to_owned)
            .collect()
    }

    fn turn(n: usize) -> Turns {
        Turns {
            explore: n,
            combat: n,
            ..Default::default()
        }
    }

    #[test]
    fn a_long_map_has_two_tunes_that_take_turns() {
        let mut t = Turns::default();
        let play = |t: &mut Turns, mood, secs: f32| {
            (0..(secs * 4.0) as i32).for_each(|_| t.step(0.25, mood, 60.0));
        };
        play(&mut t, Mood::Explore, 179.0);
        assert_eq!((t.explore, t.combat), (0, 0));
        play(&mut t, Mood::Explore, 3.0);
        assert_eq!(t.explore, 1, "three times round");
        play(&mut t, Mood::Combat, 30.0);
        assert_eq!((t.explore, t.combat), (1, 0));
        play(&mut t, Mood::Explore, 1.0);
        assert_eq!((t.explore, t.combat), (2, 1), "after a fight the other");
        // The second tune of a place waits after a fight as the first one does, and comes as slowly.
        let m = manifest();
        let mut d = Director {
            now: "music/almonry_combat".into(),
            ..Default::default()
        };
        let quiet = "music/cloister_explore_2";
        assert_eq!(d.step(1.0, quiet, &m, 3.0), None);
        let mut later = (1..900).map(|i| 0.016 * f64::from(i));
        let (at, c) = later
            .find_map(|t| Some((t, d.step(0.016, quiet, &m, 3.0 + t)?)))
            .unwrap();
        assert!(at > 3.9 && c.over == 3.0, "{at} {c:?}");
    }

    /// The other way round: what lies there and nobody asks for. (`cargo test nobody_asks -- --nocapture` lists it.)
    #[test]
    fn nobody_asks_for_only_what_we_know_of() {
        let (m, c) = (manifest(), Content::everything().unwrap());
        let mut asked = quoted();
        asked.extend(ambience().iter().map(|s| (*s).to_owned()));
        asked.extend(table().people.values().cloned());
        for p in table().places.values() {
            asked.extend(p.explore.iter().chain(&p.combat).cloned());
            asked.insert(format!("hero/step_{}", p.steps));
        }
        for f in c.foes.iter().filter(|f| f.is_boss()) {
            asked.insert(format!("{}/intro", f.key));
            asked.extend(f.fame.iter().filter_map(|f| f.piece.clone()));
            let changes = f.fame.iter().flat_map(|f| &f.changes);
            asked.extend(changes.map(|c| c.sound.clone()));
        }
        asked.extend((1..9).map(|n| format!("scrivener/letter_{n}")));
        asked.insert("the_reeve/sway".into());
        asked.extend((1..=3).map(|n| format!("event/dry_answer_{n}")));
        for f in &c.foes {
            for a in &f.attacks {
                let (warns, lands) = of_attack(&f.key, &a.key);
                asked.insert(warns.0);
                asked.extend(lands.map(|l| l.0));
            }
            for what in ["idle", "telegraph", "attack", "hurt", "death"] {
                asked.insert(of_foe(&f.key, what).0);
            }
            asked.insert(of_blow(&f.key, false, false).to_owned());
            asked.insert(of_blow(&f.key, false, true).to_owned());
            asked.extend(of_fall(&f.key).map(str::to_owned));
        }
        for a in &c.areas {
            for e in &a.def.events {
                asked.extend((1..=e.points.len()).filter_map(|n| of_point(&e.key, n)));
            }
            for f in &c.foes {
                for x in [Mood::Explore, Mood::Combat, Mood::Boss, Mood::BossLate] {
                    for n in 0..2 {
                        let boss = (f.key.as_str(), f.has_cup());
                        asked.insert(piece(x, &a.def.key, boss, 0, &turn(n)));
                    }
                }
            }
        }
        let known: std::collections::BTreeSet<String> =
            asked.iter().filter_map(|n| find(&m, n)).collect();
        let voices = |n: &str| n.starts_with("voice_");
        let idle: Vec<&String> = m
            .sounds
            .keys()
            .filter(|n| !known.contains(*n) && !voices(n))
            .collect();
        println!(
            "{} of {} sounds are asked for by nobody:",
            idle.len(),
            m.sounds.len()
        );
        idle.iter().for_each(|n| println!("  {n}"));
        // Each has a reason. Whoever wires one takes it out here: the list only gets shorter.
        let reasons = include_str!("../../tests/idle_sounds.json");
        let reasons: BTreeMap<String, Vec<String>> = serde_json::from_str(reasons).unwrap();
        let allowed: Vec<&String> = reasons.values().flatten().collect();
        let new: Vec<_> = idle.iter().filter(|n| !allowed.contains(*n)).collect();
        let old: Vec<_> = allowed.iter().filter(|n| !idle.contains(*n)).collect();
        assert!(new.is_empty(), "nobody asks for these: {new:?}");
        assert!(
            old.is_empty(),
            "take these out of idle_sounds.json: {old:?}"
        );
    }

    #[test]
    fn everything_that_is_asked_for_is_there() {
        let (m, c) = (manifest(), Content::game().unwrap());
        let has = |n: &str| assert!(find(&m, n).is_some(), "{n}");
        (1..9).for_each(|n| has(&format!("scrivener/letter_{n}")));
        // (Friends strike at nobody, and nobody at them; what they say is a murmur.)
        for f in c.foes.iter().filter(|f| !f.friend && c.released(f.act)) {
            for a in &f.attacks {
                let (warns, lands) = of_attack(&f.key, &a.key);
                has(&warns.0);
                lands.iter().for_each(|l| has(&l.0));
            }
            for what in ["idle", "telegraph", "attack", "hurt", "death"] {
                has(&of_foe(&f.key, what).0);
            }
            has(of_blow(&f.key, false, false));
            of_fall(&f.key).into_iter().for_each(has);
            if f.is_boss() && c.released(f.act) {
                has(&format!("{}/intro", f.key));
                let fame = f.fame.as_ref().unwrap();
                fame.changes.iter().for_each(|c| has(&c.sound));
                fame.piece.iter().for_each(|p| has(p));
            }
        }
        let mut t = Throat::default();
        for v in [Voice::A, Voice::B] {
            for what in ["hurt", "downed", "revive", "cough", "cheer"] {
                has(&t.says(v, what).unwrap());
            }
            for what in ["effort", "dodge"] {
                has(&(0..5).find_map(|_| t.says(v, what)).unwrap());
            }
        }
        for a in c.areas.iter().filter(|a| c.released(a.def.act)) {
            let p = place(&a.def.key).unwrap_or_else(|| panic!("{} has no sound", a.def.key));
            assert!(!p.loops.is_empty(), "{}", a.def.key);
            p.loops.iter().for_each(|l| has(l.0));
            for x in &a.def.people {
                let s = murmur(&x.who, "");
                assert_ne!(s, "ui/page", "{} has no voice", x.who);
                has(s);
            }
            for e in &a.def.events {
                (1..=e.points.len())
                    .filter_map(|n| of_point(&e.key, n))
                    .for_each(|s| has(&s));
            }
        }
        // Whatever stands between quotes in the code and looks like the name of a sound is one.
        let groups: std::collections::BTreeSet<&str> = m
            .sounds
            .keys()
            .filter_map(|k| k.split('/').next())
            .collect();
        for s in quoted() {
            let group = s.split('/').next().unwrap_or_default();
            if s.split('/').count() == 2
                && groups.contains(group)
                && !s.contains(['{', ' ', '.'])
                && !s.ends_with('/')
            {
                has(&s);
            }
        }
        (0..4).for_each(|r| has(of_drop(r)));
        for x in [
            Mood::Title,
            Mood::Explore,
            Mood::Combat,
            Mood::Lesser,
            Mood::Boss,
            Mood::BossLate,
            Mood::Victory,
            Mood::Defeat,
        ] {
            // Every area that can be entered, with whoever is its boss.
            for a in c.areas.iter().filter(|a| c.released(a.def.act)) {
                let spawns = a.def.groups.iter().flat_map(|g| g.waves.iter().flatten());
                let foes = spawns.filter_map(|s| c.foes.iter().find(|f| f.key == s.foe));
                let bosses = foes.filter(|f| f.is_boss());
                let bosses = bosses.map(|f| (f.key.as_str(), f.has_cup()));
                for boss in bosses.chain([("", false)]) {
                    for mended in [0, 3] {
                        has(&piece(x, &a.def.key, boss, mended, &turn(0)));
                        has(&piece(x, &a.def.key, boss, mended, &turn(1)));
                    }
                }
            }
        }
        for p in table().places.values() {
            has(&format!("hero/step_{}", p.steps));
        }
        for s in m.sounds.values() {
            assert_eq!(s.files.len(), s.seconds.len());
            for f in &s.files {
                let p = f.replace(
                    "res://",
                    concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/"),
                );
                assert!(std::path::Path::new(&p).exists(), "{f}");
            }
        }
    }

    #[test]
    fn a_voice_is_heard_now_and_then_and_can_be_chosen() {
        let mut t = Throat::default();
        let blows = (0..100).filter(|_| t.says(Voice::B, "effort").is_some());
        assert_eq!(blows.count(), 40);
        let dodges = (0..99).filter(|_| t.says(Voice::B, "dodge").is_some());
        assert_eq!(dodges.count(), 33);
        assert_eq!((voice(3, 0), voice(4, 0)), (Voice::B, Voice::A));
        assert_eq!((voice(0, 1), voice(4, 2)), (Voice::A, Voice::B));
        assert_eq!(t.says(Voice::A, "hurt").unwrap(), "voice_a/hurt");
    }

    #[test]
    fn never_the_same_twice_and_never_too_many() {
        let (m, mut c) = (manifest(), Chooser::default());
        let mut last = String::new();
        for i in 0..200 {
            let p = c.pick(&m, "hero/blade_1", f64::from(i), 0.0, 1.0).unwrap();
            assert_ne!(p.file, last);
            last = p.file;
        }
        assert_eq!(c.pick(&m, "hero/blade_1", 199.01, 0.0, 1.0), None);
        let names: Vec<_> = m.sounds.keys().filter(|n| !n.contains("music")).collect();
        for i in 0..400 {
            let t = 300.0 + f64::from(i) * 0.01;
            c.pick(&m, names[i as usize % names.len()], t, 2.0, 1.0);
            assert!(c.voices.len() <= VOICES);
            let mut slots: Vec<_> = c.voices.iter().map(|v| v.slot).collect();
            slots.sort_unstable();
            slots.dedup();
            assert_eq!(slots.len(), c.voices.len(), "two in one player");
        }
        // A warning is heard whatever else goes on, also from afar.
        assert!(c.pick(&m, "penitent/telegraph", 304.5, 25.0, 1.0).is_some());
        assert!(c.pick(&m, "gaunt/hurt", 304.5, 25.0, 1.0).is_none());
    }

    #[test]
    fn the_choirmaster_strikes_on_the_beat_of_his_music() {
        let (m, c) = (manifest(), Content::game().unwrap());
        let him = c.foes.iter().find(|f| f.key == "choirmaster").unwrap();
        let piece = him.fame.as_ref().and_then(|f| f.piece.as_deref());
        assert_eq!(piece, Some("music/choirmaster"));
        let piece = &m.sounds["music/choirmaster"];
        let (first, every) = (piece.count_first_s.unwrap(), piece.count_every_s.unwrap());
        let him = c.foes.iter().find(|f| f.key == "choirmaster").unwrap();
        // The piece and he have the same time, and its loop does not break it.
        let secs = f64::from(him.beat.as_ref().unwrap().secs);
        assert!((secs - every).abs() < 1e-6);
        let turns = (f64::from(piece.seconds[0]) - piece.loop_start_s) / every;
        assert!((turns - turns.round()).abs() < 1e-3, "{turns}");
        // Begun where it should be it is on time, and stays so.
        for now in [0.0, 1.0, 2.99, 3.0, 125.4] {
            let from = first + f64::rem_euclid(now, every);
            assert!(off_beat(from, first, every, now).abs() < 1e-9);
            assert!(off_beat(from + 60.0, first, every, now + 60.0).abs() < 1e-9);
            assert!((off_beat(from - 0.2, first, every, now) - 0.2).abs() < 1e-9);
            assert!((off_beat(from + 0.2, first, every, now) + 0.2).abs() < 1e-9);
        }
    }

    #[test]
    fn the_music_changes_on_a_beat() {
        let (m, mut d) = (manifest(), Director::default());
        let of = |x| piece(x, "cloister", ("wheelbearer", true), 0, &turn(0));
        let (quiet, fight) = (of(Mood::Explore), of(Mood::Combat));
        assert!(d.step(0.016, &quiet, &m, 3.0).is_some());
        let first_of = |x: &str| m.sounds[x].first_beat_s.unwrap();
        let (first, beat) = (first_of(&quiet), 60.0 / 72.0);
        let mut pos = 20.0;
        let change = loop {
            pos += 0.016;
            if let Some(c) = d.step(0.016, &fight, &m, pos) {
                break c;
            }
            assert!(pos < 21.0);
        };
        let off = (pos + (first_of(&fight) - change.from) - first) / beat;
        assert!((off - off.round()).abs() * beat < 0.002, "{off}");
        // A short pause between two groups does not change it.
        for _ in 0..100 {
            assert_eq!(d.step(0.016, &quiet, &m, pos), None);
        }
        assert_eq!(d.step(0.016, &fight, &m, pos), None);
        assert_eq!(d.now, fight);
        // A boss does not wait for the beat.
        let boss = of(Mood::Boss);
        let c = d.step(0.016, &boss, &m, 21.3).unwrap();
        assert_eq!((c.to.as_str(), c.from), ("music/wheelbearer", 0.0));
    }
}
