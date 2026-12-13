use crate::data_structures::JavserValue;
use crate::error_handling::{JavserError, JavserResult};
use crate::functions::{parse_functions, Function};

use super::{execute_function_call, execute_loops, to_display_string, RuntimeContext};

/// Summary returned after executing a complete Javser source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionReport {
    pub declarations_executed: usize,
    pub function_calls: usize,
    pub function_results: Vec<String>,
}

/// Execute a Javser program using `fn main()` as its entry point when present.
///
/// The runner composes the existing variable, conditional, loop, expression,
/// and function-call runtime layers. Function calls are currently standalone
/// statements at the entry-point's top level; function bodies support the
/// statement subset implemented by the function runtime.
pub fn execute_program(source: &str, context: &mut RuntimeContext) -> JavserResult<ExecutionReport> {
    let (function_source, top_level_source) = extract_functions(source)?;
    let functions = if function_source.trim().is_empty() {
        Vec::new()
    } else {
        parse_functions(&function_source).map_err(JavserError::syntax)?
    };

    let entry_body = functions.iter().find(|function| function.name == "main")
        .map(|function| function.body.as_str());

    let program = entry_body.unwrap_or(top_level_source.as_str());
    execute_statements(program, &function_source, context)
}

fn execute_statements(
    source: &str,
    function_source: &str,
    context: &mut RuntimeContext,
) -> JavserResult<ExecutionReport> {
    let mut report = ExecutionReport {
        declarations_executed: 0,
        function_calls: 0,
        function_results: Vec::new(),
    };
    let mut pending = String::new();
    let mut brace_depth = 0usize;

    for (line_number, line) in source.lines().enumerate() {
        let clean = strip_comment(line).trim();
        if clean.is_empty() {
            pending.push_str(line);
            pending.push('\n');
            continue;
        }

        if let Some((name, arguments)) = parse_call_statement(clean) {
            if brace_depth != 0 {
                return Err(JavserError::syntax(
                    "Function calls inside if/loop blocks are not supported by this runner yet",
                ).at(crate::error_handling::SourceLocation::new(line_number + 1, 1)));
            }
            if !pending.trim().is_empty() {
                report.declarations_executed += execute_loops(&pending, context)?;
                pending.clear();
            }
            if function_source.trim().is_empty() {
                return Err(JavserError::with_kind(
                    crate::error_handling::ErrorKind::Name,
                    format!("Function '{}' is not declared", name),
                ));
            }
            let result = execute_function_call(function_source, &name, &arguments, context)?;
            report.function_calls += 1;
            if result != JavserValue::Null {
                report.function_results.push(to_display_string(&result)?);
            }
            continue;
        }

        brace_depth = brace_depth.saturating_add(count_braces(clean).0);
        brace_depth = brace_depth.saturating_sub(count_braces(clean).1);
        pending.push_str(line);
        pending.push('\n');
    }

    if !pending.trim().is_empty() {
        report.declarations_executed += execute_loops(&pending, context)?;
    }
    Ok(report)
}

fn extract_functions(source: &str) -> JavserResult<(String, String)> {
    let mut functions = String::new();
    let mut executable = String::new();
    let mut lines = source.split_inclusive('\n').peekable();
    let mut line_number = 0usize;

    while let Some(line) = lines.next() {
        line_number += 1;
        if !line.trim_start().starts_with("fn ") {
            executable.push_str(line);
            continue;
        }

        let start_line = line_number;
        let mut block = String::from(line);
        let mut state = ScanState::default();
        let mut complete = scan_function_chunk(line, &mut state);

        while !complete {
            let next = lines.next().ok_or_else(|| {
                JavserError::syntax(format!("Unclosed function declaration starting at line {}", start_line))
            })?;
            line_number += 1;
            block.push_str(next);
            complete = scan_function_chunk(next, &mut state);
        }
        functions.push_str(&block);
        functions.push('\n');
    }

    Ok((functions, executable))
}

#[derive(Default)]
struct ScanState {
    depth: usize,
    opened: bool,
    in_string: bool,
    escaped: bool,
    in_comment: bool,
}

fn scan_function_chunk(line: &str, state: &mut ScanState) -> bool {
    for ch in line.chars() {
        if state.in_comment {
            if ch == '\n' { state.in_comment = false; }
            continue;
        }
        if state.in_string {
            if state.escaped { state.escaped = false; }
            else if ch == char::from(92) { state.escaped = true; }
            else if ch == '"' { state.in_string = false; }
            continue;
        }
        if ch == '/' && !state.opened {
            // Comments before the function's opening brace are harmless.
            state.in_comment = true;
            continue;
        }
        match ch {
            '"' => state.in_string = true,
            '{' => { state.opened = true; state.depth += 1; }
            '}' if state.opened => {
                state.depth = state.depth.saturating_sub(1);
                if state.depth == 0 { return true; }
            }
            _ => {}
        }
    }
    false
}

fn parse_call_statement(line: &str) -> Option<(String, Vec<String>)> {
    let open = line.find('(')?;
    if !line.ends_with(')') { return None; }
    let name = line[..open].trim();
    if !valid_identifier(name) { return None; }
    let inner = &line[open + 1..line.len() - 1];
    let mut args = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for (index, ch) in inner.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == char::from(92) { escaped = true; }
            else if ch == '"' { in_string = false; }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' => depth += 1,
            ')' => depth = depth.checked_sub(1)?,
            ',' if depth == 0 => {
                let arg = inner[start..index].trim();
                if arg.is_empty() { return None; }
                args.push(arg.to_string());
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() { args.push(tail.to_string()); }
    else if !args.is_empty() { return None; }
    Some((name.to_string(), args))
}

fn count_braces(line: &str) -> (usize, usize) {
    let mut opens = 0;
    let mut closes = 0;
    let mut in_string = false;
    let mut escaped = false;
    for ch in line.chars() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == char::from(92) { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else {
            match ch {
                '"' => in_string = true,
                '{' => opens += 1,
                '}' => closes += 1,
                _ => {}
            }
        }
    }
    (opens, closes)
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if ch == char::from(92) { escaped = true; }
            else if ch == '"' { in_string = false; }
        } else if ch == '"' {
            in_string = true;
        } else if ch == '/' && line[index..].starts_with("//") {
            return &line[..index];
        }
    }
    line
}

fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(ch) if ch.is_ascii_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_main_with_variables_conditions_and_loops() {
        let source = r#"
fn main() {
    let total: int = 0
    for i from 1 to 4 {
        total += i
    }
    if total == 10 {
        let finished: bool = true
    }
}
"#;
        let mut context = RuntimeContext::new();
        let report = execute_program(source, &mut context).unwrap();
        assert_eq!(report.declarations_executed, 2);
        assert_eq!(context.get_variable("total").unwrap(), &JavserValue::Int(10));
    }

    #[test]
    fn executes_top_level_function_calls_and_returns_results() {
        let source = r#"
fn add(a: int, b: int) -> int {
    return a + b
}
fn main() {
    let base: int = 5
    add(base, 7)
}
"#;
        let report = execute_program(source, &mut RuntimeContext::new()).unwrap();
        assert_eq!(report.function_calls, 1);
        assert_eq!(report.function_results, vec!["12"]);
    }

    #[test]
    fn executes_a_file_without_an_explicit_main_function() {
        let source = "let answer: int = 40\nanswer += 2\n";
        let mut context = RuntimeContext::new();
        let report = execute_program(source, &mut context).unwrap();
        assert_eq!(report.declarations_executed, 1);
        assert_eq!(context.get_variable("answer").unwrap(), &JavserValue::Int(42));
    }

    #[test]
    fn rejects_function_calls_nested_inside_control_blocks_for_now() {
        let source = "fn ping() -> int { return 1 }\nfn main() {\nif true {\n ping()\n}\n}";
        assert!(execute_program(source, &mut RuntimeContext::new()).is_err());
    }
}
