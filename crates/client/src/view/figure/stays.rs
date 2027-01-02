//! Three of the dead of act 1 who have stayed where they were: what each of them does all day while nobody asks.
//! Wat shelters his light and looks after the others, somebody in the refectory counts spoons, a copyist begs.

use super::*;

/// The ghost has no feet: so high over the floor it hangs.
const HOVERS: f32 = 0.09;
/// The copyist is on his knees: so much lower than somebody who stands. (His habit ends there, see `dead_monk` in people.py.)
const KNEELS: f32 = -0.465;
/// Pieces of the ghost below the girdle, and how much of each is not there.
pub(super) const FADES: [(&str, f32); 2] = [("ghost_mid", 0.34), ("ghost_low", 0.62)];

impl Kind {
    pub(super) fn stays(self) -> bool {
        matches!(self, Kind::Wat | Kind::Ghost | Kind::DeadMonk)
    }
}

/// From 0 to 1 and back within `long` seconds, once in `every`.
fn spell(t: f32, every: f32, from: f32, long: f32) -> f32 {
    let u = (t.rem_euclid(every) - from) / long;
    if (0.0..1.0).contains(&u) {
        smooth(0.0, 0.22, u) * (1.0 - smooth(0.78, 1.0, u))
    } else {
        0.0
    }
}

impl Figure {
    pub(super) fn keeps_busy(&mut self) {
        let t = self.age + self.sub as f32 * 2.7;
        self.chat += (f32::from(u8::from(self.talking)) - self.chat) * 0.12;
        let (says, busy) = (self.chat, 1.0 - self.chat);
        // (Words come in little heaps, and so do hands.)
        let beat = (t * 3.1).sin() * (0.6 + 0.4 * (t * 1.3).sin());
        self.pose.offsets.truncate(self.spec.posture.len());
        let mut add = |b: Bone, x: f32, y: f32, z: f32| {
            self.pose.offsets.push((b, V3::new(x, y, z) * DEG));
        };
        match self.kind {
            Kind::Wat => {
                // The left hand stands round the flame like a wall. Every nine seconds he turns to see whether the others
                // burn, lifts his own to have a better look, and nods.
                let look = busy * spell(t, 9.0, 1.0, 4.2);
                let nod = look * (t * 5.2).sin().max(0.0);
                let breath = (t * 1.5).sin();
                add(Bone::Spine, 1.2 * breath, -24.0 * look, 0.0);
                add(
                    Bone::Chest,
                    -9.0 * look + breath,
                    -16.0 * look,
                    2.0 * breath,
                );
                add(Bone::Head, -12.0 * look + 11.0 * nod, -14.0 * look, 0.0);
                // (The arm with the light is bent before his breast.)
                let hide = busy * (1.0 - look);
                add(Bone::UpperR, -30.0 - 34.0 * look, 0.0, -6.0);
                add(Bone::LowerR, -72.0 - 12.0 * look, 0.0, 16.0 * (1.0 - look));
                add(
                    Bone::UpperL,
                    -38.0 * hide - (24.0 + 9.0 * beat) * says,
                    0.0,
                    0.0,
                );
                add(
                    Bone::LowerL,
                    -76.0 * hide - (52.0 + 26.0 * beat) * says,
                    0.0,
                    -38.0 * hide,
                );
            }
            Kind::Ghost => {
                // Six spoons in the left hand; a finger goes from one to the next, he shakes his head, and begins again.
                let u = (t / 7.2).fract() * 7.2;
                let counts = busy * smooth(0.0, 0.4, u) * (1.0 - smooth(4.4, 4.9, u));
                let wrong = busy * smooth(4.8, 5.1, u) * (1.0 - smooth(6.4, 6.9, u));
                let (spoon, tap) = ((u / 0.7).floor().min(5.0), (u / 0.7).fract());
                let tap = (tap * PI).sin().powi(2);
                self.pose.hips_offset = V3::new(
                    0.03 * (t * 0.7).sin(),
                    HOVERS + 0.025 * (t * 1.3).sin(),
                    0.0,
                );
                let sway = (t * 0.9).sin();
                add(Bone::Hips, 4.0 * sway, 0.0, 2.0 * sway);
                add(Bone::Spine, 5.0, 0.0, -2.0 * sway);
                add(Bone::UpperL, -56.0, 0.0, -4.0);
                add(Bone::LowerL, -58.0, 0.0, -30.0);
                add(
                    Bone::UpperR,
                    -62.0 * counts - (22.0 + 9.0 * beat) * says,
                    0.0,
                    0.0,
                );
                add(
                    Bone::LowerR,
                    -(44.0 + 14.0 * tap) * counts - (48.0 + 24.0 * beat) * says,
                    0.0,
                    (34.0 + 5.0 * spoon) * counts,
                );
                add(
                    Bone::Head,
                    (10.0 + 4.0 * tap) * counts - 4.0 * wrong,
                    (12.0 - 3.0 * spoon) * counts + 20.0 * (t * 6.0).sin() * wrong,
                    0.0,
                );
            }
            Kind::DeadMonk => {
                // He rocks; now and then his forehead goes down to his hands. Asked, he holds them up to whoever it is.
                let down = busy * spell(t, 8.0, 2.0, 3.0);
                let rock = (t * 1.7).sin() * (1.0 - 0.7 * down);
                let shiver = (t * 17.0).sin() * (0.6 + 0.4 * (t * 0.8).sin());
                self.pose.foot_ik = false;
                self.pose.hips_offset = V3::new(0.0, KNEELS, 0.0);
                add(
                    Bone::Spine,
                    7.0 + 4.0 * rock + 20.0 * down - 8.0 * says,
                    0.0,
                    0.0,
                );
                add(
                    Bone::Chest,
                    6.0 + 2.0 * rock + 16.0 * down - 6.0 * says,
                    0.0,
                    0.0,
                );
                add(
                    Bone::Head,
                    -6.0 + 22.0 * down - 2.0 * rock,
                    0.0,
                    5.0 * (t * 0.6).sin() * busy,
                );
                let high = -60.0 - 26.0 * says - 5.0 * beat * says + 10.0 * down;
                add(Bone::UpperR, high, 0.0, 14.0);
                add(Bone::UpperL, high, 0.0, -14.0);
                add(Bone::LowerR, -50.0 + shiver, 0.0, 38.0);
                add(Bone::LowerL, -50.0 - shiver, 0.0, -38.0);
            }
            _ => {}
        }
    }
}
