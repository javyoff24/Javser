# Part 36 — Complete Language Grammar

This guide defines the planned complete Javser grammar. It is a target specification, not a claim that every construct is already executable in the current compiler.

## Values and collections

```javser
let names = ["Javy", "Alex"]
let user = { name: "Javy", active: true }
let first = names[0]
let label = user.name
let message = "Welcome, {user.name}"
```

Arrays, objects, indexing, property access, and interpolation must work in expressions and nested structures.

## Declarations

```javser
let title: string = "Javser"
const PORT: int = 8080
mut retries = 0
retries += 1
let [x, y] = [1, 2]
```

Bindings are immutable by default. `mut` explicitly enables reassignment; `const` declares a compile-time constant.

## Operators

The target grammar includes arithmetic, comparison, logical short-circuiting, bitwise operators, ranges (`..` and `..=`), membership (`in`), type checks (`is`), ternary expressions, null coalescing (`??`), and optional property access (`?.`). Precedence is specified in the repository root `LANGUAGE_SPEC.md`.

## Functions and control flow

```javser
fn twice(value: int) -> int { return value * 2 }
let double = (value) => value * 2

for item in names { print(item) }
match status {
    200 => "ok",
    _ => "unknown"
}
```

The target includes lambdas/closures, generics, pattern matching, guards, and exhaustive-match checking. Existing `if/else`, `for`, `while`, `loop`, `break`, `continue`, and `return` remain supported.

## Types and modules

The type system target includes structs, enums, traits/interfaces, implementations, methods, constructors, generic types, nullable/union types, and visibility. Modules support named imports, exports, aliases, and re-exports.

## Errors and concurrency

The target keeps `try/catch/finally`, `throw`, `async fn`, and `await`; it adds error propagation (`?`), `defer`, and generators (`yield`). Task scheduling and cancellation semantics must be defined before concurrency syntax is considered complete.

## Implementation checklist

A grammar feature is complete only when its lexer, parser, AST, semantic/runtime behavior, diagnostics, and automated tests all exist. See `LANGUAGE_SPEC.md` for the full normative target.
