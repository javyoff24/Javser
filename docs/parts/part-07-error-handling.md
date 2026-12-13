# Part 7 — Error Handling

## Part 7.1: Error foundation

Part 7.1 introduced `JavserError`, `SourceLocation`, diagnostic notes, and the `JavserResult<T>` alias. Errors implement Rust's `std::error::Error` and `Display`.

## Part 7.2: Error types

Part 7.2 classifies diagnostics using `ErrorKind`:

| Kind | Code | Purpose |
|---|---|---|
| `General` | `E000` | Unclassified errors |
| `Syntax` | `E001` | Invalid source syntax |
| `Type` | `E002` | Type mismatches |
| `Runtime` | `E003` | Execution-time failures |
| `Name` | `E004` | Unknown or unresolved names |
| `Import` | `E005` | Module/import failures |
| `Io` | `E006` | Input/output failures |
| `Validation` | `E007` | Invalid values or constraints |
| `Custom(name)` | `E999` | User or library-defined category |

Rust API:

```rust
use javser::part7::{ErrorKind, JavserError};

let syntax_error = JavserError::syntax("unexpected token");
let typed_error = JavserError::type_error("expected int, found string");
let custom_error = JavserError::with_kind(
    ErrorKind::Custom("DatabaseError".into()),
    "connection refused",
);
```

Use `error.kind()`, `error.code()`, and `error.message()` to inspect a diagnostic. Existing `JavserError::new` remains backward compatible and creates a `General` error.

## Part 7.3: try/catch structure

Javser's proposed syntax:

```javser
try {
    let user: string = load_user(1)
} catch error {
    print(error)
}
```

Nested try/catch blocks are allowed. The catch clause requires an identifier and a braced body. A try block must be followed by its catch block; orphan catch clauses and unclosed braces are rejected.

Rust API:

```rust
use javser::part7::validate_try_catch;

let source = r#"
try {
    risky_operation()
} catch error {
    recover(error)
}
"#;

let blocks = validate_try_catch(source)?;
assert_eq!(blocks.len(), 1);
```

CLI:

```sh
cargo run -- validate-try-catch examples/part7_errors.jvs
```

This milestone performs static structural validation only. It does not execute try/catch bodies, raise source-level exceptions, or bind a runtime error value to the catch variable. Those capabilities require the future Javser runtime.
