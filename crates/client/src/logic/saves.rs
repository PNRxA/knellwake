//! The characters on this computer. One file each; a damaged one falls back to the one before. Only one running game has
//! them at a time (`Lock`), and what somebody else has changed in the meantime is never written over (`put`).

use std::collections::{BTreeMap, HashMap};
use std::fs::{File, TryLockError};
use std::hash::{DefaultHasher, Hash, Hasher};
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

/// Only what the fonts have.
pub fn in_names(c: char) -> bool {
    c.is_ascii_alphanumeric() || " -'àäèéêöü".contains(c)
}

/// Only what can be in a name, and not too long.
pub fn tidy_name(typed: &str) -> String {
    let ok = |c: &char| in_names(*c);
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

/// A file as we know it. (By its text as well: some drives round the time later, and some programs only touch it.)
type Known = HashMap<PathBuf, (Stamp, u64)>;

fn sum(text: &str) -> u64 {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    h.finish()
}

/// Whether a running game has this folder. The system lets go of it when the program ends, however that comes.
enum Lock {
    /// Ours for as long as this file is open.
    Ours { _file: File },
    /// Another window of the game has it.
    Theirs,
    /// Nothing can be locked here (some network drives): then without.
    None,
}

impl Lock {
    fn take(dir: &Path) -> Self {
        let open = || {
            std::fs::create_dir_all(dir)?;
            let mut how = File::options();
            how.read(true).write(true).create(true).truncate(false);
            how.open(dir.join("in-use.lock"))
        };
        let Ok(file) = open() else {
            return Self::None;
        };
        match file.try_lock() {
            Ok(()) => Self::Ours { _file: file },
            Err(TryLockError::WouldBlock) => Self::Theirs,
            Err(TryLockError::Error(_)) => Self::None,
        }
    }
}

pub const RUNNING: &str = "Knellwake is already running. Close the other window first.";

/// What is to be written, and what is there.
#[derive(Default)]
struct Desk {
    /// By place; only the latest of each.
    waiting: BTreeMap<usize, Box<Character>>,
    /// Somebody is writing, here or on a thread of its own.
    busy: bool,
    troubles: Vec<String>,
    /// Files that were read or written by us and found good, as they were then.
    good: Known,
    /// Characters whose file somebody else has changed since we read it, and where ours is kept from then on.
    apart: HashMap<PathBuf, PathBuf>,
}

pub struct Saves {
    dir: PathBuf,
    lock: Lock,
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
        let dir = dir.join("characters");
        Self {
            lock: Lock::take(&dir),
            dir,
            desk: Arc::default(),
        }
    }

    /// Another window of the game has the characters: this one neither reads nor writes them.
    pub fn shut(&self) -> bool {
        matches!(self.lock, Lock::Theirs)
    }

    /// Looks whether the other one has gone.
    pub fn try_again(&mut self) {
        if self.shut() {
            self.lock = Lock::take(&self.dir);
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
        if self.shut() {
            return d.troubles.push(RUNNING.into());
        }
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
                let (mut good, mut apart) =
                    (std::mem::take(&mut d.good), std::mem::take(&mut d.apart));
                drop(d);
                let path = path(&dir, slot);
                // (Told once, not with every save.)
                let told = apart.contains_key(&path);
                let done = put(&path, &c, &mut good, &mut apart);
                let mut d = open(&desk);
                (d.good, d.apart) = (good, apart);
                d.troubles.extend(done.err().filter(|_| !told));
            }
        };
        let name = std::thread::Builder::new().name("saves".into());
        if name.spawn(work).is_err() {
            // (No thread to be had: then here and now.)
            let mut d = open(&self.desk);
            d.busy = false;
            let waiting = std::mem::take(&mut d.waiting);
            let d = &mut *d;
            for (slot, c) in waiting {
                let done = put(&self.path(slot), &c, &mut d.good, &mut d.apart);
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
        if self.shut() {
            return Place::Unreadable("Another window has it".into());
        }
        let mut d = self.quiet();
        let path = self.path(slot);
        let old = files::older(&path);
        d.apart.remove(&path);
        let mut read = |p: &Path| know(p, &mut d.good);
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

    /// Somebody new, in a place where nobody is: not only when we last looked.
    pub fn create(&self, slot: usize, c: &Character) -> Result<(), String> {
        match self.load(slot) {
            Place::Free => self.store(slot, c),
            _ if self.shut() => Err(RUNNING.into()),
            _ => Err("somebody has this place by now".into()),
        }
    }

    /// Here and now, for when something else depends on it: it is on the disk once this is over.
    pub fn store(&self, slot: usize, c: &Character) -> Result<(), String> {
        if self.shut() {
            return Err(RUNNING.into());
        }
        // (What waits is older than this.)
        open(&self.desk).waiting.remove(&slot);
        let mut d = self.quiet();
        let d = &mut *d;
        put(&self.path(slot), c, &mut d.good, &mut d.apart)
    }

    /// The files are only renamed, so that a mistake can be mended by hand.
    pub fn remove(&self, slot: usize) -> Result<(), String> {
        if self.shut() {
            return Err(RUNNING.into());
        }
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

/// Reads it, and remembers it as it is now.
fn know(path: &Path, good: &mut Known) -> Result<Character, Bad> {
    // (Before reading: whatever comes in between is seen as a change.)
    let now = stamp(path);
    let text = std::fs::read_to_string(path).map_err(|_| Bad::Broken)?;
    let c = parse(&text)?;
    good.extend(now.map(|s| (path.to_owned(), (s, sum(&text)))));
    Ok(c)
}

/// Never writes over something this version can't read: a newer character stops it, a damaged file is set aside first. Nor
/// over what somebody else has put there since we read it: that one stays, and ours goes beside it, now and from then on. A
/// file that is still as we have left it need not be read again.
fn put(
    path: &Path,
    c: &Character,
    good: &mut Known,
    apart: &mut HashMap<PathBuf, PathBuf>,
) -> Result<(), String> {
    let text = serde_json::to_string_pretty(c).map_err(|e| e.to_string())?;
    let old = files::older(path);
    for p in [path, &old] {
        let now = stamp(p);
        if now.is_none() || now == good.get(p).map(|k| k.0) {
            continue;
        }
        let there = std::fs::read_to_string(p).ok();
        let same = |t: &String| good.get(p).is_some_and(|k| k.1 == sum(t));
        if there.as_ref().is_some_and(same) {
            continue;
        }
        match there.map_or(Err(Bad::Broken), |t| parse(&t)) {
            Err(Bad::Newer) => {
                return Err("this place holds a character of a newer version".into());
            }
            Err(Bad::Broken) => set_aside(p, "damaged")?,
            Ok(_) if p == path && !apart.contains_key(path) => {
                let stem = path.file_stem().unwrap_or_default().to_string_lossy();
                let free =
                    (1..10_000).map(|i| path.with_file_name(format!("{stem}-ours-{i}.json")));
                let to = free.into_iter().find(|p| !p.exists());
                apart.insert(path.to_owned(), to.ok_or("no free name")?);
            }
            Ok(_) => {}
        }
    }
    if let Some(to) = apart.get(path) {
        files::write(to, &text).map_err(|e| e.to_string())?;
        let name = to.file_name().unwrap_or_default().to_string_lossy();
        return Err(format!(
            "something else has changed this warden's file. That one is left as it is, and yours is kept beside it: {name}"
        ));
    }
    good.remove(&old);
    let before = good.remove(path).map_or(0, |k| k.1);
    files::write(path, &text).map_err(|e| e.to_string())?;
    good.extend(stamp(path).map(|s| (path.to_owned(), (s, sum(&text)))));
    good.extend(stamp(&old).map(|s| (old, (s, before))));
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
fn parse(text: &str) -> Result<Character, Bad> {
    use serde_json::Value;
    let whole: Value = serde_json::from_str(text).map_err(|_| Bad::Broken)?;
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
        // (The steps of the story are renamed by `Save` itself.)
        let mut heard = Vec::with_capacity(c.heard.len());
        for k in &c.heard {
            let k = knell_sim::name_now(k).into_owned();
            if !heard.contains(&k) {
                heard.push(k);
            }
        }
        c.heard = heard;
        for (k, bits) in std::mem::take(&mut c.seen) {
            let k = knell_sim::name_now(&k).into_owned();
            c.seen.entry(k).or_insert(bits);
        }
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

    #[test]
    fn only_one_window_has_the_characters() {
        let dir = files::scratch("two");
        let one = Saves::new(&dir);
        let c = Character::new("Ada", 0);
        one.store(0, &c).unwrap();
        let text = std::fs::read_to_string(one.path(0)).unwrap();
        let mut two = Saves::new(&dir);
        assert!(!one.shut() && two.shut());
        // It neither shows, writes, makes nor removes any.
        assert!(two.all().iter().all(|p| matches!(p, Place::Unreadable(_))));
        let other = Character::new("Bryn", 1);
        assert!(two.store(0, &other).is_err() && two.create(1, &other).is_err());
        assert!(two.remove(0).is_err());
        two.later(0, other);
        assert_eq!(two.troubles(), [RUNNING]);
        assert_eq!(std::fs::read_to_string(one.path(0)).unwrap(), text);
        two.try_again();
        assert!(two.shut());
        drop(one);
        two.try_again();
        assert!(!two.shut());
        assert_eq!(two.load(0), Place::Taken(Box::new(c)));
        // Another folder is another matter.
        assert!(!Saves::new(&dir.join("elsewhere")).shut());
        std::fs::remove_dir_all(dir).ok();
    }

    /// The other game is another program, which is killed in the middle of it.
    #[test]
    fn a_game_that_was_killed_shuts_nobody_out() {
        const WHERE: &str = "KNELL_TEST_HOLDS";
        if let Some(dir) = std::env::var_os(WHERE) {
            let s = Saves::new(Path::new(&dir));
            s.store(0, &Character::new("Ada", 0)).unwrap();
            std::thread::sleep(std::time::Duration::from_secs(60));
            return;
        }
        let dir = files::scratch("killed");
        let me = std::env::current_exe().unwrap();
        let name = "logic::saves::tests::a_game_that_was_killed_shuts_nobody_out";
        let mut child = std::process::Command::new(me)
            .args([name, "--exact"])
            .env(WHERE, &dir)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let file = dir.join("characters/warden-1.json");
        for _ in 0..600 {
            if file.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let mut s = Saves::new(&dir);
        let shut = s.shut();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(shut);
        s.try_again();
        assert!(!s.shut() && matches!(s.load(0), Place::Taken(_)));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn where_nothing_can_be_locked_one_plays_all_the_same() {
        let dir = files::scratch("no-lock");
        // (A folder where the file of the lock should be.)
        std::fs::create_dir_all(dir.join("characters/in-use.lock")).unwrap();
        let s = Saves::new(&dir);
        assert!(matches!(s.lock, Lock::None) && !s.shut());
        s.create(0, &Character::new("Ada", 0)).unwrap();
        assert!(matches!(s.load(0), Place::Taken(_)));
        std::fs::remove_dir_all(dir).ok();
    }

    /// Without a lock, or by hand: a character that somebody else has written stays, and nothing of ours is lost either.
    #[test]
    fn what_somebody_else_has_written_is_not_written_over() {
        let dir = files::scratch("theirs");
        let s = Saves::new(&dir);
        let mut ours = Character::new("Ada", 0);
        s.store(0, &ours).unwrap();
        ours.played = 5.0;
        s.store(0, &ours).unwrap();
        let mut theirs = ours.clone();
        theirs.played = 36_000.0;
        let text = serde_json::to_string_pretty(&theirs).unwrap();
        std::fs::write(s.path(0), &text).unwrap();
        for played in [6.0, 7.0, 8.0] {
            ours.played = played;
            s.later(0, ours.clone());
            drop(s.quiet());
        }
        // Said once.
        let told = s.troubles();
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].contains("warden-1-ours-1.json"));
        ours.played = 9.0;
        assert!(s.store(0, &ours).is_err(), "nothing may rely on it");
        assert_eq!(std::fs::read_to_string(s.path(0)).unwrap(), text);
        let old = std::fs::read_to_string(files::older(&s.path(0))).unwrap();
        assert_eq!(parse(&old).ok().unwrap().played, 0.0);
        let beside = std::fs::read_to_string(s.dir.join("warden-1-ours-1.json")).unwrap();
        assert_eq!(parse(&beside).ok(), Some(ours.clone()));
        // Whoever begins again has the one that is there, and goes on with it.
        assert_eq!(s.load(0), Place::Taken(Box::new(theirs.clone())));
        theirs.played += 1.0;
        s.store(0, &theirs).unwrap();
        assert_eq!(s.load(0), Place::Taken(Box::new(theirs)));
        // Never read, and somebody is there: the same.
        std::fs::copy(s.path(0), s.path(4)).unwrap();
        assert!(s.store(4, &ours).is_err());
        assert!(s.create(4, &ours).is_err());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_file_that_was_only_touched_is_still_ours() {
        let dir = files::scratch("touched");
        let s = Saves::new(&dir);
        let mut c = Character::new("Ada", 0);
        s.store(0, &c).unwrap();
        let f = File::options().write(true).open(s.path(0)).unwrap();
        f.set_modified(SystemTime::UNIX_EPOCH).unwrap();
        drop(f);
        c.played = 1.0;
        s.store(0, &c).unwrap();
        assert_eq!(s.load(0), Place::Taken(Box::new(c)));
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
        // Its entry has an older name, and still shows its cup.
        let game = knell_sim::Content::game().unwrap();
        assert_eq!(super::super::fame::cups(&game.foes, &c.felled), 1);
        s.store(0, &c).unwrap();
        assert_eq!(s.load(0), Place::Taken(c));
        std::fs::remove_dir_all(dir).ok();
    }

    /// A warden of 0.1.2 at the end of the second act, as a file: the diary, the maps and the story are all there under the names of
    /// today, the file of before is kept beside it, and the new one is read as it is.
    #[test]
    fn a_warden_from_before_the_new_names_keeps_everything() {
        // (The last two have been through the third act, which no release has yet: crates/sim/tests/renamed.rs.)
        let (game, all) = (Content::game().unwrap(), Content::everything().unwrap());
        for (game, text, steps, fallen) in [
            (
                &game,
                include_str!("../../tests/saves/v5-act2-end.json"),
                48,
                2,
            ),
            (&game, include_str!("../../tests/saves/v5.json"), 5, 0),
            (&all, include_str!("../../tests/saves/v5-act3.json"), 65, 3),
            (&all, include_str!("../../tests/saves/v7-act3.json"), 65, 3),
        ] {
            let dir = files::scratch("names");
            let s = Saves::new(&dir);
            std::fs::create_dir_all(s.dir.clone()).unwrap();
            std::fs::write(s.path(0), text).unwrap();
            let old: serde_json::Value = serde_json::from_str(text).unwrap();
            let Place::Taken(c) = s.load(0) else {
                panic!("a warden of 0.1.2 can't be read any more")
            };
            assert_eq!(c.save.story.len(), steps);
            assert_eq!(super::super::fame::cups(&game.foes, &c.felled), fallen);
            let many = |k: &str| old[k].as_array().map_or(0, Vec::len);
            assert_eq!(c.heard.len(), many("heard"));
            assert!(c.heard.iter().all(|k| game.texts.contains_key(k)));
            let seen = old["seen"].as_object().unwrap();
            assert_eq!(c.seen.len(), seen.len());
            for (k, bits) in seen {
                let now = &c.seen[&*knell_sim::name_now(k)];
                assert!(bits.as_array().unwrap().iter().eq(now.iter()), "{k}");
            }
            for k in c.seen.keys() {
                let a = game.area_by_key(k).expect(k);
                assert!(
                    super::super::atlas::has_seen(&c.seen, a, a.def.start),
                    "{k}"
                );
            }
            let things = |k: &str| old["save"][k].as_array().unwrap().len();
            assert_eq!(
                (c.save.worn.len(), c.save.pack.len()),
                (things("worn"), things("pack"))
            );
            s.store(0, &c).unwrap();
            assert_eq!(s.load(0), Place::Taken(c));
            let before = std::fs::read_to_string(files::older(&s.path(0))).unwrap();
            assert_eq!(before, text);
            std::fs::remove_dir_all(dir).ok();
        }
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
