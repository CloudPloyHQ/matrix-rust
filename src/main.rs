//! cloudploy-matrix-rust: a std-only HTTP server for CloudPloy deploy tests.
use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).expect("bind");
    println!("listening on {port}");
    for stream in listener.incoming().flatten() {
        let mut s = stream;
        let mut buf = [0u8; 1024];
        let _ = s.read(&mut buf);
        let body = "<h1>cloudploy-matrix-rust</h1>";
        let _ = write!(
            s,
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
    }
}
