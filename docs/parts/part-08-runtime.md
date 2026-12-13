# Part 8 — Runtime

Part 8 connects Javser's existing language facilities to an execution engine. The milestones are implemented incrementally; each step documents what is executable and what remains static or Rust-side.

## Part 8.1 — Runtime architecture

Part 8.1 creates the runtime module and its initial execution context.

### Module layout

\`\`\`text
src/
  runtime/
    mod.rs
    context.rs
\`\`\`

### Runtime values and errors

The runtime reuses JavserValue from the data-structures module through the public RuntimeValue alias. Runtime operations use RuntimeResult<T>, which is the existing structured JavserResult<T> type. This keeps runtime diagnostics consistent with Part 7.

### RuntimeContext

RuntimeContext owns a stack of lexical scopes:

- A new context starts with one global scope.
- define_variable declares a name in the current scope and rejects duplicates there.
- get_variable searches from the innermost scope outwards.
- assign_variable updates the nearest existing binding and never silently declares a new name.
- push_scope and pop_scope enter and leave nested scopes.
- The global scope cannot be popped.
- Inner scopes may shadow outer variables; leaving the inner scope restores the outer binding.

Example Rust API:

\`\`\`rust
use javser::runtime::{RuntimeContext, RuntimeValue};

let mut runtime = RuntimeContext::new();
runtime.define_variable("count", RuntimeValue::Int(1))?;

runtime.push_scope();
runtime.define_variable("count", RuntimeValue::Int(2))?;
assert_eq!(runtime.get_variable("count")?, &RuntimeValue::Int(2));

runtime.pop_scope()?;
assert_eq!(runtime.get_variable("count")?, &RuntimeValue::Int(1));
\`\`\`

### Current boundary

This milestone provides the state container and variable-environment foundation only. It does not yet parse or execute .jvs statements, evaluate expressions through the runtime, execute branches or loops, or call source-level functions. Those capabilities are added in subsequent Part 8 milestones.

Run the focused tests:

\`\`\`sh
cargo test --lib runtime
\`\`\`
