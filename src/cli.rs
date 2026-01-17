use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum, Default)]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
    Csv,
}

#[derive(Parser, Debug)]
#[command(name = "git-summary")]
#[command(about = "Summarize recent git commits across multiple project directories")]
#[command(version)]
pub struct Args {
    /// Time window for commits (e.g., "24h", "7d", "1w", "2d12h")
    #[arg(short, long, default_value = "24h")]
    pub last: String,

    /// Output format
    #[arg(short, long, value_enum, default_value = "table")]
    pub output: OutputFormat,

    /// Maximum directory depth to search for git repos
    #[arg(short, long, default_value = "10")]
    pub depth: usize,

    /// Show commits from all authors (default: only your commits)
    #[arg(long, default_value_t = false)]
    pub all_authors: bool,

    /// Directories to search for git repositories
    #[arg(required = true)]
    pub directories: Vec<PathBuf>,
}

pub fn parse_args() -> Args {
    Args::parse()
}
