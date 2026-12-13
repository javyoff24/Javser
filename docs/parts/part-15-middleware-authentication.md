# Part 15 — Middleware and Authentication

Part 15 adds an ordered middleware chain to the Javser HTTP server. Middleware runs before route dispatch. Every configured middleware must approve the request; the first rejection ends the pipeline.

## Source syntax

Secrets are read from environment variables rather than written into source files:

```javser
server 127.0.0.1:3000 {
    middleware api_key "x-api-key" env JAVSER_API_KEY
    middleware bearer env JAVSER_BEARER_TOKEN
    middleware require_header "x-client" "web"
    get "/" => "Authenticated"
    post "/echo" => echo
}
```

- `api_key` compares a configured request header with an environment-provided secret. Failure returns HTTP 401.
- `bearer` validates the `Authorization: Bearer <token>` header. Failure returns HTTP 401.
- `require_header` checks that a header has an exact configured value. Failure returns HTTP 403.

Set secrets before validating or starting the server:

```sh
export JAVSER_API_KEY="replace-with-a-long-random-key"
export JAVSER_BEARER_TOKEN="replace-with-a-separate-long-random-token"
cargo run -- check-server examples/part15_middleware.jvs
cargo run -- serve examples/part15_middleware.jvs
```

Requests must pass every configured middleware. For the example above, send all three headers:

```sh
curl -H "x-api-key: $JAVSER_API_KEY" \
     -H "Authorization: Bearer $JAVSER_BEARER_TOKEN" \
     -H "x-client: web" \
     http://127.0.0.1:3000/
```

## Rust API

Middleware can also be assembled programmatically:

```rust
use javser::backend::middleware::MiddlewareChain;
use javser::backend::{HttpRequest, ServerConfig};

let mut chain = MiddlewareChain::new();
chain.api_key("x-api-key", "secret-from-a-secret-store");
chain.bearer_token("another-token");
chain.require_header("x-client", "web");
```

The public `MiddlewareChain::authorize(&HttpRequest)` returns `None` when all checks pass, or an HTTP response describing the rejection. `ServerConfig` owns a middleware chain, and its `handle` method applies it before routing.

## Security notes

- Never commit real API keys or bearer tokens to source control.
- Use long, randomly generated secrets and protect environment variables.
- Authentication secrets are compared without early exit on the first differing byte.
- This HTTP server still uses plain HTTP. Do not send credentials over an untrusted network; TLS termination must be provided by a trusted reverse proxy until native HTTPS is implemented.
- This milestone does not implement user accounts, password hashing, JWT issuance/refresh, OAuth, role-based access control, rate limiting, or persistent sessions.
- The synchronous server continues to handle one connection at a time.

## Tests

```sh
cargo test --lib backend
cargo test --lib backend::middleware
cargo run -- check-server examples/part15_middleware.jvs
```
