# Part 21 — Debugger

Javser now includes an interactive debugger integrated with the direct AST interpreter.

## Start

```bash
javser debug examples/part21_debugger.jvs
```

Execution pauses before the first executable statement. Enter commands at the debugger prompt:

| Command | Action |
|---|---|
| `break 12` | Set a breakpoint at source line 12 |
| `delete 12` | Remove a breakpoint |
| `breakpoints` | List breakpoints |
| `step` | Execute one statement and pause again |
| `continue` | Resume until a breakpoint |
| `vars` | Show visible variables before the current statement |
| `where` | Show line, column, and call stack |
| `quit` | Stop execution |
| `help` | Show command help |

Breakpoints are checked at statement entry, including statements executed inside functions and loops. Variable inspection reports values visible before the paused statement.

## Rust API

```rust
let mut interpreter = javser::interpreter::AstInterpreter::new();
interpreter.set_debugger(javser::debugger::Debugger::interactive());
interpreter.execute_file("main.jvs")?;
```

The debugger is interactive and reads commands from standard input. It is a source-statement debugger; it does not yet provide expression-level stepping, watch expressions, conditional breakpoints, or a graphical interface. Async functions may execute on worker threads, so interactive debugging of concurrent tasks can interleave pauses.
