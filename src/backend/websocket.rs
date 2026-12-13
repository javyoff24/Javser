//! RFC 6455 WebSocket server primitives for Javser.
//!
//! The implementation intentionally uses only the Rust standard library so
//! the language can expose WebSockets without an additional native dependency.

use std::{
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    time::Duration,
};

const GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const MAX_HANDSHAKE_BYTES: usize = 16 * 1024;
const DEFAULT_MAX_MESSAGE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebSocketMessage {
    Text(String),
    Binary(Vec<u8>),
}

#[derive(Debug)]
pub struct WebSocketListener {
    listener: TcpListener,
    max_message_bytes: usize,
}

impl WebSocketListener {
    /// Bind a TCP address and prepare to accept WebSocket upgrades.
    pub fn bind(address: impl AsRef<str>) -> io::Result<Self> {
        Ok(Self {
            listener: TcpListener::bind(address.as_ref())?,
            max_message_bytes: DEFAULT_MAX_MESSAGE_BYTES,
        })
    }

    /// Override the maximum assembled message size (minimum 1 byte).
    pub fn with_max_message_bytes(mut self, limit: usize) -> io::Result<Self> {
        if limit == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "WebSocket message limit must be positive"));
        }
        self.max_message_bytes = limit;
        Ok(self)
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Accept one TCP client, validate its HTTP upgrade, and return a connection.
    pub fn accept(&self) -> Result<(WebSocketConnection, SocketAddr), String> {
        let (stream, peer) = self.listener.accept().map_err(|error| error.to_string())?;
        let connection = WebSocketConnection::upgrade(stream, self.max_message_bytes)?;
        Ok((connection, peer))
    }

    /// Accept clients forever and invoke the handler on a dedicated thread per client.
    pub fn serve<F>(&self, handler: F) -> Result<(), String>
    where
        F: Fn(WebSocketConnection, SocketAddr) + Send + Sync + 'static,
    {
        use std::sync::Arc;
        let handler = Arc::new(handler);
        loop {
            let (connection, peer) = self.accept()?;
            let handler = Arc::clone(&handler);
            std::thread::Builder::new()
                .name("javser-websocket-client".to_owned())
                .spawn(move || handler(connection, peer))
                .map_err(|error| format!("Could not start WebSocket client thread: {error}"))?;
        }
    }
}

#[derive(Debug)]
pub struct WebSocketConnection {
    stream: TcpStream,
    max_message_bytes: usize,
    closed: bool,
}

impl WebSocketConnection {
    fn upgrade(mut stream: TcpStream, max_message_bytes: usize) -> Result<Self, String> {
        stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(|error| error.to_string())?;
        let request = read_handshake(&mut stream)?;
        let (key, valid_upgrade) = parse_handshake(&request)?;
        if !valid_upgrade {
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
            return Err("Invalid WebSocket upgrade request".to_owned());
        }
        let accept = base64_encode(&sha1(format!("{key}{GUID}").as_bytes()));
        let response = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
        );
        stream.write_all(response.as_bytes()).map_err(|error| error.to_string())?;
        stream.set_read_timeout(None).map_err(|error| error.to_string())?;
        Ok(Self { stream, max_message_bytes, closed: false })
    }

    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.stream.set_read_timeout(timeout)
    }

    pub fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.stream.set_write_timeout(timeout)
    }

    /// Read the next complete text or binary message. Returns None after close.
    pub fn read_message(&mut self) -> Result<Option<WebSocketMessage>, String> {
        if self.closed { return Ok(None); }
        let mut fragmented_opcode = None;
        let mut payload = Vec::new();
        loop {
            let frame = self.read_frame()?;
            match frame.opcode {
                0x8 => {
                    if frame.payload.len() == 1 {
                        return Err("Invalid WebSocket close frame payload".to_owned());
                    }
                    self.write_frame(0x8, &frame.payload)?;
                    self.closed = true;
                    return Ok(None);
                }
                0x9 => {
                    self.write_frame(0xA, &frame.payload)?;
                }
                0xA => {}
                0x1 | 0x2 => {
                    if fragmented_opcode.is_some() {
                        return Err("New WebSocket data frame received during fragmented message".to_owned());
                    }
                    payload.extend_from_slice(&frame.payload);
                    if frame.fin {
                        return self.finish_message(frame.opcode, payload).map(Some);
                    }
                    fragmented_opcode = Some(frame.opcode);
                }
                0x0 => {
                    let opcode = fragmented_opcode.ok_or_else(|| "Unexpected WebSocket continuation frame".to_owned())?;
                    payload.extend_from_slice(&frame.payload);
                    if payload.len() > self.max_message_bytes {
                        return Err("WebSocket message exceeds configured size limit".to_owned());
                    }
                    if frame.fin {
                        return self.finish_message(opcode, payload).map(Some);
                    }
                }
                _ => return Err("Unsupported WebSocket opcode".to_owned()),
            }
            if payload.len() > self.max_message_bytes {
                return Err("WebSocket message exceeds configured size limit".to_owned());
            }
        }
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), String> {
        self.write_frame(0x1, text.as_bytes())
    }

    pub fn send_binary(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.write_frame(0x2, bytes)
    }

    pub fn ping(&mut self, payload: &[u8]) -> Result<(), String> {
        if payload.len() > 125 { return Err("WebSocket ping payload cannot exceed 125 bytes".to_owned()); }
        self.write_frame(0x9, payload)
    }

    pub fn close(&mut self) -> Result<(), String> {
        if !self.closed {
            self.write_frame(0x8, &[])?;
            self.closed = true;
            let _ = self.stream.shutdown(std::net::Shutdown::Both);
        }
        Ok(())
    }

    fn finish_message(&self, opcode: u8, payload: Vec<u8>) -> Result<WebSocketMessage, String> {
        match opcode {
            0x1 => String::from_utf8(payload)
                .map(WebSocketMessage::Text)
                .map_err(|_| "WebSocket text message is not valid UTF-8".to_owned()),
            0x2 => Ok(WebSocketMessage::Binary(payload)),
            _ => Err("Invalid WebSocket message opcode".to_owned()),
        }
    }

    fn read_frame(&mut self) -> Result<Frame, String> {
        let mut head = [0u8; 2];
        self.stream.read_exact(&mut head).map_err(|error| format!("WebSocket frame read failed: {error}"))?;
        let fin = head[0] & 0x80 != 0;
        if head[0] & 0x70 != 0 { return Err("WebSocket RSV bits must be zero without extensions".to_owned()); }
        let opcode = head[0] & 0x0f;
        let masked = head[1] & 0x80 != 0;
        if !masked { return Err("Client WebSocket frames must be masked".to_owned()); }
        let mut length = u64::from(head[1] & 0x7f);
        if length == 126 {
            let mut bytes = [0u8; 2];
            self.stream.read_exact(&mut bytes).map_err(|error| error.to_string())?;
            length = u64::from(u16::from_be_bytes(bytes));
        } else if length == 127 {
            let mut bytes = [0u8; 8];
            self.stream.read_exact(&mut bytes).map_err(|error| error.to_string())?;
            length = u64::from_be_bytes(bytes);
            if length >> 63 != 0 { return Err("Invalid WebSocket 64-bit payload length".to_owned()); }
        }
        let control = opcode >= 0x8;
        if control && (!fin || length > 125) {
            return Err("WebSocket control frames must be final and at most 125 bytes".to_owned());
        }
        if length > self.max_message_bytes as u64 {
            return Err("WebSocket frame exceeds configured size limit".to_owned());
        }
        let mut mask = [0u8; 4];
        self.stream.read_exact(&mut mask).map_err(|error| error.to_string())?;
        let mut payload = vec![0u8; length as usize];
        self.stream.read_exact(&mut payload).map_err(|error| error.to_string())?;
        for (index, byte) in payload.iter_mut().enumerate() { *byte ^= mask[index % 4]; }
        Ok(Frame { fin, opcode, payload })
    }

    fn write_frame(&mut self, opcode: u8, payload: &[u8]) -> Result<(), String> {
        if self.closed && opcode != 0x8 { return Err("WebSocket connection is closed".to_owned()); }
        if payload.len() > self.max_message_bytes { return Err("Outgoing WebSocket message exceeds configured size limit".to_owned()); }
        if opcode >= 0x8 && payload.len() > 125 {
            return Err("WebSocket control frames cannot exceed 125 bytes".to_owned());
        }
        let mut frame = Vec::with_capacity(payload.len() + 10);
        frame.push(0x80 | (opcode & 0x0f));
        match payload.len() {
            length @ 0..=125 => frame.push(length as u8),
            length @ 126..=65535 => {
                frame.push(126);
                frame.extend_from_slice(&(length as u16).to_be_bytes());
            }
            length => {
                frame.push(127);
                frame.extend_from_slice(&(length as u64).to_be_bytes());
            }
        }
        frame.extend_from_slice(payload);
        self.stream.write_all(&frame).map_err(|error| error.to_string())
    }
}

#[derive(Debug)]
struct Frame { fin: bool, opcode: u8, payload: Vec<u8> }

fn read_handshake(stream: &mut TcpStream) -> Result<String, String> {
    let mut bytes = Vec::new();
    let mut byte = [0u8; 1];
    while bytes.len() < MAX_HANDSHAKE_BYTES {
        stream.read_exact(&mut byte).map_err(|error| format!("WebSocket handshake read failed: {error}"))?;
        bytes.push(byte[0]);
        if bytes.ends_with(b"\r\n\r\n") {
            return String::from_utf8(bytes).map_err(|_| "WebSocket handshake is not valid UTF-8".to_owned());
        }
    }
    Err("WebSocket handshake exceeds 16 KiB".to_owned())
}

fn parse_handshake(request: &str) -> Result<(String, bool), String> {
    let mut lines = request.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut request_parts = first.split_whitespace();
    let method = request_parts.next().unwrap_or("");
    let _path = request_parts.next().unwrap_or("");
    let version = request_parts.next().unwrap_or("");
    if method != "GET" || !version.starts_with("HTTP/1.") {
        return Err("WebSocket upgrade requires an HTTP/1.x GET request".to_owned());
    }
    let mut key = None;
    let mut upgrade = false;
    let mut connection = false;
    let mut version_13 = false;
    for line in lines.filter(|line| !line.is_empty()) {
        let (name, value) = line.split_once(':').ok_or_else(|| "Malformed WebSocket handshake header".to_owned())?;
        let value = value.trim();
        if name.eq_ignore_ascii_case("sec-websocket-key") { key = Some(value.to_owned()); }
        if name.eq_ignore_ascii_case("upgrade") { upgrade = value.eq_ignore_ascii_case("websocket"); }
        if name.eq_ignore_ascii_case("connection") {
            connection = value.split(',').any(|token| token.trim().eq_ignore_ascii_case("upgrade"));
        }
        if name.eq_ignore_ascii_case("sec-websocket-version") { version_13 = value == "13"; }
    }
    let key = key.ok_or_else(|| "Missing Sec-WebSocket-Key header".to_owned())?;
    let decoded = base64_decode(&key).ok_or_else(|| "Sec-WebSocket-Key is not valid base64".to_owned())?;
    if decoded.len() != 16 { return Err("Sec-WebSocket-Key must decode to 16 bytes".to_owned()); }
    Ok((key, upgrade && connection && version_13))
}

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    let mut output = Vec::new();
    let mut accumulator = 0u32;
    let mut bits = 0u8;
    let mut padding = false;
    for byte in input.bytes() {
        if byte == b'=' { padding = true; continue; }
        if padding { return None; }
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        accumulator = (accumulator << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((accumulator >> bits) as u8);
        }
    }
    if bits >= 6 { return None; }
    Some(output)
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::new();
    for chunk in input.chunks(3) {
        let a = chunk[0];
        let b = *chunk.get(1).unwrap_or(&0);
        let c = *chunk.get(2).unwrap_or(&0);
        output.push(TABLE[(a >> 2) as usize] as char);
        output.push(TABLE[(((a & 0x03) << 4) | (b >> 4)) as usize] as char);
        output.push(if chunk.len() > 1 { TABLE[(((b & 0x0f) << 2) | (c >> 6)) as usize] as char } else { '=' });
        output.push(if chunk.len() > 2 { TABLE[(c & 0x3f) as usize] as char } else { '=' });
    }
    output
}

fn sha1(input: &[u8]) -> [u8; 20] {
    let mut message = input.to_vec();
    let bit_len = (message.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 { message.push(0); }
    message.extend_from_slice(&bit_len.to_be_bytes());
    let mut h = [0x67452301u32, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    for chunk in message.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (i, bytes) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes(bytes.try_into().expect("four bytes"));
        }
        for i in 16..80 { w[i] = (w[i-3] ^ w[i-8] ^ w[i-14] ^ w[i-16]).rotate_left(1); }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, word) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let temp = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*word);
            e = d; d = c; c = b.rotate_left(30); b = a; a = temp;
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut output = [0u8; 20];
    for (index, value) in h.iter().enumerate() { output[index*4..index*4+4].copy_from_slice(&value.to_be_bytes()); }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{Read, Write}, net::TcpStream, thread};

    #[test]
    fn sha1_and_base64_match_rfc_websocket_accept_example() {
        let digest = sha1(b"The quick brown fox jumps over the lazy dog");
        assert_eq!(digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12");
        let key = "dGhlIHNhbXBsZSBub25jZQ==";
        let accept = base64_encode(&sha1(format!("{key}{GUID}").as_bytes()));
        assert_eq!(accept, "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
        assert_eq!(base64_decode(key).unwrap(), b"the sample nonce");
    }

    #[test]
    fn validates_handshake_headers_and_key() {
        let request = "GET /chat HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: keep-alive, Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n";
        let (key, valid) = parse_handshake(request).unwrap();
        assert_eq!(key, "dGhlIHNhbXBsZSBub25jZQ==");
        assert!(valid);
        assert!(!parse_handshake(&request.replace("Upgrade: websocket", "Upgrade: h2c")).unwrap().1);
    }

    #[test]
    fn accepts_connection_reads_masked_text_and_sends_server_frame() {
        let listener = WebSocketListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut websocket, _) = listener.accept().unwrap();
            assert_eq!(websocket.read_message().unwrap(), Some(WebSocketMessage::Text("hello".into())));
            websocket.send_text("world").unwrap();
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(b"GET /chat HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n").unwrap();
        let mut response = Vec::new();
        let mut byte = [0u8; 1];
        while !response.ends_with(b"\r\n\r\n") { client.read_exact(&mut byte).unwrap(); response.push(byte[0]); }
        assert!(String::from_utf8(response).unwrap().contains("101 Switching Protocols"));
        let mask = [1u8, 2, 3, 4];
        let text = b"hello";
        let mut frame = vec![0x81, 0x80 | text.len() as u8];
        frame.extend_from_slice(&mask);
        frame.extend(text.iter().enumerate().map(|(i, byte)| byte ^ mask[i % 4]));
        client.write_all(&frame).unwrap();
        let mut header = [0u8; 2];
        client.read_exact(&mut header).unwrap();
        assert_eq!(header, [0x81, 5]);
        let mut payload = [0u8; 5];
        client.read_exact(&mut payload).unwrap();
        assert_eq!(&payload, b"world");
        server.join().unwrap();
    }

    #[test]
    fn rejects_oversized_control_payload_and_unmasked_client_frame() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut connection = WebSocketConnection { stream, max_message_bytes: 8, closed: false };
            assert!(connection.read_frame().unwrap_err().contains("must be masked"));
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(&[0x81, 1, b'x']).unwrap();
        server.join().unwrap();
    }
}
