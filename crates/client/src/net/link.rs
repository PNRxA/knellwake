//! Two kinds of worlds behind one interface.

use std::net::SocketAddr;

use knell_protocol::{Bye, ClientMsg, PlayerId, Reject, ServerMsg};
use knell_server::{Entrance, Hub, Options, Visitor};
use knell_sim::World;

pub use crate::net::ws::WsLink;

/// How it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Connecting,
    Up,
    Over(Why),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    Rejected(Reject),
    Bye(Bye),
    /// The connection is lost, or there never was one. For the console: says no address.
    Lost(String),
}

pub trait Link {
    fn send(&mut self, msg: ClientMsg);
    /// What has come since the last time. A world of our own lives through `dt` seconds now.
    fn poll(&mut self, dt: f32) -> Vec<ServerMsg>;
    fn status(&self) -> Status;
}

/// Our own world: in this thread while we are alone, on the hub's while others can join. The way
/// from one to the other changes nothing that a player could notice.
pub struct Own {
    me: PlayerId,
    place: Place,
    /// Said while the world moved.
    late: Vec<ServerMsg>,
}

enum Place {
    Here(Box<World>),
    Hub(Hub),
    /// No world, only what one once said (`net::tape`).
    Tape(std::collections::VecDeque<Vec<ServerMsg>>),
    /// Something has gone very wrong. `World::go_on` helps.
    Lost,
}

impl Own {
    /// `me`: the seat of the local player, who has joined already.
    pub fn new(world: World, me: PlayerId) -> Self {
        Self {
            me,
            place: Place::Here(Box::new(world)),
            late: Vec::new(),
        }
    }

    pub fn tape(said: std::collections::VecDeque<Vec<ServerMsg>>) -> Self {
        Self {
            me: PlayerId(0),
            place: Place::Tape(said),
            late: Vec::new(),
        }
    }

    /// Lets others in through this entrance; returns its address. `seats`: with ours.
    pub fn open(&mut self, door: Entrance, seats: usize) -> Result<SocketAddr, String> {
        if let Place::Hub(h) = &self.place {
            return h
                .addrs()
                .first()
                .copied()
                .ok_or("the world is open already".into());
        }
        let Place::Here(world) = std::mem::replace(&mut self.place, Place::Lost) else {
            return Err("there is no world".into());
        };
        let options = Options {
            seats,
            ..Default::default()
        };
        match Hub::start(*world, Some(self.me), vec![door], options) {
            Ok(hub) => {
                let addr = hub.addrs()[0];
                self.place = Place::Hub(hub);
                Ok(addr)
            }
            Err((e, world)) => {
                if let Some(w) = world {
                    self.place = Place::Here(w);
                }
                Err(e.to_string())
            }
        }
    }

    /// Alone again: guests hear a goodbye.
    pub fn close(&mut self) {
        if matches!(self.place, Place::Hub(_))
            && let Place::Hub(hub) = std::mem::replace(&mut self.place, Place::Lost)
        {
            let (world, late) = hub.stop();
            self.late.extend(late);
            if let Some(w) = world {
                self.place = Place::Here(Box::new(w));
            }
        }
    }

    pub fn is_open(&self) -> bool {
        matches!(self.place, Place::Hub(_))
    }

    pub fn visitors(&self) -> Vec<Visitor> {
        match &self.place {
            Place::Hub(h) => h.visitors(),
            _ => Vec::new(),
        }
    }

    /// See `World::set_ease`.
    pub fn set_ease(&mut self, ease: u8) {
        match &mut self.place {
            Place::Here(w) => w.set_ease(ease),
            Place::Hub(h) => h.set_ease(ease),
            Place::Tape(_) | Place::Lost => {}
        }
    }

    /// See `World::set_tier`.
    pub fn set_tier(&mut self, tier: u8) {
        match &mut self.place {
            Place::Here(w) => w.set_tier(tier),
            Place::Hub(h) => h.set_tier(tier),
            Place::Tape(_) | Place::Lost => {}
        }
    }

    pub fn kick(&self, who: PlayerId) {
        if let Place::Hub(h) = &self.place {
            h.kick(who);
        }
    }
}

impl Link for Own {
    fn send(&mut self, msg: ClientMsg) {
        match &mut self.place {
            Place::Here(w) => w.handle(self.me, msg),
            Place::Hub(h) => h.send(msg),
            Place::Tape(_) | Place::Lost => {}
        }
    }

    fn poll(&mut self, dt: f32) -> Vec<ServerMsg> {
        let mut all = std::mem::take(&mut self.late);
        match &mut self.place {
            Place::Here(w) => {
                w.step(dt);
                let mine = w.drain().into_iter().filter(|m| m.0.includes(self.me));
                all.extend(mine.map(|m| m.1));
            }
            Place::Hub(h) => all.extend(h.poll()),
            Place::Tape(t) => all.extend(t.pop_front().unwrap_or_default()),
            Place::Lost => {}
        }
        all
    }

    fn status(&self) -> Status {
        let lost = || Status::Over(Why::Lost("the world has stopped".into()));
        match &self.place {
            Place::Here(_) | Place::Tape(_) => Status::Up,
            Place::Hub(h) if h.runs() => Status::Up,
            _ => lost(),
        }
    }
}
