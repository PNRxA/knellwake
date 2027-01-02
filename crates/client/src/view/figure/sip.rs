//! A draught from the flask: the left hand lifts it to the mouth, whatever the legs do.

use super::*;

/// How long the hand is on its way up, and down.
const LIFTS: f32 = 0.16;

/// How the flask lies in the hand: its neck between thumb and mouth.
pub(super) fn grip() -> Transform3D {
    let turned = V3::new(90.0, 0.0, 50.0) * DEG;
    let b = Basis::from_euler(EulerOrder::YXZ, turned);
    Transform3D::new(b, V3::new(0.0, 0.12, 0.04))
}

impl Figure {
    /// Drinks for so many seconds.
    pub fn sip(&mut self, secs: f32) {
        self.sips = (0.0, secs);
    }

    fn sipping(&self) -> bool {
        self.sips.0 < self.sips.1 && !self.dead && !self.burdened
    }

    /// The flask is in the hand only as long as somebody drinks from it.
    pub(super) fn holds_flask(&mut self, dt: f32) {
        if !matches!(self.kind, Kind::Warden(_)) {
            return;
        }
        self.sips.0 += dt;
        let on = self.sipping();
        if on && self.act.is_some() {
            // (Struck, or in a dodge: the hand stays at the mouth.)
            self.pose.offsets.truncate(self.spec.posture.len());
            self.bends_to_drink();
        }
        let seen = on && self.visible && !self.tucked;
        if let Some(h) = self.held.iter_mut().find(|h| h.bone == Bone::HandL)
            && h.node.is_visible() != seen
        {
            h.node.set_visible(seen);
            if let Some(g) = &mut h.through {
                g.set_visible(seen);
            }
        }
    }

    /// The bent arm, laid over the pose.
    pub(super) fn bends_to_drink(&mut self) {
        if !self.sipping() {
            return;
        }
        let (since, secs) = self.sips;
        let k = (since / LIFTS).min((secs - since) / LIFTS).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        // (Two gulps.)
        let gulp = (since * 14.0).sin() * 4.0;
        if self.kind.outfit().is_some_and(|o| o.body != 1) {
            self.pose.offsets.truncate(self.spec.posture.len());
        }
        for (b, x, y, z) in [
            (Bone::Chest, -7.0, 0.0, 0.0),
            (Bone::Head, -20.0 + gulp, 0.0, 0.0),
            (Bone::UpperL, -58.0, -42.0, 0.0),
            (Bone::LowerL, -128.0 + gulp, 0.0, 0.0),
        ] {
            self.pose.offsets.push((b, V3::new(x, y, z) * (k * DEG)));
        }
    }
}
