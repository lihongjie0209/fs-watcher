//! Retry mechanism for actions

use crate::config::{BackoffStrategy, RetryConfig};
use crate::error::Result;
use std::time::Duration;

pub struct RetryExecutor;

impl RetryExecutor {
    /// Execute a function with retry logic
    pub async fn execute<F, Fut, T>(
        retry_config: &RetryConfig,
        mut operation: F,
    ) -> Result<T>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let mut attempts = 0;
        let mut delay = Duration::from_millis(retry_config.delay_ms);

        loop {
            attempts += 1;

            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    if attempts >= retry_config.max_attempts {
                        tracing::error!("Max retry attempts ({}) exceeded", retry_config.max_attempts);
                        return Err(e);
                    }

                    tracing::warn!("Attempt {} failed: {}. Retrying in {:?}...", attempts, e, delay);
                    tokio::time::sleep(delay).await;

                    // Calculate next delay based on backoff strategy
                    match retry_config.backoff {
                        BackoffStrategy::Fixed => {
                            // Keep the same delay
                        }
                        BackoffStrategy::Linear => {
                            delay += Duration::from_millis(retry_config.delay_ms);
                            
                            // Apply max delay cap if specified
                            if let Some(max_delay) = retry_config.max_delay_ms {
                                let max_duration = Duration::from_millis(max_delay);
                                if delay > max_duration {
                                    delay = max_duration;
                                }
                            }
                        }
                        BackoffStrategy::Exponential => {
                            delay = delay * 2;
                            
                            // Apply max delay cap if specified
                            if let Some(max_delay) = retry_config.max_delay_ms {
                                let max_duration = Duration::from_millis(max_delay);
                                if delay > max_duration {
                                    delay = max_duration;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::WatcherError;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;

    #[tokio::test]
    async fn test_retry_success_on_first_attempt() {
        let config = RetryConfig {
            max_attempts: 3,
            delay_ms: 100,
            backoff: BackoffStrategy::Fixed,
            max_delay_ms: None,
        };

        let result = RetryExecutor::execute(&config, || async {
            Ok::<_, WatcherError>(42)
        }).await;

        assert_eq!(result.unwrap(), 42);
    }

    #[tokio::test]
    async fn test_retry_success_on_second_attempt() {
        let config = RetryConfig {
            max_attempts: 3,
            delay_ms: 50,
            backoff: BackoffStrategy::Fixed,
            max_delay_ms: None,
        };

        let counter = Arc::new(AtomicU32::new(0));
        let counter_clone = counter.clone();

        let result = RetryExecutor::execute(&config, move || {
            let counter = counter_clone.clone();
            async move {
                let count = counter.fetch_add(1, Ordering::SeqCst);
                if count == 0 {
                    Err(WatcherError::general("First attempt fails"))
                } else {
                    Ok::<_, WatcherError>(42)
                }
            }
        }).await;

        assert_eq!(result.unwrap(), 42);
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn test_retry_max_attempts_exceeded() {
        let config = RetryConfig {
            max_attempts: 2,
            delay_ms: 50,
            backoff: BackoffStrategy::Fixed,
            max_delay_ms: None,
        };

        let counter = Arc::new(AtomicU32::new(0));
        let counter_clone = counter.clone();

        let result = RetryExecutor::execute(&config, move || {
            let counter = counter_clone.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                Err::<(), _>(WatcherError::general("Always fails"))
            }
        }).await;

        assert!(result.is_err());
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    }
}
