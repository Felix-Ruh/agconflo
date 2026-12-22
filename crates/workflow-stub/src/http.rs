//! HTTP/1.1 as a stub needs it: one request read from a stream and one answer written to it, the
//! connection closed after.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

/// One request: its path and each of its query's fields decoded, its headers' names in lower case.
#[derive(Debug, PartialEq)]
pub struct Request {
    pub method: String,
    pub path: String,
    /// The path and query as they were sent.
    pub target: String,
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// The value of the first field of `fields` named `name`.
fn value<'a>(fields: &'a [(String, String)], name: &str) -> Option<&'a str> {
    let found = fields.iter().find(|(field, _)| field == name);
    found.map(|(_, value)| value.as_str())
}

impl Request {
    /// The request `stream` sends, none where it ends before one is whole.
    pub fn read(stream: &mut impl Read) -> io::Result<Option<Request>> {
        let (mut raw, mut part) = (Vec::new(), [0; 16384]);
        let end = loop {
            if let Some(at) = raw.windows(4).position(|window| window == b"\r\n\r\n") {
                break at;
            }
            match stream.read(&mut part)? {
                0 => return Ok(None),
                read => raw.extend_from_slice(&part[..read]),
            }
        };
        let head = String::from_utf8_lossy(&raw[..end]).into_owned();
        let mut lines = head.split("\r\n");
        let mut first = lines.next().unwrap_or_default().split(' ');
        let (method, target) = (first.next(), first.next());
        let (Some(method), Some(target)) = (method, target) else {
            return Ok(None);
        };
        let headers: Vec<_> = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
            .collect();
        let length = value(&headers, "content-length").and_then(|length| length.parse().ok());
        let mut body = raw.split_off(end + 4);
        while body.len() < length.unwrap_or(0) {
            match stream.read(&mut part)? {
                0 => return Ok(None),
                read => body.extend_from_slice(&part[..read]),
            }
        }
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        Ok(Some(Request {
            method: method.to_owned(),
            path: decoded(path, false),
            target: target.to_owned(),
            query: query
                .split('&')
                .filter(|field| !field.is_empty())
                .map(|field| field.split_once('=').unwrap_or((field, "")))
                .map(|(name, value)| (decoded(name, true), decoded(value, true)))
                .collect(),
            headers,
            body,
        }))
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        value(&self.headers, name)
    }

    pub fn field(&self, name: &str) -> Option<&str> {
        value(&self.query, name)
    }
}

/// `text` with each %XX as its byte, and each + as a blank where `plus` says so.
fn decoded(text: &str, plus: bool) -> String {
    let (bytes, mut out, mut at) = (text.as_bytes(), Vec::new(), 0);
    while at < bytes.len() {
        let hex = bytes
            .get(at + 1..at + 3)
            .and_then(|two| std::str::from_utf8(two).ok());
        let byte = hex.and_then(|two| u8::from_str_radix(two, 16).ok());
        match (bytes[at], byte) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 2;
            }
            (b'+', _) if plus => out.push(b' '),
            (other, _) => out.push(other),
        }
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// One answer: its status, its headers beside its length, and its body.
#[derive(Debug, Default)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Answer {
    pub fn write(&self, stream: &mut impl Write) -> io::Result<()> {
        let mut head = format!("HTTP/1.1 {} Stub\r\n", self.status);
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        let length = self.body.len();
        head.push_str(&format!(
            "Content-Length: {length}\r\nConnection: close\r\n\r\n"
        ));
        stream.write_all(head.as_bytes())?;
        stream.write_all(&self.body)?;
        stream.flush()
    }
}

/// Listens on `port` of every address of the machine and has `handle` serve each connection in a
/// thread of its own; what goes wrong in one ends that one.
pub fn listen(
    port: u16,
    handle: impl Fn(TcpStream) -> io::Result<()> + Send + Sync + 'static,
) -> Result<(), String> {
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))
        .map_err(|error| format!("port {port}: {error}"))?;
    let handle = Arc::new(handle);
    for stream in listener.incoming().flatten() {
        let handle = Arc::clone(&handle);
        thread::spawn(move || handle(stream));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stream giving its bytes three at a time.
    struct Slowly<'a>(&'a [u8]);

    impl Read for Slowly<'_> {
        fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
            let (now, later) = self.0.split_at(self.0.len().min(3));
            into[..now.len()].copy_from_slice(now);
            self.0 = later;
            Ok(now.len())
        }
    }

    #[test]
    fn request_read_in_pieces() {
        let sent = b"POST /a%20b/c+d?q=x+%26%3D+y%C3%A9&empty= HTTP/1.1\r\nHost: h\r\nContent-Length: 5\r\n\r\n{\r\n\r\n";
        let read = Request::read(&mut Slowly(sent)).expect("a read");
        let read = read.expect("a whole request");
        assert_eq!(
            (read.method.as_str(), read.path.as_str()),
            ("POST", "/a b/c+d")
        );
        assert_eq!(read.field("q"), Some("x &= yé"));
        assert_eq!((read.field("empty"), read.field("none")), (Some(""), None));
        assert_eq!(
            (read.header("host"), read.body.as_slice()),
            (Some("h"), &b"{\r\n\r\n"[..])
        );
    }

    #[test]
    fn request_cut_off_is_none() {
        for sent in [
            &b""[..],
            b"GET / HTTP/1.1\r\n",
            b"POST / HTTP/1.1\r\nContent-Length: 9\r\n\r\nfour",
        ] {
            assert_eq!(Request::read(&mut Slowly(sent)).expect("a read"), None);
        }
    }
}
