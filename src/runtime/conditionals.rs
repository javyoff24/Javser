use std::collections::HashMap;

use crate::data_structures::JavserValue;
use crate::error_handling::{JavserError, JavserResult, SourceLocation};
use crate::operators::{evaluate, Value as ExpressionValue};
use super::{execute_variable_declarations, RuntimeContext};

/// Execute if / else-if / else statements and literal variable declarations
/// inside the selected branch. Each branch has its own lexical scope.
pub fn execute_conditionals(source: &str, context: &mut RuntimeContext) -> JavserResult<usize> {
    crate::conditions::validate_conditions(source)
        .map_err(|message| JavserError::syntax(message))?;
    let normalized = normalize_else_lines(source);
    let lines: Vec<&str> = normalized.lines().collect();
    let (count, next) = execute_block(&lines, 0, context, false)?;
    if next != lines.len() {
        return Err(JavserError::syntax("Unexpected closing brace"));
    }
    Ok(count)
}

fn execute_block(
    lines: &[&str],
    mut index: usize,
    context: &mut RuntimeContext,
    stop_at_brace: bool,
) -> JavserResult<(usize, usize)> {
    let mut executed = 0;
    while index < lines.len() {
        let line = strip_comment(lines[index]).trim();
        if line.is_empty() { index += 1; continue; }
        if line == "}" {
            if stop_at_brace { return Ok((executed, index + 1)); }
            return Err(at_line("Unexpected closing brace", index + 1));
        }

        if let Some(condition) = header_condition(line, "if") {
            let (branches, next) = parse_if_chain(lines, index)?;
            let mut selected: Option<&[&str]> = None;
            for (branch_condition, body) in branches {
                let matches = match branch_condition {
                    Some(expression) => evaluate_branch(&expression, context)
                        .map_err(|error| error.at(SourceLocation::new(index + 1, 1)))?,
                    None => true,
                };
                if matches { selected = Some(body); break; }
            }
            if let Some(body) = selected {
                context.push_scope();
                let result = execute_block(body, 0, context, false);
                let pop_result = context.pop_scope();
                let (branch_count, branch_next) = result?;
                pop_result?;
                if branch_next != body.len() {
                    return Err(at_line("Malformed conditional branch", index + 1));
                }
                executed += branch_count;
            }
            let _ = condition;
            index = next;
            continue;
        }

        if line.starts_with("else") {
            return Err(at_line("Unexpected else without a matching if", index + 1));
        }

        executed += execute_variable_declarations(lines[index], context)
            .map_err(|error| error.at(SourceLocation::new(index + 1, 1)))?;
        index += 1;
    }
    if stop_at_brace { return Err(JavserError::syntax("Unclosed conditional block")); }
    Ok((executed, index))
}

fn parse_if_chain<'a>(
    lines: &'a [&'a str],
    start: usize,
) -> JavserResult<(Vec<(Option<String>, &'a [&'a str])>, usize)> {
    let mut branches: Vec<(Option<String>, &'a [&'a str])> = Vec::new();
    let mut cursor = start;
    loop {
        let header = strip_comment(lines.get(cursor).copied().unwrap_or("")).trim();
        let condition = if let Some(value) = header_condition(header, "if") {
            Some(value.to_string())
        } else if let Some(value) = header_condition(header, "else if") {
            Some(value.to_string())
        } else if header == "else {" || header == "else{" {
            None
        } else {
            break;
        };

        let body_start = cursor + 1;
        let mut depth = 1usize;
        let mut end = body_start;
        while end < lines.len() && depth > 0 {
            let clean = strip_comment(lines[end]);
            let (opens, closes) = brace_counts(clean);
            depth = depth.saturating_add(opens);
            if closes > depth { return Err(at_line("Unexpected closing brace", end + 1)); }
            depth -= closes;
            if depth == 0 { break; }
            end += 1;
        }
        if depth != 0 { return Err(at_line("Unclosed conditional block", cursor + 1)); }
        branches.push((condition, &lines[body_start..end]));
        cursor = end + 1;
        if cursor >= lines.len() { break; }
        let next = strip_comment(lines[cursor]).trim();
        if !next.starts_with("else") { break; }
    }
    if branches.is_empty() { return Err(at_line("Expected if statement", start + 1)); }
    Ok((branches, cursor))
}

fn normalize_else_lines(source: &str) -> String {
    let mut output = String::new();
    for line in source.lines() {
        let mut in_string = false;
        let mut escaped = false;
        let mut split_at = None;
        for (index, ch) in line.char_indices() {
            if in_string {
                if escaped { escaped = false; }
                else if ch == char::from(92) { escaped = true; }
                else if ch == '"' { in_string = false; }
            } else if ch == '"' {
                in_string = true;
            } else if ch == '}' {
                let tail = line[index + 1..].trim_start();
                if tail == "else {" || tail.starts_with("else if ") {
                    split_at = Some(index + 1);
                    break;
                }
            }
        }
        if let Some(index) = split_at {
            output.push_str(&line[..index]);
            output.push('\n');
            output.push_str(line[index..].trim_start());
        } else {
            output.push_str(line);
        }
        output.push('\n');
    }
    output
}

fn header_condition<'a>(line: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(keyword)?.trim_start();
    let brace = rest.rfind('{')?;
    if !rest[brace + 1..].trim().is_empty() { return None; }
    let expression = rest[..brace].trim();
    if expression.is_empty() { None } else { Some(expression) }
}

fn evaluate_branch(expression: &str, context: &RuntimeContext) -> JavserResult<bool> {
    let mut variables: HashMap<String, ExpressionValue> = HashMap::new();
    for name in context.visible_variable_names() {
        let value = context.get_variable(&name)?;
        let converted = match value {
            JavserValue::String(v) => ExpressionValue::String(v.clone()),
            JavserValue::Int(v) => ExpressionValue::Int(*v),
            JavserValue::Float(v) => ExpressionValue::Float(*v),
            JavserValue::Bool(v) => ExpressionValue::Bool(*v),
            _ => return Err(JavserError::type_error(format!(
                "Value '{}' of type {} cannot be used in conditions yet", name, value.type_name()
            ))),
        };
        variables.insert(name, converted);
    }
    match evaluate(expression, &variables).map_err(JavserError::runtime)? {
        ExpressionValue::Bool(value) => Ok(value),
        _ => Err(JavserError::type_error("An if condition must evaluate to bool")),
    }
}

fn brace_counts(line: &str) -> (usize, usize) {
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
        } else if ch == '"' { in_string = true; }
        else if ch == '/' && line[index..].starts_with("//") { return &line[..index]; }
    }
    line
}

fn at_line(message: &str, line: usize) -> JavserError {
    JavserError::syntax(message).at(SourceLocation::new(line, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executes_only_the_true_branch() {
        let source = "let age: 20\nif age >= 18 {\n let access: true\n} else {\n let access: false\n}";
        let mut context = RuntimeContext::new();
        assert_eq!(execute_conditionals(source, &mut context).unwrap(), 2);
        assert!(context.get_variable("access").is_err());
    }

    #[test]
    fn executes_else_if_branch_when_first_is_false() {
        let source = "let score: 75\nif score >= 90 {\n let grade: \"A\"\n} else if score >= 70 {\n let grade: \"B\"\n} else {\n let grade: \"C\"\n}";
        let mut context = RuntimeContext::new();
        assert_eq!(execute_conditionals(source, &mut context).unwrap(), 2);
    }

    #[test]
    fn skips_all_branches_when_no_else_matches() {
        let mut context = RuntimeContext::new();
        assert_eq!(execute_conditionals("if false {\n let x: 1\n}", &mut context).unwrap(), 0);
    }

    #[test]
    fn evaluates_nested_conditionals() {
        let source = "let enabled: true\nif enabled {\n if 3 > 2 {\n  let done: true\n }\n}";
        let mut context = RuntimeContext::new();
        assert_eq!(execute_conditionals(source, &mut context).unwrap(), 2);
    }

    #[test]
    fn rejects_non_boolean_conditions() {
        let error = execute_conditionals("if 12 {\n let x: 1\n}", &mut RuntimeContext::new()).unwrap_err();
        assert_eq!(error.code(), "E002");
    }
}
