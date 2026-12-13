use std::collections::HashMap;
use crate::operators::{evaluate, Value};

pub fn evaluate_condition(expression: &str, variables: &HashMap<String, Value>) -> Result<bool, String> {
    match evaluate(expression, variables)? {
        Value::Bool(value) => Ok(value),
        _ => Err("An if condition must evaluate to bool".into()),
    }
}

pub fn validate_conditions(source: &str) -> Result<(), String> {
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;

    for (index, line) in source.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("if ") {
            validate_header(rest, "if", line_no)?;
        } else if let Some(rest) = trimmed.strip_prefix("else if ") {
            validate_header(rest, "else if", line_no)?;
        } else if trimmed.starts_with("else") && trimmed != "else {" && trimmed != "else{" {
            return Err(format!("Invalid else block header at line {}", line_no));
        }

        for ch in line.chars() {
            if in_string {
                if escaped { escaped = false; }
                else if ch == '\\' { escaped = true; }
                else if ch == '"' { in_string = false; }
                continue;
            }
            match ch {
                '"' => in_string = true,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth < 0 { return Err(format!("Unexpected closing brace at line {}", line_no)); }
                }
                _ => {}
            }
        }
    }
    if in_string { return Err("Unterminated string".into()); }
    if depth != 0 { return Err(format!("Unbalanced braces: {} block(s) not closed", depth)); }
    Ok(())
}

fn validate_header(rest: &str, keyword: &str, line: usize) -> Result<(), String> {
    let Some(position) = rest.rfind('{') else {
        return Err(format!("Expected '{{' after {} condition at line {}", keyword, line));
    };
    if !rest[position + 1..].trim().is_empty() || rest[..position].trim().is_empty() {
        return Err(format!("Malformed {} condition at line {}", keyword, line));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_boolean_conditions() {
        assert!(evaluate_condition("18 >= 18 and true", &HashMap::new()).unwrap());
        assert!(!evaluate_condition("10 < 5", &HashMap::new()).unwrap());
    }

    #[test]
    fn rejects_non_boolean_results() {
        assert!(evaluate_condition("42", &HashMap::new()).is_err());
    }

    #[test]
    fn validates_nested_blocks() {
        assert!(validate_conditions("if true {\n if 2 > 1 {\n }\n} else {\n}").is_ok());
    }

    #[test]
    fn rejects_unclosed_blocks() {
        assert!(validate_conditions("if true {").is_err());
    }

    #[test]
    fn rejects_missing_condition() {
        assert!(validate_conditions("if {\n}").is_err());
    }
}
