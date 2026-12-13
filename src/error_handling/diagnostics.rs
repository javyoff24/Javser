//! Part 7.8: readable, source-aware diagnostic rendering.

use super::{JavserError, SourceLocation};

/// Render a Javser error with its category, stable code, source excerpt,
/// caret indicator, notes, and optional help text.
///
/// If source text is unavailable, the diagnostic still renders its summary
/// and any notes/help without a source excerpt.
pub fn render_diagnostic(error: &JavserError, source: Option<&str>) -> String {
    let mut output = format!(
        "error[{}] {}: {}",
        error.code(),
        error.kind().label(),
        error.message()
    );

    if let Some(location) = error.location() {
        output.push_str("\n --> ");
        output.push_str(&format_location(location));

        if let Some(source) = source {
            append_source_excerpt(&mut output, source, location);
        }
    }

    for note in error.notes() {
        output.push_str("\n note: ");
        output.push_str(note);
    }
    for help in error.helps() {
        output.push_str("\n help: ");
        output.push_str(help);
    }
    output
}

fn format_location(location: &SourceLocation) -> String {
    match &location.file {
        Some(file) => format!("{}:{}:{}", file, location.line, location.column),
        None => format!("{}:{}", location.line, location.column),
    }
}

fn append_source_excerpt(output: &mut String, source: &str, location: &SourceLocation) {
    let Some(line) = source.lines().nth(location.line.saturating_sub(1)) else {
        return;
    };
    let line_number = location.line.max(1);
    let gutter_width = line_number.to_string().len();
    output.push_str(&format!("\n {:>width$} |", "", width = gutter_width));
    output.push_str(&format!("\n {:>width$} | {}", line_number, line, width = gutter_width));

    let column = location.column.max(1);
    let prefix: String = line.chars().take(column - 1).collect();
    let visual_prefix = prefix.chars().map(|ch| if ch == '\t' { '\t' } else { ' ' }).collect::<String>();
    output.push_str(&format!(
        "\n {:>width$} | {}^",
        "",
        visual_prefix,
        width = gutter_width
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error_handling::ErrorKind;

    #[test]
    fn renders_category_code_and_source_caret() {
        let error = JavserError::with_kind(ErrorKind::Syntax, "unexpected token")
            .at(SourceLocation::in_file("main.jvs", 2, 5));
        let rendered = render_diagnostic(&error, Some("let name: string\nlet age = 18"));
        assert!(rendered.contains("error[E001] SyntaxError: unexpected token"));
        assert!(rendered.contains("--> main.jvs:2:5"));
        assert!(rendered.contains("2 | let age = 18"));
        assert!(rendered.contains("|     ^"));
    }

    #[test]
    fn renders_notes_and_help() {
        let error = JavserError::type_error("expected int, found string")
            .with_note("the value was declared as string")
            .with_help("convert the value with to_int()");
        let rendered = render_diagnostic(&error, None);
        assert!(rendered.contains("note: the value was declared as string"));
        assert!(rendered.contains("help: convert the value with to_int()"));
    }

    #[test]
    fn works_without_source_location_or_source_text() {
        let error = JavserError::runtime("connection failed");
        let rendered = render_diagnostic(&error, None);
        assert_eq!(rendered, "error[E003] RuntimeError: connection failed");
    }

    #[test]
    fn source_excerpt_is_omitted_when_line_is_out_of_range() {
        let error = JavserError::syntax("bad token").at(SourceLocation::new(10, 1));
        let rendered = render_diagnostic(&error, Some("only one line"));
        assert!(rendered.contains("--> 10:1"));
        assert!(!rendered.contains("only one line"));
    }
}
