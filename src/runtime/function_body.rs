use crate::data_structures::JavserValue;
use crate::error_handling::{JavserError, JavserResult};
use super::{evaluate_runtime_expression, RuntimeContext, RuntimeValue};

/// Execute the supported statements in a function body until the first return.
/// Each standalone opening brace creates a lexical scope; each closing brace exits it.
pub(crate) fn execute_function_body(
    body: &str,
    context: &mut RuntimeContext,
) -> JavserResult<RuntimeValue> {
    let mut scopes = 0usize;
    for (line_number, raw) in body.lines().enumerate() {
        let line = strip_comment(raw).trim();
        if line.is_empty() { continue; }

        if line == "{" {
            context.push_scope();
            scopes += 1;
            continue;
        }
        if line == "}" {
            if scopes == 0 {
                return Err(at_line("Unexpected closing scope", line_number + 1));
            }
            context.pop_scope()?;
            scopes -= 1;
            continue;
        }
        if line.ends_with('{') || line.starts_with('}') {
            return Err(at_line(
                "Part 8.8 supports standalone lexical braces only; control-flow blocks are not executed inside functions yet",
                line_number + 1,
            ));
        }

        if let Some(expression) = line.strip_prefix("return")
            .filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
        {
            let expression = expression.trim();
            if expression.is_empty() {
                return Err(at_line("Return requires an expression", line_number + 1));
            }
            let value = evaluate_runtime_expression(expression, context)
                .map_err(|error| error.at(crate::error_handling::SourceLocation::new(line_number + 1, 1)))?;
            for _ in 0..scopes {
                context.pop_scope()?;
            }
            return Ok(value);
        }

        if line.starts_with("let ") {
            execute_local_declaration(line, context)
                .map_err(|error| error.at(crate::error_handling::SourceLocation::new(line_number + 1, 1)))?;
            continue;
        }

        if is_assignment(line) {
            execute_local_assignment(line, context)
                .map_err(|error| error.at(crate::error_handling::SourceLocation::new(line_number + 1, 1)))?;
            continue;
        }

        return Err(at_line(
            "Unsupported statement in function body for Part 8.8",
            line_number + 1,
        ));
    }

    if scopes != 0 {
        return Err(JavserError::syntax("Unclosed lexical scope in function body"));
    }
    Ok(RuntimeValue::Null)
}

fn execute_local_declaration(line: &str, context: &mut RuntimeContext) -> JavserResult<()> {
    let rest = line.strip_prefix("let ").ok_or_else(|| JavserError::syntax("Expected let declaration"))?;
    let (name, declaration) = rest.split_once(':')
        .ok_or_else(|| JavserError::syntax("Expected ':' after local variable name"))?;
    let name = name.trim();
    if !valid_identifier(name) {
        return Err(JavserError::syntax("Invalid local variable name"));
    }

    let (declared_type, expression) = if let Some((ty, expr)) = split_once_outside_string(declaration, '=') {
        (Some(ty.trim()), expr.trim())
    } else {
        (None, declaration.trim())
    };
    if expression.is_empty() {
        return Err(JavserError::syntax("Expected a value for local variable"));
    }
    let value = evaluate_runtime_expression(expression, context)?;
    if let Some(expected) = declared_type {
        validate_type(expected, &value)?;
    }
    context.define_variable(name, value)
}

fn execute_local_assignment(line: &str, context: &mut RuntimeContext) -> JavserResult<()> {
    let (position, operator) = find_assignment(line)
        .ok_or_else(|| JavserError::syntax("Invalid assignment"))?;
    let name = line[..position].trim();
    if !valid_identifier(name) {
        return Err(JavserError::syntax("Invalid assignment target"));
    }
    let rhs = line[position + operator.len()..].trim();
    if rhs.is_empty() { return Err(JavserError::syntax("Expected expression after assignment")); }
    let expression = if operator == "=" {
        rhs.to_string()
    } else {
        format!("{} {} ({})", name, &operator[..1], rhs)
    };
    let value = evaluate_runtime_expression(&expression, context)?;
    context.assign_variable(name, value)
}

fn validate_type(expected: &str, value: &JavserValue) -> JavserResult<()> {
    let actual = value.type_name();
    if actual == expected || (expected == "float" && actual == "int") {
        Ok(())
    } else {
        Err(JavserError::type_error(format!(
            "Expected local variable type '{}', received '{}'", expected, actual
        )))
    }
}

fn split_once_outside_string(source: &str, delimiter: char) -> Option<(&str, &str)> {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in source.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == char::from(92) { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' { in_string = true; }
        else if ch == delimiter { return Some((&source[..index], &source[index + ch.len_utf8()..])); }
    }
    None
}

fn find_assignment(line: &str) -> Option<(usize, &'static str)> {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == char::from(92) { escaped = true; }
            else if ch == '"' { in_string = false; }
            continue;
        }
        if ch == '"' { in_string = true; continue; }
        for op in ["+=", "-=", "*=", "/=", "%=", "="] {
            if line[index..].starts_with(op) {
                if op == "=" && (line[index..].starts_with("==") || line[index..].starts_with("!=") || line[index..].starts_with(">=") || line[index..].starts_with("<=")) { continue; }
                return Some((index, op));
            }
        }
    }
    None
}

fn is_assignment(line: &str) -> bool {
    find_assignment(line).is_some()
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

fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(ch) if ch.is_ascii_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn at_line(message: &str, line: usize) -> JavserError {
    JavserError::syntax(message).at(crate::error_handling::SourceLocation::new(line, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_before_later_statements() {
        let body = "let local: int = 5\nreturn local * 2\nlocal = 99";
        let mut context = RuntimeContext::new();
        context.push_scope();
        assert_eq!(execute_function_body(body, &mut context).unwrap(), RuntimeValue::Int(10));
        context.pop_scope().unwrap();
        assert!(context.get_variable("local").is_err());
    }

    #[test]
    fn local_declarations_and_assignments_work() {
        let body = "let total: int = 4\ntotal += 3\nreturn total";
        assert_eq!(execute_function_body(body, &mut RuntimeContext::new()).unwrap(), RuntimeValue::Int(7));
    }

    #[test]
    fn nested_scope_shadows_and_restores_outer_name() {
        let body = "let value: int = 1\n{\nlet value: int = 2\n}\nreturn value";
        assert_eq!(execute_function_body(body, &mut RuntimeContext::new()).unwrap(), RuntimeValue::Int(1));
    }

    #[test]
    fn inner_scope_cannot_leak_local_variables() {
        let body = "{\nlet hidden: int = 9\n}\nreturn hidden";
        assert_eq!(execute_function_body(body, &mut RuntimeContext::new()).unwrap_err().code(), "E003");
    }

    #[test]
    fn rejects_duplicate_local_declarations_in_same_scope() {
        let body = "let item: int = 1\nlet item: int = 2";
        assert_eq!(execute_function_body(body, &mut RuntimeContext::new()).unwrap_err().code(), "E004");
    }

    #[test]
    fn rejects_local_type_mismatch() {
        let body = "let item: string = 10\nreturn item";
        assert_eq!(execute_function_body(body, &mut RuntimeContext::new()).unwrap_err().code(), "E002");
    }
}
