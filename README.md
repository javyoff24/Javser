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
cargo run -- condition "18 >= 18 and true"
cargo run -- validate-flow examples/part3_conditions.jvs
cargo run -- validate-loops examples/part4_loops.jvs
cargo run -- validate-functions examples/part5_functions.jvs
cargo run -- validate-function-calls examples/part5_functions.jvs
cargo run -- validate-function-results examples/part5_functions.jvs
cargo run -- validate-recursion examples/part5_functions.jvs
cargo run -- validate-scopes examples/part5_functions.jvs
cargo run -- validate-nested-calls examples/part5_functions.jvs
cargo run -- validate-all-functions examples/part5_functions.jvs
```

## Part 3 — Conditions

Part 3 adds boolean condition evaluation, `if` / `else if` / `else` block validation, and nested-block brace checking. Conditional block execution and full integration with variable declarations are future work.

## Part 4 — Loops

The Javser `for` syntax is `for i from 1 to 10`; the endpoint is inclusive. Optional `step` supports custom increments and negative steps for descending loops. Part 4 also adds `loop`, `while`, `break` / `continue`, Rust execution helpers, and source structure validation. Executing .jvs loop bodies and full runtime integration remain future work.

## Part 6 — Data Structures

Part 6.1 adds the Rust-side value model for arrays, lists, objects, and string-keyed maps. Part 6.2 adds read/update/remove operations by index or key. Part 6.3 adds typed nested paths for deep reads, updates, and removals. Part 6.4 adds Rust collection utilities: sort, reverse, contains, find, filter, map, and clear. Part 6.5 adds borrowing iterators, indexed iteration, and for_each callbacks for arrays and lists. These are Rust library APIs; proposed `.jvs` syntax is documented in the Part 6 examples but is not parsed or executed yet.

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
  part3/
    mod.rs
    conditions.rs
  part4/
    mod.rs
    loops.rs
  part5/
    mod.rs
    functions.rs
    parameters.rs
    returns.rs
    calls.rs
    validation.rs
    results.rs
    defaults.rs
    overloading.rs
    recursion.rs
    scopes.rs
    nested.rs
examples/
  variables.jvs
  part2_operators.jvs
  part3_conditions.jvs
  part4_loops.jvs
  part5_functions.jvs
docs/
  parts/
    part-02-operators.md
    part-03-conditions.md
    part-04-loops.md
```

Each milestone gets its own folder or documentation/example files to keep the compiler organized.

## Part 5 — Functions

Part 5.1 adds named function declarations. Part 5.2 adds typed parameters. Part 5.3 adds optional return type annotations (`-> string`, `-> int`, `-> float`, `-> bool`, `-> null`) and basic `return expression` recognition. Part 5.4 adds function-call parsing, nested argument parsing, declaration lookup, and argument-count validation. Part 5.5 adds typed variable initializers from function calls and checks the declared destination type against the function return type. Part 5.6 adds typed literal default parameter values and allows callers to omit trailing defaulted arguments. Part 5.7 supports function overloading by parameter type signature and resolves calls with literal arguments. Part 5.8 detects direct and mutual recursion using the function-call graph. Part 5.9 validates function-local variable scopes, duplicate declarations, and nested-block shadowing. Part 5.10 discovers and validates nested and combined function calls at every call level. Part 5.11 adds a unified validation pipeline and a complete static validation report. Part 5.12 adds end-to-end regression coverage and a CI smoke test for the complete example. Function execution, runtime value storage, argument evaluation and binding, and full expression type inference remain future work.

Example:

```javser
fn greet(name: string) -> string {
    return "Hello, " + name
}

fn add(a: int, b: int) -> int {
    return a + b
}
```

