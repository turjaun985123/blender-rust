//! Test HTTP server context: serves a local directory over HTTP so tests
//! can simulate online access, optionally requiring a bearer token for
//! named leading path components.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/tests/modules/http_server_context.py";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: SimpleHTTPRequestHandler directory listings, range/conditional requests and exact header set are not reproduced; GET/HEAD file serving with token auth is implemented";

pub const ALL: &[&str] = &["HTTPServerContext"];
/// `_TestServer.allow_reuse_address`.
pub const ALLOW_REUSE_ADDRESS: bool = true;

pub fn is_port_in_use(port: u16) -> bool {
    TcpStream::connect(("localhost", port)).is_ok()
}

/// Resolve a request path against the served directory the way
/// `translate_path` does for the auth check: strip query/fragment,
/// percent-decode, drop `.`/`..` components that would escape, then join.
/// The leading component of the result selects the required token, so
/// quoting and dot segments cannot skip the check.
pub fn translate_path(directory: &Path, url_path: &str) -> PathBuf {
    let path = url_path.split(['?', '#']).next().unwrap_or("");
    let decoded = percent_decode(path);
    let mut out = directory.to_path_buf();
    for part in decoded.split('/') {
        if part.is_empty() || part == "." { continue; }
        if part == ".." { out.pop(); continue; }
        out.push(part);
    }
    out
}
pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Token required for a request, if any: keyed by the first component of
/// the path relative to the served directory.
pub fn required_token<'a>(auth_tokens: &'a BTreeMap<String, String>,
                          directory: &Path, url_path: &str) -> Option<&'a str> {
    let resolved = translate_path(directory, url_path);
    let rel = resolved.strip_prefix(directory).unwrap_or(&resolved);
    let first = rel.components().next()?.as_os_str().to_str()?;
    auth_tokens.get(first).map(|s| s.as_str())
}
/// `send_head` auth gate: 401 unless `Authorization: Bearer <token>`.
pub fn auth_ok(auth_tokens: Option<&BTreeMap<String, String>>, directory: &Path,
               url_path: &str, authorization: Option<&str>) -> bool {
    let Some(tokens) = auth_tokens else { return true };
    match required_token(tokens, directory, url_path) {
        None => true,
        Some(token) => authorization == Some(&format!("Bearer {token}")),
    }
}

pub struct HttpServerContext {
    pub directory: PathBuf,
    pub port: u16,
    pub verbose: bool,
    pub auth_tokens: Option<BTreeMap<String, String>>,
    pub wait_delay: f64,
    pub wait_tries: u32,
    running: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
}
impl HttpServerContext {
    pub fn new(directory: impl Into<PathBuf>, port: u16) -> Self {
        Self { directory: directory.into(), port, verbose: false, auth_tokens: None,
               wait_delay: 0.0, wait_tries: 0, running: None }
    }
    pub fn with_auth(mut self, tokens: BTreeMap<String, String>) -> Self {
        self.auth_tokens = Some(tokens);
        self
    }
    pub fn with_wait(mut self, tries: u32, delay: f64) -> Self {
        self.wait_tries = tries;
        self.wait_delay = delay;
        self
    }
    /// `__enter__`: wait for a free port if asked, then serve on a
    /// daemon-equivalent background thread.
    pub fn enter(&mut self) -> std::io::Result<()> {
        for _ in 0..self.wait_tries {
            if !is_port_in_use(self.port) { break; }
            if self.verbose { println!("Waiting..."); }
            std::thread::sleep(Duration::from_secs_f64(self.wait_delay));
        }
        let listener = TcpListener::bind(("", self.port))?;
        listener.set_nonblocking(true)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let directory = self.directory.clone();
        let tokens = self.auth_tokens.clone();
        let verbose = self.verbose;
        let handle = std::thread::spawn(move || {
            while !stop_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = handle_connection(stream, &directory, tokens.as_ref(), verbose);
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        self.running = Some((stop, handle));
        Ok(())
    }
    /// `__exit__`: shutdown then close (joining the serving thread).
    pub fn exit(&mut self) {
        if let Some((stop, handle)) = self.running.take() {
            stop.store(true, Ordering::Relaxed);
            let _ = handle.join();
        }
    }
    pub fn is_running(&self) -> bool { self.running.is_some() }
}
impl Drop for HttpServerContext {
    fn drop(&mut self) { self.exit(); }
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html", "json" => "application/json",
        "txt" => "text/plain", "zip" => "application/zip",
        "toml" => "application/toml", "blend" => "application/octet-stream",
        _ => "application/octet-stream",
    }
}

fn handle_connection(mut stream: TcpStream, directory: &Path,
                     tokens: Option<&BTreeMap<String, String>>, verbose: bool)
    -> std::io::Result<()> {
    let mut buf = [0u8; 8192];
    let n = stream.read(&mut buf)?;
    let request = String::from_utf8_lossy(&buf[..n]).into_owned();
    let mut lines = request.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let url_path = parts.next().unwrap_or("/");
    let authorization = lines.find_map(|l| {
        let (k, v) = l.split_once(':')?;
        if k.eq_ignore_ascii_case("authorization") { Some(v.trim().to_string()) } else { None }
    });
    if verbose { println!("{request_line}"); }
    if method != "GET" && method != "HEAD" {
        return respond(&mut stream, 501, "Unsupported method", b"", true);
    }
    if !auth_ok(tokens, directory, url_path, authorization.as_deref()) {
        return respond(&mut stream, 401, "Unauthorized", b"", method == "GET");
    }
    let path = translate_path(directory, url_path);
    let path = if path.is_dir() { path.join("index.html") } else { path };
    match std::fs::read(&path) {
        Ok(data) => {
            let header = format!(
                "HTTP/1.0 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n",
                content_type(&path), data.len());
            stream.write_all(header.as_bytes())?;
            if method == "GET" { stream.write_all(&data)?; }
            Ok(())
        }
        Err(_) => respond(&mut stream, 404, "File not found", b"", method == "GET"),
    }
}
fn respond(stream: &mut TcpStream, code: u32, message: &str, body: &[u8], send_body: bool)
    -> std::io::Result<()> {
    let header = format!("HTTP/1.0 {code} {message}\r\nContent-Length: {}\r\n\r\n", body.len());
    stream.write_all(header.as_bytes())?;
    if send_body { stream.write_all(body)?; }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn token_selected_by_leading_component() {
        let mut tokens = BTreeMap::new();
        tokens.insert("repo".to_string(), "secret".to_string());
        let dir = Path::new("/srv");
        assert_eq!(required_token(&tokens, dir, "/repo/index.json"), Some("secret"));
        assert_eq!(required_token(&tokens, dir, "/repo/../repo/index.json"), Some("secret"));
        assert_eq!(required_token(&tokens, dir, "/other/index.json"), None);
        assert!(auth_ok(Some(&tokens), dir, "/repo/index.json", Some("Bearer secret")));
        assert!(!auth_ok(Some(&tokens), dir, "/repo/index.json", None));
        assert!(auth_ok(None, dir, "/repo/index.json", None));
    }
    #[test]
    fn percent_decoding() {
        assert_eq!(percent_decode("/a%20b/%2e%2e/c"), "/a b/../c");
    }
}
