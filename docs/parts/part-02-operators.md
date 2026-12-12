# Part 2 — Operators

Part 2 adds an expression lexer, parser, and evaluator in Rust.

## Arithmetic

| Operator | Meaning |
| --- | --- |
| `+` | Addition; also concatenates two strings |
| `-` | Subtraction |
| `*` | Multiplication |
| `/` | Division |
| `%` | Remainder |

## Comparison

`==`, `!=`, `>`, `>=`, `<`, `<=`

Comparison returns a boolean value. Numeric values and strings of the same type can be ordered.

## Logical

`and`, `or`, `not`

Logical operators require boolean values.

## Parentheses and precedence

From highest to lowest:

1. Parentheses and unary operators (`-`, `not`)
2. Multiplication, division, remainder
3. Addition and subtraction
4. Comparisons
5. Equality (`==`, `!=`)
6. Logical `and`
7. Logical `or`

## CLI

```sh
cargo run -- eval "10 + 5 * 2"
cargo run -- eval "(10 + 5) * 2"
cargo run -- eval "true and not false"
cargo run -- eval '"Hello " + "Javser"'
```

The evaluator can resolve variables supplied through its Rust API. Connecting expressions to Javser source-level `let` declarations is a planned integration step.

## Errors

The evaluator reports unknown identifiers, invalid operand types, division by zero, malformed expressions, and integer overflow.
