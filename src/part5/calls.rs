use super::functions::parse_functions;
use super::overloading::resolve_overload;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: Vec<String>,
}

/// Finds function calls in source while ignoring declarations, comments and strings.
pub fn parse_function_calls(source: &str) -> Result<Vec<FunctionCall>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut calls = Vec::new();
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    while i < chars.len() {
        let ch = chars[i];
        if in_string {
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == '"' { in_string = false; }
            i += 1;
            continue;
        }
        if ch == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' { i += 1; }
            continue;
        }
        if ch == '"' { in_string = true; i += 1; continue; }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
            let name: String = chars[start..i].iter().collect();
            let mut open = i;
            while open < chars.len() && chars[open].is_whitespace() { open += 1; }
            if chars.get(open) != Some(&'(') { continue; }
            let mut before = start;
            while before > 0 && chars[before - 1].is_whitespace() { before -= 1; }
            let is_declaration = before >= 2 && chars[before - 2..before].iter().collect::<String>() == "fn";
            if is_declaration { i = open + 1; continue; }
            let (arguments, close) = parse_call_arguments(&chars, open)?;
            // Record the current call, then recursively discover calls inside its arguments.
            calls.push(FunctionCall { name, arguments: arguments.clone() });
            for argument in &arguments {
                calls.extend(parse_function_calls(argument)?);
            }
            i = close + 1;
            continue;
        }
        i += 1;
    }
    Ok(calls)
}

fn parse_call_arguments(chars: &[char], open: usize) -> Result<(Vec<String>, usize), String> {
    let mut args = Vec::new();
    let mut start = open + 1;
    let mut i = start;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    while i < chars.len() {
        let ch = chars[i];
        if in_string {
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == '"' { in_string = false; }
            i += 1;
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' | '[' | '{' => depth += 1,
            ')' if depth == 0 => {
                let last: String = chars[start..i].iter().collect();
                if !last.trim().is_empty() { args.push(last.trim().to_string()); }
                else if !args.is_empty() { return Err("Trailing comma in function call".into()); }
                return Ok((args, i));
            }
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                let arg: String = chars[start..i].iter().collect();
                if arg.trim().is_empty() { return Err("Empty argument in function call".into()); }
                args.push(arg.trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    Err("Unclosed function call argument list".into())
}

/// Extracts declaration blocks so standalone call expressions do not get passed to the declaration parser.
pub(crate) fn extract_function_declarations(source: &str) -> Result<String, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut declarations = String::new();
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    while i < chars.len() {
        if chars[i] == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' { i += 1; }
            continue;
        }
        if chars[i] == '"' {
            in_string = !in_string;
            i += 1;
            continue;
        }
        if in_string {
            if escaped { escaped = false; }
            else if chars[i] == '\\' { escaped = true; }
            i += 1;
            continue;
        }
        let is_fn = chars[i..].starts_with(&['f', 'n'])
            && (i == 0 || !(chars[i - 1].is_ascii_alphanumeric() || chars[i - 1] == '_'))
            && chars.get(i + 2).is_some_and(|c| c.is_whitespace());
        if !is_fn { i += 1; continue; }
        let start = i;
        let mut body_open = None;
        let mut j = i + 2;
        let mut paren_depth = 0usize;
        let mut quoted = false;
        let mut slash_comment = false;
        let mut escaped_inner = false;
        while j < chars.len() {
            let c = chars[j];
            if slash_comment { if c == '\n' { slash_comment = false; } j += 1; continue; }
            if quoted {
                if escaped_inner { escaped_inner = false; }
                else if c == '\\' { escaped_inner = true; }
                else if c == '"' { quoted = false; }
                j += 1;
                continue;
            }
            if c == '/' && chars.get(j + 1) == Some(&'/') { slash_comment = true; j += 2; continue; }
            if c == '"' { quoted = true; j += 1; continue; }
            if c == '(' { paren_depth += 1; }
            else if c == ')' { paren_depth = paren_depth.saturating_sub(1); }
            else if c == '{' && paren_depth == 0 { body_open = Some(j); break; }
            j += 1;
        }
        let open = body_open.ok_or_else(|| "Function declaration is missing its body".to_string())?;
        let mut depth = 1usize;
        j = open + 1;
        let mut quoted_body = false;
        let mut escaped_body = false;
        let mut comment_body = false;
        while j < chars.len() && depth > 0 {
            let c = chars[j];
            if comment_body { if c == '\n' { comment_body = false; } j += 1; continue; }
            if quoted_body {
                if escaped_body { escaped_body = false; }
                else if c == '\\' { escaped_body = true; }
                else if c == '"' { quoted_body = false; }
                j += 1;
                continue;
            }
            if c == '/' && chars.get(j + 1) == Some(&'/') { comment_body = true; j += 2; continue; }
            if c == '"' { quoted_body = true; j += 1; continue; }
            if c == '{' { depth += 1; }
            else if c == '}' { depth -= 1; }
            j += 1;
        }
        if depth != 0 { return Err("Unclosed function declaration body".into()); }
        declarations.extend(chars[start..j].iter());
        declarations.push('\n');
        i = j;
    }
    Ok(declarations)
}

/// Checks that every parsed call refers to a declared function and has the right arity.
pub fn validate_function_calls(source: &str) -> Result<Vec<FunctionCall>, String> {
    let declarations = extract_function_declarations(source)?;
    let functions = parse_functions(&declarations)?;
    let calls = parse_function_calls(source)?;
    for call in &calls {
        let same_name = functions.iter().filter(|f| f.name == call.name).count();
        if same_name > 1 {
            resolve_overload(&call.name, &call.arguments, &functions)?;
        } else {
            let function = functions.iter().find(|f| f.name == call.name)
                .ok_or_else(|| format!("Function '{}' is not declared", call.name))?;
            super::defaults::validate_argument_count(&call.name, &function.parameters, call.arguments.len())?;
        }
    }
    Ok(calls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_call() {
        let calls = parse_function_calls("add(10, 20)").unwrap();
        assert_eq!(calls[0].name, "add");
        assert_eq!(calls[0].arguments, vec!["10", "20"]);
    }

    #[test]
    fn parses_nested_calls_and_commas_in_strings() {
        let calls = parse_function_calls("send(join(1, 2), \"a,b\")").unwrap();
        assert_eq!(calls[0].arguments, vec!["join(1, 2)", "\"a,b\""]);
        assert_eq!(calls.iter().map(|call| call.name.as_str()).collect::<Vec<_>>(), vec!["send", "join"]);
    }

    #[test]
    fn ignores_declarations_comments_and_strings() {
        let calls = parse_function_calls("fn go(x: int) {} // go(1)\nlet s = \"go(2)\"").unwrap();
        assert!(calls.is_empty());
    }

    #[test]
    fn validates_argument_count() {
        let source = "fn add(a: int, b: int) -> int { return a + b }\nadd(1, 2)";
        assert_eq!(validate_function_calls(source).unwrap().len(), 1);
        assert!(validate_function_calls("fn add(a: int) {}\nadd()").unwrap_err().contains("expects 1"));
    }

    #[test]
    fn rejects_unknown_function() {
        assert!(validate_function_calls("fn main() {}\nmissing()").unwrap_err().contains("not declared"));
    }

    #[test]
    fn rejects_unclosed_call() {
        assert!(parse_function_calls("run(1, 2").is_err());
    }
}


#[cfg(test)]
mod default_parameter_call_tests {
    use super::*;

    #[test]
    fn allows_omitting_defaulted_arguments() {
        let source = r#"fn greet(name: string, title: string = "Guest") {}
greet("Javy")"#;
        assert!(validate_function_calls(source).is_ok());
    }

    #[test]
    fn accepts_all_arguments_when_defaults_exist() {
        let source = r#"fn greet(name: string, title: string = "Guest") {}
greet("Javy", "Admin")"#;
        assert!(validate_function_calls(source).is_ok());
    }

    #[test]
    fn rejects_omitting_required_arguments() {
        let source = r#"fn greet(name: string, title: string = "Guest") {}
greet()"#;
        assert!(validate_function_calls(source).unwrap_err().contains("expects 1 to 2"));
    }
}


#[cfg(test)]
mod overload_tests {
    use super::*;

    #[test]
    fn resolves_overloaded_calls_by_literal_type() {
        let source = "fn display(value: int) {}\nfn display(value: string) {}\ndisplay(42)\ndisplay(\"Javser\")";
        assert_eq!(validate_function_calls(source).unwrap().len(), 2);
    }

    #[test]
    fn rejects_overloaded_call_without_matching_type() {
        let source = "fn display(value: int) {}\nfn display(value: string) {}\ndisplay(true)";
        assert!(validate_function_calls(source).unwrap_err().contains("No matching overload"));
    }
}


#[cfg(test)]
mod nested_call_tests {
    use super::*;

    #[test]
    fn validates_nested_function_calls() {
        let source = "fn add(a: int, b: int) -> int { return a + b }\\nfn wrap(value: int) {}\\nwrap(add(1, 2))";
        let calls = validate_function_calls(source).unwrap();
        assert_eq!(calls.iter().map(|call| call.name.as_str()).collect::<Vec<_>>(), vec!["wrap", "add"]);
    }

    #[test]
    fn rejects_unknown_function_inside_argument() {
        let source = "fn wrap(value: int) {}\\nwrap(missing(1))";
        assert!(validate_function_calls(source).unwrap_err().contains("missing"));
    }

    #[test]
    fn rejects_wrong_arity_in_nested_call() {
        let source = "fn add(a: int, b: int) -> int { return a + b }\\nfn wrap(value: int) {}\\nwrap(add(1))";
        assert!(validate_function_calls(source).unwrap_err().contains("expects 2"));
    }
}
