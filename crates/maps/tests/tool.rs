//! The map tool itself: the same seed gives the same map, and bad pieces are found out.

use knell_maps::piece::{Piece, Put, Side};
use knell_maps::recipe::Recipe;
use knell_maps::{check, join, pace, write};
use knell_sim::{Content, v2};

const PIECES: &str = include_str!("../../../godot/pieces/act1.json");
const RECIPE: &str = include_str!("data/rooms.json");

fn made(seed: u64) -> String {
    let pieces = Piece::read(PIECES).unwrap();
    let r = Recipe::read(RECIPE).unwrap();
    let laid = join::join(&r, &pieces, seed).unwrap();
    write::text(&write::write(&r, &laid, seed).unwrap().area)
}

#[test]
fn a_seed_is_a_map() {
    assert_eq!(made(3), made(3));
    assert_ne!(made(3), made(4));
}

#[test]
fn most_seeds_make_fair_maps() {
    let r = Recipe::read(RECIPE).unwrap();
    let mut good = 0;
    for seed in 1..=20 {
        let c = Content::with_area(&made(seed)).unwrap_or_else(|e| panic!("{seed}: {e}"));
        let faults = check::ground(c.area(r.id).unwrap());
        good += u32::from(faults.is_empty());
    }
    assert!(good >= 15, "{good} of 20");
}

#[test]
fn a_mirrored_piece_is_the_same_the_other_way_round() {
    let pieces = Piece::read(PIECES).unwrap();
    let put = Put {
        by: v2(5.0, 1.0),
        mirrored: true,
    };
    assert_eq!(put.at(v2(2.0, 3.0)), v2(3.0, 4.0));
    assert_eq!(put.side(Side::East), Side::West);
    assert_eq!(put.side(Side::North), Side::North);
    // (Places in a landscape have no ground of their own.)
    for p in pieces.into_iter().filter(|p| p.land.is_none()) {
        let (area, art) = p.placed(&put).unwrap();
        assert_eq!(area["walk"].as_array().unwrap().len(), p.walk().len());
        for c in art["courts"].as_array().unwrap() {
            let r: Vec<f64> = c["rect"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap())
                .collect();
            assert!(r[0] < r[2] && r[1] < r[3], "{r:?}");
        }
    }
}

#[test]
fn bad_pieces_and_recipes_are_found_out() {
    let piece = |socket: &str| {
        format!(
            r#"[{{ "key": "x", "tags": [], "ground": "g", "sockets": [{socket}],
                "area": {{ "walk": [{{ "poly": [[0,0],[10,0],[10,10],[0,10]] }}] }} }}]"#
        )
    };
    assert!(Piece::read(&piece(r#"{"at": [10, 5], "out": "east", "width": 4}"#)).is_ok());
    for bad in [
        r#"{"at": [9, 5], "out": "east", "width": 4}"#,
        r#"{"at": [10, 9], "out": "east", "width": 4}"#,
        r#"{"at": [10, 5], "out": "west", "width": 4}"#,
        r#"{"at": [10, 5], "out": "east", "width": 2}"#,
    ] {
        assert!(Piece::read(&piece(bad)).is_err(), "{bad}");
    }
    let no = RECIPE.replace(r#""after": ["alms"]"#, r#""after": ["nobody"]"#);
    assert!(Recipe::read(&no).is_err());
    let no = RECIPE.replace(r#""gate", "tags""#, r#""alms", "tags""#);
    assert!(Recipe::read(&no).is_err());
}

#[test]
fn dull_maps_are_found_out() {
    let c = Content::game().unwrap();
    let mut def = c.area(1).unwrap().def.clone();
    let known = Default::default();
    for g in &mut def.groups {
        g.waves = def_waves();
        g.ground = "yard".into();
    }
    let faults = pace::variety(&c, &def, &known);
    assert!(
        faults.iter().any(|f| f.contains("same enemies")),
        "{faults:?}"
    );
    assert!(
        faults.iter().any(|f| f.contains("gaunt is new")),
        "{faults:?}"
    );
    let late: Vec<(usize, f32)> = (0..def.groups.len())
        .map(|i| (i, i as f32 * 120.0))
        .collect();
    assert!(!pace::news(&def, &late).is_empty());
}

fn def_waves() -> Vec<Vec<knell_sim::Spawn>> {
    let text = r#"[[{ "foe": "gaunt", "n": 4, "at": [0, 0] }]]"#;
    serde_json::from_str(text).unwrap()
}

mod land {
    use super::*;
    use knell_maps::wild::{self, KINDS, Wild};

    const GRAVEYARD: &str = include_str!("../../../godot/recipes/graveyard.json");

    fn make(seed: u64) -> Result<(write::Made, wild::Laid), String> {
        let pieces = Piece::read(PIECES).unwrap();
        wild::make(&Wild::read(GRAVEYARD).unwrap(), &pieces, seed)
    }

    /// Wide ground with round ways in it, and everything on it can be got at.
    #[test]
    fn most_seeds_make_a_landscape() {
        let mut good = 0;
        for seed in 1..=10 {
            let Ok((made, laid)) = make(seed) else {
                continue;
            };
            let Ok(c) = Content::with_area(&write::text(&made.area)) else {
                continue;
            };
            let a = c.area(12).unwrap();
            let faults = check::ground(a);
            // More ways than it takes to hang all places together: one can go round.
            let round = laid.land.joined.len() + 1 - laid.land.places.len();
            let free = laid.land.solid.iter().filter(|s| s.is_none()).count();
            let part = free as f32 / laid.land.solid.len() as f32;
            assert!((0.4..0.85).contains(&part), "{seed}: {part} is ground");
            assert!(laid.way.len() > 150, "{seed}");
            // Every hole has a kind that can be drawn.
            for m in made.art["masses"].as_array().unwrap() {
                let k = m["kind"].as_str().unwrap();
                assert!(KINDS.contains(&k) || k == "rim", "{k}");
            }
            good += u32::from(faults.is_empty() && round >= 3);
        }
        assert!(good >= 6, "{good} of 10");
    }

    #[test]
    fn a_seed_is_a_landscape() {
        let text = |s| write::text(&make(s).unwrap().0.area);
        assert_eq!(text(1), text(1));
        assert_ne!(text(1), text(2));
    }

    /// The files of the game are what the tool makes of the recipes: nobody has changed one alone.
    #[test]
    fn the_maps_are_made_of_their_recipes() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot");
        let read = |f: String| {
            std::fs::read_to_string(format!("{dir}/{f}")).map_err(|e| format!("{f}: {e}"))
        };
        let game = Content::game().unwrap();
        let mut n = 0;
        for f in std::fs::read_dir(format!("{dir}/recipes")).unwrap() {
            let name = f.unwrap().file_name().into_string().unwrap();
            let key = name.trim_end_matches(".json");
            let r = Wild::load(&read(format!("recipes/{name}")).unwrap(), dir).unwrap();
            // (Acts that are shut are looked at again when they are opened.)
            if !game.released(r.act) {
                continue;
            }
            let pieces = Piece::read(&read(format!("pieces/{}.json", r.pieces)).unwrap()).unwrap();
            let (made, _) = wild::make(&r, &pieces, r.seed).unwrap();
            let same = |a: String, b: &serde_json::Value| {
                let a: serde_json::Value = serde_json::from_str(&a).unwrap();
                let b: serde_json::Value = serde_json::from_str(&write::text(b)).unwrap();
                a == b
            };
            assert!(
                same(read(format!("data/{name}")).unwrap(), &made.area),
                "{key}: knell-maps {key} --keep"
            );
            assert!(
                same(read(format!("assets/areas/{name}")).unwrap(), &made.art),
                "{key}: its looks"
            );
            n += 1;
        }
        assert!(n >= 7);
    }
}
