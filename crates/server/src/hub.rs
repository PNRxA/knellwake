//! The world on a thread of its own, and everybody around it.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc as std_mpsc};
use std::time::{Duration, Instant};

use knell_protocol::{
    Bye, ClientMsg, Gone, MAX_PLAYERS, PlayerId, Reject, ServerMsg, Sheet, Token, encode,
};
use knell_sim::{Recipient, Seat, TICKS, World};
use tokio::sync::{mpsc, oneshot, watch};

/// Microseconds the world has still to go, while the client writes a film far slower than the clock (scripts/video.sh); it counts
/// them up itself. Below zero, as always otherwise: the world goes by the clock.
pub static FILMED: AtomicI64 = AtomicI64::new(-1);

use crate::conn::{Lobby, Post, Sitting, accept};
use crate::entrance::Entrance;
use crate::limits::Door;
use crate::outbox::Outbox;

/// A lost player can come back to the same place for so long.
const KEPT: Duration = Duration::from_secs(600);

pub enum Cmd {
    Join {
        sheet: Sheet,
        token: Option<Token>,
        from: SocketAddr,
        post: Arc<Post>,
        reply: oneshot::Sender<Result<Sitting, Reject>>,
    },
    Msg {
        seat: Sitting,
        msg: ClientMsg,
    },
    Gone {
        seat: Sitting,
        left: bool,
    },
}

/// What only whoever has the [`Hub`] can say. None of it can come over a connection.
enum Order {
    Local(ClientMsg),
    Kick(PlayerId),
    Seats(usize),
    Tier(u8),
    Ease(u8),
    Stop(std_mpsc::Sender<World>),
}

/// Takes one line for the console.
pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

#[derive(Clone)]
pub struct Options {
    /// Players at once, the local one included.
    pub seats: usize,
    /// A server without a local player: when it has been empty for so long, the world begins anew.
    pub renew: Option<Duration>,
    /// For the console. Never gets codes, addresses or names.
    pub log: Option<Log>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            seats: 4,
            renew: None,
            log: None,
        }
    }
}

/// Somebody who is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visitor {
    pub id: PlayerId,
    /// The connection's own address, for asking the tunnel whose it is. Not to be shown.
    pub from: SocketAddr,
}

/// A world that others can join. Dropped, it stops; [`Self::stop`] gives the world back.
pub struct Hub {
    orders: mpsc::UnboundedSender<Order>,
    local: Arc<Outbox<ServerMsg>>,
    visitors: Arc<Mutex<Vec<Visitor>>>,
    addrs: Vec<SocketAddr>,
    thread: std::thread::JoinHandle<()>,
}

impl Hub {
    /// Takes over a world that is running (or a new one). `local`: the seat in it of the player at
    /// this computer, who goes on through [`Self::send`] and [`Self::poll`] and notices nothing.
    ///
    /// On an error the world is lost only if no thread could be started at all.
    pub fn start(
        world: World,
        local: Option<PlayerId>,
        entrances: Vec<Entrance>,
        options: Options,
    ) -> Result<Hub, (std::io::Error, Option<Box<World>>)> {
        let prepared = (|| {
            for e in &entrances {
                e.listener.set_nonblocking(true)?;
            }
            let addrs: std::io::Result<Vec<_>> = entrances.iter().map(Entrance::addr).collect();
            let rt = tokio::runtime::Builder::new_current_thread()
                .on_thread_start(crate::sigpipe::block)
                .enable_all()
                .build()?;
            Ok((addrs?, rt))
        })();
        let (addrs, rt) = match prepared {
            Ok(p) => p,
            Err(e) => return Err((e, Some(Box::new(world)))),
        };
        let (orders, ordered) = mpsc::unbounded_channel();
        let out = Arc::new(Outbox::endless());
        let visitors = Arc::new(Mutex::new(Vec::new()));
        let state = Office {
            world,
            local,
            out: out.clone(),
            seats: Default::default(),
            lost: HashMap::new(),
            limit: options.seats.clamp(1, MAX_PLAYERS),
            number: 0,
            visitors: visitors.clone(),
            empty_since: Instant::now(),
            options,
        };
        let run = move || {
            crate::sigpipe::block();
            rt.block_on(state.run(entrances, ordered));
            rt.shutdown_timeout(Duration::from_millis(200));
        };
        let thread = std::thread::Builder::new()
            .name("knell-hub".into())
            .spawn(run);
        let thread = thread.map_err(|e| (e, None))?;
        Ok(Hub {
            orders,
            local: out,
            visitors,
            addrs,
            thread,
        })
    }

    /// Where the entrances listen, in the order they were given.
    pub fn addrs(&self) -> &[SocketAddr] {
        &self.addrs
    }

    /// From the player at this computer.
    pub fn send(&self, msg: ClientMsg) {
        self.orders.send(Order::Local(msg)).ok();
    }

    /// For the player at this computer: everything since the last time.
    pub fn poll(&self) -> Vec<ServerMsg> {
        self.local.take().unwrap_or_default()
    }

    /// Everybody who is connected (not the local player).
    pub fn visitors(&self) -> Vec<Visitor> {
        self.visitors
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Ends their connection and forgets their seat.
    pub fn kick(&self, who: PlayerId) {
        self.orders.send(Order::Kick(who)).ok();
    }

    /// How many can play, the local player included. Who is in stays in.
    pub fn set_seats(&self, seats: usize) {
        self.orders.send(Order::Seats(seats)).ok();
    }

    /// Begins the world anew at this tier (`World::set_tier`).
    pub fn set_tier(&self, tier: u8) {
        self.orders.send(Order::Tier(tier)).ok();
    }

    /// Gentle, normal or hard (`World::set_ease`).
    pub fn set_ease(&self, ease: u8) {
        self.orders.send(Order::Ease(ease)).ok();
    }

    /// Whether it still works. If not, the world is gone: go on with `World::go_on`.
    pub fn runs(&self) -> bool {
        !self.thread.is_finished()
    }

    /// Says goodbye to everybody and gives the world back, without the guests, and what the local
    /// player has not polled yet. Waits a few milliseconds; the goodbyes are sent in the
    /// background. `None`: the hub had failed, and the world is gone.
    pub fn stop(self) -> (Option<World>, Vec<ServerMsg>) {
        let (give, given) = std_mpsc::channel();
        self.orders.send(Order::Stop(give)).ok();
        let world = given.recv_timeout(Duration::from_secs(2)).ok();
        (world, self.poll())
    }
}

struct Taken {
    number: u64,
    token: Token,
    from: SocketAddr,
    post: Arc<Post>,
}

/// Who knows everything: the only one who touches the world.
struct Office {
    world: World,
    local: Option<PlayerId>,
    out: Arc<Outbox<ServerMsg>>,
    seats: [Option<Taken>; MAX_PLAYERS],
    lost: HashMap<Token, (Seat, Instant)>,
    limit: usize,
    number: u64,
    visitors: Arc<Mutex<Vec<Visitor>>>,
    empty_since: Instant,
    options: Options,
}

impl Office {
    async fn run(mut self, entrances: Vec<Entrance>, mut orders: mpsc::UnboundedReceiver<Order>) {
        let (hub, mut cmds) = mpsc::channel(256);
        let (stop, stopped) = watch::channel(false);
        let mut doors = tokio::task::JoinSet::new();
        for e in entrances {
            let Ok(listener) = tokio::net::TcpListener::from_std(e.listener) else {
                continue;
            };
            let lobby = Lobby {
                who: e.who,
                proxy: e.proxy,
                own: e.own,
                door: Door::default(),
                hub: hub.clone(),
                content: self.world.content().hash,
            };
            doors.spawn(accept(listener, lobby, stopped.clone()));
        }
        drop(hub);
        let filmed = FILMED.load(Ordering::Relaxed) >= 0;
        let every = if filmed { 1000 } else { TICKS };
        let mut tick = tokio::time::interval(Duration::from_secs(1) / every);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut last = Instant::now();
        // What it said before we came is the local player's.
        self.deliver();
        let back = loop {
            tokio::select! {
                // (The clock first: whoever sends much does not stop it.)
                biased;
                _ = tick.tick() => {
                    let now = Instant::now();
                    let mut passed = now.duration_since(last).as_secs_f32();
                    if filmed {
                        passed = FILMED.swap(0, Ordering::Relaxed) as f32 / 1e6;
                    }
                    if !filmed || passed > 0.0 {
                        self.world.step(passed);
                    }
                    last = now;
                    self.renew(now);
                }
                order = orders.recv() => match order {
                    Some(Order::Local(msg)) => {
                        if let Some(me) = self.local {
                            self.world.handle(me, msg);
                        }
                    }
                    Some(Order::Kick(id)) => self.remove(id, Gone::Kicked, Some(Bye::Kicked)),
                    Some(Order::Tier(t)) => self.world.set_tier(t),
                    Some(Order::Ease(e)) => self.world.set_ease(e),
                    Some(Order::Seats(n)) => self.limit = n.clamp(1, MAX_PLAYERS),
                    Some(Order::Stop(back)) => break Some(back),
                    // The hub was dropped.
                    None => break None,
                },
                Some(cmd) = cmds.recv() => self.obey(cmd),
            }
            self.deliver();
        };
        for id in (0..MAX_PLAYERS as u8).map(PlayerId) {
            self.remove(id, Gone::Left, Some(Bye::Closing));
        }
        self.deliver();
        if let Some(back) = back {
            back.send(self.world).ok();
        }
        // Everybody at the doors hears it, too.
        stop.send(true).ok();
        drop(cmds);
        while doors.join_next().await.is_some() {}
    }

    fn log(&self, what: &str) {
        if let Some(log) = &self.options.log {
            log(what);
        }
    }

    fn obey(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Join {
                sheet,
                token,
                from,
                post,
                reply,
            } => {
                let r = self.join(sheet, token, from, post);
                if let Err(Ok(seat)) = reply.send(r) {
                    // They are gone already.
                    self.obey(Cmd::Gone { seat, left: false });
                }
            }
            Cmd::Msg { seat, msg } => {
                if self.sits(seat) {
                    self.world.handle(seat.id, msg);
                }
            }
            Cmd::Gone { seat, left } => {
                if self.sits(seat) {
                    let why = if left { Gone::Left } else { Gone::Lost };
                    self.remove(seat.id, why, None);
                }
            }
        }
    }

    fn sits(&self, s: Sitting) -> bool {
        let taken = self.seats.get(usize::from(s.id.0)).and_then(Option::as_ref);
        taken.is_some_and(|t| t.number == s.number)
    }

    fn join(
        &mut self,
        sheet: Sheet,
        token: Option<Token>,
        from: SocketAddr,
        post: Arc<Post>,
    ) -> Result<Sitting, Reject> {
        // Their old connection may not have noticed yet that it is dead.
        let old = self
            .seats
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| Some(s.token) == token));
        if let Some(i) = old {
            self.remove(PlayerId(i as u8), Gone::Lost, Some(Bye::Replaced));
        }
        self.lost.retain(|_, l| l.1.elapsed() < KEPT);
        if self.world.players().count() >= self.limit {
            return Err(Reject::Full);
        }
        let back = token.and_then(|t| self.lost.remove(&t)).map(|l| l.0);
        let mut new = [0; 16];
        getrandom::fill(&mut new).map_err(|_| Reject::Closed)?;
        // First what they need to come back, then the world.
        send(&post, &ServerMsg::Seat(Token(new)));
        // (`false`: whoever comes over a connection is never the host.)
        let id = self.world.join(sheet, false, back)?;
        self.number += 1;
        let number = self.number;
        self.seats[usize::from(id.0)] = Some(Taken {
            number,
            token: Token(new),
            from,
            post,
        });
        self.count();
        self.log("somebody has joined");
        Ok(Sitting { id, number })
    }

    fn remove(&mut self, id: PlayerId, why: Gone, bye: Option<Bye>) {
        let Some(t) = self.seats.get_mut(usize::from(id.0)).and_then(Option::take) else {
            return;
        };
        if let Some(bye) = bye {
            send(&t.post, &ServerMsg::Bye(bye));
        }
        t.post.close();
        if let Some(seat) = self.world.leave(id, why)
            && why == Gone::Lost
        {
            self.lost.insert(t.token, (seat, Instant::now()));
        }
        self.empty_since = Instant::now();
        self.count();
        self.log(match why {
            Gone::Left => "somebody has left",
            Gone::Lost => "somebody has lost the connection",
            Gone::Kicked => "somebody was removed",
        });
    }

    fn count(&self) {
        let all = self.seats.iter().enumerate().filter_map(|(i, s)| {
            Some(Visitor {
                id: PlayerId(i as u8),
                from: s.as_ref()?.from,
            })
        });
        *self.visitors.lock().unwrap_or_else(PoisonError::into_inner) = all.collect();
    }

    /// Hands out what the world says.
    fn deliver(&mut self) {
        for (to, msg) in self.world.drain() {
            if let Some(me) = self.local.filter(|me| to.includes(*me)) {
                give(&self.out, &msg, msg.clone());
                if to == Recipient::one(me) {
                    continue;
                }
            }
            let guests = self.seats.iter().enumerate();
            let guests = guests.filter(|(i, _)| to.includes(PlayerId(*i as u8)));
            let mut guests = guests.filter_map(|(_, s)| s.as_ref()).peekable();
            if guests.peek().is_none() {
                continue;
            }
            let Ok(bytes) = encode(&msg) else { continue };
            let bytes = tokio_tungstenite::tungstenite::Bytes::from(bytes);
            for g in guests {
                give(&g.post, &msg, bytes.clone());
            }
        }
    }

    fn renew(&mut self, now: Instant) {
        let Some(after) = self.options.renew else {
            return;
        };
        if self.world.players().next().is_some() {
            self.empty_since = now;
        } else if now.duration_since(self.empty_since) > after {
            let mut seed = [0; 8];
            getrandom::fill(&mut seed).ok();
            let (tier, ease) = (self.world.tier(), self.world.ease());
            self.world = World::new(self.world.content().clone(), u64::from_le_bytes(seed));
            self.world.set_tier(tier);
            self.world.set_ease(ease);
            self.lost.clear();
            self.empty_since = now;
            self.log("the world begins anew");
        }
    }
}

fn give<T>(to: &Outbox<T>, msg: &ServerMsg, form: T) {
    match msg {
        ServerMsg::Snapshot(_) => to.snapshot(form),
        ServerMsg::Enter { .. } | ServerMsg::Wake { .. } => {
            to.forget_snapshot();
            to.event(form);
        }
        // (Cut off if that is one too many: the connection ends when it sees its post closed.)
        _ => {
            to.event(form);
        }
    }
}

fn send(to: &Post, msg: &ServerMsg) {
    if let Ok(b) = encode(msg) {
        to.event(b.into());
    }
}
