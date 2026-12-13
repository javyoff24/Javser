use std::time::Duration;

use javser::async_runtime::{join_all, sleep_async, AsyncRuntime};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = AsyncRuntime::with_worker_threads(2)?;
    let results = runtime.block_on(async {
        let one = runtime.spawn(async {
            sleep_async(Duration::from_millis(10)).await;
            1
        });
        let two = runtime.spawn(async {
            sleep_async(Duration::from_millis(10)).await;
            2
        });
        join_all(vec![one, two]).await
    });

    let mut values = results.into_iter().collect::<Result<Vec<_>, _>>()?;
    values.sort_unstable();
    println!("Concurrent task results: {:?}", values);
    Ok(())
}
