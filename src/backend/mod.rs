//! A small standard-library HTTP server for Javser source files.
//!
//! Supported source form:
//! server 127.0.0.1:3000 {
//!     get "/" => "Hello"
//!     get "/health" => json "{\"ok\":true}"
//!     post "/echo" => echo
//! }

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;
use std::sync::Arc;
use crate::logging::{Logger, LoggerConfig, Metrics};

pub mod middleware;
pub mod websocket;
pub mod rate_limit;
use rate_limit::{RateLimitConfig, RateLimiter};
use middleware::{Middleware, MiddlewareChain};

const MAX_REQUEST_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseBody {
    Text(String),
    Json(String),
    Echo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub method: String,
    pub path: String,
    pub status: u16,
    pub body: ResponseBody,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub address: String,
    pub routes: Vec<Route>,
    pub middlewares: MiddlewareChain,
    pub rate_limit: Option<RateLimitConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
    pub headers: Vec<(String, String)>,
}

impl HttpResponse {
    fn new(status: u16, content_type: &str, body: Vec<u8>) -> Self {
        Self { status, content_type: content_type.to_owned(), body, headers: Vec::new() }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let reason = match self.status {
            200 => "OK",
            201 => "Created",
            202 => "Accepted",
            204 => "No Content",
            400 => "Bad Request",
            404 => "Not Found",
            405 => "Method Not Allowed",
            413 => "Payload Too Large",
            429 => "Too Many Requests",
            500 => "Internal Server Error",
            _ => "Response",
        };
        let mut response = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n",
            self.status, reason, self.content_type, self.body.len()
        ).into_bytes();
        for (name, value) in &self.headers {
            response.extend_from_slice(format!("{}: {}\r\n", name, value).as_bytes());
        }
        response.extend_from_slice(b"\r\n");
        response.extend_from_slice(&self.body);
        response
    }
}

impl ServerConfig {
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut address = None;
        let mut routes = Vec::new();
        let mut middlewares = MiddlewareChain::new();
        let mut rate_limit = None;
        let mut inside = false;
        let mut closed = false;

        for (index, original) in source.lines().enumerate() {
            let line_number = index + 1;
            let line = original.split_once("//").map_or(original, |(before, _)| before).trim();
            if line.is_empty() { continue; }

            if !inside {
                if closed { return Err(format!("Unexpected content after server block at line {}", line_number)); }
                let header = line.strip_prefix("server ")
                    .ok_or_else(|| format!("Expected 'server host:port {{' at line {}", line_number))?;
                let address_text = header.strip_suffix('{')
                    .ok_or_else(|| format!("Expected '{{' at end of server header at line {}", line_number))?
                    .trim();
                let parsed_address = if address_text.starts_with('"') {
                    serde_json::from_str::<String>(address_text)
                        .map_err(|_| format!("Invalid server address at line {}", line_number))?
                } else {
                    address_text.to_owned()
                };
                if parsed_address.is_empty() || !parsed_address.contains(':') {
                    return Err(format!("Server address must include a host and port at line {}", line_number));
                }
                let port = parsed_address.rsplit(':').next().unwrap_or("");
                if port.parse::<u16>().is_err() {
                    return Err(format!("Invalid server port at line {}", line_number));
                }
                address = Some(parsed_address);
                inside = true;
                continue;
            }

            if line == "}" {
                inside = false;
                closed = true;
                continue;
            }
            if line.starts_with("rate_limit ") {
                if rate_limit.is_some() { return Err(format!("Only one rate_limit declaration is allowed (line {})", line_number)); }
                let parts = line.split_whitespace().collect::<Vec<_>>();
                let ["rate_limit", max, "per", seconds] = parts.as_slice() else {
                    return Err(format!("Expected 'rate_limit <requests> per <seconds>' at line {}", line_number));
                };
                let max = max.parse::<u32>().map_err(|_| format!("Invalid rate-limit request count at line {}", line_number))?;
                let seconds = seconds.parse::<u64>().map_err(|_| format!("Invalid rate-limit window at line {}", line_number))?;
                rate_limit = Some(RateLimitConfig::new(max, Duration::from_secs(seconds)).map_err(|e| format!("{} at line {}", e, line_number))?);
                continue;
            }
            if line.starts_with("middleware ") {
                let middleware = Middleware::parse_declaration(line)
                    .map_err(|error| format!("{} at line {}", error, line_number))?;
                middlewares.add(middleware);
                continue;
            }
            let (left, right) = line.split_once("=>")
                .ok_or_else(|| format!("Expected '=>' in route declaration at line {}", line_number))?;
            let mut parts = left.split_whitespace();
            let method = parts.next().unwrap_or("").to_ascii_uppercase();
            if !matches!(method.as_str(), "GET" | "POST") {
                return Err(format!("Only GET and POST routes are supported (line {})", line_number));
            }
            let path_token = parts.next().ok_or_else(|| format!("Missing route path at line {}", line_number))?;
            let path: String = serde_json::from_str(path_token)
                .map_err(|_| format!("Route path must be a quoted string at line {}", line_number))?;
            if !path.starts_with('/') || path.contains(' ') {
                return Err(format!("Route path must start with '/' and contain no spaces at line {}", line_number));
            }
            let mut status = 200u16;
            if let Some(option) = parts.next() {
                if option != "status" {
                    return Err(format!("Unknown route option '{}' at line {}", option, line_number));
                }
                let code = parts.next().ok_or_else(|| format!("Missing status code at line {}", line_number))?;
                status = code.parse::<u16>().map_err(|_| format!("Invalid status code at line {}", line_number))?;
                if !(200..=599).contains(&status) {
                    return Err(format!("Status code must be between 200 and 599 at line {}", line_number));
                }
            }
            if parts.next().is_some() {
                return Err(format!("Unexpected route options at line {}", line_number));
            }
            let response = right.trim();
            let body = if response == "echo" {
                if method != "POST" {
                    return Err(format!("'echo' is only valid on POST routes (line {})", line_number));
                }
                ResponseBody::Echo
            } else if let Some(json) = response.strip_prefix("json ") {
                let json = serde_json::from_str::<String>(json.trim())
                    .map_err(|_| format!("json response must contain a quoted JSON string at line {}", line_number))?;
                serde_json::from_str::<serde_json::Value>(&json)
                    .map_err(|_| format!("json response contains invalid JSON at line {}", line_number))?;
                ResponseBody::Json(json)
            } else {
                ResponseBody::Text(serde_json::from_str::<String>(response)
                    .map_err(|_| format!("Route response must be a quoted string, json string, or echo (line {})", line_number))?)
            };
            if routes.iter().any(|route: &Route| route.method == method && route.path == path) {
                return Err(format!("Duplicate route {} {} at line {}", method, path, line_number));
            }
            routes.push(Route { method, path, status, body });
        }

        if inside || !closed {
            return Err("Unclosed server block; expected '}'".to_owned());
        }
        let address = address.ok_or_else(|| "Missing server declaration".to_owned())?;
        if routes.is_empty() {
            return Err("Server must declare at least one route".to_owned());
        }
        Ok(Self { address, routes, middlewares, rate_limit })
    }

    pub fn handle(&self, request: &HttpRequest) -> HttpResponse {
        if let Some(response) = self.middlewares.authorize(request) { return response; }
        let path = request.path.split('?').next().unwrap_or(&request.path);
        if let Some(route) = self.routes.iter().find(|route| {
            route.method == request.method && route.path == path
        }) {
            return match &route.body {
                ResponseBody::Text(text) => HttpResponse::new(route.status, "text/plain; charset=utf-8", text.as_bytes().to_vec()),
                ResponseBody::Json(json) => {
                    match serde_json::from_str::<serde_json::Value>(json) {
                        Ok(value) => HttpResponse::new(route.status, "application/json; charset=utf-8",
                            serde_json::to_vec(&value).unwrap_or_else(|_| b"null".to_vec())),
                        Err(_) => HttpResponse::new(500, "application/json; charset=utf-8",
                            br#"{"error":"Invalid JSON response configured"}"#.to_vec()),
                    }
                }
                ResponseBody::Echo => {
                    let content_type = request.headers.iter()
                        .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
                        .map(|(_, value)| value.as_str())
                        .unwrap_or("application/octet-stream");
                    HttpResponse::new(route.status, content_type, request.body.clone())
                }
            };
        }
        if self.routes.iter().any(|route| route.path == path) {
            HttpResponse::new(405, "application/json; charset=utf-8", br#"{"error":"Method not allowed"}"#.to_vec())
        } else {
            HttpResponse::new(404, "application/json; charset=utf-8", br#"{"error":"Not found"}"#.to_vec())
        }
    }
}

/// Parse a Javser server declaration without opening a socket.
pub fn parse_server(source: &str) -> Result<ServerConfig, String> {
    ServerConfig::parse(source)
}

/// Run a server declaration from a source string until the process is stopped.
pub fn serve_source(source: &str) -> Result<(), String> {
    let config = ServerConfig::parse(source)?;
    serve(config)
}

/// Load and run a Javser HTTP server file.
pub fn serve_file(path: impl AsRef<std::path::Path>) -> Result<(), String> {
    let source = std::fs::read_to_string(path.as_ref())
        .map_err(|error| format!("Could not read '{}': {}", path.as_ref().display(), error))?;
    serve_source(&source)
}

/// Bind the configured address and serve one HTTP request per connection.
pub fn serve(config: ServerConfig) -> Result<(), String> {
    let logger = Logger::new(LoggerConfig::default()).map_err(|e| format!("Could not initialize logger: {e}"))?;
    serve_with_observability(config, logger, Arc::new(Metrics::new()))
}

/// Serve HTTP requests while recording access logs and status metrics.
pub fn serve_with_observability(config: ServerConfig, logger: Logger, metrics: Arc<Metrics>) -> Result<(), String> {
    let listener = TcpListener::bind(&config.address)
        .map_err(|error| format!("Could not bind {}: {}", config.address, error))?;
    let address = listener.local_addr().map_err(|error| error.to_string())?;
    let _ = logger.info(format!("HTTP server listening on http://{address}"));
    let limiter = config.rate_limit.map(RateLimiter::new);
    for incoming in listener.incoming() {
        match incoming {
            Ok(mut stream) => {
                if let Err(error) = handle_connection(&mut stream, &config, &logger, &metrics, limiter.as_ref()) {
                    metrics.record_error();
                    let _ = logger.warn(format!("HTTP request failed: {error}"));
                }
            }
            Err(error) => {
                metrics.record_error();
                let _ = logger.error(format!("HTTP connection failed: {error}"));
            }
        }
    }
    Ok(())
}

fn handle_connection(stream: &mut TcpStream, config: &ServerConfig, logger: &Logger, metrics: &Metrics, limiter: Option<&RateLimiter>) -> Result<(), String> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).map_err(|e| e.to_string())?;
    let request = read_request(stream)?;
    let response = if let Some(limiter) = limiter {
        let client = stream.peer_addr().map_err(|e| e.to_string())?.ip();
        let decision = limiter.check(client);
        if decision.allowed { config.handle(&request) } else {
            let mut response = HttpResponse::new(429, "application/json; charset=utf-8", br#"{"error":"Too Many Requests"}"#.to_vec());
            let seconds = decision.retry_after.as_secs().saturating_add(u64::from(decision.retry_after.subsec_nanos() > 0));
            response.headers.push(("Retry-After".into(), seconds.to_string()));
            response.headers.push(("X-RateLimit-Limit".into(), limiter.config().max_requests.to_string()));
            response.headers.push(("X-RateLimit-Remaining".into(), "0".into()));
            response
        }
    } else { config.handle(&request) };
    metrics.record_request(response.status);
    let _ = logger.info(format!("{} {} -> {}", request.method, request.path, response.status));
    stream.write_all(&response.to_bytes()).map_err(|e| e.to_string())
}

fn read_request(stream: &mut TcpStream) -> Result<HttpRequest, String> {
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 4096];
    let header_end;
    loop {
        let count = stream.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 { return Err("Connection closed before request headers".to_owned()); }
        bytes.extend_from_slice(&buffer[..count]);
        if bytes.len() > MAX_REQUEST_BYTES { return Err("Request exceeds 1 MiB limit".to_owned()); }
        if let Some(position) = find_bytes(&bytes, b"\r\n\r\n") {
            header_end = position + 4;
            break;
        }
    }
    let header_text = std::str::from_utf8(&bytes[..header_end - 4])
        .map_err(|_| "HTTP headers are not valid UTF-8".to_owned())?;
    let mut lines = header_text.split("\r\n");
    let request_line = lines.next().ok_or_else(|| "Missing HTTP request line".to_owned())?;
    let mut request_parts = request_line.split_whitespace();
    let method = request_parts.next().ok_or_else(|| "Invalid HTTP request line".to_owned())?.to_ascii_uppercase();
    let path = request_parts.next().ok_or_else(|| "Missing HTTP request target".to_owned())?.to_owned();
    let version = request_parts.next().unwrap_or("");
    if !version.starts_with("HTTP/1.") { return Err("Only HTTP/1.x is supported".to_owned()); }

    let mut headers = Vec::new();
    let mut content_length = 0usize;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or_else(|| "Malformed HTTP header".to_owned())?;
        if name.eq_ignore_ascii_case("content-length") {
            content_length = value.trim().parse::<usize>().map_err(|_| "Invalid Content-Length".to_owned())?;
        }
        headers.push((name.trim().to_owned(), value.trim().to_owned()));
    }
    if content_length > MAX_REQUEST_BYTES { return Err("Request body exceeds 1 MiB limit".to_owned()); }
    let required = header_end + content_length;
    while bytes.len() < required {
        let count = stream.read(&mut buffer).map_err(|e| e.to_string())?;
        if count == 0 { return Err("Request body ended before Content-Length".to_owned()); }
        bytes.extend_from_slice(&buffer[..count]);
        if bytes.len() > MAX_REQUEST_BYTES + header_end { return Err("Request exceeds 1 MiB limit".to_owned()); }
    }
    Ok(HttpRequest { method, path, headers, body: bytes[header_end..required].to_vec() })
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r#"server 127.0.0.1:3000 {
    get "/" => "Hello from Javser"
    get "/health" => json "{\"ok\":true}"
    post "/echo" => echo
    post "/created" status 201 => json "{\"created\":true}"
}"#;

    #[test]
    fn parses_server_routes_and_status_codes() {
        let config = parse_server(SOURCE).unwrap();
        assert_eq!(config.address, "127.0.0.1:3000");
        assert_eq!(config.routes.len(), 4);
        assert!(config.middlewares.is_empty());
        assert!(config.rate_limit.is_none());
        assert_eq!(config.routes[3].status, 201);
    }

    #[test]
    fn returns_text_json_echo_and_status_responses() {
        let config = parse_server(SOURCE).unwrap();
        let get = config.handle(&HttpRequest { method: "GET".into(), path: "/".into(), headers: vec![], body: vec![] });
        assert_eq!(get.status, 200);
        assert_eq!(get.body, b"Hello from Javser");
        let json = config.handle(&HttpRequest { method: "GET".into(), path: "/health".into(), headers: vec![], body: vec![] });
        assert_eq!(json.content_type, "application/json; charset=utf-8");
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&json.body).unwrap()["ok"], true);
        let echo = config.handle(&HttpRequest { method: "POST".into(), path: "/echo".into(), headers: vec![("content-type".into(), "application/json".into())], body: br#"{"name":"Javy"}"#.to_vec() });
        assert_eq!(echo.body, br#"{"name":"Javy"}"#);
        let created = config.handle(&HttpRequest { method: "POST".into(), path: "/created".into(), headers: vec![], body: vec![] });
        assert_eq!(created.status, 201);
    }

    #[test]
    fn configured_middleware_protects_server_routes() {
        let source = r#"server 127.0.0.1:3000 {
    middleware require_header "x-client" "trusted"
    get "/" => "secret"
}"#;
        let config = parse_server(source).unwrap();
        assert_eq!(config.middlewares.len(), 1);
        let denied = config.handle(&HttpRequest {
            method: "GET".into(), path: "/".into(), headers: vec![], body: vec![]
        });
        assert_eq!(denied.status, 403);
        let allowed = config.handle(&HttpRequest {
            method: "GET".into(), path: "/".into(),
            headers: vec![("X-Client".into(), "trusted".into())], body: vec![]
        });
        assert_eq!(allowed.status, 200);
    }

    #[test]
    fn middleware_declarations_are_rejected_when_malformed() {
        let source = r#"server 127.0.0.1:3000 {
    middleware api_key x-api-key env SECRET
    get "/" => "ok"
}"#;
        assert!(parse_server(source).unwrap_err().contains("quoted strings"));
    }

    #[test]
    fn parses_rate_limit_declaration() {
        let config = parse_server("server 127.0.0.1:3000 {\n rate_limit 50 per 60\n get \\\"/\\\" => \\\"ok\\\"\n}").unwrap();
        let limit = config.rate_limit.unwrap();
        assert_eq!(limit.max_requests, 50);
        assert_eq!(limit.window, Duration::from_secs(60));
    }

    #[test]
    fn rejects_invalid_rate_limit_declarations() {
        assert!(parse_server("server 127.0.0.1:3000 {\n rate_limit 0 per 60\n get \\\"/\\\" => \\\"ok\\\"\n}").is_err());
        assert!(parse_server("server 127.0.0.1:3000 {\n rate_limit 10 every 60\n get \\\"/\\\" => \\\"ok\\\"\n}").is_err());
    }

    #[test]
    fn returns_404_and_405_for_unmatched_routes() {
        let config = parse_server(SOURCE).unwrap();
        let missing = config.handle(&HttpRequest { method: "GET".into(), path: "/missing".into(), headers: vec![], body: vec![] });
        assert_eq!(missing.status, 404);
        let wrong_method = config.handle(&HttpRequest { method: "DELETE".into(), path: "/".into(), headers: vec![], body: vec![] });
        assert_eq!(wrong_method.status, 405);
    }

    #[test]
    fn rejects_invalid_and_duplicate_routes() {
        assert!(parse_server("server 127.0.0.1:3000 {\n get \"/x\" => \"a\"\n get \"/x\" => \"b\"\n}").unwrap_err().contains("Duplicate route"));
        assert!(parse_server("server 127.0.0.1:bad {\n get \"/\" => \"a\"\n}").is_err());
        assert!(parse_server("server 127.0.0.1:3000 {\n put \"/\" => \"a\"\n}").unwrap_err().contains("Only GET and POST"));
    }

    #[test]
    fn rejects_invalid_json_response_at_configuration_time() {
        let source = "server 127.0.0.1:3000 {\n get \"/bad\" => json \"not-json\"\n}";
        assert!(parse_server(source).unwrap_err().contains("invalid JSON"));
    }

    #[test]
    fn serializes_valid_http_response() {
        let response = HttpResponse::new(200, "text/plain", b"ok".to_vec()).to_bytes();
        let text = String::from_utf8(response).unwrap();
        assert!(text.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(text.contains("Content-Length: 2\r\n"));
        assert!(text.ends_with("ok"));
    }
}
