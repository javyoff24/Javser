# Troubleshooting

This page collects common setup and development checks. Error messages may differ between CLI releases.

## `javser: command not found`

- Confirm the installer completed successfully.
- Check that the Javser installation directory is on your system PATH.
- Open a new terminal after changing PATH.
- Try the executable by its full path to distinguish an installation issue from a PATH issue.

## A source file does not run

- Confirm the file uses the expected `.jvs` extension.
- Check braces, quotes, and type annotations.
- Run a known example from the repository.
- Use the command shown by `javser --help` for your installed version.

## Server example does not start

First validate the example:

```bash
cargo run -- check-server examples/part13_http_server.jvs
```

Then check whether the selected port is already in use and whether the host firewall allows local connections.

## Build fails

```bash
rustc --version
cargo --version
cargo clean
cargo build
```

Use a current stable Rust toolchain. Read the first compiler error carefully; later errors can be consequences of the first one.

## Documentation does not load

- Refresh the page and check the network connection.
- Ensure the requested Markdown file exists under `website/content/parts/`.
- Check browser developer tools for a failed content request.
- Verify that the filename in the docs navigation matches the actual file.

## Report a bug

When opening a GitHub issue, include the Javser version, operating system, exact command, a minimal source example, and the complete error output. Remove tokens, passwords, and other secrets before sharing logs.
