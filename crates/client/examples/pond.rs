//! A Lilypad server on this computer alone, to try out online play: `pond FILE` writes its address to the file and runs until
//! it is killed. For the game: `LILYPAD_SERVER=$(cat FILE)`.

use std::path::Path;

fn main() -> Result<(), String> {
    let file = std::env::args()
        .nth(1)
        .ok_or("where to write the address?")?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let key = lilypad::identity(&Path::new(&file).with_extension("key"));
    let key = key.map_err(|e| e.to_string())?;
    rt.block_on(async {
        for _ in 0..20 {
            // (The port has to be free for TCP and UDP.)
            let any = ([127, 0, 0, 1], 0).into();
            let config = lilypad_server::Config::new(any, key.clone());
            if let Ok(s) = lilypad_server::Server::start(config).await {
                let address = s.address("127.0.0.1").to_string();
                std::fs::write(&file, address).map_err(|e| e.to_string())?;
                std::future::pending::<()>().await;
            }
        }
        Err("no port is free".to_owned())
    })
}
