# Part 4 — Loops

Part 4 introduces loop execution helpers and source structure validation.

## Javser for syntax

The official syntax is:

```javser
for i from 1 to 10 {
    // 1, 2, 3, ..., 10
}
```

**The `to` endpoint is inclusive:** the final value is part of the loop.

Use `step` to control the increment:

```javser
for i from 1 to 10 step 2 {
    // 1, 3, 5, 7, 9
}

for i from 5 to 1 step -1 {
    // 5, 4, 3, 2, 1
}
```

A step of zero is invalid. If omitted, the step defaults to 1.

## Other loops

```javser
loop {
    // repeat until break
}

while count < 5 {
    // repeat while condition is true
}
```

Use `break` to exit a loop and `continue` to skip to its next iteration.

## CLI

```sh
cargo run -- validate-loops examples/part4_loops.jvs
```

The Rust API provides `run_loop`, `run_while`, and inclusive `run_for`.
Execution is capped at 1,000,000 iterations to guard against accidental
infinite loops. The source validator checks loop headers, braces, and whether
`break` / `continue` are inside a loop.

Important: this milestone validates loop syntax and provides Rust execution
helpers; it does not yet execute loop bodies written in a .jvs file or bind
the `for` variable into the language runtime. Full parser/runtime integration
is a later milestone.
