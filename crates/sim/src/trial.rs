//! A few players at one world, all in this thread: everything they say and hear goes through the
//! codec, as over a network. For tests, and for the map tool, which lets bots try its maps.

use std::sync::Arc;

use knell_protocol::*;

use crate::{Bot, Content, Hero, Input, Mirror, Out, Save, World};

pub struct One {
    pub id: PlayerId,
    pub hero: Hero,
    pub mirror: Mirror,
    pub bot: Bot,
    pub passive: bool,
    /// Says yes when it is offered a gentler world.
    pub takes: bool,
    /// What they do if a test says so, instead of their bot.
    pub input: Option<Input>,
    pub downs: u32,
    pub hurt: f32,
    pub least: f32,
    pub dealt: f32,
    pub crowd: usize,
    /// Draughts, and for how many seconds of a fight there was none left.
    pub drunk: u32,
    pub dry: f32,
    pub found: Vec<Item>,
    pub bag: Vec<Item>,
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
        Self::with(Content::game().expect("the content is tested"), seed)
    }

    pub fn with(content: Arc<Content>, seed: u64) -> Self {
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
            .expect("a trial");
        self.players.push(One {
            id,
            hero,
            mirror: Mirror::default(),
            bot: Bot::new(seed),
            passive: false,
            takes: false,
            input: None,
            downs: 0,
            hurt: 0.0,
            least: 1.0,
            dealt: 0.0,
            crowd: 0,
            drunk: 0,
            dry: 0.0,
            found: Vec::new(),
            bag: Vec::new(),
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
            let bytes = encode(&msg).expect("a trial");
            self.widest = self.widest.max(bytes.len());
            let msg: ServerMsg = decode(&bytes, MAX_SERVER_BYTES).expect("a trial");
            for p in self.players.iter_mut().filter(|p| to.includes(p.id)) {
                p.bytes += bytes.len();
                p.mirror.take(&self.content, &msg);
                for o in p.hero.take(&p.mirror, &msg) {
                    if let Out::Send(m) | Out::SaveThen(m) = o {
                        self.world.handle(p.id, m);
                    }
                }
                if let ServerMsg::Loot { item, .. } = &msg {
                    p.found.push(item.clone());
                    p.bag.push(item.clone());
                }
                p.heard.push(msg.clone());
            }
        }
        for p in &mut self.players {
            // (As the game does it: it asks when all is quiet, and the answer counts from then on.)
            if p.takes && p.hero.at_ease(&p.mirror) && p.hero.struggles(&p.mirror) {
                p.hero.gentle_asked();
                self.world.set_ease(crate::GENTLE);
            }
            if p.hero.at_ease(&p.mirror) && !p.passive {
                p.bot
                    .tidy(&self.content, &mut p.hero, std::mem::take(&mut p.bag));
                if let Some(m) = p.bot.say(&self.content, &p.hero, &p.mirror) {
                    self.world.handle(p.id, m);
                }
            }
            p.mirror.step(&self.content, FRAME);
            if p.hero.flask().left == 0 && !p.hero.at_ease(&p.mirror) {
                p.dry += FRAME;
            }
            p.crowd = p.crowd.max(
                p.mirror
                    .foes
                    .values()
                    .filter(|f| !matches!(f.snap.act, Act::Idle | Act::Hidden))
                    .count(),
            );
            let input = if let Some(i) = p.input.take() {
                i
            } else if p.passive {
                Input::default()
            } else {
                p.bot.think(FRAME, &self.content, &p.hero, &p.mirror)
            };
            for o in p.hero.step(FRAME, &input, &mut p.mirror) {
                match o {
                    Out::Send(m) | Out::SaveThen(m) => {
                        let bytes = encode(&m).expect("a trial");
                        let m = decode(&bytes, MAX_CLIENT_BYTES).expect("a trial");
                        self.world.handle(p.id, m);
                    }
                    Out::Down => p.downs += 1,
                    Out::Drink => p.drunk += 1,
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
