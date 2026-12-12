use super::calls::{extract_function_declarations, validate_function_calls, FunctionCall};
use super::functions::{parse_functions, validate_functions, Function};
use super::recursion::find_recursive_functions;
use super::results::{validate_function_results, FunctionResult};
use super::scopes::validate_local_scopes;

/// Summary returned by the complete Part 5 validation pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionValidationReport {
    pub functions: Vec<Function>,
    pub calls: Vec<FunctionCall>,
    pub results: Vec<FunctionResult>,
    pub recursive_functions: Vec<String>,

    #[test]
    fn validates_the_full_part5_example_file() {
        let source = include_str!("../../examples/part5_functions.jvs");
        let report = validate_all_functions(source).unwrap();
        assert!(report.functions.len() >= 8);
        assert!(!report.calls.is_empty());
        assert!(!report.results.is_empty());
        assert!(report.recursive_functions.iter().any(|name| name == "countdown"));
    }

    #[test]
    fn rejects_wrong_argument_count_in_pipeline() {
        let source = "fn add(a: int, b: int) -> int { return a + b }\nadd(1)";
        assert!(validate_all_functions(source).unwrap_err().to_lowercase().contains("argument"));
    }

    #[test]
    fn rejects_duplicate_function_signature_in_pipeline() {
        let source = "fn run(value: int) {}\nfn run(other: int) {}";
        assert!(validate_all_functions(source).is_err());
    }

    #[test]
    fn reports_direct_recursion_in_summary() {
        let source = "fn repeat(n: int) { repeat(n) }";
        let report = validate_all_functions(source).unwrap();
        assert_eq!(report.recursive_functions, vec!["repeat".to_string()]);
    }
}

/// Runs all static function checks in one consistent entry point.
pub fn validate_all_functions(source: &str) -> Result<FunctionValidationReport, String> {
    let declarations = extract_function_declarations(source)?;
    validate_functions(&declarations)?;
    let functions = parse_functions(&declarations)?;
    let calls = validate_function_calls(source)?;
    let results = validate_function_results(source)?;
    let recursive_functions = find_recursive_functions(source)?;
    validate_local_scopes(&declarations)?;

    Ok(FunctionValidationReport { functions, calls, results, recursive_functions })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_complete_function_program() {
        let source = r#"
fn add(a: int, b: int) -> int {
    return a + b
}
fn twice(value: int) -> int {
    return add(value, value)
}
fn main() {
    let greeting: string = "hello"
    let total: int = twice(add(2, 3))
    add(twice(1), 2)
}
"#;
        let report = validate_all_functions(source).unwrap();
        assert_eq!(report.functions.len(), 3);
        assert_eq!(report.results.len(), 1);
        assert_eq!(report.calls.len(), 5);
        assert!(report.recursive_functions.is_empty());
    }

    #[test]
    fn rejects_unknown_nested_call_in_pipeline() {
        let source = "fn wrap(value: int) {}\nwrap(missing(1))";
        assert!(validate_all_functions(source).unwrap_err().contains("missing"));
    }

    #[test]
    fn accepts_local_literal_declarations() {
        let source = "fn main() {\n let message: string = \"hello\"\n}";
        assert!(validate_all_functions(source).is_ok());
    }
}
