//! Many small things that stand close together, as the painter of the picture has put them: made
//! solid, and thinned out so that nobody gets stuck between two of them.

use knell_sim::{Ground, V2};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::Fault;
use crate::write::{at, short};

/// Between two of them there is room for the biggest enemy, or none at all.
pub const ROOM: f32 = 1.25;
/// Those that touch.
const CLOSE: f32 = 0.04;

#[derive(Debug, Clone, Deserialize)]
struct Stone {
    at: V2,
    r: f32,
    #[serde(flatten)]
    more: Map<String, Value>,
}

/// Where none may stand: circles.
pub type Clear = Vec<(V2, f32)>;

/// `text`: a list of props. What is left of them, as props: some are gone, some have moved a little
/// to stand side by side with another.
pub fn thin(text: &str, ground: &Ground, clear: &Clear) -> Result<Vec<Value>, Fault> {
    let mut all: Vec<Stone> = serde_json::from_str(text).map_err(|e| format!("stones: {e}"))?;
    pair(&mut all);
    let mut kept: Vec<Stone> = vec![];
    for s in all {
        let free = clear.iter().all(|(p, r)| p.dist(s.at) > r + s.r);
        // (What stands there already: away from it, too, or right against it.)
        let wall = ground.clearance(s.at, u32::MAX) - s.r;
        let wall = wall >= ROOM || (-0.3..=0.1).contains(&wall);
        let apart = |k: &Stone| {
            let gap = k.at.dist(s.at) - k.r - s.r;
            gap >= ROOM || gap.abs() <= CLOSE * 2.0
        };
        if free && wall && kept.iter().all(apart) {
            kept.push(s);
        }
    }
    let one = |s: Stone| {
        let mut m = s.more;
        m.insert("at".into(), at(s.at));
        m.insert("r".into(), json!(short(s.r)));
        Value::Object(m)
    };
    Ok(kept.into_iter().map(one).collect())
}

/// Two that stand beside each other in a row with a gap that is too narrow move together: a couple.
fn pair(all: &mut [Stone]) {
    let mut done = vec![false; all.len()];
    for i in 0..all.len() {
        if done[i] {
            continue;
        }
        let near = (0..all.len()).filter(|k| *k != i && !done[*k]).filter(|k| {
            let off = all[*k].at - all[i].at;
            let gap = off.len() - all[i].r - all[*k].r;
            off.z.abs() < 0.5 && (0.0..ROOM).contains(&gap)
        });
        let near = near.min_by(|a, b| {
            let far = |k: usize| all[k].at.dist(all[i].at);
            far(*a).total_cmp(&far(*b))
        });
        let Some(k) = near else { continue };
        (done[i], done[k]) = (true, true);
        let off = all[k].at - all[i].at;
        let by = off.unit() * ((off.len() - all[i].r - all[k].r - CLOSE) / 2.0);
        all[i].at += by;
        let to = all[k].at - by;
        all[k].at = to;
    }
}
