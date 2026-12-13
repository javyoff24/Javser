# Part 29 — API Rate Limiting & Request Protection

Javser's HTTP backend can enforce a fixed-window request quota per remote client IP.

## Server DSL

```javser
server 127.0.0.1:3000 {
    rate_limit 60 per 60
    get "/" => "Hello"
    get "/health" => json "{\"ok\":true}"
}
```

The declaration means at most 60 requests from each client IP in each 60-second window. Once the quota is reached, the server returns HTTP 429 with a JSON error and a `Retry-After` header. It also includes `X-RateLimit-Limit` and `X-RateLimit-Remaining`.

## Rust API

Use `javser::backend::rate_limit::{RateLimitConfig, RateLimiter}`. Construct a validated configuration with `RateLimitConfig::new(max_requests, Duration)`, then call `RateLimiter::check(IpAddr)`. The decision reports whether the request is allowed, remaining quota, and retry duration.

## Validation and behavior

- Each remote IP address has an independent quota.
- Expired client windows are pruned opportunistically.
- Request count must be positive; window must be 1 second or greater and at most 24 hours.
- Only one `rate_limit` declaration is accepted per server block.
- No declaration means rate limiting is disabled, preserving prior behavior.

## Limitations

This is an in-memory fixed-window limiter. Quotas reset on process restart and are not shared between multiple server instances. Clients behind the same NAT share an IP quota. For production deployments behind a reverse proxy, the current server uses the TCP peer IP rather than trusting spoofable `X-Forwarded-For` headers. Distributed quotas, per-route policies, burst/token-bucket smoothing, and dynamic configuration are not included.
