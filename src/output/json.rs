use std::io::Write;

use crate::models::CommitInfo;
use crate::output::OutputFormatter;

pub struct JsonFormatter;

impl OutputFormatter for JsonFormatter {
    fn format(&self, commits: &[CommitInfo], writer: &mut dyn Write) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(commits)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        writeln!(writer, "{}", json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_output() {
        let commits = vec![CommitInfo {
            project_name: "test-project".to_string(),
            branch_name: "main".to_string(),
            commit_time: 1768694400,
            commit_message: "Test commit".to_string(),
        }];

        let mut output = Vec::new();
        JsonFormatter.format(&commits, &mut output).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("test-project"));
        assert!(output_str.contains("main"));
        assert!(output_str.contains("Test commit"));
    }
}
