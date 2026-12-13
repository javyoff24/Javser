use crate::parser::ParseError;

/// Renders parser errors with source excerpts and caret markers.
///
/// Columns and spans use the one-based, character-based positions produced by
/// the Javser lexer. Multi-line spans are underlined on their first line.
pub fn render_diagnostics(source: &str, filename: &str, errors: &[ParseError]) -> String {
    if errors.is_empty() {
        return String::new();
    }

    let lines: Vec<&str> = source.lines().collect();
    let line_width = errors.iter()
        .map(|error| error.span.start.line.max(1).to_string().len())
        .max()
        .unwrap_or(1);
    let mut output = String::new();

    for (index, error) in errors.iter().enumerate() {
        if index > 0 {
            output.push('\n');
        }

        let line_number = error.span.start.line.max(1);
        let column = error.span.start.column.max(1);
        let source_line = lines.get(line_number.saturating_sub(1)).copied().unwrap_or("");
        let available = source_line.chars().count().saturating_sub(column.saturating_sub(1));
        let span_width = if error.span.end.line == error.span.start.line {
            error.span.end.column.saturating_sub(column).max(1)
        } else {
            1
        };
        let marker_width = span_width.min(available.max(1)).max(1);

        output.push_str(&format!("error: {}\n", error.message));
        output.push_str(&format!(" --> {}:{}:{}\n", filename, line_number, column));
        output.push_str(&format!("{:>width$} |\n", "", width = line_width));
        output.push_str(&format!("{:>width$} | {}\n", line_number, source_line, width = line_width));
        output.push_str(&format!(
            "{:>width$} | {}{}\n",
            "",
            " ".repeat(column.saturating_sub(1)),
            "^".repeat(marker_width),
            width = line_width
        ));
    }

    output
}

#[cfg(test)]
mod tests {
    use super::render_diagnostics;
    use crate::ast::{SourcePosition, SourceSpan};
    use crate::parser::ParseError;

    #[test]
    fn renders_filename_line_column_and_caret() {
        let error = ParseError {
            message: "Expected an expression".into(),
            span: SourceSpan::new(
                SourcePosition { line: 2, column: 9 },
                SourcePosition { line: 2, column: 10 },
            ),
        };
        let rendered = render_diagnostics("let x = 1\nreturn +\n", "main.jvs", &[error]);
        assert!(rendered.contains("error: Expected an expression"));
        assert!(rendered.contains("--> main.jvs:2:9"));
        assert!(rendered.contains("2 | return +"));
        assert!(rendered.contains("|         ^"));
    }

    #[test]
    fn renders_multiple_errors_and_clamps_empty_spans() {
        let errors = vec![
            ParseError { message: "first".into(), span: SourceSpan::point(1, 1) },
            ParseError { message: "second".into(), span: SourceSpan::point(4, 80) },
        ];
        let rendered = render_diagnostics("x", "sample.jvs", &errors);
        assert!(rendered.contains("error: first"));
        assert!(rendered.contains("error: second"));
        assert!(rendered.contains("sample.jvs:4:80"));
    }

    #[test]
    fn handles_unicode_source_columns() {
        let error = ParseError {
            message: "unexpected token".into(),
            span: SourceSpan::new(
                SourcePosition { line: 1, column: 3 },
                SourcePosition { line: 1, column: 4 },
            ),
        };
        let rendered = render_diagnostics("é @", "unicode.jvs", &[error]);
        assert!(rendered.contains("  |   ^"));
    }

    #[test]
    fn returns_empty_output_without_errors() {
        assert!(render_diagnostics("let x = 1", "main.jvs", &[]).is_empty());
    }
}
