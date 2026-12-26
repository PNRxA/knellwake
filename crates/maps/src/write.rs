//! From a layout to the two files: the ground for the game, and the looks.

use knell_sim::geom::Rng;
use knell_sim::{AreaDef, Ground, V2, v2};
use serde_json::{Map, Value, json};

use crate::Fault;
use crate::join::Layout;
use crate::piece::{AREA, ART, Piece, round};
use crate::recipe::Recipe;

pub struct Made {
    pub area: Value,
    pub art: Value,
}

pub fn at(p: V2) -> Value {
    json!([short(p.x), short(p.z)])
}

pub fn short(v: f32) -> Value {
    let v: f64 = format!("{:.2}", round(v)).parse().unwrap_or(0.0);
    if v.fract() == 0.0 {
        json!(v as i64)
    } else {
        json!(v)
    }
}

pub fn append(to: &mut Map<String, Value>, from: Map<String, Value>) {
    for (k, v) in from {
        let all = to.entry(k).or_insert_with(|| json!([]));
        if let (Some(all), Value::Array(v)) = (all.as_array_mut(), v) {
            all.extend(v);
        }
    }
}

fn poly((a, b): (V2, V2)) -> Value {
    json!({ "poly": [at(a), at(v2(b.x, a.z)), at(b), at(v2(a.x, b.z))] })
}

pub fn write(r: &Recipe, laid: &Layout, seed: u64) -> Result<Made, Fault> {
    let mut rng = Rng::new(seed ^ 0x6d61_7073);
    let (mut area, mut art) = (Map::new(), Map::new());
    let mut features = Map::new();
    let mut placed = vec![];
    for (c, def) in laid.courts.iter().zip(&r.courts) {
        let (a, mut looks) = c.piece.placed(&c.put)?;
        append(&mut area, a);
        if let Some(Value::Object(f)) = looks.remove("features") {
            append(&mut features, f);
        }
        if let Some(Value::Array(courts)) = looks.get_mut("courts")
            && let Some(o) = courts.first_mut().and_then(Value::as_object_mut)
        {
            o.insert("id".into(), json!(def.key));
        }
        append(&mut art, looks);
        // (So that pictures of pieces can be made once, and used again.)
        placed.push(json!({
            "key": c.piece.key, "court": def.key, "at": at(c.put.by), "mirrored": c.put.mirrored
        }));
    }
    let mut gates = vec![];
    for p in &laid.passages {
        let rect = p.rect();
        append(
            &mut area,
            Map::from_iter([("walk".into(), json!([poly(rect)]))]),
        );
        let mut court = r.passage.clone();
        let (a, b) = rect;
        let name = format!("{}_{}", r.courts[p.from].key, r.courts[p.to].key);
        court.insert("id".into(), json!(name));
        court.insert(
            "rect".into(),
            json!([short(a.x), short(a.z), short(b.x), short(b.z)]),
        );
        append(
            &mut art,
            Map::from_iter([("courts".into(), json!([court]))]),
        );
        let def = &r.courts[p.to];
        if !def.after.is_empty() {
            let wall: Vec<Value> = p.gate().into_iter().map(short).collect();
            gates.push(
                json!({ "key": format!("to_{}", def.key), "wall": wall, "after": def.after }),
            );
        }
    }

    let first = &laid.courts[0];
    let start = first
        .piece
        .spots
        .start
        .ok_or("the first court has no start")?;
    let mut out = Map::new();
    for (k, v) in [
        ("id", json!(r.id)),
        ("key", json!(r.key)),
        ("name", json!(r.name)),
        ("line", json!(r.line)),
        ("level", json!(r.level)),
        ("start", at(first.put.at(start))),
    ] {
        out.insert(k.into(), v);
    }
    for k in AREA {
        if let Some(v) = area.remove(k) {
            out.insert(k.into(), v);
        }
    }
    if let Some(t) = &r.tide {
        out.insert("tide".into(), t.clone());
    }
    out.insert("gates".into(), json!(gates));
    out.insert("groups".into(), json!([]));
    // What stands somewhere is put where there is room, which only the ground knows.
    let def: AreaDef = serde_json::from_value(Value::Object(out.clone()))
        .map_err(|e| format!("the pieces make no area: {e}"))?;
    let ground = Ground::new(&def);

    let (mut groups, mut ways, mut events, mut hazards) = (vec![], vec![], vec![], vec![]);
    for (i, (c, def)) in laid.courts.iter().zip(&r.courts).enumerate() {
        let spots = &c.piece.spots;
        let way_in = c.way_in.map(|w| laid.passages[w]);
        if def.fire || i == 0 {
            let p = spots
                .fire
                .or(spots.start)
                .ok_or(format!("{}: no place for a fire", def.key))?;
            ways.push(json!({ "key": def.key, "at": at(ground.free(c.put.at(p), 0.7, u32::MAX)) }));
        }
        if let Some(g) = &def.group {
            let all = &spots.fight;
            if all.is_empty() {
                return Err(format!("{}: no place for a fight", def.key));
            }
            let [x, z, radius] = all[rng.below(all.len())];
            let middle = c.put.at(v2(x, z));
            // (Where one comes from: the way in, or where one starts.)
            let from = way_in.map_or(c.put.at(start), |w| w.b);
            let ahead = (middle - from).unit();
            let mut waves = vec![];
            for wave in &g.waves {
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
            let rest = way_in.map_or(from, |w| w.b + w.side.way() * 0.8);
            let mut new = g.new.clone();
            new.extend(def.new.clone());
            groups.push(json!({
                "key": def.key,
                "zone": [short(middle.x), short(middle.z), short(radius)],
                "rest": at(ground.free(rest, 0.7, u32::MAX)),
                "left": g.left, "ground": c.piece.ground, "new": new,
                "side": def.from.is_some() && !needed(r, &def.key), "waves": waves,
            }));
        }
        if let Some(e) = &def.event {
            let mut e = e.clone();
            let points: Vec<Value> = spots.event.iter().map(|p| at(c.put.at(*p))).collect();
            if points.is_empty() {
                return Err(format!("{}: no place for an event", def.key));
            }
            e.insert("points".into(), json!(points));
            for w in e
                .get_mut("waves")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                for s in w.as_array_mut().into_iter().flatten() {
                    let s = s.as_object_mut().ok_or("a wave of an event")?;
                    if !s.contains_key("at") {
                        let [x, z, _] = spots.fight.first().copied().unwrap_or_default();
                        s.insert(
                            "at".into(),
                            at(ground.free(c.put.at(v2(x, z)), 0.75, u32::MAX)),
                        );
                    }
                }
            }
            events.push(Value::Object(e));
        }
        for h in &def.hazards {
            let mut h = h.clone();
            let all = c.rects.iter().copied();
            let all = all.reduce(|a, b| {
                (
                    v2(a.0.x.min(b.0.x), a.0.z.min(b.0.z)),
                    v2(a.1.x.max(b.1.x), a.1.z.max(b.1.z)),
                )
            });
            h.insert("zone".into(), poly(all.unwrap_or_default()));
            hazards.push(Value::Object(h));
        }
    }
    let mut exits = vec![];
    for w in &r.ways {
        let i = r.courts.iter().position(|c| c.key == w.court);
        let c = &laid.courts[i.ok_or(format!("the way to {}: which court?", w.to))?];
        let spots = &c.piece.spots.exit;
        let taken = r.ways.iter().take_while(|o| o.to != w.to);
        let n = taken.filter(|o| o.court == w.court).count();
        let [x, z, radius] = *spots
            .get(n)
            .ok_or(format!("{}: no place for the way to {}", w.court, w.to))?;
        let p = c.put.at(v2(x, z));
        exits.push(json!({
            "at": [short(p.x), short(p.z), short(radius)], "to": w.to, "arrive": at(w.arrive), "after": w.after
        }));
    }
    for (k, v) in [
        ("waypoints", ways),
        ("groups", groups),
        ("exits", exits),
        ("events", events),
        ("hazards", hazards),
    ] {
        out.insert(k.into(), Value::Array(v));
    }

    let mut looks = Map::new();
    looks.insert("title".into(), json!(r.name));
    looks.insert("pieces".into(), json!(placed));
    for k in ART {
        if let Some(v) = art.remove(k) {
            looks.insert(k.into(), v);
        }
    }
    let known = Piece::features();
    features.retain(|k, _| known.contains(&k.as_str()));
    looks.insert("features".into(), Value::Object(features));
    looks.extend(r.art.clone());
    Ok(Made {
        area: Value::Object(out),
        art: Value::Object(looks),
    })
}

/// Whether some way is shut until this one is cleared.
fn needed(r: &Recipe, key: &String) -> bool {
    let ways = r.ways.iter().map(|w| &w.after);
    r.courts
        .iter()
        .map(|c| &c.after)
        .chain(ways)
        .any(|a| a.contains(key))
}

/// One line for each thing, as in the files made by hand.
pub fn text(v: &Value) -> String {
    let Some(o) = v.as_object() else {
        return v.to_string();
    };
    let mut lines = vec![];
    for (k, v) in o {
        let many = v
            .as_array()
            .filter(|a| a.iter().any(|v| v.is_object() || v.is_array()) && *k != "start");
        lines.push(match many {
            Some(all) => {
                let all: Vec<String> = all.iter().map(|v| format!("    {v}")).collect();
                format!("  \"{k}\": [\n{}\n  ]", all.join(",\n"))
            }
            None => format!("  \"{k}\": {v}"),
        });
    }
    format!("{{\n{}\n}}\n", lines.join(",\n"))
}
