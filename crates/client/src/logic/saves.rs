//! The characters on this computer. One file each; a damaged one falls back to the one before.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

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

/// Size of a file, and when it was last written.
type Stamp = (u64, SystemTime);

fn stamp(path: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.len(), m.modified().ok()?))
}

/// What is to be written, and what is there.
#[derive(Default)]
struct Desk {
    /// By place; only the latest of each.
    waiting: BTreeMap<usize, Box<Character>>,
    /// Somebody is writing, here or on a thread of its own.
    busy: bool,
    troubles: Vec<String>,
    /// Files that were read or written by us and found good, as they were then.
    good: HashMap<PathBuf, Stamp>,
}

pub struct Saves {
    dir: PathBuf,
    desk: Arc<(Mutex<Desk>, Condvar)>,
}

fn open(desk: &(Mutex<Desk>, Condvar)) -> MutexGuard<'_, Desk> {
    desk.0.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Drop for Saves {
    fn drop(&mut self) {
        drop(self.quiet());
    }
}

impl Saves {
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.join("characters"),
            desk: Arc::default(),
        }
    }

    /// When everything that was to be written is.
    fn quiet(&self) -> MutexGuard<'_, Desk> {
        let mut d = open(&self.desk);
        while d.busy {
            d = self.desk.1.wait(d).unwrap_or_else(PoisonError::into_inner);
        }
        d
    }

    /// Writes it on another thread, so that nobody has to wait for the disk. What is asked for in the meantime is written
    /// after it, and only the latest. Whether it worked: `troubles`.
    pub fn later(&self, slot: usize, c: Character) {
        let mut d = open(&self.desk);
        d.waiting.insert(slot, Box::new(c));
        if std::mem::replace(&mut d.busy, true) {
            return;
        }
        drop(d);
        let (desk, dir) = (self.desk.clone(), self.dir.clone());
        let work = move || {
            loop {
                let mut d = open(&desk);
                let Some((slot, c)) = d.waiting.pop_first() else {
                    d.busy = false;
                    desk.1.notify_all();
                    return;
                };
                let mut good = std::mem::take(&mut d.good);
                drop(d);
                let done = put(&path(&dir, slot), &c, &mut good);
                let mut d = open(&desk);
                d.good = good;
                d.troubles.extend(done.err());
            }
        };
        let name = std::thread::Builder::new().name("saves".into());
        if name.spawn(work).is_err() {
            // (No thread to be had: then here and now.)
            let mut d = open(&self.desk);
            d.busy = false;
            let waiting = std::mem::take(&mut d.waiting);
            for (slot, c) in waiting {
                let done = put(&self.path(slot), &c, &mut d.good);
                d.troubles.extend(done.err());
            }
        }
    }

    /// What has gone wrong on the other thread since we last asked.
    pub fn troubles(&self) -> Vec<String> {
        std::mem::take(&mut open(&self.desk).troubles)
    }

    fn path(&self, slot: usize) -> PathBuf {
        path(&self.dir, slot)
    }

    pub fn load(&self, slot: usize) -> Place {
        let _all = self.quiet();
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

    /// Here and now, for when something else depends on it: it is on the disk once this is over.
    pub fn store(&self, slot: usize, c: &Character) -> Result<(), String> {
        // (What waits is older than this.)
        open(&self.desk).waiting.remove(&slot);
        let mut d = self.quiet();
        put(&self.path(slot), c, &mut d.good)
    }

    /// The files are only renamed, so that a mistake can be mended by hand.
    pub fn remove(&self, slot: usize) -> Result<(), String> {
        open(&self.desk).waiting.remove(&slot);
        let _all = self.quiet();
        let path = self.path(slot);
        for p in [files::older(&path), path] {
            if p.exists() {
                set_aside(&p, "removed")?;
            }
        }
        Ok(())
    }
}

fn path(dir: &Path, slot: usize) -> PathBuf {
    dir.join(format!("warden-{}.json", slot + 1))
}

/// Never writes over something this version can't read: a newer character stops it, a damaged file is set aside first. A
/// file that is still as we have left it need not be read again.
fn put(path: &Path, c: &Character, good: &mut HashMap<PathBuf, Stamp>) -> Result<(), String> {
    let old = files::older(path);
    for p in [path, &old] {
        let now = stamp(p);
        if now.is_some() && good.get(p) == now.as_ref() {
            continue;
        }
        match read(p) {
            Err(Bad::Newer) => {
                return Err("this place holds a character of a newer version".into());
            }
            Err(Bad::Broken) if p.exists() => set_aside(p, "damaged")?,
            _ => {}
        }
    }
    good.remove(path);
    good.remove(&old);
    let text = serde_json::to_string_pretty(c).map_err(|e| e.to_string())?;
    files::write(path, &text).map_err(|e| e.to_string())?;
    for p in [path, &old] {
        good.extend(stamp(p).map(|s| (p.to_owned(), s)));
    }
    Ok(())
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
    use knell_sim::Content;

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

    fn things(c: &Content, n: usize) -> Vec<Item> {
        let mut rng = knell_sim::geom::Rng::new(1);
        let one = |i: usize| knell_sim::loot::roll(&c.loot, 9, (i % 5, 1.0), &mut rng);
        (0..n).filter_map(one).collect()
    }

    /// How long it takes with as many as people will have, and with far more:
    /// `cargo test --release much_can -- --nocapture`
    #[test]
    fn much_can_be_kept() {
        let c = Content::game().unwrap();
        for n in [250, 5000] {
            let dir = files::scratch("much");
            let s = Saves::new(&dir);
            let mut one = Character::new("Cass", 0);
            (one.save.pack, one.save.stash) = (things(&c, n), things(&c, n));
            s.store(0, &one).unwrap();
            let clock = std::time::Instant::now;
            let from = clock();
            s.later(0, one.clone());
            let asked = from.elapsed();
            drop(s.quiet());
            let written = from.elapsed();
            let from = clock();
            s.store(0, &one).unwrap();
            let now = from.elapsed();
            let from = clock();
            assert_eq!(s.load(0), Place::Taken(Box::new(one)));
            println!(
                "{} things: asked for in {asked:?}, there after {written:?}; at once {now:?}; read in {:?}",
                2 * n,
                from.elapsed()
            );
            std::fs::remove_dir_all(dir).ok();
        }
    }

    #[test]
    fn the_latest_is_what_is_there() {
        let dir = files::scratch("later");
        let s = Saves::new(&dir);
        let mut c = Character::new("Dorn", 0);
        for n in 1..=200 {
            c.played = f64::from(n);
            match n % 7 {
                0 => s.store(n as usize % 3, &c).unwrap(),
                _ => s.later(n as usize % 3, c.clone()),
            }
        }
        for slot in 0..3 {
            let Place::Taken(c) = s.load(slot) else {
                panic!("lost")
            };
            assert_eq!(c.played as usize % 3, slot);
            assert!(c.played > 197.0);
        }
        // Whoever ends the game does not end it before all is written.
        c.played = 999.0;
        s.later(0, c.clone());
        drop(s);
        let s = Saves::new(&dir);
        assert_eq!(s.load(0), Place::Taken(Box::new(c)));
        assert!(s.troubles().is_empty());
        std::fs::remove_dir_all(dir).ok();
    }

    /// Not to read the files again each time must not mean to write over what somebody else has put there.
    #[test]
    fn what_was_changed_in_between_is_looked_at_again() {
        let dir = files::scratch("between");
        let s = Saves::new(&dir);
        let c = Character::new("Bryn", 0);
        for _ in 0..3 {
            s.store(0, &c).unwrap();
        }
        let ours = std::fs::read_to_string(s.path(0)).unwrap();
        let newer = ours.replace("\"version\": 1,", "\"version\": 9,");
        assert_eq!(ours.len(), newer.len());
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::fs::write(s.path(0), &newer).unwrap();
        assert!(s.store(0, &c).is_err());
        s.later(0, c.clone());
        drop(s.quiet());
        assert_eq!(s.troubles().len(), 1);
        assert_eq!(std::fs::read_to_string(s.path(0)).unwrap(), newer);
        // A damaged one is set aside, now as before.
        std::fs::write(s.path(0), "half").unwrap();
        s.store(0, &c).unwrap();
        let aside = std::fs::read_dir(s.dir.clone()).unwrap();
        let aside = aside.filter(|f| {
            f.as_ref()
                .unwrap()
                .path()
                .to_string_lossy()
                .contains("damaged")
        });
        assert_eq!(aside.count(), 1);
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
