//! Configuration validator

use super::Config;
use crate::error::{Result, WatcherError};
use std::collections::HashSet;

pub struct ConfigValidator;

impl ConfigValidator {
    /// Validate the entire configuration
    pub fn validate(config: &Config) -> Result<()> {
        // Validate log level
        Self::validate_log_level(&config.log_level)?;

        // Validate debounce time
        Self::validate_debounce(config.global_debounce_ms)?;

        // Check if there's at least one watcher
        if config.watchers.is_empty() {
            return Err(WatcherError::config("At least one watcher must be configured"));
        }

        // Validate each watcher
        for watcher in &config.watchers {
            Self::validate_watcher(watcher)?;
        }

        // Validate global handlers
        for handler in &config.global_handlers {
            Self::validate_handler(handler)?;
        }

        Ok(())
    }

    /// Validate log level
    fn validate_log_level(level: &str) -> Result<()> {
        match level.to_lowercase().as_str() {
            "trace" | "debug" | "info" | "warn" | "error" => Ok(()),
            _ => Err(WatcherError::config(format!(
                "Invalid log level '{}'. Must be one of: trace, debug, info, warn, error",
                level
            ))),
        }
    }

    /// Validate debounce time
    fn validate_debounce(ms: u64) -> Result<()> {
        if ms > 60000 {
            return Err(WatcherError::config(
                "Debounce time cannot exceed 60000ms (1 minute)"
            ));
        }
        Ok(())
    }

    /// Validate a watcher configuration
    fn validate_watcher(watcher: &super::WatcherConfig) -> Result<()> {
        // Check name is not empty
        if watcher.name.trim().is_empty() {
            return Err(WatcherError::config("Watcher name cannot be empty"));
        }

        // Check paths
        if watcher.paths.is_empty() {
            return Err(WatcherError::config(format!(
                "Watcher '{}' must have at least one path",
                watcher.name
            )));
        }

        // Validate paths exist
        for path in &watcher.paths {
            if !path.exists() {
                return Err(WatcherError::config(format!(
                    "Path does not exist: {}",
                    path.display()
                )));
            }
        }

        // Validate debounce if specified
        if let Some(debounce) = watcher.debounce_ms {
            Self::validate_debounce(debounce)?;
        }

        // Check for conflicting events
        let event_set: HashSet<_> = watcher.events.iter().collect();
        let exclude_set: HashSet<_> = watcher.exclude_events.iter().collect();
        
        for event in &watcher.events {
            if exclude_set.contains(event) {
                return Err(WatcherError::config(format!(
                    "Watcher '{}': Event {:?} is both included and excluded",
                    watcher.name, event
                )));
            }
        }

        // Check if any events remain after exclusion
        if watcher.events.is_empty() || event_set.len() == exclude_set.len() {
            return Err(WatcherError::config(format!(
                "Watcher '{}' has no events to watch after exclusions",
                watcher.name
            )));
        }

        // Validate handlers
        for handler in &watcher.handlers {
            Self::validate_handler(handler)?;
        }

        Ok(())
    }

    /// Validate a handler configuration
    fn validate_handler(handler: &super::HandlerConfig) -> Result<()> {
        // Check name is not empty
        if handler.name.trim().is_empty() {
            return Err(WatcherError::config("Handler name cannot be empty"));
        }

        // Check has events
        if handler.on_events.is_empty() {
            return Err(WatcherError::config(format!(
                "Handler '{}' must specify at least one event",
                handler.name
            )));
        }

        // Check has actions
        if handler.actions.is_empty() {
            return Err(WatcherError::config(format!(
                "Handler '{}' must have at least one action",
                handler.name
            )));
        }

        // Validate each action
        for action in &handler.actions {
            Self::validate_action(action)?;
        }

        Ok(())
    }

    /// Validate an action configuration
    fn validate_action(action: &super::ActionConfig) -> Result<()> {
        use super::ActionConfig;

        match action {
            ActionConfig::Command { command, retry, .. } => {
                if command.trim().is_empty() {
                    return Err(WatcherError::config("Command cannot be empty"));
                }
                if let Some(retry) = retry {
                    Self::validate_retry(retry)?;
                }
            }
            ActionConfig::Http { url, retry, .. } => {
                if url.trim().is_empty() {
                    return Err(WatcherError::config("HTTP URL cannot be empty"));
                }
                // Basic URL validation
                if !url.starts_with("http://") && !url.starts_with("https://") {
                    return Err(WatcherError::config(format!(
                        "Invalid HTTP URL: {}. Must start with http:// or https://",
                        url
                    )));
                }
                if let Some(retry) = retry {
                    Self::validate_retry(retry)?;
                }
            }
        }

        Ok(())
    }

    /// Validate retry configuration
    fn validate_retry(retry: &super::RetryConfig) -> Result<()> {
        if retry.max_attempts == 0 {
            return Err(WatcherError::config("Retry max_attempts must be greater than 0"));
        }

        if retry.max_attempts > 100 {
            return Err(WatcherError::config("Retry max_attempts cannot exceed 100"));
        }

        if retry.delay_ms > 60000 {
            return Err(WatcherError::config("Retry delay cannot exceed 60000ms (1 minute)"));
        }

        if let Some(max_delay) = retry.max_delay_ms {
            if max_delay < retry.delay_ms {
                return Err(WatcherError::config(
                    "Retry max_delay_ms must be greater than or equal to delay_ms"
                ));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::*;

    #[test]
    fn test_validate_log_level() {
        assert!(ConfigValidator::validate_log_level("info").is_ok());
        assert!(ConfigValidator::validate_log_level("debug").is_ok());
        assert!(ConfigValidator::validate_log_level("invalid").is_err());
    }

    #[test]
    fn test_validate_debounce() {
        assert!(ConfigValidator::validate_debounce(500).is_ok());
        assert!(ConfigValidator::validate_debounce(60000).is_ok());
        assert!(ConfigValidator::validate_debounce(60001).is_err());
    }
}
