//! Compact binary codec (postcard). One message per WebSocket binary frame.

use serde::{Serialize, de::DeserializeOwned};

/// Largest message a client may send.
pub const MAX_CLIENT_BYTES: usize = 1024;
/// Largest message a server may send.
pub const MAX_SERVER_BYTES: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum CodecError {
    #[error("a message cannot be encoded: {0}")]
    Encode(postcard::Error),
    #[error("a message cannot be decoded: {0}")]
    Decode(postcard::Error),
    #[error("a message is too long")]
    TooLong,
}

pub fn encode<T: Serialize>(msg: &T) -> Result<Vec<u8>, CodecError> {
    postcard::to_allocvec(msg).map_err(CodecError::Encode)
}

/// Reads one message of at most `max` bytes, with nothing after it.
pub fn decode<T: DeserializeOwned>(bytes: &[u8], max: usize) -> Result<T, CodecError> {
    if bytes.len() > max {
        return Err(CodecError::TooLong);
    }
    match postcard::take_from_bytes(bytes).map_err(CodecError::Decode)? {
        (msg, []) => Ok(msg),
        _ => Err(CodecError::TooLong),
    }
}

/// The protocol version of a `Hello`, also of one that this build can't read as a whole.
pub fn hello_version(bytes: &[u8]) -> Option<u16> {
    let rest = bytes.strip_prefix(&[0])?;
    postcard::take_from_bytes(rest).ok().map(|(v, _)| v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    fn enemy(id: u16) -> EnemySnap {
        EnemySnap {
            id: EnemyId(id),
            kind: 3,
            burden: 2,
            pos: Pos::new(-41.5, 120.25),
            face: Angle(200),
            hp: 255,
            act: Act::Windup,
            attack: 9,
            since: 77,
            armour: 126,
            lit: true,
            elite: true,
        }
    }

    fn state() -> PlayerState {
        PlayerState {
            pos: Pos::new(300.0, -300.0),
            vel: [-128, 127],
            face: Angle(255),
            aim: Angle(1),
            act: HeroAct::Help,
            since: 255,
            hp: 65535,
            hp_max: 65535,
            bell: 100,
        }
    }

    fn biggest_snapshot() -> ServerMsg {
        ServerMsg::Snapshot(Snapshot {
            at: u32::MAX,
            area: 255,
            players: (0..MAX_PLAYERS as u8)
                .map(|i| (PlayerId(i), state()))
                .collect(),
            enemies: (0..MAX_SNAPSHOT_ENEMIES as u16).map(enemy).collect(),
        })
    }

    #[test]
    fn an_enemy_takes_thirteen_bytes_whatever_it_does() {
        assert_eq!(encode(&enemy(u16::MAX)).unwrap().len(), 13);
        assert_eq!(encode(&enemy(0)).unwrap().len(), 13);
        assert_eq!(encode(&state()).unwrap().len(), 16);
        let back: EnemySnap = decode(&encode(&enemy(513)).unwrap(), 13).unwrap();
        assert_eq!(back, enemy(513));
        let back: PlayerState = decode(&encode(&state()).unwrap(), 16).unwrap();
        assert_eq!(back, state());
    }

    #[test]
    fn the_largest_messages_fit() {
        let snap = encode(&biggest_snapshot()).unwrap();
        assert!(snap.len() <= MAX_SERVER_BYTES, "{}", snap.len());
        assert_eq!(
            decode::<ServerMsg>(&snap, MAX_SERVER_BYTES).unwrap(),
            biggest_snapshot()
        );
        let info = |id| PlayerInfo {
            id: PlayerId(id),
            sheet: Sheet {
                name: Text::new(&"é".repeat(12)),
                level: 255,
                look: [255; 8],
            },
            area: 255,
            host: true,
            downed: true,
        };
        let zone = Zone {
            at: u32::MAX,
            kind: ZoneKind::Attack {
                kind: 255,
                attack: 255,
            },
            pos: Pos::new(500.0, 500.0),
            radius: 255,
            windup: u16::MAX,
            life: u16::MAX,
            damage: u16::MAX,
        };
        let welcome = ServerMsg::Welcome {
            you: PlayerId(7),
            at: u32::MAX,
            pos: Pos::default(),
            area: AreaState::default(),
            players: (0..8).map(info).collect(),
            zones: [zone; 32].into_iter().collect(),
        };
        assert!(encode(&welcome).unwrap().len() <= MAX_SERVER_BYTES);
        let affix = |id| Affix {
            id,
            value: u16::MAX,
        };
        let item = |_| Item {
            base: 255,
            rarity: 255,
            level: 255,
            affixes: (250..=255).map(affix).collect(),
            relic: 255,
        };
        let laid = Laid {
            items: (0..24).map(item).collect(),
            gold: u32::MAX,
        };
        let side = TradeSide {
            laid: laid.clone(),
            ok: true,
            full: true,
        };
        let trade = ServerMsg::Trade(TradeView {
            with: PlayerId(7),
            stage: TradeStage::Settling,
            turn: u16::MAX,
            mine: side.clone(),
            theirs: side,
            wait: u16::MAX,
        });
        assert!(encode(&trade).unwrap().len() <= MAX_SERVER_BYTES);
        let offer = ClientMsg::TradeAsk {
            with: PlayerId(7),
            gift: Some(laid),
        };
        assert!(encode(&offer).unwrap().len() <= MAX_CLIENT_BYTES);
        let deal = |_| OpenDeal {
            deal: DealId {
                judge: u64::MAX,
                number: u64::MAX,
            },
            other: u64::MAX,
        };
        let deals = ClientMsg::Deals {
            mark: u64::MAX,
            open: (0..8).map(deal).collect(),
        };
        assert!(encode(&deals).unwrap().len() <= MAX_CLIENT_BYTES);
        let chat = ClientMsg::Chat(Text::new(&"x".repeat(999)));
        assert!(encode(&chat).unwrap().len() <= MAX_CLIENT_BYTES);
    }

    /// Two different versions of the game understand each other just this far, for ever.
    #[test]
    fn the_first_words_never_change() {
        let hello = encode(&ClientMsg::Hello {
            version: 300,
            content: 1,
            sheet: Sheet::default(),
            token: None,
        })
        .unwrap();
        assert_eq!(hello_version(&hello), Some(300));
        assert_eq!(hello_version(&hello[..3]), Some(300));
        assert_eq!(hello_version(&[1, 2, 3]), None);
        assert_eq!(hello_version(&[]), None);
        let no = ServerMsg::Rejected(Reject::Version { server: 5 });
        assert_eq!(encode(&no).unwrap(), [0, 0, 5]);
    }

    #[test]
    fn what_is_too_long_is_refused() {
        type Three = List<u8, 3>;
        assert!(decode::<Three>(&[3, 1, 2, 3], 99).is_ok());
        assert!(decode::<Three>(&[4, 1, 2, 3, 4], 99).is_err());
        // It claims to have four thousand million items.
        assert!(decode::<Three>(&[255, 255, 255, 255, 15], 99).is_err());
        assert!(decode::<Text<4>>(&[5, b'a', b'a', b'a', b'a', b'a'], 99).is_err());
        assert!(
            decode::<Text<4>>(&[2, 0xff, 0xfe], 99).is_err(),
            "not UTF-8"
        );
        assert!(decode::<u8>(&[1, 2], 99).is_err(), "something follows");
        assert!(decode::<u8>(&[1], 0).is_err());
    }

    #[test]
    fn texts_are_tidied() {
        assert_eq!(&*Text::<24>::new("  A\nd\u{202e}a  "), "Ada");
        assert_eq!(&*Text::<3>::new("éé"), "é", "never half a letter");
        let sent = encode(&"a\u{7}b").unwrap();
        assert_eq!(&*decode::<Text<9>>(&sent, 99).unwrap(), "ab");
    }

    #[test]
    fn angles_and_places_survive() {
        for i in 0..=255u8 {
            assert_eq!(Angle::new(Angle(i).radians()), Angle(i));
        }
        assert_eq!(Angle::new(-0.001), Angle(0));
        assert_eq!(Pos::new(f32::NAN, 1e9), Pos { x: 0, z: i16::MAX });
        let p = Pos::new(-12.34, 56.78);
        assert!((p.x() + 12.34).abs() < 0.01 && (p.z() - 56.78).abs() < 0.01);
    }

    /// Random bytes, and good messages with some bytes changed or cut off.
    #[test]
    fn garbage_never_panics() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let good = [
            encode(&biggest_snapshot()).unwrap(),
            encode(&ServerMsg::Chat {
                from: PlayerId(1),
                text: Text::new("hallo"),
            })
            .unwrap(),
            encode(&ClientMsg::Chat(Text::new("hallo"))).unwrap(),
        ];
        let mut read = 0;
        for round in 0..60_000 {
            let mut b: Vec<u8> = if round % 2 == 0 {
                (0..next() % 80).map(|_| next() as u8).collect()
            } else {
                good[(next() % 3) as usize].clone()
            };
            if !b.is_empty() {
                // (The first byte is the kind of message: every one gets its share.)
                if round % 4 == 0 {
                    b[0] %= 42;
                }
                for _ in 0..next() % 4 {
                    let i = next() as usize % b.len();
                    b[i] = next() as u8;
                }
                if next() % 3 == 0 {
                    b.truncate(next() as usize % b.len());
                }
            }
            hello_version(&b);
            read += usize::from(decode::<ClientMsg>(&b, MAX_CLIENT_BYTES).is_ok());
            if let Ok(m) = decode::<ServerMsg>(&b, MAX_SERVER_BYTES) {
                read += 1;
                // What could be read can be sent.
                assert!(encode(&m).unwrap().len() <= MAX_SERVER_BYTES);
            }
        }
        assert!(read > 1000, "the test reads something: {read}");
    }
}
