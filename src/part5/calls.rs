use super::functions::{parse_functions, Function};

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
            calls.push(FunctionCall { name, arguments });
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

/// Checks that every parsed call refers to a declared function and has the right arity.
pub fn validate_function_calls(source: &str) -> Result<Vec<FunctionCall>, String> {
    let functions = parse_functions(source)?;
    let calls = parse_function_calls(source)?;
    for call in &calls {
        let function: &Function = functions.iter().find(|f| f.name == call.name)
            .ok_or_else(|| format!("Function '{}' is not declared", call.name))?;
        if call.arguments.len() != function.parameters.len() {
            return Err(format!(
                "Function '{}' expects {} argument(s), received {}",
                call.name, function.parameters.len(), call.arguments.len()
            ));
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
