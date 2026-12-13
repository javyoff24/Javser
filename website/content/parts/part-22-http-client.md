# Part 22 — HTTP Client

Part 22 introduces a synchronous HTTP client for Rust host integrations. The existing Tokio-based async client remains available under `javser::stdlib::http`; the new API is `javser::http_client`.

## Supported methods

- GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS
- Plain-text request bodies and JSON POST helper
- Response status, body, content type, and headers
- Success-status helper and JSON response parsing in host Rust code
- Configurable request timeout and connection timeout
- HTTP/HTTPS URL validation, redirect limit, and 8 MiB response-body limit

## Rust usage

```rust
use javser::http_client::HttpClient;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HttpClient::new(Duration::from_secs(10))?;
    let response = client.get("https://example.com")?;
    println!("Status: {}", response.status);
    println!("Success: {}", response.is_success());
    println!("{}", response.body);
    Ok(())
}
```

Send JSON:

```rust
let payload = serde_json::json!({"name": "Javser"});
let response = client.post_json("https://example.com/api", &payload)?;
```

Run focused tests with `cargo test --lib http_client`.

## Boundaries

This part exposes the blocking client through the Rust API. Source-level asynchronous networking and non-blocking HTTP calls are reserved for Part 23. The client currently supports UTF-8 text bodies, follows at most 10 redirects, and buffers responses up to 8 MiB. Do not use untrusted URLs in privileged server processes without an application-specific network policy.
