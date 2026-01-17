use std::io::Write;

use crate::models::CommitInfo;
use crate::output::OutputFormatter;

pub struct TableFormatter;

impl OutputFormatter for TableFormatter {
    fn format(&self, commits: &[CommitInfo], writer: &mut dyn Write) -> std::io::Result<()> {
        if commits.is_empty() {
            writeln!(writer, "No commits found in the specified time range.")?;
            return Ok(());
        }

        // Calculate column widths
        let project_width = commits
            .iter()
            .map(|c| c.project_name.len())
            .max()
            .unwrap_or(7)
            .max(7); // "Project" header

        let branch_width = commits
            .iter()
            .map(|c| c.branch_name.len())
            .max()
            .unwrap_or(6)
            .max(6); // "Branch" header

        let time_width = 19; // "2026-01-17 10:30:00"

        let message_width = commits
            .iter()
            .map(|c| c.commit_message.len())
            .max()
            .unwrap_or(7)
            .max(7) // "Message" header
            .min(60); // Cap message width

        // Print header
        writeln!(
            writer,
            "{:<pw$} | {:<bw$} | {:<tw$} | {:<mw$}",
            "Project",
            "Branch",
            "Time",
            "Message",
            pw = project_width,
            bw = branch_width,
            tw = time_width,
            mw = message_width
        )?;

        // Print separator
        writeln!(
            writer,
            "{:-<pw$}-+-{:-<bw$}-+-{:-<tw$}-+-{:-<mw$}",
            "",
            "",
            "",
            "",
            pw = project_width,
            bw = branch_width,
            tw = time_width,
            mw = message_width
        )?;

        // Print rows
        for commit in commits {
            let time_str = format_timestamp(commit.commit_time);
            let message = truncate_string(&commit.commit_message, message_width);

            writeln!(
                writer,
                "{:<pw$} | {:<bw$} | {:<tw$} | {:<mw$}",
                commit.project_name,
                commit.branch_name,
                time_str,
                message,
                pw = project_width,
                bw = branch_width,
                tw = time_width,
                mw = message_width
            )?;
        }

        Ok(())
    }
}

/// Format a Unix timestamp as "YYYY-MM-DD HH:MM:SS" in UTC.
fn format_timestamp(timestamp: i64) -> String {
    let secs = timestamp;

    // Calculate date components (simplified UTC calculation)
    let days_since_epoch = secs / 86400;
    let time_of_day = secs % 86400;

    let hours = time_of_day / 3600;
    let minutes = (time_of_day % 3600) / 60;
    let seconds = time_of_day % 60;

    // Calculate year, month, day from days since epoch (1970-01-01)
    let (year, month, day) = days_to_ymd(days_since_epoch);

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        year, month, day, hours, minutes, seconds
    )
}

/// Convert days since Unix epoch to (year, month, day).
fn days_to_ymd(days: i64) -> (i32, u32, u32) {
    // Algorithm from https://howardhinnant.github.io/date_algorithms.html
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    (y as i32, m, d)
}

/// Truncate a string to the given width, adding "..." if truncated.
fn truncate_string(s: &str, max_width: usize) -> String {
    if s.len() <= max_width {
        s.to_string()
    } else if max_width <= 3 {
        s.chars().take(max_width).collect()
    } else {
        format!("{}...", &s[..max_width - 3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_timestamp() {
        // 2026-01-17 00:00:00 UTC = 1768608000 (day 20470 since epoch)
        let ts = 1768608000;
        let formatted = format_timestamp(ts);
        assert!(formatted.starts_with("2026-01-17"));
    }

    #[test]
    fn test_truncate_string() {
        assert_eq!(truncate_string("hello", 10), "hello");
        assert_eq!(truncate_string("hello world", 8), "hello...");
        assert_eq!(truncate_string("hi", 2), "hi");
    }

    #[test]
    fn test_days_to_ymd() {
        // 1970-01-01 = day 0
        assert_eq!(days_to_ymd(0), (1970, 1, 1));
        // 2000-01-01 = day 10957
        assert_eq!(days_to_ymd(10957), (2000, 1, 1));
    }
}
