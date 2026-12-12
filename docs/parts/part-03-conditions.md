# Part 3 — Conditions

Part 3 adds boolean condition evaluation and structural validation for conditional blocks.

## Syntax

```javser
if age >= 18 {
    // Adult branch
} else if age >= 13 {
    // Teen branch
} else {
    // Child branch
}
```

Nested `if` blocks are supported. Conditions use Part 2 comparison and logical operators and must produce a boolean.

## CLI

```sh
cargo run -- condition "18 >= 18 and true"
cargo run -- validate-flow examples/part3_conditions.jvs
```

`condition` evaluates a boolean expression. `validate-flow` checks conditional headers and balanced braces. Executing block bodies and integrating declarations into the same source parser are future work.
