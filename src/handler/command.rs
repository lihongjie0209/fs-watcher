//! Command execution handler

use super::{ActionContext, substitute_variables};
use crate::config::RetryConfig;
use crate::error::{Result, WatcherError};
use std::process::Stdio;
use tokio::process::Command;

pub struct CommandHandler;

impl CommandHandler {
    /// Execute a command
    pub async fn execute(
        command: &str,
        context: &ActionContext,
        timeout_ms: Option<u64>,
        retry: Option<&RetryConfig>,
    ) -> Result<()> {
        // Substitute variables in command
        let command = substitute_variables(command, context);

        tracing::info!("Executing command: {}", command);

        if context.dry_run {
            tracing::info!("[DRY RUN] Would execute: {}", command);
            return Ok(());
        }

        // TODO: Implement retry logic if configured
        Self::execute_once(&command, timeout_ms).await
    }

    /// Execute command once
    async fn execute_once(command: &str, timeout_ms: Option<u64>) -> Result<()> {
        if command.trim().is_empty() {
            return Err(WatcherError::handler("Empty command"));
        }

        // Use shell to execute the command for cross-platform compatibility
        #[cfg(target_os = "windows")]
        let mut cmd = {
            let mut cmd = Command::new("cmd");
            cmd.args(["/C", command]);
            cmd
        };

        #[cfg(not(target_os = "windows"))]
        let mut cmd = {
            let mut cmd = Command::new("sh");
            cmd.args(["-c", command]);
            cmd
        };

        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped());

        // Execute with timeout if specified
        let output = if let Some(timeout) = timeout_ms {
            tokio::time::timeout(
                std::time::Duration::from_millis(timeout),
                cmd.output(),
            )
            .await
            .map_err(|_| WatcherError::handler("Command execution timeout"))?
        } else {
            cmd.output().await
        }
        .map_err(|e| WatcherError::handler(format!("Failed to execute command: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(WatcherError::handler(format!(
                "Command failed with status {}: {}",
                output.status, stderr
            )));
        }

        tracing::debug!("Command output: {}", String::from_utf8_lossy(&output.stdout));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::EventType;
    use std::path::PathBuf;

    fn create_test_context() -> ActionContext {
        ActionContext {
            event: crate::watcher::FileEvent {
                path: PathBuf::from("/tmp/test.txt"),
                event_type: EventType::Create,
                timestamp: chrono::Utc::now(),
            },
            dry_run: false,
            handler_name: "test-handler".to_string(),
            retry_attempt: 0,
        }
    }

    #[test]
    fn test_substitute_variables() {
        let context = create_test_context();
        let command = "echo {file_path} {file_name} {event_type}";
        
        let result = substitute_variables(command, &context);
        
        assert!(result.contains("/tmp/test.txt"));
        assert!(result.contains("test.txt"));
        assert!(result.contains("create"));
    }

    #[tokio::test]
    async fn test_execute_simple_command() {
        let context = create_test_context();
        let result = CommandHandler::execute("echo test", &context, None, None).await;
        
        if let Err(ref e) = result {
            eprintln!("Command execution failed: {}", e);
        }
        assert!(result.is_ok(), "Command execution failed: {:?}", result);
    }
}
