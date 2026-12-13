# Javser

<p align="center">
  <a href="https://javser.vercel.app/">🌐 Visit the Javser website</a> · <a href="https://javser.vercel.app/docs.html">Read the documentation</a>
</p>

<p align="center">
  <img src="assets/javser-banner.svg" alt="Javser — Backend programming language" width="100%" />
</p>

<p align="center">
  <strong>A Rust-powered, backend-focused programming language.</strong><br />
  Build APIs, work with databases, run concurrent tasks, and write server-side programs with a clean syntax.
</p>

<p align="center">
  <a href="https://github.com/javyoff24/Javser/releases"><img src="https://img.shields.io/github/v/release/javyoff24/Javser?style=for-the-badge&color=2DD4BF&label=release" alt="Latest release" /></a>
  <a href="https://github.com/javyoff24/Javser/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/javyoff24/Javser/ci.yml?branch=main&style=for-the-badge&label=CI" alt="CI status" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/javyoff24/Javser?style=for-the-badge&color=FFB020" alt="MIT license" /></a>
  <img src="https://img.shields.io/badge/implemented%20in-Rust-101828?style=for-the-badge&logo=rust" alt="Implemented in Rust" />
</p>

---

## Why Javser?

Javser is an experimental language project focused on practical backend development. Its implementation is written in Rust, while programs use the readable `.jvs` source format.

- **Language core:** variables, expressions, functions, conditions, loops, and static type checking.
- **Runtime:** direct AST interpreter, scoped variables, error handling, and async functions.
- **Backend tools:** HTTP server and client, middleware, WebSocket server API, and rate limiting.
- **Data access:** SQLite database support and source-level database functions.
- **Developer tools:** package manager, test runner, interactive debugger, logging, and configuration.
- **Security foundations:** token generation, safe path resolution, header validation, and secret comparison helpers.

> Javser is actively evolving. Some capabilities are exposed through the Rust host API, while others are available directly in `.jvs` programs. Check each part's documentation for exact support and limitations.

## Quick start

### Windows, Linux and macOS

Download a ready-to-run build for [Windows, Linux or macOS](https://javyoff24.github.io/Javser/downloads.html) from the official [GitHub Releases](https://github.com/javyoff24/Javser/releases) page.

| Platform | Release asset |
| --- | --- |
| Windows 10 / 11 x64 | `JavserSetup.exe` installer or `javser-windows-x64.zip` |
| Linux x86_64 | `javser-linux-x64.tar.gz` |
| macOS Intel | `javser-macos-x64.tar.gz` |
| macOS Apple Silicon | `javser-macos-arm64.tar.gz` |

On Linux or macOS, extract the matching archive, then install the executable into a directory on your PATH:

```bash
tar -xzf javser-linux-x64.tar.gz # use the matching macOS archive on a Mac
chmod +x javser
sudo install javser /usr/local/bin/javser
javser --version
```

The CLI includes a SHA-256-verified self-updater for the supported platform builds:

```bash
javser update --check
javser update --yes
```

A starter program is available at [examples/hello.jv](examples/hello.jv).

### Build from source

Requirements: stable Rust toolchain, Cargo, and Git.

```bash
git clone https://github.com/javyoff24/Javser.git
cd Javser
cargo build --release
cargo test --all-targets
cargo run -- run-ast examples/part16_builtins.jvs
```

After building, use the compiled `javser` executable in place of `cargo run --`.

## A taste of Javser

```javser
fn greet(name: string) -> string {
    return "Hello, " + name
}

fn main() -> int {
    let user = "Javy"
    output(greet(user))
    return 0
}
```

A simple backend server can be declared with:

```javser
server 127.0.0.1:3000 {
    get "/" => "Hello from Javser"
    get "/health" => json "{\\"ok\\":true}"
}
```

Run the server configuration with:

```bash
cargo run -- check-server examples/part13_http_server.jvs
cargo run -- serve examples/part13_http_server.jvs
```

## Capabilities

| Area | Included functionality |
| --- | --- |
| Language | Variables, primitive types, operators, conditions, loops, functions |
| Compiler pipeline | Lexer, parser, AST, diagnostics, static type checker |
| Runtime | Direct AST interpreter, scopes, exceptions, async functions and tasks |
| Standard library | String, math, datetime, JSON, path, and cryptographic helpers |
| Packages and tests | Project initialization, dependency commands, test blocks, assertions |
| Backend | HTTP routes, middleware, request rate limiting, WebSocket host API |
| Networking | HTTP client and source-level HTTP requests |
| Database | SQLite connections, parameterized queries, transactions |
| Operations | Logging, basic metrics, layered configuration |
| Security | Token generation, constant-time comparison, path and header validation |

## Project structure

```text
.
├── assets/       # Project logo and banner
├── docs/         # Guides for each development part
├── examples/     # Runnable .jvs and Rust examples
├── src/          # Rust implementation
├── tests/        # Language-level tests
├── Cargo.toml
└── README.md
```

## Documentation

The implementation has been developed in milestone-based parts. The detailed guides live in [`docs/parts/`](docs/parts/).

| Parts | Focus |
| --- | --- |
| 01–05 | Language foundations, operators, control flow, functions |
| 06–12 | Data structures, errors, runtime, parser, interpreter, types, modules |
| 13–18 | HTTP server, SQLite, middleware, built-ins, async, standard library |
| 19–24 | Packages, testing, debugger, HTTP client, async HTTP, source database |
| 25–29 | WebSocket, security, logging and monitoring, configuration, rate limiting |

Useful commands:

```bash
cargo test --all-targets
cargo run -- check-types examples/part11_types.jvs
cargo run -- run-ast examples/part16_builtins.jvs
cargo run -- test
cargo run -- debug examples/part21_debugger.jvs
cargo run -- check-server examples/part13_http_server.jvs
cargo run -- serve examples/part13_http_server.jvs
```

## Current limitations

Javser is an early-stage language, not yet a drop-in replacement for established backend platforms. Some advanced features are still host-API-only; module visibility is not fully isolated; the HTTP server is synchronous; and the source-level async interpreter currently waits synchronously at `await`. Review the relevant guide before relying on a feature in production.

## Contributing

Issues, bug reports, ideas, and pull requests are welcome.

1. Fork the repository.
2. Create a focused branch.
3. Add or update tests for your change.
4. Run `cargo fmt --check` and `cargo test --all-targets`.
5. Open a pull request describing the change.

## Release

The current release is **[Javser v0.1.1](https://github.com/javyoff24/Javser/releases/tag/v0.1.1)**.

## License

Javser is licensed under the [MIT License](LICENSE).
