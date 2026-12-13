# Part 17 — Async Runtime and Concurrency

Part 17 introduces Tokio as Javser's asynchronous execution engine. The current implementation provides a real multi-thread runtime through the public Rust API.

## Runtime API

```rust
use std::time::Duration;
use javser::async_runtime::{AsyncRuntime, join_all, sleep_async};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = AsyncRuntime::with_worker_threads(4)?;

    let results = runtime.block_on(async {
        let first = runtime.spawn(async {
            sleep_async(Duration::from_millis(20)).await;
            10
        });
        let second = runtime.spawn(async {
            sleep_async(Duration::from_millis(10)).await;
            20
        });
        join_all(vec![first, second]).await
    });

    for result in results {
        println!("{}", result?);
    }
    Ok(())
}
```

## Available primitives

- AsyncRuntime::new() — create a Tokio multi-thread runtime.
- AsyncRuntime::with_worker_threads(n) — configure worker threads.
- AsyncRuntime::block_on(future) — drive a future to completion.
- AsyncRuntime::spawn(future) — start a concurrent task.
- join_all(tasks) — await a group of spawned tasks.
- sleep_async(duration) — non-blocking timer.
- timeout(duration, future) — stop waiting after a deadline.
- cancel(&task) — abort a spawned task.

## Verification

```sh
cargo test --lib async_runtime
cargo run --example part17_async_runtime
```

## Javser source syntax

Async functions are also available directly in `.jvs` programs:

```javser
async fn square(value: int) -> int {
    return value * value
}

async fn main() -> int {
    let first: Task<int> = square(5)
    let second: Task<int> = square(6)

    let a: int = await first
    let b: int = await second
    return a + b
}
```

Calling an `async fn` schedules it on Javser's Tokio blocking worker pool and returns a `Task<T>` handle. `await task` waits for completion and produces the declared result type. Async tasks may run concurrently. The interpreter currently gives each task a snapshot of the caller's variable context; mutations to interpreter variables inside a task are not merged back into the caller. External effects such as console output remain external effects.

Use `cargo run --quiet -- run-ast examples/part17_async_await.jvs` to execute the source example, and `cargo run --quiet -- check-types examples/part17_async_await.jvs` to type-check it.

## Current boundaries

- Source-level `async fn`, task handles, and `await` are implemented in the AST interpreter.
- Source-level `await` blocks the current interpreter thread while waiting; it is not yet a fully cooperative, suspension-based async interpreter.
- Source-level cancellation and timeout controls are not exposed yet. The Rust API continues to provide `timeout` and `cancel` for host-managed Tokio tasks.
- The synchronous HTTP server and SQLite API remain synchronous.

