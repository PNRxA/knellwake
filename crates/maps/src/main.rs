//! `cargo run -p knell-maps -- <recipe> [--seeds N] [--draw folder] [--keep]`
//!
//! Without `--seeds`: the map of the recipe's own seed, checked. With it: tries so many seeds and
//! says how each does. `--keep` writes the files of the recipe's seed.

use std::path::Path;
use std::process::ExitCode;

use knell_maps::piece::Piece;
use knell_maps::recipe::Recipe;
use knell_maps::{Fault, check, draw, join, pace, write};
use knell_sim::Content;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot");

fn read(path: &str) -> Result<String, Fault> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

struct Args {
    recipe: String,
    seeds: u64,
    draw: Option<String>,
    keep: bool,
}

fn args() -> Option<Args> {
    let mut all = std::env::args().skip(1);
    let mut a = Args {
        recipe: all.next()?,
        seeds: 0,
        draw: None,
        keep: false,
    };
    while let Some(k) = all.next() {
        match k.as_str() {
            "--seeds" => a.seeds = all.next()?.parse().ok()?,
            "--draw" => a.draw = Some(all.next()?),
            "--keep" => a.keep = true,
            _ => return None,
        }
    }
    Some(a)
}

/// Makes the map of one seed, and says what is wrong with it.
fn one(r: &Recipe, pieces: &[Piece], seed: u64, a: &Args) -> Result<Vec<Fault>, Fault> {
    let laid = join::join(r, pieces, seed)?;
    let made = write::write(r, &laid, seed)?;
    let text = write::text(&made.area);
    let c = Content::with_area(&text).map_err(|e| e.to_string())?;
    let area = c.area(r.id).ok_or("the area is gone")?;
    if let Some(dir) = &a.draw {
        let file = Path::new(dir).join(format!("{}_{seed}.ppm", r.key));
        std::fs::write(&file, draw::ppm(area)).map_err(|e| e.to_string())?;
    }
    let mut faults = check::ground(area);
    faults.extend(check::rests(r));
    if faults.is_empty() {
        let tried = check::bots(&c, r.id, 1, seed, r.secs[1] * 2.0);
        println!(
            "  alone: {:.0} s (a person about {:.0} min), {} downs, lost {:.1} times their health",
            tried.secs,
            tried.secs * pace::PERSON / 60.0,
            tried.downs,
            tried.lost
        );
        if !tried.done {
            faults.push("a bot alone does not get through".into());
        } else if !(r.secs[0]..=r.secs[1]).contains(&tried.secs) {
            faults.push(format!("{:.0} s is not {:?}", tried.secs, r.secs));
        }
        faults.extend(pace::news(&area.def, &tried.cleared));
        let four = check::bots(&c, r.id, 4, seed, r.secs[1] * 2.0);
        println!("  four: {:.0} s, {} downs", four.secs, four.downs);
        if !four.done {
            faults.push("four bots do not get through".into());
        }
    }
    if a.keep && a.seeds == 0 {
        let art = write::text(&made.art);
        for (file, text) in [
            (format!("{ROOT}/data/{}.json", r.key), text),
            (format!("{ROOT}/assets/areas/{}.json", r.key), art),
        ] {
            std::fs::write(&file, text).map_err(|e| format!("{file}: {e}"))?;
        }
    }
    Ok(faults)
}

fn run(a: &Args) -> Result<bool, Fault> {
    let r = Recipe::read(&read(&format!("{ROOT}/recipes/{}.json", a.recipe))?)
        .map_err(|e| format!("{}: {e}", a.recipe))?;
    let pieces = Piece::read(&read(&format!("{ROOT}/pieces/{}.json", r.pieces))?)?;
    let seeds = if a.seeds == 0 {
        r.seed..r.seed + 1
    } else {
        1..a.seeds + 1
    };
    let mut good = vec![];
    for seed in seeds {
        println!("{} {seed}", r.key);
        match one(&r, &pieces, seed, a) {
            Ok(f) if f.is_empty() => good.push(seed),
            Ok(f) => f.iter().for_each(|f| println!("  no: {f}")),
            Err(e) => println!("  no: {e}"),
        }
    }
    println!("good: {good:?}");
    Ok(!good.is_empty())
}

fn main() -> ExitCode {
    let Some(a) = args() else {
        eprintln!("knell-maps <recipe> [--seeds N] [--draw folder] [--keep]");
        return ExitCode::from(2);
    };
    match run(&a) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
