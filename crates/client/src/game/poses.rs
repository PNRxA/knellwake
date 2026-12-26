//! Which motion belongs to what the simulation says.

use knell_protocol::HeroAct;
use knell_sim::{AttackDef, HeroDef, Strike};

use crate::view::{Act, Kind, Shape};

/// What one sees of somebody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown {
    Figure(Kind),
    /// Not somebody, but something that lies there or rolls (`View::barrel`).
    Barrel,
}

pub fn shown(key: &str) -> Option<Shown> {
    match key {
        "wine_barrel" => Some(Shown::Barrel),
        _ => Kind::by_name(key).map(Shown::Figure),
    }
}

/// How an enemy shows an attack.
pub fn of_attack(foe: &str, attack: &str) -> Act {
    match (foe, attack) {
        ("gaunt", "fall") => Act::Bash,
        ("gaunt", _) => Act::Claw,
        ("mourner", "glide") => Act::Thrust,
        ("mourner", _) => Act::Reap,
        ("penitent", "thrust") => Act::Thrust,
        ("penitent", "felling") => Act::Heavy,
        ("penitent", _) => Act::Reap,
        ("pallbearer", "lid") => Act::Bash,
        ("pallbearer", _) => Act::Heavy,
        ("candler", "rekindle") => Act::Chant,
        ("candler", _) => Act::Fling,
        ("wheelbearer", "yoke" | "spokes") => Act::WheelSweep,
        ("wheelbearer", "roll") => Act::WheelRoll,
        ("wheelbearer", "charge") => Act::WheelCharge,
        ("wheelbearer", "summons" | "skulls") => Act::WheelCall,
        ("wheelbearer", _) => Act::WheelSlam,
        _ => Act::of(foe, attack).unwrap_or(Act::Claw),
    }
}

/// What is drawn on the floor while an attack is announced: shape, and whether it lies at the marks.
pub fn warning(def: &AttackDef) -> Option<(Shape, bool)> {
    Some(match def.strike {
        Strike::Arc { reach, degrees } => (Shape::Cone(reach, (degrees * 0.5).to_radians()), false),
        // (It carries its body a little farther than its feet.)
        Strike::Dash { length, width } => (Shape::Lane(width * 0.5, length + 0.6), false),
        Strike::Lane { length, width } => (Shape::Lane(width * 0.5, length), false),
        Strike::Blast { radius, .. } => (Shape::Circle(radius), true),
        Strike::Ring { inner, radius } => (Shape::Ring(radius, inner), false),
        // The wave itself is seen coming; this is where it begins.
        Strike::Wave { width, .. } => (Shape::Circle(width * 1.4), false),
        // One heavy shot has a lane. Small ones are slow enough to be seen.
        Strike::Shots {
            count: 1,
            size,
            reach,
            ..
        } => (Shape::Lane(size, reach.min(14.0)), false),
        // Where the hand begins; from there it goes round.
        Strike::Sweep { reach, width, .. } => (Shape::Lane(width * 0.5, reach), false),
        Strike::Shots { .. }
        | Strike::Aura { .. }
        | Strike::Call { .. }
        | Strike::Order { .. }
        | Strike::Water { .. }
        | Strike::Roots {}
        | Strike::Alarm { .. }
        | Strike::Drive { .. }
        | Strike::Turn {}
        | Strike::Sluice { .. }
        | Strike::Beat {} => return None,
    })
}

/// A motion of a warden: what, seconds until it lands, seconds after that.
pub fn of_hero(h: &HeroDef, act: HeroAct) -> Option<(Act, f32, f32)> {
    let with = |a: Act, d: &AttackDef| Some((a, d.windup, d.active.max(d.recover)));
    match act {
        HeroAct::Swing1 => with(Act::LightA, &h.chain[0]),
        HeroAct::Swing2 => with(Act::LightB, &h.chain[1]),
        HeroAct::Swing3 => with(Act::Heavy, &h.chain[2]),
        HeroAct::Skill1 => with(Act::Mow, &h.skills[0]),
        HeroAct::Skill2 => with(Act::Shoot, &h.skills[1]),
        HeroAct::Skill3 => with(Act::Raise, &h.skills[2]),
        HeroAct::Skill4 => Some((
            Act::Leap,
            h.skills[3].windup + h.skills[3].active,
            h.skills[3].recover,
        )),
        HeroAct::Dodge => Some((Act::Roll, h.dodge.secs, 0.12)),
        HeroAct::Toll => Some((Act::Toll, 0.16, 0.5)),
        HeroAct::Flinch => Some((Act::Hit, 0.05, 0.3)),
        HeroAct::Downed => Some((Act::Collapse, 1.0, 1.0)),
        HeroAct::Help => Some((Act::Kneel, 1.0, 1.0)),
        HeroAct::Idle | HeroAct::Run => None,
    }
}

pub const SKILL_ICONS: [&str; 4] = ["mow", "bolt", "nova", "leap"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::moves;
    use knell_sim::Content;

    #[test]
    fn every_enemy_has_a_figure_and_every_attack_a_motion_that_lands() {
        let c = Content::game().unwrap();
        let mut gaps = vec![];
        // (What is not in this release may still be without a body.)
        for f in c.foes.iter().filter(|f| c.released(f.act)) {
            match shown(&f.key) {
                Some(Shown::Figure(_)) => {}
                // (What it is drawn with, whole and in pieces.)
                Some(Shown::Barrel) => {
                    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/gen/mesh");
                    for m in ["barrel", "stave", "hoop"] {
                        if !std::path::Path::new(&format!("{dir}/{m}.kmsh")).exists() {
                            gaps.push(format!("{}: no {m}", f.key));
                        }
                    }
                    continue;
                }
                None => gaps.push(format!("{}: no figure", f.key)),
            }
            for a in &f.attacks {
                let name = format!("{} {}", f.key, a.key);
                let m = moves::get(of_attack(&f.key, &a.key));
                if m.contact <= 0.2 || m.len <= m.contact {
                    gaps.push(format!("{name}: a motion that does not land"));
                }
                // Not squeezed or stretched beyond what still looks like the same motion.
                let rate = m.contact / a.windup;
                if !(0.45..2.6).contains(&rate) {
                    gaps.push(format!("{name}: {rate:.2} times as fast"));
                }
                // Whatever hurts is announced by a floor mark or by something one sees flying.
                let seen = matches!(
                    a.strike,
                    Strike::Shots { .. }
                        | Strike::Aura { .. }
                        | Strike::Call { .. }
                        | Strike::Order { .. }
                        | Strike::Water { .. }
                        | Strike::Roots {}
                        | Strike::Alarm { .. }
                        | Strike::Drive { .. }
                        | Strike::Turn {}
                        | Strike::Sluice { .. }
                        | Strike::Beat {}
                );
                if warning(a).is_none() && !seen {
                    gaps.push(format!("{name}: no warning"));
                }
            }
        }
        assert!(gaps.is_empty(), "{}", gaps.join("\n"));
    }

    /// The mark on the floor and what really hits are the same: no wound outside of it, none missing
    /// well inside.
    #[test]
    fn marks_tell_the_truth() {
        use knell_sim::v2;
        let c = Content::game().unwrap();
        let r = c.hero.radius * 0.7;
        for f in &c.foes {
            for a in &f.attacks {
                let Some((shape, marks)) = warning(a) else {
                    continue;
                };
                if matches!(a.strike, Strike::Wave { .. } | Strike::Shots { .. }) {
                    continue;
                }
                for i in 0..160 {
                    for j in 0..160 {
                        let p = v2(i as f32 * 0.15 - 12.0, j as f32 * 0.15 - 12.0);
                        // Distance to the inside of the drawn shape; ahead is +x.
                        let out = match shape {
                            Shape::Circle(q) => p.len() - q,
                            Shape::Cone(q, half) => {
                                let off = (p.angle().abs() - half).max(0.0);
                                let side = if off > 0.0 {
                                    p.len() * off.min(1.5).sin()
                                } else {
                                    0.0
                                };
                                (p.len() - q).max(side)
                            }
                            Shape::Lane(w, l) => (p.z.abs() - w).max(p.x - l).max(-p.x),
                            Shape::Ring(o, n) => (p.len() - o).max(n - p.len()),
                        };
                        // (The mark is where a hand begins its round.)
                        let whole = if matches!(a.strike, Strike::Sweep { .. }) {
                            0
                        } else {
                            8
                        };
                        let hit = (0..=whole).any(|k| {
                            let t = a.active * k as f32 / 8.0;
                            let at: &[_] = if marks { &[v2(0.0, 0.0)] } else { &[] };
                            a.touches(v2(0.0, 0.0), v2(1.0, 0.0), at, t, p, r)
                        });
                        // (A dash also takes whoever stands against its back.)
                        let behind = matches!(a.strike, Strike::Dash { .. }) && p.x < 0.0;
                        let what = format!("{} {} at {p:?}: {out}", f.key, a.key);
                        // (The body is wider than its middle; close by, an arc takes all sides.)
                        let near = p.len() < r + 0.35;
                        assert!(!hit || out < r + 0.05 || near || behind, "{what}");
                        assert!(hit || out > -0.35, "{what}");
                    }
                }
            }
        }
    }
}
