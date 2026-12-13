# Language Overview

This guide is a map of the language features documented in the repository. It is not a replacement for the detailed part guides.

## Basic values

The language runtime includes strings, integers, floating-point numbers, booleans, and null values.

```javser
let title = "Javser"
let version = 1
let stable = false
let nothing = null
```

## Functions

Functions use the `fn` keyword. Parameters and return types can be annotated.

```javser
fn greet(name: string) -> string {
    return "Hello, " + name
}

fn main() -> int {
    output(greet("Javser"))
    return 0
}
```

## Control flow and data

The language documentation covers operators, conditions, loops, functions, and data structures:

- [Operators](part-02-operators.md)
- [Conditions](part-03-conditions.md)
- [Loops](part-04-loops.md)
- [Data structures](part-06-data-structures.md)
- [Error handling](part-07-error-handling.md)

## Runtime and type checking

Javser has a lexer, parser, AST, direct AST interpreter, and a static type-system module. Read the [runtime](part-08-runtime.md), [parser and AST](part-09-parser-ast.md), [interpreter](part-10-direct-ast-interpreter.md), and [type system](part-11-type-system.md) guides for implementation details.

## Important compatibility note

Syntax and feature availability can change while the language is under development. Prefer runnable examples in the repository over assumptions based on another language.
