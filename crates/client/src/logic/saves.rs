//! The characters on this computer. One file each; a damaged one falls back to the one before.

use std::path::{Path, PathBuf};

use knell_protocol::Text;
use knell_sim::Save;
use serde::{Deserialize, Serialize};

use super::files;

pub const SLOTS: usize = 6;
/// Goes up when old files have to be read differently.
const VERSION: u32 = 1;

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
}

impl Character {
    pub fn new(name: &str, cloak: u8) -> Self {
        let mut save = Save::default();
        let name = tidy_name(name);
        save.sheet.name = Text::new(if name.is_empty() { "Warden" } else { &name });
        save.sheet.level = 1;
        save.sheet.look[0] = cloak & 3;
        Self {
            version: VERSION,
            save,
            played: 0.0,
            felled: Vec::new(),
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
        match read(&path) {
            Ok(c) => Place::Taken(Box::new(c)),
            Err(Bad::Newer) => Place::Unreadable("Made by a newer version of the game".into()),
            Err(Bad::Broken) => match read(&old) {
                Ok(c) => Place::Taken(Box::new(c)),
                Err(_) => Place::Unreadable("Damaged".into()),
            },
        }
    }

    pub fn all(&self) -> Vec<Place> {
        (0..SLOTS).map(|i| self.load(i)).collect()
    }

    pub fn store(&self, slot: usize, c: &Character) -> Result<(), String> {
        let path = self.path(slot);
        if matches!(read(&path), Err(Bad::Newer)) {
            return Err("this place holds a character of a newer version".into());
        }
        let text = serde_json::to_string_pretty(c).map_err(|e| e.to_string())?;
        files::write(&path, &text).map_err(|e| e.to_string())
    }

    /// The file is only renamed, so that a mistake can be mended by hand.
    pub fn remove(&self, slot: usize) -> Result<(), String> {
        let path = self.path(slot);
        std::fs::remove_file(files::older(&path)).ok();
        std::fs::rename(&path, path.with_extension("removed")).map_err(|e| e.to_string())
    }
}

enum Bad {
    Newer,
    Broken,
}

fn read(path: &Path) -> Result<Character, Bad> {
    #[derive(Deserialize)]
    struct Head {
        version: u32,
    }
    let text = std::fs::read_to_string(path).map_err(|_| Bad::Broken)?;
    let head: Head = serde_json::from_str(&text).map_err(|_| Bad::Broken)?;
    if head.version > VERSION {
        return Err(Bad::Newer);
    }
    serde_json::from_str(&text).map_err(|_| Bad::Broken)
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
}
