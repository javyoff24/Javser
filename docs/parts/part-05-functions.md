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

## Part 5.3: Return types and return statements

A function may declare its return type with `->` after the parameter list:

```javser
fn add(a: int, b: int) -> int {
    return a + b
}

fn greet(name: string) -> string {
    return "Hello, " + name
}
```

Supported return type annotations are `string`, `int`, `float`, `bool`, and `null`. The parser records the optional return type and recognizes line-based `return expression` statements. An empty `return` is rejected.

At this stage, return expressions are stored as source text. Their evaluation, checking that the returned value matches the declared type, and enforcing that every code path returns a value are future work.

## Part 5.4: Function calls

A declared function can be called by name, with arguments in parentheses:

```javser
fn add(a: int, b: int) -> int {
    return a + b
}

fn main() {
    add(10, 20)
}
```

The call parser supports nested calls and commas inside string literals. Validation checks that called functions are declared and that the number of arguments matches the parameter count. Argument expressions are preserved as source text; evaluating arguments, binding them to local parameter variables, and checking their types are later milestones.

Run the call validator:

```sh
cargo run -- validate-function-calls examples/part5_functions.jvs
```

## CLI validation

```sh
cargo run -- validate-functions examples/part5_functions.jvs
cargo test
```
