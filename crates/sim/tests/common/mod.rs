//! A few players at one world, all in this thread: everything they say and hear goes through the
//! codec, as over a network.
#![allow(dead_code)]

use std::sync::Arc;

use knell_protocol::*;
use knell_sim::*;

pub struct One {
    pub id: PlayerId,
    pub hero: Hero,
    pub mirror: Mirror,
    pub bot: Bot,
    pub passive: bool,
    pub downs: u32,
    pub hurt: f32,
    pub least: f32,
    pub dealt: f32,
    pub crowd: usize,
    pub found: Vec<Item>,
    pub heard: Vec<ServerMsg>,
    pub bytes: usize,
}

pub struct Table {
    pub content: Arc<Content>,
    pub world: World,
    pub players: Vec<One>,
    pub time: f32,
    pub widest: usize,
}

pub const FRAME: f32 = 1.0 / 60.0;

impl Table {
    pub fn new(seed: u64) -> Self {
        let content = Content::game().unwrap();
        let world = World::new(content.clone(), seed);
        Self {
            content,
            world,
            players: Vec::new(),
            time: 0.0,
            widest: 0,
        }
    }

    pub fn join(&mut self, name: &str) -> PlayerId {
        let seed = self.players.len() as u64 + 1;
        let save = Save {
            sheet: Sheet {
                name: Text::new(name),
                level: 1,
                ..Default::default()
            },
            ..Default::default()
        };
        let hero = Hero::new(self.content.clone(), save, seed);
        let id = self
            .world
            .join(hero.save.sheet.clone(), seed == 1, None)
            .unwrap();
        self.players.push(One {
            id,
            hero,
            mirror: Mirror::default(),
            bot: Bot::new(seed),
            passive: false,
            downs: 0,
            hurt: 0.0,
            least: 1.0,
            dealt: 0.0,
            crowd: 0,
            found: Vec::new(),
            heard: Vec::new(),
            bytes: 0,
        });
        id
    }

    pub fn leave(&mut self, id: PlayerId) {
        self.world.leave(id, Gone::Left);
        self.players.retain(|p| p.id != id);
    }

    pub fn frame(&mut self) {
        self.time += FRAME;
        self.world.step(FRAME);
        for (to, msg) in self.world.drain() {
            let bytes = encode(&msg).unwrap();
            self.widest = self.widest.max(bytes.len());
            let msg: ServerMsg = decode(&bytes, MAX_SERVER_BYTES).unwrap();
            for p in self.players.iter_mut().filter(|p| to.includes(p.id)) {
                p.bytes += bytes.len();
                p.mirror.take(&self.content, &msg);
                for o in p.hero.take(&p.mirror, &msg) {
                    if let Out::Send(m) = o {
                        self.world.handle(p.id, m);
                    }
                }
                if let ServerMsg::Loot { item, .. } = &msg {
                    p.found.push(item.clone());
                    wear_better(&self.content, &mut p.hero, item);
                }
                p.heard.push(msg.clone());
            }
        }
        for p in &mut self.players {
            p.mirror.step(&self.content, FRAME);
            p.crowd = p.crowd.max(
                p.mirror
                    .foes
                    .values()
                    .filter(|f| !matches!(f.snap.act, Act::Idle | Act::Hidden))
                    .count(),
            );
            let input = if p.passive {
                Input::default()
            } else {
                p.bot.think(FRAME, &self.content, &p.hero, &p.mirror)
            };
            for o in p.hero.step(FRAME, &input, &mut p.mirror) {
                match o {
                    Out::Send(m) => {
                        let bytes = encode(&m).unwrap();
                        let m = decode(&bytes, MAX_CLIENT_BYTES).unwrap();
                        self.world.handle(p.id, m);
                    }
                    Out::Down => p.downs += 1,
                    Out::Hurt { amount } => {
                        p.hurt += amount;
                        p.least = p.least.min(p.hero.hp / p.hero.stats.hp);
                    }
                    Out::Struck { damage, .. } => p.dealt += damage,
                    _ => {}
                }
            }
        }
    }

    pub fn run(&mut self, secs: f32, mut until: impl FnMut(&Table) -> bool) -> bool {
        let end = self.time + secs;
        while self.time < end {
            self.frame();
            if until(self) {
                return true;
            }
        }
        false
    }
}

/// Puts it on if the character is the stronger for it.
pub fn wear_better(c: &Content, h: &mut Hero, item: &Item) {
    let worth = |s: Stats| s.power * (1.0 + s.crit) * s.hp / (1.0 - s.guard) + s.leech * 40.0;
    let before = worth(h.stats);
    let old = h.wear(item.clone());
    if worth(h.stats) < before {
        let _ = c;
        match old {
            Some(old) => {
                h.wear(old);
            }
            None => {
                h.save.worn.pop();
                h.stats = stats(c, h.save.sheet.level, &h.save.worn);
            }
        }
    }
}
