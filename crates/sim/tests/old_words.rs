//! Bells are gone from the game (docs/HUNGER.md). This looks for the words that spoke of them: [`no_old_word_is_left`] in the name and
//! the text of every file that belongs to the project, and [`nobody_speaks_of_bells`] more strictly in all that players read, where
//! nothing rings either.
//!
//! What may stay, and why, is in [`WHOLE`], [`PHRASES`] and [`HERE`].

use std::path::{Path, PathBuf};

use serde_json::Value;

/// Whole words, in any case.
const OLD: &[&str] = &[
    "bell",
    "bells",
    "belfry",
    "belfries",
    "bellbound",
    "carillon",
    "chime",
    "chimed",
    "chimes",
    "chiming",
    "clapper",
    "clappers",
    "ding",
    "dong",
    "founder",
    "foundry",
    "gong",
    "knell",
    "knells",
    "peal",
    "pealed",
    "pealing",
    "peals",
    "rang",
    "ring",
    "ringer",
    "ringers",
    "ringing",
    "rings",
    "rung",
    "toll",
    "tolled",
    "tolling",
    "tolls",
];

/// What may stand anywhere: the name of the crates, and rings that are circles. (`Knellwake` and `bellows` are other words.)
const STAYS: &[&str] = &[
    "knell-client",
    "libknell_client",
    "ring of",
    "salt ring",
    "salt_ring",
    "in a ring",
];

struct Source {
    what: String,
    texts: Vec<String>,
    /// What this one alone may say.
    stays: &'static [&'static str],
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}
fn json(path: &str) -> Value {
    serde_json::from_str(&read(path)).unwrap()
}

/// The values of these fields, however deep.
fn fields(v: &Value, names: &[&str], out: &mut Vec<String>) {
    fn all(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::String(s) => out.push(s.clone()),
            Value::Array(a) => a.iter().for_each(|v| all(v, out)),
            _ => {}
        }
    }
    match v {
        Value::Object(o) => {
            for (k, v) in o {
                if names.contains(&k.as_str()) {
                    all(v, out);
                }
                fields(v, names, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|v| fields(v, names, out)),
        _ => {}
    }
}

/// What stands between quotes in a file of the client and is no key: it has a space in it, or begins with a capital.
fn shown(code: &str) -> Vec<String> {
    // (Tests stand at the end of a file.)
    let code = code.split("#[cfg(test)]").next().unwrap();
    let c: Vec<char> = code.chars().collect();
    let (mut i, mut out) = (0, vec![]);
    while i < c.len() {
        match c[i] {
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            // '"' and '\"'
            '\'' if c.get(i + 2) == Some(&'\'') => i += 2,
            '\'' if c.get(i + 1) == Some(&'\\') => i += 3,
            '"' => {
                let mut s = String::new();
                i += 1;
                while i < c.len() && c[i] != '"' {
                    if c[i] == '\\' {
                        i += 1;
                    }
                    s.extend(c.get(i));
                    i += 1;
                }
                if s.contains(' ') || s.starts_with(char::is_uppercase) {
                    out.push(s);
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for f in std::fs::read_dir(dir).unwrap() {
        let p = f.unwrap().path();
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// Everything that is looked at.
fn sources() -> Vec<Source> {
    let mut all = vec![];
    let mut add = |what: &str, texts, stays| {
        all.push(Source {
            what: what.into(),
            texts,
            stays,
        });
    };
    // (A toll is money there.)
    for (act, stays) in [
        ("act1", &[][..]),
        ("act2", &["the toll board"]),
        ("act3", &[]),
    ] {
        let path = format!("godot/text/{act}.json");
        let mut texts = vec![];
        fields(&json(&path), &["who", "text"], &mut texts);
        add(&path, texts, stays);
    }
    // What all acts share, keys too: they are what the code calls these things.
    for file in ["growth", "hero", "loot"] {
        let path = format!("godot/data/{file}.json");
        let mut texts = vec![];
        fields(&json(&path), &["key", "name", "text"], &mut texts);
        add(&path, texts, &[]);
    }
    // Names of foes, what stands under them, and what is said when they fall or change, in every act.
    let mut texts = vec![];
    let names = ["name", "title", "fall", "line", "role"];
    fields(&json("godot/data/foes.json"), &names, &mut texts);
    add("godot/data/foes.json", texts, &[]);
    // Maps.
    let c = knell_sim::Content::everything().unwrap();
    for a in &c.areas {
        // (Places in a recipe lie in a ring and are called so.)
        for (dir, names) in [
            ("data", &["key", "name", "line"][..]),
            ("recipes", &["name", "line"]),
            ("assets/areas", &["title"]),
        ] {
            let path = format!("godot/{dir}/{}.json", a.def.key);
            if root().join(&path).exists() {
                let mut texts = vec![];
                fields(&json(&path), names, &mut texts);
                // (Small rooms have no title in their looks.)
                if texts.is_empty() && dir == "assets/areas" {
                    continue;
                }
                add(&path, texts, &["toll"]);
            }
        }
    }
    let mut code = vec![];
    files(&root().join("crates/client/src"), &mut code);
    for p in code {
        let texts = shown(&std::fs::read_to_string(&p).unwrap());
        add(&p.display().to_string(), texts, &[]);
    }
    for path in ["README.md", "docs/PLAYING.md"] {
        add(path, vec![read(path)], &[]);
    }
    all
}

/// The old words in `text`, without what may stay.
fn old(text: &str, stays: &[&str]) -> Vec<String> {
    let mut low = text.to_lowercase();
    for s in STAYS.iter().chain(stays) {
        low = low.replace(s, " ");
    }
    low.split(|c: char| !c.is_alphabetic())
        .filter(|w| OLD.contains(w))
        .map(String::from)
        .collect()
}

#[test]
fn nobody_speaks_of_bells() {
    let mut bad = vec![];
    for s in sources() {
        assert!(s.what.ends_with(".rs") || !s.texts.is_empty(), "{}", s.what);
        for t in &s.texts {
            let words = old(t, s.stays);
            if !words.is_empty() {
                let short: String = t.chars().take(120).collect();
                bad.push(format!("{}: {words:?} in {short:?}", s.what));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Files that say what was, and have to.
const WHOLE: &[&str] = &[
    "docs/HUNGER.md",                // the table old -> new
    "crates/sim/src/renamed.rs",     // the same for what is saved, and its test
    "crates/sim/tests/renamed.rs",   //
    "crates/sim/tests/old_words.rs", // this
    "crates/client/tests/saves/",    // wardens and settings of older versions
    "crates/sim/tests/data/save_",   //
    "tools/audiogen/ledger.json",    // what was paid for, by the names of that time
];

/// What may stand anywhere.
const PHRASES: &[&str] = &[
    // What sounds are asked not to have in them: in a sentence, and in the lists of the music.
    "no bells",
    "no chimes",
    "\"bells\"",
    "\"chimes\"",
    // Two pieces of wood that a player strikes together.
    "wooden clappers",
    // The crates, and what is named after them: knell-sim, libknell_client, knell.gdextension.
    "knell-",
    "knell_",
    "knell.gdextension",
    "knell.render",
    "grep -q knell",
    // A toll as money: the Reeve's gate on the road and what is built there.
    "toll gate",
    "toll_",
    "_toll\"",
];

/// What may stand in these files alone (by the beginning of their path).
const HERE: &[(&str, &[&str])] = &[
    // The place of the toll gate in the maps of act 2, and the board beside it.
    ("godot/data/rowanfall.json", &["toll"]),
    ("godot/recipes/", &["\"toll\"", "\"toll/"]),
    ("godot/assets/areas/", &["\"toll\""]),
    ("godot/text/act2.json", &["the toll board"]),
    // The button has been saved under this name.
    ("crates/client/src/logic/buttons.rs", &["alias = \"toll\""]),
    (
        "crates/client/src/logic/settings.rs",
        &["[\"toll\"]", "\\\"toll\\\""],
    ),
];

/// Names that are gone and have none of these words in them.
const NAMES: &[&str] = &[
    "undertower",
    "wide note",
    "struck nail",
    "standing wave",
    "open throat",
    "twice rung",
    "miscast",
    "first casting",
    "eighth rope",
    "rope loft",
    "founders row",
];

/// Whether a word, in small letters, speaks of a bell, alone or as a part (`greatbell`, `BellTower`).
fn speaks(w: &str) -> bool {
    let other = ["bellow", "belly", "bellies", "labell", "umbell", "rebell"];
    let parts = [
        "belfr", "clapper", "chime", "chiming", "carillon", "campan", "gong",
    ];
    let mut rest = w;
    while let Some(i) = rest.find("bell") {
        if !other.iter().any(|o| w.contains(o)) {
            return true;
        }
        rest = &rest[i + 4..];
    }
    let whole = ["peal", "knell", "toll"];
    let ends = ["", "s", "ed", "ing"];
    parts.iter().any(|p| w.contains(p))
        || whole
            .iter()
            .any(|p| w.strip_prefix(p).is_some_and(|e| ends.contains(&e)))
        || w.ends_with("toll")
        || ["rang", "ringer", "ringers", "foundry"].contains(&w)
}

/// The old words in a line of `path`, or in the path itself.
fn left(path: &str, line: &str) -> Vec<String> {
    let mut low = line.to_lowercase();
    let word = |c: char| c.is_ascii_alphabetic();
    let found = |low: &str| -> Vec<String> {
        let mut all: Vec<_> = low
            .split(|c| !word(c))
            .filter(|w| speaks(w))
            .map(String::from)
            .collect();
        // (Nearly no line has one of these: only then it is worth a copy.)
        if NAMES
            .iter()
            .any(|n| low.contains(n.split(' ').next().unwrap()))
        {
            let plain = low.replace(['_', '-'], " ").replace('\'', "");
            all.extend(
                NAMES
                    .iter()
                    .filter(|n| plain.contains(**n))
                    .map(|n| n.to_string()),
            );
        }
        all
    };
    if found(&low).is_empty() {
        return vec![];
    }
    let here = HERE
        .iter()
        .filter(|h| path.starts_with(h.0))
        .flat_map(|h| h.1);
    for s in PHRASES.iter().chain(here) {
        low = low.replace(s, " ");
    }
    found(&low)
}

/// Every file of the project: all in its folder but what `.gitignore` names. (So no git is needed.)
fn project() -> Vec<String> {
    let ignored = read(".gitignore");
    let ignored: Vec<_> = ignored
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let skip = |path: &str, name: &str| {
        name == ".git"
            || ignored.iter().any(|i| match i.strip_prefix('*') {
                Some(end) => name.ends_with(end),
                None => {
                    let i = i.trim_end_matches('/');
                    if i.contains('/') {
                        path == i.trim_start_matches('/')
                    } else {
                        name == i
                    }
                }
            })
    };
    let (mut all, mut dirs) = (vec![], vec![String::new()]);
    while let Some(dir) = dirs.pop() {
        for f in std::fs::read_dir(root().join(&dir)).unwrap() {
            let f = f.unwrap();
            let name = f.file_name().into_string().unwrap();
            let path = if dir.is_empty() {
                name.clone()
            } else {
                format!("{dir}/{name}")
            };
            if skip(&path, &name) {
                continue;
            }
            if f.file_type().unwrap().is_dir() {
                dirs.push(path);
            } else {
                all.push(path);
            }
        }
    }
    all.retain(|p| !WHOLE.iter().any(|w| p.starts_with(w)));
    all.sort();
    all
}

#[test]
fn no_old_word_is_left() {
    let (all, mut read, mut bad) = (project(), 0, vec![]);
    for path in &all {
        for w in left(path, path) {
            bad.push(format!("{path}: its name has {w:?}"));
        }
        // (Pictures, sounds and meshes are no text.)
        let Ok(text) = String::from_utf8(std::fs::read(root().join(path)).unwrap()) else {
            continue;
        };
        if text.contains('\0') {
            continue;
        }
        read += 1;
        for (n, line) in text.lines().enumerate() {
            let words = left(path, line);
            if !words.is_empty() {
                // (A whole map can be one line.)
                let low = line.to_lowercase();
                let at = low.find(&words[0]).unwrap_or(0);
                let some: String = low
                    .chars()
                    .skip(low[..at].chars().count().saturating_sub(40))
                    .take(100)
                    .collect();
                bad.push(format!("{path}:{}: {words:?} in {some:?}", n + 1));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // It has really looked.
    assert!(
        all.len() > 3000 && read > 450,
        "{} files, {read} of text",
        all.len()
    );
    for p in [
        "README.md",
        ".github/workflows/ci.yml",
        "docs/CONTENT.md",
        "tools/audiogen/prompts.json",
    ] {
        assert!(all.iter().any(|a| a == p), "{p}");
    }
}

#[test]
fn what_may_stay_is_still_there() {
    for w in WHOLE {
        let (dir, name) = w.rsplit_once('/').unwrap();
        let mut files = std::fs::read_dir(root().join(dir)).unwrap();
        let there = files.any(|f| f.unwrap().file_name().to_str().unwrap().starts_with(name));
        assert!(there, "{w}");
    }
    let all: Vec<_> = project()
        .into_iter()
        .filter_map(|p| {
            let text = std::fs::read_to_string(root().join(&p)).ok()?;
            Some((p, text.to_lowercase()))
        })
        .collect();
    for s in PHRASES {
        assert!(all.iter().any(|(_, t)| t.contains(s)), "{s}");
    }
    for (path, some) in HERE {
        for s in *some {
            assert!(
                all.iter()
                    .any(|(p, t)| p.starts_with(path) && t.contains(s)),
                "{path}: {s}"
            );
        }
    }
}

#[test]
fn an_old_word_would_be_found() {
    assert_eq!(old("The First Bell rings", &[]), ["bell", "rings"]);
    assert_eq!(old("clapper_charm", &[]), ["clapper"]);
    assert_eq!(old("The toll board", &["the toll board"]), [""; 0]);
    assert!(old("Knellwake: a pair of bellows in a ring of fire", &[]).is_empty());
    let code = "// \"The bell\"\nlet a = ('\"', \"bell\", \"Ring the \\\"bell\\\"\");\n#[cfg(test)] \"The toll\"";
    assert_eq!(shown(code), ["Ring the \"bell\""]);
    for text in [
        "the GreatBell",
        "nv_bell",
        "Two bells",
        "a belfry",
        "it tolled",
        "the last peal",
        "OwnToll",
        "Wide-Note",
        "struck_nail",
        "no bell",
    ] {
        assert!(!left("docs/X.md", text).is_empty(), "{text}");
    }
    for text in [
        "Knellwake",
        "knell-sim",
        "KnellDemo",
        "Bellowsman",
        "his belly",
        "labelled",
        "the toll gate",
        "No bells.",
        "an appeal",
        "campaign",
        "company",
    ] {
        assert!(left("docs/X.md", text).is_empty(), "{text}");
    }
    assert_eq!(left("docs/X.md", "a \"toll\""), ["toll"]);
    // And the interface is really read.
    let all: Vec<_> = sources().into_iter().flat_map(|s| s.texts).collect();
    for s in ["Seven tables are bare. Bring a bowl.", "A feast!"] {
        assert!(all.iter().any(|t| t == s), "{s}");
    }
}
