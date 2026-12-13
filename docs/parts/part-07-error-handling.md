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

These are Rust-side diagnostic types. They do not yet create source-level catchable exceptions in .jvs programs; that is planned for later milestones.
