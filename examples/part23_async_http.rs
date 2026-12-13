use javser::interpreter::AstInterpreter;
use std::{io::{Read, Write}, net::TcpListener, thread};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test server");
    let address = listener.local_addr().expect("read local address");
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept HTTP request");
        let mut request = [0u8; 4096];
        let _ = stream.read(&mut request);
        let body = r#"{"message":"Hello from Javser HTTP"}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(), body
        );
        stream.write_all(response.as_bytes()).expect("write HTTP response");
    });

    let source = include_str!("../examples/part23_async_http.jvs")
        .replace("http://127.0.0.1:0/", &format!("http://{address}/"));
    let mut interpreter = AstInterpreter::new();
    if let Err(error) = interpreter.execute_source(&source) {
        eprintln!("Part 23 source execution failed: {error}");
        std::process::exit(1);
    }
    server.join().expect("local HTTP server thread");
}
