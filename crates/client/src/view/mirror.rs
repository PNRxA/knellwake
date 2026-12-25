//! Where something may be mirrored in water. Marching up the picture for a reflection is the dearest thing `resolve` does, and in open water nearly
//! every pixel would do it in vain; one texel for each tile of 16 pixels says whether it is worth it. Engine-free.

use super::lights::{CP, PPM, YS, project};

pub const TILE: i32 = 16;

pub struct Mask {
    pub across: usize,
    pub down: usize,
    pub bytes: Vec<u8>,
    org: [f32; 2],
}

impl Mask {
    pub fn new(size: (i32, i32), org: [f32; 2]) -> Self {
        let n = |a: i32| ((a + TILE - 1) / TILE).max(1) as usize;
        let (across, down) = (n(size.0), n(size.1));
        Self {
            across,
            down,
            bytes: vec![0; across * down],
            org,
        }
    }
    /// Something stands at x z, this wide to each side and this high (metres).
    pub fn add(&mut self, x: f32, z: f32, half: f32, high: f32) {
        let [cx, cy] = project([x, 0.0, z], self.org);
        let (w, h) = (half * PPM + 6.0, high * YS * CP * PPM + 8.0);
        // feet of deep things reach further down the picture
        let (x0, x1, y0, y1) = (cx - w, cx + w, cy - half * PPM - 4.0, cy + h + half * PPM);
        let t = TILE as f32;
        let (a, b) = ((x0 / t).floor().max(0.0), (x1 / t).floor());
        let (c, d) = ((y0 / t).floor().max(0.0), (y1 / t).floor());
        if b < 0.0 || d < 0.0 {
            return;
        }
        for y in c as usize..=(d as usize).min(self.down.saturating_sub(1)) {
            for x in a as usize..=(b as usize).min(self.across - 1) {
                self.bytes[y * self.across + x] = 255;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_marks_the_water_below_its_feet_and_nothing_else() {
        let mut m = Mask::new((648, 368), [0.0, 0.0]);
        // feet at pixel (320, 160)
        m.add(
            320.0 / PPM,
            160.0 / (PPM * super::super::lights::SP),
            0.4,
            1.8,
        );
        let at = |x: usize, y: usize| m.bytes[y / 16 * m.across + x / 16];
        assert_eq!(at(320, 200), 255);
        assert_eq!(at(320, 40), 0);
        assert_eq!(at(120, 200), 0);
        // far outside: no panic, nothing marked
        let mut n = Mask::new((648, 368), [0.0, 0.0]);
        n.add(-50.0, -50.0, 1.0, 2.0);
        n.add(500.0, 500.0, 1.0, 2.0);
        assert!(n.bytes.iter().all(|b| *b == 0));
    }
}
