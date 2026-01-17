use std::path::Path;
use std::process::Command;

use crate::error::GitSummaryError;
use crate::models::CommitInfo;

/// Get all local branch names for a git repository.
/// Returns an empty vec for repos with no commits (no branches yet).
pub fn get_all_local_branches(repo_path: &Path) -> Result<Vec<String>, GitSummaryError> {
    let output = Command::new("git")
        .args(["for-each-ref", "--format=%(refname:short)", "refs/heads/"])
        .current_dir(repo_path)
        .output()
        .map_err(|e| GitSummaryError::GitError(format!("Failed to run git: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(GitSummaryError::GitError(format!(
            "git for-each-ref failed: {}",
            stderr.trim()
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let branches: Vec<String> = stdout
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    Ok(branches)
}

/// Get commits since the given Unix timestamp.
/// Returns a list of CommitInfo structs.
pub fn get_commits_since(
    repo_path: &Path,
    since_timestamp: i64,
    project_name: &str,
    branch_name: &str,
) -> Result<Vec<CommitInfo>, GitSummaryError> {
    let output = Command::new("git")
        .args([
            "log",
            branch_name,
            &format!("--since={}", since_timestamp),
            "--format=%H|%s|%ct",
            "--no-merges",
        ])
        .current_dir(repo_path)
        .output()
        .map_err(|e| GitSummaryError::GitError(format!("Failed to run git log: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(GitSummaryError::GitError(format!(
            "git log failed: {}",
            stderr.trim()
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut commits = Vec::new();

    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.splitn(3, '|').collect();
        if parts.len() != 3 {
            continue; // Skip malformed lines
        }

        let commit_time: i64 = match parts[2].parse() {
            Ok(t) => t,
            Err(_) => continue, // Skip lines with invalid timestamps
        };

        commits.push(CommitInfo {
            project_name: project_name.to_string(),
            branch_name: branch_name.to_string(),
            commit_time,
            commit_message: parts[1].to_string(),
        });
    }

    Ok(commits)
}

/// Extract the project name from the repository path.
pub fn get_project_name(repo_path: &Path) -> String {
    repo_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_project_name() {
        let path = Path::new("/home/user/projects/my-awesome-app");
        assert_eq!(get_project_name(path), "my-awesome-app");
    }

    #[test]
    fn test_get_project_name_root() {
        let path = Path::new("/");
        // Should handle edge case gracefully
        let name = get_project_name(path);
        assert!(!name.is_empty() || name == "unknown");
    }
}
