use crate::error::GitSummaryError;

/// Parse a duration string like "24h", "7d", "1w", "2d12h" into seconds.
/// Supports: m (minutes), h (hours), d (days), w (weeks)
pub fn parse_duration(s: &str) -> Result<u64, GitSummaryError> {
    if s.is_empty() {
        return Err(GitSummaryError::InvalidDuration(
            "empty duration string".to_string(),
        ));
    }

    let mut total_seconds: u64 = 0;
    let mut current_number = String::new();

    for c in s.chars() {
        if c.is_ascii_digit() {
            current_number.push(c);
        } else {
            if current_number.is_empty() {
                return Err(GitSummaryError::InvalidDuration(format!(
                    "expected number before '{c}'",
                )));
            }

            let value: u64 = current_number.parse().map_err(|_| {
                GitSummaryError::InvalidDuration(format!("invalid number: {current_number}"))
            })?;

            let multiplier = match c {
                'm' => 60,
                'h' => 3600,
                'd' => 86400,
                'w' => 604800,
                _ => {
                    return Err(GitSummaryError::InvalidDuration(format!(
                        "unknown unit '{}', expected m/h/d/w",
                        c
                    )));
                }
            };

            total_seconds += value * multiplier;
            current_number.clear();
        }
    }

    if !current_number.is_empty() {
        return Err(GitSummaryError::InvalidDuration(format!(
            "trailing number without unit: {}",
            current_number
        )));
    }

    if total_seconds == 0 {
        return Err(GitSummaryError::InvalidDuration(
            "duration must be greater than 0".to_string(),
        ));
    }

    Ok(total_seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hours() {
        assert_eq!(parse_duration("24h").unwrap(), 24 * 3600);
        assert_eq!(parse_duration("1h").unwrap(), 3600);
    }

    #[test]
    fn test_parse_days() {
        assert_eq!(parse_duration("7d").unwrap(), 7 * 86400);
        assert_eq!(parse_duration("1d").unwrap(), 86400);
    }

    #[test]
    fn test_parse_weeks() {
        assert_eq!(parse_duration("1w").unwrap(), 604800);
        assert_eq!(parse_duration("2w").unwrap(), 2 * 604800);
    }

    #[test]
    fn test_parse_minutes() {
        assert_eq!(parse_duration("30m").unwrap(), 30 * 60);
    }

    #[test]
    fn test_parse_combined() {
        assert_eq!(parse_duration("2d12h").unwrap(), 2 * 86400 + 12 * 3600);
        assert_eq!(parse_duration("1w2d").unwrap(), 604800 + 2 * 86400);
    }

    #[test]
    fn test_invalid_formats() {
        assert!(parse_duration("").is_err());
        assert!(parse_duration("24").is_err());
        assert!(parse_duration("h").is_err());
        assert!(parse_duration("24x").is_err());
    }
}
