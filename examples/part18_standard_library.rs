use std::time::Duration;

use javser::stdlib::{crypto, datetime, json, math, path, string};
use javser::data_structures::JavserValue;
use javser::stdlib::http::HttpClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Uppercase: {}", string::capitalize("javser"));
    println!("Factorial: {}", math::factorial(6)?);
    println!("UTC now: {}", datetime::format_utc(datetime::now_unix_seconds()?));
    println!("SHA-256: {}", crypto::sha256("Javser"));
    println!("File extension: {:?}", path::extension("src/main.rs"));

    let value = json::parse(r#"{"language":"Javser","version":18}"#)?;
    println!("JSON: {}", json::stringify_pretty(&value)?);
    let unique = javser::stdlib::collections::unique(&[
        JavserValue::Int(1), JavserValue::Int(1), JavserValue::Int(2),
    ]);
    println!("Unique values: {}", unique.len());

    // Network calls are opt-in; set JAVSER_EXAMPLE_HTTP_URL to a trusted endpoint.
    if let Ok(url) = std::env::var("JAVSER_EXAMPLE_HTTP_URL") {
        let client = HttpClient::new(Duration::from_secs(10))?;
        let response = client.get(&url).await?;
        println!("HTTP {} ({} bytes)", response.status, response.body.len());
    }
    Ok(())
}
