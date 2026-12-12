//! QEMU's human monitor, on the Unix socket the stand-in gave it: never a TCP port (H1).

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::ppm::{self, Image};
use crate::{Error, Result, error};

/// The monitor's prompt, which ends each answer.
const PROMPT: &[u8] = b"(qemu) ";

/// A connection to the monitor.
#[derive(Debug)]
pub struct Monitor {
    stream: UnixStream,
}

impl Monitor {
    /// Connects to the monitor at `socket` and reads its greeting.
    pub fn connect(socket: &Path) -> Result<Self> {
        let stream = UnixStream::connect(socket)
            .map_err(|e| Error(format!("the monitor at {}: {e}", socket.display())))?;
        stream.set_read_timeout(Some(Duration::from_millis(200)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        let mut monitor = Self { stream };
        monitor.answer(Duration::from_secs(5))?;
        Ok(monitor)
    }

    /// Sends `command` and gives the monitor's answer, without its prompt.
    pub fn ask(&mut self, command: &str, limit: Duration) -> Result<String> {
        if command.contains('\n') {
            return error("a monitor command with a line break");
        }
        self.stream.write_all(format!("{command}\n").as_bytes())?;
        self.answer(limit)
    }

    /// Reads until the prompt, or until `limit`.
    fn answer(&mut self, limit: Duration) -> Result<String> {
        let until = Instant::now() + limit;
        let mut got = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            match self.stream.read(&mut buffer) {
                Ok(0) => return error("the monitor closed its socket"),
                Ok(n) => {
                    got.extend_from_slice(&buffer[..n]);
                    if got.ends_with(PROMPT) {
                        got.truncate(got.len() - PROMPT.len());
                        return Ok(String::from_utf8_lossy(&got).into_owned());
                    }
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(e) => return Err(e.into()),
            }
            if Instant::now() >= until {
                return error("the monitor did not answer in time");
            }
        }
    }

    /// The machine's screen now: QEMU writes it to `file`, which is read and then deleted.
    pub fn screen(&mut self, file: &Path) -> Result<Image> {
        let name = file
            .to_str()
            .filter(|n| !n.contains([' ', '"', '\n']))
            .ok_or_else(|| Error(format!("{} cannot be named to the monitor", file.display())))?;
        let _ = std::fs::remove_file(file);
        let said = self.ask(&format!("screendump {name}"), Duration::from_secs(5))?;
        let bytes = std::fs::read(file).map_err(|e| {
            Error(format!(
                "screendump wrote no picture ({e}): {}",
                said.trim()
            ))
        })?;
        let _ = std::fs::remove_file(file);
        ppm::parse(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn asks_and_reads_answers_and_pictures() {
        let folder = crate::system::temporary("monitor").unwrap();
        let socket = folder.join("m.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let picture = folder.join("screen.ppm");
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .write_all(b"QEMU 11.1.3 monitor - type 'help' for more information\r\n(qemu) ")
                .unwrap();
            let mut line = Vec::new();
            let mut byte = [0u8; 1];
            while stream.read(&mut byte).unwrap() == 1 && byte[0] != b'\n' {
                line.push(byte[0]);
            }
            let command = String::from_utf8(line).unwrap();
            let file = command.strip_prefix("screendump ").unwrap();
            std::fs::write(file, Image::filled(2, 2, [1, 2, 3]).to_ppm()).unwrap();
            // The answer comes in two pieces.
            stream.write_all(b"screendump done\r\n(qe").unwrap();
            stream.write_all(b"mu) ").unwrap();
        });
        let mut monitor = Monitor::connect(&socket).unwrap();
        let image = monitor.screen(&picture).unwrap();
        assert_eq!(image, Image::filled(2, 2, [1, 2, 3]));
        assert!(!picture.exists());
        server.join().unwrap();
        assert!(
            monitor
                .ask("info status", Duration::from_millis(300))
                .is_err()
        );
        assert!(
            monitor
                .ask("two\nlines", Duration::from_millis(300))
                .is_err()
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
