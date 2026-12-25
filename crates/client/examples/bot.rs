//! A player without a screen, to have company while trying things out:
//!
//! ```text
//! cargo run -p knell-client --example bot -- 127.0.0.1:7717 [SECONDS]
//! LILYPAD_SERVER=... cargo run -p knell-client --example bot -- @FILE [SECONDS]
//! ```
//!
//! `@FILE`: joins with the code that is in this file (a code does not belong on a command line, which
//! every program can read).

use std::time::{Duration, Instant};

use knell_client::net::{Session, Show, server_address};
use knell_protocol::{Sheet, Text};
use knell_sim::{Bot, Content, Hero, Out, Save};

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let to = args.next().ok_or("where to?")?;
    let secs = args
        .next()
        .map_or(Ok(60), |s| s.parse())
        .map_err(|_| "how long?")?;
    let content = Content::game().map_err(|e| e.to_string())?;
    let sheet = Sheet {
        name: Text::new("Bot"),
        level: 1,
        ..Default::default()
    };
    let mut hero = Hero::new(
        content.clone(),
        Save {
            sheet,
            ..Default::default()
        },
        1,
    );
    let mut session = Session::alone(content.clone(), 1, &hero);
    match to.strip_prefix('@') {
        Some(file) => {
            let code = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            let server = server_address(None).ok_or("LILYPAD_SERVER is not set")?;
            session.join_code(&server, &code, false).map_err(|e| e.0)?;
        }
        None => session.join_address(&to),
    }
    let mut bot = Bot::new(1);
    let (end, mut last) = (Instant::now() + Duration::from_secs(secs), Instant::now());
    let mut struck = 0;
    while Instant::now() < end {
        std::thread::sleep(Duration::from_millis(16));
        let dt = last.elapsed().as_secs_f32();
        last = Instant::now();
        let input = bot.think(dt, &content, &hero, &session.mirror);
        for s in session.update(dt, &input, &mut hero) {
            match s {
                Show::Notice(n) => println!("{n:?}"),
                Show::Own(Out::Struck { .. }) => struck += 1,
                Show::Own(Out::Down) => println!("down"),
                _ => {}
            }
        }
    }
    let friends = session.mirror.friends.len();
    println!(
        "{:?}, {struck} blows, {friends} friends here",
        session.state()
    );
    session.quit(Duration::from_millis(500));
    Ok(())
}
