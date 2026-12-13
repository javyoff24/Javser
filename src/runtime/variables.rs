use crate::data_structures::JavserValue;
use crate::error_handling::{JavserError, JavserResult, SourceLocation};
use super::RuntimeContext;

/// Execute top-level `let` declarations containing literal values.
/// Execution is transactional: on failure, the supplied context is unchanged.
pub fn execute_variable_declarations(source: &str, context: &mut RuntimeContext) -> JavserResult<usize> {
    let mut candidate = context.clone();
    let mut executed = 0;

    for (line_index, raw_line) in source.lines().enumerate() {
        let line_number = line_index + 1;
        let line = strip_comment(raw_line).trim();
        if line.is_empty() { continue; }

        let declaration = line.strip_prefix("let ").ok_or_else(|| syntax_at("Expected a 'let' variable declaration", line_number))?;
        let (name, initializer) = declaration.split_once(':').ok_or_else(|| syntax_at("Expected ':' after variable name", line_number))?;
        let name = name.trim();
        if name.is_empty() || name.chars().any(char::is_whitespace) {
            return Err(syntax_at("Invalid variable name", line_number));
        }

        let initializer = initializer.trim();
        let (explicit_type, literal) = split_type_and_value(initializer);
        if literal.is_empty() { return Err(syntax_at("Expected a literal value after ':'", line_number)); }

        let value = parse_literal(literal).map_err(|message| {
            JavserError::syntax(message).at(SourceLocation::new(line_number, 1))
        })?;

        if let Some(expected) = explicit_type {
            let valid = match expected {
                "string" => matches!(&value, JavserValue::String(_)),
                "int" => matches!(&value, JavserValue::Int(_)),
                "float" => matches!(&value, JavserValue::Float(_) | JavserValue::Int(_)),
                "bool" => matches!(&value, JavserValue::Bool(_)),
                "null" => matches!(&value, JavserValue::Null),
                other => return Err(JavserError::syntax(format!("Unknown type '{}'", other))
                    .at(SourceLocation::new(line_number, 1))),
            };
            if !valid {
                return Err(JavserError::type_error(format!(
                    "Type mismatch for '{}': expected {}, found {}", name, expected, value.type_name()
                )).at(SourceLocation::new(line_number, 1)));
            }
        }

        candidate.define_variable(name, value)
            .map_err(|error| error.at(SourceLocation::new(line_number, 1)))?;
        executed += 1;
    }

    *context = candidate;
    Ok(executed)
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == char::from(92) { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' { in_string = true; }
        else if ch == '/' && line[index..].starts_with("//") { return &line[..index]; }
    }
    line
}

fn split_type_and_value(initializer: &str) -> (Option<&str>, &str) {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in initializer.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == char::from(92) { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' { in_string = true; }
        else if ch == '=' {
            return (Some(initializer[..index].trim()), initializer[index + 1..].trim());
        }
    }
    (None, initializer)
}

fn parse_literal(source: &str) -> Result<JavserValue, String> {
    match source {
        "true" => return Ok(JavserValue::Bool(true)),
        "false" => return Ok(JavserValue::Bool(false)),
        "null" => return Ok(JavserValue::Null),
        _ => {}
    }
    if source.starts_with('"') {
        if !source.ends_with('"') || source.len() < 2 { return Err("Unterminated string literal".into()); }
        let inner = &source[1..source.len() - 1];
        let mut output = String::new();
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('n') => output.push('\n'),
                    Some('t') => output.push('\t'),
                    Some('"') => output.push('"'),
                    Some('\\') => output.push('\\'),
                    Some(other) => return Err(format!("Unsupported escape sequence '\\{}'", other)),
                    None => return Err("Incomplete escape sequence".into()),
                }
            } else { output.push(ch); }
        }
        return Ok(JavserValue::String(output));
    }
    if let Ok(value) = source.parse::<i64>() { return Ok(JavserValue::Int(value)); }
    if source.contains('.') {
        if let Ok(value) = source.parse::<f64>() {
            if value.is_finite() { return Ok(JavserValue::Float(value)); }
        }
    }
    Err(format!("Expected a string, number, boolean, or null literal; found '{}'", source))
}

fn syntax_at(message: &str, line: usize) -> JavserError {
    JavserError::syntax(message).at(SourceLocation::new(line, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executes_inferred_and_explicit_declarations() {
        let source = "let title: \"Javser\"\nlet count: int = 7\nlet ratio: float = 1.5\nlet active: bool = true\nlet empty: null";
        let mut context = RuntimeContext::new();
        assert_eq!(execute_variable_declarations(source, &mut context).unwrap(), 5);
        assert_eq!(context.get_variable("title").unwrap(), &JavserValue::String("Javser".into()));
        assert_eq!(context.get_variable("count").unwrap(), &JavserValue::Int(7));
        assert_eq!(context.get_variable("ratio").unwrap(), &JavserValue::Float(1.5));
        assert_eq!(context.get_variable("active").unwrap(), &JavserValue::Bool(true));
        assert_eq!(context.get_variable("empty").unwrap(), &JavserValue::Null);
    }

    #[test]
    fn supports_escaped_quotes_and_comment_markers_inside_strings() {
        let mut context = RuntimeContext::new();
        execute_variable_declarations(r#"let text: string = "say \"hi\" // there" // comment"#, &mut context).unwrap();
        assert_eq!(context.get_variable("text").unwrap(), &JavserValue::String("say \"hi\" // there".into()));
    }

    #[test]
    fn rejects_type_mismatch() {
        let mut context = RuntimeContext::new();
        let error = execute_variable_declarations("let age: int = \"old\"", &mut context).unwrap_err();
        assert_eq!(error.code(), "E002");
        assert!(context.get_variable("age").is_err());
    }

    #[test]
    fn rejects_duplicate_names() {
        let mut context = RuntimeContext::new();
        let error = execute_variable_declarations("let x: 1\nlet x: 2", &mut context).unwrap_err();
        assert_eq!(error.code(), "E004");
        assert!(context.get_variable("x").is_err());
    }

    #[test]
    fn rolls_back_all_declarations_when_a_later_line_fails() {
        let mut context = RuntimeContext::new();
        context.define_variable("existing", JavserValue::Int(9)).unwrap();
        let error = execute_variable_declarations("let first: 1\nlet existing: 2", &mut context).unwrap_err();
        assert_eq!(error.code(), "E004");
        assert!(context.get_variable("first").is_err());
        assert_eq!(context.get_variable("existing").unwrap(), &JavserValue::Int(9));
    }

    #[test]
    fn ignores_blank_lines_and_comments() {
        let mut context = RuntimeContext::new();
        assert_eq!(execute_variable_declarations("// header\n\nlet n: 3 // inline", &mut context).unwrap(), 1);
        assert_eq!(context.get_variable("n").unwrap(), &JavserValue::Int(3));
    }
}
