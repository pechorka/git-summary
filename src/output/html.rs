use std::io::Write;

use crate::models::CommitInfo;
use crate::output::OutputFormatter;

pub struct HtmlFormatter;

impl OutputFormatter for HtmlFormatter {
    fn format(&self, commits: &[CommitInfo], writer: &mut dyn Write) -> std::io::Result<()> {
        write!(
            writer,
            r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Git Summary</title>
    <style>
        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}
        body {{
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
            background-color: #f5f5f5;
            padding: 20px;
            color: #333;
        }}
        h1 {{
            text-align: center;
            margin-bottom: 20px;
            color: #2c3e50;
        }}
        .container {{
            max-width: 1200px;
            margin: 0 auto;
        }}
        table {{
            width: 100%;
            border-collapse: collapse;
            background: white;
            box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
            border-radius: 8px;
            overflow: hidden;
        }}
        th, td {{
            padding: 12px 16px;
            text-align: left;
            border-bottom: 1px solid #e0e0e0;
        }}
        th {{
            background-color: #2c3e50;
            color: white;
            font-weight: 600;
            text-transform: uppercase;
            font-size: 0.85em;
            letter-spacing: 0.5px;
        }}
        tr:last-child td {{
            border-bottom: none;
        }}
        tr:hover {{
            background-color: #f8f9fa;
        }}
        .project {{
            color: #2980b9;
            font-weight: 500;
        }}
        .branch {{
            color: #27ae60;
            font-family: monospace;
            font-size: 0.9em;
        }}
        .time {{
            color: #7f8c8d;
            white-space: nowrap;
        }}
        .message {{
            max-width: 400px;
            overflow: hidden;
            text-overflow: ellipsis;
            white-space: nowrap;
        }}
        .empty-message {{
            text-align: center;
            padding: 40px;
            color: #7f8c8d;
            font-style: italic;
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1>Git Summary</h1>
"#
        )?;

        if commits.is_empty() {
            write!(
                writer,
                r#"        <p class="empty-message">No commits found in the specified time range.</p>
"#
            )?;
        } else {
            write!(
                writer,
                r#"        <table>
            <thead>
                <tr>
                    <th>Project</th>
                    <th>Branch</th>
                    <th>Time</th>
                    <th>Message</th>
                </tr>
            </thead>
            <tbody>
"#
            )?;

            for commit in commits {
                let time_str = format_timestamp(commit.commit_time);
                write!(
                    writer,
                    r#"                <tr>
                    <td class="project">{}</td>
                    <td class="branch">{}</td>
                    <td class="time">{}</td>
                    <td class="message">{}</td>
                </tr>
"#,
                    html_escape(&commit.project_name),
                    html_escape(&commit.branch_name),
                    time_str,
                    html_escape(&commit.commit_message)
                )?;
            }

            write!(
                writer,
                r#"            </tbody>
        </table>
"#
            )?;
        }

        write!(
            writer,
            r#"    </div>
</body>
</html>
"#
        )?;

        Ok(())
    }
}

/// Escape HTML special characters to prevent XSS
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_html_escape() {
        assert_eq!(html_escape("<script>"), "&lt;script&gt;");
        assert_eq!(html_escape("a & b"), "a &amp; b");
        assert_eq!(html_escape("\"quoted\""), "&quot;quoted&quot;");
    }

    #[test]
    fn test_format_timestamp() {
        let ts = 1768608000; // 2026-01-17 00:00:00 UTC
        let formatted = format_timestamp(ts);
        assert!(formatted.starts_with("2026-01-17"));
    }

    #[test]
    fn test_html_formatter_empty() {
        let formatter = HtmlFormatter;
        let mut output = Vec::new();
        formatter.format(&[], &mut output).unwrap();
        let html = String::from_utf8(output).unwrap();
        assert!(html.contains("No commits found"));
    }

    #[test]
    fn test_html_formatter_with_commits() {
        let formatter = HtmlFormatter;
        let commits = vec![CommitInfo {
            project_name: "test-project".to_string(),
            branch_name: "main".to_string(),
            commit_time: 1768608000,
            commit_message: "Initial commit".to_string(),
        }];
        let mut output = Vec::new();
        formatter.format(&commits, &mut output).unwrap();
        let html = String::from_utf8(output).unwrap();
        assert!(html.contains("test-project"));
        assert!(html.contains("main"));
        assert!(html.contains("Initial commit"));
    }
}
