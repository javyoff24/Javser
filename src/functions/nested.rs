use super::calls::{parse_function_calls, validate_function_calls, FunctionCall};

/// Validates calls at every nesting level, including calls used as arguments.
pub fn validate_nested_function_calls(source: &str) -> Result<Vec<FunctionCall>, String> {
    let calls = parse_function_calls(source)?;
    validate_function_calls(source)?;
    Ok(calls)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_combined_nested_calls() {
        let source = "fn add(a: int, b: int) -> int { return a + b }\nfn double(value: int) -> int { return value * 2 }\ndouble(add(2, 3))";
        assert_eq!(validate_nested_function_calls(source).unwrap().len(), 2);
    }

    #[test]
    fn rejects_unknown_nested_calls() {
        let source = "fn outer(value: int) {}\nouter(unknown(1))";
        assert!(validate_nested_function_calls(source).unwrap_err().contains("unknown"));
    }
}
