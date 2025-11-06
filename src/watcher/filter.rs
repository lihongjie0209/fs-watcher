//! Event and path filtering

use crate::config::{EventType, WatcherConfig};
use crate::error::{Result, WatcherError};
use globset::{Glob, GlobSet, GlobSetBuilder};
use std::path::Path;

/// Filter for events and paths
pub struct EventFilter {
    /// Events to include
    included_events: Vec<EventType>,
    
    /// Events to exclude
    excluded_events: Vec<EventType>,
    
    /// Glob patterns for excluded paths
    excluded_paths: Option<GlobSet>,
}

impl EventFilter {
    /// Create a new event filter from watcher configuration
    pub fn new(config: &WatcherConfig) -> Result<Self> {
        // Build glob set for excluded paths
        let excluded_paths = if config.exclude_paths.is_empty() {
            None
        } else {
            let mut builder = GlobSetBuilder::new();
            for pattern in &config.exclude_paths {
                let glob = Glob::new(pattern)
                    .map_err(|e| WatcherError::config(format!(
                        "Invalid glob pattern '{}': {}",
                        pattern, e
                    )))?;
                builder.add(glob);
            }
            Some(builder.build()?)
        };

        Ok(Self {
            included_events: config.events.clone(),
            excluded_events: config.exclude_events.clone(),
            excluded_paths,
        })
    }

    /// Check if an event type should be processed
    pub fn should_process_event(&self, event_type: EventType) -> bool {
        // First check if it's explicitly excluded
        if self.excluded_events.contains(&event_type) {
            return false;
        }

        // Then check if it's in the included list
        self.included_events.contains(&event_type)
    }

    /// Check if a path should be processed
    pub fn should_process_path(&self, path: &Path) -> bool {
        if let Some(ref excluded) = self.excluded_paths {
            // If path matches any exclusion pattern, don't process
            !excluded.is_match(path)
        } else {
            // No exclusions, process all paths
            true
        }
    }

    /// Check if both event and path should be processed
    pub fn should_process(&self, event_type: EventType, path: &Path) -> bool {
        self.should_process_event(event_type) && self.should_process_path(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn create_test_config() -> WatcherConfig {
        WatcherConfig {
            name: "test".to_string(),
            paths: vec![PathBuf::from("/tmp")],
            recursive: true,
            ignore_initial: true,
            debounce_ms: None,
            exclude_paths: vec!["*.tmp".to_string(), "**/node_modules/**".to_string()],
            events: vec![EventType::Create, EventType::Modify],
            exclude_events: vec![EventType::Access],
            handlers: vec![],
        }
    }

    #[test]
    fn test_should_process_event_included() {
        let config = create_test_config();
        let filter = EventFilter::new(&config).unwrap();

        assert!(filter.should_process_event(EventType::Create));
        assert!(filter.should_process_event(EventType::Modify));
    }

    #[test]
    fn test_should_process_event_excluded() {
        let config = create_test_config();
        let filter = EventFilter::new(&config).unwrap();

        assert!(!filter.should_process_event(EventType::Access));
        assert!(!filter.should_process_event(EventType::Delete));
    }

    #[test]
    fn test_should_process_path_excluded_pattern() {
        let config = create_test_config();
        let filter = EventFilter::new(&config).unwrap();

        assert!(!filter.should_process_path(Path::new("/tmp/test.tmp")));
        assert!(!filter.should_process_path(Path::new("/tmp/node_modules/pkg/file.js")));
    }

    #[test]
    fn test_should_process_path_included() {
        let config = create_test_config();
        let filter = EventFilter::new(&config).unwrap();

        assert!(filter.should_process_path(Path::new("/tmp/test.rs")));
        assert!(filter.should_process_path(Path::new("/tmp/src/main.rs")));
    }

    #[test]
    fn test_should_process_combined() {
        let config = create_test_config();
        let filter = EventFilter::new(&config).unwrap();

        // Valid event and path
        assert!(filter.should_process(EventType::Create, Path::new("/tmp/test.rs")));

        // Excluded event
        assert!(!filter.should_process(EventType::Access, Path::new("/tmp/test.rs")));

        // Excluded path
        assert!(!filter.should_process(EventType::Create, Path::new("/tmp/test.tmp")));

        // Both excluded
        assert!(!filter.should_process(EventType::Access, Path::new("/tmp/test.tmp")));
    }
}
