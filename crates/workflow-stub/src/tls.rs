//! TLS by an `openssl s_server` of its own for each connection, which the stub hands the client's
//! bytes and is handed what they say.

use std::io;
use std::net::{Shutdown, TcpStream};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// The end of a client's encrypted connection: what it says is read from `output`, what it is told
/// written to `input`.
pub struct Connection {
    client: TcpStream,
    server: Child,
    socket: PathBuf,
    from_client: JoinHandle<()>,
    to_client: JoinHandle<()>,
    pub input: ChildStdin,
    pub output: ChildStdout,
}

/// Copies `from` to `to` until it ends, then tells `to` so.
fn carried(
    mut from: impl io::Read + Send + 'static,
    mut to: impl Ends + Send + 'static,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let _ = io::copy(&mut from, &mut to);
        to.end();
    })
}

trait Ends: io::Write {
    fn end(&self);
}

impl Ends for TcpStream {
    fn end(&self) {
        let _ = self.shutdown(Shutdown::Write);
    }
}

impl Ends for UnixStream {
    fn end(&self) {
        let _ = self.shutdown(Shutdown::Write);
    }
}

impl Connection {
    /// Meets `client` with the certificate and key in `folder`'s cert.pem.
    pub fn accept(client: TcpStream, folder: &Path) -> io::Result<Connection> {
        static NUMBER: AtomicUsize = AtomicUsize::new(0);
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let socket = folder.join(format!("tls-{number}.sock"));
        let certificate = folder.join("cert.pem");
        let mut server = Command::new("openssl")
            .args(["s_server", "-quiet", "-naccept", "1", "-unlink", "-unix"])
            .arg(&socket)
            .arg("-cert")
            .arg(&certificate)
            .arg("-key")
            .arg(&certificate)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let piped = server.stdin.take().zip(server.stdout.take());
        let (input, output) = piped.ok_or_else(|| io::Error::other("openssl has no pipes"))?;
        let mut tries = 0;
        let inner = loop {
            match UnixStream::connect(&socket) {
                Ok(inner) => break inner,
                Err(error) if tries == 1000 => return Err(error),
                Err(_) => thread::sleep(Duration::from_millis(5)),
            }
            tries += 1;
        };
        Ok(Connection {
            from_client: carried(client.try_clone()?, inner.try_clone()?),
            to_client: carried(inner, client.try_clone()?),
            client,
            server,
            socket,
            input,
            output,
        })
    }

    /// Ends the connection: once the client has, so that it is given all it was told, or at once.
    pub fn end(mut self, at_once: bool) {
        if at_once {
            let _ = self.client.shutdown(Shutdown::Both);
        }
        let _ = self.from_client.join();
        let _ = self.server.kill();
        let _ = self.server.wait();
        let _ = self.to_client.join();
        let _ = std::fs::remove_file(&self.socket);
    }
}
