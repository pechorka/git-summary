mod csv;
mod html;
mod json;
mod table;

use std::io::Write;

use crate::cli::OutputFormat;
use crate::models::CommitInfo;

pub trait OutputFormatter {
    fn format(&self, commits: &[CommitInfo], writer: &mut dyn Write) -> std::io::Result<()>;
}

pub fn create_formatter(format: OutputFormat) -> Box<dyn OutputFormatter> {
    match format {
        OutputFormat::Table => Box::new(table::TableFormatter),
        OutputFormat::Json => Box::new(json::JsonFormatter),
        OutputFormat::Csv => Box::new(csv::CsvFormatter),
        OutputFormat::Html => Box::new(html::HtmlFormatter),
    }
}
