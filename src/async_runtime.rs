//! Tokio-backed asynchronous execution primitives for Javser host integrations.
//!
//! This module provides a real multi-thread Tokio runtime, task spawning,
//! joining, non-blocking sleeps, and timeouts. The AST interpreter also uses
//! Tokio's blocking worker pool to schedule source-level `async fn` tasks.
use std::{future::Future, time::Duration};
use tokio::{runtime::{Builder, Runtime}, task::{JoinError, JoinHandle}, time::error::Elapsed};

/// Owns a Tokio multi-thread runtime for executing asynchronous Javser work.
pub struct AsyncRuntime {
    runtime: Runtime,
}

impl AsyncRuntime {
    /// Creates a runtime using the available CPU count, with at least two workers.
    pub fn new() -> std::io::Result<Self> {
        let workers = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(2)
            .max(2);
        Self::with_worker_threads(workers)
    }

    /// Creates a runtime with an explicit worker-thread count.
    pub fn with_worker_threads(worker_threads: usize) -> std::io::Result<Self> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(worker_threads.max(1))
            .enable_time()
            .thread_name("javser-async")
            .build()?;
        Ok(Self { runtime })
    }

    /// Runs one future to completion on this runtime.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }

    /// Starts a future immediately on the runtime's worker pool.
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.runtime.spawn(future)
    }

    /// Returns the number of worker threads configured for this runtime.
    pub fn worker_threads(&self) -> usize {
        self.runtime.metrics().num_workers()
    }
}

/// Waits without blocking a Tokio worker thread.
pub async fn sleep_async(duration: Duration) {
    tokio::time::sleep(duration).await;
}

/// Awaits every task. Tasks are already running concurrently after spawn.
pub async fn join_all<T: Send + 'static>(
    tasks: Vec<JoinHandle<T>>,
) -> Vec<Result<T, JoinError>> {
    let mut results = Vec::with_capacity(tasks.len());
    for task in tasks {
        results.push(task.await);
    }
    results
}

/// Stops waiting when the duration expires; the task itself is not cancelled.
pub async fn timeout<F: Future>(
    duration: Duration,
    future: F,
) -> Result<F::Output, Elapsed> {
    tokio::time::timeout(duration, future).await
}

/// Explicitly aborts a spawned task. Its JoinHandle can still be awaited
/// to observe the cancellation result.
pub fn cancel<T>(task: &JoinHandle<T>) {
    task.abort();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

    #[test]
    fn runs_async_future_to_completion() {
        let runtime = AsyncRuntime::with_worker_threads(2).unwrap();
        let value = runtime.block_on(async {
            sleep_async(Duration::from_millis(1)).await;
            42
        });
        assert_eq!(value, 42);
        assert!(runtime.worker_threads() >= 1);
    }

    #[test]
    fn spawned_tasks_run_and_join() {
        let runtime = AsyncRuntime::with_worker_threads(2).unwrap();
        let count = Arc::new(AtomicUsize::new(0));
        let results = runtime.block_on(async {
            let mut tasks = Vec::new();
            for value in 1..=4 {
                let count = Arc::clone(&count);
                tasks.push(runtime.spawn(async move {
                    sleep_async(Duration::from_millis(2)).await;
                    count.fetch_add(value, Ordering::SeqCst);
                    value * 10
                }));
            }
            join_all(tasks).await
        });
        let mut values: Vec<_> = results.into_iter().map(Result::unwrap).collect();
        values.sort_unstable();
        assert_eq!(values, vec![10, 20, 30, 40]);
        assert_eq!(count.load(Ordering::SeqCst), 10);
    }

    #[test]
    fn timeout_reports_expiration() {
        let runtime = AsyncRuntime::with_worker_threads(1).unwrap();
        let result = runtime.block_on(timeout(
            Duration::from_millis(1),
            sleep_async(Duration::from_millis(20)),
        ));
        assert!(result.is_err());
    }

    #[test]
    fn cancellation_stops_a_spawned_task() {
        let runtime = AsyncRuntime::with_worker_threads(1).unwrap();
        let task = runtime.spawn(async {
            sleep_async(Duration::from_secs(30)).await;
            7
        });
        cancel(&task);
        let result = runtime.block_on(async { task.await });
        assert!(result.is_err());
    }
}
