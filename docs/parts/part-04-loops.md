# Part 4 — Loops

Part 4 introduces loop execution helpers and source structure validation.

## Syntax

```javser
loop {
    // repeat until break
}

while count < 5 {
    // repeat while condition is true
}

for i in 1..5 {
    // 1, 2, 3, 4
}

for i in 1..=5 {
    // 1, 2, 3, 4, 5
}
```

Use `break` to exit a loop and `continue` to skip to its next iteration.

## CLI

```sh
cargo run -- range 1..5
cargo run -- range 1..=5
cargo run -- validate-loops examples/part4_loops.jvs
```

The Rust API in `src/part4/loops.rs` provides `run_loop`, `run_while`, and
`run_range`. It supports early break and caps execution at 1,000,000 iterations
to guard against accidental infinite loops. The source validator checks loop
headers, braces, and whether `break` / `continue` are inside a loop.

Important: this milestone does not yet execute loop bodies written in a .jvs
file or bind `for` variables into the language runtime. Full parser/runtime
integration is a later milestone.
