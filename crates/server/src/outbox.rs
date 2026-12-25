//! What waits to be sent to one player.
//!
//! * Events are never left out and keep their order. Whoever is too far behind is cut off.
//! * Of snapshots only the newest waits: a slow line skips old ones instead of falling behind.

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

use tokio::sync::Notify;

/// Events of several minutes of the largest fight.
const MOST: usize = 8192;

#[derive(Debug)]
struct Inner<T> {
    events: VecDeque<T>,
    snapshot: Option<T>,
    closed: bool,
}

/// `T`: bytes for a socket, messages for the player at this computer.
#[derive(Debug)]
pub struct Outbox<T> {
    inner: Mutex<Inner<T>>,
    notify: Notify,
    most: usize,
}

impl<T> Default for Outbox<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Outbox<T> {
    pub fn new() -> Self {
        Self::with_room(MOST)
    }

    /// For the player at this computer, who is never cut off.
    pub fn endless() -> Self {
        Self::with_room(usize::MAX)
    }

    fn with_room(most: usize) -> Self {
        let inner = Inner {
            events: VecDeque::new(),
            snapshot: None,
            closed: false,
        };
        Self {
            inner: Mutex::new(inner),
            notify: Notify::new(),
            most,
        }
    }

    fn with<R>(&self, f: impl FnOnce(&mut Inner<T>) -> R) -> R {
        let r = f(&mut self.inner.lock().unwrap_or_else(PoisonError::into_inner));
        self.notify.notify_one();
        r
    }

    /// `false`: this one is cut off, now or before.
    pub fn event(&self, m: T) -> bool {
        self.with(|i| {
            if !i.closed {
                i.events.push_back(m);
                if i.events.len() > self.most {
                    i.events.clear();
                    i.closed = true;
                }
            }
            !i.closed
        })
    }

    pub fn snapshot(&self, m: T) {
        self.with(|i| {
            if !i.closed {
                i.snapshot = Some(m);
            }
        });
    }

    /// The snapshot that waits belongs to another place.
    pub fn forget_snapshot(&self) {
        self.with(|i| i.snapshot = None);
    }

    /// Nothing more comes. The events that wait are still sent; a snapshot is not, or it would come
    /// after the goodbye.
    pub fn close(&self) {
        self.with(|i| {
            i.closed = true;
            i.snapshot = None;
        });
    }

    pub fn is_closed(&self) -> bool {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .closed
    }

    /// Everything that waits, events first. `None`: closed and empty.
    pub fn take(&self) -> Option<Vec<T>> {
        let mut i = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let all: Vec<T> = {
            let i = &mut *i;
            i.events.drain(..).chain(i.snapshot.take()).collect()
        };
        (!all.is_empty() || !i.closed).then_some(all)
    }

    /// Waits until there is something. `None`: nothing more comes.
    pub async fn next(&self) -> Option<Vec<T>> {
        loop {
            let ready = self.notify.notified();
            match self.take() {
                Some(all) if all.is_empty() => ready.await,
                other => return other,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_snapshot_waits() {
        let o = Outbox::new();
        o.snapshot(1);
        o.event(10);
        o.snapshot(2);
        o.event(11);
        assert_eq!(o.take(), Some(vec![10, 11, 2]));
        assert_eq!(o.take(), Some(vec![]));
        o.snapshot(3);
        o.forget_snapshot();
        o.event(12);
        o.snapshot(4);
        o.close();
        assert!(!o.event(13));
        assert_eq!(o.take(), Some(vec![12]));
        assert_eq!(o.take(), None);
    }

    #[test]
    fn whoever_never_reads_is_cut_off() {
        let o = Outbox::new();
        assert!((0..MOST).all(|i| o.event(i)));
        assert!(!o.event(0));
        assert_eq!(o.take(), None, "and costs no more memory");
        let me = Outbox::endless();
        assert!((0..MOST * 2).all(|i| me.event(i)));
    }
}
