//! Bells are gone from the game (docs/HUNGER.md). This looks for the words that spoke of them, in all that players read.
//!
//! So far: acts 1 to 3, what all acts share, the interface, README and PLAYING; the sounds, by their names, their files and the
//! tools that make them; and the tools that draw and lay out maps. The plans in docs are still to come. To look at more, add a line to [`sources`];
//! to forbid another word, add it to [`OLD`]; what may stay stands in [`STAYS`], or beside the one source that may say it.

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

/// Nor does one stand anywhere, by the names of the models, the icons and the pieces of maps.
#[test]
fn no_bell_is_drawn() {
    let bell = |text: &str| {
        let words = old(text, &[]);
        words
            .iter()
            .any(|w| w.contains("bell") || w.contains("clapper"))
    };
    let names = std::fs::read_dir(root().join("godot/assets/gen/mesh")).unwrap();
    let names = names.map(|f| f.unwrap().file_name().into_string().unwrap());
    let names: Vec<_> = names.filter(|n| bell(n)).collect();
    assert!(names.is_empty(), "{names:?}");

    let mut looked = vec!["godot/assets/gen/icons.json".to_owned()];
    looked.extend([1, 2, 3].map(|n| format!("godot/pieces/act{n}.json")));
    let c = knell_sim::Content::everything().unwrap();
    for a in &c.areas {
        for dir in ["data", "recipes", "assets/areas"] {
            looked.push(format!("godot/{dir}/{}.json", a.def.key));
        }
        looked.push(format!("godot/assets/gen/area/{}/area.json", a.def.key));
    }
    // (Small rooms have no recipe, and not every map of act 3 is drawn.)
    looked.retain(|p| root().join(p).exists());
    assert!(looked.len() > 60, "{looked:?}");
    for p in looked {
        let mut all = vec![];
        every(&json(&p), &mut all);
        let bad: Vec<_> = all.iter().filter(|s| bell(s)).collect();
        assert!(bad.is_empty(), "{p}: {bad:?}");
    }

    // The tools that draw them and lay out the maps, and the code that shows them, comments too.
    let mut tools = vec![];
    files(&root().join("crates/client/src"), &mut tools);
    for dir in ["tools/artgen", "tools/maps", "tools/maps/old"] {
        for f in std::fs::read_dir(root().join(dir)).unwrap() {
            tools.push(f.unwrap().path());
        }
    }
    tools.retain(|p| {
        p.extension()
            .is_some_and(|e| e == "py" || e == "rs" || e == "json")
    });
    assert!(tools.len() > 100, "{}", tools.len());
    let mut bad = vec![];
    for p in tools {
        let text = std::fs::read_to_string(&p).unwrap();
        for (n, line) in text.lines().enumerate().filter(|(_, l)| bell(l)) {
            bad.push(format!("{}:{}: {line:.120}", p.display(), n + 1));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
/// No sound is called after one, in any act: not in the lists, not on the disk, not in the code that plays them, and not in the
/// tools. (That none sounds like one is measured: docs/AUDIO.md.)
#[test]
fn no_bell_is_heard() {
    // (A "ring" can be a circle, and the tools say of wood that it must not ring.)
    let bell = |text: &str, stays: &[&str]| -> Vec<String> {
        let mut words = old(text, stays);
        words.retain(|w| !w.starts_with("ring") && w != "rang" && w != "rung");
        words
    };
    let mut names = vec![];
    let audio = json("godot/assets/audio/manifest.json");
    for (key, s) in audio["sounds"].as_object().unwrap() {
        names.push(key.clone());
        // (What it was asked for may say that there are to be no bells in it.)
        fields(s, &["use", "files", "also_from", "pitch"], &mut names);
    }
    every(&json("godot/assets/audio/places.json"), &mut names);
    every(&json("crates/client/tests/idle_sounds.json"), &mut names);
    fn walk(dir: &Path, out: &mut Vec<String>) {
        for f in std::fs::read_dir(dir).unwrap() {
            let p = f.unwrap().path();
            out.push(p.file_name().unwrap().to_str().unwrap().into());
            if p.is_dir() {
                walk(&p, out);
            }
        }
    }
    walk(&root().join("godot/assets/audio"), &mut names);
    let asked = json("tools/audiogen/prompts.json");
    for part in ["sounds", "built", "music"] {
        for (key, s) in asked[part].as_object().unwrap() {
            names.push(key.clone());
            fields(s, &["use"], &mut names);
            if part == "sounds" {
                names.push(s["prompt"].as_str().unwrap().replace("no bells", ""));
            }
        }
    }
    // (The ledger says what was paid for, and when: recordings nobody uses any more keep their names there.)
    for e in json("tools/audiogen/ledger.json").as_array().unwrap() {
        let n = e["name"].as_str().unwrap();
        if ["sounds", "music"].iter().any(|p| !asked[p][n].is_null()) {
            names.push(n.into());
        }
    }
    let mut code = vec![];
    files(&root().join("crates/client/src"), &mut code);
    for p in code {
        let text = std::fs::read_to_string(&p).unwrap();
        let plain = |k: &&str| {
            let odd =
                |c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || "_/{}".contains(c));
            k.contains('/') && !k.contains(odd)
        };
        names.extend(text.split('"').filter(plain).map(String::from));
    }
    for f in std::fs::read_dir(root().join("tools/audiogen")).unwrap() {
        let p = f.unwrap().path();
        if p.extension().is_some_and(|e| e == "py" || e == "md") {
            names.push(std::fs::read_to_string(&p).unwrap());
        }
    }
    assert!(names.len() > 6000, "{}", names.len());
    let bad: Vec<_> = names
        .iter()
        .map(|n| (bell(n, &[]), n))
        .filter(|b| !b.0.is_empty())
        .map(|(w, n)| (w, n.chars().take(100).collect::<String>()))
        .collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// All words and names of keys in there.
fn every(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|v| every(v, out)),
        Value::Object(o) => o.iter().for_each(|(k, v)| {
            out.push(k.clone());
            every(v, out);
        }),
        _ => {}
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
    // And the interface is really read.
    let all: Vec<_> = sources().into_iter().flat_map(|s| s.texts).collect();
    for s in ["Seven tables are bare. Bring a bowl.", "A feast!"] {
        assert!(all.iter().any(|t| t == s), "{s}");
    }
}
