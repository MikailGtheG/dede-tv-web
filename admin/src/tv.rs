//! Remote in the browser: key presses go to dede-remote (press.sock), the
//! live picture comes from dede-live (live.sock), one JPEG per request.
use crate::controls::ACTIONS;
use std::io::{self, Read};
use std::os::unix::net::{UnixDatagram, UnixStream};
use std::path::Path;
use std::time::Duration;

const MAX_FRAME: u64 = 2 * 1024 * 1024;
/// dede-live waits up to 8 s for the next frame (ffmpeg starting).
const FRAME_TIMEOUT: Duration = Duration::from_secs(12);

pub fn press(socket: &Path, action: &str) -> io::Result<()> {
    if !ACTIONS.contains(&action) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let sender = UnixDatagram::unbound()?;
    sender.set_nonblocking(true)?;
    sender.send_to(action.as_bytes(), socket)?;
    Ok(())
}

pub fn frame(socket: &Path) -> io::Result<Vec<u8>> {
    let stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(FRAME_TIMEOUT))?;
    let mut data = Vec::new();
    stream.take(MAX_FRAME + 1).read_to_end(&mut data)?;
    let jpeg = data.starts_with(&[0xff, 0xd8]) && data.ends_with(&[0xff, 0xd9]);
    if !jpeg || data.len() as u64 > MAX_FRAME {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::os::unix::net::UnixListener;

    fn dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dede-tv-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn presses_only_known_actions() {
        let dir = dir("press");
        let socket = dir.join("press.sock");
        let receiver = UnixDatagram::bind(&socket).unwrap();
        press(&socket, "channel-up").unwrap();
        let mut buffer = [0; 64];
        let n = receiver.recv(&mut buffer).unwrap();
        assert_eq!(&buffer[..n], b"channel-up");
        assert!(press(&socket, "rm -rf /").is_err());
        assert!(press(&dir.join("missing.sock"), "ok").is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn frame_must_be_a_jpeg() {
        let dir = dir("frame");
        let socket = dir.join("live.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let server = std::thread::spawn(move || {
            for answer in [&b"\xff\xd8pic\xff\xd9"[..], b"not a picture", b""] {
                let (mut conn, _) = listener.accept().unwrap();
                conn.write_all(answer).unwrap();
            }
        });
        assert_eq!(frame(&socket).unwrap(), b"\xff\xd8pic\xff\xd9");
        assert!(frame(&socket).is_err());
        assert!(frame(&socket).is_err());
        server.join().unwrap();
        assert!(frame(&dir.join("missing.sock")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
