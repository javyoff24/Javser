use std::collections::HashSet;
use super::functions::parse_functions;

/// Validates local variable declarations inside each function.
/// Parameters belong to the function's outer scope. Nested blocks may shadow
/// outer names, but a name cannot be declared twice in the same scope.
pub fn validate_local_scopes(source: &str) -> Result<(), String> {
    let functions = parse_functions(source)?;
    for function in functions {
        let mut scopes: Vec<HashSet<String>> = vec![
            function.parameters.iter().map(|parameter| parameter.name.clone()).collect()
        ];

        for (line_index, raw_line) in function.body.lines().enumerate() {
            let line = strip_line_comment(raw_line);
            let trimmed = line.trim();

            let opens = count_braces(trimmed, '{');
            for _ in 0..opens { scopes.push(HashSet::new()); }

            if let Some(name) = declared_variable_name(trimmed) {
                let current = scopes.last_mut().expect("function scope always exists");
                if !current.insert(name.clone()) {
                    return Err(format!(
                        "Variable '{}' is already declared in this scope in function '{}' at body line {}",
                        name, function.name, line_index + 1
                    ));
                }
            }

            let closes = count_braces(trimmed, '}');
            for _ in 0..closes {
                if scopes.len() > 1 { scopes.pop(); }
            }
        }
    }
    Ok(())
}

fn declared_variable_name(line: &str) -> Option<String> {
    let rest = line.strip_prefix("let ")?;
    let name: String = rest.chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
        .collect();
    if name.is_empty() || !name.chars().next()?.is_ascii_alphabetic() && !name.starts_with('_') {
        return None;
    }
    Some(name)
}

fn strip_line_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    let chars: Vec<char> = line.chars().collect();
    for i in 0..chars.len() {
        let ch = chars[i];
        if in_string {
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' {
            in_string = true;
        } else if ch == '/' && chars.get(i + 1) == Some(&'/') {
            return &line[..chars[..i].iter().map(|c| c.len_utf8()).sum()];
        }
    }
    line
}

fn count_braces(line: &str, target: char) -> usize {
    let mut count = 0;
    let mut in_string = false;
    let mut escaped = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if in_string {
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '/' && chars.get(i + 1) == Some(&'/') {
            break;
        } else if ch == '"' {
            in_string = true;
        } else if ch == target {
            count += 1;
        }
        i += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameters_and_function_body_share_scope() {
        let source = "fn greet(name: string) { let name: string = \"Other\" }";
        assert!(validate_local_scopes(source).unwrap_err().contains("already declared"));
    }

    #[test]
    fn rejects_duplicate_in_same_scope() {
        let source = "fn main() { let count: int = 1\nlet count: int = 2 }";
        assert!(validate_local_scopes(source).unwrap_err().contains("already declared"));
    }

    #[test]
    fn allows_shadowing_in_nested_block() {
        let source = "fn main() { let count: int = 1\nif true { let count: int = 2 } }";
        assert!(validate_local_scopes(source).is_ok());
    }

    #[test]
    fn allows_same_name_in_separate_functions() {
        let source = "fn first() { let value: int = 1 } fn second() { let value: int = 2 }";
        assert!(validate_local_scopes(source).is_ok());
    }

    #[test]
    fn ignores_braces_and_let_text_inside_strings_and_comments() {
        let source = "fn main() { let text: string = \"{ let fake: 1 }\" // let hidden: 2\n}";
        assert!(validate_local_scopes(source).is_ok());
    }
}
