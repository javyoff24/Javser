# Part 25 — WebSocket

Javser now exposes a dependency-free RFC 6455 WebSocket server API in `javser::backend::websocket`.

## Rust API

- `WebSocketListener::bind(address)` — bind a TCP listener.
- `listener.local_addr()` — inspect the actual bound address.
- `listener.accept()` — accept a client and complete the HTTP Upgrade handshake.
- `listener.serve(handler)` — accept clients continuously and run each handler on its own thread.
- `WebSocketConnection::read_message()` — receive a complete text or binary message; `None` means the peer closed.
- `send_text`, `send_binary`, `ping`, `close` — send messages and control frames.
- `with_max_message_bytes` — set an incoming message size limit.

## Example

Run `cargo run --example part25_websocket`, then connect a WebSocket client to `ws://127.0.0.1:3010`. Send a text message and the server echoes it.

## Protocol and safety

The server validates HTTP/1.x WebSocket upgrades, version 13, the client key, masking, reserved bits, control-frame constraints, UTF-8 text, and message-size limits. It handles ping/pong, close frames, and fragmented messages. The handshake uses the RFC 6455 SHA-1 accept calculation. No external crate or runtime dependency is added.

## Current boundary

This is a public Rust backend API, not yet a source-level `.jvs` callback DSL. The existing HTTP DSL cannot currently express long-lived event handlers. The listener is synchronous and uses one thread per accepted client; TLS should be terminated by a trusted reverse proxy. Async source callbacks, broadcast rooms, and TLS are future work.
