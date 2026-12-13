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

## Part 7.4: throw statements

Javser's proposed syntax accepts a string message or an existing error variable:

```javser
fn validate_user(name: string) -> string {
    if name == "" {
        throw "User name cannot be empty"
    }
    return name
}

throw previous_error
```

The Rust API provides `validate_throw(source)` for static syntax checks and `throw_error(message)` to construct a structured `JavserError` with the `Runtime` category and code `E003`.

CLI:

```sh
cargo run -- validate-throw examples/part7_errors.jvs
```

This milestone validates the throw statement shape and constructs Rust-side errors. It does not yet execute .jvs statements, evaluate thrown expressions, or propagate source-level exceptions into catch blocks. Runtime propagation will be implemented when the Javser interpreter is available.

## Part 7.5: finally clauses

A finally clause follows the catch block and is intended for cleanup that must happen regardless of whether the protected operation succeeds or fails:

```javser
try {
    risky_operation()
} catch error {
    recover(error)
} finally {
    close_resources()
}
```

The current grammar requires a catch clause; finally is optional and may appear once after catch. Nested try/catch/finally structures are supported by the static validator. Orphan finally clauses, missing bodies, and unclosed blocks are rejected.

Rust API:

```rust
use javser::part7::validate_finally;

let blocks = validate_finally(source)?;
```

CLI:

```sh
cargo run -- validate-finally examples/part7_errors.jvs
```

This is static validation only. The language runtime does not yet guarantee cleanup execution or implement source-level exception propagation.

## Part 7.6: custom errors

Custom error types use a named declaration:

```javser
error DatabaseError
error AuthenticationError
error PaymentError
```

Names must be unique PascalCase identifiers. Built-in names such as Error, String, Int, Float, Bool, and Null are reserved.

Rust API:

```rust
use javser::part7::CustomError;

let error = CustomError::new("DatabaseError", "connection refused")?;
let diagnostic = error.into_javser_error();
assert_eq!(diagnostic.code(), "E999");
```

CustomError stores a name and non-empty message, then converts into JavserError with ErrorKind::Custom(name). Custom categories currently share the general custom code E999; dedicated custom code registration is the next milestone.

Validate declarations with:

```sh
cargo run -- validate-custom-errors examples/part7_errors.jvs
```

The source declaration validator is static only. Custom error values can currently be constructed through the Rust API, but .jvs source-level construction, matching, and runtime propagation are not implemented yet.
