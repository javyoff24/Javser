# Backend Development

Javser is designed with backend programming in mind. The repository includes HTTP server and client modules, database support, middleware-related functionality, WebSocket APIs, security helpers, logging, and configuration.

## Start with an HTTP example

The repository includes a server example:

```bash
cargo run -- check-server examples/part13_http_server.jvs
cargo run -- serve examples/part13_http_server.jvs
```

Read [Part 13 — HTTP Server](part-13-backend-api-http-server.md) for the documented server configuration syntax.

## Data persistence

The Rust implementation includes SQLite support. Start with [Part 14 — Database & SQL](part-14-database-sql.md) and [Part 24 — Source-level Database](part-24-source-database.md).

Use parameterized queries for values supplied by users. Do not build SQL statements by concatenating untrusted input.

## Middleware and security

Explore [middleware and authentication](part-15-middleware-authentication.md), [security](part-26-security.md), and [rate limiting](part-29-rate-limiting.md).

Treat these modules as evolving foundations. Verify which functions are callable from `.jvs` source and which require the Rust host API.

## Operations

For operational concerns, see [logging and monitoring](part-27-logging-monitoring.md) and [configuration management](part-28-configuration-management.md).

## Production checklist

- Validate inputs at the boundary.
- Keep secrets out of source control.
- Use parameterized database queries.
- Configure rate limits appropriate to the service.
- Log errors without exposing credentials or personal data.
- Run tests against the exact release build you intend to deploy.
