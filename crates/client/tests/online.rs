//! Playing by a code: real tunnels over a Lilypad server in this process. Nothing here asks a
//! server elsewhere. (The required tests of Lilypad's docs/INTEGRATING.md, step 8. Its 5 to 8 are
//! about saved worlds, which we don't have: a token is good for one host key and one run.)

mod common;

use std::time::Duration;

use common::*;
use knell_client::net::tunnel::{Line, Tunnels, Way};
use knell_client::net::{Notice, State};
use knell_protocol::*;
use knell_server::{Hub, Options};
use knell_sim::{Content, World};

struct Pond {
    address: String,
    _server: lilypad_server::Server,
    _rt: tokio::runtime::Runtime,
}

fn pond(name: &str) -> Pond {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build();
    let rt = rt.unwrap();
    let dir = std::env::temp_dir().join(format!("knell-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let key = lilypad::identity(&dir.join("key")).unwrap();
    std::fs::remove_dir_all(&dir).ok();
    let server = rt.block_on(async {
        for _ in 0..20 {
            // (The port has to be free for TCP and UDP.)
            let config = lilypad_server::Config::new("127.0.0.1:0".parse().unwrap(), key.clone());
            if let Ok(s) = lilypad_server::Server::start(config).await {
                return s;
            }
        }
        panic!("no port is free");
    });
    Pond {
        address: server.address("127.0.0.1").to_string(),
        _server: server,
        _rt: rt,
    }
}

fn code(ada: &One) -> Option<String> {
    let h = ada.session.hosting()?;
    h.code.filter(|_| h.line == Line::Online)
}

#[test]
fn a_friend_comes_by_code_and_is_a_guest() {
    let c = Content::game().unwrap();
    let pond = pond("code");
    let (mut ada, mut bryn) = (One::new(&c, "Ada", 1), One::new(&c, "Bryn", 2));
    until("Ada fights", &c, [&mut ada], |[a]| {
        a.counted(PlayerId(0)) >= 2
    });
    ada.session.host(&pond.address, 4, false).unwrap();
    until("a code", &c, [&mut ada], |[a]| code(a).is_some());
    let first = code(&ada).unwrap();
    // Wrong ones: at once, and after asking.
    assert!(
        bryn.session
            .join_code(&pond.address, "no code", false)
            .is_err()
    );
    bryn.session
        .join_code(&pond.address, "7K3M-QX9D", false)
        .unwrap();
    until("no such code", &c, [&mut ada, &mut bryn], |[_, b]| {
        !b.notices.is_empty()
    });
    assert!(matches!(&bryn.notices[..], [Notice::CouldNotJoin(_)]));
    bryn.notices.clear();

    bryn.session
        .join_code(&pond.address, &first.to_lowercase(), false)
        .unwrap();
    until("Bryn is in", &c, [&mut ada, &mut bryn], |[a, b]| {
        b.notices == [Notice::Joined] && !b.ids.is_empty() && a.ids == b.ids
    });
    // Ada is the host and stays it; Bryn is not, and their game does not take the world for its
    // own, though it is at 127.0.0.1.
    assert!(ada.session.is_own() && !bryn.session.is_own());
    let host = |p: &One, id| p.session.mirror.friends[&id].info.host;
    assert!(host(&bryn, PlayerId(0)) && !host(&ada, PlayerId(1)));
    assert!(bryn.session.host(&pond.address, 4, false).is_err());
    assert!(bryn.session.hosting().is_none());
    assert!(matches!(
        bryn.session.state(),
        State::Away {
            direct: Some(_),
            ..
        }
    ));
    let view = ada.session.hosting().unwrap();
    assert!(
        matches!(view.guests[..], [(PlayerId(1), _, _)]),
        "{:?}",
        view.guests
    );

    // After a new code whoever is in stays in, and comes back without it.
    ada.session.new_code().unwrap();
    until("another code", &c, [&mut ada, &mut bryn], |[a, _]| {
        code(a).is_some_and(|c| c != first)
    });
    assert_eq!(bryn.notices, [Notice::Joined]);

    // Removed, and the code they know is worth nothing.
    let second = code(&ada).unwrap();
    ada.session.kick(PlayerId(1)).unwrap();
    until("Bryn is out", &c, [&mut ada, &mut bryn], |[_, b]| {
        b.session.is_own()
    });
    assert!(
        matches!(bryn.notices.last(), Some(Notice::Alone(_))),
        "{:?}",
        bryn.notices
    );
    bryn.notices.clear();
    bryn.session
        .join_code(&pond.address, &second, false)
        .unwrap();
    until("not again", &c, [&mut ada, &mut bryn], |[_, b]| {
        !b.notices.is_empty()
    });
    assert!(
        matches!(&bryn.notices[..], [Notice::CouldNotJoin(_)]),
        "{:?}",
        bryn.notices
    );
    ada.session.quit(Duration::from_millis(800));
    bryn.session.quit(Duration::from_millis(400));
}

/// Straight at the door, past the tunnel: neither that nor being behind one gives any right, also
/// when no host is there.
#[test]
fn neither_strangers_nor_guests_are_the_host() {
    let c = Content::game().unwrap();
    let pond = pond("door");
    let (mut a, mut b) = (Tunnels::default(), Tunnels::default());
    let door = a.entrance(&pond.address).unwrap();
    let options = Options::default();
    let hub = Hub::start(World::new(c.clone(), 1), None, vec![door], options);
    let hub = hub.map_err(|e| e.0).unwrap();
    let hosting = a.host(&pond.address, hub.addrs()[0], 3, false).unwrap();
    let wait = |what: &str, f: &mut dyn FnMut() -> bool| {
        let end = std::time::Instant::now() + Duration::from_secs(30);
        while !f() {
            assert!(std::time::Instant::now() < end, "{what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    wait("a code", &mut || {
        hosting.line() == Line::Online && hosting.code().is_some()
    });
    let joining = b
        .join(&pond.address, &hosting.code().unwrap(), false)
        .unwrap();
    wait("a way", &mut || matches!(joining.way(), Way::Up { .. }));
    let (url, name) = joining.door().unwrap();
    assert!(name.starts_with("lilypad:") && !name.contains("127.0.0.1"));
    let mut guest = One::new(&c, "Bob", 2);
    guest.session.join_address(&url);
    let mut stranger = One::new(&c, "Eve", 3);
    stranger.session.join_address(&hub.addrs()[0].to_string());
    until("both are in", &c, [&mut guest, &mut stranger], |[g, s]| {
        !g.session.is_own()
            && !s.session.is_own()
            && s.session.mirror.friends.len() == 1
            && g.session.mirror.friends.len() == 1
    });
    for p in [&guest, &stranger] {
        assert!(p.session.mirror.friends.values().all(|f| !f.info.host));
    }
    // The tunnel knows its guest and not the stranger.
    let known = hub
        .visitors()
        .iter()
        .filter(|v| hosting.way(v.from).is_some())
        .count();
    assert_eq!((hub.visitors().len(), known), (2, 1));
    hub.stop();
    a.shut_down(Duration::from_millis(500));
}

/// The host's computer is simply gone.
#[test]
fn a_host_who_vanishes() {
    let c = Content::game().unwrap();
    let pond = pond("gone");
    let (mut ada, mut bryn) = (One::new(&c, "Ada", 5), One::new(&c, "Bryn", 6));
    ada.session.host(&pond.address, 2, true).unwrap();
    until("a code", &c, [&mut ada], |[a]| code(a).is_some());
    bryn.session
        .join_code(&pond.address, &code(&ada).unwrap(), false)
        .unwrap();
    until("they fight", &c, [&mut ada, &mut bryn], |[a, b]| {
        !b.session.is_own() && b.counted(PlayerId(1)) >= 1 && a.ids.len() > 1
    });
    // (With `hide` nobody is connected directly.)
    assert!(matches!(
        bryn.session.state(),
        State::Away {
            direct: Some(false),
            ..
        }
    ));
    let pos = bryn.hero.pos;
    drop(ada);
    until("Bryn goes on", &c, [&mut bryn], |[b]| b.session.is_own());
    assert!(bryn.hero.pos.dist(pos) < 12.0);
    let hits = bryn.counted(PlayerId(0));
    until("and fights", &c, [&mut bryn], |[b]| {
        b.counted(PlayerId(0)) > hits
    });
}
