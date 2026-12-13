# Part 13 — Backend API and HTTP Server

Part 13 adds a runnable HTTP server to Javser using Rust's standard networking library. It does not require a third-party web framework or an additional Cargo dependency.

## Source syntax

Create a `.jvs` file:

```javser
server 127.0.0.1:3000 {
    get "/" => "Hello from Javser"
    get "/health" => json "{\"ok\":true,\"service\":\"javser\"}"
    post "/echo" => echo
    post "/users" status 201 => json "{\"created\":true}"
}
```

Start the server:

```sh
cargo run -- serve examples/part13_http_server.jvs
```

The server prints its listening address. Open `http://127.0.0.1:3000/` or test the routes:

```sh
curl http://127.0.0.1:3000/
curl http://127.0.0.1:3000/health
curl -X POST http://127.0.0.1:3000/echo \
  -H "Content-Type: application/json" \
  -d '{"name":"Javser"}'
curl -i -X POST http://127.0.0.1:3000/users
```

## Route behavior

- `get "/path" => "text"` returns UTF-8 plain text.
- `get "/path" => json "{...}"` returns validated JSON with an application/json content type.
- `post "/path" => echo` returns the POST request body and preserves its Content-Type header.
- `status 201` sets a route's HTTP response status. Status codes from 200 through 599 are accepted.
- Unmatched paths return 404; a known path with the wrong method returns 405.
- Query strings are ignored for route matching, so `/health?full=1` matches `/health`.

## Rust API

The `javser::backend` module exposes `ServerConfig::parse`, `parse_server`, `ServerConfig::handle`, `serve_source`, `serve_file`, and `serve`. The request and response structures can also be used to test routing without opening a socket.

## Current boundaries

This is an initial, deliberately small HTTP server, not yet a complete web framework. It supports GET and POST, exact paths, static text/JSON responses, and request-body echo. It currently handles one connection at a time, uses HTTP/1.x with connection-close responses, limits each request to 1 MiB, and does not support TLS/HTTPS, chunked transfer encoding, keep-alive, route parameters, middleware, dynamic access to request fields from Javser expressions, database integration, or asynchronous handlers. Bind to `127.0.0.1` for local development; binding to `0.0.0.0` exposes the server on network interfaces and should be done only when intended.

## Tests

```sh
cargo test --lib backend
cargo run -- check-server examples/part13_http_server.jvs
cargo build --release
```
