//! Which sound, which variant, how loud, and whether at all; and when the music changes. The engine only plays.

use std::collections::{BTreeMap, HashMap};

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
        "event/mute_peal" => Some(Hush {
            db: 8.0,
            music_only: false,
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
        ("candle", "death") => "elite/snuff",
        ("candle", _) => "elite/candle_loop",
        ("open_grave", "death") => "thing/grave_close",
        ("open_grave", _) => "thing/grave_open",
        // STAND-INS: these four have no sounds of their own yet.
        ("drover", _) => return (format!("tatterjack/{what}"), 0.85),
        ("strawbeast" | "ribbon_cow", _) => return (format!("stookling/{what}"), 0.75),
        ("weathercock", _) => return (format!("gleaner/{what}"), 1.35),
        // (Struck, it creaks and begins to roll: the rolling is a loop of its own.)
        ("wine_barrel", "death" | "attack") => "thing/barrel_burst",
        ("wine_barrel", _) => "thing/coffin_open",
        ("chorister", "idle") => "chorister/note_1_loop",
        ("novice", "attack") => "novice/alarm",
        ("novice_free", _) => "people/novice",
        ("grey_cloak", _) => "people/grey",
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
        _ => of_foe(kind, "telegraph"),
    };
    let lands = match (kind, attack) {
        ("candler", "spill" | "rekindle") => own(&format!("candler/{attack}")),
        ("pallbearer", "lid") => own("pallbearer/lid"),
        ("wheelbearer", "stamp" | "stamp_twice" | "quake" | "skulls") => own("wheelbearer/slam"),
        ("wheelbearer", "summons") => ("wheelbearer/phase".to_owned(), 1.12),
        // (The wheel has a loop of its own.)
        ("wheelbearer", _) => own("wheelbearer/sweep"),
        ("stookling", "flare") => own("stookling/flare"),
        ("hurdle_ram", "charge") => own("hurdle_ram/charge"),
        ("gleaner", "sweep") => own("gleaner/sweep"),
        ("pressman", "cask") => own("pressman/cask_burst"),
        ("pressman", "tread") => own("pressman/tread"),
        ("rookwife", "send" | "call_home") => own(&format!("rookwife/{attack}")),
        ("tatterjack", "leap") => own("tatterjack/leap"),
        ("old_harrow", "plough" | "fire_plough") => own("old_harrow/plough"),
        ("old_harrow", "stamp" | "stamp_hard" | "tremor") => own("old_harrow/stamp"),
        ("old_harrow", "chaff" | "blaze") => own("old_harrow/chaff"),
        ("creelman", "set") => own("creelman/set"),
        ("tidewife", "anchor") => own("tidewife/anchor"),
        ("tidewife", "drag" | "undertow") => own("tidewife/drag"),
        ("tidewife", "spouts") => own("tidewife/spout"),
        ("tidewife", "breaker") => own("tidewife/wave"),
        ("tidewife", "call_flood" | "call_ebb" | "drowned") => own("tidewife/call"),
        ("delver", "dig") => own("delver/dig"),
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
        ("old_harrow", "gather") => ("rookwife/send".to_owned(), 0.7),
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
        _ => None,
    }
}

pub fn of_blow(kind: &str, armoured: bool, blocked: bool) -> &'static str {
    match kind {
        _ if armoured || blocked => "hero/hit_iron",
        "gaunt" => "hero/hit_bone",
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
        n if n.starts_with("event/") || n.starts_with("elite/") => 2,
        n if n.starts_with("bell/") || n.ends_with("/telegraph") || n.ends_with("/windup") => 3,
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
        "bell/chime" | "world/gold" => 0.25,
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
        // (Steps and blows of the same file still differ a little; bells are in tune.)
        let tuned = name.starts_with("bell/") || name.starts_with("ui/") || rank == 3;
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
    Boss,
    BossLate,
    Victory,
    Defeat,
}

/// The piece for this mood in this area, with this boss (the first one of an area's data).
pub fn piece(mood: Mood, area: &str, boss: &str) -> String {
    match mood {
        Mood::Title => "music/title".into(),
        Mood::Explore if area == "graveyard" => "music/undercroft_explore".into(),
        Mood::Combat if area == "graveyard" => "music/cloister_combat".into(),
        Mood::Explore => format!("music/{area}_explore"),
        Mood::Combat => format!("music/{area}_combat"),
        Mood::Boss => format!("music/{boss}"),
        // (Hers follows the water, not her wounds.)
        Mood::BossLate if boss == "tidewife" => "music/tidewife".into(),
        Mood::BossLate => format!("music/{boss}_phase2"),
        Mood::Victory => "music/victory".into(),
        Mood::Defeat => "music/defeat".into(),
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
        let calm = self.now.ends_with("_combat") && want.ends_with("_explore");
        if calm && self.since < 5.0 {
            return None;
        }
        let beats = |m: &Sound| Some((m.first_beat_s?, m.bpm?));
        let of = |x: &str| m.sounds.get(x).and_then(beats);
        let (mut from, mut over) = (0.0, 1.6);
        if let (Some((first, bpm)), Some((to, _))) = (of(&self.now), of(want)) {
            let left = to_beat(pos, first, bpm);
            if left > f64::from(dt) {
                return None;
            }
            from = (to - left).max(0.0);
            over = if calm { 3.0 } else { 0.8 };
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

    #[test]
    fn everything_that_is_asked_for_is_there() {
        let (m, c) = (manifest(), Content::game().unwrap());
        let has = |n: &str| assert!(find(&m, n).is_some(), "{n}");
        for f in &c.foes {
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
        has("event/mute_peal");
        (0..4).for_each(|r| has(of_drop(r)));
        for x in [
            Mood::Title,
            Mood::Explore,
            Mood::Combat,
            Mood::Boss,
            Mood::BossLate,
            Mood::Victory,
            Mood::Defeat,
        ] {
            for (a, b) in [
                ("cloister", "wheelbearer"),
                ("rowanfall", "old_harrow"),
                ("saltmere", "tidewife"),
            ] {
                has(&piece(x, a, b));
            }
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
    fn the_music_changes_on_a_beat() {
        let (m, mut d) = (manifest(), Director::default());
        let of = |x| piece(x, "cloister", "wheelbearer");
        let (quiet, fight) = (of(Mood::Explore), of(Mood::Combat));
        assert!(d.step(0.016, &quiet, &m, 3.0).is_some());
        let (first, beat) = (0.42, 60.0 / 72.0);
        let mut pos = 20.0;
        let change = loop {
            pos += 0.016;
            if let Some(c) = d.step(0.016, &fight, &m, pos) {
                break c;
            }
            assert!(pos < 21.0);
        };
        let off = (pos + (0.41 - change.from) - first) / beat;
        assert!((off - off.round()).abs() * beat < 0.002, "{off}");
        // A short pause between two groups does not change it.
        for _ in 0..100 {
            assert_eq!(d.step(0.016, &quiet, &m, pos), None);
        }
        assert_eq!(d.step(0.016, &fight, &m, pos), None);
        assert_eq!(d.now, fight);
    }
}
