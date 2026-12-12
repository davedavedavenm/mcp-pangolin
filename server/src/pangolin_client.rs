//! HTTP client for making Pangolin API calls

use anyhow::{Context, Result};
use reqwest::Client;
use std::collections::HashMap;
use tracing::debug;
use url::Url;

use crate::swagger::build_url;
use crate::types::HttpMethod;

/// HTTP client for making Pangolin API calls
#[derive(Debug, Clone)]
pub struct PangolinClient {
    client: Client,
    base_url: String,
    api_key: String,
}

impl PangolinClient {
    /// Create a new Pangolin client
    pub fn new(base_url: &str, api_key: String) -> Result<Self> {
        let parsed_url = Url::parse(base_url).context("Invalid base URL")?;
        validate_base_url(&parsed_url)?;

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            // The API key is attached to every request. Do not let an API response
            // choose another origin (or downgrade HTTPS) for a follow-up request.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .context("Failed to build HTTP client")?;

        Ok(Self {
            client,
            base_url: base_url.to_string(),
            api_key,
        })
    }

    /// Call a Pangolin API endpoint
    pub async fn call(
        &self,
        method: HttpMethod,
        path: &str,
        path_params: HashMap<String, String>,
        query_params: HashMap<String, String>,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        // Build the URL with path parameters
        let url = build_url(&self.base_url, path, &path_params);

        debug!("Calling Pangolin API: {} {}", method.as_str(), url);

        // Build the request
        let mut request = match method {
            HttpMethod::Get => self.client.get(&url),
            HttpMethod::Post => self.client.post(&url),
            HttpMethod::Put => self.client.put(&url),
            HttpMethod::Delete => self.client.delete(&url),
            HttpMethod::Patch => self.client.patch(&url),
        };

        // Add Bearer token authentication
        request = request.header("Authorization", format!("Bearer {}", self.api_key));

        // Add query parameters
        if !query_params.is_empty() {
            request = request.query(&query_params);
        }

        // Add JSON body if present
        if let Some(body) = body {
            request = request
                .header("Content-Type", "application/json")
                .json(&body);
        }

        // Send the request
        let response = request
            .send()
            .await
            .context("Failed to send request to Pangolin API")?;

        let status = response.status();
        let text = response.text().await.context("Failed to read response")?;

        debug!("Response status: {}, body length: {}", status, text.len());

        if !status.is_success() {
            // Try to parse error response as JSON for better error messages
            let error_msg = serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|v| {
                    v.get("message")
                        .or_else(|| v.get("error"))
                        .and_then(|m| m.as_str())
                        .map(|s| s.to_string())
                })
                .unwrap_or(text.clone());

            anyhow::bail!("Pangolin API error ({}): {}", status, error_msg);
        }

        // Try to parse as JSON, fallback to string value
        let json: serde_json::Value = if text.is_empty() {
            serde_json::json!({"status": "success"})
        } else {
            serde_json::from_str(&text).unwrap_or(serde_json::Value::String(text))
        };

        Ok(json)
    }
}

fn validate_base_url(url: &Url) -> Result<()> {
    if !url.username().is_empty() || url.password().is_some() {
        anyhow::bail!("Pangolin base URL must not contain credentials");
    }

    let is_loopback = match url.host() {
        Some(url::Host::Ipv4(address)) => address.is_loopback(),
        Some(url::Host::Ipv6(address)) => address.is_loopback(),
        Some(url::Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        None => false,
    };

    match url.scheme() {
        "https" => Ok(()),
        "http" if is_loopback => Ok(()),
        "http" => anyhow::bail!("Pangolin base URL must use HTTPS outside loopback"),
        _ => anyhow::bail!("Pangolin base URL must use HTTPS or loopback HTTP"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::time::{timeout, Duration};

    async fn serve_once(
        response: String,
        accept_timeout: Option<Duration>,
    ) -> (String, tokio::task::JoinHandle<Option<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            let accepted = match accept_timeout {
                Some(duration) => timeout(duration, listener.accept()).await.ok()?.ok()?,
                None => listener.accept().await.ok()?,
            };
            let (mut stream, _) = accepted;
            let mut request = vec![0; 4096];
            let count = stream.read(&mut request).await.unwrap();
            stream.write_all(response.as_bytes()).await.unwrap();
            Some(String::from_utf8_lossy(&request[..count]).into_owned())
        });
        (format!("http://{address}"), task)
    }

    #[test]
    fn allows_https_remote_and_http_loopback_only() {
        for allowed in [
            "https://api.example.test/v1",
            "http://127.0.0.1:8080/v1",
            "http://[::1]:8080/v1",
            "http://localhost:8080/v1",
        ] {
            assert!(
                PangolinClient::new(allowed, "test-key".into()).is_ok(),
                "{allowed}"
            );
        }

        for rejected in [
            "http://api.example.test/v1",
            "ftp://localhost/v1",
            "https://user:pass@example.test/v1",
        ] {
            assert!(
                PangolinClient::new(rejected, "test-key".into()).is_err(),
                "{rejected}"
            );
        }
    }

    #[tokio::test]
    async fn loopback_api_calls_still_work() {
        let (base_url, server) = serve_once(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}".into(),
            None,
        )
        .await;
        let client = PangolinClient::new(&base_url, "fixture-key".into()).unwrap();
        let result = client
            .call(
                HttpMethod::Get,
                "/v1/check",
                HashMap::new(),
                HashMap::new(),
                None,
            )
            .await
            .unwrap();
        let request = server.await.unwrap().unwrap();
        assert_eq!(result, serde_json::json!({"ok": true}));
        assert!(request
            .to_ascii_lowercase()
            .contains("authorization: bearer fixture-key"));
    }

    #[tokio::test]
    async fn cross_origin_redirect_does_not_forward_api_key() {
        let (target_url, target) = serve_once(
            "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".into(),
            Some(Duration::from_millis(400)),
        )
        .await;

        let redirect = format!(
            "HTTP/1.1 302 Found\r\nLocation: {target_url}/stolen\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let (base_url, source) = serve_once(redirect, None).await;
        let client = PangolinClient::new(&base_url, "fixture-secret".into()).unwrap();
        assert!(client
            .call(
                HttpMethod::Get,
                "/v1/check",
                HashMap::new(),
                HashMap::new(),
                None
            )
            .await
            .is_err());
        let source_request = source.await.unwrap().unwrap();
        assert!(source_request
            .to_ascii_lowercase()
            .contains("authorization: bearer fixture-secret"));
        assert!(
            target.await.unwrap().is_none(),
            "redirect target received a request"
        );
    }
}
