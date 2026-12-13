use javser::logging::{LogLevel, Logger, LoggerConfig, Metrics};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let logger = Logger::new(LoggerConfig {
        minimum_level: LogLevel::Debug,
        console: true,
        file: Some("javser-example.log".into()),
        max_file_bytes: 1024 * 1024,
    })?;

    logger.info("Javser observability example started")?;
    logger.debug("Debug details are enabled")?;
    logger.warn("This is a sample warning")?;

    let metrics = Metrics::new();
    metrics.record_request(200);
    metrics.record_request(404);
    metrics.record_request(503);
    metrics.record_error();

    let snapshot = metrics.snapshot();
    println!(
        "requests={} 2xx={} 4xx={} 5xx={} errors={}",
        snapshot.requests_total,
        snapshot.requests_2xx,
        snapshot.requests_4xx,
        snapshot.requests_5xx,
        snapshot.errors_total
    );
    logger.info("Example completed")?;
    std::fs::remove_file("javser-example.log").ok();
    Ok(())
}
