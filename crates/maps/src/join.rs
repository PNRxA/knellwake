//! Puts pieces beside each other: court after court, and one step back whenever nothing fits.

use knell_sim::geom::Rng;
use knell_sim::{V2, v2};

use crate::Fault;
use crate::piece::{Piece, Put, Side};
use crate::recipe::Recipe;

/// Walls of courts beside each other need so much room.
const APART: f32 = 1.5;
/// A wall in the north hides what is behind it.
const NORTH: f32 = 4.5;
/// So often it may try before it gives up on a seed.
const TRIES: u32 = 20_000;

/// A way between two courts.
#[derive(Debug, Clone, Copy)]
pub struct Passage {
    pub from: usize,
    pub to: usize,
    /// Its middle line, out of the first court and into the second.
    pub a: V2,
    pub b: V2,
    pub width: f32,
    pub side: Side,
}

impl Passage {
    /// Least and greatest corner.
    pub fn rect(&self) -> (V2, V2) {
        let half = self.side.way().side() * (self.width / 2.0);
        let all = [self.a + half, self.a - half, self.b + half, self.b - half];
        corners(&all)
    }

    pub fn gate(&self) -> [f32; 5] {
        let half = self.side.way().side() * (self.width / 2.0 + 0.2);
        let m = (self.a + self.b) * 0.5;
        let (a, b) = (m - half, m + half);
        [a.x.min(b.x), a.z.min(b.z), a.x.max(b.x), a.z.max(b.z), 0.6]
    }
}

#[derive(Debug, Clone)]
pub struct Laid<'a> {
    pub piece: &'a Piece,
    pub put: Put,
    pub rects: Vec<(V2, V2)>,
    /// Its ways out that are used.
    used: Vec<usize>,
    /// Which way leads in.
    pub way_in: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct Layout<'a> {
    pub courts: Vec<Laid<'a>>,
    pub passages: Vec<Passage>,
}

fn corners(all: &[V2]) -> (V2, V2) {
    all.iter().fold((all[0], all[0]), |(a, b), p| {
        (
            v2(a.x.min(p.x), a.z.min(p.z)),
            v2(b.x.max(p.x), b.z.max(p.z)),
        )
    })
}

fn rects(piece: &Piece, put: &Put) -> Vec<(V2, V2)> {
    let walk = piece.walk();
    let one = |s: &knell_sim::geom::Shape| {
        let (a, b) = s.bounds();
        corners(&[put.at(a), put.at(b)])
    };
    walk.iter().map(one).collect()
}

fn too_close(a: &(V2, V2), b: &(V2, V2)) -> bool {
    let gap = |a0: f32, a1: f32, b0: f32, b1: f32| (b0 - a1).max(a0 - b1);
    gap(a.0.x, a.1.x, b.0.x, b.1.x) < APART - 0.01 && gap(a.0.z, a.1.z, b.0.z, b.1.z) < NORTH - 0.01
}

fn shuffled<T>(mut all: Vec<T>, rng: &mut Rng) -> Vec<T> {
    for i in (1..all.len()).rev() {
        all.swap(i, rng.below(i + 1));
    }
    all
}

impl Layout<'_> {
    /// Whether something can lie there without touching anything but the court it hangs on.
    fn free(&self, new: &[(V2, V2)], but: usize) -> bool {
        let courts = self.courts.iter().enumerate().filter(|(i, _)| *i != but);
        let courts = courts.flat_map(|(_, c)| c.rects.iter());
        let ways: Vec<_> = self.passages.iter().map(Passage::rect).collect();
        courts
            .chain(ways.iter())
            .all(|old| new.iter().all(|n| !too_close(old, n)))
    }
}

/// Courts of the recipe, laid out for this seed.
pub fn join<'a>(r: &Recipe, pieces: &'a [Piece], seed: u64) -> Result<Layout<'a>, Fault> {
    let mut rng = Rng::new(knell_sim::mix(&[seed, u64::from(r.id)]));
    let mut fits = Vec::new();
    for c in &r.courts {
        let of: Vec<&Piece> = pieces
            .iter()
            .filter(|p| match &c.piece {
                Some(k) => p.key == *k,
                None => c.tags.iter().all(|t| p.tags.contains(t)),
            })
            .collect();
        if of.is_empty() {
            return Err(format!("{}: there is no such piece", c.key));
        }
        fits.push(of);
    }
    let mut laid = Layout::default();
    let mut tries = TRIES;
    if go_on(r, &fits, &mut laid, &mut rng, &mut tries) {
        Ok(laid)
    } else {
        Err("the pieces do not fit together".into())
    }
}

fn go_on<'a>(
    r: &Recipe,
    fits: &[Vec<&'a Piece>],
    laid: &mut Layout<'a>,
    rng: &mut Rng,
    tries: &mut u32,
) -> bool {
    let i = laid.courts.len();
    let Some(court) = r.courts.get(i) else {
        return true;
    };
    // Rather a piece that is not there yet.
    let seen = |p: &Piece| laid.courts.iter().filter(|c| c.piece.key == p.key).count();
    let mut choice: Vec<(usize, &Piece)> = shuffled(fits[i].clone(), rng)
        .into_iter()
        .map(|p| (seen(p), p))
        .collect();
    choice.sort_by_key(|c| c.0);
    let from = match &court.from {
        Some(f) => r.courts.iter().position(|c| c.key == *f),
        None => i.checked_sub(1),
    };
    for (_, piece) in choice {
        let ways: &[bool] = if piece.mirror {
            &[false, true]
        } else {
            &[false]
        };
        for mirrored in shuffled(ways.to_vec(), rng) {
            let Some(from) = from else {
                let put = Put {
                    by: V2::ZERO,
                    mirrored,
                };
                laid.courts.push(Laid {
                    piece,
                    put,
                    rects: rects(piece, &put),
                    used: vec![],
                    way_in: None,
                });
                if go_on(r, fits, laid, rng, tries) {
                    return true;
                }
                laid.courts.pop();
                continue;
            };
            let base = laid.courts[from].clone();
            let outs = (0..base.piece.sockets.len()).filter(|s| !base.used.contains(s));
            let ins = 0..piece.sockets.len();
            let pairs: Vec<(usize, usize)> = outs
                .flat_map(|o| ins.clone().map(move |i| (o, i)))
                .collect();
            for (o, n) in shuffled(pairs, rng) {
                if *tries == 0 {
                    return false;
                }
                *tries -= 1;
                let (so, sn) = (base.piece.sockets[o], piece.sockets[n]);
                let flat = Put {
                    by: V2::ZERO,
                    mirrored,
                };
                let side = base.put.side(so.out);
                if flat.side(sn.out) != side.back() {
                    continue;
                }
                let a = base.put.at(so.at);
                let b = a + side.way() * rng.range(r.gap[0], r.gap[1]).round();
                let put = Put {
                    by: b - flat.at(sn.at),
                    mirrored,
                };
                let way = Passage {
                    from,
                    to: i,
                    a,
                    b,
                    width: so.width.min(sn.width),
                    side,
                };
                let new = rects(piece, &put);
                if !laid.free(&new, usize::MAX) || !laid.free(&[way.rect()], from) {
                    continue;
                }
                laid.courts[from].used.push(o);
                laid.passages.push(way);
                laid.courts.push(Laid {
                    piece,
                    put,
                    rects: new,
                    used: vec![n],
                    way_in: Some(laid.passages.len() - 1),
                });
                if go_on(r, fits, laid, rng, tries) {
                    return true;
                }
                laid.courts.pop();
                laid.passages.pop();
                laid.courts[from].used.pop();
            }
        }
    }
    false
}
