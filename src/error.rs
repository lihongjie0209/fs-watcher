//! Error types for the file system watcher

use thiserror::Error;

/// Main error type for the application
#[derive(Error, Debug)]
pub enum WatcherError {
    /// Configuration related errors
    #[error("Configuration error: {0}")]
    Config(String),

    /// File system watching errors
    #[error("Watcher error: {0}")]
    Watch(String),

    /// Handler execution errors
    #[error("Handler error: {0}")]
    Handler(String),

    /// IO errors
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// YAML parsing errors
    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    /// Notify errors
    #[error("Notify error: {0}")]
    Notify(#[from] notify::Error),

    /// HTTP request errors
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// Glob pattern errors
    #[error("Glob error: {0}")]
    Glob(#[from] globset::Error),

    /// General errors
    #[error("{0}")]
    General(String),
}

/// Result type alias for the application
pub type Result<T> = std::result::Result<T, WatcherError>;

impl WatcherError {
    /// Create a new configuration error
    pub fn config(msg: impl Into<String>) -> Self {
        Self::Config(msg.into())
    }

    /// Create a new watcher error
    pub fn watch(msg: impl Into<String>) -> Self {
        Self::Watch(msg.into())
    }

    /// Create a new handler error
    pub fn handler(msg: impl Into<String>) -> Self {
        Self::Handler(msg.into())
    }

    /// Create a new general error
    pub fn general(msg: impl Into<String>) -> Self {
        Self::General(msg.into())
    }
}
