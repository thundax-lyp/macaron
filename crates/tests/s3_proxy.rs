//! Loopback-only fault injection. Keep signed headers and bodies in memory.
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    time::Duration,
};
pub fn read(stream: &TcpStream) -> Option<(String, String, Vec<u8>)> {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    if line.is_empty() {
        return None;
    }
    let mut headers = line.clone();
    let mut size = 0;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        if header == "\r\n" {
            break;
        }
        assert!(!header.is_empty());
        if let Some(v) = header.to_ascii_lowercase().strip_prefix("content-length: ") {
            size = v.trim().parse().unwrap()
        }
        headers.push_str(&header);
    }
    let mut body = vec![0; size];
    reader.read_exact(&mut body).unwrap();

    Some((line, headers, body))
}
pub fn forward(upstream: &str, headers: &str, body: &[u8]) -> Vec<u8> {
    let mut dest = TcpStream::connect(upstream).unwrap();
    dest.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    dest.write_all(headers.as_bytes()).unwrap();
    dest.write_all(b"connection: close\r\n\r\n").unwrap();
    dest.write_all(body).unwrap();
    let mut result = Vec::new();
    dest.read_to_end(&mut result).unwrap();

    result
}
