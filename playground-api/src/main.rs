use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

use javser::{
    ast::StatementKind,
    builtins::with_playground_output,
    interpreter::AstInterpreter,
    parser::{parse_blocks, render_diagnostics},
    runtime::to_display_string,
};
use serde_json::{json, Value};

const MAX_BODY_BYTES: usize = 48 * 1024;
const STEP_LIMIT: u64 = 150_000;

fn response(stream: &mut TcpStream, status: &str, body: &Value) -> std::io::Result<()> {
    let payload = serde_json::to_vec(body).unwrap_or_else(|_| b"{\"success\":false,\"error\":\"Response encoding failed\"}".to_vec());
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, GET, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        payload.len()
    )?;
    stream.write_all(&payload)?;
    stream.flush()
}

fn handle(mut stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(8)))?;
    stream.set_write_timeout(Some(Duration::from_secs(8)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 { return Ok(()); }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    let mut content_length = 0usize;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header == "\r\n" || header == "\n" { break; }
        if let Some((key, value)) = header.split_once(':') {
            if key.eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().unwrap_or(usize::MAX);
            }
            if key.eq_ignore_ascii_case("transfer-encoding") {
                return response(&mut stream, "400 Bad Request", &json!({"success":false,"error":"Chunked requests are not supported."}));
            }
        }
    }

    if method == "OPTIONS" {
        // A 204 response must not contain a response body. Browsers reject
        // malformed preflight responses and surface the fetch failure as TypeError.
        write!(
            stream,
            "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, GET, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nAccess-Control-Max-Age: 86400\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )?;
        return stream.flush();
    }
    if method == "GET" && (path == "/health" || path == "/") {
        return response(&mut stream, "200 OK", &json!({"ok":true,"runtime":"Javser Rust AST interpreter","version":"0.1.0"}));
    }
    if method != "POST" || path != "/run" {
        return response(&mut stream, "404 Not Found", &json!({"success":false,"error":"Endpoint not found."}));
    }
    if content_length == 0 || content_length > MAX_BODY_BYTES {
        return response(&mut stream, "413 Payload Too Large", &json!({"success":false,"error":"Code must be between 1 byte and 48 KB."}));
    }

    let mut body = vec![0u8; content_length];
    if reader.read_exact(&mut body).is_err() {
        return response(&mut stream, "400 Bad Request", &json!({"success":false,"error":"Incomplete request body."}));
    }
    let request: Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => return response(&mut stream, "400 Bad Request", &json!({"success":false,"error":"Invalid JSON request."})),
    };
    let Some(source) = request.get("code").and_then(Value::as_str) else {
        return response(&mut stream, "400 Bad Request", &json!({"success":false,"error":"A string field named 'code' is required."}));
    };
    if source.trim().is_empty() {
        return response(&mut stream, "200 OK", &json!({"success":true,"output":"","result":null,"steps":0}));
    }
    if source.len() > MAX_BODY_BYTES {
        return response(&mut stream, "413 Payload Too Large", &json!({"success":false,"error":"Source code exceeds the 48 KB limit."}));
    }

    let (execution, output) = with_playground_output(|| {
        let program = parse_blocks(source).map_err(|errors| render_diagnostics(source, "playground.jvs", &errors))?;
        if program.statements.iter().any(|statement| matches!(&statement.kind, StatementKind::AsyncFunction { .. })) {
            return Err("Async functions are not enabled in the public browser sandbox yet.".into());
        }
        let mut interpreter = AstInterpreter::with_context(javser::runtime::RuntimeContext::new(), STEP_LIMIT);
        let result = interpreter.execute(&program).map_err(|error| error.to_string())?;
        let rendered = result.as_ref().map(to_display_string).transpose().map_err(|error| error.to_string())?;
        Ok::<_, String>((rendered, interpreter.executed_steps()))
    });

    match execution {
        Ok((result, steps)) => response(&mut stream, "200 OK", &json!({
            "success":true,
            "output":output.join("\n"),
            "result":result,
            "steps":steps
        })),
        Err(error) => response(&mut stream, "200 OK", &json!({
            "success":false,
            "output":output.join("\n"),
            "error":error
        })),
    }
}

fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "10000".into());
    let address = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&address).unwrap_or_else(|error| {
        eprintln!("Cannot bind Playground API to {address}: {error}");
        std::process::exit(1);
    });
    println!("Javser Playground Rust runtime listening on {address}");
    for connection in listener.incoming() {
        match connection {
            Ok(stream) => { thread::spawn(|| { let _ = handle(stream); }); }
            Err(error) => eprintln!("Connection failed: {error}"),
        }
    }
}
