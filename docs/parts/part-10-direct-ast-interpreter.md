# Part 10 — Direct AST Interpreter

Part 10 completes the first executable interpreter that evaluates Javser's parsed abstract syntax tree (AST) directly. The run-ast command no longer routes through the legacy source runtime or formats source code before execution.

## Execute a program

    cargo run -- run-ast examples/part10_interpreter.jvs

The example defines a recursive function with a default parameter, invokes it from main, executes an inclusive for loop, evaluates a compound boolean condition, and returns a value. Its expected result is:

    Javser: direct AST program executed successfully
    => 21

## Supported language constructs

- Primitive literals: string, integer, float, boolean, and null.
- Variable declarations with inferred or explicit primitive types.
- Identifier lookup through nested lexical scopes.
- Arithmetic, comparison, equality, and short-circuit logical operators.
- String concatenation and numeric promotion between integers and floats.
- Unary negation and logical not.
- Simple and compound assignments.
- if, else if, and else.
- Inclusive for ... from ... to ... step ..., while, and loop.
- break and continue.
- Typed functions, default parameters, overload selection by runtime argument types, nested calls, recursion, and return values.
- try, typed or untyped catch, throw, and finally.
- Source locations on runtime errors.
- A configurable execution-step limit and a maximum function-call depth.

A top-level zero-argument main() (or one whose parameters all have defaults) is called automatically. If there is no callable main, top-level non-function statements are executed in source order.

## Rust API

    use javser::interpreter::{AstInterpreter, DEFAULT_STEP_LIMIT};

    let source = r#"
    fn main() -> int {
        let answer: int = 10 + 5 * 2
        return answer
    }
    "#;

    let mut interpreter = AstInterpreter::new();
    let result = interpreter.execute_source(source)?;
    assert_eq!(result, Some(javser::data_structures::JavserValue::Int(20)));

For an existing context or a custom operation limit, use AstInterpreter::with_context(context, step_limit). The execute_ast and execute_ast_source helpers return the interpreter together with the program's optional result, so callers can inspect final global bindings and the number of executed steps.

## Error and control-flow behavior

- Conditions must evaluate to bool.
- Arithmetic checks integer overflow and division/remainder by zero.
- Variable, parameter, and return annotations are checked at runtime.
- Loop steps cannot be zero; for endpoints are inclusive.
- A thrown value is converted to a diagnostic message. Catch clauses can match the error category name or diagnostic code; a catch without a type handles any error.
- finally executes after normal completion, a caught error, or an uncaught error. A control-flow result or error raised by finally takes precedence over the pending result.
- Interpreter scopes are restored after function calls, blocks, loop bodies, and catch clauses, including error paths.

## Current boundaries

The AST expression model currently covers primitive expressions and function calls. Collection literals, indexing/member expressions, built-in I/O functions, imports, asynchronous tasks, and backend/database APIs are not yet executable through this interpreter. Those features belong to later language milestones. The data-structure library and earlier runtime helpers remain available as Rust APIs.

## Verification

Run the complete test suite and release build:

    cargo test --all-targets
    cargo run -- run-ast examples/part10_interpreter.jvs
    cargo build --release
