//! The map tool itself: the same seed gives the same map, and bad pieces are found out.

use knell_maps::piece::{Piece, Put, Side};
use knell_maps::recipe::Recipe;
use knell_maps::{check, join, pace, write};
use knell_sim::{Content, v2};

const PIECES: &str = include_str!("../../../godot/pieces/act1.json");
const RECIPE: &str = include_str!("../../../godot/recipes/almonry.json");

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
    for p in pieces {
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
