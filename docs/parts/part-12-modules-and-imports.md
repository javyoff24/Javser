# Part 12 — Modules and Imports

Part 12 connects multiple Javser source files to the direct AST interpreter.

## Import syntax

An import is written at module scope and uses a quoted path:

```javser
import "lib/math.jvs"
```

The path is resolved relative to the file containing that import. Nested imports are supported, so `math.jvs` can itself import `helpers.jvs` from its own directory.

## Export syntax

Functions exposed by a module use `export fn`:

```javser
export fn add(a: int, b: int) -> int {
    return a + b
}
```

An exported function can call other functions declared in the same module. Module files can also contain ordinary non-exported helper functions.

## Resolution behavior

- Dependencies are expanded before the file that imports them.
- Paths are canonicalized before duplicate detection.
- A module imported more than once is loaded once.
- Nested relative imports resolve from the importing module's directory.
- Circular imports are rejected with the import chain.
- Missing files and malformed import/export directives report the source path and line.
- `check-types` and `run-ast` both use the same module resolver.
- `AstInterpreter::execute_file(path)` is the Rust API for loading and executing a file with imports.

## Commands

```sh
cargo run -- check-types examples/part12_modules/main.jvs
cargo run -- run-ast examples/part12_modules/main.jvs
cargo test --lib modules
cargo test --all-targets
```

The example imports `lib/math.jvs`, which itself imports `helpers.jvs`. The entry point calls an exported function that uses a module-local helper and returns `42`.

## Current boundaries

The current implementation resolves source files into one combined program and one interpreter namespace. This provides working multi-file imports and nested dependencies, but does not yet provide isolated module namespaces, aliases, selective imports, private-symbol enforcement, or exported variables/classes. Only top-level functions can be marked with `export`. These are deliberate boundaries for this milestone rather than implied support.
