use javser::http_client::HttpClient;
use std::{env, time::Duration};

fn main() {
    let Some(url) = env::args().nth(1) else {
        println!("Part 22 HTTP Client");
        println!("Usage: cargo run --example part22_http_client -- https://example.com");
        println!("Supported: GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS");
        return;
    };

    let client = match HttpClient::new(Duration::from_secs(10)) {
        Ok(client) => client,
        Err(error) => { eprintln!("HTTP client setup failed: {error}"); std::process::exit(1); }
    };
    match client.get(&url) {
        Ok(response) => {
            println!("Status: {}", response.status);
            println!("Success: {}", response.is_success());
            if let Some(content_type) = response.content_type { println!("Content-Type: {content_type}"); }
            println!("{}", response.body);
        }
        Err(error) => { eprintln!("HTTP request failed: {error}"); std::process::exit(1); }
    }
}
