# Part 8 — Runtime

Part 8 connects Javser's existing language facilities to an execution engine. The milestones are implemented incrementally; each step documents what is executable and what remains static or Rust-side.

## Part 8.1 — Runtime architecture

Part 8.1 creates the runtime module and its initial execution context.

### Module layout

```text
src/
  runtime/
    mod.rs
    context.rs
    value.rs
```

### Runtime values and errors

The runtime reuses `JavserValue` from the data-structures module through the public `RuntimeValue` alias. Runtime operations use `RuntimeResult<T>`, the existing structured `JavserResult<T>` type. This keeps runtime diagnostics consistent with Part 7.

### RuntimeContext

RuntimeContext owns a stack of lexical scopes:

- A new context starts with one global scope.
- `define_variable` declares a name in the current scope and rejects duplicates there.
- `get_variable` searches from the innermost scope outwards.
- `assign_variable` updates the nearest existing binding and never silently declares a new name.
- `push_scope` and `pop_scope` enter and leave nested scopes.
- The global scope cannot be popped.
- Inner scopes may shadow outer variables; leaving the inner scope restores the outer binding.

Example Rust API:

```rust
use javser::runtime::{RuntimeContext, RuntimeValue};

let mut runtime = RuntimeContext::new();
runtime.define_variable("count", RuntimeValue::Int(1))?;

runtime.push_scope();
runtime.define_variable("count", RuntimeValue::Int(2))?;
assert_eq!(runtime.get_variable("count")?, &RuntimeValue::Int(2));

runtime.pop_scope()?;
assert_eq!(runtime.get_variable("count")?, &RuntimeValue::Int(1));
```

## Part 8.2 — Runtime values

Part 8.2 keeps one canonical value representation: `RuntimeValue` remains an alias of `JavserValue`. This avoids duplicate enums and conversion overhead between the data-structures and runtime layers.

The runtime exports these helpers:

- `runtime_type(value)` returns the matching `ValueType`.
- `expect_string`, `expect_int`, `expect_float`, and `expect_bool` read exact primitive types.
- `expect_number` accepts either an integer or float and returns `f64`; it does not accept booleans or strings.
- Strict accessors do not silently convert values (for example, an integer is not accepted by `expect_float`).
- `to_display_string` formats primitive values and renders arrays, lists, objects, and maps as compact JSON.
- Type mismatches use structured TypeError diagnostics (`E002`). A structured value that cannot be serialized for display, such as one containing NaN, produces a RuntimeError (`E003`).

Example:

```rust
use javser::runtime::{expect_int, runtime_type, to_display_string, RuntimeValue};

let answer = RuntimeValue::Int(42);
assert_eq!(expect_int(&answer)?, 42);
assert_eq!(runtime_type(&answer).as_str(), "int");
assert_eq!(to_display_string(&answer)?, "42");
```

No implicit truthiness, string-to-number conversion, or arithmetic semantics are introduced here. Operator execution is connected in Part 8.6.

### Current boundary

Part 8.1–8.2 provides runtime state and value helpers as Rust APIs. It does not yet parse or execute `.jvs` statements, evaluate source expressions through the runtime, execute branches or loops, or call source-level functions. Those capabilities are added in subsequent milestones.

Run the focused tests:

```sh
cargo test --lib runtime
```

## Part 8.3 — Variable execution

Part 8.3 adds `execute_variable_declarations(source, context)` and the `javser run-vars <file.jvs>` command.

The runtime now executes top-level literal declarations in both supported Part 1 forms:

```javser
let title: "Javser"
let count: int = 7
let ratio: float = 1.5
let enabled: bool = true
let empty: null
```

It stores each value in `RuntimeContext`, applies explicit type checks, rejects duplicate names, ignores blank lines and `//` comments, and preserves escaped string characters. A declaration batch is transactional: if a later line fails, earlier declarations from that same batch are rolled back. Errors retain line locations and use the shared diagnostic codes.

The current executor handles only top-level declarations initialized with literals. Variable references, expressions, reassignment, and declarations inside control-flow/function blocks are not executed yet.


## Part 8.4 — If / else execution

Part 8.4 adds executable conditional branches through `execute_conditionals(source, context)` and the `javser run-if <file.jvs>` command.

Supported source syntax:

```javser
let age: int = 20

if age >= 18 {
    let access: true
} else if age >= 13 {
    let access: false
} else {
    let access: false
}
```

The runtime evaluates conditions using the Part 2 expression evaluator and values already visible in `RuntimeContext`. It executes only the first matching branch, supports nested conditionals, and creates a lexical scope for each selected branch. Branch-local declarations do not leak outside that branch. Conditions must produce booleans; unsupported structured values in expressions and non-boolean conditions produce typed diagnostics.

The current statement executor supports literal `let` declarations inside conditional bodies. It does not yet execute assignments, print/output statements, loops, function calls, or arbitrary expressions as statements. The CLI reports the number of literal variable declarations executed across the file, including top-level declarations and declarations in selected branches; it is not yet a general-purpose `run` command.

Run:

```sh
cargo run -- run-if examples/part8_conditionals.jvs
cargo test --lib runtime
```


## Part 8.5 — Loop execution

Part 8.5 adds `execute_loops(source, context)` and the CLI command `javser run-loops <file.jvs>`.

Supported loop forms:

```javser
for i from 1 to 5 {
    total += i
}

for i from 5 to 1 step -1 {
    // descending inclusive range
}

while count < 3 {
    count += 1
}

loop {
    count += 1
    if count >= 5 {
        break
    }
}
```

The runtime supports inclusive ascending and descending `for` ranges, optional integer steps, `while`, unconditional `loop`, nested `if / else if / else` blocks, and `break` / `continue`. Loop variables live in a per-iteration scope and do not leak after the loop. Each loop is protected by the shared one-million-iteration limit.

To make `while` useful, this milestone also supports assignments inside loop bodies: `=`, `+=`, `-=`, `*=`, `/=`, and `%=`. Assignment expressions use the existing Part 2 evaluator and update an already-declared variable. Loop conditions and bounds can read visible primitive variables. The current `for` bounds and step are single expression tokens (for example, literals or variable names), not multi-token arithmetic expressions.

The loop executor currently supports literal `let` declarations, assignments, nested conditionals, nested loops, and loop-control statements. Function calls, output statements, collection expressions, and arbitrary standalone expressions are not yet executable. The command reports how many variable declarations were executed; assignments are not included in that count.

Run:

```sh
cargo run -- run-loops examples/part8_loops.jvs
cargo test --lib runtime
```

## Part 8.6 — Operator runtime integration

Part 8.6 connects the existing Part 2 expression evaluator to RuntimeContext through evaluate_runtime_expression(expression, context). The bridge reads visible runtime variables, respects nearest-scope shadowing, evaluates arithmetic, comparisons, logical operators, unary operators, and string concatenation, then converts the result back to JavserValue.

Supported runtime expression values are int, float, bool, and string. Null and collection values are rejected explicitly until the expression language defines their literal and operator semantics. Type errors use E002; evaluation failures such as division by zero and unresolved identifiers use E003.

The CLI also provides javser eval-runtime <expression> for expressions without preloaded variables. This milestone exposes the runtime expression API; it does not yet make expression initializers, assignments, or arbitrary expression statements executable in .jvs source files.

Run:

```sh
cargo run -- eval-runtime "10 + 5 * 2"
cargo test --lib runtime
```


## Part 8.7 — Function calls

Part 8.7 adds `execute_function_call(source, function_name, arguments, caller)`. It parses source-level function declarations, evaluates each supplied argument expression against the caller's runtime variables, selects a matching overload using the resulting runtime types, and binds values to typed parameters in a child scope. Literal default arguments are applied when optional parameters are omitted. The function's simple return expression is evaluated in that local scope and checked against its declared return type.

Example Rust API:

```rust
use javser::runtime::{execute_function_call, RuntimeContext, RuntimeValue};

let source = "fn add(a: int, b: int) -> int { return a + b }";
let caller = RuntimeContext::new();
let arguments = vec!["10".to_string(), "20".to_string()];
let result = execute_function_call(source, "add", &arguments, &caller)?;
assert_eq!(result, RuntimeValue::Int(30));
```

This milestone currently supports primitive argument expressions, typed parameters, literal defaults, overload selection, and one simple return expression. Function bodies containing other statements, nested function calls inside expressions, early returns from nested blocks, and source-level call statements are not yet supported. Those are separate runtime milestones; this API is currently called from Rust.

Run:

```sh
cargo test --lib runtime
```


## Part 8.8 — Return and lexical scope

Part 8.8 adds a small function-body executor used by `execute_function_call`. Function bodies can now declare local variables with inferred or explicit primitive types, assign to existing local/parameter variables, and return an evaluated expression. A return immediately exits the function; later statements are not executed. Local declarations are stored in the function's child scope and never mutate the caller's context.

Standalone braces create nested lexical scopes. Inner scopes may shadow outer names, and the previous binding becomes visible again when the inner scope closes. A variable declared inside a nested scope is unavailable after that scope ends. Duplicate declarations in one scope and local type mismatches produce structured errors.

Example: see `examples/part8_function_scope.jvs`.

Current boundary: only standalone `{` and `}` lines create nested scopes. Function-body `if`, loops, `try/catch`, nested calls in expressions, and multi-statement lines are not executed by this milestone. A missing return produces `null`; a declared non-null return type is checked against the result.

Run:

```sh
cargo test --lib runtime::function_body
cargo test --lib runtime
```


## Part 8.9 — Runtime exception handling

Part 8.9 adds reusable runtime semantics for `throw`, typed `catch` matching, custom diagnostic codes, and guaranteed `finally` execution.

Public Rust APIs:

- `execute_throw(expression, context)` throws a quoted string or a string-valued variable as a structured RuntimeError (`E003`). Non-string values produce TypeError (`E002`).
- `CatchMatcher::Any`, `Kind`, `Code`, and `Custom` select which errors a handler catches.
- `execute_try_catch(try_block, matcher, catch_block, finally_block)` runs the matching catch handler and always invokes finally, including when an error remains uncaught.
- `custom_runtime_error(name, message, registry)` creates a custom error and applies its registered `E100–E998` code.

If the finally closure itself fails, that cleanup error takes precedence over the pending success or earlier error. This rule is explicit and covered by tests.

Current boundary: these are runtime Rust APIs. Source-level `.jvs` `try/catch/throw/finally` blocks are still not executed by the function-body parser, and catch variables are passed as structured errors to the Rust catch closure rather than bound in a `.jvs` scope. End-to-end source execution is reserved for Part 8.10.

Run:

```sh
cargo test --lib runtime::exceptions
cargo test --lib runtime
```


## Part 8.10 — Unified source runner

Part 8.10 introduces `execute_program(source, context)` and the CLI command:

```sh
cargo run -- run examples/part8_runtime.jvs
```

The runner extracts function declarations, invokes `fn main()` when present (otherwise it executes top-level statements), and composes the existing runtime layers for variable declarations, assignments, conditionals, loops, expressions, and standalone function-call statements. Function call results are included in the execution report and printed by the CLI.

Example:

```javser
fn add(a: int, b: int) -> int {
    return a + b
}

fn main() {
    let total: int = 0
    for i from 1 to 5 {
        total += i
    }
    if total == 15 {
        let status: string = "done"
    }
    add(total, 27)
}
```

Current boundaries are explicit: function calls must be standalone statements at the entry point's top level, and function bodies still use the Part 8.8 statement subset. Function calls nested inside control-flow blocks, assignment from a function result, recursive or nested calls inside expressions, source-level `try/catch/throw/finally`, and collection expressions are not yet executed by this runner. The Part 8.9 exception APIs remain available from Rust.

Run:

```sh
cargo test --lib runtime::program
cargo run -- run examples/part8_runtime.jvs
cargo test --all-targets
```

Part 8.10 completes the first unified runtime runner, not a fully-featured production interpreter. Parser and runtime coverage will continue to expand beyond Part 8.
