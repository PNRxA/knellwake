//! One player and the world they are in: their own, a friend's, or on the way from one to the
//! other. Nobody ever waits for a connection: until it stands, one plays on where one is.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use knell_protocol::{Bye, ClientMsg, PlayerId, Reject, ServerMsg, Token};
use knell_server::Entrance;
use knell_sim::{Content, Hero, Input, Mirror, Out, World};

use crate::net::link::{Link, Own, Status, Why, WsLink};
use crate::net::tape::Tape;
use crate::net::tunnel::{Hosting, Joining, Line, Trouble, Tunnels, Way};

/// A lost connection is tried again for so long; then one goes on alone.
const PATIENCE: f32 = 6.0;
/// Between two tries.
const RETRY: f32 = 1.0;

/// What happened in a frame, for the view, the sounds and the texts.
#[derive(Debug, Clone, PartialEq)]
pub enum Show {
    /// The world says. (The mirror and the hero know it already.)
    World(ServerMsg),
    /// Our own character. (What had to be sent has been.)
    Own(Out),
    Notice(Notice),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    /// We are in the friend's world now.
    Joined,
    /// It has not worked. We are where we were.
    CouldNotJoin(Trouble),
    /// The connection is gone; it is being tried again.
    Reconnecting,
    Reconnected,
    /// The friend's world is gone; ours goes on from here.
    Alone(Trouble),
}

/// For the menus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Alone,
    /// Ask [`Session::hosting`] for more.
    Hosting,
    /// `None`: not known yet, or not through a tunnel.
    Away {
        direct: Option<bool>,
        ping: Option<Duration>,
    },
    Reconnecting,
}

/// (No `Debug`: it holds the code, which belongs into no log.)
#[derive(Clone, PartialEq, Eq)]
pub struct HostView {
    pub line: Line,
    /// Large, with a button to copy it. Never into a log.
    pub code: Option<String>,
    /// Who is here, whether directly, and how far away.
    pub guests: Vec<(PlayerId, bool, Option<Duration>)>,
}

/// How to get to a world that is not ours.
enum Route {
    Tunnel(Joining),
    Address(String),
}

impl Route {
    /// Where to connect to, and the name of whoever is there.
    fn door(&self) -> Option<(String, String)> {
        match self {
            Route::Tunnel(j) => j.door(),
            Route::Address(url) => Some((url.clone(), url.clone())),
        }
    }

    fn ended(&self) -> Option<Trouble> {
        match self {
            Route::Tunnel(j) => match j.way() {
                Way::Ended(why) => Some(why),
                _ => None,
            },
            Route::Address(_) => None,
        }
    }
}

struct Try {
    route: Route,
    link: Option<WsLink>,
    /// Whose world it is, as proven.
    name: String,
}

struct Away {
    route: Route,
    link: WsLink,
    name: String,
    /// When the connection was lost. (By the clock, not by frames: those count for less when they are slow.)
    lost: Option<Instant>,
    again_in: f32,
}

enum Place {
    Own(Own),
    Away(Away),
}

pub struct Session {
    content: Arc<Content>,
    place: Place,
    joining: Option<Try>,
    hosting: Option<Hosting>,
    tunnels: Tunnels,
    /// Proofs that a seat is ours, by the name of the host. Only ever told to that host, and not
    /// kept beyond this run of the game: another day it is another host.
    tokens: HashMap<String, Token>,
    seed: u64,
    pub mirror: Mirror,
    notices: Vec<Notice>,
    /// Being recorded.
    pub tape: Option<Tape>,
}

impl Session {
    /// A new world for this hero alone.
    pub fn alone(content: Arc<Content>, seed: u64, hero: &Hero) -> Self {
        let world = World::new(content.clone(), seed);
        Self {
            place: Place::Own(settle(world, hero)),
            content,
            joining: None,
            hosting: None,
            tunnels: Tunnels::default(),
            tokens: HashMap::new(),
            seed,
            mirror: Mirror::default(),
            notices: Vec::new(),
            tape: None,
        }
    }

    /// Not a world, but what one once said, step by step.
    pub fn replay(
        content: Arc<Content>,
        said: std::collections::VecDeque<Vec<ServerMsg>>,
        hero: &Hero,
    ) -> Self {
        let mut s = Self::alone(content, 1, hero);
        s.place = Place::Own(Own::tape(said));
        s
    }

    /// Whether the world is ours: by how we got here, never by its address. A world behind
    /// 127.0.0.1 can be anybody's.
    pub fn is_own(&self) -> bool {
        matches!(self.place, Place::Own(_))
    }

    pub fn state(&self) -> State {
        match &self.place {
            Place::Own(o) if o.is_open() => State::Hosting,
            Place::Own(_) => State::Alone,
            Place::Away(a) if a.lost.is_some() => State::Reconnecting,
            Place::Away(a) => match &a.route {
                Route::Tunnel(j) => match j.way() {
                    Way::Up { direct, ping } => State::Away {
                        direct: Some(direct),
                        ping,
                    },
                    _ => State::Away {
                        direct: None,
                        ping: None,
                    },
                },
                Route::Address(_) => State::Away {
                    direct: None,
                    ping: None,
                },
            },
        }
    }

    // ---- Inviting ------------------------------------------------------------------------------

    /// Lets friends into the world we are in, which goes on as it is. `seats`: players with us.
    /// Returns at once; [`Self::hosting`] has the code as soon as there is one. An error in
    /// a friend's world: leave it first.
    pub fn host(&mut self, server: &str, seats: usize, hide: bool) -> Result<(), Trouble> {
        if self.hosting.is_some() {
            return Ok(());
        }
        let Place::Own(own) = &mut self.place else {
            return Err(Trouble(
                "You are in a friend's world. Leave it first.".into(),
            ));
        };
        let door = self.tunnels.entrance(server)?;
        let addr = own.open(door, seats).map_err(Trouble)?;
        match self
            .tunnels
            .host(server, addr, seats.saturating_sub(1), hide)
        {
            Ok(h) => self.hosting = Some(h),
            Err(e) => {
                own.close();
                return Err(e);
            }
        }
        self.joining = None;
        Ok(())
    }

    /// Lets in whoever can reach this entrance, without a tunnel: for a game in the same house, and
    /// for tests. [`Self::stop_hosting`] ends it.
    pub fn open(&mut self, door: Entrance, seats: usize) -> Result<SocketAddr, Trouble> {
        match &mut self.place {
            Place::Own(own) => own.open(door, seats).map_err(Trouble),
            Place::Away(_) => Err(Trouble(
                "You are in a friend's world. Leave it first.".into(),
            )),
        }
    }

    pub fn hosting(&self) -> Option<HostView> {
        let (Some(h), Place::Own(own)) = (&self.hosting, &self.place) else {
            return None;
        };
        let guest = |v: knell_server::Visitor| {
            let (direct, ping) = h.way(v.from).unwrap_or((false, None));
            (v.id, direct, ping)
        };
        Some(HostView {
            line: h.line(),
            code: h.code(),
            guests: own.visitors().into_iter().map(guest).collect(),
        })
    }

    /// Goes on alone; the guests hear a goodbye.
    pub fn stop_hosting(&mut self) {
        // (First the goodbye, then the way it takes.)
        if let Place::Own(own) = &mut self.place {
            own.close();
        }
        if let Some(h) = self.hosting.take() {
            // The last words need a moment.
            let later = std::thread::Builder::new().name("knell-bye".into());
            later
                .spawn(move || {
                    std::thread::sleep(Duration::from_millis(400));
                    drop(h);
                })
                .ok();
        }
    }

    /// Removes a guest for good. An error: the code could not be changed, so they can come back.
    pub fn kick(&mut self, who: PlayerId) -> Result<(), Trouble> {
        let Place::Own(own) = &self.place else {
            return Ok(());
        };
        let visitor = own.visitors().into_iter().find(|v| v.id == who);
        own.kick(who);
        match (visitor, &self.hosting) {
            (Some(v), Some(h)) => h.ban(v.from),
            _ => Ok(()),
        }
    }

    pub fn new_code(&self) -> Result<(), Trouble> {
        self.hosting.as_ref().map_or(Ok(()), Hosting::new_code)
    }

    // ---- Joining -------------------------------------------------------------------------------

    /// Goes to the friend with this code. An error at once if it can't be one; the rest comes as
    /// a [`Notice`]. One plays on until the way there stands.
    pub fn join_code(&mut self, server: &str, code: &str, hide: bool) -> Result<(), Trouble> {
        let joining = self.tunnels.join(server, code, hide)?;
        self.set_out(Route::Tunnel(joining));
        Ok(())
    }

    /// Goes to a server with an address, such as `ws://10.0.0.7:7717` or `wss://play.example.net`.
    pub fn join_address(&mut self, typed: &str) {
        let t = typed.trim();
        let url = if t.contains("://") {
            t.to_owned()
        } else {
            format!("ws://{t}")
        };
        self.set_out(Route::Address(url));
    }

    fn set_out(&mut self, route: Route) {
        self.joining = Some(Try {
            route,
            link: None,
            name: String::new(),
        });
    }

    pub fn is_joining(&self) -> bool {
        self.joining.is_some()
    }

    pub fn cancel_joining(&mut self) {
        self.joining = None;
    }

    /// Leaves a friend's world: ours goes on from this place.
    pub fn leave(&mut self, hero: &mut Hero) {
        if !self.is_own() {
            self.go_on_alone(hero);
        }
    }

    // ---- Every frame ---------------------------------------------------------------------------

    /// One frame: the world, what it says, our character, what it does.
    pub fn update(&mut self, dt: f32, input: &Input, hero: &mut Hero) -> Vec<Show> {
        let mut show = Vec::new();
        // (After a long frame our own world does not make up for all of it, so we don't, either.
        // Other people's worlds have gone on.)
        let dt = if self.state() == State::Alone {
            dt.min(0.25)
        } else {
            dt
        };
        let messages = match &mut self.place {
            Place::Own(o) => o.poll(dt),
            Place::Away(a) => a.link.poll(dt),
        };
        if let Some(t) = &mut self.tape {
            t.push(input, messages.clone());
        }
        self.take(messages, hero, &mut show);
        self.mend(dt, hero, &mut show);
        self.try_to_join(hero, &mut show);
        self.mirror.step(&self.content, dt);
        for o in hero.step(dt.min(0.1), input, &mut self.mirror) {
            self.out(o, &mut show);
        }
        show.extend(self.notices.drain(..).map(Show::Notice));
        show
    }

    /// Begins the whole world anew at this tier, for everybody in it. Only in a world of our own,
    /// and only up to what `hero.save.tier` says is open. `false`: not here, or not yet.
    pub fn set_tier(&mut self, tier: u8, hero: &Hero) -> bool {
        let Place::Own(own) = &mut self.place else {
            return false;
        };
        let ok = tier <= hero.save.tier;
        if ok {
            own.set_tier(tier);
        }
        ok
    }

    /// Gentle, normal or hard, for our own world and whoever is in it. In somebody else's it is their choice.
    pub fn set_ease(&mut self, ease: u8) {
        if self.mirror.ease != ease
            && let Place::Own(own) = &mut self.place
        {
            own.set_ease(ease);
        }
    }

    /// For everything that is not decided by [`Hero`]: chat, pings, exits, travelling.
    pub fn say(&mut self, msg: ClientMsg) {
        match &mut self.place {
            Place::Own(o) => o.send(msg),
            Place::Away(a) => a.link.send(msg),
        }
    }

    fn out(&mut self, o: Out, show: &mut Vec<Show>) {
        match o {
            Out::Send(m) => self.say(m),
            o => show.push(Show::Own(o)),
        }
    }

    fn take(&mut self, all: Vec<ServerMsg>, hero: &mut Hero, show: &mut Vec<Show>) {
        for m in all {
            if let ServerMsg::Seat(token) = m {
                if let Place::Away(a) = &self.place {
                    self.tokens.insert(a.name.clone(), token);
                }
                continue;
            }
            self.mirror.take(&self.content, &m);
            for o in hero.take(&self.mirror, &m) {
                self.out(o, show);
            }
            if !matches!(m, ServerMsg::Snapshot(_)) {
                show.push(Show::World(m));
            }
        }
    }

    /// A new connection on this way, if it is ready for one.
    fn knock(&self, route: &Route, hero: &Hero) -> Option<(WsLink, String)> {
        let (url, name) = route.door()?;
        let mut hello = hero.hello();
        if let ClientMsg::Hello { token, .. } = &mut hello {
            *token = self.tokens.get(&name).copied();
        }
        Some((WsLink::connect(&url, hello), name))
    }

    fn try_to_join(&mut self, hero: &mut Hero, show: &mut Vec<Show>) {
        let Some(mut t) = self.joining.take() else {
            return;
        };
        if let Some(why) = t.route.ended() {
            return self.notices.push(Notice::CouldNotJoin(why));
        }
        let Some(link) = &mut t.link else {
            if let Some((link, name)) = self.knock(&t.route, hero) {
                (t.link, t.name) = (Some(link), name);
            }
            self.joining = Some(t);
            return;
        };
        match link.status() {
            Status::Connecting => self.joining = Some(t),
            Status::Over(why) => self.notices.push(Notice::CouldNotJoin(words(&why))),
            Status::Up => {
                // We are in: only now our own world ends.
                self.stop_hosting();
                let messages = link.poll(0.0);
                if let Some(link) = t.link {
                    let (route, name) = (t.route, t.name);
                    self.place = Place::Away(Away {
                        route,
                        link,
                        name,
                        lost: None,
                        again_in: 0.0,
                    });
                    self.notices.push(Notice::Joined);
                    self.take(messages, hero, show);
                }
            }
        }
    }

    /// Sees to a connection that is lost.
    fn mend(&mut self, dt: f32, hero: &mut Hero, show: &mut Vec<Show>) {
        let a = match &mut self.place {
            Place::Own(o) => {
                if o.status() != Status::Up {
                    self.go_on_alone(hero);
                }
                return;
            }
            Place::Away(a) => a,
        };
        match a.link.status() {
            Status::Up if a.lost.is_some() => {
                a.lost = None;
                self.notices.push(Notice::Reconnected);
                let messages = match &mut self.place {
                    Place::Away(a) => a.link.poll(0.0),
                    Place::Own(_) => Vec::new(),
                };
                self.take(messages, hero, show);
            }
            Status::Up => {}
            status => {
                let new = a.lost.is_none();
                let lost = a.lost.get_or_insert_with(Instant::now).elapsed();
                let lost = lost.as_secs_f32();
                a.again_in -= dt;
                // Is there any sense in trying again?
                let over = match &status {
                    Status::Over(why @ (Why::Bye(_) | Why::Rejected(_))) => Some(words(why)),
                    Status::Over(why) if lost > PATIENCE => Some(words(why)),
                    _ if lost > PATIENCE => Some(Trouble(
                        "The connection is lost: nobody answers any more.".into(),
                    )),
                    _ => None,
                };
                if let Some(why) = a.route.ended().or(over) {
                    self.notices.push(Notice::Alone(why));
                    return self.go_on_alone(hero);
                }
                if new {
                    self.notices.push(Notice::Reconnecting);
                }
                if matches!(status, Status::Over(_)) && a.again_in <= 0.0 {
                    a.again_in = RETRY;
                    if let Place::Away(a) = &self.place
                        && let Some((link, name)) = self.knock(&a.route, hero)
                        // (Still the same host, or it is another world.)
                        && name == a.name
                        && let Place::Away(a) = &mut self.place
                    {
                        a.link = link;
                    }
                }
            }
        }
    }

    /// Makes a world of our own from what we last knew.
    fn go_on_alone(&mut self, hero: &mut Hero) {
        let (at, snap) = self.mirror.last();
        self.seed = self.seed.wrapping_add(1);
        let area = self.mirror.area;
        let known = self.mirror.realm.clone();
        let realm = (self.mirror.tier, &known[..]);
        let mut world = World::go_on(self.content.clone(), self.seed, at, area, &snap, realm);
        world.open_ways(&hero.save.ways);
        // (Doors that the story has opened here stay open. Ours goes on from the next start.)
        world.keep_story(&self.mirror.story);
        world.keep_broken(self.mirror.broken);
        // (But what is done in it does not become ours for that.)
        hero.borrowed |= matches!(self.place, Place::Away(_));
        // At the same place, and also down if we were.
        let pos = hero.pos;
        let me = world.join(hero.save.sheet.clone(), true, None);
        let me = me.unwrap_or(PlayerId(0));
        world.stand(me, pos);
        if hero.downed {
            world.handle(me, ClientMsg::Downed);
        }
        self.place = Place::Own(Own::new(world, me));
        self.hosting = None;
    }

    /// At the end of the program: says goodbye to everybody. Takes no longer than `at_most`.
    pub fn quit(mut self, at_most: Duration) {
        let part = at_most / 4;
        self.joining = None;
        match &mut self.place {
            Place::Own(o) => {
                let open = o.is_open();
                o.close();
                if open {
                    std::thread::sleep(part);
                }
            }
            Place::Away(a) => {
                a.link.send(ClientMsg::Leave);
                std::thread::sleep(part);
            }
        }
        self.hosting = None;
        self.tunnels.shut_down(at_most - part);
    }
}

/// The first player in a world of our own.
fn settle(mut world: World, hero: &Hero) -> Own {
    world.begin(&hero.save);
    // (There is room in an empty world.)
    let me = world
        .join(hero.save.sheet.clone(), true, None)
        .unwrap_or(PlayerId(0));
    Own::new(world, me)
}

/// For the player.
fn words(why: &Why) -> Trouble {
    Trouble(match why {
        Why::Rejected(Reject::Version { server }) => {
            if *server > knell_protocol::PROTOCOL_VERSION {
                "This world has a newer version of the game. Please update yours.".into()
            } else {
                "This world has an older version of the game and has to be updated.".into()
            }
        }
        Why::Rejected(Reject::Content) => "This world has other game data than yours.".into(),
        Why::Rejected(Reject::Full) => "This world is full.".into(),
        Why::Rejected(Reject::Closed) => "This world is closed.".into(),
        Why::Bye(Bye::Closing) => "The host has closed the world.".into(),
        Why::Bye(Bye::Kicked) => "The host has removed you from the world.".into(),
        Why::Bye(Bye::Replaced) => "You have joined this world from elsewhere.".into(),
        Why::Lost(what) => format!("The connection is lost: {what}."),
    })
}
