//! What there is to do here that is no fight, in a line for the top of the picture.

use knell_protocol::{EventState, PlayerId};
use knell_sim::{Content, Mirror, V2};

/// From so near one is told about something.
const NEAR: f32 = 13.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub event: usize,
    pub name: String,
    pub text: String,
    /// How far it is, 0 to 1.
    pub part: f32,
    /// Seconds there still are, if somebody counts.
    pub left: Option<u32>,
}

/// The one that matters most now: what runs out of time or is on its way, wherever one is; else what is near.
pub fn task(c: &Content, m: &Mirror, me: PlayerId, at: V2) -> Option<Task> {
    let area = c.area(m.area.area)?;
    let mut all: Vec<(u8, f32, Task)> = Vec::new();
    for (i, e) in area.def.events.iter().enumerate() {
        let (state, full) = match m.events.get(i) {
            Some((s, p)) => (*s, &p[..]),
            None => (EventState::Waiting, &[][..]),
        };
        if state == EventState::Done || !m.ready(c, i) {
            continue;
        }
        let runs = state == EventState::Running;
        let errand = m.errands.get(&(i as u8)).filter(|_| runs);
        let left = errand.map(|x| x.left).filter(|l| *l > 0.0);
        let mine = errand.is_some_and(|x| x.by == Some(me));
        let led = e.lead.is_some() && runs;
        let far = e.points.iter().map(|p| p.dist(at)).fold(f32::MAX, f32::min);
        let rank = match () {
            () if left.is_some() || mine => 0,
            () if led => 1,
            () if far < NEAR => 2,
            () => continue,
        };
        let part = match errand {
            // On the way: how much of the way is done.
            Some(x) if e.carry.is_some() || e.lead.is_some() => {
                let to = e.carry.map(|d| d.to).or(e.lead.as_ref().map(|d| d.to));
                let (from, to) = (e.points[0], to.unwrap_or(x.at));
                (1.0 - x.at.dist(to) / from.dist(to).max(1.0)).clamp(0.0, 1.0)
            }
            _ => full.iter().sum::<f32>() / e.points.len().max(1) as f32,
        };
        let task = Task {
            event: i,
            name: c.words(&e.name).to_owned(),
            text: c.words(&e.text).to_owned(),
            part,
            left: left.map(|l| l.ceil() as u32),
        };
        all.push((rank, far, task));
    }
    all.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    all.into_iter().next().map(|x| x.2)
}

/// `2:05`, or `43 s` when it is short.
pub fn clock(secs: u32) -> String {
    if secs >= 60 {
        format!("{}:{:02}", secs / 60, secs % 60)
    } else {
        format!("{secs} s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knell_sim::v2;

    #[test]
    fn the_time_for_the_frames_is_told_wherever_one_is() {
        let c = Content::game().unwrap();
        let area = c.area_by_key("high_table").unwrap();
        let i = area.def.event("trestles").unwrap();
        let mut m = Mirror::default();
        m.area.area = area.def.id;
        let far = v2(-500.0, 0.0);
        assert_eq!(task(&c, &m, PlayerId(0), far), None);
        // One begins it: everybody in the area is told by the world.
        m.events = vec![(EventState::Waiting, vec![]); area.def.events.len()];
        m.events[i] = (EventState::Running, vec![1.0, 0.0, 0.0]);
        let one = knell_sim::Errand {
            by: None,
            at: far,
            left: 92.3,
        };
        m.errands.insert(i as u8, one);
        for me in 0..4 {
            let t = task(&c, &m, PlayerId(me), far).unwrap();
            assert_eq!((t.event, t.left), (i, Some(93)));
            assert!((t.part - 1.0 / 3.0).abs() < 0.01 && !t.name.contains('/'));
        }
        // Over: nobody is told any more.
        m.events[i].0 = EventState::Done;
        assert_eq!(task(&c, &m, PlayerId(0), far), None);
    }

    #[test]
    fn a_clock_is_read_at_a_glance() {
        assert_eq!((&*clock(43), &*clock(125)), ("43 s", "2:05"));
    }
}
