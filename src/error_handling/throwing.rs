//! Part 7.4: static validation and Rust-side construction for throw statements.

use super::JavserError;

/// A validated source-level throw statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThrowStatement {
    /// Literal message or identifier supplied to throw.
    pub expression: String,
    pub line: usize,
}

/// Validate throw statements with a string message or error variable.
/// This validates syntax shape only; it does not execute source code.
pub fn validate_throw(source: &str) -> Result<Vec<ThrowStatement>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut statements = Vec::new();
    let mut index = 0;

    while index < chars.len() {
        if starts_comment(&chars, index) {
            index = skip_line(&chars, index);
            continue;
        }
        if chars[index] == '"' || chars[index] == '\'' {
            index = skip_string(&chars, index)?;
            continue;
        }
        if is_word_at(&chars, index, "throw") {
            let start = index;
            index += 5;
            index = skip_space_and_comments(&chars, index);
            let expression_start = index;

            if chars.get(index) == Some(&'"') {
                index = skip_string(&chars, index)?;
            } else {
                if !chars.get(index).is_some_and(|c| c.is_ascii_alphabetic() || *c == '_') {
                    return Err(format!("Expected a string message or error variable after throw at line {}", line_at(&chars, start)));
                }
                index += 1;
                while chars.get(index).is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_') {
                    index += 1;
                }
            }

            let expression: String = chars[expression_start..index].iter().collect();
            let after = skip_space_and_comments(&chars, index);
            if after < chars.len() && chars[after] != '\n' && chars[after] != ';' && chars[after] != '}' {
                return Err(format!("Unexpected content after throw expression at line {}", line_at(&chars, after)));
            }
            statements.push(ThrowStatement { expression, line: line_at(&chars, start) });
            index = after;
            continue;
        }
        index += 1;
    }
    Ok(statements)
}

/// Construct the structured runtime error represented by a throw message.
/// The caller decides where and when to propagate this error.
pub fn throw_error(message: impl Into<String>) -> JavserError {
    JavserError::runtime(message)
}

fn is_word_char(ch: char) -> bool { ch.is_ascii_alphanumeric() || ch == '_' }

fn is_word_at(chars: &[char], index: usize, word: &str) -> bool {
    let end = index + word.len();
    if end > chars.len() || chars[index..end].iter().collect::<String>() != word { return false; }
    (index == 0 || !is_word_char(chars[index - 1]))
        && (end == chars.len() || !is_word_char(chars[end]))
}

fn starts_comment(chars: &[char], index: usize) -> bool {
    chars.get(index) == Some(&'/') && chars.get(index + 1) == Some(&'/')
}

fn skip_line(chars: &[char], mut index: usize) -> usize {
    while index < chars.len() && chars[index] != '\n' { index += 1; }
    index
}

fn skip_string(chars: &[char], start: usize) -> Result<usize, String> {
    let quote = chars[start];
    let mut index = start + 1;
    while index < chars.len() {
        if chars[index] == '\\' { index = (index + 2).min(chars.len()); continue; }
        if chars[index] == quote { return Ok(index + 1); }
        index += 1;
    }
    Err(format!("Unterminated string at line {}", line_at(chars, start)))
}

fn skip_space_and_comments(chars: &[char], mut index: usize) -> usize {
    loop {
        while chars.get(index).is_some_and(|c| *c == ' ' || *c == '\t' || *c == '\r') { index += 1; }
        if starts_comment(chars, index) { index = skip_line(chars, index); continue; }
        return index;
    }
}

fn line_at(chars: &[char], index: usize) -> usize {
    chars[..index.min(chars.len())].iter().filter(|c| **c == '\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error_handling::ErrorKind;

    #[test]
    fn validates_string_throw() {
        let result = validate_throw("throw \"something failed\"\n").unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].expression, "\"something failed\"");
        assert_eq!(result[0].line, 1);
    }

    #[test]
    fn validates_throw_with_error_variable() {
        let result = validate_throw("throw previous_error").unwrap();
        assert_eq!(result[0].expression, "previous_error");
    }

    #[test]
    fn finds_multiple_throw_statements() {
        let result = validate_throw("throw \"first\"\nthrow second").unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[1].line, 2);
    }

    #[test]
    fn rejects_missing_or_invalid_throw_expression() {
        assert!(validate_throw("throw").unwrap_err().contains("Expected a string"));
        assert!(validate_throw("throw 42").unwrap_err().contains("Expected a string"));
        assert!(validate_throw("throw \"bad\" + other").unwrap_err().contains("Unexpected content"));
    }

    #[test]
    fn ignores_throw_inside_comments_and_strings() {
        let source = "// throw fake\nlet text = \"throw nope\"\nthrow \"real\"";
        assert_eq!(validate_throw(source).unwrap().len(), 1);
    }

    #[test]
    fn creates_a_runtime_error_from_throw_message() {
        let error = throw_error("request failed");
        assert_eq!(error.kind(), &ErrorKind::Runtime);
        assert_eq!(error.message(), "request failed");
        assert_eq!(error.code(), "E003");
    }
}
