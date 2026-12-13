# Part 18 — Standard Library

Javser source programs can import built-in standard-library modules by name. Imports are declarations and do not load files from disk.

## Source syntax

```javser
import string
import math
import json
import crypto
import datetime
import path

fn main() -> string {
    let title: string = string.capitalize("javser")
    let root: float = math.sqrt(81)
    let encoded: string = json.stringify(42)
    let digest: string = crypto.sha256("hello")
    output(title)
    output(root)
    output(encoded)
    output(digest)
    return datetime.now()
}
```

Run it with `javser run-ast your_file.jvs`. The `run` command still uses the older runtime; the new standard-library integration is in `run-ast`.

## Available source-level calls

| Module | Functions |
|---|---|
| `string` | `upper`, `lower`, `trim`, `reverse`, `capitalize`, `length`, `repeat`, `words` |
| `math` | `sqrt`, `pow`, `clamp`, `factorial`, `gcd`, `lcm`, `is_prime`, `round`, `floor`, `ceil` |
| `datetime` | `now`, `unix` |
| `json` | `stringify`, `stringify_pretty`, `is_valid` |
| `path` | `extension`, `file_name`, `parent` |
| `crypto` | `sha256`, `sha512` |
| `collections` | Rust API only for now |
| `http` | Rust async and blocking APIs; source-level async integration planned |

Dotted calls are parsed as namespaced function calls and checked by the static type checker. Standard-library functions execute through the AST interpreter. Invalid argument counts and types return runtime errors.

## Rust API

The full Rust API also provides Unicode string helpers, collection algorithms, UTC formatting, JSON parse/serialization, path utilities, secure OS random bytes, and an async HTTP client. See `examples/part18_standard_library.rs`.

Runnable source example: `examples/part18_stdlib.jvs`. The Tokio HTTP client is async. Part 22 also adds a blocking Rust API at `javser::http_client`; source-level HTTP calls and async integration remain future work. `json.parse`, collection operations, and secure random bytes are Rust API features pending source-language value construction and async integration.

## Run checks

```sh
cargo test
cargo run --example part18_standard_library
cargo run -- run-ast examples/part18_stdlib.jvs
cargo run -- check-types examples/part18_stdlib.jvs
```
