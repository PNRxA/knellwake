//! Old files of wardens, and the names in them that have changed since (`renamed.rs`).

use std::collections::BTreeSet;

use knell_protocol::EventState;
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

/// Somebody in the second act, saved by a game with the third kind of files. (Out of a tape of that time. Never change it.)
const V3: &str = include_str!("data/save_v3_harrow.json");

fn save(c: &Content, text: &str) -> Save {
    let v: Value = serde_json::from_str(text).unwrap();
    let inner = v.get("save").unwrap_or(&v).to_string();
    Save::read(c, &inner).unwrap()
}

/// Not a step is lost: each is one that the maps of today know, in its tier, with what was chosen.
#[test]
fn every_step_of_an_old_file_is_one_of_today() {
    let c = Content::game().unwrap();
    for (text, n) in [(END, 48), (V5, 5), (V3, 11)] {
        let v: Value = serde_json::from_str(text).unwrap();
        let old = &v.get("save").unwrap_or(&v)["story"];
        let s = save(&c, text);
        assert_eq!((s.version, s.story.len()), (SAVE_VERSION, n));
        for (k, chosen) in old.as_object().unwrap() {
            assert_eq!(s.story[&*name_now(k)], chosen.as_u64().unwrap() as u8);
        }
        for k in s.story.keys() {
            let (area, event) = k.rsplit(':').next().unwrap().split_once('/').unwrap();
            let a = c.area_by_key(area).expect(k);
            assert!(a.def.events[a.def.event(event).expect(k)].story, "{k}");
        }
        // And written and read again it stays as it is.
        assert_eq!(Save::read(&c, &s.write()).unwrap(), s);
    }
}

#[test]
fn every_text_and_every_map_of_an_old_file_is_one_of_today() {
    let c = Content::game().unwrap();
    for text in [END, V5] {
        let [_, heard, seen] = kept(text);
        for k in heard {
            assert!(c.texts.contains_key(&*name_now(&k)), "{k}");
        }
        for k in seen {
            assert!(c.area_by_key(&name_now(&k)).is_some(), "{k}");
        }
    }
}

/// Whoever has done everything stands before no shut gate, in neither act, and whoever is in the middle of it has done what they had.
#[test]
fn an_old_warden_finds_every_gate_as_they_left_it() {
    let c = Content::game().unwrap();
    for text in [END, V3] {
        let save = save(&c, text);
        // (Nobody begins in a side place: it has no waypoint.)
        let places = c
            .areas
            .iter()
            .filter(|a| a.def.act < 3 && !a.def.waypoints.is_empty());
        for a in places {
            let (def, mut here) = (&a.def, save.clone());
            here.at = Some((def.id, 0));
            if here.ways.iter().all(|w| w.0 != def.id) {
                here.ways.push((def.id, 1));
            }
            let mut w = World::new(c.clone(), 1);
            w.begin(&here);
            let id = w.join(here.sheet.clone(), true, None).unwrap();
            let mut m = Mirror::default();
            w.step(0.1);
            for (to, msg) in w.drain() {
                if to.includes(id) {
                    m.take(&c, &msg);
                }
            }
            assert_eq!(m.area.area, def.id);
            for (e, now) in def.events.iter().zip(&m.events).filter(|(e, _)| e.story) {
                let done = here.story.contains_key(&format!("{}/{}", def.key, e.key));
                assert_eq!(now.0 == EventState::Done, done, "{}/{}", def.key, e.key);
            }
            if text == END {
                // (The way to the sea opens with the third act.)
                let all = def.gates.iter().enumerate();
                for (i, g) in all.filter(|(_, g)| g.key != "to_sea" && g.lever.is_none()) {
                    assert!(m.area.open >> i & 1 == 1, "{}: {}", def.key, g.key);
                }
                for x in def.exits.iter().filter(|x| x.to != "dunes") {
                    assert!(m.all_done(&c, &x.after), "{} to {}", def.key, x.to);
                }
            }
        }
    }
}
