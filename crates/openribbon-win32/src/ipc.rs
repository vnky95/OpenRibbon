use crate::hooks::PlatformEvent;
use openribbon_core::Command;
use std::io::{BufRead, BufReader};
use std::os::windows::io::FromRawHandle;
use std::sync::mpsc::Sender;
use windows::core::PCWSTR;
use windows::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows::Win32::Storage::FileSystem::PIPE_ACCESS_INBOUND;
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE,
    PIPE_WAIT,
};

pub const PIPE_NAME: &str = r"\\.\pipe\openribbon-ipc";

pub fn spawn_ipc_server(tx: Sender<PlatformEvent>) {
    std::thread::spawn(move || {
        let wide: Vec<u16> = PIPE_NAME.encode_utf16().chain(std::iter::once(0)).collect();
        loop {
            unsafe {
                let handle = CreateNamedPipeW(
                    PCWSTR(wide.as_ptr()),
                    PIPE_ACCESS_INBOUND,
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                    1,
                    0,
                    4096,
                    0,
                    None,
                );
                if handle == INVALID_HANDLE_VALUE {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    continue;
                }
                let connected = ConnectNamedPipe(handle, None).is_ok();
                if connected {
                    let file = std::fs::File::from_raw_handle(handle.0 as _);
                    let reader = BufReader::new(file);
                    for line in reader.lines().map_while(Result::ok) {
                        if let Ok(cmd) = serde_json::from_str::<Command>(&line) {
                            let _ = tx.send(PlatformEvent::Command(cmd));
                        }
                    }
                    // `file` drop closes the handle; no DisconnectNamedPipe needed after drop.
                } else {
                    let _ = DisconnectNamedPipe(handle);
                }
            }
        }
    });
}
