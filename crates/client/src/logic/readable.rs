//! Can one see what matters? Measured in two pictures of the same moment: the one the player sees, and one that says what
//! every pixel is. Engine-free.

/// A picture, three bytes for each pixel.
pub struct Pixels {
    pub w: i32,
    pub h: i32,
    pub rgb: Vec<u8>,
}

impl Pixels {
    fn at(&self, x: i32, y: i32) -> Option<[i32; 3]> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let i = ((y * self.w + x) * 3) as usize;
        let p = self.rgb.get(i..i + 3)?;
        Some([i32::from(p[0]), i32::from(p[1]), i32::from(p[2])])
    }
}

/// How far apart two colours are for the eye, roughly: 0..1, brightness counts most.
fn apart(a: [i32; 3], b: [i32; 3]) -> f32 {
    let d = |i: usize| (a[i] - b[i]) as f32 / 255.0;
    let light = 0.3 * d(0) + 0.59 * d(1) + 0.11 * d(2);
    let hue = ((d(0) - light).powi(2) + (d(1) - light).powi(2) + (d(2) - light).powi(2)).sqrt();
    (light.powi(2) + (0.45 * hue).powi(2)).sqrt()
}

/// From here on an edge is seen.
const EDGE: f32 = 0.11;

/// What hides a warning.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Rim {
    pub all: u32,
    pub seen: u32,
    /// Hidden by effects, by bodies, by things that stand; the rest is not drawn at all.
    pub effects: u32,
    pub bodies: u32,
    pub things: u32,
}

impl Rim {
    /// How much of it one can see. What stands in front of it is as it should be; effects are not.
    pub fn share(&self) -> f32 {
        self.seen as f32 / (self.seen + self.effects).max(1) as f32
    }
}

// The second picture: red = the warden's shape, even where something covers it; green = the lines of a warning;
// blue = kind of thing * 8 (see common.gdshaderinc).
fn is_hero(mask: &Pixels, x: i32, y: i32) -> bool {
    // (The shape is drawn on every other pixel.)
    let on = |x, y| mask.at(x, y).is_some_and(|p| p[0] > 128);
    on(x, y)
        || u8::from(on(x - 1, y))
            + u8::from(on(x + 1, y))
            + u8::from(on(x, y - 1))
            + u8::from(on(x, y + 1))
            >= 3
}

/// Of the pixels along the warden's edge: how many there are, and how many can be told from what is around them.
pub fn hero(seen: &Pixels, mask: &Pixels) -> (u32, u32) {
    let (mut all, mut told) = (0, 0);
    for y in 0..mask.h {
        for x in 0..mask.w {
            if !is_hero(mask, x, y) {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if is_hero(mask, x + dx, y + dy) {
                    continue;
                }
                // Three steps outwards: the edge itself, the line round it, what lies beyond.
                let p = |k: i32| seen.at(x + dx * k, y + dy * k);
                let (Some(a), Some(b), Some(c)) = (p(0), p(1), p(2)) else {
                    continue;
                };
                all += 1;
                told += u32::from(apart(a, b).max(apart(b, c)) >= EDGE);
            }
        }
    }
    (all, told)
}

/// One warning: the points of its rim in the picture.
pub fn rim(mask: &Pixels, points: &[(f32, f32)]) -> Rim {
    let mut r = Rim::default();
    for (x, y) in points {
        let (x, y) = (x.floor() as i32, y.floor() as i32);
        if mask.at(x, y).is_none() {
            continue;
        }
        r.all += 1;
        let around = (-2..=2).flat_map(|j| (-2..=2).map(move |i| (x + i, y + j)));
        let all: Vec<_> = around.filter_map(|(x, y)| mask.at(x, y)).collect();
        if all.iter().any(|p| p[1] > 128) {
            r.seen += 1;
            continue;
        }
        let kind =
            |k: std::ops::Range<i32>| all.iter().filter(|p| k.contains(&((p[2] + 4) / 8))).count();
        let (fx, body) = (kind(10..12), kind(1..10));
        let thing = kind(12..32);
        if fx > 0 && fx >= body && fx >= thing {
            r.effects += 1;
        } else if body > 0 && body >= thing {
            r.bodies += 1;
        } else if thing > 0 {
            r.things += 1;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(c: [u8; 3]) -> Pixels {
        Pixels {
            w: 20,
            h: 20,
            rgb: c.repeat(400),
        }
    }
    fn dot(p: &mut Pixels, x: i32, y: i32, c: [u8; 3]) {
        let i = ((y * p.w + x) * 3) as usize;
        p.rgb[i..i + 3].copy_from_slice(&c);
    }

    #[test]
    fn a_warden_of_the_colour_of_the_floor_is_not_seen_and_a_line_helps() {
        let mut mask = plain([0, 0, 0]);
        let mut seen = plain([90, 120, 80]);
        for y in 5..15 {
            for x in 5..12 {
                if (x + y) % 2 == 0 {
                    dot(&mut mask, x, y, [255, 0, 8]);
                }
            }
        }
        let (all, told) = hero(&seen, &mask);
        assert!(all > 25 && told == 0, "{told} of {all}");
        for y in 4..16 {
            for x in 4..13 {
                if !is_hero(&mask, x, y) {
                    dot(&mut seen, x, y, [255, 240, 200]);
                }
            }
        }
        let (all, told) = hero(&seen, &mask);
        assert_eq!(all, told);
    }

    #[test]
    fn a_rim_under_an_effect_is_hidden_and_behind_a_body_it_is_excused() {
        let mut mask = plain([0, 0, 0]);
        let rim_at: Vec<_> = (2..18).map(|x| (x as f32, 10.0)).collect();
        for x in 0..20 {
            for y in 7..14 {
                let c = match x {
                    0..8 => [0, if y == 10 { 255 } else { 0 }, 80],
                    8..13 => [0, 0, 80],
                    _ => [0, 0, 24],
                };
                dot(&mut mask, x, y, c);
            }
        }
        let r = rim(&mask, &rim_at);
        assert_eq!(r.all, 16);
        assert!(r.seen >= 6 && r.effects >= 2 && r.bodies >= 4, "{r:?}");
        assert!(r.share() < 0.9);
    }
}
