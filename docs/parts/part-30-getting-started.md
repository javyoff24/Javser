# Getting Started

Javser is an experimental, Rust-powered language focused on backend development. This guide helps you install the CLI, run an example, and understand where to go next.

## 1. Install Javser

Download the installer or archive for your platform from the [Downloads page](https://javser.vercel.app/downloads.html) or the [GitHub Releases](https://github.com/javyoff24/Javser/releases) page.

After installation, open a new terminal and verify the CLI:

```bash
javser --version
javser --help
```

If the command is not found, confirm that the install directory is on your PATH and reopen the terminal.

## 2. Run your first program

Create a file named `hello.jvs`:

```javser
fn main() -> int {
    let message = "Hello from Javser"
    output(message)
    return 0
}
```

Run it using the AST runner:

```bash
cargo run -- run-ast hello.jvs
```

When using an installed CLI, consult `javser --help` for the available run command and options for that release.

## 3. Explore the language

- [Language foundations](part-01-language-foundations.md)
- [Functions](part-05-functions.md)
- [Modules and imports](part-12-modules-and-imports.md)
- [HTTP server](part-13-backend-api-http-server.md)
- [Database and SQL](part-14-database-sql.md)

## 4. Build from source

Requirements: stable Rust, Cargo, and Git.

```bash
git clone https://github.com/javyoff24/Javser.git
cd Javser
cargo build --release
cargo test --all-targets
```

## Project status

Javser is evolving. Some backend capabilities are exposed through Rust host APIs, while others are available to `.jvs` programs. Check each guide and example before relying on a feature in production.
