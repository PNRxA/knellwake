//! Trees in rows, as somebody has planted them: in blocks, each shifted a little against the next.

use knell_sim::geom::Rng;
use knell_sim::{Ground, V2, v2};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::Fault;
use crate::stones::{Clear, thin};
use crate::write::{at, short};

/// Things of one kind, drawn as often as `of` says.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub mesh: String,
    pub r: f32,
    pub of: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rows {
    /// What stands in a row (the common ones often, the odd ones seldom).
    pub trees: Vec<Kind>,
    /// Now and then between two of them, and how often: 0 to 1.
    #[serde(default)]
    pub between: Vec<Kind>,
    #[serde(default)]
    pub often: f32,
    /// Lies under a tree now and then: nobody bumps into it.
    #[serde(default)]
    pub under: Vec<Kind>,
    /// Metres from tree to tree, and from row to row: least and most.
    pub gap: [f32; 2],
    pub lane: [f32; 2],
    /// How large a block is.
    pub block: V2,
    /// Free of trees: so far from each way, and from the middle of each fight.
    pub off: f32,
    pub fights: f32,
}

fn draw<'a>(of: &'a [Kind], rng: &mut Rng) -> Option<&'a Kind> {
    let mut n = rng.below(of.iter().map(|k| k.of).sum::<usize>().max(1));
    of.iter().find(|k| {
        let hit = n < k.of;
        n = n.saturating_sub(k.of);
        hit
    })
}

impl Rows {
    /// All over the map, but for what has to be `clear`.
    pub fn plant(
        &self,
        size: V2,
        ground: &Ground,
        clear: &Clear,
        seed: u64,
    ) -> Result<Vec<Value>, Fault> {
        let mut rng = Rng::new(seed ^ 0x0a99_1e5e);
        let mut all: Vec<Value> = vec![];
        let mut one = |k: &Kind, p: V2, rng: &mut Rng| {
            let yaw = rng.below(360);
            all.push(json!({ "mesh": k.mesh, "at": at(p), "r": short(k.r), "yaw": yaw }));
        };
        let blocks = (size.x / self.block.x, size.z / self.block.z);
        for bz in 0..blocks.1.ceil() as usize {
            for bx in 0..blocks.0.ceil() as usize {
                let gap = rng.range(self.gap[0], self.gap[1]);
                let lane = rng.range(self.lane[0], self.lane[1]);
                let from = v2(bx as f32 * self.block.x, bz as f32 * self.block.z);
                let from = from + v2(rng.range(0.0, gap), rng.range(0.0, 3.0));
                let rows = ((self.block.z - 2.0) / lane).round() as usize;
                let trees = ((self.block.x - 3.0) / gap) as usize;
                for (row, k) in (0..rows).flat_map(|r| (0..trees).map(move |k| (r, k))) {
                    // (Never quite in line.)
                    let p = from + v2(k as f32 * gap, row as f32 * lane);
                    let p = p + v2(rng.range(-0.25, 0.25), rng.range(-0.25, 0.25));
                    if let Some(t) = draw(&self.trees, &mut rng) {
                        one(t, p, &mut rng);
                    }
                    if rng.unit() < self.often
                        && let Some(b) = draw(&self.between, &mut rng)
                    {
                        one(b, p + v2(gap * 0.5, 0.0), &mut rng);
                    }
                }
            }
        }
        let text = Value::Array(all).to_string();
        let kept = thin(&text, ground, clear)?;
        let mut lies = vec![];
        for t in &kept {
            let tree = |m: &Map<String, Value>| {
                let first = self.trees.first().map(|k| k.mesh.as_str());
                m.get("mesh").and_then(Value::as_str) == first
            };
            if t.as_object().is_some_and(tree)
                && rng.unit() < self.often
                && let Some(u) = draw(&self.under, &mut rng)
            {
                lies.push(
                    json!({ "mesh": u.mesh, "at": t["at"], "r": 0, "yaw": rng.below(4) * 90 }),
                );
            }
        }
        Ok(kept.into_iter().chain(lies).collect())
    }
}
