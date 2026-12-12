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

## Part 5.5: Store a function result

A function call can initialize a typed variable:

```javser
fn add(a: int, b: int) -> int {
    return a + b
}

fn main() {
    let total: int = add(10, 20)
}
```

The Part 5.5 parser records the destination variable, declared type, called function, and arguments. Validation checks that the function exists, the argument count is correct, and the destination type matches the function's declared return type. Functions without an explicit return type cannot be assigned to a typed result yet.

This milestone validates and records the assignment structure; it does not execute the function or calculate/store a runtime value.

Run:

```sh
cargo run -- validate-function-results examples/part5_functions.jvs
cargo test
```

## Part 5.6: Default parameters

Parameters may specify a literal default value after `=`:

```javser
fn greet(name: string, title: string = "Guest") -> string {
    return "Hello, " + title + " " + name
}

fn main() {
    greet("Javy")
    greet("Javy", "Developer")
}
```

Supported defaults are literals matching the declared parameter type: strings, integers, floats, booleans, and `null`. A required parameter cannot appear after a parameter with a default. Calls may omit trailing defaulted parameters, but must still supply every required argument. Calls with too few required arguments or too many arguments are rejected.

The parser records default values and validates call arity. It does not yet execute functions or substitute defaults into runtime parameter bindings.

Run:

```sh
cargo run -- validate-function-calls examples/part5_functions.jvs
cargo test
```


## Part 5.7: Function overloading

Javser allows multiple functions to share a name when their parameter type signatures differ:

```javser
fn display(value: int) {
    // Display an integer.
}

fn display(value: string) {
    // Display a string.
}

display(42)
display("Javser")
```

A repeated name with the exact same parameter types is rejected. Calls to overloaded functions are resolved using the types of literal arguments (`string`, `int`, `float`, `bool`, and `null`). The selected overload is also used when validating a typed function-result assignment.

When an overloaded call uses an argument whose type cannot yet be inferred (such as a variable or nested call), validation reports that limitation rather than guessing. Full variable and expression type inference is reserved for later integration.

Run:

```sh
cargo run -- validate-function-calls examples/part5_functions.jvs
cargo test
```


## Part 5.8: Recursion

A function may call itself, and multiple functions may call one another recursively:

```javser
fn countdown(number: int) {
    if number > 0 {
        countdown(number - 1)
    }
}
```

The recursion analyzer builds a function-call graph and detects both direct recursion and mutual recursion. The validator also checks that recursive calls refer to declared functions and satisfy the existing argument-count rules.

This milestone analyzes source code; it does not execute recursive functions or enforce runtime recursion-depth limits. Expression and variable type inference remain future work.

Run:

```sh
cargo run -- validate-recursion examples/part5_functions.jvs
cargo test
```


## Part 5.9: Local scope

Variables declared inside a function are local to that function. Function parameters share the outer function scope, so redeclaring a parameter name in that scope is rejected. A name cannot be declared twice in the same block, while a nested block may shadow a name from an outer block. Separate functions have separate scopes.

```javser
fn greet(name: string) {
    let message: string = "Hello"
    if true {
        let message: string = "Welcome"
    }
}
```

The scope validator checks local declaration names and block nesting. It is a static validation step: runtime variable storage, lookup, and lifetime are not implemented yet.

Run:

```sh
cargo run -- validate-scopes examples/part5_functions.jvs
cargo test
```


## Part 5.10: Nested and combined function calls

Function calls may be used as arguments to other function calls:

```javser
fn calculate(first: int, second: int) -> int {
    return first + second
}

fn multiply(value: int) -> int {
    return value * 2
}

fn main() {
    multiply(calculate(10, 5))
    calculate(multiply(2), multiply(3))
}
```

The call parser now discovers both outer and inner calls. Validation checks every call level, including whether each nested function exists and receives an allowed number of arguments. Calls are currently analyzed statically; this milestone does not execute the nested expressions or pass runtime return values between functions.

Run:

```sh
cargo run -- validate-nested-calls examples/part5_functions.jvs
cargo test
```


## Part 5.11: Unified validation and integration

The new `validate-all-functions` command runs the Part 5 checks through one entry point. It validates function declarations and typed parameters, regular and nested calls, argument counts and overloads, typed result assignments, recursion detection, and function-local scopes.

```sh
cargo run -- validate-all-functions examples/part5_functions.jvs
cargo test
```

The validator returns a report containing parsed functions, discovered calls, result assignments, and recursive function names. Ordinary local literal declarations are not mistaken for function-result assignments, and nested calls may initialize typed variables.

This is still static analysis: function bodies are not executed, arguments are not evaluated or bound at runtime, and inferred types for arbitrary expressions are not yet available.


## Part 5.12: Final tests and CI verification

Part 5 now has an end-to-end regression test that validates the complete `examples/part5_functions.jvs` program through `validate_all_functions`. Additional tests cover invalid argument counts, duplicate function signatures, and recursion reporting.

GitHub Actions runs the full Rust test suite, executes the Part 5 example through the real CLI command, and builds the optimized release binary.

```sh
cargo test --all-targets
cargo run -- validate-all-functions examples/part5_functions.jvs
cargo build --release
```

Part 5 is complete as a static function parser and validator. It still does not execute function bodies or provide runtime parameter binding, return-value evaluation, or full expression type inference; those belong to a future runtime milestone.