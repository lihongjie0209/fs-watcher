//! File system watcher with event handlers

mod cli;
mod config;
mod error;
mod handler;
mod watcher;

use cli::Cli;
use config::Config;
use error::Result;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    // Parse command-line arguments
    let args = Cli::parse_args();

    // Initialize logging
    let log_level = args.log_level.as_deref().unwrap_or("info");
    init_logging(log_level);

    tracing::info!("Starting fs-watcher");
    tracing::info!("Loading configuration from: {}", args.config.display());

    // Load configuration
    let config = Config::from_file(&args.config)?;

    // Override log level if specified in CLI
    if args.log_level.is_some() {
        tracing::info!("Overriding log level from CLI: {}", log_level);
    }

    // Validate configuration
    tracing::info!("Validating configuration...");
    config.validate()?;
    tracing::info!("Configuration is valid");

    // If validate-only mode, exit here
    if args.validate {
        println!("✓ Configuration is valid");
        return Ok(());
    }

    // Display configuration summary
    print_config_summary(&config);

    if args.dry_run {
        tracing::warn!("Running in DRY RUN mode - no actions will be executed");
    }

    // TODO: Start watching
    tracing::info!("Starting watchers...");
    
    // For now, just keep the program running
    tracing::info!("Watcher started. Press Ctrl+C to stop.");
    tokio::signal::ctrl_c().await?;
    
    tracing::info!("Shutting down...");
    Ok(())
}

/// Initialize logging system
fn init_logging(level: &str) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(level));

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(filter)
        .init();
}

/// Print configuration summary
fn print_config_summary(config: &Config) {
    println!("\n📋 Configuration Summary");
    println!("├─ Log Level: {}", config.log_level);
    println!("├─ Global Debounce: {}ms", config.global_debounce_ms);
    println!("├─ Watchers: {}", config.watchers.len());
    
    for (i, watcher) in config.watchers.iter().enumerate() {
        let prefix = if i == config.watchers.len() - 1 { "└─" } else { "├─" };
        println!("{} [{}]", prefix, watcher.name);
        println!("   ├─ Paths: {}", watcher.paths.len());
        for path in &watcher.paths {
            println!("   │  └─ {}", path.display());
        }
        println!("   ├─ Recursive: {}", watcher.recursive);
        println!("   ├─ Events: {:?}", watcher.events);
        println!("   └─ Handlers: {}", watcher.handlers.len());
    }
    
    if !config.global_handlers.is_empty() {
        println!("└─ Global Handlers: {}", config.global_handlers.len());
    }
    
    println!();
}
