//! Debounced event handling

use super::FileEvent;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

/// Debounced watcher that merges rapid events
pub struct DebouncedWatcher {
    debounce_duration: Duration,
}

impl DebouncedWatcher {
    /// Create a new debounced watcher
    pub fn new(debounce_ms: u64) -> Self {
        Self {
            debounce_duration: Duration::from_millis(debounce_ms),
        }
    }

    /// Start debouncing events from input channel to output channel
    pub async fn process(
        &self,
        mut rx: mpsc::Receiver<FileEvent>,
        tx: mpsc::Sender<FileEvent>,
    ) {
        let mut pending: HashMap<PathBuf, FileEvent> = HashMap::new();
        let mut check_interval = tokio::time::interval(self.debounce_duration / 2);

        loop {
            tokio::select! {
                // Receive new events
                Some(event) = rx.recv() => {
                    tracing::trace!("Received event: {:?}", event);
                    pending.insert(event.path.clone(), event);
                }

                // Periodically check for events ready to send
                _ = check_interval.tick() => {
                    let now = chrono::Utc::now();
                    let mut to_send = Vec::new();

                    // Find events that are old enough
                    pending.retain(|path, event| {
                        let age = now.signed_duration_since(event.timestamp);
                        if age.num_milliseconds() >= self.debounce_duration.as_millis() as i64 {
                            to_send.push((path.clone(), event.clone()));
                            false // Remove from pending
                        } else {
                            true // Keep in pending
                        }
                    });

                    // Send debounced events
                    for (_, event) in to_send {
                        tracing::debug!("Sending debounced event: {:?}", event.path);
                        if tx.send(event).await.is_err() {
                            tracing::error!("Failed to send debounced event");
                            return;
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
    use crate::config::EventType;

    #[tokio::test]
    async fn test_debounce_single_event() {
        let debouncer = DebouncedWatcher::new(100);
        let (input_tx, input_rx) = mpsc::channel(10);
        let (output_tx, mut output_rx) = mpsc::channel(10);

        // Spawn debouncer
        let handle = tokio::spawn(async move {
            debouncer.process(input_rx, output_tx).await;
        });

        // Send a single event
        let event = FileEvent {
            path: PathBuf::from("/tmp/test.txt"),
            event_type: EventType::Create,
            timestamp: chrono::Utc::now(),
        };
        input_tx.send(event).await.unwrap();

        // Wait for debounce
        tokio::time::sleep(Duration::from_millis(150)).await;

        // Should receive the event
        assert!(output_rx.try_recv().is_ok());

        drop(input_tx);
        handle.abort();
    }

    #[tokio::test]
    async fn test_debounce_multiple_events_same_path() {
        let debouncer = DebouncedWatcher::new(100);
        let (input_tx, input_rx) = mpsc::channel(10);
        let (output_tx, mut output_rx) = mpsc::channel(10);

        let handle = tokio::spawn(async move {
            debouncer.process(input_rx, output_tx).await;
        });

        let path = PathBuf::from("/tmp/test.txt");

        // Send multiple events for the same path
        for _ in 0..5 {
            let event = FileEvent {
                path: path.clone(),
                event_type: EventType::Modify,
                timestamp: chrono::Utc::now(),
            };
            input_tx.send(event).await.unwrap();
            tokio::time::sleep(Duration::from_millis(20)).await;
        }

        // Wait for debounce
        tokio::time::sleep(Duration::from_millis(150)).await;

        // Should only receive one event (merged)
        assert!(output_rx.try_recv().is_ok());
        assert!(output_rx.try_recv().is_err());

        drop(input_tx);
        handle.abort();
    }
}
