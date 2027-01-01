//! What one feels in the hands: how strong and how long the pad shakes for what, and when it does not. Knows no engine; `game/feel.rs` does it.

use std::collections::BTreeMap;

/// Something that can be felt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Feel {
    /// One is hit: which part of the whole health it costs.
    Hurt(f32),
    /// One's own third blow lands.
    Heavy,
    Critical,
    /// A skill with weight comes down.
    Skill,
    /// The full special attack.
    Special,
    Down,
    Up,
    /// A large blow of a boss comes down: so many metres from its edge to us.
    Boss(f32),
    /// A gate or door that does not open.
    Shut,
    /// What was pressed can't be done. One of two that are felt in menus.
    Refused,
    /// So strong is what has just been chosen in the settings.
    Try,
}

/// Both motors, 0 to 1, and for how many seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shake {
    /// The quick, light one.
    pub weak: f32,
    /// The slow, heavy one.
    pub strong: f32,
    pub secs: f32,
}

/// The names of the steps in the settings.
pub const STEPS: [&str; 3] = ["off", "light", "normal"];
/// How much of it is left at each step.
const PARTS: [f32; 3] = [0.0, 0.55, 1.0];

/// Blows that cost less than this part of the health are not felt (ground that burns, for one).
const SCRATCH: f32 = 0.03;
/// So many metres away the blows of a boss are no longer felt.
const FAR: f32 = 9.0;

impl Feel {
    /// The one table of all strengths, as at "normal".
    pub fn shake(self) -> Option<Shake> {
        let of = |weak, strong, secs| Some(Shake { weak, strong, secs });
        match self {
            Feel::Hurt(part) if part < SCRATCH => None,
            Feel::Hurt(part) => {
                let p = part.min(0.4);
                of(0.25 + 0.5 * p, 0.2 + 1.5 * p, 0.1 + 0.45 * p)
            }
            Feel::Heavy => of(0.3, 0.25, 0.08),
            Feel::Critical => of(0.45, 0.3, 0.09),
            Feel::Skill => of(0.35, 0.45, 0.13),
            Feel::Special => of(0.6, 0.9, 0.3),
            Feel::Down => of(0.5, 1.0, 0.45),
            Feel::Up => of(0.45, 0.2, 0.22),
            Feel::Boss(far) => {
                let near = 1.0 - far.max(0.0) / FAR;
                (near > 0.1).then_some(Shake {
                    weak: 0.35 * near,
                    strong: 0.7 * near,
                    secs: 0.22,
                })
            }
            Feel::Shut => of(0.25, 0.0, 0.07),
            Feel::Refused => of(0.2, 0.0, 0.05),
            Feel::Try => of(0.45, 0.6, 0.22),
        }
    }

    fn in_menus(self) -> bool {
        matches!(self, Feel::Refused | Feel::Try)
    }

    pub fn name(self) -> &'static str {
        match self {
            Feel::Hurt(_) => "hurt",
            Feel::Heavy => "heavy",
            Feel::Critical => "critical",
            Feel::Skill => "skill",
            Feel::Special => "special",
            Feel::Down => "down",
            Feel::Up => "up",
            Feel::Boss(_) => "boss",
            Feel::Shut => "shut",
            Feel::Refused => "refused",
            Feel::Try => "try",
        }
    }
}

impl Shake {
    fn power(self) -> f32 {
        self.strong.max(self.weak * 0.7)
    }
    fn part(self, k: f32) -> Self {
        Self {
            weak: (self.weak * k).clamp(0.0, 1.0),
            strong: (self.strong * k).clamp(0.0, 1.0),
            ..self
        }
    }
}

/// What the pad is told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    Start(Shake),
    Stop,
}

/// Where one is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Now {
    /// No pad in use, or the window is not in front.
    Away,
    /// A screen is open, or no game runs.
    Menu,
    Play,
}

/// One at a time, the strongest first, and a pause after each: it never becomes a hum.
#[derive(Debug, Default)]
pub struct Hands {
    /// Seconds that the present one still lasts.
    left: f32,
    /// Seconds until one that is no stronger is felt again, and how strong the last one was.
    rest: f32,
    last: f32,
    played: bool,
    /// How often each was felt, for the smoke run.
    pub told: BTreeMap<&'static str, u32>,
}

impl Hands {
    /// Once a frame, with all that has happened in it. `step`: of `STEPS`.
    pub fn step(&mut self, dt: f32, all: &[Feel], step: u8, now: Now) -> Option<Order> {
        self.left = (self.left - dt).max(0.0);
        self.rest = (self.rest - dt).max(0.0);
        let k = PARTS[usize::from(step).min(PARTS.len() - 1)];
        let may = |f: &&Feel| match now {
            Now::Away => false,
            Now::Menu => f.in_menus(),
            Now::Play => true,
        };
        let felt = all.iter().filter(may).filter(|_| k > 0.0);
        let felt = felt.filter_map(|f| Some((f, f.shake()?)));
        let best = felt.max_by(|a, b| a.1.power().total_cmp(&b.1.power()));
        // (What began in play does not go on in a menu.)
        let ends =
            self.left > 0.0 && (k == 0.0 || now == Now::Away || self.played && now != Now::Play);
        if ends {
            (self.left, self.rest) = (0.0, 0.0);
        }
        // (Whoever tries a strength feels each.)
        let goes = |(f, s): &(&Feel, Shake)| {
            self.rest <= 0.0 || **f == Feel::Try || s.power() > self.last * 1.25
        };
        if let Some((f, s)) = best.filter(goes) {
            (self.left, self.rest) = (s.secs, (s.secs * 2.5).max(0.25));
            (self.last, self.played) = (s.power(), now == Now::Play);
            *self.told.entry(f.name()).or_default() += 1;
            return Some(Order::Start(s.part(k)));
        }
        ends.then_some(Order::Stop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Feel; 12] = [
        Feel::Hurt(0.05),
        Feel::Hurt(0.9),
        Feel::Heavy,
        Feel::Critical,
        Feel::Skill,
        Feel::Special,
        Feel::Down,
        Feel::Up,
        Feel::Boss(0.0),
        Feel::Shut,
        Feel::Refused,
        Feel::Try,
    ];

    fn started(o: Option<Order>) -> Option<Shake> {
        match o {
            Some(Order::Start(s)) => Some(s),
            _ => None,
        }
    }

    #[test]
    fn everything_is_short_and_within_what_a_pad_can_do() {
        for f in ALL {
            let s = f.shake().unwrap();
            assert!(s.secs > 0.0 && s.secs <= 0.5, "{f:?}");
            for v in [s.weak, s.strong] {
                assert!((0.0..=1.0).contains(&v), "{f:?}");
            }
        }
        let p = |f: Feel| f.shake().map_or(0.0, Shake::power);
        // By the weight of the hit; by how near the boss's blow is.
        assert!(
            p(Feel::Hurt(0.05)) < p(Feel::Hurt(0.15)) && p(Feel::Hurt(0.15)) < p(Feel::Hurt(0.35))
        );
        assert!(p(Feel::Boss(0.0)) > p(Feel::Boss(4.0)) && p(Feel::Boss(20.0)) == 0.0);
        assert_eq!(Feel::Hurt(0.01).shake(), None);
        // What only says no is lighter than anything of a fight.
        for f in &ALL[..9] {
            assert!(p(*f) > p(Feel::Shut) && p(*f) > p(Feel::Refused), "{f:?}");
        }
        assert!(p(Feel::Down) >= p(Feel::Special) && p(Feel::Special) > p(Feel::Skill));
    }

    #[test]
    fn off_is_off_and_light_is_lighter() {
        for f in ALL {
            assert_eq!(Hands::default().step(0.016, &[f], 0, Now::Play), None);
            let of = |step| started(Hands::default().step(0.016, &[f], step, Now::Play)).unwrap();
            assert!(of(1).power() < of(2).power() && of(1).power() > 0.0);
            assert_eq!(of(2), f.shake().unwrap());
        }
        // Switched off in the middle.
        let mut h = Hands::default();
        h.step(0.016, &[Feel::Down], 2, Now::Play);
        assert_eq!(h.step(0.016, &[], 0, Now::Play), Some(Order::Stop));
        assert_eq!(h.step(0.016, &[], 0, Now::Play), None, "once");
    }

    #[test]
    fn only_a_pad_in_use_and_in_menus_only_what_says_no() {
        for f in ALL {
            assert_eq!(Hands::default().step(0.016, &[f], 2, Now::Away), None);
            let felt = started(Hands::default().step(0.016, &[f], 2, Now::Menu)).is_some();
            assert_eq!(felt, matches!(f, Feel::Refused | Feel::Try), "{f:?}");
        }
    }

    #[test]
    fn it_stops_at_a_menu_and_when_the_window_is_left() {
        for now in [Now::Menu, Now::Away] {
            let mut h = Hands::default();
            assert!(started(h.step(0.016, &[Feel::Special], 2, Now::Play)).is_some());
            assert_eq!(h.step(0.016, &[], 2, Now::Play), None);
            assert_eq!(h.step(0.016, &[Feel::Hurt(0.5)], 2, now), Some(Order::Stop));
            assert_eq!(h.step(0.016, &[], 2, now), None);
        }
        // What was felt in the menu itself may end by itself there.
        let mut h = Hands::default();
        h.step(0.016, &[Feel::Try], 2, Now::Menu);
        assert_eq!(h.step(0.016, &[], 2, Now::Menu), None);
    }

    /// Ten seconds of blows in every single frame: a stronger one comes through, and most of the time the pad is still.
    #[test]
    fn it_never_becomes_a_hum() {
        for f in ALL {
            let (mut h, mut on) = (Hands::default(), 0.0);
            for _ in 0..600 {
                on += started(h.step(1.0 / 60.0, &[f], 2, Now::Play)).map_or(0.0, |s| s.secs);
            }
            assert!(on < 5.0 || f == Feel::Try, "{f:?}: {on} s of 10");
        }
        let mut h = Hands::default();
        h.step(0.016, &[Feel::Heavy, Feel::Critical], 2, Now::Play);
        assert_eq!(h.told.keys().copied().collect::<Vec<_>>(), ["critical"]);
        assert_eq!(h.step(0.016, &[Feel::Heavy], 2, Now::Play), None);
        assert!(started(h.step(0.016, &[Feel::Down], 2, Now::Play)).is_some());
    }
}
