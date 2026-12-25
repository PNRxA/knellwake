//! The way between friends' computers: everything the game asks of Lilypad. No other file names it.
//!
//! What is dropped is closed. Codes are for the screen only, addresses of tunnels for nobody.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use knell_protocol::PROTOCOL_VERSION;
use knell_server::Entrance;
use lilypad::{
    Code, Config, Error, HostOptions, HostStatus, JoinOptions, JoinStatus, Lilypad, PeerTable,
    Route,
};

/// Never to be changed: codes are good for one name only.
const GAME: &str = "knellwake";
/// Tunnels beyond the free seats, for friends whose old connection has not been noticed to be dead.
const SPARE: usize = 2;

/// A sentence for the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble(pub String);

impl From<Error> for Trouble {
    fn from(e: Error) -> Self {
        Self(match e {
            Error::VersionMismatch { host } => match host.parse::<u16>() {
                Ok(v) if v > PROTOCOL_VERSION => {
                    "Your friend has a newer version of the game. Please update yours.".into()
                }
                Ok(_) => {
                    "Your friend has an older version of the game and has to update it.".into()
                }
                // (What a stranger has written is not shown.)
                Err(_) => "Your friend has another version of the game.".into(),
            },
            e => e.to_string(),
        })
    }
}

/// The address of the Lilypad server: `LILYPAD_SERVER` at run time, the player's setting, or what
/// was set when this was built. `None`: online play is not set up; everything else works.
pub fn server_address(setting: Option<&str>) -> Option<String> {
    let set = |s: &str| Some(s.trim().to_owned()).filter(|s| !s.is_empty());
    let env = std::env::var("LILYPAD_SERVER").ok();
    env.as_deref()
        .and_then(set)
        .or_else(|| setting.and_then(set))
        .or_else(|| option_env!("LILYPAD_SERVER").and_then(set))
}

/// A code as it is written, if this can be one.
pub fn tidy_code(typed: &str) -> Option<String> {
    typed.parse::<Code>().ok().map(|c| c.to_string())
}

/// One per program. Made on first need: from then on this library stays loaded.
#[derive(Default)]
pub struct Tunnels {
    lily: Option<(String, Lilypad)>,
}

impl Tunnels {
    fn lily(&mut self, server: &str) -> Result<&Lilypad, Trouble> {
        if self.lily.as_ref().is_none_or(|(a, _)| a != server) {
            let lily = Lilypad::new(Config {
                server: server.parse()?,
                game: GAME.into(),
                version: PROTOCOL_VERSION.to_string(),
            })?;
            self.lily = Some((server.to_owned(), lily));
        }
        self.lily
            .as_ref()
            .map(|(_, l)| l)
            .ok_or(Trouble("no online play".into()))
    }

    /// An entrance for guests: all of them look as if they came from this computer, and the tunnel
    /// knows better. Strangers who find the port are nobody.
    pub fn entrance(&mut self, server: &str) -> Result<Entrance, Trouble> {
        let peers = self.lily(server)?.peers();
        Entrance::guests(Arc::new(move |from| peers.guest_ip(from)))
            .map_err(|e| Trouble(e.to_string()))
    }

    /// Puts the entrance at `door` online. `friends`: how many can come. `hide`: nobody in this
    /// world sees anybody's internet address (slower).
    pub fn host(
        &mut self,
        server: &str,
        door: SocketAddr,
        friends: usize,
        hide: bool,
    ) -> Result<Hosting, Trouble> {
        let lily = self.lily(server)?;
        let options = HostOptions {
            max_guests: friends + SPARE,
            relay_only: hide,
            ..Default::default()
        };
        Ok(Hosting {
            lily: lily.host(door, options),
            peers: lily.peers(),
        })
    }

    pub fn join(&mut self, server: &str, code: &str, hide: bool) -> Result<Joining, Trouble> {
        let options = JoinOptions { relay_only: hide };
        Ok(Joining(self.lily(server)?.join(code, options)?))
    }

    /// At the end of the program, last of all.
    pub fn shut_down(&mut self, at_most: Duration) {
        if let Some((_, lily)) = self.lily.take() {
            lily.shut_down(at_most);
        }
    }
}

/// How the way to the online server is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Starting,
    Online,
    /// Trying again; friends who are here directly play on.
    Retrying(Trouble),
    Failed(Trouble),
}

pub struct Hosting {
    lily: lilypad::Hosting,
    peers: PeerTable,
}

impl Hosting {
    pub fn line(&self) -> Line {
        match self.lily.status() {
            HostStatus::Starting => Line::Starting,
            HostStatus::Online => Line::Online,
            HostStatus::Retrying(e) => Line::Retrying(e.into()),
            HostStatus::Failed(e) => Line::Failed(e.into()),
        }
    }

    /// For the screen. Never to be logged.
    pub fn code(&self) -> Option<String> {
        self.lily.code().map(|c| c.to_string())
    }

    /// Whether the friend behind this connection is there directly, and how far away.
    pub fn way(&self, from: SocketAddr) -> Option<(bool, Option<Duration>)> {
        let p = self.peers.get(from)?;
        Some((p.route == Route::Direct, p.ping.into()))
    }

    /// Ends the tunnel of this connection for good: the old code is worth nothing any more.
    pub fn ban(&self, from: SocketAddr) -> Result<(), Trouble> {
        let new = self.lily.new_code();
        if let Some(p) = self.peers.get(from) {
            self.lily.kick(p.id);
        }
        Ok(new?)
    }

    /// The old code lets nobody in from now on; who is in stays.
    pub fn new_code(&self) -> Result<(), Trouble> {
        Ok(self.lily.new_code()?)
    }

    pub fn set_open(&self, open: bool) {
        self.lily.set_open(open);
    }
}

/// How the way to a friend is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Way {
    Connecting,
    Up {
        direct: bool,
        ping: Option<Duration>,
    },
    Ended(Trouble),
}

/// Keep it while playing.
pub struct Joining(lilypad::Joining);

impl Joining {
    pub fn way(&self) -> Way {
        match self.0.status() {
            JoinStatus::Connecting => Way::Connecting,
            JoinStatus::Connected { route, ping, .. } => Way::Up {
                direct: route == Route::Direct,
                ping: ping.into(),
            },
            JoinStatus::Ended(e) => Way::Ended(e.into()),
        }
    }

    /// Where to connect to, and under which name to keep what belongs to this host. The address is
    /// another one every time: never to be saved, shown or logged. `None`: no way yet, or the host
    /// has not proven who they are.
    pub fn door(&self) -> Option<(String, String)> {
        Some((self.0.url()?, format!("lilypad:{}", self.0.host_id()?)))
    }

    /// Whether the host hides everybody's address, whatever we have chosen.
    pub fn host_hides(&self) -> Option<bool> {
        self.0.relay_only()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_code_or_address_asks_nobody() {
        assert_eq!(tidy_code("7k3m qx9d").as_deref(), Some("7K3M-QX9D"));
        assert_eq!(tidy_code("7K3M"), None);
        let mut t = Tunnels::default();
        assert!(t.join("no address", "7K3M-QX9D", false).is_err());
        assert!(t.lily.is_none());
        assert!(t.join("", "7K3M-QX9D", false).is_err());
    }

    #[test]
    fn versions_are_told_in_words() {
        let of = |v: &str| Trouble::from(Error::VersionMismatch { host: v.into() }).0;
        assert!(of("999").contains("update yours"));
        assert!(of("0").contains("has to update"));
        assert!(!of("[b]come here[/b]").contains("come here"));
    }

    #[test]
    fn an_empty_address_is_none() {
        // (The tests are not started with one.)
        if std::env::var("LILYPAD_SERVER").is_err() && option_env!("LILYPAD_SERVER").is_none() {
            assert_eq!(server_address(None), None);
            assert_eq!(server_address(Some("  ")), None);
            assert_eq!(server_address(Some(" a:1/b ")).as_deref(), Some("a:1/b"));
        }
    }
}
