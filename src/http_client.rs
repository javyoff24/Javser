//! Synchronous HTTP client for Javser programs.
use std::{collections::BTreeMap, io::Read, time::Duration};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
    pub content_type: Option<String>,
    pub headers: BTreeMap<String, String>,
}
impl HttpResponse {
    pub fn is_success(&self) -> bool { (200..300).contains(&self.status) }
    pub fn json(&self) -> Result<serde_json::Value, String> {
        serde_json::from_str(&self.body).map_err(|error| format!("Response body is not valid JSON: {error}"))
    }
}

#[derive(Clone)]
pub struct HttpClient { client: reqwest::blocking::Client }
impl HttpClient {
    pub fn new(timeout: Duration) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .connect_timeout(timeout.min(Duration::from_secs(10)))
            .redirect(reqwest::redirect::Policy::limited(10))
            .user_agent(concat!("Javser/", env!("CARGO_PKG_VERSION")))
            .build().map_err(|error| error.to_string())?;
        Ok(Self { client })
    }

    pub fn request(&self, method: &str, url: &str, body: Option<&str>, content_type: Option<&str>) -> Result<HttpResponse, String> {
        let parsed = reqwest::Url::parse(url).map_err(|error| format!("Invalid URL: {error}"))?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
            return Err("Only absolute http:// and https:// URLs are supported".into());
        }
        let method = reqwest::Method::from_bytes(method.trim().to_ascii_uppercase().as_bytes())
            .map_err(|_| format!("Invalid HTTP method '{method}'"))?;
        if !matches!(method.as_str(), "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS") {
            return Err("HTTP method is not supported".into());
        }
        let mut request = self.client.request(method, url);
        if let Some(body) = body {
            request = request.body(body.to_owned());
            if let Some(content_type) = content_type {
                let value = reqwest::header::HeaderValue::from_str(content_type)
                    .map_err(|_| "Invalid Content-Type header".to_string())?;
                request = request.header(reqwest::header::CONTENT_TYPE, value);
            }
        }
        let response = request.send().map_err(|error| error.to_string())?;
        let status = response.status().as_u16();
        let content_type = response.headers().get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()).map(str::to_owned);
        let headers = response.headers().iter().filter_map(|(key, value)|
            value.to_str().ok().map(|value| (key.as_str().to_owned(), value.to_owned()))
        ).collect();
        let mut limited = response.take(8 * 1024 * 1024 + 1);
        let mut bytes = Vec::new();
        limited.read_to_end(&mut bytes).map_err(|error| error.to_string())?;
        if bytes.len() > 8 * 1024 * 1024 { return Err("HTTP response exceeds 8 MiB limit".into()); }
        Ok(HttpResponse { status, body: String::from_utf8_lossy(&bytes).into_owned(), content_type, headers })
    }

    pub fn get(&self, url: &str) -> Result<HttpResponse, String> { self.request("GET", url, None, None) }
    pub fn post(&self, url: &str, body: &str) -> Result<HttpResponse, String> {
        self.request("POST", url, Some(body), Some("text/plain; charset=utf-8"))
    }
    pub fn post_json(&self, url: &str, body: &serde_json::Value) -> Result<HttpResponse, String> {
        let body = serde_json::to_string(body).map_err(|error| error.to_string())?;
        self.request("POST", url, Some(&body), Some("application/json"))
    }
}
impl Default for HttpClient {
    fn default() -> Self { Self::new(Duration::from_secs(15)).expect("default HTTP client configuration is valid") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{Read, Write}, net::TcpListener, thread};

    fn test_client() -> HttpClient {
        HttpClient { client: reqwest::blocking::Client::builder().no_proxy().build().unwrap() }
    }

    fn local_server(response: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 4096];
            let _ = stream.read(&mut request);
            stream.write_all(response.as_bytes()).unwrap();
        });
        format!("http://{address}/")
    }

    #[test]
    fn get_returns_status_headers_and_body() {
        let url = local_server("HTTP/1.1 200 OK\\r\\nContent-Type: text/plain\\r\\nX-Test: yes\\r\\nContent-Length: 5\\r\\nConnection: close\\r\\n\\r\\nhello");
        let response = test_client().get(&url).unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(response.body, "hello");
        assert_eq!(response.headers.get("x-test").map(String::as_str), Some("yes"));
        assert!(response.is_success());
    }

    #[test]
    fn post_json_works_with_local_server() {
        let url = local_server("HTTP/1.1 201 Created\\r\\nContent-Type: application/json\\r\\nContent-Length: 8\\r\\nConnection: close\\r\\n\\r\\n{\\\"ok\\\":1}");
        let response = test_client().post_json(&url, &serde_json::json!({"name":"Javser"})).unwrap();
        assert_eq!(response.status, 201);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&response.body).unwrap()["ok"], 1);
    }

    #[test]
    fn rejects_non_http_urls_and_unsupported_methods() {
        let client = test_client();
        assert!(client.get("file:///etc/passwd").unwrap_err().contains("Only absolute"));
        assert!(client.request("TRACE", "https://example.com", None, None).is_err());
    }
}
