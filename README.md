# Javser

Javser is an experimental backend-focused programming language implemented in Rust.

## Part 1 — Language foundation

The first milestone defines variable declarations and primitive value types.

### Inferred types

```javser
let text: "hello"
let number: 12
let price: 19.99
let active: true
let data: null
```

### Explicit types

```javser
let text: string = "hello"
let number: int = 12
let price: float = 19.99
let active: bool = true
```

The compiler infers a value's type when no explicit type annotation is supplied. Explicit annotations are optional and checked against the initializer.

## Build

Requires Rust and Cargo.

```sh
cargo build
cargo test --all-targets
cargo run -- check examples/variables.jvs
cargo run -- eval "10 + 5 * 2"
cargo run -- condition "18 >= 18 and true"
cargo run -- validate-flow examples/part3_conditions.jvs
cargo run -- validate-loops examples/part4_loops.jvs
cargo run -- validate-all-functions examples/part5_functions.jvs
cargo run -- run-vars examples/part8_variables.jvs
cargo run -- run-if examples/part8_conditionals.jvs
cargo run -- run-loops examples/part8_loops.jvs
```

## Part 3 — Conditions

Part 3 adds boolean condition evaluation, if / else-if / else block validation, and nested-block brace checking. Conditional block execution and full integration with variable declarations are future work.

## Part 4 — Loops

The Javser for syntax is "for i from 1 to 10"; the endpoint is inclusive. Optional step supports custom increments and negative steps for descending loops. Part 4 also adds loop, while, break / continue, Rust execution helpers, and source structure validation. Executing .jvs loop bodies and full runtime integration remain future work.

## Part 5 — Functions

Part 5 adds function declarations, typed parameters, return annotations, call validation, default parameters, overloading, recursion detection, local scopes, nested calls, and a unified static validation report. Function execution, runtime argument binding, and full expression type inference remain future work.

## Part 6 — Data Structures

Part 6.1 introduces arrays, lists, objects, maps, and the JavserValue model. Part 6.2 adds indexed/keyed get, set, and remove operations. Part 6.3 adds deep path access and mutation. Part 6.4 adds sort, reverse, contains, find, filter, map, and clear. Part 6.5 adds borrowing iterators and indexed iteration. Part 6.6 adds JSON serialization, pretty serialization, JSON parsing, and JSON validation. Part 6.7 adds collection search, counting, min/max, unique values, and length. Part 6.8 adds numeric aggregation, predicate checks, slicing, and folding. Part 6.9 adds runtime type inspection, exact type checks, numeric and string constraints, homogeneous collection checks, and object schema validation. Part 6.10 adds cross-module integration tests and consolidates the public Rust API.

Example Rust API:

```rust
use javser::data_structures::{average, sum, take, JavserValue};

let values = JavserValue::Array(/* array values */);
let total = sum(&values)?;
let mean = average(&values)?;
let first_three = take(&values, 3)?;
```

Validation API:

```rust
use javser::data_structures::{
    validate_number_range, validate_string_length, validate_type,
    FieldRule, ObjectSchema, ValueType, JavserValue,
};

let age = JavserValue::Int(20);
validate_type(&age, ValueType::Int)?;
validate_number_range(&age, Some(0.0), Some(120.0))?;

let name = JavserValue::String("Javy".into());
validate_string_length(&name, 3, Some(24))?;

let user_schema = ObjectSchema::new(vec![
    FieldRule::required("name", ValueType::String),
    FieldRule::optional("age", ValueType::Int),
]);
```

JSON arrays restore as JavserArray; JSON objects restore as JavserObject. Standard JSON does not distinguish arrays from lists or objects from maps, so those collection kinds normalize during a JSON round trip. Non-finite floats (NaN and infinity) are rejected because they are not valid JSON numbers.

All Part 6 APIs currently operate on Rust values. The proposed collection syntax in examples/part6_*.jvs is documentation only; the source parser/runtime does not yet parse or execute those collection expressions.

## Part 6.10 — Integration and completion

The integration suite checks that nested objects, maps, arrays, schemas, JSON conversion, collection operations, algorithms, iterators, and mutation APIs work together. Run it with:

```sh
cargo test --all-targets
cargo test --lib data_structures::integration_tests
```

Part 6 is complete as a Rust-side data-structures library milestone. This does not mean collection syntax is executable in .jvs yet; connecting the modules to the source parser and runtime is a later compiler milestone.

## Part 7 — Error Handling

Part 7.1 introduces `JavserError`, source locations, diagnostic notes, and `JavserResult<T>`. Part 7.2 adds categorized errors through `ErrorKind`, including stable diagnostic codes for syntax, type, runtime, name, import, I/O, and validation failures, plus custom categories. Part 7.3 adds static validation for nested `try` / `catch` blocks. Part 7.4 adds static validation for `throw` statements and a Rust helper that constructs structured runtime errors (`E003`). Part 7.5 adds static validation for nested `try` / `catch` / `finally` structures. Part 7.6 adds named custom error declarations and a Rust API that converts them into structured Javser errors. Part 7.7 adds unique E100–E998 codes for custom errors through an error-code registry. Part 7.8 adds compiler-style diagnostics with source excerpts, caret markers, notes, and help hints. Part 7.9 integrates structured error propagation and catching helpers with functions, plus static validation of function error constructs. Part 7.10 adds cross-module integration tests for custom error registration, diagnostic rendering, nested function propagation, catch recovery, and source validators. Run `cargo run -- validate-try-catch examples/part7_errors.jvs`, `cargo run -- validate-throw examples/part7_errors.jvs`, and `cargo run -- validate-finally examples/part7_errors.jvs`, and `cargo run -- validate-custom-errors examples/part7_errors.jvs`, and `cargo run -- validate-error-codes examples/part7_errors.jvs` to validate the examples.

Run `cargo test --lib error_handling::integration_tests` to execute the Part 7.10 cross-module test suite. These are Rust-side APIs and validators. They do not yet execute `.jvs` code, evaluate thrown expressions, propagate source-level exceptions, guarantee finally cleanup execution, bind catch variables at runtime, or register and propagate custom diagnostic codes from `.jvs` source code.

## Part 8 — Runtime

Part 8.1 establishes `RuntimeContext` with lexical scopes; Part 8.2 adds runtime value helpers; Part 8.3 executes top-level literal `let` declarations; Part 8.4 executes conditional branches; Part 8.5 executes loops and assignments in loop bodies; Part 8.6 connects the Part 2 expression evaluator to runtime variables through `evaluate_runtime_expression`; Part 8.7 adds typed source-level function invocation through `execute_function_call`; Part 8.8 adds local declarations, assignments, early returns, and nested lexical scopes inside function bodies; Part 8.9 adds Rust-side runtime exception propagation, catch matching, custom error codes, and finally cleanup; Part 8.10 adds the unified `javser run <file.jvs>` runner, which combines declarations, assignments, conditions, loops, and top-level function calls. See `docs/parts/part-08-runtime.md` for supported values and current boundaries.

## Current scope

Part 1 implements variable declarations, primitive type inference, explicit type checking, and the check CLI command. Part 2 adds arithmetic, comparison, logical operators, precedence, parentheses, and an expression evaluator. Source-level expressions inside let declarations will be connected in a later integration step.

## Project

- Name: Javser
- Implementation language: Rust
- Domain: Backend programming language
- License: MIT

## Development structure

```text
src/
  main.rs
  lib.rs
  operators/
  conditions/
  loops/
  functions/
  data_structures/
  error_handling/
  runtime/
    mod.rs
    context.rs
    value.rs
    exceptions.rs
    program.rs
examples/
  variables.jvs
  part2_operators.jvs
  part3_conditions.jvs
  part4_loops.jvs
  part5_functions.jvs
  part6_data_structures.jvs
  part6_json_serialization.jvs
  part6_search_advanced.jvs
  part6_algorithms.jvs
  part6_validation.jvs
docs/
  parts/

Each milestone gets its own module or documentation/example file to keep the compiler organized.


## Part 8 — Runtime

Part 8 builds Javser's Rust runtime incrementally. It now includes runtime scopes and values, literal variable execution, and executable `if / else if / else` branches. Conditional execution can be tested with `cargo run -- run-if examples/part8_conditionals.jvs`. Full expression statements, assignments, loops, advanced function-body execution, and a unified source runner remain upcoming runtime milestones.

## Part 9 — Parser and AST

Part 9 develops Javser's source parser and abstract syntax tree in ten milestones: 9.1 AST foundations, 9.2 token model, 9.3 lexer, 9.4 expression parser, 9.5 statement parser, 9.6 blocks and control-flow parser, 9.7 functions and calls, 9.8 syntax diagnostics and source locations, 9.9 AST validation and formatting, and 9.10 runtime integration.

### Part 9.1 — AST foundations

The javser::ast module defines source positions and spans, literal and expression nodes, operators, declarations, assignments, blocks, conditionals, loops, functions, returns, and exception-handling statements. This milestone establishes data structures only; it does not tokenize or parse source text yet.

Run the focused tests with: cargo test --lib ast


### Part 9.2 — Token model

The `javser::tokens` module defines token categories, exact reserved-word lookup, readable token names, original lexemes, and source spans. It covers identifiers, integer/float/string literals, language keywords, arithmetic and assignment operators, comparisons, punctuation, delimiters, newlines, and end-of-file. This is a token data model only; source scanning is implemented in Part 9.3.

Run focused tests with: `cargo test --lib tokens`


### Part 9.3 — Lexer

The `javser::lexer::lex` API scans source text into `Token` values, preserving newlines, source spans, and a final EOF token. It recognizes reserved words, identifiers, integer/float/string literals, operators, delimiters, and `//` line comments. String escapes (`\\n`, `\\r`, `\\t`, `\\"`, `\\\\`) are decoded. Lexical errors report source locations.

Run focused tests with: `cargo test --lib lexer`


### Part 9.4 — Expression parser

The `javser::parser::parse_expression` API converts one expression into the AST using precedence climbing. It supports literals, identifiers, unary minus and `not`, parentheses, arithmetic, comparisons, equality, `and`, and `or`. Multiplication/division/remainder bind more tightly than addition/subtraction; comparisons bind more tightly than equality; logical `and` binds more tightly than `or`. Parser errors include source spans.

Run focused tests with: `cargo test --lib parser`.


### Part 9.5 — Statement parser

The `javser::parser::parse_statements` API parses simple line-oriented statements into a `Program`. It supports inferred and explicitly typed `let` declarations, simple and compound assignments, `return` with or without a value, `break`, `continue`, and expression statements. Each statement retains its source span. Block and control-flow syntax is handled in Part 9.6; function declarations and call expressions follow in Part 9.7.

Run focused tests with: `cargo test --lib parser`.


### Part 9.6 — Block and control-flow parser

The public `javser::parser::parse_blocks(source)` API parses nested blocks, `if / else if / else`, `while`, `loop`, and inclusive `for ... from ... to ... step ...` loops into the AST. Closing braces must be on their own lines in this milestone. Function declarations and call expressions follow in Part 9.7.

Run focused tests with: `cargo test --lib parser::blocks`.


### Part 9.7 — Function and call parser

The `parse_blocks(source)` parser now recognizes typed function declarations, optional default parameter values, return types, and nested function bodies. Expression parsing supports empty, multi-argument, nested, and chained function calls. These constructs are represented in the AST; parsing does not execute the functions.

Example:

```javser
fn greet(name: string, title: string = "Guest") -> string {
    return "Hello, " + title + " " + name
}

fn main() -> string {
    return greet("Javy")
}
```

Run focused tests with: `cargo test --lib parser`.


### Part 9.8 — Syntax diagnostics and source locations

The public `javser::parser::render_diagnostics(source, filename, errors)` helper formats parser errors with the filename, one-based line and column, source excerpt, and caret underline. It supports multiple errors and preserves the underlying source spans for editor integrations.

Run: `cargo test --lib parser::diagnostic`.


### Part 9.9 — AST validation and formatting

The AST module now exposes `validate_program(&Program)` for structural checks and `format_program(&Program)` for canonical source formatting. Validation reports stable A001–A011 codes for malformed names, duplicate parameters/signatures, invalid default-parameter ordering, return outside functions, loop control outside loops, and incomplete try structures. Formatting normalizes indentation, spacing, blocks, function declarations, statements, and expression precedence.

Run focused tests with:

```sh
cargo test --lib ast::validate
cargo test --lib ast::format
```


## Part 9.10 — AST-backed runtime entry point

The `execute_parsed_program(source, filename, context)` API remains available as a compatibility adapter. It parses and validates source, formats the AST, and passes it to the established runtime engine. The `run-ast` CLI command has since moved to the direct AST interpreter described in Part 10.

Run the compatibility adapter tests with:

```sh
cargo test --lib runtime::ast_runtime
```


## Part 10 — Direct AST Interpreter

Part 10 adds a complete direct interpreter for parser-produced AST nodes. It evaluates primitive expressions and function calls, executes variable declarations and assignments, runs conditional branches and loops, manages lexical scopes and return flow, resolves typed function overloads, supports defaults and recursion, and executes source-level try/catch/throw/finally blocks.

The `run-ast` command now uses this interpreter directly:

```sh
cargo run -- run-ast examples/part10_interpreter.jvs
```

The example executes a recursive function, a for loop, and a boolean condition. It returns `21`. The interpreter enforces a configurable step limit, caps function call depth, checks runtime types, detects arithmetic overflow and division by zero, and attaches source locations to runtime errors.

Rust API:

```rust
use javser::interpreter::AstInterpreter;

let mut interpreter = AstInterpreter::new();
let result = interpreter.execute_source(source)?;
```

See [the direct AST interpreter guide](docs/parts/part-10-direct-ast-interpreter.md) for supported constructs, runtime behavior, API details, and current boundaries. Collection literals, indexing/member expressions, built-in I/O, imports, async tasks, and backend/database APIs are not yet part of the AST interpreter.


## Part 11 — Static Type System

Part 11 adds a static AST type checker and a public type model. The checker infers variable types, validates explicit annotations, assignments, function defaults and arguments, return values, arithmetic/logical operators, conditions, and loop ranges. It tracks lexical scopes and resolves function overloads before execution.

Primitive types are `string`, `int`, `float`, `bool`, `null`, and `any`. Integer-to-float widening is allowed; implicit narrowing is rejected. The Rust type API also models nullable, union, array, list, map, and object types. Collection literal syntax and collection execution remain outside the current AST interpreter.

The AST interpreter runs type checking before executing a parsed program. Use:

```sh
cargo run -- check-types examples/part11_types.jvs
cargo run -- run-ast examples/part11_types.jvs
cargo test --lib type_system
```

See [Part 11 — Static Type System](docs/parts/part-11-type-system.md) for the type rules, diagnostic codes, and current boundaries.


## Part 12 — Modules and Imports

Part 12 adds file-based modules to the direct AST execution pipeline. A source file can import another `.jvs` file using a path relative to the importing file:

```javser
import "lib/math.jvs"

fn main() -> int {
    return add(10, 20)
}
```

A module exports functions with `export fn`:

```javser
export fn add(a: int, b: int) -> int {
    return a + b
}
```

The module resolver loads dependencies before their importers, resolves nested relative imports, avoids loading the same canonical file twice, and reports missing files and circular imports. Both `check-types` and `run-ast` resolve imports. Run the complete example:

```sh
cargo run -- check-types examples/part12_modules/main.jvs
cargo run -- run-ast examples/part12_modules/main.jvs
cargo test --lib modules
```

Current boundary: imported source is combined into one interpreter namespace. Export visibility is syntactically marked, but private symbol isolation, aliases, selective imports, and separate module namespaces are not implemented yet. Module files currently export functions; exported variables and classes are future work.


## Part 13 — Backend API and HTTP Server

Part 13 adds a runnable HTTP server using Rust's standard networking library. A \`.jvs\` file declares its bind address and GET/POST routes:

\`\`\`javser
server 127.0.0.1:3000 {
    get "/" => "Hello from Javser"
    get "/health" => json "{\"ok\":true}"
    post "/echo" => echo
    post "/users" status 201 => json "{\"created\":true}"
}
\`\`\`

Validate the server configuration and start it with:

\`\`\`sh
cargo run -- check-server examples/part13_http_server.jvs
cargo run -- serve examples/part13_http_server.jvs
\`\`\`

Text and validated JSON responses, POST body echo, custom status codes, 404/405 responses, query-string-insensitive path matching, and a 1 MiB request limit are included. The public \`javser::backend\` Rust API allows routing to be tested without binding a socket. See [Part 13 — Backend API and HTTP Server](docs/parts/part-13-backend-api-http-server.md) for syntax, API details, and current limitations.

Current boundary: the initial server is synchronous and handles one connection at a time. It supports HTTP/1.x without TLS, keep-alive, chunked transfer encoding, route parameters, middleware, dynamic request access from Javser expressions, or database integration. It is a first working HTTP backend foundation, not yet a full web framework.

## Part 14 — Database and SQL Integration

Part 14 adds SQLite support through the javser::database::Database Rust API. It supports file-backed and in-memory databases, schema statements, parameterized INSERT/UPDATE/DELETE, parameterized SELECT queries returned as JSON rows, busy timeouts, schema version inspection, and atomic SQL transaction batches. JSON parameters map to SQLite values; arrays and objects are stored as JSON text. Use ? placeholders for user data.

CLI examples:

```sh
cargo run -- db-exec app.sqlite "CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)"
cargo run -- db-exec app.sqlite "INSERT INTO users (name) VALUES ('Javy')"
cargo run -- db-query app.sqlite "SELECT id, name FROM users"
cargo test --lib database
```

The CLI currently executes raw SQL without bind parameters. The Rust API is the safe choice for dynamic values. This milestone does not yet provide .jvs database syntax or AST-level database calls; connection pooling, async drivers, ORM, and other database engines are future work. See [Part 14 — Database and SQL Integration](docs/parts/part-14-database-sql.md).


## Part 15 — Middleware and Authentication

Part 15 adds ordered HTTP middleware. Server declarations can configure API key authentication from an environment variable, Bearer token authentication, and required request headers. Middleware is evaluated before route dispatch; every check must pass. Authentication failures return 401 and failed header policy checks return 403.

Example:

```javser
server 127.0.0.1:3000 {
    middleware api_key "x-api-key" env JAVSER_API_KEY
    middleware bearer env JAVSER_BEARER_TOKEN
    middleware require_header "x-client" "web"
    get "/" => "Authenticated"
}
```

Set secrets in the environment before using `check-server` or `serve`; never commit secrets into source files. The Rust API is available through `javser::backend::middleware::MiddlewareChain`. Run `cargo test --lib backend::middleware` and `cargo run -- check-server examples/part15_middleware.jvs`. See [Part 15 — Middleware and Authentication](docs/parts/part-15-middleware-authentication.md).

Current boundaries: the server is still synchronous HTTP without native TLS. User/password accounts, JWT lifecycle, OAuth, roles/permissions, rate limiting, and sessions are not implemented.


## Part 16 — Built-in Functions

Part 16 adds 34 built-in functions to the direct AST interpreter: console I/O (`output`, `input`, `print_error`, `clear`, `sleep`, `exit`), conversions and inspection (`typeof`, `to_string`, `to_int`, `to_float`, `to_bool`), string utilities, math helpers, file operations, environment access, and Unix time. All calls use `name(...)` syntax. See [Part 16 documentation](docs/parts/part-16-built-in-functions.md) and run `cargo run -- run-ast examples/part16_builtins.jvs`.


## Part 17 — Async Runtime and Concurrency

Part 17 adds Tokio-backed concurrency to Rust integrations and source-level async functions to the AST interpreter. Declare `async fn`, call it to schedule a `Task<T>`, then use `await task` to receive its result. Multiple tasks can run concurrently. The Rust API also exposes task spawning, joining, non-blocking sleep, timeouts, and cancellation. Run `cargo test --lib async_runtime`, `cargo run --quiet -- check-types examples/part17_async_await.jvs`, and `cargo run --quiet -- run-ast examples/part17_async_await.jvs`. Source-level `await` currently blocks the interpreter thread while waiting, and task-local variable changes are not merged into the caller's context. Source-level cancellation and timeout controls are not exposed yet. See [Part 17 documentation](docs/parts/part-17-async-await.md).


## Part 18 — Standard Library

Part 18 adds reusable standard-library modules under `javser::stdlib`: Unicode string helpers, checked math, UTC date/time formatting, collection algorithms, JSON conversion, path utilities, SHA-256/SHA-512 and OS-backed random bytes, plus an async HTTP client. Run `cargo test --lib stdlib` and `cargo run --example part18_standard_library`. The Rust APIs are available to host integrations, and selected namespaced calls are also exposed to `.jvs` programs through imports. See [Part 18 documentation](docs/parts/part-18-standard-library.md).


Part 18 source-level standard library calls are available through `import string`, `import math`, `import json`, `import crypto`, `import datetime`, and `import path`; run these programs with `javser run-ast <file.jvs>`. See [`examples/part18_stdlib.jvs`](examples/part18_stdlib.jvs).


## Part 19 — Package Manager

Part 19 adds `javser init`, local and registry `javser install`, `javser remove`, `javser update`, and `javser packages`. Projects use `javser.toml` and a committed `javser.lock`. Local packages are copied into the project; remote packages require an explicitly configured HTTPS registry and are checksum-verified. No public registry is assumed or bundled. See [Part 19 documentation](docs/parts/part-19-package-manager.md).


## Part 20 — Testing Framework

Part 20 adds source-level test blocks and assertions. Create files under tests/ using the syntax:

    test "addition works" {
        assert_eq(2 + 3, 5)
        assert(5 > 2)
    }

Run all .jvs test files recursively with javser test, or pass a directory/file with javser test tests/unit. Available assertions: assert(condition), assert_eq(actual, expected), assert_ne(actual, expected), and fail(message?). Failed tests are reported individually and produce a non-zero exit code. See docs/parts/part-20-testing-framework.md.


## Part 21 — Debugger

Run a Javser program with the interactive source debugger:

```bash
javser debug examples/part21_debugger.jvs
```

Commands: `break <line>`, `delete <line>`, `breakpoints`, `step`, `continue`, `vars`, `where`, and `quit`. The debugger pauses before statements, shows source locations and call stacks, and lets you inspect visible variables.


## Part 22 — HTTP Client

Part 22 adds a synchronous HTTP client Rust API at `javser::http_client` with GET/POST/PUT/PATCH/DELETE/HEAD/OPTIONS, JSON POST, response metadata, configurable timeouts, redirect limits, and an 8 MiB response limit. Run `cargo test --lib http_client` or `cargo run --example part22_http_client -- https://example.com`. Source-level async networking is planned for Part 23. See [Part 22 documentation](docs/parts/part-22-http-client.md).


## Part 23 — Source-level Async HTTP

Javser source programs can now call `http.get(url)`, `http.post_json(url, json_text)`, and `http.request(method, url, body?)` from async functions. Each call returns a response object. Use `http.status(response)`, `http.body(response)`, `http.json(response)`, and `http.header(response, name)` to inspect the result without object-member syntax. Await the async function's `Task<object>` to obtain the response. Requests run on Tokio's blocking-worker pool, allowing independent tasks to run concurrently; the underlying HTTP transport is currently blocking, not a fully non-blocking socket client. See [Part 23 documentation](docs/parts/part-23-async-http.md) and run `cargo run --example part23_async_http` for a local-fixture integration example.


## Part 24 — Source-level Database

Javser programs can use SQLite with `import database`, `database.open`, `database.memory`, parameterized `database.execute` / `database.query`, `database.batch`, `database.transaction`, `database.schema_version`, and `database.close`. See [`examples/part24_database.jvs`](examples/part24_database.jvs) and [`docs/parts/part-24-source-database.md`](docs/parts/part-24-source-database.md).


## Part 25 — WebSocket

A dependency-free RFC 6455 WebSocket server API is available under `javser::backend::websocket`. It supports HTTP Upgrade, masked client frames, text/binary messages, fragmentation, ping/pong, close frames, and message-size limits. See [`examples/part25_websocket.rs`](examples/part25_websocket.rs) and [`docs/parts/part-25-websocket.md`](docs/parts/part-25-websocket.md). This milestone exposes a Rust host API; source-level `.jvs` event callbacks are not implemented yet.
\n\n## Part 26 — Security Utilities\n\nPart 26 adds `javser::security`: OS-random URL-safe token generation, constant-time secret comparison (also used by HTTP authentication middleware), safe resolution of existing paths beneath a trusted root, SQL identifier validation, HTTP header-injection checks, and common credential redaction for logs. Run `cargo test --lib security` and `cargo run --example part26_security`. These are defense-in-depth helpers: use parameterized SQL values, HTTPS/TLS, proper filesystem permissions, and Argon2id or scrypt for password storage. See [Part 26 documentation](docs/parts/part-26-security.md).\n

## Part 27 — Logging and Monitoring

Part 27 adds a cloneable logger with DEBUG/INFO/WARN/ERROR levels, console and file output, newline-safe records, and single-backup file rotation. The `Metrics` API tracks total HTTP requests, 2xx/4xx/5xx responses, and errors using atomic counters. The backend server logs startup, request status, and connection failures; use `backend::serve_with_observability` to provide a file logger and retain a shared metrics instance.

See [Part 27 documentation](docs/parts/part-27-logging-monitoring.md). Run `cargo test --lib logging` and `cargo run --example part27_logging`.


## Part 28 — Configuration Management

Javser supports layered TOML configuration, `.env` overrides, named profiles, and process environment overrides. Source programs use `import config`, then `config.load`, `config.get`, `config.has`, and `config.profile`. See [Part 28 documentation](docs/parts/part-28-configuration-management.md) and run `cargo run --quiet -- run-ast examples/part28_config.jvs`.


## Part 29 — API Rate Limiting

The HTTP server supports per-client fixed-window quotas using `rate_limit 60 per 60`. Excess requests receive HTTP 429 and `Retry-After` / `X-RateLimit-*` headers. See [Part 29 documentation](docs/parts/part-29-rate-limiting.md) and `examples/part29_rate_limit.jvs`.
