# Part 11 — Static Type System

Part 11 introduces a static type system for the direct AST pipeline. The checker runs before AST interpretation and reports type errors with stable diagnostic codes and source locations.

## Supported primitive types

- `string`
- `int`
- `float`
- `bool`
- `null`
- `any` (dynamic escape hatch)

Aliases are available in the Rust type API: `str`, `integer`, `number`, and `boolean`.

## Type rules

- A missing variable annotation is inferred from its initializer.
- Explicit variable, parameter, default argument, and return types are checked.
- `int` values may widen to `float`; narrowing from `float` to `int` is rejected.
- Conditions require `bool`.
- Loop range expressions require `int`.
- Arithmetic and ordering comparisons require numeric operands; string concatenation uses `+`.
- Function calls are checked against registered overloads and required/default parameter counts.
- Assignments are checked against the variable's declared or inferred type.
- Lexical scopes are tracked for blocks, loops, functions, and catch bindings.

## Rust type API

The public `javser::type_system::Type` API also models nullable, union, array, list, map, and object types:

```rust
use javser::type_system::Type;

let maybe_count = Type::parse("int?")?;
let identifier = Type::parse("int | string")?;
let names = Type::parse("Array<string>")?;
let scores = Type::parse("Map<string, float>")?;
# Ok::<(), String>(())
```

These compound types are part of the type model; source-level collection literals, indexing, and member access are not yet implemented by the parser/interpreter. The current source annotation grammar accepts the existing simple identifier form. This distinction prevents the type model from implying that collection expressions already execute.

## Diagnostics

| Code | Meaning |
|---|---|
| T001 | Unknown or malformed type |
| T002 | Unknown variable |
| T003 | Assignment, argument, return, or operator type mismatch |
| T004 | Incompatible comparison |
| T005 | Unsupported call target |
| T006 | Unknown function |
| T007 | No matching overload |
| T008 | Duplicate function signature |
| T009 | Duplicate declaration in the same scope |
| T010 | Loop control outside a loop |

## Commands

```sh
cargo run -- check-types examples/part11_types.jvs
cargo run -- run-ast examples/part11_types.jvs
cargo test --lib type_system
cargo test --all-targets
```

The AST interpreter performs structural validation and static type checking before executing a program. The separate legacy `run` runtime and the original literal-only `check` command remain compatibility entry points; use `run-ast` for the statically checked AST execution path.
