//! A server without a player of its own.

use std::net::{Ipv6Addr, TcpListener};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use knell_server::{Entrance, Hub, Options};
use knell_sim::{Content, World};

const HELP: &str = "\
Knellwake server

  --port N              where to listen (7717)
  --seats N             players at once, 1 to 8 (4)
  --tier N              how hard the world is, 0 to 4 (0)
  --behind-proxy        only a reverse proxy can reach the port: believe its X-Forwarded-For
  --lilypad-server A    let friends join by a code (or LILYPAD_SERVER); needs a build with
                        --features lilypad
  --lilypad-identity F  key file that keeps the code the same (or LILYPAD_IDENTITY;
                        knellwake.lilypad.key). The code is written to F.code, never to the log
  --version
";

struct Args {
    port: u16,
    seats: usize,
    tier: u8,
    proxy: bool,
    lilypad: Option<String>,
    identity: String,
}

fn args() -> Result<Args, String> {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    let mut a = Args {
        port: 7717,
        seats: 4,
        tier: 0,
        proxy: false,
        lilypad: env("LILYPAD_SERVER"),
        identity: env("LILYPAD_IDENTITY").unwrap_or("knellwake.lilypad.key".into()),
    };
    let mut all = std::env::args().skip(1);
    while let Some(k) = all.next() {
        let mut value = || all.next().ok_or(format!("{k} needs a value"));
        let bad = |_| format!("{k}: not a number that fits");
        match k.as_str() {
            "--port" => a.port = value()?.parse().map_err(bad)?,
            "--seats" => a.seats = value()?.parse().map_err(bad)?,
            "--tier" => a.tier = value()?.parse().map_err(bad)?,
            "--behind-proxy" => a.proxy = true,
            "--lilypad-server" => a.lilypad = Some(value()?).filter(|v| !v.trim().is_empty()),
            "--lilypad-identity" => a.identity = value()?,
            "--version" => {
                println!("knell-server {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            _ => return Err(HELP.into()),
        }
    }
    Ok(a)
}

fn run() -> Result<(), String> {
    let a = args()?;
    let content = Content::game().map_err(|e| e.to_string())?;
    let mut seed = [0; 8];
    getrandom::fill(&mut seed).map_err(|e| e.to_string())?;
    let mut world = World::new(content, u64::from_le_bytes(seed));
    world.set_tier(a.tier);
    // (Both kinds of addresses where the system can do that.)
    let listener = TcpListener::bind((Ipv6Addr::UNSPECIFIED, a.port))
        .or_else(|_| TcpListener::bind(("0.0.0.0", a.port)))
        .map_err(|e| format!("port {}: {e}", a.port))?;
    #[allow(unused_mut)]
    let mut doors = vec![Entrance::public(listener, a.proxy)];
    #[cfg(feature = "lilypad")]
    let online = by_code::prepare(&a, &mut doors)?;
    #[cfg(not(feature = "lilypad"))]
    if a.lilypad.is_some() {
        println!("this build can't be joined by a code (--features lilypad); the port works");
    }
    let options = Options {
        seats: a.seats,
        renew: Some(Duration::from_secs(600)),
        log: Some(Arc::new(|line| println!("{line}"))),
    };
    let hub = Hub::start(world, None, doors, options).map_err(|(e, _)| e.to_string())?;
    println!(
        "listening on port {}, {} seats",
        hub.addrs()[0].port(),
        a.seats
    );
    #[cfg(feature = "lilypad")]
    let online = online.map(|o| o.host(hub.addrs()[1], &a));
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    rt.map_err(|e| e.to_string())?
        .block_on(async { tokio::signal::ctrl_c().await.ok() });
    println!("stopping");
    // The goodbyes first, then the way they take.
    hub.stop();
    std::thread::sleep(Duration::from_millis(300));
    #[cfg(feature = "lilypad")]
    drop(online);
    Ok(())
}

#[cfg(feature = "lilypad")]
mod by_code {
    use super::*;
    use lilypad::{Config, HostOptions, Hosting, Lilypad};

    pub struct Online(Lilypad);

    pub fn prepare(a: &Args, doors: &mut Vec<Entrance>) -> Result<Option<Online>, String> {
        let Some(server) = &a.lilypad else {
            return Ok(None);
        };
        let lily = Lilypad::new(Config {
            server: server
                .trim()
                .parse()
                .map_err(|e: lilypad::Error| e.to_string())?,
            game: "knellwake".into(),
            version: knell_protocol::PROTOCOL_VERSION.to_string(),
        })
        .map_err(|e| e.to_string())?;
        let peers = lily.peers();
        let guests = Entrance::guests(Arc::new(move |from| peers.guest_ip(from)));
        doors.push(guests.map_err(|e| e.to_string())?);
        Ok(Some(Online(lily)))
    }

    /// Dropped, it goes offline.
    pub struct Way(Lilypad, Hosting);

    impl Online {
        pub fn host(self, door: std::net::SocketAddr, a: &Args) -> Way {
            let hosting = self.0.host(
                door,
                HostOptions {
                    max_guests: a.seats + 2,
                    identity: Some(a.identity.clone().into()),
                    ..Default::default()
                },
            );
            let (file, wait) = (format!("{}.code", a.identity), Duration::from_secs(20));
            let end = std::time::Instant::now() + wait;
            while hosting.code().is_none() && std::time::Instant::now() < end {
                std::thread::sleep(Duration::from_millis(50));
            }
            match hosting
                .code()
                .map(|c| std::fs::write(&file, format!("{c}\n")))
            {
                Some(Ok(())) => println!("friends can join with the code in {file}"),
                Some(Err(e)) => println!("the code can't be written to {file}: {e}"),
                None => println!("not online yet: {:?}", hosting.status()),
            }
            Way(self.0, hosting)
        }
    }

    impl Drop for Way {
        fn drop(&mut self) {
            let _ = &self.1;
            self.0.shut_down(Duration::from_millis(500));
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
