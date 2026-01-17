use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CommitInfo {
    pub project_name: String,
    pub branch_name: String,
    pub commit_time: i64,
    pub commit_message: String,
}
