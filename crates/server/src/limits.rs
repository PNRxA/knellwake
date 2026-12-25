//! What one visitor may cost the others. All of it is far above what the game itself needs.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Open connections at one entrance, also those that have not said anything yet.
pub const CONNECTIONS: usize = 48;
/// The same from one address: a player, and a connection or two that died a moment ago.
pub const PER_ADDRESS: usize = 4;
/// New connections from one address: so many at once, then so many a second.
const KNOCKS: (f64, f64) = (12.0, 0.5);
/// To get through the WebSocket handshake and say `Hello`.
pub const HELLO: Duration = Duration::from_secs(5);
/// Nothing at all heard for so long: gone. (The game sends its state 15 times a second, and its
/// network thread something every two seconds whatever the game does.)
pub const SILENCE: Duration = Duration::from_secs(12);
/// So long may writing take.
pub const WRITE: Duration = Duration::from_secs(10);
/// Messages from one player: at once, then a second. More are read more slowly.
pub const MESSAGES: (f64, f64) = (400.0, 200.0);
/// Things everybody hears of (chat, pings, changed looks). More are left out.
pub const TALK: (f64, f64) = (8.0, 1.5);

/// So much at once, then so much a second.
#[derive(Debug, Clone, Copy)]
pub struct Bucket {
    left: f64,
    full: f64,
    rate: f64,
    at: Instant,
}

impl Bucket {
    pub fn new((full, rate): (f64, f64), now: Instant) -> Self {
        Self {
            left: full,
            full,
            rate,
            at: now,
        }
    }

    fn fill(&mut self, now: Instant) {
        let secs = now.saturating_duration_since(self.at).as_secs_f64();
        self.left = (self.left + secs * self.rate).min(self.full);
        self.at = now;
    }

    /// Takes one if there is one.
    pub fn try_take(&mut self, now: Instant) -> bool {
        self.fill(now);
        let ok = self.left >= 1.0;
        if ok {
            self.left -= 1.0;
        }
        ok
    }

    /// Takes one, on credit if need be: so long until that is paid.
    pub fn take(&mut self, now: Instant) -> Duration {
        self.fill(now);
        self.left -= 1.0;
        Duration::from_secs_f64((-self.left / self.rate).max(0.0))
    }
}

/// Who has how many connections open at one entrance.
#[derive(Clone, Default)]
pub struct Door(Arc<Mutex<Counts>>);

#[derive(Default)]
struct Counts {
    open: HashMap<IpAddr, usize>,
    knocks: HashMap<IpAddr, Bucket>,
}

impl Counts {
    fn all(&self) -> usize {
        self.open.values().sum()
    }
}

/// One open connection. Dropped, it no longer counts.
pub struct Place {
    door: Door,
    ip: IpAddr,
}

impl Door {
    fn with<R>(&self, f: impl FnOnce(&mut Counts) -> R) -> R {
        f(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Somebody knocks. `each`: whether the limits for one address count.
    pub fn enter(&self, ip: IpAddr, each: bool, now: Instant) -> Option<Place> {
        self.with(|c| {
            // (Those who have not come for a while are forgotten.)
            if c.knocks.len() > 512 {
                c.knocks
                    .retain(|_, b| now.saturating_duration_since(b.at).as_secs() < 60);
            }
            if each {
                let knocks = c
                    .knocks
                    .entry(ip)
                    .or_insert_with(|| Bucket::new(KNOCKS, now));
                if !knocks.try_take(now) {
                    return None;
                }
            }
            let full = c.all() >= CONNECTIONS;
            let open = c.open.entry(ip).or_default();
            if full || each && *open >= PER_ADDRESS {
                if *open == 0 {
                    c.open.remove(&ip);
                }
                return None;
            }
            *open += 1;
            Some(Place {
                door: self.clone(),
                ip,
            })
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.door.with(|c| {
            if let Some(n) = c.open.get_mut(&self.ip) {
                *n -= 1;
                if *n == 0 {
                    c.open.remove(&self.ip);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_address_can_not_take_all_places() {
        let (door, now) = (Door::default(), Instant::now());
        let ip = |n: u8| IpAddr::from([10, 0, 0, n]);
        let mine: Vec<_> = (0..9)
            .filter_map(|_| door.enter(ip(1), true, now))
            .collect();
        assert_eq!(mine.len(), PER_ADDRESS);
        assert!(door.enter(ip(2), true, now).is_some());
        drop(mine);
        // It has knocked too often to come back at once.
        assert!((0..9).filter_map(|_| door.enter(ip(1), true, now)).count() < 9);
        assert!(
            door.enter(ip(1), true, now + Duration::from_secs(20))
                .is_some()
        );
        // All together.
        let all: Vec<_> = (0..99)
            .filter_map(|n| door.enter(ip(n), true, now))
            .collect();
        assert_eq!(all.len(), CONNECTIONS);
        assert!(door.enter(ip(200), false, now).is_none());
    }

    #[test]
    fn a_bucket_gives_credit_or_not() {
        let now = Instant::now();
        let mut b = Bucket::new((2.0, 4.0), now);
        assert_eq!([b.take(now), b.take(now)], [Duration::ZERO; 2]);
        assert_eq!(b.take(now), Duration::from_millis(250));
        assert!(!b.try_take(now));
        assert!(b.try_take(now + Duration::from_secs(1)));
    }
}
