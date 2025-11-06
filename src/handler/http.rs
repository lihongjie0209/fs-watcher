//! HTTP request handler

use super::ActionContext;
use crate::config::{HttpMethod, RetryConfig};
use crate::error::{Result, WatcherError};
use std::collections::HashMap;
use std::time::Duration;

pub struct HttpHandler;

impl HttpHandler {
    /// Execute an HTTP request
    pub async fn execute(
        method: &HttpMethod,
        url: &str,
        headers: &HashMap<String, String>,
        body: Option<&str>,
        context: &ActionContext,
        timeout_ms: Option<u64>,
        retry: Option<&RetryConfig>,
    ) -> Result<()> {
        tracing::info!("Executing HTTP {} request to: {}", format!("{:?}", method).to_uppercase(), url);

        if context.dry_run {
            tracing::info!("[DRY RUN] Would send HTTP request to: {}", url);
            if let Some(body_content) = body {
                tracing::info!("[DRY RUN] Request body: {}", body_content);
            }
            return Ok(());
        }

        // Build HTTP client with timeout
        let timeout = timeout_ms
            .map(Duration::from_millis)
            .unwrap_or(Duration::from_secs(30));
        
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| WatcherError::handler(format!("Failed to create HTTP client: {}", e)))?;

        // Prepare request
        let mut request = match method {
            HttpMethod::Get => client.get(url),
            HttpMethod::Post => client.post(url),
            HttpMethod::Put => client.put(url),
            HttpMethod::Delete => client.delete(url),
            HttpMethod::Patch => client.patch(url),
        };

        // Add headers
        for (key, value) in headers {
            request = request.header(key, value);
        }

        // Add body if present
        if let Some(body_content) = body {
            request = request.body(body_content.to_string());
        }

        // Execute request with retry logic
        let max_attempts = retry.map(|r| r.max_attempts).unwrap_or(1);
        let mut last_error = None;

        for attempt in 0..max_attempts {
            if attempt > 0 {
                let delay = Self::calculate_retry_delay(retry, attempt);
                tracing::debug!("Retrying HTTP request after {}ms (attempt {})", delay.as_millis(), attempt + 1);
                tokio::time::sleep(delay).await;
            }

            match request.try_clone() {
                Some(cloned_request) => {
                    match cloned_request.send().await {
                        Ok(response) => {
                            let status = response.status();
                            tracing::info!("HTTP request completed with status: {}", status);

                            if status.is_success() {
                                return Ok(());
                            } else if status.is_client_error() || status.is_server_error() {
                                let error_body = response.text().await.unwrap_or_default();
                                let error_msg = format!(
                                    "HTTP request failed with status {}: {}",
                                    status,
                                    if error_body.is_empty() { "No error details" } else { &error_body }
                                );
                                
                                tracing::warn!("{}", error_msg);
                                last_error = Some(WatcherError::handler(error_msg));
                                
                                // Don't retry on client errors (4xx)
                                if status.is_client_error() {
                                    break;
                                }
                            }
                        }
                        Err(e) => {
                            let error_msg = format!("HTTP request failed: {}", e);
                            tracing::warn!("{}", error_msg);
                            last_error = Some(WatcherError::handler(error_msg));
                        }
                    }
                }
                None => {
                    // Request body was a stream and cannot be cloned
                    let error_msg = "Cannot retry HTTP request with streaming body";
                    tracing::error!("{}", error_msg);
                    return Err(WatcherError::handler(error_msg));
                }
            }
        }

        // All attempts failed
        Err(last_error.unwrap_or_else(|| WatcherError::handler("HTTP request failed")))
    }

    /// Calculate retry delay with backoff
    fn calculate_retry_delay(retry: Option<&RetryConfig>, attempt: u32) -> Duration {
        let retry = match retry {
            Some(r) => r,
            None => return Duration::from_millis(1000),
        };

        let base_delay = retry.delay_ms;
        let delay = match retry.backoff {
            crate::config::BackoffStrategy::Fixed => base_delay,
            crate::config::BackoffStrategy::Linear => base_delay * (attempt as u64 + 1),
            crate::config::BackoffStrategy::Exponential => {
                base_delay * 2u64.pow(attempt)
            }
        };

        // Apply max delay cap if configured
        let capped_delay = if let Some(max_delay) = retry.max_delay_ms {
            delay.min(max_delay)
        } else {
            delay
        };

        Duration::from_millis(capped_delay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{BackoffStrategy, EventType};
    use crate::watcher::FileEvent;
    use chrono::Utc;
    use std::path::PathBuf;

    fn create_test_context() -> ActionContext {
        ActionContext {
            event: FileEvent {
                path: PathBuf::from("/test/file.txt"),
                event_type: EventType::Create,
                timestamp: Utc::now(),
            },
            dry_run: false,
            handler_name: String::from("test-handler"),
            retry_attempt: 0,
        }
    }

    #[tokio::test]
    async fn test_dry_run_mode() {
        let mut context = create_test_context();
        context.dry_run = true;

        let result = HttpHandler::execute(
            &HttpMethod::Post,
            "https://example.com/webhook",
            &HashMap::new(),
            Some(r#"{"test": "data"}"#),
            &context,
            None,
            None,
        )
        .await;

        assert!(result.is_ok());
    }

    #[test]
    fn test_calculate_retry_delay_fixed() {
        let retry = RetryConfig {
            max_attempts: 3,
            delay_ms: 1000,
            backoff: BackoffStrategy::Fixed,
            max_delay_ms: None,
        };

        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 0),
            Duration::from_millis(1000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 1),
            Duration::from_millis(1000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 2),
            Duration::from_millis(1000)
        );
    }

    #[test]
    fn test_calculate_retry_delay_linear() {
        let retry = RetryConfig {
            max_attempts: 3,
            delay_ms: 1000,
            backoff: BackoffStrategy::Linear,
            max_delay_ms: None,
        };

        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 0),
            Duration::from_millis(1000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 1),
            Duration::from_millis(2000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 2),
            Duration::from_millis(3000)
        );
    }

    #[test]
    fn test_calculate_retry_delay_exponential() {
        let retry = RetryConfig {
            max_attempts: 4,
            delay_ms: 1000,
            backoff: BackoffStrategy::Exponential,
            max_delay_ms: None,
        };

        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 0),
            Duration::from_millis(1000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 1),
            Duration::from_millis(2000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 2),
            Duration::from_millis(4000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 3),
            Duration::from_millis(8000)
        );
    }

    #[test]
    fn test_calculate_retry_delay_with_cap() {
        let retry = RetryConfig {
            max_attempts: 4,
            delay_ms: 1000,
            backoff: BackoffStrategy::Exponential,
            max_delay_ms: Some(5000),
        };

        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 0),
            Duration::from_millis(1000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 1),
            Duration::from_millis(2000)
        );
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 2),
            Duration::from_millis(4000)
        );
        // Should be capped at 5000ms instead of 8000ms
        assert_eq!(
            HttpHandler::calculate_retry_delay(Some(&retry), 3),
            Duration::from_millis(5000)
        );
    }
}
