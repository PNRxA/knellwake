//! What strangers can do at the entrances: raw WebSockets against a running hub.

use std::net::{IpAddr, SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use knell_protocol::*;
use knell_server::{Entrance, Hub, Options, limits};
use knell_sim::{Content, World};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::{Message, client::IntoClientRequest};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

fn world() -> World {
    World::new(Content::game().unwrap(), 1)
}

fn sheet() -> Sheet {
    Sheet {
        name: Text::new("Bob"),
        ..Default::default()
    }
}

fn hello(token: Option<Token>) -> ClientMsg {
    let content = Content::game().unwrap().hash;
    ClientMsg::Hello {
        version: PROTOCOL_VERSION,
        content,
        sheet: sheet(),
        token,
    }
}

/// Every guest the same one, as if from elsewhere.
fn guests() -> Entrance {
    Entrance::guests(Arc::new(|_| [203, 0, 113, 7].into())).unwrap()
}

async fn open(to: SocketAddr, headers: &[(&'static str, &str)]) -> Option<Ws> {
    let mut r = format!("ws://{to}").into_client_request().unwrap();
    for (k, v) in headers {
        r.headers_mut().append(*k, v.parse().unwrap());
    }
    tokio_tungstenite::connect_async(r).await.ok().map(|w| w.0)
}

async fn say(ws: &mut Ws, m: &ClientMsg) {
    ws.send(Message::Binary(encode(m).unwrap().into()))
        .await
        .ok();
}

/// The next message that is neither a snapshot nor about the realm. `None`: the connection has ended.
async fn hear(ws: &mut Ws) -> Option<ServerMsg> {
    let next = async {
        loop {
            match ws.next().await {
                Some(Ok(Message::Binary(b))) => {
                    match decode::<ServerMsg>(&b, MAX_SERVER_BYTES).unwrap() {
                        ServerMsg::Snapshot(_) | ServerMsg::Realm { .. } => {}
                        m => return Some(m),
                    }
                }
                Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
                _ => {}
            }
        }
    };
    timeout(Duration::from_secs(20), next)
        .await
        .expect("an answer")
}

async fn enter(to: SocketAddr, token: Option<Token>) -> (Ws, Token, PlayerId, Vec<PlayerInfo>) {
    let mut ws = open(to, &[]).await.expect("a connection");
    say(&mut ws, &hello(token)).await;
    let Some(ServerMsg::Seat(token)) = hear(&mut ws).await else {
        panic!("no seat")
    };
    let Some(ServerMsg::Welcome { you, players, .. }) = hear(&mut ws).await else {
        panic!()
    };
    (ws, token, you, players.into_vec())
}

#[tokio::test]
async fn a_guest_is_never_the_host_also_not_when_the_host_is_gone() {
    let mut w = world();
    let me = w.join(sheet(), true, None).unwrap();
    let hub = Hub::start(w, Some(me), vec![guests()], Options::default())
        .map_err(|e| e.0)
        .unwrap();
    let (mut a, _, id, players) = enter(hub.addrs()[0], None).await;
    assert!(players[0].host && players[0].id == me && id != me);
    // A world without a local player: nobody takes that place.
    let (world, _) = hub.stop();
    let mut world = world.unwrap();
    // (What is going on in the area comes first.)
    let last = loop {
        match hear(&mut a).await {
            Some(ServerMsg::Event { .. }) => {}
            m => break m,
        }
    };
    assert_eq!(last, Some(ServerMsg::Bye(Bye::Closing)));
    assert_eq!(world.players().count(), 1, "the host is in it as before");
    world.leave(me, Gone::Left);
    let hub = Hub::start(world, None, vec![guests()], Options::default())
        .map_err(|e| e.0)
        .unwrap();
    let (_a, _, _, _) = enter(hub.addrs()[0], None).await;
    let (_b, _, _, players) = enter(hub.addrs()[0], None).await;
    assert!(players.iter().all(|p| !p.host), "{players:?}");
}

#[tokio::test]
async fn versions_and_nonsense() {
    let hub = Hub::start(world(), None, vec![guests()], Options::default())
        .map_err(|e| e.0)
        .unwrap();
    let to = hub.addrs()[0];
    let mut ws = open(to, &[]).await.unwrap();
    // Another version, whose hello looks different after that.
    ws.send(Message::Binary(vec![0, 99, 1, 2, 3].into()))
        .await
        .unwrap();
    let no = Reject::Version {
        server: PROTOCOL_VERSION,
    };
    assert_eq!(hear(&mut ws).await, Some(ServerMsg::Rejected(no)));
    let mut ws = open(to, &[]).await.unwrap();
    let mut other = hello(None);
    if let ClientMsg::Hello { content, .. } = &mut other {
        *content ^= 1;
    }
    say(&mut ws, &other).await;
    assert_eq!(
        hear(&mut ws).await,
        Some(ServerMsg::Rejected(Reject::Content))
    );
    // Nonsense later on ends the connection, and so does too much at once.
    for bad in [vec![250; 40], vec![1; MAX_CLIENT_BYTES + 1]] {
        let (mut ws, ..) = enter(to, None).await;
        ws.send(Message::Binary(bad.into())).await.unwrap();
        while hear(&mut ws).await.is_some() {}
    }
    // All of them are gone again, and the next one is let in.
    let (_ws, _, _, players) = enter(to, None).await;
    assert!(players.is_empty(), "{players:?}");
}

#[tokio::test]
async fn no_web_page_gets_in() {
    let hub = Hub::start(world(), None, vec![guests()], Options::default())
        .map_err(|e| e.0)
        .unwrap();
    assert!(
        open(hub.addrs()[0], &[("origin", "https://example.com")])
            .await
            .is_none()
    );
    assert!(open(hub.addrs()[0], &[]).await.is_some());
}

#[tokio::test]
async fn a_header_means_nothing_at_the_guests_entrance() {
    // The other entrance trusts its proxy; that is no matter here.
    let public = Entrance::public(TcpListener::bind("127.0.0.1:0").unwrap(), true);
    let hub = Hub::start(world(), None, vec![public, guests()], Options::default());
    let hub = hub.map_err(|e| e.0).unwrap();
    let [proxied, guest] = hub.addrs() else {
        panic!()
    };
    // One guest, who says to be somebody else each time: they are counted as one.
    let mut inside = Vec::new();
    for i in 0..limits::PER_ADDRESS + 3 {
        let ip = format!("127.0.0.{}", i + 1);
        inside.extend(open(*guest, &[("x-forwarded-for", &ip)]).await);
    }
    assert_eq!(inside.len(), limits::PER_ADDRESS);
    // Behind the proxy they are different people, and the last address counts.
    let mut inside = Vec::new();
    for i in 0..limits::PER_ADDRESS + 3 {
        let ip = format!("10.0.0.1, 198.51.100.{i}");
        inside.extend(open(*proxied, &[("x-forwarded-for", &ip)]).await);
    }
    assert_eq!(inside.len(), limits::PER_ADDRESS + 3);
    // Whoever comes without being named does not come through the proxy.
    let mut ws = open(*proxied, &[]).await;
    if let Some(ws) = &mut ws {
        assert_eq!(hear(ws).await, None);
    }
}

#[tokio::test]
async fn the_address_is_asked_once_and_by_the_entrance() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let list = asked.clone();
    let door = Entrance::guests(Arc::new(move |a| {
        list.lock().unwrap().push(a);
        IpAddr::from([203, 0, 113, 9])
    }));
    let hub = Hub::start(world(), None, vec![door.unwrap()], Options::default());
    let hub = hub.map_err(|e| e.0).unwrap();
    let (_ws, _, id, _) = enter(hub.addrs()[0], None).await;
    let v = hub.visitors();
    assert_eq!((v.len(), v[0].id), (1, id));
    assert_eq!(*asked.lock().unwrap(), [v[0].from]);
}

#[tokio::test]
async fn a_seat_is_kept_for_whoever_has_its_token() {
    let options = Options {
        seats: 2,
        ..Default::default()
    };
    let hub = Hub::start(world(), None, vec![guests()], options)
        .map_err(|e| e.0)
        .unwrap();
    let to = hub.addrs()[0];
    let (mut a, token, id, _) = enter(to, None).await;
    let (_b, _, other, _) = enter(to, None).await;
    // The old connection still seems to be there: it has to go, though the world is full.
    let (a2, token2, again, _) = enter(to, Some(token)).await;
    assert_eq!(again, id);
    assert_ne!(token, token2, "every proof is good once");
    let mut last = None;
    while let Some(m) = hear(&mut a).await {
        last = Some(m);
    }
    assert_eq!(last, Some(ServerMsg::Bye(Bye::Replaced)));
    let mut c = open(to, &[]).await.unwrap();
    say(&mut c, &hello(None)).await;
    assert_eq!(hear(&mut c).await, Some(ServerMsg::Rejected(Reject::Full)));
    // Lost without a word, and back later.
    drop(a2);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(hub.visitors().len(), 1);
    let (_c, _, third, _) = enter(to, Some(token2)).await;
    assert_eq!(third, id);
    assert_ne!(third, other);
}

#[tokio::test]
async fn whoever_says_nothing_or_too_much() {
    let public = Entrance::public(TcpListener::bind("127.0.0.1:0").unwrap(), false);
    let hub = Hub::start(world(), None, vec![public], Options::default())
        .map_err(|e| e.0)
        .unwrap();
    let to = hub.addrs()[0];
    let mut quiet = open(to, &[]).await.unwrap();
    let silent = TcpStream::connect(to).await.unwrap();
    // Somebody floods the world with chat; another one hears a little of it and plays on.
    let (mut ada, ..) = enter(to, None).await;
    let (mut mallory, _, bad, _) = enter(to, None).await;
    let flood = async {
        for _ in 0..500 {
            say(&mut mallory, &ClientMsg::Chat(Text::new(&"x".repeat(200)))).await;
        }
    };
    let count = async {
        let mut n = 0;
        while let Ok(Some(m)) = timeout(Duration::from_millis(1500), hear(&mut ada)).await {
            n += usize::from(matches!(m, ServerMsg::Chat { from, .. } if from == bad));
        }
        n
    };
    let ((), heard) = tokio::join!(flood, count);
    assert!((5..30).contains(&heard), "{heard}");
    // Those who never said who they are have been shown out.
    assert_eq!(hear(&mut quiet).await, None);
    let mut b = [0; 1];
    let end = timeout(Duration::from_secs(8), async {
        silent.readable().await.unwrap();
        silent.try_read(&mut b).unwrap_or(0)
    });
    assert_eq!(end.await.unwrap(), 0);
}

/// Also when they are talking all the time just then.
#[tokio::test]
async fn everybody_hears_the_goodbye() {
    for _ in 0..25 {
        let options = Options::default();
        let hub = Hub::start(world(), None, vec![guests()], options)
            .map_err(|e| e.0)
            .unwrap();
        let (ws, ..) = enter(hub.addrs()[0], None).await;
        let (mut sink, mut source) = ws.split();
        let talk = async {
            let state = encode(&ClientMsg::State(PlayerState::default())).unwrap();
            while sink
                .send(Message::Binary(state.clone().into()))
                .await
                .is_ok()
            {
                tokio::task::yield_now().await;
            }
            std::future::pending::<()>().await;
        };
        let stop = async {
            tokio::time::sleep(Duration::from_millis(20)).await;
            tokio::task::spawn_blocking(move || hub.stop())
                .await
                .unwrap();
            std::future::pending::<()>().await;
        };
        let bye = async {
            let mut last = None;
            while let Some(Ok(m)) = source.next().await {
                if let Message::Binary(b) = m {
                    last = decode::<ServerMsg>(&b, MAX_SERVER_BYTES).ok();
                }
            }
            last
        };
        let last = tokio::select! {
            last = bye => last,
            () = talk => None,
            () = stop => None,
        };
        assert_eq!(last, Some(ServerMsg::Bye(Bye::Closing)));
    }
}
