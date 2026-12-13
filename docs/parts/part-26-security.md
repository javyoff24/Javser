# Part 26 — Security Utilities

Javser exposes reusable security helpers in `javser::security`.

- `generate_token(32)`: OS-backed cryptographically secure random bytes encoded as URL-safe Base64 without padding. Length is 16–256 bytes.
- `constant_time_eq(a, b)`: compares secret byte strings without returning at the first mismatch.
- `resolve_existing_path(root, relative)`: resolves an existing file under a trusted root and rejects absolute paths, parent traversal, and symlink escapes.
- `validate_sql_identifier(name)`: allows only ASCII identifiers; use prepared statements for all values.
- `validate_header_value(value)`: rejects CR/LF and other forbidden control characters to prevent header injection.
- `redact_secrets(text)`: masks common key/value credentials and Bearer tokens before logging.

## Example

```rust
use javser::security::{
    generate_token, resolve_existing_path, validate_sql_identifier,
    validate_header_value, redact_secrets,
};

let session_token = generate_token(32)?;
let table = validate_sql_identifier("users")?;
let safe_header = validate_header_value("application/json")?;
let config = resolve_existing_path("./data", "config.json")?;
let log_line = redact_secrets("api_key=private-value");
# Ok::<(), String>(())
```

## Security boundaries

These helpers are building blocks, not a complete security framework. Path resolution is for existing files; filesystem permissions and race-free file opening remain the caller's responsibility. Identifier validation does not replace SQL parameter binding. Token generation does not implement token storage, expiry, rotation, or revocation. Redaction recognizes common formats and cannot guarantee that every secret format is detected. Use HTTPS/TLS at a trusted reverse proxy for network services. Password storage should use a dedicated password-hashing algorithm such as Argon2id or scrypt, not a fast general-purpose hash.
