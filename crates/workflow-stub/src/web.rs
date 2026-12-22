//! The web and a SearXNG as the web commands meet them. A page is a file of FOLDER/pages holding the
//! whole answer; `/to`, `/loop`, `/slow` and `/host` are made here, and so are a search's results.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::http::{Answer, Request, listen};

/// Serves until it is stopped, the folder's web.log a line for each request: the address and port
/// of this machine it reached, the host it named and its path.
pub fn serve(folder: &Path) -> Result<(), String> {
    let (sites, engine) = (folder.to_path_buf(), folder.to_path_buf());
    thread::spawn(move || listen(8080, move |stream| one(stream, &engine, true)));
    listen(80, move |stream| one(stream, &sites, false))
}

fn one(mut stream: TcpStream, folder: &Path, engine: bool) -> io::Result<()> {
    let Some(request) = Request::read(&mut stream)? else {
        return Ok(());
    };
    let reached = stream.local_addr()?;
    let host = request.header("host").unwrap_or("-").to_owned();
    let log = OpenOptions::new()
        .append(true)
        .create(true)
        .open(folder.join("web.log"));
    writeln!(log?, "{reached} {host} {}", request.target)?;
    let made = if engine {
        searched(&request)
    } else {
        made(&request, &host)
    };
    match made {
        Some(answer) => answer.write(&mut stream),
        None => stream.write_all(&page(folder, &request.path)),
    }
}

/// The page's file as it is, or an answer that there is none.
fn page(folder: &Path, path: &str) -> Vec<u8> {
    let name = path.trim_start_matches('/').replace('/', "_");
    let file: PathBuf = folder.join("pages").join(name);
    let none = b"HTTP/1.1 404 Stub\r\nContent-Type: text/html\r\nConnection: close\r\n\r\n<p>Not here.</p>";
    fs::read(file).unwrap_or_else(|_| none.to_vec())
}

/// What is no file: being sent on, once or for ever, a minute's silence, and who asks.
fn made(request: &Request, host: &str) -> Option<Answer> {
    let sent_to = |status, to: &str| Answer {
        status,
        headers: vec![("Location".to_owned(), to.to_owned())],
        body: Vec::new(),
    };
    match request.path.as_str() {
        "/to" => Some(sent_to(302, request.field("url").unwrap_or_default())),
        "/loop" => Some(sent_to(301, "/loop")),
        "/slow" => {
            thread::sleep(Duration::from_secs(60));
            None
        }
        "/host" => {
            let by = request.header("user-agent").unwrap_or("-");
            Some(Answer {
                status: 200,
                headers: vec![("Content-Type".to_owned(), "text/plain".to_owned())],
                body: format!("asked as {host} by {by}\n").into_bytes(),
            })
        }
        _ => None,
    }
}

/// A search answered by its words: "nothing" finds none, "blocked" meets engines that stay silent,
/// "asked" gives the query back, any other finds an address that is no page and fourteen that are.
fn searched(request: &Request) -> Option<Answer> {
    let asked = request.field("q").unwrap_or_default();
    let (mut results, mut silent) = (Vec::new(), json!([]));
    if request.field("format") != Some("json") {
        return Some(Answer {
            status: 403,
            ..Answer::default()
        });
    }
    if asked.contains("blocked") {
        silent = json!([["duckduckgo", "CAPTCHA"], ["brave", "too many requests"]]);
    } else if asked.contains("asked") {
        results.push(json!({"url": "https://example.org/", "title": asked, "content": null}));
    } else if !asked.contains("nothing") {
        results.push(json!({"url": "ftp://example.org/x", "title": "No page", "content": ""}));
        results.extend((1..15).map(found));
    }
    let body = json!({"query": asked, "results": results, "unresponsive_engines": silent});
    Some(Answer {
        status: 200,
        headers: vec![("Content-Type".to_owned(), "application/json".to_owned())],
        body: body.to_string().into_bytes(),
    })
}

/// The search's `n`th page, a record separator in its title and a long excerpt over two lines.
fn found(n: usize) -> Value {
    json!({
        "url": format!("https://example.org/{n}"),
        "title": format!("Result {n}\u{1e}"),
        "content": format!("Excerpt\n  number {n}. {}", "w ".repeat(600)),
    })
}
