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

/// Enemies that have no sounds of their own yet borrow, pitched so that they can be told apart.
fn borrow(kind: &str) -> Option<(&'static str, f32)> {
    Some(match kind {
        "pallbearer" => ("penitent", 0.86),
        "candler" => ("mourner", 1.22),
        "stookling" => ("gaunt", 1.3),
        "hurdle_ram" => ("penitent", 0.95),
        "gleaner" => ("mourner", 1.1),
        "pressman" => ("penitent", 0.76),
        "rookwife" => ("mourner", 1.35),
        "rook" => ("gaunt", 1.6),
        "tatterjack" => ("mourner", 0.88),
        "old_harrow" => ("wheelbearer", 0.88),
        _ => return None,
    })
}

/// The sound with this name, or what stands in for it, and the pitch that makes up for it.
pub fn find(m: &Manifest, name: &str) -> Option<(String, f32)> {
    if m.sounds.contains_key(name) {
        return Some((name.to_owned(), 1.0));
    }
    let (kind, what) = name.split_once('/')?;
    let (other, pitch) =
        borrow(kind).unwrap_or((if kind == "wheelbearer" { kind } else { "" }, 1.0));
    let what = match (other, what) {
        ("wheelbearer", "telegraph") => "windup",
        ("wheelbearer", "attack") => "sweep",
        ("wheelbearer", "hurt" | "idle") => "stagger",
        (_, w) => w,
    };
    let name = format!("{other}/{what}");
    m.sounds.contains_key(&name).then_some((name, pitch))
}

/// `what`: telegraph, attack, hurt, death or idle. With the pitch it is to be played at.
pub fn of_foe(kind: &str, what: &str) -> (String, f32) {
    (format!("{kind}/{what}"), 1.0)
}

/// What an attack sounds like when it is announced, and when it lands.
pub fn of_attack(kind: &str, attack: &str) -> ((String, f32), Option<(String, f32)>) {
    let own = |s: &str| (s.to_owned(), 1.0);
    let warns = of_foe(kind, "telegraph");
    let lands = match (kind, attack) {
        ("candler", "embers") => ("hero/proj_shoot".to_owned(), 0.8),
        ("candler", "spill") => ("hero/area_release".to_owned(), 1.2),
        ("candler", "rekindle") => ("world/drop_magic".to_owned(), 0.8),
        ("wheelbearer", "stamp" | "stamp_twice" | "quake" | "skulls") => own("wheelbearer/slam"),
        ("old_harrow", "stamp" | "stamp_hard" | "tremor" | "chaff") => {
            ("old_harrow/slam".into(), 1.0)
        }
        ("old_harrow", "gather" | "blaze") => ("old_harrow/phase".into(), 1.12),
        ("stookling", "flare") => ("hero/area_release".into(), 1.1),
        ("pressman", "cask") => ("hero/proj_impact".into(), 0.75),
        ("wheelbearer", "summons") => ("wheelbearer/phase".to_owned(), 1.12),
        // (The wheel has a loop of its own.)
        ("wheelbearer", "roll") => return (warns, Some(own("wheelbearer/sweep"))),
        _ => of_foe(kind, "attack"),
    };
    (warns, Some(lands))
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
/// Beyond this nothing is heard.
pub const FAR: f32 = 17.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Voice {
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
    voices: Vec<Voice>,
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
        let (name, stands_in) = find(m, name)?;
        let (name, pitch) = (name.as_str(), pitch * stands_in);
        let s = m.sounds.get(name)?;
        let rank = rank(name);
        if far > FAR && rank < 3 {
            return None;
        }
        let before = self.last.get(name).copied();
        if before.is_some_and(|b| now - b.1 < GAP) {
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
        self.voices.push(Voice {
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

impl Mood {
    pub fn sound(self) -> &'static str {
        match self {
            Mood::Title => "music/title",
            Mood::Explore => "music/cloister_explore",
            Mood::Combat => "music/cloister_combat",
            Mood::Boss => "music/wheelbearer",
            Mood::BossLate => "music/wheelbearer_phase2",
            Mood::Victory => "music/victory",
            Mood::Defeat => "music/defeat",
        }
    }
}

/// Seconds until the next beat of a piece that is at `pos`.
pub fn to_beat(pos: f64, first: f64, bpm: f64) -> f64 {
    let beat = 60.0 / bpm;
    let into = (pos - first).rem_euclid(beat);
    if into < 1e-6 { 0.0 } else { beat - into }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Change {
    pub to: Mood,
    /// Where the new piece begins, so that its beat falls on the beat of the old one.
    pub from: f64,
    /// Seconds for the change.
    pub over: f32,
}

/// When which piece is played. A fight has to be over for a while before it is quiet again.
#[derive(Debug, Default)]
pub struct Director {
    pub now: Mood,
    want: Mood,
    since: f32,
}

impl Director {
    /// `pos`: where the piece that is playing is. A change comes on a beat.
    pub fn step(&mut self, dt: f32, want: Mood, m: &Manifest, pos: f64) -> Option<Change> {
        if want != self.want {
            (self.want, self.since) = (want, 0.0);
        }
        self.since += dt;
        if want == self.now {
            return None;
        }
        let calm = (self.now, want) == (Mood::Combat, Mood::Explore);
        if calm && self.since < 5.0 {
            return None;
        }
        let beats = |m: &Sound| Some((m.first_beat_s?, m.bpm?));
        let of = |x: Mood| m.sounds.get(x.sound()).and_then(beats);
        let (mut from, mut over) = (0.0, 1.6);
        if let (Some((first, bpm)), Some((to, _))) = (of(self.now), of(want)) {
            let left = to_beat(pos, first, bpm);
            if left > f64::from(dt) {
                return None;
            }
            from = (to - left).max(0.0);
            over = if calm { 3.0 } else { 0.8 };
        } else if matches!(want, Mood::Victory | Mood::Defeat) {
            over = 0.4;
        }
        self.now = want;
        Some(Change {
            to: want,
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
            for what in ["hurt", "death"] {
                has(&of_foe(&f.key, what).0);
            }
            has(of_blow(&f.key, false, false));
        }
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
            has(x.sound());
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
        assert!(d.step(0.016, Mood::Explore, &m, 3.0).is_some());
        let (first, beat) = (0.42, 60.0 / 72.0);
        let mut pos = 20.0;
        let change = loop {
            pos += 0.016;
            if let Some(c) = d.step(0.016, Mood::Combat, &m, pos) {
                break c;
            }
            assert!(pos < 21.0);
        };
        let off = (pos + (0.41 - change.from) - first) / beat;
        assert!((off - off.round()).abs() * beat < 0.002, "{off}");
        // A short pause between two groups does not change it.
        for _ in 0..100 {
            assert_eq!(d.step(0.016, Mood::Explore, &m, pos), None);
        }
        assert_eq!(d.step(0.016, Mood::Combat, &m, pos), None);
        assert_eq!(d.now, Mood::Combat);
    }
}
