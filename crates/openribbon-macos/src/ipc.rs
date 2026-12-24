use crate::hooks::PlatformEvent;
use openribbon_core::Command;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixListener;
use std::sync::mpsc::Sender;

pub const SOCKET_PATH: &str = "/tmp/openribbon.sock";

pub fn spawn_ipc_server(tx: Sender<PlatformEvent>) {
    std::thread::spawn(move || {
        let _ = std::fs::remove_file(SOCKET_PATH);
        let Ok(listener) = UnixListener::bind(SOCKET_PATH) else {
            tracing::error!("Failed to bind {SOCKET_PATH}");
            return;
        };
        for stream in listener.incoming().flatten() {
            let reader = BufReader::new(stream);
            for line in reader.lines().map_while(Result::ok) {
                if let Ok(cmd) = serde_json::from_str::<Command>(&line) {
                    let _ = tx.send(PlatformEvent::Command(cmd));
                }
            }
        }
    });
}
