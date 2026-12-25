//! A world behind a WebSocket, on a thread of its own.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use knell_protocol::{Bye, ClientMsg, MAX_SERVER_BYTES, ServerMsg, decode, encode};
use knell_server::Outbox;
use tokio::time::{Instant, timeout, timeout_at};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use crate::net::link::{Link, Status, Why};

const CONNECT: Duration = Duration::from_secs(10);
/// The world tells something 15 times a second. Nothing for so long: it is gone.
const SILENCE: Duration = Duration::from_secs(3);
/// Shows the server that we are there, also while the game stands still.
const BEAT: Duration = Duration::from_secs(2);
/// For the goodbye.
const LEAVE: Duration = Duration::from_millis(400);

struct Shared {
    out: Outbox<ClientMsg>,
    inbox: Outbox<ServerMsg>,
    status: Mutex<Status>,
}

/// Dropped, it says goodbye in the background.
pub struct WsLink(Arc<Shared>);

impl WsLink {
    /// Connects and says `hello`. The address is not repeated in any message.
    pub fn connect(url: &str, hello: ClientMsg) -> Self {
        let shared = Arc::new(Shared {
            out: Outbox::new(),
            inbox: Outbox::new(),
            status: Mutex::new(Status::Connecting),
        });
        let (mine, url) = (shared.clone(), url.to_owned());
        let run = move || {
            knell_server::sigpipe::block();
            let rt = tokio::runtime::Builder::new_current_thread()
                .on_thread_start(knell_server::sigpipe::block)
                .enable_all()
                .build();
            let why = match rt {
                Ok(rt) => {
                    let why = rt.block_on(run(&url, hello, &mine));
                    // (A name that is still being looked up is not waited for.)
                    rt.shutdown_background();
                    why
                }
                Err(e) => Why::Lost(e.to_string()),
            };
            mine.set(Status::Over(why));
        };
        let thread = std::thread::Builder::new()
            .name("knell-net".into())
            .spawn(run);
        if let Err(e) = thread {
            shared.set(Status::Over(Why::Lost(e.to_string())));
        }
        Self(shared)
    }
}

impl Shared {
    fn set(&self, s: Status) {
        *self.status.lock().unwrap_or_else(PoisonError::into_inner) = s;
    }
}

impl Link for WsLink {
    fn send(&mut self, msg: ClientMsg) {
        if msg.is_state() {
            self.0.out.snapshot(msg);
        } else {
            self.0.out.event(msg);
        }
    }

    fn poll(&mut self, _dt: f32) -> Vec<ServerMsg> {
        self.0.inbox.take().unwrap_or_default()
    }

    fn status(&self) -> Status {
        self.0
            .status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Drop for WsLink {
    fn drop(&mut self) {
        self.0.out.forget_snapshot();
        self.0.out.event(ClientMsg::Leave);
        self.0.out.close();
    }
}

/// What went wrong, without the address that some errors contain.
fn lost(what: &str) -> Why {
    Why::Lost(what.into())
}

/// (`ring` is what Lilypad uses, too: no second provider in the game.)
#[allow(deprecated)]
fn use_ring() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
}

async fn run(url: &str, hello: ClientMsg, s: &Shared) -> Why {
    let tls = url.starts_with("wss://");
    if tls {
        use_ring();
    }
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_SERVER_BYTES))
        .max_frame_size(Some(MAX_SERVER_BYTES));
    let until = Instant::now() + CONNECT;
    let connect = tokio_tungstenite::connect_async_with_config(url, Some(config), true);
    let gone = async {
        // Dropped meanwhile: never knock at that server.
        while !s.out.is_closed() {
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
    };
    let mut ws = tokio::select! {
        r = timeout_at(until, connect) => match r {
            Ok(Ok((ws, _))) => ws,
            Ok(Err(_)) => return lost("nobody answers there"),
            Err(_) => return lost("no answer in time"),
        },
        () = gone => return lost("left"),
    };
    let Ok(hello) = encode(&hello) else {
        return lost("no hello");
    };
    if ws.send(Message::Binary(hello.into())).await.is_err() {
        return lost("the connection broke off");
    }
    let (mut sink, mut source) = ws.split();
    let write = async {
        let mut beat = tokio::time::interval(BEAT);
        loop {
            let all = tokio::select! {
                all = s.out.next() => all,
                _ = beat.tick() => {
                    if sink.send(Message::Ping(Vec::new().into())).await.is_err() {
                        return;
                    }
                    continue;
                }
            };
            let Some(all) = all else { return };
            let leaves = all.contains(&ClientMsg::Leave);
            for m in all {
                let Ok(b) = encode(&m) else { continue };
                if sink.feed(Message::Binary(b.into())).await.is_err() {
                    return;
                }
            }
            if sink.flush().await.is_err() || leaves {
                sink.close().await.ok();
                return;
            }
        }
    };
    let read = async {
        let mut up = false;
        loop {
            let wait = if up {
                SILENCE
            } else {
                until.duration_since(Instant::now())
            };
            let b = match timeout(wait, source.next()).await {
                Ok(Some(Ok(Message::Binary(b)))) => b,
                Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => continue,
                Ok(_) => return lost("the connection broke off"),
                Err(_) => return lost("nothing is heard any more"),
            };
            let Ok(msg) = decode::<ServerMsg>(&b, MAX_SERVER_BYTES) else {
                return lost("something came that is no message");
            };
            match msg {
                ServerMsg::Rejected(r) => return Why::Rejected(r),
                ServerMsg::Bye(b) => return Why::Bye(b),
                ServerMsg::Snapshot(_) => s.inbox.snapshot(msg),
                msg => {
                    if matches!(msg, ServerMsg::Welcome { .. }) {
                        up = true;
                        s.set(Status::Up);
                    }
                    if matches!(msg, ServerMsg::Enter { .. } | ServerMsg::Wake { .. }) {
                        s.inbox.forget_snapshot();
                    }
                    if !s.inbox.event(msg) {
                        // (The game has not looked for many minutes.)
                        return Why::Bye(Bye::Closing);
                    }
                }
            }
        }
    };
    tokio::select! {
        why = read => why,
        () = async {
            write.await;
            // (What the server says at the end may still be on its way.)
            tokio::time::sleep(LEAVE).await;
        } => lost("the connection broke off"),
    }
}
