//! One connection, from the knock to the goodbye.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Instant;

use futures_util::{SinkExt, StreamExt};
use knell_protocol::{
    ClientMsg, MAX_CLIENT_BYTES, PROTOCOL_VERSION, Reject, ServerMsg, decode, encode, hello_version,
};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::timeout;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::{Bytes, Message, http::StatusCode};

use crate::entrance::{Who, forwarded};
use crate::hub::Cmd;
use crate::limits::{self, Bucket, Door, Place};
use crate::outbox::Outbox;

pub type Post = Outbox<Bytes>;

/// What all connections of one entrance share.
#[derive(Clone)]
pub struct Lobby {
    pub who: Who,
    pub proxy: bool,
    pub own: bool,
    pub door: Door,
    pub hub: mpsc::Sender<Cmd>,
    pub content: u32,
}

/// Lets people in until the hub stops.
pub async fn accept(listener: TcpListener, lobby: Lobby, mut stop: watch::Receiver<bool>) {
    let mut tasks = tokio::task::JoinSet::new();
    loop {
        let accepted = tokio::select! {
            _ = stop.wait_for(|s| *s) => break,
            Some(_) = tasks.join_next(), if !tasks.is_empty() => continue,
            accepted = listener.accept() => accepted,
        };
        let Ok((stream, from)) = accepted else {
            // (Out of file descriptors: every try would fail at once.)
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            continue;
        };
        // From here on nobody looks at `from` for anything but asking whose connection it is.
        let ip = (lobby.who)(from).to_canonical();
        // (Behind a proxy all come from its address: who it is, is only known after the header.)
        let each = !lobby.proxy && !(lobby.own && ip.is_loopback());
        if let Some(place) = lobby.door.enter(ip, each, Instant::now()) {
            tasks.spawn(connection(stream, from, lobby.clone(), place));
        }
    }
    drop(listener);
    // The goodbyes go out.
    let all = async { while tasks.join_next().await.is_some() {} };
    timeout(std::time::Duration::from_secs(1), all).await.ok();
}

async fn connection(stream: TcpStream, from: SocketAddr, lobby: Lobby, place: Place) {
    stream.set_nodelay(true).ok();
    let hello = async {
        let (mut ws, second) = upgrade(stream, &lobby).await?;
        let first = loop {
            match ws.next().await? {
                Ok(Message::Binary(b)) => break b,
                Ok(Message::Ping(_) | Message::Pong(_)) => {}
                _ => return None,
            }
        };
        Some((ws, first, second))
    };
    let Ok(Some((mut ws, first, _second))) = timeout(limits::HELLO, hello).await else {
        return;
    };
    let _place = place;
    let post = Arc::new(Post::new());
    let seat = match greet(&first, from, &lobby, &post).await {
        Ok(seat) => seat,
        Err(why) => {
            if let Ok(b) = encode(&ServerMsg::Rejected(why)) {
                let bye = async {
                    ws.send(Message::Binary(b.into())).await.ok();
                    ws.close(None).await.ok();
                    // (Until the other side has closed, or the last word could be lost.)
                    while let Some(Ok(_)) = ws.next().await {}
                };
                timeout(limits::HELLO, bye).await.ok();
            }
            return;
        }
    };
    let left = play(&mut ws, seat, &lobby, &post).await;
    post.close();
    lobby.hub.send(Cmd::Gone { seat, left }).await.ok();
    timeout(std::time::Duration::from_millis(500), ws.close(None))
        .await
        .ok();
}

/// The WebSocket handshake. Also returns the place taken for the address the proxy names.
async fn upgrade(
    stream: TcpStream,
    lobby: &Lobby,
) -> Option<(WebSocketStream<TcpStream>, Option<Place>)> {
    let mut said: Option<IpAddr> = None;
    let proxy = lobby.proxy;
    #[allow(clippy::result_large_err)]
    let look = |r: &Request, ok: Response| -> Result<Response, ErrorResponse> {
        // A browser says where a page is from; the game does not. No page may talk to a server on
        // the computer of whoever looks at it.
        if r.headers().contains_key("origin") {
            let mut no = ErrorResponse::new(None);
            *no.status_mut() = StatusCode::FORBIDDEN;
            return Err(no);
        }
        if proxy {
            let all = r.headers().get_all("x-forwarded-for");
            said = all
                .iter()
                .next_back()
                .and_then(|h| forwarded(h.to_str().ok()?));
        }
        Ok(ok)
    };
    let config = WebSocketConfig::default()
        .read_buffer_size(8 * 1024)
        .max_message_size(Some(MAX_CLIENT_BYTES))
        .max_frame_size(Some(MAX_CLIENT_BYTES));
    let ws = tokio_tungstenite::accept_hdr_async_with_config(stream, look, Some(config))
        .await
        .ok()?;
    if !proxy {
        return Some((ws, None));
    }
    let ip = said?;
    let place = lobby.door.enter(ip, true, Instant::now())?;
    Some((ws, Some(place)))
}

/// Which seat, and the how-manieth to sit there: messages of an old connection count no more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sitting {
    pub id: knell_protocol::PlayerId,
    pub number: u64,
}

async fn greet(
    first: &[u8],
    from: SocketAddr,
    lobby: &Lobby,
    post: &Arc<Post>,
) -> Result<Sitting, Reject> {
    let ours = Reject::Version {
        server: PROTOCOL_VERSION,
    };
    if hello_version(first) != Some(PROTOCOL_VERSION) {
        return Err(ours);
    }
    let Ok(ClientMsg::Hello {
        content,
        sheet,
        token,
        ..
    }) = decode(first, MAX_CLIENT_BYTES)
    else {
        return Err(ours);
    };
    if content != lobby.content {
        return Err(Reject::Content);
    }
    let (reply, answer) = oneshot::channel();
    let join = Cmd::Join {
        sheet,
        token,
        from,
        post: post.clone(),
        reply,
    };
    lobby.hub.send(join).await.map_err(|_| Reject::Closed)?;
    answer.await.unwrap_or(Err(Reject::Closed))
}

/// Passes messages in both directions until one side has had enough. `true`: they said goodbye.
async fn play(
    ws: &mut WebSocketStream<TcpStream>,
    seat: Sitting,
    lobby: &Lobby,
    post: &Post,
) -> bool {
    let (mut sink, mut source) = ws.split();
    let write = async {
        // Several waiting messages go out as one packet.
        while let Some(all) = post.next().await {
            let send = async {
                for b in all {
                    sink.feed(Message::Binary(b)).await?;
                }
                sink.flush().await
            };
            if !matches!(timeout(limits::WRITE, send).await, Ok(Ok(()))) {
                return;
            }
        }
    };
    let read = async {
        let now = Instant::now();
        let mut pace = Bucket::new(limits::MESSAGES, now);
        let mut talk = Bucket::new(limits::TALK, now);
        loop {
            let b = match timeout(limits::SILENCE, source.next()).await {
                Ok(Some(Ok(Message::Binary(b)))) => b,
                // (They count, too: nobody floods us with pings.)
                Ok(Some(Ok(Message::Ping(_) | Message::Pong(_)))) => {
                    tokio::time::sleep(pace.take(Instant::now())).await;
                    continue;
                }
                _ => return false,
            };
            let Ok(msg) = decode::<ClientMsg>(&b, MAX_CLIENT_BYTES) else {
                return false;
            };
            match msg {
                ClientMsg::Leave => return true,
                ClientMsg::Hello { .. } => return false,
                ClientMsg::Chat(_) | ClientMsg::Ping { .. } | ClientMsg::Sheet(_)
                    if !talk.try_take(Instant::now()) => {}
                msg => {
                    if lobby.hub.send(Cmd::Msg { seat, msg }).await.is_err() {
                        // The hub has stopped. What it said last must still go out: `write` ends
                        // when it has.
                        std::future::pending::<()>().await;
                    }
                }
            }
            tokio::time::sleep(pace.take(Instant::now())).await;
        }
    };
    tokio::select! {
        () = write => false,
        left = read => left,
    }
}
