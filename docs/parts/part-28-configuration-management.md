# Part 28 — Configuration Management

Javser now supports layered configuration from TOML, adjacent `.env` files, named profiles, and process environment variables.

## javser.toml

```toml
[app]
name = "Javser API"

[server]
host = "127.0.0.1"
port = 3000

[profiles.production.server]
host = "0.0.0.0"
port = 8080
```

## .env

Place `.env` beside the TOML file. Keys such as `SERVER_PORT` or `JAVSER_SERVER_HOST` override matching TOML values. Process environment variables have the highest precedence. Keep real secrets out of version control and add `.env` to `.gitignore`.

## Source API

```javser
import config

config.load("javser.toml", "production")
let port = config.get("server.port")
let host = config.get("server.host", "127.0.0.1")
let has_secret = config.has("api.key")
output(config.profile())
output(port)
output(host)
```

- `config.load(path?, profile?)` loads the configuration; defaults to `javser.toml` and the selected environment.
- `config.get(key, default?)` returns a typed scalar or the supplied default. A missing key without a default is an error.
- `config.has(key)` checks for a key.
- `config.profile()` returns the active profile, or `null` before loading.

The profile defaults to `APP_ENV`, then `JAVSER_ENV`, then `development`. Values under `[profiles.<name>]` override base TOML values. Dotted keys access nested tables.

## Rust API

Use `javser::config::Config::load(path, Some("production"))`, then call `get`, `has`, `profile`, `source`, or `keys`. The source-level API uses a process-wide configuration snapshot.

Run `cargo test --lib config`, `cargo test --lib builtins::config`, and `cargo run --quiet -- run-ast examples/part28_config.jvs`.

Current limits: no shell-variable expansion, encrypted secret store, live file watching, or automatic reload. Environment overrides are read during load.
