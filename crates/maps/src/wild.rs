//! From a recipe for a landscape to an area: places, packs in the open, and things to find.

use knell_sim::geom::{Rng, Shape};
use knell_sim::{AreaDef, Flow, Ground, V2, v2};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::Fault;
use crate::land::{self, Land, Site};
use crate::piece::{AREA, ART, Piece, Put};
use crate::recipe::{Plan, WayOut};
use crate::write::{Made, append, at, short};

/// The kinds of masses, as the builder of pictures knows them. The rim of the map comes after them.
pub const KINDS: [&str; 6] = ["building", "ruin", "rock", "thicket", "graves", "water"];
/// Between two packs.
const ROOM: f32 = 19.0;
/// Packs keep away from where one starts or rests.
const PEACE: f32 = 17.0;
/// And from the calm part of the way.
const CALM: f32 = 20.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wild {
    pub id: u8,
    pub key: String,
    pub name: String,
    /// Stands under the name when one comes there.
    #[serde(default)]
    pub line: String,
    #[serde(default = "first")]
    pub act: u8,
    pub level: u8,
    /// As in an area.
    #[serde(default = "even")]
    pub danger: f32,
    #[serde(default = "even")]
    pub sturdy: f32,
    #[serde(default)]
    pub helpers: Vec<String>,
    pub pieces: String,
    pub seed: u64,
    /// Metres each way.
    pub size: V2,
    /// The first one is where one comes in.
    pub places: Vec<PlaceDef>,
    /// Places that are built anew when everything else lies where it lies: by the place's key, the
    /// piece that takes over. Nothing else of the map moves.
    #[serde(default)]
    pub rebuilt: Map<String, Value>,
    /// What is put down when the whole map is done, breakable things too: houses between the
    /// places. Nothing else of the map moves.
    #[serde(default)]
    pub plots: Vec<Plot>,
    /// How much there is of each kind of mass.
    pub masses: Map<String, Value>,
    pub packs: Vec<Pack>,
    /// How many of each: `chest`, `pot`, `gold`, `shrine`, `note`.
    pub finds: Map<String, Value>,
    /// Finds that chance has put where nobody gets to: from, to. They keep their number, by which a save knows them.
    #[serde(default)]
    pub moved: Vec<[V2; 2]>,
    /// Keys of texts for the notes, in turn.
    #[serde(default)]
    pub notes: Vec<String>,
    /// Stands beside the way every 24 m or so: a prop without `at`.
    pub lights: Option<Map<String, Value>>,
    /// The main way is a road with hedges on both sides, where no other path crosses.
    pub road: Option<Road>,
    /// So many legs of the way at its end are left without packs, for a flight.
    #[serde(default)]
    pub calm: usize,
    /// There something lies on the floor that burns: how wide.
    #[serde(default)]
    pub chaff: f32,
    /// Water all across the map.
    pub brook: Option<Brook>,
    /// As in an area: how the water comes and goes, and what it comes over.
    pub tide: Option<Value>,
    pub flats: Option<Flats>,
    /// Between the places everything is planted in rows.
    pub rows: Option<crate::rows::Rows>,
    /// Gates in a place, that open `after` something or are shut for a while (`LeverDef`): `place`, `wall` and `lever` with `at`, in
    /// metres from its middle.
    #[serde(default)]
    pub sluices: Vec<Map<String, Value>>,
    /// What stands around between the places: a prop as in an area, without `at`, and `n` of them.
    #[serde(default)]
    pub strewn: Vec<Map<String, Value>>,
    #[serde(default)]
    pub events: Vec<Map<String, Value>>,
    /// As in an area, with `place` (and `by`: metres from its middle) instead of `at`.
    #[serde(default)]
    pub people: Vec<Map<String, Value>>,
    #[serde(default)]
    pub hums: Vec<Map<String, Value>>,
    #[serde(default)]
    pub topples: Vec<Map<String, Value>>,
    #[serde(default)]
    pub hazards: Vec<Map<String, Value>>,
    #[serde(default)]
    pub ways: Vec<WayOut>,
    /// What the ground is made of: the kind that covers all, and that of the trodden ways.
    pub ground: [String; 2],
    /// What can be broken here, and how much of it there is where one fights.
    pub breaks: Option<crate::breaks::Breaks>,
    /// Things that stand close together, as text (`godot/stones/<map>.json`): for the recipe's own
    /// seed only.
    #[serde(skip)]
    pub stones: Option<String>,
    /// How long bots may need that look at everything: least and most seconds.
    pub secs: [f32; 2],
    #[serde(default)]
    pub art: Map<String, Value>,
}

/// A piece that stands anywhere in a map that is done.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plot {
    pub piece: String,
    pub at: V2,
    /// So far round it the builder of pictures strews anew; what lies further off stays as it was.
    pub r: f32,
    /// What lies at these spots goes: masses, walls, hedges, single things. Nothing that breaks.
    #[serde(default)]
    pub takes: Vec<V2>,
}

/// Lengths in metres, least and most.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Road {
    /// Of the ground, and how wide it is.
    pub kind: String,
    pub width: f32,
    /// What grows along it, how far from its middle, how long each piece is and the gap after it.
    pub hedge: String,
    pub off: [f32; 2],
    pub long: [f32; 2],
    pub gap: [f32; 2],
    /// So many more pieces stand between the fields, turned by up to so much (radians).
    #[serde(default)]
    pub fields: usize,
    #[serde(default = "skew")]
    pub skew: f32,
}

/// The tide comes over the whole map, but for what is high.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flats {
    /// As in an area.
    pub wade: f32,
    pub deep: f32,
    /// Places that are never wet.
    pub dry: Vec<String>,
    /// Only around these places and on the way between them, not everywhere.
    #[serde(default)]
    pub only: Vec<String>,
    /// How wide the bank is on which the way goes from place to place. 0: there is none.
    #[serde(default)]
    pub bank: f32,
    /// Legs of the way without a bank (0: from the first place to the second): one has to wait for
    /// the ebb, or go round.
    #[serde(default)]
    pub sunk: Vec<usize>,
    /// Hillocks beside the way, where one is dry for a while: how many, and how large.
    #[serde(default)]
    pub mounds: usize,
    #[serde(default)]
    pub mound: f32,
}

/// It goes through these: places (by key; there one gets across, their pieces see to that), or
/// points of the map, 0 to 1 each way.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brook {
    pub through: Vec<Value>,
    pub width: f32,
}

/// Pieces of water, from place to place.
fn flows(
    b: &Brook,
    r: &Wild,
    sites: &[Site],
    places: &[Put],
    rng: &mut Rng,
) -> Result<Vec<Vec<V2>>, Fault> {
    let mut line: Vec<(V2, f32)> = vec![];
    for t in &b.through {
        if let Some(k) = t.as_str() {
            let i = r.places.iter().position(|p| p.key == *k);
            let i = i.ok_or(format!("the brook: where is {k}?"))?;
            line.push((places[i].by, sites[i].piece.land.unwrap_or(10.0) - 1.0));
        } else {
            let p: V2 = serde_json::from_value(t.clone()).map_err(|e| e.to_string())?;
            line.push((v2(p.x * r.size.x, p.z * r.size.z), 0.0));
        }
    }
    let mut all = vec![];
    for two in line.windows(2) {
        let ((a, from), (b_, to)) = (two[0], two[1]);
        // (It comes to a place from above, and leaves it below.)
        let (a, b_) = (a + v2(0.0, from), b_ - v2(0.0, to));
        let long = a.dist(b_);
        let n = (long / 5.0).ceil().max(2.0) as usize;
        let bend = rng.range(-0.18, 0.18) * long;
        let at = |k: usize| {
            let t = k as f32 / n as f32;
            let s = t * t * (3.0 - 2.0 * t);
            v2(
                a.x + (b_.x - a.x) * s + bend * (t * std::f32::consts::PI).sin().powi(2),
                a.z + (b_.z - a.z) * t,
            )
        };
        let (mut left, mut right) = (vec![], vec![]);
        for k in 0..=n {
            let along = (at((k + 1).min(n)) - at(k.saturating_sub(1))).unit().side();
            let ends = k == 0 || k == n;
            let wide = b.width / 2.0 * if ends { 1.0 } else { rng.range(0.85, 1.35) };
            left.push(at(k) + along * wide);
            right.push(at(k) - along * wide);
        }
        right.reverse();
        left.extend(right);
        all.push(left);
    }
    Ok(all)
}

fn first() -> u8 {
    1
}

fn even() -> f32 {
    1.0
}

fn skew() -> f32 {
    0.25
}

/// Half of what a hedge is thick.
const HEDGE: f32 = 0.55;

/// Both sides of the way, and then lines between the fields, from end to end of each piece.
fn hedges(
    road: &Road,
    way: &[V2],
    (paths, open): (&[V2], &[V2]),
    keep: impl Fn(V2) -> bool,
    rng: &mut Rng,
) -> Vec<[V2; 2]> {
    let mut all: Vec<[V2; 2]> = vec![];
    let fits = |two: [V2; 2], all: &[[V2; 2]], room: f32| {
        let far = |p: V2, room: f32| knell_sim::geom::on_segment(p, two[0], two[1]).dist(p) > room;
        let n = (two[0].dist(two[1]) / 1.5).ceil();
        let mut line = (0..=n as usize).map(|i| two[0] + (two[1] - two[0]) * (i as f32 / n));
        two[0].dist(two[1]) > 4.0
            && paths.iter().chain(way).all(|p| far(*p, 2.8))
            && all.iter().all(|w| {
                let ends = w.iter().all(|p| far(*p, room));
                let on = |p: V2| knell_sim::geom::on_segment(p, w[0], w[1]).dist(p) > room;
                ends && on(two[0]) && on(two[1])
            })
            && line.all(&keep)
    };
    for side in [-1.0, 1.0] {
        // (Points of the way are 0.7 m apart.)
        let mut k = 0;
        while k + 12 < way.len() {
            let off = rng.range(road.off[0], road.off[1]) * side;
            let n = (rng.range(road.long[0], road.long[1]) / 0.7) as usize;
            let at = |k: usize| {
                let ahead = (way[k + 5] - way[k.saturating_sub(5)]).unit();
                way[k] + ahead.side() * off
            };
            // As long as there is room for.
            let mut long = [n, n * 2 / 3, n / 2].into_iter();
            let two = long.find_map(|n| {
                let two = (k + n + 5 < way.len()).then(|| [at(k), at(k + n)])?;
                fits(two, &all, 3.4).then_some((two, n))
            });
            match two {
                Some((two, n)) => {
                    all.push(two);
                    k += n + (rng.range(road.gap[0], road.gap[1]) / 0.7) as usize;
                }
                None => k += 3,
            }
        }
    }
    let mut left = road.fields;
    for _ in 0..road.fields * 60 {
        if left == 0 {
            break;
        }
        // (Fields lie more or less square to each other.)
        let turn =
            std::f32::consts::FRAC_PI_2 * rng.below(2) as f32 + rng.range(-road.skew, road.skew);
        let from = open[rng.below(open.len())];
        let two = [
            from,
            from + V2::from_angle(turn) * rng.range(road.long[0], road.long[1]),
        ];
        if fits(two, &all, 6.0) {
            all.push(two);
            left -= 1;
        }
    }
    all
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceDef {
    pub key: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub piece: Option<String>,
    /// Where about, 0 to 1 each way.
    pub near: Option<V2>,
    /// It is on the way: one after the other, in the order of the recipe.
    #[serde(default)]
    pub way: bool,
    /// Shut until these groups or events are done. (Only for bosses and steps of the story.)
    #[serde(default)]
    pub after: Vec<String>,
    #[serde(default)]
    pub fire: bool,
    /// The fire burns only after these.
    #[serde(default)]
    pub lit: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub key: String,
    pub waves: Vec<Vec<Plan>>,
    #[serde(default)]
    pub left: usize,
    #[serde(default)]
    pub new: Vec<String>,
    /// Off the way: whoever looks around meets them.
    #[serde(default)]
    pub off: bool,
    /// In this place, at one of its spots: any, or this one (`abbey/2`).
    pub at: Option<String>,
    #[serde(default)]
    pub mood: Mood,
    /// So many posts to sit on stand around it (`AreaDef::perches`).
    #[serde(default)]
    pub posts: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    #[default]
    Awake,
    /// Sees only who comes very near.
    Asleep,
    /// Has something to do, and looks up late.
    Busy,
    /// On a round.
    Walks,
}

impl Wild {
    /// With what stands close together, if there is a list of it. (`godot`: the folder.)
    pub fn load(text: &str, godot: &str) -> Result<Wild, Fault> {
        let mut w = Self::read(text)?;
        w.stones = std::fs::read_to_string(format!("{godot}/stones/{}.json", w.key)).ok();
        Ok(w)
    }

    pub fn read(text: &str) -> Result<Wild, Fault> {
        let w: Wild = serde_json::from_str(text).map_err(|e| e.to_string())?;
        for k in w.masses.keys() {
            if !KINDS.contains(&k.as_str()) {
                return Err(format!("masses of {k}?"));
            }
        }
        Ok(w)
    }
}

/// Where things were put, for the checks and the picture.
pub struct Laid {
    pub land: Land,
    /// The way from place to place, a point each metre or so.
    pub way: Vec<V2>,
}

struct Placer {
    /// Middles of squares with room around them.
    free: Vec<V2>,
    taken: Vec<V2>,
}

impl Placer {
    fn room(&self, p: V2) -> f32 {
        let all = self.taken.iter().map(|t| t.dist(p));
        all.fold(f32::MAX, f32::min)
    }

    /// The best of some squares drawn at random.
    fn best(&mut self, rng: &mut Rng, n: usize, worth: impl Fn(V2, f32) -> f32) -> Option<V2> {
        let mut best = (0.0, None);
        for _ in 0..n {
            let p = self.free[rng.below(self.free.len())];
            let w = worth(p, self.room(p));
            if w > best.0 {
                best = (w, Some(p));
            }
        }
        best.1
    }
}

fn walk(ground: &Ground, from: V2, to: V2) -> Vec<V2> {
    let flow: Flow = ground.flow(to, u32::MAX, 4000.0);
    let mut p = ground.free(from, 0.6, u32::MAX);
    let mut all = vec![p];
    for _ in 0..3000 {
        if p.dist(to) < 1.5 {
            break;
        }
        let Some(d) = flow.next(p) else { break };
        p = ground.slide(p, d * 0.7, 0.4, u32::MAX);
        all.push(p);
    }
    all
}

pub fn make(r: &Wild, pieces: &[Piece], seed: u64) -> Result<(Made, Laid), Fault> {
    let mut rng = Rng::new(seed ^ 0x77_696c64);
    let mut sites = vec![];
    let mut used: Vec<&str> = vec![];
    for p in &r.places {
        let fits = |q: &&Piece| match &p.piece {
            Some(k) => q.key == *k,
            None => q.land.is_some() && p.tags.iter().all(|t| q.tags.contains(t)),
        };
        let mut of: Vec<&Piece> = pieces.iter().filter(fits).collect();
        // Rather one that is not there yet.
        of.sort_by_key(|q| used.iter().filter(|u| **u == q.key).count());
        let seen = |q: &Piece| used.iter().filter(|u| **u == q.key).count();
        let least = of.first().map(|q| seen(q));
        of.retain(|q| Some(seen(q)) == least);
        if of.is_empty() {
            return Err(format!("{}: there is no such piece", p.key));
        }
        let piece = of[rng.below(of.len())];
        used.push(&piece.key);
        sites.push(Site {
            piece,
            near: p.near,
            shut: !p.after.is_empty(),
        });
    }
    let masses = KINDS.map(|k| r.masses.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32);
    let land = land::lay(&sites, r.size, &masses, seed)?;

    let (mut area, mut art) = (Map::new(), Map::new());
    let mut features = Map::new();
    let (walks, holes) = land.outlines();
    let poly = |p: &Vec<V2>| json!({ "poly": p.iter().map(|q| at(*q)).collect::<Vec<_>>() });
    let kind = |k: u8| KINDS.get(usize::from(k)).copied().unwrap_or("rim");
    area.insert("walk".into(), walks.iter().map(poly).collect());
    let wet = |k: u8| kind(k) == "water";
    let solid = holes.iter().filter(|h| !wet(h.0)).map(|h| poly(&h.1));
    area.insert("block".into(), solid.collect());
    let water = holes.iter().filter(|h| wet(h.0)).map(|h| poly(&h.1));
    area.insert("water".into(), water.collect());
    let tagged = holes
        .iter()
        .map(|(k, p)| json!({ "kind": kind(*k), "shape": poly(p) }));
    art.insert("masses".into(), tagged.collect());
    let whole =
        json!({ "poly": [[0, 0], at(v2(r.size.x, 0.0)), at(r.size), at(v2(0.0, r.size.z))] });
    art.insert(
        "ground".into(),
        json!([{ "kind": r.ground[0], "shape": whole }]),
    );
    let mut placed = vec![];
    for ((put, site), def) in land.places.iter().zip(&sites).zip(&r.places) {
        let (a, mut looks) = site.piece.placed(put)?;
        append(&mut area, a);
        if let Some(Value::Object(f)) = looks.remove("features") {
            append(&mut features, f);
        }
        append(&mut art, looks);
        placed.push(json!({
            "key": site.piece.key, "court": def.key, "at": at(put.by), "mirrored": put.mirrored
        }));
    }
    if let Some(b) = &r.brook {
        let all = flows(b, r, &sites, &land.places, &mut rng)?;
        for (list, into) in [("water", &mut area), ("masses", &mut art)] {
            let of = into.entry(list).or_insert_with(|| json!([]));
            let of = of.as_array_mut().ok_or("water")?;
            of.extend(all.iter().map(|p| {
                if list == "water" {
                    poly(p)
                } else {
                    json!({ "kind": "water", "shape": poly(p) })
                }
            }));
        }
    }
    let mut gates: Vec<Value> = land
        .doors
        .iter()
        .map(|d| {
            let def = &r.places[d.place];
            let wall: Vec<Value> = d.wall.into_iter().map(short).collect();
            json!({ "key": format!("to_{}", def.key), "wall": wall, "after": def.after })
        })
        .collect();

    for s in &r.sluices {
        let mut s = s.clone();
        let k = s
            .remove("place")
            .and_then(|p| Some(p.as_str()?.to_string()));
        let k = k.ok_or("a sluice without a place")?;
        let i = r
            .places
            .iter()
            .position(|p| p.key == k)
            .ok_or(format!("where is {k}?"))?;
        let put = land.places[i];
        let of = |v: &Value| -> Result<V2, Fault> {
            serde_json::from_value(v.clone()).map_err(|e| e.to_string())
        };
        let wall: Vec<f32> =
            serde_json::from_value(s["wall"].clone()).map_err(|e| e.to_string())?;
        let [x0, z0, x1, z1, thick] = wall[..] else {
            return Err(format!("{k}: a wall has five numbers"));
        };
        let (a, b) = (put.at(v2(x0, z0)), put.at(v2(x1, z1)));
        s.insert(
            "wall".into(),
            json!([short(a.x), short(a.z), short(b.x), short(b.z), short(thick)]),
        );
        if s.contains_key("lever") {
            let lever = of(&s["lever"]["at"])?;
            s["lever"]["at"] = at(put.at(lever));
        }
        if let Some(p) = s.get_mut("pool") {
            crate::piece::move_shape(p, &put).ok_or(format!("{k}: a pool is a shape"))?;
        }
        s.entry("after").or_insert_with(|| json!([]));
        gates.push(Value::Object(s));
    }

    let first = land.places[0];
    let start = first.at(sites[0]
        .piece
        .spots
        .start
        .ok_or("the first place has no start")?);
    let mut out = Map::new();
    for (k, v) in [
        ("id", json!(r.id)),
        ("key", json!(r.key)),
        ("name", json!(r.name)),
        ("line", json!(r.line)),
        ("level", json!(r.level)),
        ("danger", json!(r.danger)),
        ("start", at(start)),
        ("gates", json!(gates)),
        ("groups", json!([])),
    ] {
        out.insert(k.into(), v);
    }
    if r.act != 1 {
        out.insert("act".into(), json!(r.act));
    }
    for k in AREA {
        if let Some(v) = area.remove(k) {
            out.insert(k.into(), v);
        }
    }
    // (Without the gates' keys, which name groups that are not there yet.)
    let def: AreaDef = serde_json::from_value(Value::Object(out.clone()))
        .map_err(|e| format!("the pieces make no area: {e}"))?;
    let ground = Ground::new(&def);

    // The way, and trodden paths between all places that are joined.
    let (mut way, mut legs) = (vec![start], vec![]);
    let stops = r.places.iter().zip(&land.places).filter(|(d, _)| d.way);
    for (_, put) in stops.skip(1) {
        let from = way[way.len() - 1];
        legs.push(way.len());
        way.extend(walk(&ground, from, ground.free(put.by, 0.8, u32::MAX)));
    }
    // Where the calm part begins.
    let calm = match r.calm {
        0 => way.len(),
        n => legs[legs.len().saturating_sub(n)],
    };
    let mut paths = vec![];
    for (a, b) in &land.joined {
        let (a, b) = (land.places[*a].by, land.places[*b].by);
        let line = walk(
            &ground,
            ground.free(a, 0.8, u32::MAX),
            ground.free(b, 0.8, u32::MAX),
        );
        let points: Vec<Value> = line.iter().step_by(7).map(|p| at(*p)).collect();
        let width = short(rng.range(1.8, 3.2));
        paths.push(json!({ "kind": r.ground[1], "points": points, "width": width }));
    }
    if r.chaff > 0.0 && calm < way.len() {
        let line: Vec<V2> = way[calm..].iter().step_by(6).copied().collect();
        let points: Vec<Value> = line.iter().map(|p| at(*p)).collect();
        paths.push(json!({ "kind": "chaff", "points": points, "width": r.chaff }));
        let one = |w: &[V2]| {
            let wall = [w[0].x, w[0].z, w[1].x, w[1].z, r.chaff].map(short);
            json!({ "kind": "stubble", "shape": { "wall": wall } })
        };
        let patches = out.entry("patches").or_insert_with(|| json!([]));
        let patches = patches.as_array_mut().ok_or("patches")?;
        patches.extend(line.windows(2).map(one));
    }

    let free = |room: f32| -> Vec<V2> {
        let flow = ground.flow(start, u32::MAX, 4000.0);
        let all = (0..land.solid.len()).map(|i| land.at(i));
        all.filter(|p| ground.clearance(*p, u32::MAX) > room && flow.distance(*p).is_some())
            .collect()
    };
    if r.sturdy != 1.0 {
        out.insert("sturdy".into(), json!(r.sturdy));
    }
    if !r.helpers.is_empty() {
        out.insert("helpers".into(), json!(r.helpers));
    }
    if let Some(t) = &r.tide {
        out.insert("tide".into(), t.clone());
    }
    if let Some(f) = &r.flats {
        let mut high: Vec<Value> = vec![];
        for k in &f.dry {
            let i = r.places.iter().position(|p| p.key == *k);
            let i = i.ok_or(format!("dry: where is {k}?"))?;
            let q = land.places[i].by;
            let wide = sites[i].piece.land.unwrap_or(10.0) * 0.82;
            high.push(json!({ "circle": [short(q.x), short(q.z), short(wide)] }));
        }
        if f.bank > 0.0 {
            let ends = legs.iter().skip(1).copied().chain([way.len()]);
            for (k, (from, to)) in legs.iter().copied().zip(ends).enumerate() {
                if f.sunk.contains(&k) {
                    continue;
                }
                let mut line: Vec<V2> = way[from..to].iter().step_by(6).copied().collect();
                line.push(way[to - 1]);
                for w in line.windows(2).filter(|w| w[0].dist(w[1]) > 0.1) {
                    let wall = [w[0].x, w[0].z, w[1].x, w[1].z, f.bank].map(short);
                    high.push(json!({ "wall": wall }));
                }
            }
        }
        for _ in 0..f.mounds {
            let p = v2(
                rng.range(8.0, r.size.x - 8.0),
                rng.range(8.0, r.size.z - 8.0),
            );
            let wide = f.mound * rng.range(0.7, 1.3);
            high.push(json!({ "circle": [short(p.x), short(p.z), short(wide)] }));
        }
        let mut sheets = vec![];
        let mut before: Option<V2> = None;
        for k in &f.only {
            let i = r.places.iter().position(|p| p.key == *k);
            let i = i.ok_or(format!("only: where is {k}?"))?;
            let q = land.places[i].by;
            let wide = sites[i].piece.land.unwrap_or(10.0) + 7.0;
            sheets.push(json!({ "circle": [short(q.x), short(q.z), short(wide)] }));
            if let Some(b) = before {
                let wall = [b.x, b.z, q.x, q.z, wide * 1.6].map(short);
                sheets.push(json!({ "wall": wall }));
            }
            before = Some(q);
        }
        if sheets.is_empty() {
            let all = [
                [0.0, 0.0],
                [r.size.x, 0.0],
                [r.size.x, r.size.z],
                [0.0, r.size.z],
            ];
            sheets.push(json!({ "poly": all }));
        }
        let flats = out.entry("flats").or_insert_with(|| json!([]));
        let flats = flats.as_array_mut().ok_or("flats")?;
        for (i, shape) in sheets.into_iter().enumerate() {
            let flat = json!({
                "shape": shape, "wade": f.wade, "deep": f.deep, "without": high
            });
            flats.insert(i, flat);
        }
    }

    // Things that stand around. (They are part of the ground: everything after them keeps clear.)
    let open: Vec<V2> = free(2.6);
    let trodden: Vec<V2> = paths
        .iter()
        .filter_map(|p| p["points"].as_array())
        .flatten()
        .filter_map(|p| Some(v2(p[0].as_f64()? as f32, p[1].as_f64()? as f32)))
        .collect();
    let mut strewn: Vec<V2> = vec![];
    if let Some(road) = &r.road {
        let of = |p: V2| {
            let mut all = land.places.iter().zip(&sites);
            // (Nothing grows in a large one: it has walls of its own.)
            let r = |s: &Site| {
                s.piece
                    .land
                    .map_or(10.0, |r| if r > 20.0 { r } else { r * 0.6 })
            };
            all.any(|(q, s)| q.by.dist(p) < r(s))
        };
        let keep = |p: V2| !of(p) && ground.clearance(p, u32::MAX) > 2.4;
        let all = hedges(road, &way, (&trodden, &open), keep, &mut rng);
        let mut looks = vec![];
        for [a, b] in &all {
            let wall =
                json!({ "wall": [short(a.x), short(a.z), short(b.x), short(b.z), HEDGE * 2.0] });
            looks.push(json!({ "kind": road.hedge, "shape": wall }));
            if let Some(Value::Array(block)) = out.get_mut("block") {
                block.push(wall);
            }
            // (Nothing stands in them.)
            let n = (a.dist(*b) / 3.0).ceil();
            strewn.extend((0..=n as usize).map(|i| *a + (*b - *a) * (i as f32 / n)));
        }
        art.insert("hedges".into(), looks.into());
        let points: Vec<Value> = way.iter().step_by(7).map(|p| at(*p)).collect();
        paths.push(json!({ "kind": road.kind, "points": points, "width": road.width }));
    }
    // Lights along the way: one finds it without a map.
    if let Some(l) = &r.lights {
        for (k, p) in way.iter().enumerate().skip(16).step_by(34) {
            let ahead = (way[(k + 4).min(way.len() - 1)] - *p).unit().side();
            let side = if k % 68 < 34 { 2.3 } else { -2.3 };
            let q = *p + ahead * side;
            if ground.clearance(q, u32::MAX) < 1.7 || shut_in(&land, &sites, &r.places, q) {
                continue;
            }
            strewn.push(q);
            let mut one = l.clone();
            one.insert("at".into(), at(q));
            let all = out.entry("props").or_insert_with(|| json!([]));
            if let Some(all) = all.as_array_mut() {
                all.push(Value::Object(one));
            }
        }
    }
    for s in &r.strewn {
        let mut s = s.clone();
        let n = s.remove("n").and_then(|n| n.as_u64()).unwrap_or(1);
        let own = |p: V2| {
            let all = land.places.iter().zip(&sites);
            all.into_iter()
                .any(|(q, s)| q.by.dist(p) < s.piece.land.unwrap_or(10.0))
        };
        let mut left = n;
        for _ in 0..n * 30 {
            if left == 0 {
                break;
            }
            let near = open[rng.below(open.len())];
            let p = rng.around(near, 0.9);
            let room = strewn.iter().map(|q| q.dist(p)).fold(f32::MAX, f32::min);
            let clear = trodden.iter().all(|q| q.dist(p) > 3.4) && p.dist(start) > 8.0;
            if room < 4.2 || !clear || own(p) || ground.clearance(p, u32::MAX) < 2.4 {
                continue;
            }
            strewn.push(p);
            let mut one = s.clone();
            one.insert("at".into(), at(p));
            one.insert("yaw".into(), json!(rng.below(24) * 15));
            let all = out.entry("props").or_insert_with(|| json!([]));
            if let Some(all) = all.as_array_mut() {
                all.push(Value::Object(one));
            }
            left -= 1;
        }
    }
    let def: AreaDef = serde_json::from_value(Value::Object(out.clone()))
        .map_err(|e| format!("what is strewn makes no area: {e}"))?;
    let ground = Ground::new(&def);
    let free = |room: f32| -> Vec<V2> {
        let flow = ground.flow(start, u32::MAX, 4000.0);
        let all = (0..land.solid.len()).map(|i| land.at(i));
        all.filter(|p| ground.clearance(*p, u32::MAX) > room && flow.distance(*p).is_some())
            .collect()
    };

    let mut fires: Vec<(String, V2)> = vec![];
    for ((d, s), put) in r.places.iter().zip(&sites).zip(&land.places) {
        if d.fire {
            let p = s.piece.spots.fire.or(s.piece.spots.start);
            let p = p.ok_or(format!("{}: no place for a fire", d.key))?;
            fires.push((d.key.clone(), ground.free(put.at(p), 0.7, u32::MAX)));
        }
    }
    let mut put = Placer {
        free: free(1.9),
        taken: vec![],
    };
    let shut = |p: V2| shut_in(&land, &sites, &r.places, p);
    let quiet = |p: V2| {
        p.dist(start) > PEACE + 4.0
            && fires.iter().all(|f| f.1.dist(p) > PEACE)
            && way[calm..].iter().all(|q| q.dist(p) > CALM)
    };
    let to_way = |p: V2| way.iter().map(|q| q.dist(p)).fold(f32::MAX, f32::min);
    let mut groups: Vec<(usize, Value)> = vec![];
    let mut posts: Vec<V2> = vec![];
    let on = r.packs.iter().filter(|p| !p.off && p.at.is_none()).count();
    let mut n = 0;
    // (Those with a place of their own first, then those on the way, then the rest.)
    let rank = |p: &Pack| match (&p.at, p.off) {
        (Some(_), _) => 0,
        (None, false) => 1,
        _ => 2,
    };
    let mut order: Vec<usize> = (0..r.packs.len()).collect();
    order.sort_by_key(|i| rank(&r.packs[*i]));
    for i in order {
        let pack = &r.packs[i];
        let middle = if let Some(k) = &pack.at {
            let (k, which) = match k.split_once('/') {
                Some((k, n)) => (
                    k,
                    Some(n.parse::<usize>().map_err(|e| format!("{k}: {e}"))?),
                ),
                None => (k.as_str(), None),
            };
            let j = r.places.iter().position(|p| p.key == *k);
            let j = j.ok_or(format!("{}: where is {k}?", pack.key))?;
            let all = &sites[j].piece.spots.fight;
            let [x, z, _] = *all
                .get(which.unwrap_or_else(|| rng.below(all.len().max(1))))
                .ok_or(format!("{k}: no place for a fight"))?;
            Some(land.places[j].at(v2(x, z)))
        } else if !pack.off {
            // Along the way, one after the other, a little beside it.
            n += 1;
            let k = (n as f32 - 0.35) / on as f32 * (calm - 1) as f32;
            let near = way[(k as usize).min(way.len() - 1)];
            // (Closer together or farther off the way, if there is no better place.)
            [(0.85, 17.0), (0.75, 26.0), (0.65, 40.0)]
                .iter()
                .find_map(|(apart, off)| {
                    put.best(&mut rng, 900, |p, room| {
                        let far = p.dist(near);
                        let ok = room > ROOM * apart && quiet(p) && !shut(p) && far < *off;
                        if ok { off + 1.0 - far } else { 0.0 }
                    })
                })
        } else {
            put.best(&mut rng, 500, |p, room| {
                let ok = room > ROOM && quiet(p) && !shut(p) && to_way(p) > 13.0;
                if ok { room.min(40.0) } else { 0.0 }
            })
        };
        let Some(middle) = middle else {
            return Err(format!("{}: no room for this pack", pack.key));
        };
        put.taken.push(middle);
        // (Where one still gets past on both sides, and not on the trodden way.)
        let mut left = pack.posts;
        for _ in 0..200 {
            if left == 0 {
                break;
            }
            let p = middle
                + V2::from_angle(rng.range(0.0, std::f32::consts::TAU)) * rng.range(3.5, 7.5);
            let apart = posts.iter().all(|q: &V2| q.dist(p) > 5.0);
            let trodden = trodden.iter().any(|q| q.dist(p) < 1.6);
            if apart && !trodden && ground.clearance(p, u32::MAX) > 1.8 {
                posts.push(p);
                left -= 1;
            }
        }
        groups.push((
            i,
            pack_at(pack, middle, &mut rng, &ground, (start, &way, &fires)),
        ));
    }
    groups.sort_by_key(|g| g.0);
    if !posts.is_empty() {
        let all = out.entry("perches").or_insert_with(|| json!([]));
        let all = all.as_array_mut().ok_or("perches")?;
        all.extend(posts.iter().map(|p| at(*p)));
    }
    // (Only to be seen: what stops feet are the perches, and shots go over them.)
    if let Some(Value::Array(all)) = out.get("perches").cloned() {
        let one = |p| json!({ "mesh": "vane_post", "at": p, "r": 0 });
        let props = out.entry("props").or_insert_with(|| json!([]));
        let props = props.as_array_mut().ok_or("props")?;
        props.extend(all.into_iter().map(one));
    }

    let mut finds = vec![];
    let mut found: Vec<V2> = vec![];
    let hidden = free(1.0);
    let reached = ground.flow(start, u32::MAX, 4000.0);
    let mut notes = r.notes.iter().cycle();
    let mut busy: Vec<V2> = put.taken.clone();
    busy.extend(fires.iter().map(|f| f.1));
    for kind in ["chest", "shrine", "note", "gold", "pot"] {
        let n = r.finds.get(kind).and_then(Value::as_u64).unwrap_or(0);
        for _ in 0..n {
            // Where there is nothing at all, first of all.
            let empty = |p: &V2| busy.iter().map(|q| q.dist(*p)).fold(f32::MAX, f32::min);
            let lonely = hidden.iter().filter(|p| !shut(**p));
            let lonely = lonely.max_by(|a, b| empty(a).total_cmp(&empty(b)));
            let mut best = match lonely.filter(|p| empty(p) > 19.0) {
                Some(p) => (f32::MAX, Some(*p)),
                None => (0.0, None),
            };
            for _ in 0..160 {
                let p = hidden[rng.below(hidden.len())];
                let room = found.iter().map(|q| q.dist(p)).fold(60.0, f32::min);
                let wall = ground.clearance(p, u32::MAX);
                let off = to_way(p);
                let worth = match kind {
                    // Off the way, at walls, and some of them where a pack is.
                    "chest" => room * (off.min(40.0) + 8.0) / (wall + 0.5),
                    "pot" => room.min(12.0) * (30.0 - off).max(2.0) / (wall + 0.3),
                    "shrine" => room * (30.0 - (off - 12.0).abs()).max(1.0),
                    _ => room / (1.0 + (off - 7.0).abs() * 0.1),
                };
                if room > 5.0 && !shut(p) && worth > best.0 {
                    best = (worth, Some(p));
                }
            }
            let Some(p) = best.1 else { continue };
            found.push(p);
            busy.push(p);
            let mut f = json!({ "kind": kind, "at": at(p) });
            if kind == "note"
                && let Some(t) = notes.next()
            {
                f["text"] = json!(t);
            }
            finds.push(f);
            // Pots stand together.
            if kind == "pot" {
                for _ in 0..rng.below(4) {
                    let q = ground.free(rng.around(p, 1.6), 0.8, u32::MAX);
                    if reached.distance(q).is_none() {
                        continue;
                    }
                    finds.push(json!({ "kind": kind, "at": at(q) }));
                }
            }
        }
    }
    // What has come to lie where nobody can get to it: by hand, or every other find would lie elsewhere too.
    for [from, to] in &r.moved {
        let it = finds.iter_mut().find(|f| f["at"] == at(*from));
        it.ok_or(format!("moved: nothing lies at {}, {}", from.x, from.z))?["at"] = at(*to);
    }
    let index = |k: &str| r.places.iter().position(|p| p.key == *k);
    let mut events = vec![];
    for e in &r.events {
        events.push(Value::Object(event(
            e,
            &sites,
            &land.places,
            &ground,
            index,
        )?));
    }
    let put_there = |all: &[Map<String, Value>], exact: bool| -> Result<Vec<Value>, Fault> {
        let one = |p: &Map<String, Value>| {
            let mut p = p.clone();
            let place = p.remove("place").ok_or("something without a place")?;
            let i = place.as_str().and_then(index);
            let i = i.ok_or(format!("where is {place}?"))?;
            let by = p.remove("by").unwrap_or(json!([0, 0]));
            let by: V2 = serde_json::from_value(by).map_err(|e| e.to_string())?;
            let to = land.places[i].at(by);
            let to = if exact {
                to
            } else {
                ground.free(to, 0.5, u32::MAX)
            };
            // (What falls to one side falls to the other in a mirrored place.)
            if exact && land.places[i].mirrored {
                let turn = p.get("turn").and_then(Value::as_f64).unwrap_or(0.0);
                p.insert("turn".into(), json!(-turn));
            }
            p.insert("at".into(), at(to));
            Ok(Value::Object(p))
        };
        all.iter().map(one).collect()
    };
    let (people, hums) = (put_there(&r.people, false)?, put_there(&r.hums, false)?);
    let topples = put_there(&r.topples, true)?;
    let mut exits = vec![];
    for w in &r.ways {
        let i = index(&w.court).ok_or(format!("the way to {}: which place?", w.to))?;
        let taken = r.ways.iter().take_while(|o| o.to != w.to);
        let n = taken.filter(|o| o.court == w.court).count();
        let all = &sites[i].piece.spots.exit;
        let [x, z, radius] = *all
            .get(n)
            .ok_or(format!("{}: no place for the way to {}", w.court, w.to))?;
        let p = land.places[i].at(v2(x, z));
        exits.push(w.exit(json!([short(p.x), short(p.z), short(radius)])));
    }
    let ways: Vec<Value> = fires
        .iter()
        .map(|(k, p)| {
            let lit = r.places.iter().find(|d| d.key == *k).map(|d| &d.lit);
            json!({ "key": k, "at": at(*p), "after": lit })
        })
        .collect();
    for (k, v) in [
        ("waypoints", ways),
        ("groups", groups.into_iter().map(|g| g.1).collect()),
        ("finds", finds),
        ("events", events),
        ("people", people),
        ("hums", hums),
        ("topples", topples),
        ("exits", exits),
    ] {
        out.insert(k.into(), Value::Array(v));
    }
    let mut hazards = vec![];
    for h in &r.hazards {
        let mut h = h.clone();
        // (In one place, or everywhere.)
        let zone = match h.remove("place") {
            Some(p) => {
                let i = p.as_str().and_then(index);
                let i = i.ok_or(format!("where is {p}?"))?;
                let by = h.remove("by").unwrap_or(json!([0, 0]));
                let by: V2 = serde_json::from_value(by).map_err(|e| e.to_string())?;
                let r = h.remove("within").and_then(|r| r.as_f64()).unwrap_or(10.0);
                let m = land.places[i].at(by);
                json!({ "circle": [short(m.x), short(m.z), r] })
            }
            None => whole.clone(),
        };
        h.insert("zone".into(), zone);
        hazards.push(Value::Object(h));
    }
    out.insert("hazards".into(), hazards.into());

    let stones = r.stones.as_ref().filter(|_| seed == r.seed);
    if stones.is_some() || r.rows.is_some() {
        let v2_of = |v: &Value| -> Option<V2> {
            Some(v2(v.get(0)?.as_f64()? as f32, v.get(1)?.as_f64()? as f32))
        };
        let mut clear: crate::stones::Clear = vec![(start, 5.0)];
        // Paths, from point to point.
        for p in &paths {
            let points = p["points"].as_array().into_iter().flatten();
            let points: Vec<V2> = points.filter_map(v2_of).collect();
            let wide = p["width"].as_f64().unwrap_or(2.0) as f32 / 2.0 + 0.5;
            for two in points.windows(2) {
                let n = two[0].dist(two[1]).ceil().max(1.0);
                let one = |k: usize| two[0] + (two[1] - two[0]) * (k as f32 / n);
                clear.extend((0..=n as usize).map(|k| (one(k), wide)));
            }
        }
        // Where one fights, rests, finds something, talks or goes on.
        clear.extend(put.taken.iter().map(|p| (*p, 5.0)));
        for g in out["groups"].as_array().into_iter().flatten() {
            clear.extend(v2_of(&g["rest"]).map(|p| (p, 1.5)));
            let walks = g["walks"].as_array().into_iter().flatten();
            let walks: Vec<V2> = walks.filter_map(v2_of).collect();
            for two in walks.windows(2) {
                let n = two[0].dist(two[1]).ceil().max(1.0);
                let one = |k: usize| two[0] + (two[1] - two[0]) * (k as f32 / n);
                clear.extend((0..=n as usize).map(|k| (one(k), 1.3)));
            }
        }
        clear.extend(fires.iter().map(|f| (f.1, 3.0)));
        for (key, room) in [
            ("finds", 1.4),
            ("events", 3.0),
            ("people", 1.5),
            ("exits", 3.5),
        ] {
            for x in out.get(key).and_then(Value::as_array).into_iter().flatten() {
                let at = v2_of(&x["at"]).into_iter();
                let points = x["points"].as_array().into_iter().flatten();
                clear.extend(at.chain(points.filter_map(v2_of)).map(|p| (p, room)));
            }
        }
        let mut new = match stones {
            Some(text) => crate::stones::thin(text, &ground, &clear)?,
            None => vec![],
        };
        if let Some(rows) = &r.rows {
            // (More room than for stones: one sees less among trees.)
            clear.extend(way.iter().chain(&trodden).map(|p| (*p, rows.off)));
            clear.extend(put.taken.iter().map(|p| (*p, rows.fights)));
            let places = land.places.iter().zip(&sites);
            clear.extend(places.map(|(q, s)| (q.by, s.piece.land.unwrap_or(10.0) * 0.85)));
            new.extend(rows.plant(r.size, &ground, &clear, seed)?);
        }
        let props = out.entry("props").or_insert_with(|| json!([]));
        props.as_array_mut().ok_or("props")?.extend(new);
    }
    for (key, new) in &r.rebuilt {
        let i = r.places.iter().position(|p| p.key == *key);
        let i = i.ok_or(format!("rebuilt: where is {key}?"))?;
        let new = pieces.iter().find(|p| new == p.key.as_str());
        let new = new.ok_or(format!("rebuilt: {key} as what?"))?;
        placed[i]["key"] = json!(new.key);
        let (old, put) = (sites[i].piece, &land.places[i]);
        rebuild(old, new, put, [&mut out, &mut art, &mut features])?;
    }
    if !r.rebuilt.is_empty() {
        still_free(&out, &[])?;
    }
    if let Some(b) = &r.breaks {
        crate::breaks::furnish(&mut out, b, &way, seed)?;
    }
    let was = plots(r, pieces, [&mut out, &mut art, &mut features])?;
    let mut looks = Map::new();
    looks.insert("title".into(), json!(r.name));
    looks.insert("seed".into(), json!(seed));
    looks.insert("pieces".into(), json!(placed));
    looks.insert("paths".into(), json!(paths));
    for k in ["ground", "masses", "hedges"].into_iter().chain(ART) {
        if let Some(v) = art.remove(k) {
            looks.insert(k.into(), v);
        }
    }
    looks.insert("features".into(), Value::Object(features));
    if let Some(was) = was {
        looks.insert("plots".into(), was);
    }
    looks.extend(r.art.clone());
    let made = Made {
        area: Value::Object(out),
        art: Value::Object(looks),
    };
    Ok((made, Laid { land, way }))
}

/// Takes away all that one piece has brought, and puts down another in the same place.
fn rebuild(
    old: &Piece,
    new: &Piece,
    put: &Put,
    [area, art, features]: [&mut Map<String, Value>; 3],
) -> Result<(), Fault> {
    let ((gone, mut looks), (a, mut more)) = (old.placed(put)?, new.placed(put)?);
    let less = |of: &mut Map<String, Value>, gone: &Map<String, Value>| {
        for (k, all) in gone {
            let Some(of) = of.get_mut(k).and_then(Value::as_array_mut) else {
                continue;
            };
            for g in all.as_array().into_iter().flatten() {
                if let Some(i) = of.iter().position(|v| v == g) {
                    of.remove(i);
                }
            }
        }
    };
    if let Some(Value::Object(f)) = looks.remove("features") {
        less(features, &f);
    }
    if let Some(Value::Object(f)) = more.remove("features") {
        append(features, f);
    }
    less(area, &gone);
    less(art, &looks);
    append(area, a);
    append(art, more);
    Ok(())
}

/// Puts down the plots, and says what was there before: the builder of pictures strews the map as it was, and only then
/// builds on it (`tools/artgen/area.py`), so that not one stone elsewhere moves.
fn plots(
    r: &Wild,
    pieces: &[Piece],
    [area, art, features]: [&mut Map<String, Value>; 3],
) -> Result<Option<Value>, Fault> {
    if r.plots.is_empty() {
        return Ok(None);
    }
    let before = [area.clone(), art.clone(), features.clone()];
    let mut gone: [Map<String, Value>; 3] = Default::default();
    let near = |v: &Value, p: V2| {
        let q: Option<V2> = serde_json::from_value(v.clone()).ok();
        q.is_some_and(|q| q.dist(p) < 0.5)
    };
    let covers = |v: &Value, p: V2| {
        let s: Option<Shape> = serde_json::from_value(v.clone()).ok();
        s.is_some_and(|s| s.contains(p))
    };
    for plot in &r.plots {
        for p in &plot.takes {
            let mut n = 0;
            let mut less =
                |of: usize, all: &mut Map<String, Value>, k: &str, it: &dyn Fn(&Value) -> bool| {
                    let was = before[of].get(k).and_then(Value::as_array);
                    let now = all.get_mut(k).and_then(Value::as_array_mut);
                    for (i, v) in was.into_iter().flatten().enumerate().filter(|v| it(v.1)) {
                        // (Counted as they lay at first: that is how they are put back.)
                        let list = gone[of].entry(k).or_insert_with(|| json!([]));
                        let list = list.as_array_mut().into_iter();
                        list.for_each(|l| l.push(json!([i, v])));
                        n += 1;
                    }
                    now.into_iter().for_each(|a| a.retain(|v| !it(v)));
                };
            less(0, area, "block", &|v| covers(v, *p));
            less(0, area, "props", &|v| {
                v.get("breaks").is_none() && near(&v["at"], *p)
            });
            for k in ["masses", "hedges"] {
                less(1, art, k, &|v| covers(&v["shape"], *p));
            }
            less(1, art, "props", &|v| near(&json!([v[1], v[2]]), *p));
            less(2, features, "puddles", &|v| near(&json!([v[0], v[1]]), *p));
            if n == 0 {
                return Err(format!(
                    "{}: nothing to take at {}, {}",
                    plot.piece, p.x, p.z
                ));
            }
        }
    }
    for plot in &r.plots {
        let piece = pieces.iter().find(|p| p.key == plot.piece);
        let piece = piece.ok_or(format!("plots: what is {}?", plot.piece))?;
        let put = Put {
            by: plot.at,
            mirrored: false,
        };
        let (a, mut looks) = piece.placed(&put)?;
        if let Some(Value::Object(f)) = looks.remove("features") {
            append(features, f);
        }
        append(area, a);
        append(art, looks);
    }
    still_free(area, &shut_spots(&before[0])?)?;
    let mut was = Map::new();
    for ((name, then), gone) in ["area", "art", "features"].iter().zip(&before).zip(gone) {
        let mut one = Map::new();
        for (k, v) in then.iter().filter_map(|(k, v)| Some((k, v.as_array()?))) {
            let gone = gone.get(k).cloned().unwrap_or(json!([]));
            one.insert(k.clone(), json!({ "many": v.len(), "gone": gone }));
        }
        was.insert((*name).into(), Value::Object(one));
    }
    let zones: Vec<Value> = r
        .plots
        .iter()
        .map(|p| json!([p.at.x, p.at.z, p.r]))
        .collect();
    Ok(Some(json!({ "zones": zones, "before": was })))
}

/// Whoever stood somewhere, and whatever lay there, still has room. (Not asked of what had none before.)
fn still_free(area: &Map<String, Value>, before: &[V2]) -> Result<(), Fault> {
    let now = shut_spots(area)?;
    match now.iter().find(|p| !before.contains(p)) {
        Some(p) => Err(format!("rebuilt over {}, {}", p.x, p.z)),
        None => Ok(()),
    }
}

/// Spots that mean something and that nobody can stand on or get to.
fn shut_spots(area: &Map<String, Value>) -> Result<Vec<V2>, Fault> {
    let def: AreaDef = serde_json::from_value(Value::Object(area.clone()))
        .map_err(|e| format!("what is rebuilt makes no area: {e}"))?;
    let ground = Ground::new(&def);
    let flow = ground.flow(def.start, u32::MAX, 4000.0);
    // (What names a spot, wherever it is written.)
    fn spots(v: &Value, all: &mut Vec<V2>) {
        let one = |v: &Value| -> Option<V2> { serde_json::from_value(v.clone()).ok() };
        match v {
            Value::Object(o) => {
                for (k, v) in o {
                    match k.as_str() {
                        "at" | "to" | "rest" if one(v).is_some() => all.extend(one(v)),
                        "points" | "walks" => {
                            all.extend(v.as_array().into_iter().flatten().filter_map(one));
                        }
                        _ => spots(v, all),
                    }
                }
            }
            Value::Array(a) => a.iter().for_each(|v| spots(v, all)),
            _ => {}
        }
    }
    let mut all = vec![];
    for k in ["groups", "finds", "events", "people", "waypoints"] {
        spots(area.get(k).unwrap_or(&Value::Null), &mut all);
    }
    all.retain(|p| ground.clearance(*p, u32::MAX) < 0.5 || flow.distance(*p).is_none());
    Ok(all)
}

/// Whether this is inside of a place that is shut.
fn shut_in(land: &Land, sites: &[Site], defs: &[PlaceDef], p: V2) -> bool {
    let all = defs.iter().zip(&land.places).zip(sites);
    all.into_iter()
        .filter(|((d, _), _)| !d.after.is_empty())
        .any(|((_, q), s)| q.by.dist(p) < s.piece.land.unwrap_or(10.0) + 6.0)
}

fn pack_at(
    pack: &Pack,
    middle: V2,
    rng: &mut Rng,
    ground: &Ground,
    (start, way, fires): (V2, &[V2], &[(String, V2)]),
) -> Value {
    let near = |a: &&V2, b: &&V2| a.dist(middle).total_cmp(&b.dist(middle));
    // (Where one comes from.)
    let from = way
        .iter()
        .position(|p| Some(p) == way.iter().min_by(near))
        .and_then(|i| way.get(i.saturating_sub(14)))
        .copied()
        .unwrap_or(start);
    let ahead = (middle - from).unit();
    let radius = ground.clearance(middle, u32::MAX).clamp(2.6, 3.0) + 4.0;
    let mut waves = vec![];
    for wave in &pack.waves {
        let mut all = vec![];
        for p in wave {
            let off = p.place.off();
            let to = middle + ahead * (off.x * radius) + ahead.side() * (off.z * radius);
            let mut s = p.spawn.clone();
            s.insert("at".into(), at(ground.free(to, 0.75, u32::MAX)));
            all.push(Value::Object(s));
        }
        waves.push(Value::Array(all));
    }
    let sight = match pack.mood {
        Mood::Awake | Mood::Walks => 1.0,
        Mood::Busy => 0.6,
        Mood::Asleep => 0.35,
    };
    let mut walks = vec![];
    if pack.mood == Mood::Walks {
        // There and back, as far as one can go straight on.
        let mut ends = vec![];
        for k in 0..12 {
            let d = V2::from_angle(k as f32 * std::f32::consts::FRAC_PI_6);
            let far = (3..=11).map(|m| m as f32 * 2.0);
            let far = far.take_while(|m| ground.clear(middle, middle + d * *m, 1.0, u32::MAX));
            ends.push((far.last().unwrap_or(0.0), d));
        }
        ends.sort_by(|a, b| b.0.total_cmp(&a.0));
        let first = ends[0];
        let other = ends.iter().skip(1).find(|e| e.1.dot(first.1) < 0.3);
        walks.push(at(middle + first.1 * first.0));
        if let Some(o) = other {
            walks.push(at(middle));
            walks.push(at(middle + o.1 * o.0));
        }
        walks.push(at(middle));
    }
    let _ = rng;
    let rest = fires.iter().map(|f| f.1).chain([start]);
    let rest = rest.min_by(|a, b| a.dist(middle).total_cmp(&b.dist(middle)));
    json!({
        "key": pack.key,
        "zone": [short(middle.x), short(middle.z), short(radius)],
        "rest": at(ground.free(rest.unwrap_or(start), 0.7, u32::MAX)),
        "left": pack.left, "ground": "open", "new": pack.new, "side": pack.off,
        "sight": short(sight), "walks": walks, "pack": true, "waves": waves,
    })
}

/// An event of a recipe: `place` says where, `to` (of what it does) names another place.
fn event(
    e: &Map<String, Value>,
    sites: &[Site],
    places: &[Put],
    ground: &Ground,
    index: impl Fn(&str) -> Option<usize>,
) -> Result<Map<String, Value>, Fault> {
    let mut e = e.clone();
    let key = e
        .get("key")
        .and_then(Value::as_str)
        .unwrap_or("?")
        .to_string();
    let spot = |name: &str, n: usize| -> Result<V2, Fault> {
        // (`farm/1`: the second place for an event there.)
        let (name, n) = match name.split_once('/') {
            Some((name, k)) => (name, k.parse().map_err(|_| format!("{key}: {name}/{k}?"))?),
            None => (name, n),
        };
        let i = index(name).ok_or(format!("{key}: where is {name}?"))?;
        let all = &sites[i].piece.spots.event;
        let p = all.get(n).copied().unwrap_or_default();
        Ok(ground.free(places[i].at(p), 0.8, u32::MAX))
    };
    let named = e.remove("place").ok_or(format!("{key}: where?"))?;
    let names: Vec<&str> = match &named {
        Value::String(s) => vec![s],
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
        _ => vec![],
    };
    let mut points = vec![];
    for (i, n) in names.iter().enumerate() {
        let again = names[..i].iter().filter(|m| *m == n).count();
        points.push(at(spot(n, again)?));
    }
    e.insert("points".into(), json!(points));
    for k in ["carry", "lead", "outrun"] {
        if let Some(o) = e.get_mut(k).and_then(Value::as_object_mut)
            && let Some(Value::String(to)) = o.get("to").cloned()
        {
            o.insert("to".into(), at(spot(&to, 0)?));
        }
    }
    for w in e
        .get_mut("waves")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        for s in w.as_array_mut().into_iter().flatten() {
            let s = s.as_object_mut().ok_or("a wave of an event")?;
            // (`by`: metres from the middle of the place.)
            if let Some(by) = s.remove("by") {
                let by: V2 = serde_json::from_value(by).map_err(|e| e.to_string())?;
                let i = index(names[0].split('/').next().unwrap_or("")).ok_or("a wave: where?")?;
                s.insert(
                    "at".into(),
                    at(ground.free(places[i].at(by), 0.75, u32::MAX)),
                );
            }
            if !s.contains_key("at") {
                let p = spot(names[0], 0)?;
                s.insert(
                    "at".into(),
                    at(ground.free(p + v2(7.0, -4.0), 0.75, u32::MAX)),
                );
            }
        }
    }
    Ok(e)
}
