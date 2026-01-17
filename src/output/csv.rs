use std::io::Write;

use crate::models::CommitInfo;
use crate::output::OutputFormatter;

pub struct CsvFormatter;

impl OutputFormatter for CsvFormatter {
    fn format(&self, commits: &[CommitInfo], writer: &mut dyn Write) -> std::io::Result<()> {
        let mut csv_writer = csv::Writer::from_writer(writer);

        // Write header
        csv_writer
            .write_record(["project_name", "branch_name", "commit_time", "commit_message"])
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        // Write rows
        for commit in commits {
            csv_writer
                .write_record([
                    &commit.project_name,
                    &commit.branch_name,
                    &commit.commit_time.to_string(),
                    &commit.commit_message,
                ])
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        }

        csv_writer
            .flush()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csv_output() {
        let commits = vec![CommitInfo {
            project_name: "test-project".to_string(),
            branch_name: "main".to_string(),
            commit_time: 1768694400,
            commit_message: "Test commit".to_string(),
        }];

        let mut output = Vec::new();
        CsvFormatter.format(&commits, &mut output).unwrap();

        let output_str = String::from_utf8(output).unwrap();
        assert!(output_str.contains("project_name,branch_name,commit_time,commit_message"));
        assert!(output_str.contains("test-project,main,1768694400,Test commit"));
    }
}
