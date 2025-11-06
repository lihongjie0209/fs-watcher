//! Command-line interface definition

use clap::Parser;
use std::path::PathBuf;

/// File system watcher with flexible event handlers
#[derive(Parser, Debug)]
#[command(name = "fs-watcher")]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// Path to the configuration file
    #[arg(short, long, value_name = "FILE")]
    pub config: PathBuf,

    /// Log level (trace, debug, info, warn, error)
    #[arg(short, long, value_name = "LEVEL")]
    pub log_level: Option<String>,

    /// Validate configuration and exit
    #[arg(short, long)]
    pub validate: bool,

    /// Dry run mode (don't execute actions)
    #[arg(long)]
    pub dry_run: bool,
}

impl Cli {
    /// Parse command-line arguments
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
