use std::fs;
use std::path::{Path, PathBuf};

/// Recursively find all git repositories under the given directory.
/// A git repository is identified by the presence of a .git directory.
pub fn find_git_repos(dir: &Path, max_depth: usize) -> Vec<PathBuf> {
    let mut repos = Vec::new();
    find_git_repos_recursive(dir, max_depth, 0, &mut repos);
    repos
}

fn find_git_repos_recursive(
    dir: &Path,
    max_depth: usize,
    current_depth: usize,
    repos: &mut Vec<PathBuf>,
) {
    if current_depth > max_depth {
        return;
    }

    let git_dir = dir.join(".git");
    if git_dir.exists() {
        repos.push(dir.to_path_buf());
        return;
    }

    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return, // Skip directories we can't read // TODO: log error
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name() {
                if let Some(name_str) = name.to_str() {
                    if name_str.starts_with('.') {
                        continue;
                    }
                }
            }
            find_git_repos_recursive(&path, max_depth, current_depth + 1, repos);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_find_git_repos_empty() {
        let temp_dir = std::env::temp_dir().join("git_summary_test_empty");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        let repos = find_git_repos(&temp_dir, 10);
        assert!(repos.is_empty());

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_find_git_repos_with_repo() {
        let temp_dir = std::env::temp_dir().join("git_summary_test_repo");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        let repo_dir = temp_dir.join("my-project");
        fs::create_dir_all(repo_dir.join(".git")).unwrap();

        let repos = find_git_repos(&temp_dir, 10);
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0], repo_dir);

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
