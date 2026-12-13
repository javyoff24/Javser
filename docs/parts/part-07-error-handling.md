# Part 7 — Error Handling

## Part 7.1: Error foundation

This milestone introduces a shared, structured error representation for future Javser compiler and runtime components.

The public Rust API is exported from `javser::part7`:

- `JavserError::new(message)` — create an error with a human-readable message.
- `SourceLocation::new(line, column)` — attach a source line and column.
- `SourceLocation::in_file(file, line, column)` — attach a file path and source position.
- `JavserError::at(location)` — associate an error with its source location.
- `JavserError::with_note(note)` — add explanatory notes.
- `JavserResult<T>` — common `Result<T, JavserError>` alias.

Errors implement Rust's `std::error::Error` and `Display`. Display output includes the source location when available and prints notes below the main message.

Example Rust usage:

```rust
use javser::part7::{JavserError, JavserResult, SourceLocation};

fn compile_name() -> JavserResult<()> {
    Err(
        JavserError::new("unknown name")
            .at(SourceLocation::in_file("app.jvs", 3, 8))
            .with_note("declare the variable before using it"),
    )
}
```

Part 7.1 provides the shared Rust-side error foundation only. It does not yet parse or execute `try`, `catch`, `throw`, or `finally` in .jvs source. Error categories and catchable control flow are planned for later milestones.
