# Javser

Javser is an experimental backend-focused programming language implemented in Rust.

## Part 1 — Language foundation

The first milestone defines variable declarations and their primitive value types.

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
cargo test
cargo run -- check examples/variables.jvs
cargo run -- eval "10 + 5 * 2"
```

## Current scope

Part 1 implements variable declarations, primitive type inference, explicit type checking, and the `check` CLI command. Part 2 adds arithmetic, comparison, logical operators, precedence, parentheses, and an expression evaluator. Source-level expressions inside `let` declarations will be connected in a later integration step.

## Project

- Name: Javser
- Implementation language: Rust
- Domain: Backend programming language
- License: MIT


## Development structure

```text
src/
  main.rs
  part2/
    mod.rs
    operators.rs
examples/
  variables.jvs
  part2_operators.jvs
docs/
  parts/
    part-02-operators.md
```

Each milestone gets its own folder or documentation/example files to keep the compiler organized.
