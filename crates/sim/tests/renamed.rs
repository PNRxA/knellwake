//! Old files of wardens, and the names in them that have changed since (`renamed.rs`).

use std::collections::BTreeSet;

use knell_sim::*;
use serde_json::Value;

/// A warden at the end of the second act as version 0.1.2 writes one, with everything done, heard and seen, and some of the next
/// tier. (Written by a script from the maps and texts of that version; worn and learned is what a bot had there. Never change it.)
const END: &str = include_str!("../../client/tests/saves/v5-act2-end.json");
/// Somebody in the middle of the first act, saved by that version.
const V5: &str = include_str!("../../client/tests/saves/v5.json");

fn names(v: &Value) -> Vec<String> {
    match v {
        Value::Object(o) => o.keys().cloned().collect(),
        Value::Array(a) => a.iter().map(|k| k.as_str().unwrap().to_string()).collect(),
        _ => Vec::new(),
    }
}

/// Steps of the story, texts and areas.
fn kept(text: &str) -> [Vec<String>; 3] {
    let v: Value = serde_json::from_str(text).unwrap();
    [&v["save"]["story"], &v["heard"], &v["seen"]].map(names)
}

#[test]
fn no_two_names_of_an_old_file_become_one() {
    for text in [END, V5] {
        for old in kept(text) {
            let new: BTreeSet<_> = old.iter().map(|k| name_now(k)).collect();
            assert_eq!(new.len(), old.len());
        }
    }
}

#[test]
fn what_speaks_of_bells_is_renamed_and_nothing_else() {
    let all = kept(END).concat();
    let changed: Vec<_> = all.iter().filter(|k| name_now(k) != k.as_str()).collect();
    let want = [
        "1:belfry_court/frames",
        "1:belfry_court/novice",
        "1:threshing_hill/clapper",
        "1:undercroft/rope",
        "belfry_court/frames",
        "belfry_court/novice",
        "threshing_hill/clapper",
        "undercroft/rope",
        "act1/osk_bell",
        "act1/osk_bell_without",
        "act1/osk_bell_rang",
        "act1/osk_belfry",
        "act1/be_1",
        "act1/be_2",
        "act1/be_3",
        "act1/be_4",
        "belfry_court",
    ];
    let (changed, want) = (
        changed
            .into_iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        want.into_iter().collect::<BTreeSet<_>>(),
    );
    assert_eq!(changed, want);
}
