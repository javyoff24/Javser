use std::collections::HashMap;

use crate::data_structures::JavserValue;
use crate::error_handling::{JavserError, JavserResult, SourceLocation};
use crate::operators::{evaluate, Value as ExpressionValue};
use super::{execute_variable_declarations, RuntimeContext, RuntimeValue};

const MAX_RUNTIME_LOOP_ITERATIONS: usize = crate::loops::MAX_LOOP_ITERATIONS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    Normal,
    Break,
    Continue,
}

/// Execute loop statements and literal declarations in their bodies.
pub fn execute_loops(source: &str, context: &mut RuntimeContext) -> JavserResult<usize> {
    crate::loops::validate_loops(source).map_err(JavserError::syntax)?;
    let normalized = normalize_else_lines(source);
    crate::conditions::validate_conditions(&normalized).map_err(JavserError::syntax)?;
    let lines: Vec<&str> = normalized.lines().collect();
    let (count, next, flow) = execute_block(&lines, 0, context, false)?;
    if next != lines.len() {
        return Err(JavserError::syntax("Unexpected closing brace"));
    }
    match flow {
        Flow::Normal => Ok(count),
        Flow::Break => Err(JavserError::syntax("'break' used outside a loop")),
        Flow::Continue => Err(JavserError::syntax("'continue' used outside a loop")),
    }
}

fn execute_block(
    lines: &[&str],
    mut index: usize,
    context: &mut RuntimeContext,
    in_loop: bool,
) -> JavserResult<(usize, usize, Flow)> {
    let mut executed = 0usize;
    while index < lines.len() {
        let line = strip_comment(lines[index]).trim();
        if line.is_empty() { index += 1; continue; }
        if line == "}" { return Ok((executed, index + 1, Flow::Normal)); }
        if let Some(condition) = header_condition(line, "if") {
            let (branches, next) = parse_if_chain(lines, index)?;
            let mut selected: Option<&[&str]> = None;
            for (branch_condition, body) in branches {
                let matches = match branch_condition {
                    Some(expression) => evaluate_condition(&expression, context)
                        .map_err(|error| error.at(SourceLocation::new(index + 1, 1)))?,
                    None => true,
                };
                if matches { selected = Some(body); break; }
            }
            if let Some(body) = selected {
                context.push_scope();
                let result = execute_block(body, 0, context, in_loop);
                let pop = context.pop_scope();
                let (body_count, _, flow) = result?;
                pop?;
                executed += body_count;
                if flow != Flow::Normal { return Ok((executed, next, flow)); }
            }
            let _ = condition;
            index = next;
            continue;
        }

        if line == "break" {
            if !in_loop { return Err(at_line("'break' used outside a loop", index + 1)); }
            return Ok((executed, index + 1, Flow::Break));
        }
        if line == "continue" {
            if !in_loop { return Err(at_line("'continue' used outside a loop", index + 1)); }
            return Ok((executed, index + 1, Flow::Continue));
        }

        if let Some(header) = line.strip_prefix("for ") {
            let (name, start, end, step) = parse_for_header(header, index + 1, context)?;
            let (body, next) = extract_body(lines, index, index + 1)?;
            let mut current = start;
            let mut iterations = 0usize;
            let mut loop_count = 0usize;
            let should_run = |n: i64| if step > 0 { n <= end } else { n >= end };
            while should_run(current) {
                if iterations >= MAX_RUNTIME_LOOP_ITERATIONS {
                    return Err(JavserError::runtime("Loop iteration limit exceeded")
                        .at(SourceLocation::new(index + 1, 1)));
                }
                context.push_scope();
                context.define_variable(name.clone(), RuntimeValue::Int(current))?;
                let result = execute_block(body, 0, context, true);
                let pop = context.pop_scope();
                let (body_count, _, flow) = result?;
                pop?;
                loop_count += body_count;
                iterations += 1;
                if flow == Flow::Break { break; }
                let next_value = current.checked_add(step)
                    .ok_or_else(|| at_line("For-loop iteration overflow", index + 1))?;
                if flow == Flow::Continue || flow == Flow::Normal {
                    if (step > 0 && next_value <= current) || (step < 0 && next_value >= current) {
                        return Err(at_line("For-loop step did not advance", index + 1));
                    }
                    current = next_value;
                }
            }
            executed += loop_count;
            index = next;
            continue;
        }

        if let Some(condition) = line.strip_prefix("while ").and_then(|v| v.strip_suffix('{')) {
            let expression = condition.trim();
            let (body, next) = extract_body(lines, index, index + 1)?;
            let mut iterations = 0usize;
            loop {
                if !evaluate_condition(expression, context)
                    .map_err(|error| error.at(SourceLocation::new(index + 1, 1)))? { break; }
                if iterations >= MAX_RUNTIME_LOOP_ITERATIONS {
                    return Err(JavserError::runtime("Loop iteration limit exceeded")
                        .at(SourceLocation::new(index + 1, 1)));
                }
                context.push_scope();
                let result = execute_block(body, 0, context, true);
                let pop = context.pop_scope();
                let (body_count, _, flow) = result?;
                pop?;
                executed += body_count;
                iterations += 1;
                if flow == Flow::Break { break; }
            }
            index = next;
            continue;
        }

        if line == "loop {" || line == "loop{" {
            let (body, next) = extract_body(lines, index, index + 1)?;
            let mut iterations = 0usize;
            loop {
                if iterations >= MAX_RUNTIME_LOOP_ITERATIONS {
                    return Err(JavserError::runtime("Loop iteration limit exceeded")
                        .at(SourceLocation::new(index + 1, 1)));
                }
                context.push_scope();
                let result = execute_block(body, 0, context, true);
                let pop = context.pop_scope();
                let (body_count, _, flow) = result?;
                pop?;
                executed += body_count;
                iterations += 1;
                if flow == Flow::Break { break; }
            }
            index = next;
            continue;
        }

        if line.starts_with("for ") || line.starts_with("while ") || line.starts_with("loop") {
            return Err(at_line("Malformed loop header", index + 1));
        }

        if line.starts_with("let ") {
            executed += execute_variable_declarations(lines[index], context)
                .map_err(|error| error.at(SourceLocation::new(index + 1, 1)))?;
        } else if is_assignment(line) {
            execute_assignment(line, context)
                .map_err(|error| error.at(SourceLocation::new(index + 1, 1)))?;
        } else {
            return Err(at_line("Unsupported statement in loop runtime", index + 1));
        }
        index += 1;
    }
    Ok((executed, index, Flow::Normal))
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
        } else { break; };
        let (body, next) = extract_body(lines, cursor, cursor + 1)?;
        branches.push((condition, body));
        cursor = next;
        if cursor >= lines.len() || !strip_comment(lines[cursor]).trim().starts_with("else") { break; }
    }
    if branches.is_empty() { return Err(at_line("Expected if statement", start + 1)); }
    Ok((branches, cursor))
}

fn header_condition<'a>(line: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(keyword)?.trim_start();
    let brace = rest.rfind('{')?;
    if !rest[brace + 1..].trim().is_empty() { return None; }
    let expression = rest[..brace].trim();
    if expression.is_empty() { None } else { Some(expression) }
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
            } else if ch == '"' { in_string = true; }
            else if ch == '}' {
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
        } else { output.push_str(line); }
        output.push('\n');
    }
    output
}

fn parse_for_header(
    header: &str,
    line: usize,
    context: &RuntimeContext,
) -> JavserResult<(String, i64, i64, i64)> {
    let Some(brace) = header.rfind('{') else {
        return Err(at_line("Expected '{' in for-loop header", line));
    };
    if !header[brace + 1..].trim().is_empty() {
        return Err(at_line("Unexpected text after for-loop header", line));
    }
    let parts: Vec<&str> = header[..brace].split_whitespace().collect();
    let (name, start_expr, end_expr, step_expr) = match parts.as_slice() {
        [name, "from", start, "to", end] => (*name, *start, *end, "1"),
        [name, "from", start, "to", end, "step", step] =>
            (*name, *start, *end, *step),
        _ => return Err(at_line("Expected 'for name from start to end [step amount] {'", line)),
    };
    if !valid_identifier(name) { return Err(at_line("Invalid for-loop variable name", line)); }
    let start = evaluate_integer(start_expr, context)
        .map_err(|error| error.at(SourceLocation::new(line, 1)))?;
    let end = evaluate_integer(end_expr, context)
        .map_err(|error| error.at(SourceLocation::new(line, 1)))?;
    let step = evaluate_integer(step_expr, context)
        .map_err(|error| error.at(SourceLocation::new(line, 1)))?;
    if step == 0 { return Err(JavserError::runtime("For-loop step cannot be zero").at(SourceLocation::new(line, 1))); }
    Ok((name.to_string(), start, end, step))
}

fn extract_body<'a>(
    lines: &'a [&'a str],
    header_index: usize,
    line_number: usize,
) -> JavserResult<(&'a [&'a str], usize)> {
    let header = strip_comment(lines[header_index]);
    let (opens, closes) = brace_counts(header);
    if opens != 1 || closes != 0 {
        return Err(at_line("Malformed loop block header", line_number));
    }
    let mut depth = 1usize;
    let mut end = header_index + 1;
    while end < lines.len() {
        let clean = strip_comment(lines[end]);
        let (open, close) = brace_counts(clean);
        depth += open;
        if close > depth { return Err(at_line("Unexpected closing brace", end + 1)); }
        depth -= close;
        if depth == 0 { return Ok((&lines[header_index + 1..end], end + 1)); }
        end += 1;
    }
    Err(at_line("Unclosed loop block", line_number))
}

fn evaluate_condition(expression: &str, context: &RuntimeContext) -> JavserResult<bool> {
    match evaluate_expression(expression, context)? {
        ExpressionValue::Bool(value) => Ok(value),
        _ => Err(JavserError::type_error("A while condition must evaluate to bool")),
    }
}

fn evaluate_integer(expression: &str, context: &RuntimeContext) -> JavserResult<i64> {
    match evaluate_expression(expression, context)? {
        ExpressionValue::Int(value) => Ok(value),
        _ => Err(JavserError::type_error("A for-loop bound and step must be integers")),
    }
}

fn evaluate_expression(expression: &str, context: &RuntimeContext) -> JavserResult<ExpressionValue> {
    let mut variables: HashMap<String, ExpressionValue> = HashMap::new();
    for name in context.visible_variable_names() {
        let value = context.get_variable(&name)?;
        let converted = match value {
            JavserValue::String(v) => ExpressionValue::String(v.clone()),
            JavserValue::Int(v) => ExpressionValue::Int(*v),
            JavserValue::Float(v) => ExpressionValue::Float(*v),
            JavserValue::Bool(v) => ExpressionValue::Bool(*v),
            other => return Err(JavserError::type_error(format!(
                "Value '{}' of type {} cannot be used in loop expressions", name, other.type_name()
            ))),
        };
        variables.insert(name, converted);
    }
    evaluate(expression, &variables).map_err(JavserError::runtime)
}

fn execute_assignment(line: &str, context: &mut RuntimeContext) -> JavserResult<()> {
    let operators = ["+=", "-=", "*=", "/=", "%=", "="];
    let mut found: Option<(usize, &str)> = None;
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
        for op in operators {
            if line[index..].starts_with(op) {
                if op == "=" && (line[index..].starts_with("==") || (index > 0 && line.as_bytes()[index - 1] == b'!')) {
                    continue;
                }
                found = Some((index, op));
                break;
            }
        }
        if found.is_some() { break; }
    }
    let (position, op) = found.ok_or_else(|| JavserError::syntax("Invalid assignment statement"))?;
    let name = line[..position].trim();
    if !valid_identifier(name) { return Err(JavserError::syntax("Invalid assignment target")); }
    let rhs = line[position + op.len()..].trim();
    if rhs.is_empty() { return Err(JavserError::syntax("Expected expression after assignment operator")); }
    let expression = if op == "=" {
        rhs.to_string()
    } else {
        format!("{} {} ({})", name, &op[..1], rhs)
    };
    let result = evaluate_expression(&expression, context)?;
    let value = match result {
        ExpressionValue::String(v) => JavserValue::String(v),
        ExpressionValue::Int(v) => JavserValue::Int(v),
        ExpressionValue::Float(v) => JavserValue::Float(v),
        ExpressionValue::Bool(v) => JavserValue::Bool(v),
    };
    context.assign_variable(name, value)
}

fn is_assignment(line: &str) -> bool {
    ["+=", "-=", "*=", "/=", "%=", "="].iter().any(|op| {
        line.contains(op) && !line.contains("==") && !line.contains("!=")
    })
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

fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn at_line(message: &str, line: usize) -> JavserError {
    JavserError::syntax(message).at(SourceLocation::new(line, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executes_inclusive_for_loop_and_scopes_loop_variable() {
        let source = "let total: 0\nfor i from 1 to 4 {\n total += i\n}";
        let mut context = RuntimeContext::new();
        assert_eq!(execute_loops(source, &mut context).unwrap(), 1);
        assert_eq!(context.get_variable("total").unwrap(), &JavserValue::Int(10));
        assert!(context.get_variable("i").is_err());
    }

    #[test]
    fn supports_for_loop_step_and_descending_ranges() {
        let source = "let total: 0\nfor i from 5 to 1 step -2 {\n total += i\n}";
        let mut context = RuntimeContext::new();
        execute_loops(source, &mut context).unwrap();
        assert_eq!(context.get_variable("total").unwrap(), &JavserValue::Int(9));
    }

    #[test]
    fn executes_while_with_assignment() {
        let source = "let count: 0\nwhile count < 4 {\n count += 1\n}";
        let mut context = RuntimeContext::new();
        execute_loops(source, &mut context).unwrap();
        assert_eq!(context.get_variable("count").unwrap(), &JavserValue::Int(4));
    }

    #[test]
    fn break_and_continue_control_loop_flow() {
        let source = "let total: 0\nfor i from 1 to 8 {\n if i == 3 {\n  continue\n }\n total += i\n}";
        let mut context = RuntimeContext::new();
        execute_loops(source, &mut context).unwrap();
        assert_eq!(context.get_variable("total").unwrap(), &JavserValue::Int(33));
    }

    #[test]
    fn loop_stops_with_break() {
        let source = "let count: 0\nloop {\n count += 1\n if count >= 3 {\n  break\n }\n}";
        let mut context = RuntimeContext::new();
        execute_loops(source, &mut context).unwrap();
        assert_eq!(context.get_variable("count").unwrap(), &JavserValue::Int(3));
    }

    #[test]
    fn rejects_zero_step_and_break_outside_loop() {
        let error = execute_loops("for i from 1 to 5 step 0 {\n}\n", &mut RuntimeContext::new()).unwrap_err();
        assert_eq!(error.code(), "E003");
        assert!(execute_loops("break", &mut RuntimeContext::new()).is_err());
    }
}
