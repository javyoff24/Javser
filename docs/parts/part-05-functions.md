# Part 5 — Functions

## Part 5.1: Function declarations

Javser introduces function declarations using the `fn` keyword:

```javser
fn greet() {
    // function body
}
```

At this milestone, functions have a name, an empty parameter list, and a brace-delimited body. Nested braces, strings, and `//` comments are handled while locating the end of a function. Duplicate function names are rejected.

Parameters, return values, function calls, and execution are intentionally deferred to later Part 5 milestones.

## CLI validation

```sh
cargo run -- validate-functions examples/part5_functions.jvs
```
