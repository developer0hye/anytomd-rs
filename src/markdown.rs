//! Shared Markdown generation utilities.
//!
//! Provides helpers for building Markdown tables, formatting headings,
//! wrapping text with bold/italic markers, and generating list items.
//! Also includes plain-text equivalents for the `plain_text` output path.

/// Write a table cell while escaping characters that would break Markdown.
///
/// Converters that build grid regions from multi-paragraph cells join those
/// paragraphs with `\n` before calling [`build_table`], so the newline-to-`<br>`
/// collapse here is what keeps such a cell on a single Markdown table row.
pub(crate) fn write_escaped_cell(out: &mut String, content: &str) {
    let mut unescaped_start = 0;

    for (index, byte) in content.bytes().enumerate() {
        let replacement = match byte {
            b'\\' => Some("\\\\"),
            b'|' => Some("\\|"),
            b'\n' => Some("<br>"),
            b'\r' => Some(""),
            _ => None,
        };

        if let Some(replacement) = replacement {
            out.push_str(&content[unescaped_start..index]);
            out.push_str(replacement);
            unescaped_start = index + 1;
        }
    }

    out.push_str(&content[unescaped_start..]);
}

#[cfg(test)]
fn escape_cell(content: &str) -> String {
    let mut escaped = String::with_capacity(content.len());
    write_escaped_cell(&mut escaped, content);
    escaped
}

/// Build a pipe-delimited Markdown table from headers and rows.
///
/// Each row is padded or truncated to match the header count.
/// Empty headers produce a table with no header labels but with a separator row.
/// Special characters in headers and cells are escaped via `escape_cell`.
pub fn build_table(headers: &[&str], rows: &[Vec<&str>]) -> String {
    let col_count = headers.len();
    if col_count == 0 {
        return String::new();
    }

    let mut out = String::new();

    // Header row
    out.push('|');
    for h in headers {
        out.push(' ');
        write_escaped_cell(&mut out, h);
        out.push_str(" |");
    }
    out.push('\n');

    // Separator row
    out.push('|');
    for _ in 0..col_count {
        out.push_str("---|");
    }
    out.push('\n');

    // Data rows
    for row in rows {
        out.push('|');
        for i in 0..col_count {
            out.push(' ');
            if let Some(cell) = row.get(i) {
                write_escaped_cell(&mut out, cell);
            }
            out.push_str(" |");
        }
        out.push('\n');
    }

    out
}

/// Format a Markdown heading at the given level (clamped to 1..=6).
pub fn format_heading(level: u8, text: &str) -> String {
    let level = level.clamp(1, 6);
    let hashes = "#".repeat(level as usize);
    format!("{} {}\n", hashes, text)
}

/// Build a plain-text table from headers and rows.
///
/// Output is tab-separated values with no pipes, separators, or escaping.
/// A tab inside a cell becomes a space, so it can't shift the columns.
/// Each row (including headers) is on its own line.
pub fn build_table_plain(headers: &[&str], rows: &[Vec<&str>]) -> String {
    let col_count = headers.len();
    if col_count == 0 {
        return String::new();
    }

    let mut out = String::new();

    // Header row: tab-separated
    for (index, header) in headers.iter().enumerate() {
        if index > 0 {
            out.push('\t');
        }
        out.push_str(&header.replace('\t', " "));
    }
    out.push('\n');

    // Data rows: tab-separated, padded to header count
    for row in rows {
        for i in 0..col_count {
            if i > 0 {
                out.push('\t');
            }
            if let Some(cell) = row.get(i) {
                out.push_str(&cell.replace('\t', " "));
            }
        }
        out.push('\n');
    }

    out
}

/// Format a plain-text list item with indentation but no marker.
///
/// `level` is 0-based indentation depth. No bullet or number is emitted.
pub fn format_list_item_plain(level: u8, text: &str) -> String {
    let indent = "  ".repeat(level as usize);
    format!("{indent}{text}")
}

/// Wrap text with Markdown bold/italic markers.
///
/// Leading and trailing whitespace is preserved outside the markers for clean output.
/// Returns the text unchanged if neither bold nor italic.
/// Returns whitespace-only text unchanged, without markers.
pub fn wrap_formatting(text: &str, bold: bool, italic: bool) -> String {
    if !bold && !italic {
        return text.to_string();
    }

    let trimmed = text.trim();
    if trimmed.is_empty() {
        return text.to_string();
    }

    let leading = &text[..text.len() - text.trim_start().len()];
    let trailing = &text[text.trim_end().len()..];

    let wrapped = match (bold, italic) {
        (true, true) => format!("***{trimmed}***"),
        (true, false) => format!("**{trimmed}**"),
        (false, true) => format!("*{trimmed}*"),
        (false, false) => unreachable!(),
    };

    format!("{leading}{wrapped}{trailing}")
}

/// Format a list item with indentation and marker.
///
/// `level` is 0-based indentation depth. `ordered` selects numbered vs bullet marker.
/// `counter` is the 1-based ordinal for ordered lists (ignored for unordered).
pub fn format_list_item(level: u8, ordered: bool, counter: usize, text: &str) -> String {
    let indent = "  ".repeat(level as usize);
    if ordered {
        format!("{indent}{counter}. {text}")
    } else {
        format!("{indent}- {text}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_table_basic() {
        let result = build_table(&["A", "B"], &[vec!["1", "2"], vec!["3", "4"]]);
        assert!(result.contains("| A | B |"));
        assert!(result.contains("|---|---|"));
        assert!(result.contains("| 1 | 2 |"));
        assert!(result.contains("| 3 | 4 |"));
    }

    #[test]
    fn test_build_table_empty_headers() {
        let result = build_table(&[], &[vec!["x"]]);
        assert_eq!(result, "");
    }

    #[test]
    fn test_build_table_short_rows_padded() {
        let result = build_table(&["A", "B", "C"], &[vec!["1"]]);
        assert!(result.contains("| 1 |  |  |"));
    }

    #[test]
    fn test_build_table_no_rows() {
        let result = build_table(&["X", "Y"], &[]);
        assert!(result.contains("| X | Y |"));
        assert!(result.contains("|---|---|"));
        // No data rows
        let lines: Vec<&str> = result.lines().collect();
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn test_format_heading_levels_1_through_6() {
        assert_eq!(format_heading(1, "Title"), "# Title\n");
        assert_eq!(format_heading(2, "Sub"), "## Sub\n");
        assert_eq!(format_heading(3, "H3"), "### H3\n");
        assert_eq!(format_heading(4, "H4"), "#### H4\n");
        assert_eq!(format_heading(5, "H5"), "##### H5\n");
        assert_eq!(format_heading(6, "H6"), "###### H6\n");
    }

    #[test]
    fn test_format_heading_clamped_below() {
        assert_eq!(format_heading(0, "Zero"), "# Zero\n");
    }

    #[test]
    fn test_format_heading_clamped_above() {
        assert_eq!(format_heading(7, "Seven"), "###### Seven\n");
        assert_eq!(format_heading(255, "Max"), "###### Max\n");
    }

    #[test]
    fn test_wrap_formatting_bold() {
        assert_eq!(wrap_formatting("hello", true, false), "**hello**");
    }

    #[test]
    fn test_wrap_formatting_italic() {
        assert_eq!(wrap_formatting("hello", false, true), "*hello*");
    }

    #[test]
    fn test_wrap_formatting_bold_italic() {
        assert_eq!(wrap_formatting("hello", true, true), "***hello***");
    }

    #[test]
    fn test_wrap_formatting_none() {
        assert_eq!(wrap_formatting("hello", false, false), "hello");
    }

    #[test]
    fn test_wrap_formatting_empty_no_markers() {
        assert_eq!(wrap_formatting("", true, false), "");
        assert_eq!(wrap_formatting("", false, true), "");
        assert_eq!(wrap_formatting("", true, true), "");
    }

    #[test]
    fn test_format_list_item_unordered() {
        assert_eq!(format_list_item(0, false, 1, "Item"), "- Item");
    }

    #[test]
    fn test_format_list_item_ordered() {
        assert_eq!(format_list_item(0, true, 1, "First"), "1. First");
        assert_eq!(format_list_item(0, true, 3, "Third"), "3. Third");
    }

    #[test]
    fn test_format_list_item_nested() {
        assert_eq!(format_list_item(1, false, 1, "Nested"), "  - Nested");
        assert_eq!(format_list_item(2, false, 1, "Deep"), "    - Deep");
        assert_eq!(format_list_item(1, true, 2, "Sub"), "  2. Sub");
    }

    // --- escape_cell unit tests ---

    #[test]
    fn test_escape_cell_pipe() {
        assert_eq!(escape_cell("a|b"), "a\\|b");
    }

    #[test]
    fn test_escape_cell_multiple_pipes() {
        assert_eq!(escape_cell("a|b|c"), "a\\|b\\|c");
    }

    #[test]
    fn test_escape_cell_newline() {
        assert_eq!(escape_cell("line1\nline2"), "line1<br>line2");
    }

    #[test]
    fn test_escape_cell_crlf() {
        assert_eq!(escape_cell("line1\r\nline2"), "line1<br>line2");
    }

    #[test]
    fn test_escape_cell_backslash() {
        assert_eq!(escape_cell("a\\b"), "a\\\\b");
    }

    #[test]
    fn test_escape_cell_backslash_pipe() {
        assert_eq!(escape_cell("a\\|b"), "a\\\\\\|b");
    }

    #[test]
    fn test_escape_cell_empty_and_plain() {
        assert_eq!(escape_cell(""), "");
        assert_eq!(escape_cell("plain text"), "plain text");
    }

    // --- build_table integration tests with escaping ---

    #[test]
    fn test_build_table_pipe_in_cell_escaped() {
        let result = build_table(&["A", "B"], &[vec!["x|y", "z"]]);
        assert!(result.contains("| x\\|y | z |"));
    }

    #[test]
    fn test_build_table_pipe_in_header_escaped() {
        let result = build_table(&["A|1", "B"], &[vec!["x", "y"]]);
        assert!(result.contains("| A\\|1 | B |"));
    }

    #[test]
    fn test_build_table_newline_in_cell_replaced() {
        let result = build_table(&["A"], &[vec!["line1\nline2"]]);
        assert!(result.contains("| line1<br>line2 |"));
    }

    // --- build_table_plain tests ---

    #[test]
    fn test_build_table_plain_basic() {
        let result = build_table_plain(&["A", "B"], &[vec!["1", "2"], vec!["3", "4"]]);
        assert_eq!(result, "A\tB\n1\t2\n3\t4\n");
    }

    #[test]
    fn test_build_table_plain_empty_headers() {
        let result = build_table_plain(&[], &[vec!["x"]]);
        assert_eq!(result, "");
    }

    #[test]
    fn test_build_table_plain_short_rows_padded() {
        let result = build_table_plain(&["A", "B", "C"], &[vec!["1"]]);
        assert_eq!(result, "A\tB\tC\n1\t\t\n");
    }

    #[test]
    fn test_build_table_plain_tab_in_cell() {
        let result = build_table_plain(&["k\tv", "x"], &[vec!["1\t2", "3"]]);
        assert_eq!(result, "k v\tx\n1 2\t3\n");
    }

    #[test]
    fn test_build_table_plain_no_rows() {
        let result = build_table_plain(&["X", "Y"], &[]);
        assert_eq!(result, "X\tY\n");
    }

    #[test]
    fn test_build_table_plain_pipes_preserved() {
        // Pipes should NOT be escaped in plain text output
        let result = build_table_plain(&["Cmd"], &[vec!["echo | grep"]]);
        assert!(result.contains("echo | grep"));
    }

    #[test]
    fn test_build_table_plain_unicode() {
        let result = build_table_plain(&["이름", "도시"], &[vec!["다영", "서울"]]);
        assert!(result.contains("이름\t도시"));
        assert!(result.contains("다영\t서울"));
    }

    // --- format_list_item_plain tests ---

    #[test]
    fn test_format_list_item_plain_level_zero() {
        assert_eq!(format_list_item_plain(0, "Item"), "Item");
    }

    #[test]
    fn test_format_list_item_plain_nested() {
        assert_eq!(format_list_item_plain(1, "Nested"), "  Nested");
        assert_eq!(format_list_item_plain(2, "Deep"), "    Deep");
    }
}
