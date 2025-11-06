//! Handler module - executes actions in response to events

mod command;
mod http;
mod retry;
pub mod variables;

pub use command::CommandHandler;
pub use http::HttpHandler;
pub use retry::RetryExecutor;
pub use variables::substitute_variables;

use crate::config::{ActionConfig, HandlerConfig};
use crate::error::Result;
use crate::watcher::FileEvent;

/// Context for action execution
#[derive(Debug, Clone)]
pub struct ActionContext {
    pub event: FileEvent,
    pub dry_run: bool,
    pub handler_name: String,
    pub retry_attempt: u32,
}

/// Handler executor
pub struct Handler {
    config: HandlerConfig,
    pattern_matcher: Option<globset::GlobSet>,
}

impl Handler {
    /// Create a new handler
    pub fn new(config: HandlerConfig) -> Result<Self> {
        // Build pattern matcher if patterns are specified
        let pattern_matcher = if config.path_patterns.is_empty() {
            None
        } else {
            let mut builder = globset::GlobSetBuilder::new();
            for pattern in &config.path_patterns {
                let glob = globset::Glob::new(pattern)?;
                builder.add(glob);
            }
            Some(builder.build()?)
        };

        Ok(Self {
            config,
            pattern_matcher,
        })
    }

    /// Check if this handler should process the event
    pub fn should_handle(&self, event: &FileEvent) -> bool {
        // Check event type
        if !self.config.on_events.contains(&event.event_type) {
            return false;
        }

        // Check path pattern if specified
        if let Some(ref matcher) = self.pattern_matcher {
            return matcher.is_match(&event.path);
        }

        true
    }

    /// Execute all actions for this handler
    pub async fn execute(&self, context: &ActionContext) -> Result<()> {
        tracing::info!("Executing handler: {}", self.config.name);

        if self.config.parallel {
            self.execute_parallel(context).await
        } else {
            self.execute_sequential(context).await
        }
    }

    /// Execute actions sequentially
    async fn execute_sequential(&self, context: &ActionContext) -> Result<()> {
        for action in &self.config.actions {
            if let Err(e) = self.execute_action(action, context).await {
                tracing::error!("Action failed: {}", e);
                // Handle error based on error strategy
                // For now, just continue
            }
        }
        Ok(())
    }

    /// Execute actions in parallel
    async fn execute_parallel(&self, context: &ActionContext) -> Result<()> {
        let mut tasks = Vec::new();

        for action in &self.config.actions {
            let action = action.clone();
            let context = context.clone();
            
            let task = tokio::spawn(async move {
                Self::execute_action_static(&action, &context).await
            });
            
            tasks.push(task);
        }

        // Wait for all tasks
        for task in tasks {
            if let Err(e) = task.await {
                tracing::error!("Parallel action failed: {}", e);
            }
        }

        Ok(())
    }

    /// Execute a single action
    async fn execute_action(&self, action: &ActionConfig, context: &ActionContext) -> Result<()> {
        Self::execute_action_static(action, context).await
    }

    /// Static method for action execution (for use in parallel execution)
    async fn execute_action_static(action: &ActionConfig, context: &ActionContext) -> Result<()> {
        use ActionConfig::*;

        match action {
            Command { command, timeout_ms, retry, on_error } => {
                CommandHandler::execute(command, context, *timeout_ms, retry.as_ref()).await
            }
            Http { method, url, headers, body, timeout_ms, retry, on_error } => {
                // Substitute variables in URL
                let url = substitute_variables(url, context);
                
                // Substitute variables in headers
                let headers: std::collections::HashMap<String, String> = headers
                    .iter()
                    .map(|(k, v)| (k.clone(), substitute_variables(v, context)))
                    .collect();
                
                // Substitute variables in body
                let body = body.as_ref().map(|b| substitute_variables(b, context));
                
                HttpHandler::execute(
                    method,
                    &url,
                    &headers,
                    body.as_deref(),
                    context,
                    *timeout_ms,
                    retry.as_ref(),
                ).await
            }

        }
    }
}
