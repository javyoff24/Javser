# Part 18 — Standard Library

Part 18 adds reusable standard-library modules to the Javser Rust API.

## Modules

| Module | Useful APIs |
|---|---|
| `string` | Unicode-aware length/reverse/capitalize, words, repeat, padding |
| `math` | clamp, lerp, checked factorial, gcd/lcm, primality, mean |
| `datetime` | Unix seconds/milliseconds and UTC ISO-8601 formatting |
| `collections` | unique, one-level flatten, chunk, zip, partition |
| `json` | parse, compact/pretty stringify, validity check |
| `path` | join, normalize, extension, filename, parent, absolute check |
| `crypto` | SHA-256, SHA-512, OS-backed secure random bytes |
| `http` | async GET and JSON POST, status/body/content-type |

## Rust example

```rust
use javser::stdlib::{crypto, datetime, math, string};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", string::capitalize("javser"));
    println!("{}", math::factorial(6)?);
    println!("{}", datetime::format_utc(0));
    println!("{}", crypto::sha256("hello"));
    Ok(())
}
```

## Run checks

```sh
cargo test --lib stdlib
cargo run --example part18_standard_library
```

The HTTP example only performs a network request when `JAVSER_EXAMPLE_HTTP_URL` is set.

## Current boundary

These modules are available to Rust host integrations and examples. The Javser source parser and AST interpreter do not yet support namespaced calls such as `string.capitalize(...)` or `http.get(...)`, and no automatic `import stdlib` syntax is provided yet. Part 19 can build the package/module integration needed to expose selected library functions to `.jvs` code.
