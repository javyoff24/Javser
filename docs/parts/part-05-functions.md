# Part 5 — Functions

## Part 5.1: Function declarations

Functions use the `fn` keyword and a brace-delimited body:

```javser
fn greet() {
    // function body
}
```

The parser checks function names, duplicate declarations, and balanced bodies while ignoring braces inside strings and line comments.

## Part 5.2: Typed parameters

Functions can now declare one or more typed parameters:

```javser
fn greet(name: string) {
    // ...
}

fn describe_user(name: string, age: int, active: bool) {
    // ...
}
```

Supported parameter types are `string`, `int`, `float`, `bool`, and `null`. Parameter names must be valid identifiers and unique within the function. Every parameter must have an explicit type. Empty parameter lists remain valid.

This milestone parses and validates parameter declarations only. Function execution, calls, and argument type checking are planned for later milestones.

## CLI validation

```sh
cargo run -- validate-functions examples/part5_functions.jvs
cargo test
```
