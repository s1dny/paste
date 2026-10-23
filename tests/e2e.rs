//! Runs the paste binary and talks to it over HTTP, as a browser or `curl` would.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

struct Server {
    child: Child,
    port: u16,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start() -> Server {
    start_with(&[])
}

fn start_with(env: &[(&str, &str)]) -> Server {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let child = Command::new(env!("CARGO_BIN_EXE_paste"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("PORT", port.to_string())
        .envs(env.iter().copied())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(Instant::now() < deadline, "server did not start");
        std::thread::sleep(Duration::from_millis(50));
    }
    Server { child, port }
}

/// Returns the status code and body.
fn request(server: &Server, method: &str, path: &str, body: &str) -> (u16, String) {
    request_from(server, None, method, path, body)
}

/// A request as Caddy forwards it for the client at `ip`.
fn request_from(
    server: &Server,
    ip: Option<&str>,
    method: &str,
    path: &str,
    body: &str,
) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", server.port)).unwrap();
    let ip_header = ip
        .map(|ip| format!("CF-Connecting-IP: {ip}\r\n"))
        .unwrap_or_default();
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n{ip_header}\
         Content-Type: text/plain\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let (head, body) = response.split_once("\r\n\r\n").unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    (status, body.to_string())
}

fn create(server: &Server, path: &str, content: &str) -> String {
    let (status, body) = request(server, "POST", path, content);
    assert_eq!(status, 201, "{body}");
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    let id = json["id"].as_str().unwrap().to_string();
    assert_eq!(json["url"], format!("/{id}"));
    id
}

#[test]
fn creates_and_reads_a_paste() {
    let server = start();

    let (status, home) = request(&server, "GET", "/", "");
    assert_eq!(status, 200);
    assert!(home.contains("<html"));
    assert_eq!(request(&server, "GET", "/static/style.css", "").0, 200);

    let content = "fn main() { println!(\"<hi>\"); }";
    let id = create(&server, "/api/paste", content);
    assert_eq!(id.split('.').count(), 2, "{id}");

    let (status, raw) = request(&server, "GET", &format!("/{id}/raw"), "");
    assert_eq!((status, raw.as_str()), (200, content));

    let (status, page) = request(&server, "GET", &format!("/{id}"), "");
    assert_eq!(status, 200);
    assert!(page.contains("&lt;hi&gt;"));

    // Reading does not use the paste up.
    assert_eq!(request(&server, "GET", &format!("/{id}/raw"), "").0, 200);
    assert_eq!(request(&server, "GET", "/no.such/raw", "").0, 404);
}

#[test]
fn burns_a_paste_after_one_read() {
    let server = start();
    let id = create(&server, "/api/paste?burn_after_read=on", "secret");

    let (status, page) = request(&server, "GET", &format!("/{id}"), "");
    assert_eq!(status, 200);
    assert!(!page.contains("secret"));

    let (status, body) = request(&server, "POST", &format!("/{id}/open"), "");
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body).unwrap()["content"],
        "secret"
    );
    assert_eq!(request(&server, "GET", &format!("/{id}/raw"), "").0, 404);
}

#[test]
fn rejects_empty_and_oversized_pastes() {
    let server = start();
    assert_eq!(request(&server, "POST", "/api/paste", "  \n").0, 400);
    let big = "a".repeat(1024 * 1024 + 1);
    assert_eq!(request(&server, "POST", "/api/paste", &big).0, 413);
}

#[test]
fn limits_pastes_per_client_ip() {
    let server = start_with(&[("PASTES_PER_WINDOW", "2")]);
    let create = |ip| request_from(&server, Some(ip), "POST", "/api/paste", "hi").0;

    assert_eq!(create("203.0.113.1"), 201);
    assert_eq!(create("203.0.113.1"), 201);
    let (status, body) = request_from(&server, Some("203.0.113.1"), "POST", "/api/paste", "hi");
    assert_eq!(status, 429, "{body}");
    assert!(body.contains("too many pastes"));

    // Another client is not held back by the first.
    assert_eq!(create("203.0.113.2"), 201);
    // Reading is not limited.
    assert_eq!(
        request_from(&server, Some("203.0.113.1"), "GET", "/", "").0,
        200
    );
}

#[test]
fn refuses_pastes_once_storage_is_full() {
    let server = start_with(&[("MAX_STORED_BYTES", "10")]);

    let kept = create(&server, "/api/paste", "123456");
    let (status, body) = request(&server, "POST", "/api/paste", "12345");
    assert_eq!(status, 507, "{body}");
    assert!(body.contains("storage is full"));

    // What is already stored stays readable.
    let (status, raw) = request(&server, "GET", &format!("/{kept}/raw"), "");
    assert_eq!((status, raw.as_str()), (200, "123456"));

    // Burning a paste frees its space.
    let burned = create(&server, "/api/paste?burn_after_read=on", "1234");
    assert_eq!(
        request(&server, "GET", &format!("/{burned}/raw"), "").0,
        200
    );
    create(&server, "/api/paste", "abcd");
}
