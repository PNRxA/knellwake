//! Two players in one world over a real socket (without a tunnel: tests/online.rs).

mod common;

use std::sync::Arc;

use common::*;
use knell_client::net::{Notice, State};
use knell_protocol::*;
use knell_server::Entrance;
use knell_sim::*;

/// As a tunnel would say: a guest, wherever they really are.
fn guests() -> Entrance {
    Entrance::guests(Arc::new(|_| [203, 0, 113, 7].into())).unwrap()
}

#[test]
fn a_friend_joins_in_the_middle_of_a_fight_and_drops_out_again() {
    let c = Content::game().unwrap();
    let (mut ada, mut bryn) = (One::new(&c, "Ada", 1), One::new(&c, "Bryn", 2));
    until("Ada fights", &c, [&mut ada], |[a]| {
        a.ids.len() >= 3 && a.counted(PlayerId(0)) >= 2
    });
    assert_eq!(ada.session.state(), State::Alone);
    let (before, ids, pos) = (ada.session.mirror.now, ada.ids.clone(), ada.hero.pos);

    // Others can come now. Ada notices nothing: same enemies, same place, same clock.
    let addr = ada.session.open(guests(), 4).unwrap();
    for_secs(0.3, &c, [&mut ada, &mut bryn]);
    assert_eq!(ada.session.state(), State::Hosting);
    assert!(
        ada.ids.intersection(&ids).count() + 2 >= ids.len(),
        "{ids:?} {:?}",
        ada.ids
    );
    assert!(ada.hero.pos.dist(pos) < 5.0);
    let passed = ada.session.mirror.now - before;
    assert!((200.0..500.0).contains(&passed), "{passed} ms");
    assert!(
        !ada.heard
            .iter()
            .skip(1)
            .any(|m| matches!(m, ServerMsg::Welcome { .. }))
    );

    bryn.session.join_address(&addr.to_string());
    until("Bryn is in", &c, [&mut ada, &mut bryn], |[_, b]| {
        b.notices.contains(&Notice::Joined)
    });
    assert!(!bryn.session.is_own());
    let me = bryn.session.mirror.me;
    assert_eq!(me, PlayerId(1));
    assert!(bryn.hero.pos.dist(ada.hero.pos) < 9.0, "beside the friend");
    until("they see the same", &c, [&mut ada, &mut bryn], |[a, b]| {
        !a.ids.is_empty() && a.ids == b.ids && b.session.mirror.friends.contains_key(&PlayerId(0))
    });
    for (id, f) in &ada.session.mirror.foes {
        let d = bryn.session.mirror.foes[id].pos.dist(f.pos);
        assert!(d < 1.5, "{id:?} is {d} m apart");
    }

    // Both hurt the same enemy, and each hears of the other's blows.
    until("both hit one", &c, [&mut ada, &mut bryn], |[a, b]| {
        let hit = |p: &One, by: u8| {
            let ids = p.heard.iter().filter_map(move |m| match m {
                ServerMsg::Hit { enemy, by: b, .. } if b.0 == by => Some(*enemy),
                _ => None,
            });
            ids.collect::<std::collections::BTreeSet<_>>()
        };
        hit(a, 0).intersection(&hit(a, 1)).count() > 0 && !hit(b, 0).is_empty()
    });

    // Bryn leaves. (A connection that is cut: see below.)
    let heard = ada.heard.len();
    let at = ada.session.mirror.now;
    let id = ada.session.mirror.friends[&me].info.id;
    drop(bryn);
    until("Ada hears it", &c, [&mut ada], |[a]| {
        a.session.mirror.friends.is_empty()
    });
    assert!(ada.heard[heard..].contains(&ServerMsg::Left {
        player: id,
        why: Gone::Left
    }));
    for_secs(0.5, &c, [&mut ada]);
    assert!(ada.session.mirror.now > at + 400.0);
    assert!(ada.notices.is_empty(), "{:?}", ada.notices);

    // Alone again, still the same world.
    let cleared = ada.session.mirror.area.cleared;
    ada.session.stop_hosting();
    for_secs(0.3, &c, [&mut ada]);
    assert_eq!(ada.session.state(), State::Alone);
    assert_eq!(ada.session.mirror.area.cleared & cleared, cleared);
}

#[test]
fn whoever_loses_the_world_goes_on_alone() {
    let c = Content::game().unwrap();
    let (mut ada, mut bryn) = (One::new(&c, "Ada", 3), One::new(&c, "Bryn", 4));
    let addr = ada.session.open(guests(), 4).unwrap();
    bryn.session.join_address(&format!("ws://{addr}"));
    until("they fight", &c, [&mut ada, &mut bryn], |[a, b]| {
        b.counted(PlayerId(1)) >= 1 && a.ids.len() >= 3 && b.ids.len() >= 3
    });
    let (ids, pos) = (bryn.ids.clone(), bryn.hero.pos);
    // The host closes the game.
    ada.session.quit(std::time::Duration::from_millis(400));
    until("Bryn is alone", &c, [&mut bryn], |[b]| b.session.is_own());
    let said = matches!(&bryn.notices[..], [Notice::Joined, Notice::Alone(why)] if why.0.contains("closed"));
    assert!(said, "{:?}", bryn.notices);
    assert!(bryn.hero.pos.dist(pos) < 4.0, "at the same place");
    for_secs(0.4, &c, [&mut bryn]);
    assert!(
        bryn.ids.intersection(&ids).count() + 2 >= ids.len(),
        "{ids:?} {:?}",
        bryn.ids
    );
    assert!(bryn.session.mirror.friends.is_empty());
    let hits = bryn.counted(PlayerId(0));
    until("the fight goes on", &c, [&mut bryn], |[b]| {
        b.counted(PlayerId(0)) > hits + 2
    });
}

/// Something between the two that can be cut.
#[allow(dead_code)]
struct Wire(
    std::net::SocketAddr,
    tokio::sync::watch::Sender<u32>,
    tokio::runtime::Runtime,
);

fn wire(to: std::net::SocketAddr) -> Wire {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build();
    let rt = rt.unwrap();
    let (cut, cuts) = tokio::sync::watch::channel(0);
    let l = rt
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let addr = l.local_addr().unwrap();
    rt.spawn(async move {
        while let Ok((mut a, _)) = l.accept().await {
            let mut cuts = cuts.clone();
            cuts.mark_unchanged();
            tokio::spawn(async move {
                let Ok(mut b) = tokio::net::TcpStream::connect(to).await else {
                    return;
                };
                tokio::select! {
                    _ = tokio::io::copy_bidirectional(&mut a, &mut b) => {}
                    _ = cuts.changed() => {}
                }
            });
        }
    });
    Wire(addr, cut, rt)
}

#[test]
fn a_lost_connection_comes_back_to_the_same_seat() {
    let c = Content::game().unwrap();
    let (mut ada, mut bryn) = (One::new(&c, "Ada", 5), One::new(&c, "Bryn", 6));
    let addr = ada.session.open(guests(), 3).unwrap();
    let w = wire(addr);
    let mut cass = One::new(&c, "Cass", 7);
    (ada.bot, bryn.bot, cass.bot) = (None, None, None);
    bryn.session.join_address(&w.0.to_string());
    until("Bryn is in", &c, [&mut ada, &mut bryn], |[_, b]| {
        !b.session.is_own()
    });
    cass.session.join_address(&addr.to_string());
    until("Cass is in", &c, [&mut ada, &mut cass], |[_, c]| {
        !c.session.is_own()
    });
    let me = bryn.session.mirror.me;
    let to = bryn.hero.pos + v2(0.0, 0.5);
    bryn.hero.pos = to;
    for_secs(0.3, &c, [&mut ada, &mut bryn, &mut cass]);
    w.1.send(1).unwrap();
    until(
        "it is back",
        &c,
        [&mut ada, &mut bryn, &mut cass],
        |[_, b, _]| b.notices.contains(&Notice::Reconnected),
    );
    assert_eq!(bryn.session.mirror.me, me);
    assert!(bryn.hero.pos.dist(to) < 1.0);
    assert_eq!(bryn.session.mirror.friends.len(), 2);
    assert_eq!(cass.notices, [Notice::Joined]);
    let lost = ServerMsg::Left {
        player: me,
        why: Gone::Lost,
    };
    assert!(cass.heard.contains(&lost));

    // The world is full now.
    let mut dorn = One::new(&c, "Dorn", 8);
    dorn.session.join_address(&addr.to_string());
    until(
        "Dorn hears why",
        &c,
        [&mut ada, &mut bryn, &mut cass, &mut dorn],
        |[.., d]| !d.notices.is_empty(),
    );
    assert!(matches!(&dorn.notices[..], [Notice::CouldNotJoin(w)] if w.0.contains("full")));
    assert!(dorn.session.is_own(), "and plays on");

    // The host removes Cass, whose token is worth nothing any more.
    let id = cass.session.mirror.me;
    ada.session.kick(id).unwrap();
    until(
        "Cass is out",
        &c,
        [&mut ada, &mut bryn, &mut cass],
        |[_, _, c]| c.session.is_own(),
    );
    assert!(ada.heard.contains(&ServerMsg::Left {
        player: id,
        why: Gone::Kicked
    }));
    until("Bryn hears it", &c, [&mut ada, &mut bryn], |[_, b]| {
        b.session.mirror.friends.len() == 1
    });
}

/// What proves a seat is told to nobody but the host it came from.
#[test]
fn a_token_is_for_one_host() {
    let c = Content::game().unwrap();
    let (mut ada, mut bryn) = (One::new(&c, "Ada", 1), One::new(&c, "Bryn", 2));
    let addr = ada.session.open(guests(), 4).unwrap();
    let other = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let there = other.local_addr().unwrap();
    // Takes one connection at `other` and says which token came with it.
    let listen = move || {
        std::thread::spawn(move || {
            let mut ws = tokio_tungstenite::tungstenite::accept(other.accept().unwrap().0).unwrap();
            match decode(&ws.read().unwrap().into_data(), MAX_CLIENT_BYTES).unwrap() {
                ClientMsg::Hello { token, .. } => token,
                m => panic!("{m:?}"),
            }
        })
    };
    let heard = listen();
    bryn.session.join_address(&addr.to_string());
    until("Bryn is in", &c, [&mut ada, &mut bryn], |[_, b]| {
        !b.session.is_own()
    });
    for_secs(0.2, &c, [&mut ada, &mut bryn]);
    let id = bryn.session.mirror.me;
    bryn.session.join_address(&there.to_string());
    until("it has been told", &c, [&mut ada, &mut bryn], |_| {
        heard.is_finished()
    });
    assert_eq!(heard.join().unwrap(), None);
    until("no way in there", &c, [&mut ada, &mut bryn], |[_, b]| {
        matches!(b.notices.last(), Some(Notice::CouldNotJoin(_)))
    });
    assert!(
        !bryn.session.is_own() && bryn.session.mirror.me == id,
        "still with Ada"
    );
}

/// The host is through, and closes the game: the world goes on for the guest, and nothing of what was
/// done in it is the guest's.
#[test]
fn a_lost_world_does_not_make_its_story_ours() {
    let c = Content::game().unwrap();
    let (mut ada, mut bryn) = (One::new(&c, "Ada", 8), One::new(&c, "Bryn", 9));
    for a in c.areas.iter().filter(|a| c.released(a.def.act)) {
        for e in a.def.events.iter().filter(|e| e.story) {
            let key = format!("{}/{}", a.def.key, e.key);
            ada.hero.save.story.insert(key, e.choose.min(1));
        }
    }
    ada.session = knell_client::net::Session::alone(c.clone(), 8, &ada.hero);
    (ada.bot, bryn.bot) = (None, None);
    let addr = ada.session.open(guests(), 4).unwrap();
    bryn.session.join_address(&format!("ws://{addr}"));
    until("Bryn sees it", &c, [&mut ada, &mut bryn], |[_, b]| {
        !b.session.is_own() && b.session.mirror.story.len() > 20
    });
    let own = |b: &One| (b.hero.save.story.clone(), b.hero.save.quiet.clone());
    assert_eq!(own(&bryn), Default::default());
    ada.session.quit(std::time::Duration::from_millis(400));
    until("Bryn is alone", &c, [&mut bryn], |[b]| b.session.is_own());
    for_secs(1.0, &c, [&mut bryn]);
    assert!(bryn.session.mirror.story.len() > 20, "doors stay open");
    assert_eq!(own(&bryn), Default::default());
}
