pub const MAX_LOOP_ITERATIONS: usize = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopControl {
    Continue,
    Break,
}

/// Executes an unconditional loop until the body returns Break.
pub fn run_loop<F>(mut body: F) -> Result<usize, String>
where
    F: FnMut(usize) -> Result<LoopControl, String>,
{
    let mut iterations = 0usize;
    loop {
        if iterations >= MAX_LOOP_ITERATIONS {
            return Err("Loop iteration limit exceeded".into());
        }
        let control = body(iterations)?;
        iterations += 1;
        if control == LoopControl::Break {
            return Ok(iterations);
        }
    }
}

/// Executes while condition is true. The body can continue or break early.
pub fn run_while<C, B>(mut condition: C, mut body: B) -> Result<usize, String>
where
    C: FnMut() -> Result<bool, String>,
    B: FnMut(usize) -> Result<LoopControl, String>,
{
    let mut iterations = 0usize;
    while condition()? {
        if iterations >= MAX_LOOP_ITERATIONS {
            return Err("Loop iteration limit exceeded".into());
        }
        let control = body(iterations)?;
        iterations += 1;
        if control == LoopControl::Break { break; }
    }
    Ok(iterations)
}

/// Inclusive Javser-style for loop: start through end, advancing by step.
/// Positive steps count upward; negative steps count downward.
pub fn run_for<F>(start: i64, end: i64, step: i64, mut body: F) -> Result<usize, String>
where
    F: FnMut(i64) -> Result<LoopControl, String>,
{
    if step == 0 {
        return Err("For-loop step cannot be zero".into());
    }
    if (step > 0 && start > end) || (step < 0 && start < end) {
        return Ok(0);
    }

    let mut current = start;
    let mut iterations = 0usize;
    loop {
        if iterations >= MAX_LOOP_ITERATIONS {
            return Err("Loop iteration limit exceeded".into());
        }
        let control = body(current)?;
        iterations += 1;
        if control == LoopControl::Break || current == end {
            break;
        }
        let next = current.checked_add(step).ok_or("For-loop iteration overflow")?;
        if (step > 0 && next > end) || (step < 0 && next < end) {
            break;
        }
        current = next;
    }
    Ok(iterations)
}

/// Legacy integer range helper. The end is exclusive unless inclusive is true.
pub fn run_range<F>(start: i64, end: i64, inclusive: bool, mut body: F) -> Result<usize, String>
where
    F: FnMut(i64) -> Result<LoopControl, String>,
{
    if start > end || (start == end && !inclusive) { return Ok(0); }
    let mut current = start;
    let mut iterations = 0usize;
    loop {
        if !inclusive && current == end { break; }
        if iterations >= MAX_LOOP_ITERATIONS {
            return Err("Loop iteration limit exceeded".into());
        }
        let control = body(current)?;
        iterations += 1;
        if control == LoopControl::Break { break; }
        if current == end { break; }
        current = current.checked_add(1).ok_or("Range iteration overflow")?;
    }
    Ok(iterations)
}

/// Checks loop headers, braces, and that break/continue occur inside a loop.
/// This is a syntax/structure check; it does not execute source blocks.
pub fn validate_loops(source: &str) -> Result<(), String> {
    let mut depth = 0i32;
    let mut loop_depths: Vec<i32> = Vec::new();
    let mut in_string = false;
    let mut escaped = false;

    for (index, line) in source.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") { continue; }

        let is_loop_header = trimmed == "loop {" || trimmed == "loop{"
            || trimmed.starts_with("while ") || trimmed.starts_with("for ");
        if trimmed == "loop" {
            return Err(format!("Expected '{{' after loop at line {}", line_no));
        }
        if trimmed.starts_with("while ") {
            validate_header(trimmed.strip_prefix("while ").unwrap(), "while", line_no)?;
        } else if trimmed.starts_with("for ") {
            validate_header(trimmed.strip_prefix("for ").unwrap(), "for", line_no)?;
        } else if trimmed.starts_with("loop") && !is_loop_header {
            return Err(format!("Invalid loop header at line {}", line_no));
        }

        if trimmed == "break" || trimmed == "continue" {
            if loop_depths.is_empty() {
                return Err(format!("'{}' used outside a loop at line {}", trimmed, line_no));
            }
        } else if trimmed.starts_with("break ") || trimmed.starts_with("continue ") {
            return Err(format!("Unexpected text after loop control at line {}", line_no));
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
                '{' => {
                    depth += 1;
                    if is_loop_header { loop_depths.push(depth); }
                }
                '}' => {
                    if loop_depths.last().copied() == Some(depth) { loop_depths.pop(); }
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
    let Some(brace) = rest.rfind('{') else {
        return Err(format!("Expected '{{' in {} header at line {}", keyword, line));
    };
    let expression = rest[..brace].trim();
    if expression.is_empty() || !rest[brace + 1..].trim().is_empty() {
        return Err(format!("Malformed {} header at line {}", keyword, line));
    }
    if keyword == "for" {
        let parts: Vec<&str> = expression.split_whitespace().collect();
        let valid = match parts.as_slice() {
            [name, "from", start, "to", end] => valid_identifier(name) && !start.is_empty() && !end.is_empty(),
            [name, "from", start, "to", end, "step", step] =>
                valid_identifier(name) && !start.is_empty() && !end.is_empty() && !step.is_empty(),
            _ => false,
        };
        if !valid {
            return Err(format!("Expected 'for name from start to end [step amount]' at line {}", line));
        }
    }
    if keyword == "while" && expression.is_empty() {
        return Err(format!("Missing while condition at line {}", line));
    }
    Ok(())
}

fn valid_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn for_loop_is_inclusive_and_supports_step() {
        let mut values = Vec::new();
        run_for(1, 10, 2, |n| { values.push(n); Ok(LoopControl::Continue) }).unwrap();
        assert_eq!(values, vec![1, 3, 5, 7, 9]);
        values.clear();
        run_for(1, 3, 1, |n| { values.push(n); Ok(LoopControl::Continue) }).unwrap();
        assert_eq!(values, vec![1, 2, 3]);
    }

    #[test]
    fn for_loop_supports_descending_and_rejects_zero_step() {
        let mut values = Vec::new();
        run_for(5, 1, -2, |n| { values.push(n); Ok(LoopControl::Continue) }).unwrap();
        assert_eq!(values, vec![5, 3, 1]);
        assert!(run_for(1, 5, 0, |_| Ok(LoopControl::Continue)).is_err());
    }

    #[test]
    fn range_exclusive_and_inclusive() {
        let mut values = Vec::new();
        run_range(1, 4, false, |n| { values.push(n); Ok(LoopControl::Continue) }).unwrap();
        assert_eq!(values, vec![1, 2, 3]);
        values.clear();
        run_range(1, 3, true, |n| { values.push(n); Ok(LoopControl::Continue) }).unwrap();
        assert_eq!(values, vec![1, 2, 3]);
    }

    #[test]
    fn break_stops_range() {
        let mut values = Vec::new();
        run_range(1, 10, true, |n| {
            values.push(n);
            Ok(if n == 3 { LoopControl::Break } else { LoopControl::Continue })
        }).unwrap();
        assert_eq!(values, vec![1, 2, 3]);
    }

    #[test]
    fn while_repeats_until_condition_is_false() {
        let n = std::cell::Cell::new(0);
        let count = run_while(|| Ok(n.get() < 3), |_| {
            n.set(n.get() + 1);
            Ok(LoopControl::Continue)
        }).unwrap();
        assert_eq!(count, 3);
    }

    #[test]
    fn unconditional_loop_can_break() {
        let count = run_loop(|i| Ok(if i == 2 { LoopControl::Break } else { LoopControl::Continue })).unwrap();
        assert_eq!(count, 3);
    }

    #[test]
    fn validates_new_for_syntax_and_loop_control() {
        let src = "for i from 1 to 10 step 2 {\n continue\n}\nfor n from 5 to 1 step -1 {\n break\n}";
        assert!(validate_loops(src).is_ok());
        assert!(validate_loops("for i in 1..10 {\n}").is_err());
        assert!(validate_loops("break").is_err());
        assert!(validate_loops("while true {").is_err());
    }
}
