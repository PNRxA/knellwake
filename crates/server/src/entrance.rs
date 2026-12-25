//! Where people come in. Every entrance has its own idea of whom to believe what.

use std::net::{IpAddr, SocketAddr, TcpListener};
use std::sync::Arc;

/// Turns the address a connection comes from into the one that limits and trust go by.
pub type Who = Arc<dyn Fn(SocketAddr) -> IpAddr + Send + Sync>;

pub struct Entrance {
    pub(crate) listener: TcpListener,
    pub(crate) who: Who,
    /// The address is said by a reverse proxy in a header. Belongs to the entrance, not to the
    /// server: at the one for guests a header is what a stranger has written.
    pub(crate) proxy: bool,
    /// Connections from this computer are not counted one by one.
    pub(crate) own: bool,
}

impl Entrance {
    /// For friends who come through a tunnel, and therefore all from this computer. It listens on
    /// a port of its own that only this computer can reach; `who` says whose a connection is.
    /// Nobody here has any right that others don't have, and no header is believed.
    pub fn guests(who: Who) -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        Ok(Self {
            listener,
            who,
            proxy: false,
            own: false,
        })
    }

    /// For everybody who can reach `listener`. `proxy`: only a reverse proxy can, and its
    /// `X-Forwarded-For` is true.
    pub fn public(listener: TcpListener, proxy: bool) -> Self {
        Self {
            listener,
            who: Arc::new(|a| a.ip()),
            proxy,
            own: true,
        }
    }

    pub fn addr(&self) -> std::io::Result<SocketAddr> {
        self.listener.local_addr()
    }
}

/// What the proxy says: the last address, which is the one it has added itself.
pub fn forwarded(header: &str) -> Option<IpAddr> {
    let ip: IpAddr = header.rsplit(',').next()?.trim().parse().ok()?;
    Some(ip.to_canonical())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_one_counts() {
        let ip = |s: &str| forwarded(s).map(|i| i.to_string());
        assert_eq!(ip("127.0.0.1, 203.0.113.9").as_deref(), Some("203.0.113.9"));
        assert_eq!(ip("::ffff:10.0.0.1").as_deref(), Some("10.0.0.1"));
        assert_eq!(ip("nobody"), None);
        assert_eq!(ip(""), None);
    }
}
