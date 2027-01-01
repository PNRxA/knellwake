//! `cargo run -p knell-maps -- <recipe> [--seeds N] [--draw folder] [--keep] [--plain] [--cost]`
//!
//! Without `--seeds`: the map of the recipe's own seed, checked. With it: tries so many seeds and
//! says how each does. `--keep` writes the files of the recipe's seed; with `--plain` as well no bots try it first.

use std::path::Path;
use std::process::ExitCode;

use knell_maps::check::{Party, Tried};
use knell_maps::piece::Piece;
use knell_maps::recipe::Recipe;
use knell_maps::wild::{self, Wild};
use knell_maps::write::Made;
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
    /// Only the ground is looked at: for changes that are not about fights.
    plain: bool,
    /// Only what each fight costs.
    cost: bool,
}

fn args() -> Option<Args> {
    let mut all = std::env::args().skip(1);
    let mut a = Args {
        recipe: all.next()?,
        seeds: 0,
        draw: None,
        keep: false,
        plain: false,
        cost: false,
    };
    while let Some(k) = all.next() {
        match k.as_str() {
            "--seeds" => a.seeds = all.next()?.parse().ok()?,
            "--draw" => a.draw = Some(all.next()?),
            "--keep" => a.keep = true,
            "--plain" => a.plain = true,
            "--cost" => a.cost = true,
            _ => return None,
        }
    }
    Some(a)
}

/// Rooms and passages, or a landscape.
enum Kind {
    Rooms(Box<Recipe>),
    Wild(Box<Wild>),
}

impl Kind {
    /// Area, key, pieces, seed, and least and most seconds for bots.
    fn head(&self) -> (u8, &str, &str, u64, [f32; 2]) {
        match self {
            Kind::Rooms(r) => (r.id, &r.key, &r.pieces, r.seed, r.secs),
            Kind::Wild(r) => (r.id, &r.key, &r.pieces, r.seed, r.secs),
        }
    }

    fn make(&self, pieces: &[Piece], seed: u64) -> Result<Made, Fault> {
        match self {
            Kind::Rooms(r) => write::write(r, &join::join(r, pieces, seed)?, seed),
            Kind::Wild(r) => wild::make(r, pieces, seed).map(|m| m.0),
        }
    }
}

/// What each fight costs one alone and each of four who go straight on, as part of their health: the
/// mean of eight runs.
fn costs(c: &std::sync::Arc<Content>, area: &knell_sim::Area, seed: u64, most: f32) {
    const RUNS: u64 = 8;
    let (id, groups) = (area.def.id, &area.def.groups);
    let of = |players: usize| {
        let party = Party {
            players,
            thorough: false,
            above: 0,
        };
        let runs: Vec<_> = (0..RUNS)
            .map(|k| {
                std::thread::spawn({
                    let c = c.clone();
                    move || check::bots(&c, id, party, seed + k * 1000, most)
                })
            })
            .filter_map(|t| t.join().ok())
            .collect();
        let n = runs.len() as f32;
        let part = |t: &Tried| t.lost / t.cleared.len().max(1) as f32;
        let mean = runs.iter().map(part).sum::<f32>() / n * 100.0;
        let falls = runs.iter().map(|t| t.downs).sum::<u32>() as f32 / n;
        let secs = runs.iter().map(|t| t.secs).sum::<f32>() / n;
        let each = (0..groups.len()).map(|i| {
            let mine = runs.iter().flat_map(|t| &t.each).filter(|e| e.0 == i);
            mine.map(|e| e.1).sum::<f32>() / n * 100.0
        });
        let each: Vec<f32> = each.collect();
        println!("  {players}: {mean:.0} % a pack, {falls:.1} falls a run, {secs:.0} s");
        each
    };
    let (one, four) = (of(1), of(4));
    for (i, g) in groups.iter().enumerate() {
        println!(
            "    {:12} {:4.0} % alone, {:4.0} % with four",
            g.key, one[i], four[i]
        );
    }
}

/// Makes the map of one seed, and says what is wrong with it.
fn one(r: &Kind, pieces: &[Piece], seed: u64, a: &Args) -> Result<Vec<Fault>, Fault> {
    let (id, key, _, _, secs) = r.head();
    let made = r.make(pieces, seed)?;
    let text = write::text(&made.area);
    let c = Content::with_area(&text).map_err(|e| e.to_string())?;
    let area = c.area(id).ok_or("the area is gone")?;
    if let Some(dir) = &a.draw {
        let file = Path::new(dir).join(format!("{key}_{seed}.ppm"));
        std::fs::write(&file, draw::ppm(area)).map_err(|e| e.to_string())?;
    }
    let mut faults = check::ground(area);
    if let Kind::Rooms(r) = r {
        faults.extend(check::rests(r));
    }
    if a.cost && faults.is_empty() {
        costs(&c, area, seed, secs[1] * 3.0);
        return Ok(faults);
    }
    if faults.is_empty() && !a.plain {
        let mut least = 0.0;
        let tries = [
            ("alone", 1, false, 0),
            ("alone, everywhere", 1, true, 0),
            ("four", 4, false, 0),
            ("alone, 3 levels above", 1, false, 3),
            ("alone, 2 levels below", 1, false, -2),
        ];
        for (who, players, thorough, above) in tries {
            let party = Party {
                players,
                thorough,
                above,
            };
            // (One fight is much like dice: the danger is the mean of three, all else is the first.)
            let more = match (a.seeds, who) {
                (0, "alone") => 7,
                (0, _) => 3,
                _ => 1,
            };
            let mut all: Vec<Tried> = (0..more)
                .map(|k| check::bots(&c, id, party, seed + k * 1000, secs[1] * 3.0))
                .collect();
            let part = |t: &Tried| t.lost / t.cleared.len().max(1) as f32 * 100.0;
            let lost = all.iter().map(part).sum::<f32>() / all.len() as f32;
            let downs: u32 = all.iter().map(|t| t.downs).sum();
            if let Some(i) = all.iter().position(|t| !t.done) {
                all.swap(0, i);
            }
            let t = all.swap_remove(0);
            println!(
                "  {who}: {:.0} s, {} downs, lost {:.0} % of their health a pack, {} of {} packs, \
                 {} of {} finds, most awake at once {}, level {} in the end",
                t.secs,
                downs,
                lost,
                t.cleared.len(),
                area.def.groups.len(),
                t.found,
                area.def.finds.len(),
                t.crowd,
                t.level,
            );
            if !t.done {
                faults.push(format!("{who}: does not get through"));
            }
            if above != 0 || players != 1 {
                continue;
            }
            if t.level > area.def.level + 2 {
                faults.push(format!("{who}: level {} in the end", t.level));
            }
            if thorough {
                // (People are somewhere in between.)
                let person = [least, t.secs].map(|s| s * pace::PERSON / 60.0);
                println!(
                    "  a person, as a guess: {:.0} to {:.0} min",
                    person[0], person[1]
                );
            } else {
                least = t.secs;
                if !(secs[0]..=secs[1]).contains(&t.secs) {
                    faults.push(format!("{:.0} s is not {secs:?}", t.secs));
                }
                faults.extend(pace::news(&area.def, &t.cleared));
            }
        }
    }
    if a.keep && a.seeds == 0 {
        let art = write::text(&made.art);
        for (file, text) in [
            (format!("{ROOT}/data/{key}.json"), text),
            (format!("{ROOT}/assets/areas/{key}.json"), art),
        ] {
            std::fs::write(&file, text).map_err(|e| format!("{file}: {e}"))?;
        }
    }
    Ok(faults)
}

fn run(a: &Args) -> Result<bool, Fault> {
    let text = read(&format!("{ROOT}/recipes/{}.json", a.recipe))?;
    let bad = |e: Fault| format!("{}: {e}", a.recipe);
    let r = if text.contains("\"places\"") {
        Kind::Wild(Box::new(Wild::load(&text, ROOT).map_err(bad)?))
    } else {
        Kind::Rooms(Box::new(Recipe::read(&text).map_err(bad)?))
    };
    let (_, key, pieces, seed, _) = r.head();
    let pieces = Piece::read(&read(&format!("{ROOT}/pieces/{pieces}.json"))?)?;
    let seeds = if a.seeds == 0 {
        seed..seed + 1
    } else {
        1..a.seeds + 1
    };
    let mut good = vec![];
    for seed in seeds {
        println!("{key} {seed}");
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
