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
```

## Current scope

Part 1 implements a lexer, parser, primitive type inference, explicit type checking, and a `check` CLI command. Expressions, operators, control flow, functions, and language-level input/output are planned for later parts.

## Project

- Name: Javser
- Implementation language: Rust
- Domain: Backend programming language
- License: MIT
