//! Part 7.9: integrate structured errors with function calls and results.

use super::{JavserError, JavserResult};
use crate::functions::parse_functions;

/// Summary of error-related constructs found inside function declarations.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FunctionErrorReport {
    pub functions_with_throw: Vec<String>,
    pub throw_statements: usize,
    pub try_catch_blocks: usize,
}

/// Add function context to an error while preserving its kind, code, location,
/// notes, and help messages.
pub fn propagate_function_error(function_name: &str, error: JavserError) -> JavserError {
    error.with_note(format!("while executing function '{}'", function_name))
}

/// Execute a Rust-side function body and attach its name if it returns an error.
///
/// This is the common bridge for interpreter functions to return JavserResult.
pub fn call_with_error_context<T>(
    function_name: &str,
    operation: impl FnOnce() -> JavserResult<T>,
) -> JavserResult<T> {
    operation().map_err(|error| propagate_function_error(function_name, error))
}

/// Handle a failed function result in the same shape as a source-level catch.
///
/// Successful values pass through unchanged. If the handler itself fails,
/// that error is returned to the caller.
pub fn catch_function_error<T>(
    result: JavserResult<T>,
    handler: impl FnOnce(JavserError) -> JavserResult<T>,
) -> JavserResult<T> {
    match result {
        Ok(value) => Ok(value),
        Err(error) => handler(error),
    }
}

/// Validate throw and try/catch constructs inside parsed function bodies.
///
/// This is static validation; it does not execute .jvs function bodies.
pub fn validate_function_error_integration(source: &str) -> Result<FunctionErrorReport, String> {
    let functions = parse_functions(source)?;
    let mut report = FunctionErrorReport::default();

    for function in functions {
        let throws = super::validate_throw(&function.body)?;
        if !throws.is_empty() {
            report.functions_with_throw.push(function.name.clone());
            report.throw_statements += throws.len();
        }
        let blocks = super::validate_try_catch(&function.body)?;
        report.try_catch_blocks += blocks.len();
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successful_function_result_passes_through() {
        let result = call_with_error_context("load_user", || Ok(42)).unwrap();
        assert_eq!(result, 42);
    }

    #[test]
    fn function_error_receives_context_note() {
        let error = call_with_error_context::<()>("load_user", || {
            Err(JavserError::runtime("database unavailable"))
        }).unwrap_err();

        assert_eq!(error.code(), "E003");
        assert_eq!(error.message(), "database unavailable");
        assert!(error.notes().contains(&"while executing function 'load_user'".to_string()));
    }

    #[test]
    fn nested_function_context_is_preserved() {
        let error = call_with_error_context::<()>("load_user", || {
            call_with_error_context("connect_database", || {
                Err(JavserError::runtime("connection refused"))
            })
        }).unwrap_err();

        assert!(error.notes().contains(&"while executing function 'connect_database'".to_string()));
        assert!(error.notes().contains(&"while executing function 'load_user'".to_string()));
    }

    #[test]
    fn catch_handler_can_recover_from_function_error() {
        let result = call_with_error_context::<i32>("calculate", || {
            Err(JavserError::runtime("division failed"))
        });
        let recovered = catch_function_error(result, |_error| Ok(0)).unwrap();
        assert_eq!(recovered, 0);
    }

    #[test]
    fn catch_handler_error_propagates() {
        let result: JavserResult<i32> = Err(JavserError::runtime("original"));
        let error = catch_function_error(result, |_error| {
            Err(JavserError::runtime("handler failed"))
        }).unwrap_err();
        assert_eq!(error.message(), "handler failed");
    }

    #[test]
    fn validates_throw_and_try_catch_inside_functions() {
        let source = r#"
fn load_user(id: int) -> string {
    if id < 0 {
        throw "invalid user id"
    }
    try {
        return fetch_user(id)
    } catch error {
        throw error
    }
}
"#;
        let report = validate_function_error_integration(source).unwrap();
        assert_eq!(report.functions_with_throw, vec!["load_user"]);
        assert_eq!(report.throw_statements, 2);
        assert_eq!(report.try_catch_blocks, 1);
    }

    #[test]
    fn reports_functions_without_error_constructs() {
        let report = validate_function_error_integration("fn greet() { return \"hello\" }").unwrap();
        assert!(report.functions_with_throw.is_empty());
        assert_eq!(report.throw_statements, 0);
        assert_eq!(report.try_catch_blocks, 0);
    }
}
