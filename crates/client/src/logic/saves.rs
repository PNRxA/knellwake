//! The characters on this computer. One file each; a damaged one falls back to the one before.

use std::path::{Path, PathBuf};

use knell_protocol::Text;
use knell_sim::Save;
use serde::{Deserialize, Serialize};

use super::atlas::Seen;
use super::files;

pub const SLOTS: usize = 6;
/// Goes up when old files have to be read differently.
const VERSION: u32 = 1;
/// The newest `Save` inside that this version of the game knows. (The first ones had no number.)
const SAVE: u64 = knell_sim::SAVE_VERSION as u64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Character {
    pub version: u32,
    pub save: Save,
    /// Seconds.
    #[serde(default)]
    pub played: f64,
    /// Bosses of the areas that have fallen, by key.
    #[serde(default)]
    pub felled: Vec<String>,
    /// What was said to them or read by them, by key of the text, in this order: the diary.
    #[serde(default)]
    pub heard: Vec<String>,
    /// What they have seen of each area, for the map.
    #[serde(default)]
    pub seen: Seen,
}

impl Character {
    /// `look`: the first byte of `Sheet::look` (`view::outfit`).
    pub fn new(name: &str, look: u8) -> Self {
        let mut save = Save::default();
        let name = tidy_name(name);
        save.sheet.name = Text::new(if name.is_empty() { "Warden" } else { &name });
        save.sheet.level = 1;
        save.sheet.look[0] = look;
        Self {
            version: VERSION,
            save,
            played: 0.0,
            felled: Vec::new(),
            heard: Vec::new(),
            seen: Seen::new(),
        }
    }
}

/// Only what the fonts have, and not too long.
pub fn tidy_name(typed: &str) -> String {
    let ok = |c: &char| c.is_ascii_alphanumeric() || " -'àäèéêöü".contains(*c);
    let s: String = typed.trim_start().chars().filter(ok).take(16).collect();
    s.trim_end().to_owned()
}

#[derive(Debug, Clone, PartialEq)]
pub enum Place {
    Free,
    Taken(Box<Character>),
    /// Something is there that this version can't read. It is never written over.
    Unreadable(String),
}

pub struct Saves {
    dir: PathBuf,
}

impl Saves {
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.join("characters"),
        }
    }

    fn path(&self, slot: usize) -> PathBuf {
        self.dir.join(format!("warden-{}.json", slot + 1))
    }

    pub fn load(&self, slot: usize) -> Place {
        let path = self.path(slot);
        let old = files::older(&path);
        if !path.exists() && !old.exists() {
            return Place::Free;
        }
        let newer = || Place::Unreadable("Made by a newer version of the game".into());
        match read(&path) {
            Ok(c) => Place::Taken(Box::new(c)),
            Err(Bad::Newer) => newer(),
            Err(Bad::Broken) => match read(&old) {
                Ok(c) => Place::Taken(Box::new(c)),
                Err(Bad::Newer) => newer(),
                Err(Bad::Broken) => Place::Unreadable("Damaged".into()),
            },
        }
    }

    pub fn all(&self) -> Vec<Place> {
        (0..SLOTS).map(|i| self.load(i)).collect()
    }

    /// Never writes over something this version can't read: a newer character stops it, a damaged file is set aside first.
    pub fn store(&self, slot: usize, c: &Character) -> Result<(), String> {
        let path = self.path(slot);
        let old = files::older(&path);
        for p in [&path, &old] {
            match read(p) {
                Err(Bad::Newer) => {
                    return Err("this place holds a character of a newer version".into());
                }
                Err(Bad::Broken) if p.exists() => set_aside(p, "damaged")?,
                _ => {}
            }
        }
        let text = serde_json::to_string_pretty(c).map_err(|e| e.to_string())?;
        files::write(&path, &text).map_err(|e| e.to_string())
    }

    /// The files are only renamed, so that a mistake can be mended by hand.
    pub fn remove(&self, slot: usize) -> Result<(), String> {
        let path = self.path(slot);
        for p in [files::older(&path), path] {
            if p.exists() {
                set_aside(&p, "removed")?;
            }
        }
        Ok(())
    }
}

/// Gives a file another name that nothing has yet.
fn set_aside(path: &Path, why: &str) -> Result<(), String> {
    let free = (1..10_000).map(|i| path.with_extension(format!("{why}-{i}")));
    let to = free
        .into_iter()
        .find(|p| !p.exists())
        .ok_or("no free name")?;
    std::fs::rename(path, to).map_err(|e| format!("a file could not be set aside: {e}"))
}

enum Bad {
    Newer,
    Broken,
}

/// Newer is what says so, outside or in the save itself, and also what has something in it that this version would lose by
/// writing it again.
fn read(path: &Path) -> Result<Character, Bad> {
    use serde_json::Value;
    let text = std::fs::read_to_string(path).map_err(|_| Bad::Broken)?;
    let whole: Value = serde_json::from_str(&text).map_err(|_| Bad::Broken)?;
    let outer = whole.get("version").and_then(Value::as_u64);
    let inner = whole.pointer("/save/version").and_then(Value::as_u64);
    if outer.ok_or(Bad::Broken)? > u64::from(VERSION) || inner.unwrap_or(0) > SAVE {
        return Err(Bad::Newer);
    }
    let c: Character = serde_json::from_value(whole.clone()).map_err(|_| Bad::Broken)?;
    // (The first builds entered the place instead of the boss.)
    let renamed = |mut c: Character| {
        for f in c.felled.iter_mut().filter(|f| *f == "cloister") {
            *f = "wheelbearer".into();
        }
        c.felled.dedup();
        c
    };
    // (An older save has been brought up to date by reading it and looks different for that reason.)
    if inner != Some(SAVE) {
        return Ok(renamed(c));
    }
    let again = serde_json::to_value(&c).map_err(|_| Bad::Broken)?;
    if loses(&whole, &again) {
        return Err(Bad::Newer);
    }
    Ok(renamed(c))
}

/// Whether `a` has a field that `b` lacks.
fn loses(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value;
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            a.iter().any(|(k, v)| b.get(k).is_none_or(|w| loses(v, w)))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() != b.len() || a.iter().zip(b).any(|(v, w)| loses(v, w))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_protocol::{Affix, Item};

    #[test]
    fn a_character_comes_back_as_it_was() {
        let dir = files::scratch("saves");
        let s = Saves::new(&dir);
        assert!(s.all().iter().all(|p| *p == Place::Free));
        let mut c = Character::new("  Ada <b> of the far too long name", 2);
        assert_eq!(&*c.save.sheet.name, "Ada b of the far");
        c.save.pack.push(Item {
            base: 1,
            rarity: 2,
            level: 3,
            affixes: [Affix { id: 1, value: 4 }].into_iter().collect(),
            relic: 0,
        });
        s.store(3, &c).unwrap();
        assert_eq!(s.load(3), Place::Taken(Box::new(c.clone())));
        s.remove(3).unwrap();
        assert_eq!(s.load(3), Place::Free);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_damaged_file_falls_back_and_a_newer_one_is_left_alone() {
        let dir = files::scratch("damaged");
        let s = Saves::new(&dir);
        let mut c = Character::new("Bryn", 0);
        s.store(0, &c).unwrap();
        c.played = 9.0;
        s.store(0, &c).unwrap();
        std::fs::write(s.path(0), "{\"version\": 1, \"sa").unwrap();
        let Place::Taken(old) = s.load(0) else {
            panic!("lost")
        };
        assert_eq!(old.played, 0.0);
        std::fs::write(s.path(1), "{\"version\": 99}").unwrap();
        assert!(matches!(s.load(1), Place::Unreadable(_)));
        assert!(s.store(1, &c).is_err());
        assert!(
            std::fs::read_to_string(s.path(1)).unwrap().contains("99"),
            "written over"
        );
        std::fs::remove_dir_all(dir).ok();
    }

    /// What the first test build wrote has to be readable for ever: never change this file.
    #[test]
    fn the_first_characters_are_still_read() {
        let dir = files::scratch("first");
        let s = Saves::new(&dir);
        std::fs::create_dir_all(s.dir.clone()).unwrap();
        std::fs::write(s.path(0), include_str!("../../tests/saves/v1.json")).unwrap();
        let Place::Taken(c) = s.load(0) else {
            panic!("a character of the first build can't be read any more")
        };
        assert_eq!((&*c.save.sheet.name, c.save.sheet.level), ("Ada", 4));
        assert_eq!((c.save.worn.len(), c.save.pack.len()), (1, 2));
        assert_eq!(c.played, 1234.5);
        // Its entry has an older name, and still shows its bell.
        let game = knell_sim::Content::game().unwrap();
        assert_eq!(super::super::fame::bells(&game.foes, &c.felled), 1);
        s.store(0, &c).unwrap();
        assert_eq!(s.load(0), Place::Taken(c));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn nothing_that_can_not_be_read_is_ever_lost() {
        let dir = files::scratch("kept");
        let s = Saves::new(&dir);
        let c = Character::new("Cass", 1);
        let count = || std::fs::read_dir(&s.dir).unwrap().count();
        // Newer inside, though the outside looks the same; and with a field we don't know.
        let text = serde_json::to_string(&c).unwrap();
        let now = format!("\"version\":{SAVE}");
        let at = text.find("\"save\":{").unwrap();
        let (head, tail) = text.split_at(at);
        let inner = format!("{head}{}", tail.replacen(&now, "\"version\":99", 1));
        let field = format!(
            "{head}{}",
            tail.replacen(&now, &format!("{now},\"unheard_of\":[1]"), 1)
        );
        assert!(inner != text && field != text);
        for (slot, t) in [inner, field].into_iter().enumerate() {
            s.store(slot, &c).unwrap();
            std::fs::write(s.path(slot), &t).unwrap();
            assert!(matches!(s.load(slot), Place::Unreadable(w) if w.contains("newer")));
            assert!(s.store(slot, &c).is_err());
            assert_eq!(std::fs::read_to_string(s.path(slot)).unwrap(), t);
            // Also when only the older copy is left.
            std::fs::rename(s.path(slot), files::older(&s.path(slot))).unwrap();
            assert!(matches!(s.load(slot), Place::Unreadable(_)));
            assert!(s.store(slot, &c).is_err());
        }
        // A damaged one is set aside, twice if need be, and removing leaves the files there.
        let before = count();
        for i in 0..2 {
            std::fs::write(s.path(3), format!("torn {i}")).unwrap();
            s.store(3, &c).unwrap();
        }
        let torn = |i: usize| s.path(3).with_extension(format!("damaged-{i}"));
        assert_eq!(std::fs::read_to_string(torn(1)).unwrap(), "torn 0");
        assert_eq!(std::fs::read_to_string(torn(2)).unwrap(), "torn 1");
        assert_eq!(count(), before + 3);
        s.remove(3).unwrap();
        assert_eq!((s.load(3), count()), (Place::Free, before + 3));
        std::fs::remove_dir_all(dir).ok();
    }
}

#[cfg(test)]
mod long {
    use knell_sim::{Content, Hero, Save};

    /// Characters from before the long campaign keep their level, and what they have towards the next one is worth no
    /// more than one level at once.
    #[test]
    fn a_character_of_the_old_table_stays_at_its_level() {
        let c = Content::game().unwrap();
        assert!(c.long(), "the experience of the long campaign counts");
        let x = &c.hero.xp;
        for level in 1..=x.most_level {
            let mut save = Save::default();
            save.sheet.level = level;
            save.xp = (x.first * x.grow.powi(i32::from(level) - 1)).round() - 1.0;
            let mut h = Hero::new(c.clone(), save, 1);
            assert_eq!(h.save.sheet.level, level);
            // (One more, and it is the next level at most.)
            assert!(h.save.xp < h.needed(), "level {level}");
            h.save.xp += 1.0;
            assert!(h.save.xp <= h.needed(), "level {level}");
        }
    }
}
