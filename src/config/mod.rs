//! Configuration module for the file system watcher

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::error::{Result, WatcherError};

mod loader;
mod validator;

pub use loader::ConfigLoader;
pub use validator::ConfigValidator;

/// Main configuration structure
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// Log level (trace, debug, info, warn, error)
    #[serde(default = "default_log_level")]
    pub log_level: String,

    /// Global default debounce time in milliseconds
    #[serde(default = "default_debounce_ms")]
    pub global_debounce_ms: u64,

    /// List of watcher configurations
    pub watchers: Vec<WatcherConfig>,

    /// Global handlers (optional, applied to all watchers)
    #[serde(default)]
    pub global_handlers: Vec<HandlerConfig>,
}

/// Configuration for a single watcher
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WatcherConfig {
    /// Name of this watcher (for logging)
    pub name: String,

    /// Paths to watch (can be single or multiple)
    #[serde(alias = "path")]
    pub paths: Vec<PathBuf>,

    /// Whether to watch recursively
    #[serde(default = "default_true")]
    pub recursive: bool,

    /// Whether to ignore initial events when starting
    #[serde(default = "default_true")]
    pub ignore_initial: bool,

    /// Debounce time in milliseconds (overrides global)
    #[serde(default)]
    pub debounce_ms: Option<u64>,

    /// Paths to exclude (glob patterns)
    #[serde(default)]
    pub exclude_paths: Vec<String>,

    /// Events to watch for
    #[serde(default = "default_events")]
    pub events: Vec<EventType>,

    /// Events to exclude
    #[serde(default)]
    pub exclude_events: Vec<EventType>,

    /// Handlers for this watcher
    #[serde(default)]
    pub handlers: Vec<HandlerConfig>,
}

/// Event types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EventType {
    Create,
    Modify,
    Delete,
    Rename,
    Access,
}

/// Handler configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HandlerConfig {
    /// Name of the handler
    pub name: String,

    /// Path patterns to match (optional, for fine-grained control)
    #[serde(default)]
    pub path_patterns: Vec<String>,

    /// Events that trigger this handler
    pub on_events: Vec<EventType>,

    /// Actions to execute
    pub actions: Vec<ActionConfig>,

    /// Whether to execute actions in parallel
    #[serde(default)]
    pub parallel: bool,
}

/// Action configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ActionConfig {
    Command {
        command: String,
        #[serde(default)]
        timeout_ms: Option<u64>,
        #[serde(default)]
        retry: Option<RetryConfig>,
        #[serde(default = "default_on_error")]
        on_error: ErrorHandling,
    },
    Http {
        method: HttpMethod,
        url: String,
        #[serde(default)]
        headers: std::collections::HashMap<String, String>,
        #[serde(default)]
        body: Option<String>,
        #[serde(default)]
        timeout_ms: Option<u64>,
        #[serde(default)]
        retry: Option<RetryConfig>,
        #[serde(default = "default_on_error")]
        on_error: ErrorHandling,
    },
}

/// HTTP methods
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
}

/// Retry configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RetryConfig {
    /// Maximum number of retry attempts
    #[serde(default = "default_max_attempts")]
    pub max_attempts: u32,

    /// Delay between retries in milliseconds
    #[serde(default = "default_retry_delay")]
    pub delay_ms: u64,

    /// Backoff strategy
    #[serde(default)]
    pub backoff: BackoffStrategy,

    /// Maximum delay cap in milliseconds
    #[serde(default)]
    pub max_delay_ms: Option<u64>,
}

/// Backoff strategy for retries
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BackoffStrategy {
    #[default]
    Fixed,
    Linear,
    Exponential,
}

/// Error handling strategy
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ErrorHandling {
    #[default]
    Fail,
    Continue,
    Retry,
}

// Default value functions
fn default_log_level() -> String {
    "info".to_string()
}

fn default_debounce_ms() -> u64 {
    500
}

fn default_true() -> bool {
    true
}

fn default_events() -> Vec<EventType> {
    vec![EventType::Create, EventType::Modify, EventType::Delete]
}

fn default_on_error() -> ErrorHandling {
    ErrorHandling::Fail
}

fn default_max_attempts() -> u32 {
    3
}

fn default_retry_delay() -> u64 {
    1000
}

impl Config {
    /// Load configuration from a YAML file
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self> {
        ConfigLoader::load(path)
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<()> {
        ConfigValidator::validate(self)
    }

    /// Get effective debounce time for a watcher
    pub fn get_debounce_ms(&self, watcher: &WatcherConfig) -> u64 {
        watcher.debounce_ms.unwrap_or(self.global_debounce_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_values() {
        let config = Config {
            log_level: default_log_level(),
            global_debounce_ms: default_debounce_ms(),
            watchers: vec![],
            global_handlers: vec![],
        };

        assert_eq!(config.log_level, "info");
        assert_eq!(config.global_debounce_ms, 500);
    }

    #[test]
    fn test_event_type_serde() {
        let event = EventType::Create;
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(json, "\"create\"");
    }
}
