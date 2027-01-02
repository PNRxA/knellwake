//! What friends say of their skills (`Cast`), for the picture: read so that nothing odd in it can do harm, and what is left behind
//! on the way.

use knell_protocol::Cast;
use knell_sim::{LINKED, V2};

/// Nobody has more of anything than this.
const MOST: u8 = 16;

/// How many there are of it: at least one, whatever was sent. (The world only passes it on.)
pub fn many(cast: &Cast) -> u8 {
    (cast.many & !LINKED).clamp(1, MOST)
}

/// Ground left behind step by step while a skill goes on. Nobody sends it: everybody sees it from the skill alone.
#[derive(Debug, Default)]
pub struct Trail {
    /// How many there have been, and those that still burn: the number of each, its place, and seconds until it is out.
    pub n: u32,
    /// Numbers that the last one of the same friend still uses.
    pub before: u32,
    pub all: Vec<(u32, V2, f32)>,
}

impl Trail {
    /// One frame, `since` seconds after it began. `at`: where the next one would lie, as long as it goes on; one `every` so many
    /// seconds, each for `secs`.
    pub fn step(&mut self, dt: f32, since: f32, at: Option<V2>, (every, secs): (f32, f32)) {
        for x in &mut self.all {
            x.2 -= dt;
        }
        self.all.retain(|x| x.2 > 0.0);
        let n = (since / every.max(0.1)) as u32 + 1;
        if let Some(at) = at.filter(|_| since > 0.0 && n > self.n) {
            self.n = n;
            self.all.push((self.before + n, at, secs));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_protocol::Pos;
    use knell_sim::v2;

    #[test]
    fn there_is_always_one_and_never_very_many() {
        let pos = Pos::from(V2::ZERO);
        let of = |n: u8| {
            many(&Cast {
                skill: 7,
                way: 1,
                then: false,
                size: 16,
                secs: 55,
                many: n,
                on: None,
                pos,
                aim: pos,
            })
        };
        assert_eq!([0, 1, 3, 5].map(of), [1, 1, 3, 5]);
        assert_eq!([LINKED, LINKED | 1, 127, 255].map(of), [1, 1, MOST, MOST]);
    }

    /// As many as in the friend's own world, and they burn on when the hand has stopped.
    #[test]
    fn what_is_left_behind_burns_out_by_itself() {
        let c = knell_sim::Content::game().unwrap();
        let d = c.hero.skill(8).unwrap().with(3);
        let ([every, ahead], l) = (d.own.trail.unwrap(), d.leaves.unwrap());
        let (mut t, dt) = (Trail::default(), 1.0 / 60.0);
        let (mut since, mut most) = (0.0, 0);
        while since < d.active + l.secs + 0.1 {
            since += dt;
            let at = (since < 1.5).then(|| v2(since + ahead, 0.0));
            t.step(dt, since, at, (every, l.secs));
            most = most.max(t.all.len());
            if since > 1.6 && since < l.secs {
                assert_eq!(t.all.len(), 3);
            }
        }
        assert_eq!((t.n, most), (3, 3));
        assert!(t.all.is_empty());
    }
}
