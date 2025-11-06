//! Watcher module - handles file system monitoring

mod filter;
mod debounce;

pub use filter::EventFilter;
pub use debounce::DebouncedWatcher;

use crate::config::{EventType, WatcherConfig};
use crate::error::Result;
use notify::{Event, RecursiveMode, Watcher as NotifyWatcher};
use std::path::Path;
use tokio::sync::mpsc;

/// File system event
#[derive(Debug, Clone)]
pub struct FileEvent {
    pub path: std::path::PathBuf,
    pub event_type: EventType,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Watcher for file system events
pub struct Watcher {
    config: WatcherConfig,
    filter: EventFilter,
}

impl Watcher {
    /// Create a new watcher with the given configuration
    pub fn new(config: WatcherConfig) -> Result<Self> {
        let filter = EventFilter::new(&config)?;
        
        Ok(Self {
            config,
            filter,
        })
    }

    /// Start watching and send events to the channel
    pub async fn start(&self, tx: mpsc::Sender<FileEvent>) -> Result<()> {
        tracing::info!("Starting watcher: {}", self.config.name);
        
        for path in &self.config.paths {
            tracing::info!("  Watching path: {}", path.display());
        }

        // TODO: Implement actual watching logic
        Ok(())
    }

    /// Convert notify event to our event type
    fn convert_event(&self, event: &Event) -> Option<EventType> {
        use notify::EventKind;
        
        match event.kind {
            EventKind::Create(_) => Some(EventType::Create),
            EventKind::Modify(_) => Some(EventType::Modify),
            EventKind::Remove(_) => Some(EventType::Delete),
            EventKind::Access(_) => Some(EventType::Access),
            _ => None,
        }
    }
}
