//! Hands one track's audio to Latent Mixing or Latent Mastering in the browser.
//!
//! The two sibling apps are web apps on `app.latentbeats.com`, so this app cannot
//! put a file into their storage. Instead it serves the file **once**, on the
//! loopback interface only, at an address that carries a random 128-bit token,
//! and opens the sibling with that address. The page fetches the file and loads it
//! like a dropped one. Nothing leaves the machine.
//!
//! The wire contract the sibling apps implement (ARCHITECTURE 8):
//! - The page is opened at `<app>?import=<url-encoded http://127.0.0.1:<port>/<token>>`.
//! - `GET /<token>` answers the audio with `X-Latent-Name` (the file name,
//!   percent-encoded UTF-8) and CORS headers for the page's origin. An `OPTIONS`
//!   preflight is answered too, for browsers that still send one for a request
//!   from a public site to this device.
//! - A token works until one complete download, or for [`SHARE_TTL`] after the
//!   send, whichever is first.
//!
//! Only the sibling apps' origin may fetch (plus the siblings' local test server in
//! a debug build), and only with a `Host` naming this listener, which turns away a
//! page that rebinds its own domain to 127.0.0.1.
//!
//! A minimal HTTP/1.1 server on `std::net` rather than a framework: one route, one
//! response per connection, and no new dependency for a protocol this small.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// How long a sent track stays fetchable if the page never asks for it.
pub const SHARE_TTL: Duration = Duration::from_secs(10 * 60);

/// The largest request head read before giving up: a browser's GET is well under it.
const MAX_HEAD: usize = 16 * 1024;

/// The sibling apps' origin. Their addresses live in `sendto::target_url`.
const SIBLING_ORIGIN: &str = "https://app.latentbeats.com";

/// latent-mixing's `scripts/serve-one-origin.mjs`, which serves both siblings
/// locally the way production does. Allowed only in a debug build.
const DEV_SIBLING_ORIGIN: &str = "http://localhost:8790";

fn origin_allowed(origin: &str) -> bool {
    origin == SIBLING_ORIGIN || (cfg!(debug_assertions) && origin == DEV_SIBLING_ORIGIN)
}

struct Share {
    path: PathBuf,
    name: String,
    expires: Instant,
}

type Shares = Arc<Mutex<HashMap<String, Share>>>;

struct Running {
    port: u16,
    shares: Shares,
}

/// Managed Tauri state: the listener starts on the first send and then serves
/// for the life of the app.
#[derive(Default)]
pub struct LocalShare {
    running: Mutex<Option<Running>>,
}

impl LocalShare {
    /// Makes `path` fetchable once, under `name`, and returns the address to fetch
    /// it from (`http://127.0.0.1:<port>/<token>`).
    pub fn share(&self, path: PathBuf, name: String) -> io::Result<String> {
        let mut running = self.running.lock().unwrap_or_else(|e| e.into_inner());
        if running.is_none() {
            *running = Some(start()?);
        }
        let Some(run) = running.as_ref() else {
            unreachable!("started above");
        };
        let token = uuid::Uuid::new_v4().simple().to_string();
        let now = Instant::now();
        let mut shares = run.shares.lock().unwrap_or_else(|e| e.into_inner());
        shares.retain(|_, s| s.expires > now);
        shares.insert(
            token.clone(),
            Share {
                path,
                name,
                expires: now + SHARE_TTL,
            },
        );
        Ok(format!("http://127.0.0.1:{}/{token}", run.port))
    }
}

fn start() -> io::Result<Running> {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))?;
    let port = listener.local_addr()?.port();
    let shares: Shares = Arc::default();
    let served = Arc::clone(&shares);
    thread::Builder::new()
        .name("localshare".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let shares = Arc::clone(&served);
                // One thread per connection: a stalled page must not hold up the next.
                let _ = thread::Builder::new()
                    .name("localshare-conn".into())
                    .spawn(move || {
                        if let Err(e) = serve(stream, port, &shares) {
                            log::debug!("localshare: connection ended early: {e}");
                        }
                    });
            }
        })?;
    Ok(Running { port, shares })
}

/// A parsed request head. Header names are lower-cased.
#[derive(Debug, PartialEq, Eq)]
struct Request {
    method: String,
    path: String,
    headers: HashMap<String, String>,
}

/// Parses a request head (everything before the blank line). `None` for anything
/// that is not a well-formed HTTP/1.x request line.
fn parse_head(head: &str) -> Option<Request> {
    let mut lines = head.split("\r\n");
    let mut parts = lines.next()?.split(' ');
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    if !parts.next()?.starts_with("HTTP/1.") || parts.next().is_some() {
        return None;
    }
    let mut headers = HashMap::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (name, value) = line.split_once(':')?;
        headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
    }
    Some(Request {
        method,
        path,
        headers,
    })
}

/// What a request gets, decided without touching the socket or the disk.
#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Preflight { origin: String },
    Serve { origin: String, token: String },
    Refuse(u16),
}

fn decide(req: &Request, port: u16, live_token: impl Fn(&str) -> bool) -> Decision {
    let host_ok = req
        .headers
        .get("host")
        .is_some_and(|h| h == &format!("127.0.0.1:{port}"));
    if !host_ok {
        return Decision::Refuse(421);
    }
    let Some(origin) = req.headers.get("origin").filter(|o| origin_allowed(o)) else {
        return Decision::Refuse(403);
    };
    let origin = origin.clone();
    match req.method.as_str() {
        "OPTIONS" => Decision::Preflight { origin },
        "GET" => {
            let token = req.path.strip_prefix('/').unwrap_or("");
            if is_token(token) && live_token(token) {
                Decision::Serve {
                    origin,
                    token: token.to_string(),
                }
            } else {
                Decision::Refuse(404)
            }
        }
        _ => Decision::Refuse(405),
    }
}

fn is_token(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The headers every answer to an allowed origin carries.
fn cors_headers(origin: &str) -> String {
    format!(
        "Access-Control-Allow-Origin: {origin}\r\nVary: Origin\r\n\
         Cross-Origin-Resource-Policy: cross-origin\r\nCache-Control: no-store\r\n"
    )
}

/// The `Content-Type` for a track file, by extension.
fn content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("flac") => "audio/flac",
        Some("wav") => "audio/wav",
        Some("mp3") => "audio/mpeg",
        Some("ogg") => "audio/ogg",
        Some("opus") => "audio/opus",
        Some("m4a") => "audio/mp4",
        _ => "application/octet-stream",
    }
}

/// Percent-encodes everything but RFC 3986's unreserved characters.
pub fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn read_head(stream: &mut TcpStream) -> io::Result<Option<String>> {
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            return Ok(String::from_utf8(buf[..end].to_vec()).ok());
        }
        if buf.len() > MAX_HEAD {
            return Ok(None);
        }
    }
}

fn status_line(code: u16) -> &'static str {
    match code {
        200 => "200 OK",
        204 => "204 No Content",
        400 => "400 Bad Request",
        403 => "403 Forbidden",
        404 => "404 Not Found",
        405 => "405 Method Not Allowed",
        421 => "421 Misdirected Request",
        _ => "500 Internal Server Error",
    }
}

fn serve(mut stream: TcpStream, port: u16, shares: &Shares) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(60)))?;
    let Some(req) = read_head(&mut stream)?.as_deref().and_then(parse_head) else {
        return refuse(&mut stream, 400, None);
    };
    // A refusal the page may read (404: already picked up, or expired) carries the
    // CORS headers too; without them the page sees only a network error.
    let readable_by = req
        .headers
        .get("origin")
        .filter(|o| origin_allowed(o))
        .cloned();
    let now = Instant::now();
    let decision = decide(&req, port, |token| {
        let shares = shares.lock().unwrap_or_else(|e| e.into_inner());
        shares.get(token).is_some_and(|s| s.expires > now)
    });
    match decision {
        Decision::Refuse(code @ (403 | 421)) => refuse(&mut stream, code, None),
        Decision::Refuse(code) => refuse(&mut stream, code, readable_by.as_deref()),
        Decision::Preflight { origin } => {
            let head = format!(
                "HTTP/1.1 {}\r\n{}Access-Control-Allow-Methods: GET\r\n\
                 Access-Control-Allow-Private-Network: true\r\nAccess-Control-Max-Age: 60\r\n\
                 Content-Length: 0\r\nConnection: close\r\n\r\n",
                status_line(204),
                cors_headers(&origin)
            );
            stream.write_all(head.as_bytes())
        }
        Decision::Serve { origin, token } => {
            let (path, name) = {
                let shares = shares.lock().unwrap_or_else(|e| e.into_inner());
                match shares.get(&token) {
                    Some(s) => (s.path.clone(), s.name.clone()),
                    None => return refuse(&mut stream, 404, Some(&origin)),
                }
            };
            let Ok(mut file) = File::open(&path) else {
                return refuse(&mut stream, 404, Some(&origin));
            };
            let len = file.metadata()?.len();
            let head = format!(
                "HTTP/1.1 {}\r\n{}Access-Control-Expose-Headers: X-Latent-Name\r\n\
                 X-Latent-Name: {}\r\nContent-Type: {}\r\nContent-Length: {len}\r\n\
                 Connection: close\r\n\r\n",
                status_line(200),
                cors_headers(&origin),
                percent_encode(&name),
                content_type(&path)
            );
            stream.write_all(head.as_bytes())?;
            let sent = io::copy(&mut file, &mut stream)?;
            stream.flush()?;
            if sent == len {
                // Delivered: the address stops working.
                shares
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&token);
            }
            Ok(())
        }
    }
}

fn refuse(stream: &mut TcpStream, code: u16, origin: Option<&str>) -> io::Result<()> {
    let head = format!(
        "HTTP/1.1 {}\r\n{}Content-Length: 0\r\nConnection: close\r\n\r\n",
        status_line(code),
        origin.map(cors_headers).unwrap_or_default()
    );
    stream.write_all(head.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(method: &str, path: &str, headers: &[(&str, &str)]) -> Request {
        Request {
            method: method.into(),
            path: path.into(),
            headers: headers
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }

    const TOKEN: &str = "0123456789abcdef0123456789abcdef";

    /// Protects: the head parser reads what a browser sends and refuses what is
    /// not an HTTP/1.x request line.
    #[test]
    fn test_parse_head_reads_a_browser_get() {
        let req = parse_head(
            "GET /abc HTTP/1.1\r\nHost: 127.0.0.1:5000\r\nOrigin: https://app.latentbeats.com",
        )
        .unwrap();
        assert_eq!(req.method, "GET");
        assert_eq!(req.path, "/abc");
        assert_eq!(req.headers["host"], "127.0.0.1:5000");
        assert_eq!(req.headers["origin"], "https://app.latentbeats.com");
        assert!(parse_head("GET /abc").is_none());
        assert!(parse_head("GET /abc SPDY/3").is_none());
        assert!(parse_head("GET /abc HTTP/1.1\r\nno colon here").is_none());
    }

    /// Protects: only the sibling apps' origin gets the file, and only through a
    /// Host naming this listener -- a page elsewhere, or one that rebinds its own
    /// domain to 127.0.0.1, is turned away even holding a live token.
    #[test]
    fn test_decide_admits_only_the_siblings_through_this_host() {
        let live = |t: &str| t == TOKEN;
        let path = format!("/{TOKEN}");
        let ok = request(
            "GET",
            &path,
            &[("host", "127.0.0.1:5000"), ("origin", SIBLING_ORIGIN)],
        );
        assert_eq!(
            decide(&ok, 5000, live),
            Decision::Serve {
                origin: SIBLING_ORIGIN.into(),
                token: TOKEN.into()
            }
        );
        let elsewhere = request(
            "GET",
            &path,
            &[
                ("host", "127.0.0.1:5000"),
                ("origin", "https://evil.example"),
            ],
        );
        assert_eq!(decide(&elsewhere, 5000, live), Decision::Refuse(403));
        let no_origin = request("GET", &path, &[("host", "127.0.0.1:5000")]);
        assert_eq!(decide(&no_origin, 5000, live), Decision::Refuse(403));
        let rebound = request(
            "GET",
            &path,
            &[("host", "evil.example:5000"), ("origin", SIBLING_ORIGIN)],
        );
        assert_eq!(decide(&rebound, 5000, live), Decision::Refuse(421));
    }

    /// Protects: an unknown, expired or malformed token is a 404, a preflight is
    /// answered, and nothing but GET and OPTIONS is.
    #[test]
    fn test_decide_routes() {
        let h = [("host", "127.0.0.1:5000"), ("origin", SIBLING_ORIGIN)];
        let none = |_: &str| false;
        let path = format!("/{TOKEN}");
        assert_eq!(
            decide(&request("GET", &path, &h), 5000, none),
            Decision::Refuse(404)
        );
        assert_eq!(
            decide(&request("GET", "/../secret", &h), 5000, |_| true),
            Decision::Refuse(404)
        );
        assert_eq!(
            decide(&request("OPTIONS", &path, &h), 5000, none),
            Decision::Preflight {
                origin: SIBLING_ORIGIN.into()
            }
        );
        assert_eq!(
            decide(&request("POST", &path, &h), 5000, |_| true),
            Decision::Refuse(405)
        );
    }

    /// Protects: the dev origin works in the debug builds tests run in, and the
    /// production origin always does.
    #[test]
    fn test_origin_allowed() {
        assert!(origin_allowed(SIBLING_ORIGIN));
        assert_eq!(origin_allowed(DEV_SIBLING_ORIGIN), cfg!(debug_assertions));
        assert!(!origin_allowed("https://app.latentbeats.com.evil.example"));
    }

    #[test]
    fn test_percent_encode_and_content_type() {
        assert_eq!(percent_encode("Night Drive.flac"), "Night%20Drive.flac");
        assert_eq!(percent_encode("Café/x"), "Caf%C3%A9%2Fx");
        assert_eq!(content_type(Path::new("a/b.FLAC")), "audio/flac");
        assert_eq!(content_type(Path::new("a/b.mp3")), "audio/mpeg");
        assert_eq!(content_type(Path::new("a/b")), "application/octet-stream");
    }

    fn http(port: u16, raw: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(raw.as_bytes()).unwrap();
        let mut out = Vec::new();
        s.read_to_end(&mut out).unwrap();
        String::from_utf8_lossy(&out).into_owned()
    }

    /// Protects: the real listener serves the file with the headers the sibling
    /// apps read, exactly once.
    #[test]
    fn test_share_serves_the_file_once_over_loopback() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("tr-0001.flac");
        std::fs::write(&file, b"fLaC-bytes").unwrap();
        let share = LocalShare::default();
        let url = share
            .share(file.clone(), "Night Drive.flac".into())
            .unwrap();
        let rest = url.strip_prefix("http://127.0.0.1:").unwrap();
        let (port, token) = rest.split_once('/').unwrap();
        let port: u16 = port.parse().unwrap();
        assert!(is_token(token));

        let get = format!(
            "GET /{token} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {SIBLING_ORIGIN}\r\n\r\n"
        );
        let first = http(port, &get);
        assert!(first.starts_with("HTTP/1.1 200 OK\r\n"), "{first}");
        assert!(first.contains(&format!(
            "Access-Control-Allow-Origin: {SIBLING_ORIGIN}\r\n"
        )));
        assert!(first.contains("X-Latent-Name: Night%20Drive.flac\r\n"));
        assert!(first.contains("Content-Type: audio/flac\r\n"));
        assert!(first.ends_with("\r\n\r\nfLaC-bytes"));

        let second = http(port, &get);
        assert!(second.starts_with("HTTP/1.1 404"), "{second}");
        // Readable by the page, so it can say "already picked up".
        assert!(second.contains(&format!(
            "Access-Control-Allow-Origin: {SIBLING_ORIGIN}\r\n"
        )));
        let stranger = format!(
            "GET /{token} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: https://evil.example\r\n\r\n"
        );
        let refused = http(port, &stranger);
        assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");
        assert!(!refused.contains("Access-Control-Allow-Origin"));

        // A second share reuses the running listener.
        let again = share.share(file, "x.flac".into()).unwrap();
        assert!(again.starts_with(&format!("http://127.0.0.1:{port}/")));
    }
}
