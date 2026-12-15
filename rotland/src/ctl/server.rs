//! The rotctl TCP port: non-blocking accept, polled once per frame. One line in, one reply out, then close.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::time::Duration;

/// Most connections served in one frame (keeps a frame short).
const MAX_PER_FRAME: usize = 8;
/// How long one connection may take to send its line (a `tools/rot.sh` line arrives at once).
const READ_TIMEOUT: Duration = Duration::from_millis(500);

static LISTENER: Mutex<Option<TcpListener>> = Mutex::new(None);

/// Starts listening on 127.0.0.1:`port`. Logs a warning and stays off when the port is taken.
pub fn bind(port: u16) {
    let listener = TcpListener::bind(("127.0.0.1", port)).and_then(|l| {
        l.set_nonblocking(true)?;
        Ok(l)
    });
    match listener {
        Ok(l) => {
            log::info!("rotctl listening on 127.0.0.1:{port}");
            if let Ok(mut guard) = LISTENER.lock() {
                *guard = Some(l);
            }
        }
        Err(e) => log::warn!("rotctl: cannot listen on 127.0.0.1:{port}: {e}"),
    }
}

/// Serves the waiting connections. `handle` turns one line into the reply text.
pub fn poll(handle: &mut dyn FnMut(&str) -> String) {
    let Ok(guard) = LISTENER.lock() else { return };
    let Some(listener) = guard.as_ref() else { return };
    for _ in 0..MAX_PER_FRAME {
        match listener.accept() {
            Ok((stream, _)) => serve(stream, handle),
            Err(_) => break,
        }
    }
}

fn serve(mut stream: TcpStream, handle: &mut dyn FnMut(&str) -> String) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let mut line = String::new();
    if BufReader::new(&stream).read_line(&mut line).is_err() {
        return;
    }
    let reply = handle(line.trim());
    let _ = stream.write_all(format!("{reply}\n").as_bytes());
}
