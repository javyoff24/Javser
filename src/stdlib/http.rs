//! Async HTTP client using reqwest and Tokio.
use std::time::Duration;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
    pub content_type: Option<String>,
}
impl HttpResponse { pub fn is_success(&self) -> bool { (200..300).contains(&self.status) } }
#[derive(Clone)]
pub struct HttpClient { client: reqwest::Client }
impl HttpClient {
    pub fn new(timeout: Duration) -> Result<Self, String> {
        let client = reqwest::Client::builder().timeout(timeout).build().map_err(|e| e.to_string())?;
        Ok(Self { client })
    }
    pub async fn get(&self, url: &str) -> Result<HttpResponse, String> {
        let response = self.client.get(url).send().await.map_err(|e| e.to_string())?;
        Self::read_response(response).await
    }
    pub async fn post_json(&self, url: &str, body: serde_json::Value) -> Result<HttpResponse, String> {
        let response = self.client.post(url).json(&body).send().await.map_err(|e| e.to_string())?;
        Self::read_response(response).await
    }
    async fn read_response(response: reqwest::Response) -> Result<HttpResponse, String> {
        let status = response.status().as_u16();
        let content_type = response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).map(str::to_owned);
        let body = response.text().await.map_err(|e| e.to_string())?;
        Ok(HttpResponse { status, body, content_type })
    }
}
impl Default for HttpClient {
    fn default() -> Self { Self::new(Duration::from_secs(15)).expect("default HTTP client configuration is valid") }
}
