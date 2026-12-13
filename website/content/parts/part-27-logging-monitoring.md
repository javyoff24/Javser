# Part 27 — Logging & Monitoring

Part 27 adds dependency-free logging and lightweight request metrics.

## Logger

```rust
use javser::logging::{LogLevel, Logger, LoggerConfig};

let logger = Logger::new(LoggerConfig {
    minimum_level: LogLevel::Info,
    console: true,
    file: Some("logs/javser.log".into()),
    max_file_bytes: 1024 * 1024,
})?;
logger.info("Application started")?;
logger.warn("Cache is nearly full")?;
logger.error("Database connection failed")?;
# Ok::<(), std::io::Error>(())
```

Log levels are ordered as DEBUG, INFO, WARN, ERROR. Messages below the configured minimum are ignored. Newlines inside messages are escaped so one call always produces one log record. File output appends to the configured path and rotates the previous file to `<path>.1` when the size limit would be exceeded. Only one rotated backup is retained.

## Metrics

`Metrics` uses atomic counters and can be shared across threads with `Arc`. It tracks total requests, 2xx, 4xx, 5xx responses, and request/connection errors.

```rust
use javser::logging::Metrics;
use std::sync::Arc;

let metrics = Arc::new(Metrics::new());
metrics.record_request(200);
metrics.record_request(404);
metrics.record_error();
let snapshot = metrics.snapshot();
assert_eq!(snapshot.requests_total, 2);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## HTTP server integration

The existing `backend::serve` now writes startup and access logs to the console. Hosts that need file logging and to retain live metrics can use `backend::serve_with_observability(config, logger, Arc<Metrics>)`. Each successfully parsed request records its response status. Request parsing and connection failures increment the error counter.

## Boundaries

- Timestamps are Unix seconds; this module does not format local time zones.
- Rotation retains one backup file (`.1`), not an unlimited archive.
- Metrics are in-memory only and reset when the process restarts.
- No metrics HTTP endpoint, dashboard, tracing spans, sampling, or distributed aggregation is included.
- Logging I/O errors are returned by Logger methods; server access-log errors are deliberately non-fatal so a logging failure does not stop serving requests.
- Avoid logging passwords, API keys, authorization headers, or request bodies.
