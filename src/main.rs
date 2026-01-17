mod cli;
mod discovery;
mod duration;
mod error;
mod git;
mod models;
mod output;

use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};

use crate::cli::parse_args;
use crate::discovery::find_git_repos;
use crate::duration::parse_duration;
use crate::error::GitSummaryError;
use crate::git::{get_all_local_branches, get_commits_since, get_git_user_email, get_project_name};
use crate::models::CommitInfo;
use crate::output::create_formatter;

fn main() -> Result<()> {
    let args = parse_args();

    let duration_secs = parse_duration(&args.last)
        .map_err(|e| anyhow::anyhow!("{}", e))?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("System time before Unix epoch")?
        .as_secs() as i64;

    let since_timestamp = now - duration_secs as i64;

    for dir in &args.directories {
        if !dir.exists() {
            return Err(GitSummaryError::DirectoryNotFound(dir.clone()).into());
        }
        if !dir.is_dir() {
            return Err(anyhow::anyhow!("Not a directory: {}", dir.display()));
        }
    }

    let mut all_repos = Vec::new();
    for dir in &args.directories {
        let repos = find_git_repos(dir, args.depth);
        all_repos.extend(repos);
    }

    if all_repos.is_empty() {
        eprintln!("No git repositories found in the specified directories.");
        return Ok(());
    }

    let mut all_commits: Vec<CommitInfo> = Vec::new();

    for repo_path in &all_repos {
        let project_name = get_project_name(repo_path);

        // Get author email for this repo (handles includeIf)
        let author_email = if args.all_authors {
            None
        } else {
            match get_git_user_email(repo_path) {
                Ok(email) => Some(email),
                Err(e) => {
                    eprintln!(
                        "Warning: Could not get git user for {}: {}",
                        project_name, e
                    );
                    continue; // Skip repos where we can't determine user
                }
            }
        };

        let branches = match get_all_local_branches(repo_path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!(
                    "Warning: Could not list branches for {}: {}",
                    project_name, e
                );
                continue;
            }
        };

        for branch_name in branches {
            match get_commits_since(
                repo_path,
                since_timestamp,
                &project_name,
                &branch_name,
                author_email.as_deref(),
            ) {
                Ok(commits) => {
                    all_commits.extend(commits);
                }
                Err(e) => {
                    eprintln!(
                        "Warning: Could not get commits for {}:{}: {}",
                        project_name, branch_name, e
                    );
                }
            }
        }
    }

    all_commits.sort_by(|a, b| {
        a.project_name
            .cmp(&b.project_name)
            .then_with(|| a.branch_name.cmp(&b.branch_name))
            .then_with(|| b.commit_time.cmp(&a.commit_time))
    });

    let formatter = create_formatter(args.output);

    if args.temp {
        // Generate temp file with timestamp
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("System time before Unix epoch")?
            .as_secs();

        let temp_path = std::env::temp_dir()
            .join(format!("git-summary-{}.{}", timestamp, args.output.file_extension()));

        let file = std::fs::File::create(&temp_path)
            .with_context(|| format!("Failed to create temp file: {}", temp_path.display()))?;
        let mut writer = std::io::BufWriter::new(file);

        formatter
            .format(&all_commits, &mut writer)
            .context("Failed to write output")?;
        writer.flush()?;

        println!("{}", temp_path.display());
    } else {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        formatter
            .format(&all_commits, &mut handle)
            .context("Failed to write output")?;
    }

    Ok(())
}
