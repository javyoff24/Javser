//! Source-level HTTP built-ins. Calls run on the interpreter's async worker threads.
use crate::{
    data_structures::{JavserObject, JavserValue},
    error_handling::JavserError,
    http_client::HttpClient,
};

fn to_javser(value: serde_json::Value) -> JavserValue {
    use JavserValue::*;
    match value {
        serde_json::Value::Null => Null,
        serde_json::Value::Bool(value) => Bool(value),
        serde_json::Value::Number(value) => {
            if let Some(integer) = value.as_i64() { Int(integer) }
            else { Float(value.as_f64().unwrap_or_default()) }
        }
        serde_json::Value::String(value) => String(value),
        serde_json::Value::Array(values) => Array(crate::data_structures::JavserArray::new(
            values.into_iter().map(to_javser).collect()
        )),
        serde_json::Value::Object(values) => {
            let mut object = JavserObject::new();
            for (key, value) in values { object.set(key, to_javser(value)); }
            Object(object)
        }
    }
}

pub(super) fn call(name: &str, args: Vec<JavserValue>) -> crate::error_handling::JavserResult<JavserValue> {
    use JavserValue::*;
    if matches!(name, "http.status"|"http.body"|"http.json"|"http.header") {
        let expected = if name == "http.header" { 2 } else { 1 };
        if args.len() != expected {
            return Err(JavserError::runtime(format!("{name}() expects {expected} argument(s)")));
        }
        let Object(response) = &args[0] else {
            return Err(JavserError::type_error(format!("{name}() first argument must be an HTTP response object")));
        };
        return match name {
            "http.status" => match response.get("status") {
                Some(value @ Int(_)) => Ok(value.clone()),
                _ => Err(JavserError::runtime("HTTP response has no status")),
            },
            "http.body" => match response.get("body") {
                Some(value @ String(_)) => Ok(value.clone()),
                _ => Err(JavserError::runtime("HTTP response has no body")),
            },
            "http.json" => match response.get("json") {
                Some(value @ (Object(_) | Array(_) | String(_) | Int(_) | Float(_) | Bool(_) | Null)) => {
                    if matches!(value, Null) { Err(JavserError::runtime("HTTP response body is not valid JSON")) }
                    else { Ok(value.clone()) }
                }
                _ => Err(JavserError::runtime("HTTP response has no parsed JSON")),
            },
            "http.header" => {
                let String(header_name) = &args[1] else { return Err(JavserError::type_error("http.header() name must be string")); };
                match response.get("headers") {
                    Some(Object(headers)) => match headers.get(&header_name.to_ascii_lowercase()) {
                        Some(value @ String(_)) => Ok(value.clone()),
                        _ => Ok(Null),
                    },
                    _ => Ok(Null),
                }
            }
            _ => unreachable!(),
        };
    }

    let (method, url, body, content_type) = match name {
        "http.get" => {
            if args.len() != 1 { return Err(JavserError::runtime("http.get() expects 1 argument: url")); }
            let String(url) = &args[0] else { return Err(JavserError::type_error("http.get() url must be string")); };
            ("GET", url.as_str(), None, None)
        }
        "http.post_json" => {
            if args.len() != 2 { return Err(JavserError::runtime("http.post_json() expects 2 arguments: url, JSON body")); }
            let String(url) = &args[0] else { return Err(JavserError::type_error("http.post_json() url must be string")); };
            let String(body) = &args[1] else { return Err(JavserError::type_error("http.post_json() body must be a JSON string")); };
            serde_json::from_str::<serde_json::Value>(body)
                .map_err(|error| JavserError::runtime(format!("http.post_json() received invalid JSON: {error}")))?;
            ("POST", url.as_str(), Some(body.as_str()), Some("application/json"))
        }
        "http.request" => {
            if args.len() < 2 || args.len() > 3 { return Err(JavserError::runtime("http.request() expects method, url, and optional body")); }
            let String(method) = &args[0] else { return Err(JavserError::type_error("http.request() method must be string")); };
            let String(url) = &args[1] else { return Err(JavserError::type_error("http.request() url must be string")); };
            let body = match args.get(2) {
                None | Some(Null) => None,
                Some(String(body)) => Some(body.as_str()),
                Some(value) => return Err(JavserError::type_error(format!("http.request() body must be string or null, found {}", value.type_name()))),
            };
            let method = match method.to_ascii_uppercase().as_str() {
                "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS" => method.as_str(),
                _ => return Err(JavserError::runtime("http.request() method is not supported")),
            };
            (method, url.as_str(), body, if body.is_some() { Some("application/json") } else { None })
        }
        _ => return Err(JavserError::runtime(format!("Unknown HTTP function '{name}'"))),
    };

    let client = HttpClient::new(std::time::Duration::from_secs(15))
        .map_err(JavserError::runtime)?;
    let response = client.request(method, url, body, content_type)
        .map_err(JavserError::runtime)?;

    let mut result = JavserObject::new();
    result.set("status", Int(response.status as i64));
    result.set("ok", Bool(response.is_success()));
    result.set("body", String(response.body.clone()));
    result.set("content_type", response.content_type.clone().map(String).unwrap_or(Null));
    let mut headers = JavserObject::new();
    for (key, value) in &response.headers { headers.set(key.clone(), String(value.clone())); }
    result.set("headers", Object(headers));
    result.set("json", match response.json() {
        Ok(value) => to_javser(value),
        Err(_) => Null,
    });
    Ok(Object(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{Read, Write}, net::TcpListener, thread};

    #[test]
    fn source_http_get_returns_structured_response() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 4096];
            let _ = stream.read(&mut request);
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}").unwrap();
        });
        let value = call("http.get", vec![JavserValue::String(format!("http://{address}/"))]).unwrap();
        let JavserValue::Object(response) = value else { panic!("expected response object"); };
        assert_eq!(response.get("status"), Some(&JavserValue::Int(200)));
        assert_eq!(response.get("ok"), Some(&JavserValue::Bool(true)));
        let Some(JavserValue::Object(json)) = response.get("json") else { panic!("expected parsed JSON"); };
        assert_eq!(json.get("ok"), Some(&JavserValue::Bool(true)));
        server.join().unwrap();
    }
}
