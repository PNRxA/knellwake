//! Players that are sessions, as in the game, played by bots in real time.
#![allow(dead_code)]

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use knell_client::net::{Notice, Session, Show};
use knell_protocol::*;
use knell_sim::{Bot, Content, Hero, Out, Save};

pub struct One {
    pub session: Session,
    pub hero: Hero,
    pub bot: Option<Bot>,
    pub notices: Vec<Notice>,
    pub heard: Vec<ServerMsg>,
    pub own: Vec<Out>,
    pub ids: BTreeSet<EnemyId>,
}

impl One {
    pub fn new(content: &Arc<Content>, name: &str, seed: u64) -> Self {
        let sheet = Sheet {
            name: Text::new(name),
            level: 1,
            ..Default::default()
        };
        let hero = Hero::new(
            content.clone(),
            Save {
                sheet,
                ..Default::default()
            },
            seed,
        );
        Self {
            session: Session::alone(content.clone(), seed, &hero),
            hero,
            bot: Some(Bot::new(seed)),
            notices: Vec::new(),
            heard: Vec::new(),
            own: Vec::new(),
            ids: BTreeSet::new(),
        }
    }

    pub fn frame(&mut self, content: &Content, dt: f32) {
        let m = &self.session.mirror;
        let input = self
            .bot
            .as_mut()
            .map(|b| b.think(dt, content, &self.hero, m));
        for s in self
            .session
            .update(dt, &input.unwrap_or_default(), &mut self.hero)
        {
            match s {
                Show::World(m) => self.heard.push(m),
                Show::Own(o) => self.own.push(o),
                Show::Notice(n) => self.notices.push(n),
            }
        }
        self.ids = self.session.mirror.foes.keys().copied().collect();
    }

    /// My blows that the world has counted.
    pub fn counted(&self, by: PlayerId) -> usize {
        let hit = |m: &&ServerMsg| matches!(m, ServerMsg::Hit { by: b, .. } if *b == by);
        self.heard.iter().filter(hit).count()
    }
}

/// Lets all of them play in real time until `f` says so. Panics after a while.
pub fn until<const N: usize>(
    what: &str,
    content: &Content,
    mut all: [&mut One; N],
    mut f: impl FnMut(&mut [&mut One; N]) -> bool,
) {
    let end = Instant::now() + Duration::from_secs(40);
    let mut last = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(12));
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32();
        last = now;
        for p in &mut all {
            p.frame(content, dt);
        }
        if f(&mut all) {
            return;
        }
        assert!(now < end, "still waiting for: {what}");
    }
}

pub fn for_secs<const N: usize>(secs: f32, content: &Content, all: [&mut One; N]) {
    let end = Instant::now() + Duration::from_secs_f32(secs);
    until("time", content, all, |_| Instant::now() > end);
}
