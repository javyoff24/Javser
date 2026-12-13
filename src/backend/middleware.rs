//! Request middleware and authentication for the Javser HTTP server.
use super::{HttpRequest, HttpResponse};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Middleware {
    ApiKey { header: String, expected: String },
    BearerToken { expected: String },
    RequireHeader { header: String, value: String },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiddlewareChain { middlewares: Vec<Middleware> }

impl MiddlewareChain {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, middleware: Middleware) { self.middlewares.push(middleware); }
    pub fn api_key(&mut self, header: impl Into<String>, expected: impl Into<String>) {
        self.add(Middleware::ApiKey { header: header.into(), expected: expected.into() });
    }
    pub fn bearer_token(&mut self, expected: impl Into<String>) {
        self.add(Middleware::BearerToken { expected: expected.into() });
    }
    pub fn require_header(&mut self, header: impl Into<String>, value: impl Into<String>) {
        self.add(Middleware::RequireHeader { header: header.into(), value: value.into() });
    }
    pub fn len(&self) -> usize { self.middlewares.len() }
    pub fn is_empty(&self) -> bool { self.middlewares.is_empty() }

    pub fn authorize(&self, request: &HttpRequest) -> Option<HttpResponse> {
        for middleware in &self.middlewares {
            match middleware {
                Middleware::ApiKey { header, expected } => {
                    let actual = request.headers.iter()
                        .find(|(name, _)| name.eq_ignore_ascii_case(header))
                        .map(|(_, value)| value.as_str());
                    if !actual.is_some_and(|value| crate::security::constant_time_eq(value.as_bytes(), expected.as_bytes())) {
                        return Some(unauthorized("Invalid or missing API key"));
                    }
                }
                Middleware::BearerToken { expected } => {
                    let actual = request.headers.iter()
                        .find(|(name, _)| name.eq_ignore_ascii_case("authorization"))
                        .and_then(|(_, value)| value.strip_prefix("Bearer "));
                    if !actual.is_some_and(|value| constant_time_eq(value.as_bytes(), expected.as_bytes())) {
                        return Some(unauthorized("Invalid or missing bearer token"));
                    }
                }
                Middleware::RequireHeader { header, value } => {
                    let actual = request.headers.iter()
                        .find(|(name, _)| name.eq_ignore_ascii_case(header))
                        .map(|(_, value)| value.as_str());
                    if !actual.is_some_and(|actual| actual == value) {
                        return Some(HttpResponse::new(403, "application/json; charset=utf-8",
                            br#"{ "error": "Forbidden" }"#.to_vec()));
                    }
                }
            }
        }
        None
    }
}

impl Middleware {
    /// middleware api_key "x-api-key" env JAVSER_API_KEY
    /// middleware bearer env JAVSER_BEARER_TOKEN
    /// middleware require_header "x-client" "mobile"
    pub(super) fn parse_declaration(line: &str) -> Result<Self, String> {
        let parts = line.split_whitespace().collect::<Vec<_>>();
        match parts.as_slice() {
            ["middleware", "api_key", header, "env", variable] =>
                Ok(Self::ApiKey { header: parse_quoted(header)?, expected: read_secret(variable)? }),
            ["middleware", "bearer", "env", variable] =>
                Ok(Self::BearerToken { expected: read_secret(variable)? }),
            ["middleware", "require_header", header, value] =>
                Ok(Self::RequireHeader { header: parse_quoted(header)?, value: parse_quoted(value)? }),
            _ => Err("Invalid middleware declaration. Use api_key, bearer, or require_header".to_owned()),
        }
    }
}

fn parse_quoted(value: &str) -> Result<String, String> {
    serde_json::from_str::<String>(value)
        .map_err(|_| "Middleware header names and values must be quoted strings".to_owned())
}
fn read_secret(variable: &str) -> Result<String, String> {
    if variable.is_empty() || !variable.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("Middleware environment variable name is invalid".to_owned());
    }
    let value = std::env::var(variable)
        .map_err(|_| format!("Required middleware environment variable '{}' is not set", variable))?;
    if value.is_empty() { return Err(format!("Middleware environment variable '{}' is empty", variable)); }
    Ok(value)
}
fn unauthorized(message: &str) -> HttpResponse {
    let body = serde_json::json!({ "error": message });
    HttpResponse::new(401, "application/json; charset=utf-8",
        serde_json::to_vec(&body).unwrap_or_else(|_| b"{\"error\":\"Unauthorized\"}".to_vec()))
}
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        difference |= usize::from(left.get(index).copied().unwrap_or(0) ^ right.get(index).copied().unwrap_or(0));
    }
    difference == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(headers: Vec<(&str, &str)>) -> HttpRequest {
        HttpRequest { method: "GET".into(), path: "/".into(),
            headers: headers.into_iter().map(|(a,b)| (a.into(),b.into())).collect(), body: vec![] }
    }
    #[test]
    fn api_key_accepts_matching_header_case_insensitively() {
        let mut chain = MiddlewareChain::new(); chain.api_key("x-api-key", "secret");
        assert!(chain.authorize(&request(vec![("X-API-KEY", "secret")])).is_none());
    }
    #[test]
    fn api_key_rejects_missing_and_invalid_values() {
        let mut chain = MiddlewareChain::new(); chain.api_key("x-api-key", "secret");
        assert_eq!(chain.authorize(&request(vec![])).unwrap().status, 401);
        assert_eq!(chain.authorize(&request(vec![("x-api-key", "wrong")])).unwrap().status, 401);
    }
    #[test]
    fn bearer_token_requires_bearer_scheme_and_exact_token() {
        let mut chain = MiddlewareChain::new(); chain.bearer_token("token-123");
        assert!(chain.authorize(&request(vec![("authorization", "Bearer token-123")])).is_none());
        assert_eq!(chain.authorize(&request(vec![("authorization", "token-123")])).unwrap().status, 401);
    }
    #[test]
    fn required_header_returns_forbidden_when_missing_or_wrong() {
        let mut chain = MiddlewareChain::new(); chain.require_header("x-client", "mobile");
        assert!(chain.authorize(&request(vec![("x-client", "mobile")])).is_none());
        assert_eq!(chain.authorize(&request(vec![])).unwrap().status, 403);
    }
    #[test]
    fn all_middleware_must_pass_in_order() {
        let mut chain = MiddlewareChain::new();
        chain.api_key("x-api-key", "secret"); chain.require_header("x-client", "mobile");
        assert_eq!(chain.authorize(&request(vec![("x-api-key", "secret")])).unwrap().status, 403);
        assert!(chain.authorize(&request(vec![("x-api-key", "secret"), ("x-client", "mobile")])).is_none());
    }
}
