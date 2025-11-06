//! Configuration file loader

use super::Config;
use crate::error::{Result, WatcherError};
use std::path::Path;

pub struct ConfigLoader;

impl ConfigLoader {
    /// Load configuration from a YAML file
    pub fn load(path: impl AsRef<Path>) -> Result<Config> {
        let path = path.as_ref();
        
        // Check if file exists
        if !path.exists() {
            return Err(WatcherError::config(format!(
                "Configuration file not found: {}",
                path.display()
            )));
        }

        // Read file content
        let content = std::fs::read_to_string(path)
            .map_err(|e| WatcherError::config(format!(
                "Failed to read configuration file: {}",
                e
            )))?;

        // Parse YAML
        let config: Config = serde_yaml::from_str(&content)
            .map_err(|e| WatcherError::config(format!(
                "Failed to parse YAML configuration: {}",
                e
            )))?;

        Ok(config)
    }

    /// Load configuration from a YAML string
    pub fn from_str(content: &str) -> Result<Config> {
        serde_yaml::from_str(content)
            .map_err(|e| WatcherError::config(format!(
                "Failed to parse YAML: {}",
                e
            )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_from_str_minimal() {
        let yaml = r#"
watchers:
  - name: "test"
    paths: ["/tmp"]
    handlers: []
"#;
        
        let result = ConfigLoader::from_str(yaml);
        assert!(result.is_ok());
        
        let config = result.unwrap();
        assert_eq!(config.watchers.len(), 1);
        assert_eq!(config.watchers[0].name, "test");
    }

    #[test]
    fn test_load_from_str_invalid() {
        let yaml = r#"
invalid: yaml: syntax:
"#;
        
        let result = ConfigLoader::from_str(yaml);
        assert!(result.is_err());
    }
}
