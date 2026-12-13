# CLI Reference

The Javser command-line interface is still evolving. Use the commands below as the current repository-oriented workflow and check the installed binary's help output for release-specific options.

## Inspect available commands

```bash
javser --help
javser --version
```

## Build from source

```bash
cargo build
cargo build --release
```

## Run the AST interpreter

```bash
cargo run -- run-ast examples/part16_builtins.jvs
```

## Validate a server example

```bash
cargo run -- check-server examples/part13_http_server.jvs
```

## Start a server example

```bash
cargo run -- serve examples/part13_http_server.jvs
```

## Run tests

```bash
cargo test --all-targets
```

## Update

The CLI includes an updater flow for supported release builds:

```bash
javser update --check
javser update --yes
```

Always review the release notes and verify the downloaded build for your operating system before updating.
