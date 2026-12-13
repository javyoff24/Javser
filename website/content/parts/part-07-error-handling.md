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
cargo run -- validate-custom-errors examples/part7_error_codes.jvs
```

The source declaration validator is static only. Custom error values can currently be constructed through the Rust API, but .jvs source-level construction, matching, and runtime propagation are not implemented yet.

## Part 7.7: diagnostic error codes

Built-in error categories keep their stable codes: E000 through E007. Custom errors may receive a unique application code in the E100–E998 range. E999 remains the fallback for custom errors without a registered code.

Javser source declaration:

```javser
error DatabaseError code "E101"
error AuthenticationError code "E102"
error PaymentError code "E103"
```

Rust API:

```rust
use javser::part7::{ErrorCodeRegistry, ErrorKind, JavserError};

let mut codes = ErrorCodeRegistry::new();
codes.register("DatabaseError", "E101")?;

let error = JavserError::with_kind(
    ErrorKind::Custom("DatabaseError".into()),
    "connection refused",
);
let error = codes.apply(error)?;
assert_eq!(error.code(), "E101");
```

Codes must be unique. Built-in codes, E999, malformed codes, and duplicate assignments are rejected. Use code() to retrieve the effective code from a diagnostic.

Validate source declarations:

```sh
cargo run -- validate-error-codes examples/part7_error_codes.jvs
```

The registry and source validator are Rust-side facilities. The .jvs declarations are statically checked; source-level runtime registration and error propagation are not implemented yet.

## Part 7.8: better error messages

Javser can render a structured diagnostic with a category, stable error code, source location, source excerpt, caret marker, notes, and actionable help:

```rust
use javser::part7::{render_diagnostic, JavserError, SourceLocation};

let error = JavserError::type_error("expected int, found string")
    .at(SourceLocation::in_file("main.jvs", 4, 12))
    .with_note("the value was declared as string")
    .with_help("convert the value with to_int()");

println!("{}", render_diagnostic(&error, Some(source)));
```

Example output:

```text
error[E002] TypeError: expected int, found string
 --> main.jvs:4:12
  |
4 | let total: int = "12"
  |            ^
 note: the value was declared as string
 help: convert the value with to_int()
```

Use `with_note` for context and `with_help` for a suggested next action. The renderer remains useful when source text or a location is unavailable. Existing `Display` output is preserved for backwards compatibility; call `render_diagnostic` when a richer compiler-style message is desired.

The renderer formats the location and source excerpt supplied by compiler modules. It does not yet infer the correct source span or automatically generate fixes; parser/runtime integration will supply those details later.

## Part 7.9: function integration

Function calls can preserve structured errors and add context as an error moves through nested functions:

```rust
use javser::part7::{call_with_error_context, JavserError};

let result = call_with_error_context("load_user", || {
    call_with_error_context("connect_database", || {
        Err::<(), _>(JavserError::runtime("connection refused"))
    })
});
```

The returned error retains its category, stable/custom code, source location, notes, and help messages. Each function boundary adds a note identifying the function where the error propagated.

Use `catch_function_error(result, handler)` to handle a failed function result. Successful results pass through unchanged; handler failures propagate to the caller.

The static validator `validate_function_error_integration(source)` checks `throw` and `try/catch` constructs inside parsed function bodies. Run it with:

```sh
cargo run -- validate-function-errors examples/part7_errors.jvs
```

This milestone provides Rust-side error propagation/catching helpers and static source validation. It does not yet execute Javser function bodies or implement source-level runtime exception handling; that requires the interpreter/runtime.

## Part 7.10: integration and completion

The Part 7.10 integration suite exercises the error-handling components together rather than only in isolation:

- Parse custom error declarations and their dedicated codes, register the code, construct the custom error, and render a source-aware diagnostic.
- Preserve custom error category, code, and nested function context across multiple function boundaries, then recover through the Rust-side catch helper.
- Validate `throw`, `try/catch`, and `finally` constructs together inside a function and compare the function integration report.
- Verify built-in error codes, source locations, and help messages survive function propagation.

Run the focused suite with:

```sh
cargo test --lib part7::integration_tests
```

Run the complete project checks with:

```sh
cargo test --all-targets
cargo build --release
```

Part 7.10 completes the Rust-side error-handling API and its automated integration coverage. Important boundary: `.jvs` error syntax is still statically validated; the language does not yet execute `try`, `catch`, `throw`, or `finally` at source runtime. Custom error declarations and codes are not yet loaded into a running `.jvs` program. Those capabilities depend on the interpreter/runtime integration milestone.
