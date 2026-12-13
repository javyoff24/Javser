//! Runtime exception handling primitives: throw, catch matching, and finally.

use crate::data_structures::JavserValue;
use crate::error_handling::{ErrorCodeRegistry, ErrorKind, JavserError, JavserResult};
use super::RuntimeContext;

/// Selects which runtime errors a catch handler accepts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatchMatcher {
    /// Catch every error.
    Any,
    /// Match a built-in or custom error category.
    Kind(ErrorKind),
    /// Match the diagnostic code (for example, E003 or E101).
    Code(String),
    /// Match a named custom error category.
    Custom(String),
}

impl CatchMatcher {
    pub fn matches(&self, error: &JavserError) -> bool {
        match self {
            Self::Any => true,
            Self::Kind(kind) => error.kind() == kind,
            Self::Code(code) => error.code() == code,
            Self::Custom(name) => error.kind() == &ErrorKind::Custom(name.clone()),
        }
    }
}

/// Evaluate a Javser throw expression against the current runtime context.
///
/// Supported expressions are quoted string literals and identifiers whose
/// runtime value is a string. The resulting error is propagated as E003.
pub fn execute_throw(expression: &str, context: &RuntimeContext) -> JavserResult<()> {
    let expression = expression.trim();
    if expression.starts_with('"') {
        let message = parse_string_literal(expression)?;
        return Err(JavserError::runtime(message));
    }

    if !valid_identifier(expression) {
        return Err(JavserError::syntax(
            "throw expects a quoted string or an error-message variable",
        ));
    }

    match context.get_variable(expression)? {
        JavserValue::String(message) => Err(JavserError::runtime(message.clone())),
        value => Err(JavserError::type_error(format!(
            "throw expects a string message, received '{}'",
            value.type_name()
        ))),
    }
}

/// Construct a custom runtime error and apply its registered diagnostic code.
pub fn custom_runtime_error(
    name: impl Into<String>,
    message: impl Into<String>,
    registry: &ErrorCodeRegistry,
) -> JavserResult<JavserError> {
    let error = JavserError::with_kind(ErrorKind::Custom(name.into()), message);
    registry.apply(error).map_err(JavserError::syntax)
}

/// Run try/catch/finally semantics for runtime operations.
///
/// The catch closure runs only when the matcher accepts the thrown error.
/// Finally always runs, including when the error is unmatched. If finally
/// itself fails, its error takes precedence over the pending result.
pub fn execute_try_catch<T, Try, Catch, Finally>(
    try_block: Try,
    matcher: CatchMatcher,
    catch_block: Catch,
    finally_block: Finally,
) -> JavserResult<T>
where
    Try: FnOnce() -> JavserResult<T>,
    Catch: FnOnce(JavserError) -> JavserResult<T>,
    Finally: FnOnce() -> JavserResult<()>,
{
    let pending = match try_block() {
        Ok(value) => Ok(value),
        Err(error) if matcher.matches(&error) => catch_block(error),
        Err(error) => Err(error),
    };

    match finally_block() {
        Ok(()) => pending,
        Err(finally_error) => Err(finally_error),
    }
}

fn parse_string_literal(source: &str) -> JavserResult<String> {
    if !source.starts_with('"') || !source.ends_with('"') || source.len() < 2 {
        return Err(JavserError::syntax("Unterminated string in throw expression"));
    }

    let mut output = String::new();
    let mut chars = source[1..source.len() - 1].chars();
    while let Some(ch) = chars.next() {
        if ch != char::from(92) {
            output.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => output.push('\n'),
            Some('t') => output.push('\t'),
            Some('"') => output.push('"'),
            Some('\\') => output.push('\\'),
            Some(_) => return Err(JavserError::syntax("Unsupported escape in throw message")),
            None => return Err(JavserError::syntax("Incomplete escape in throw message")),
        }
    }
    Ok(output)
}

fn valid_identifier(source: &str) -> bool {
    let mut chars = source.chars();
    matches!(chars.next(), Some(ch) if ch.is_ascii_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn catches_matching_runtime_error() {
        let result = execute_try_catch(
            || Err(JavserError::runtime("disk unavailable")),
            CatchMatcher::Kind(ErrorKind::Runtime),
            |error| Ok(error.message().to_string()),
            || Ok(()),
        ).unwrap();
        assert_eq!(result, "disk unavailable");
    }

    #[test]
    fn unmatched_error_is_propagated() {
        let result = execute_try_catch(
            || Err(JavserError::type_error("wrong value")),
            CatchMatcher::Kind(ErrorKind::Runtime),
            |_| Ok("caught".to_string()),
            || Ok(()),
        );
        assert_eq!(result.unwrap_err().code(), "E002");
    }

    #[test]
    fn matches_by_diagnostic_code_and_custom_name() {
        let custom = JavserError::with_kind(ErrorKind::Custom("DatabaseError".into()), "offline")
            .with_code("E101").unwrap();
        assert!(CatchMatcher::Code("E101".into()).matches(&custom));
        assert!(CatchMatcher::Custom("DatabaseError".into()).matches(&custom));
        assert!(!CatchMatcher::Custom("PaymentError".into()).matches(&custom));
    }

    #[test]
    fn finally_runs_after_success() {
        let called = Cell::new(false);
        let result = execute_try_catch(
            || Ok(7),
            CatchMatcher::Any,
            |_| Ok(0),
            || { called.set(true); Ok(()) },
        ).unwrap();
        assert_eq!(result, 7);
        assert!(called.get());
    }

    #[test]
    fn finally_runs_after_caught_and_uncaught_errors() {
        let caught_finally = Cell::new(false);
        let _ = execute_try_catch(
            || Err(JavserError::runtime("caught")),
            CatchMatcher::Any,
            |_| Ok(()),
            || { caught_finally.set(true); Ok(()) },
        ).unwrap();
        assert!(caught_finally.get());

        let uncaught_finally = Cell::new(false);
        let result: JavserResult<()> = execute_try_catch(
            || Err(JavserError::runtime("uncaught")),
            CatchMatcher::Kind(ErrorKind::Type),
            |_| Ok(()),
            || { uncaught_finally.set(true); Ok(()) },
        );
        assert_eq!(result.unwrap_err().message(), "uncaught");
        assert!(uncaught_finally.get());
    }

    #[test]
    fn finally_error_overrides_pending_success_or_error() {
        let result = execute_try_catch(
            || Ok(1),
            CatchMatcher::Any,
            |_| Ok(2),
            || Err(JavserError::runtime("cleanup failed")),
        );
        assert_eq!(result.unwrap_err().message(), "cleanup failed");
    }

    #[test]
    fn throw_evaluates_string_and_string_variable() {
        let context = RuntimeContext::with_globals(
            [("reason".into(), JavserValue::String("bad request".into()))].into()
        ).unwrap();
        assert_eq!(execute_throw(r#""invalid input""#, &context).unwrap_err().message(), "invalid input");
        assert_eq!(execute_throw("reason", &context).unwrap_err().message(), "bad request");
    }

    #[test]
    fn throw_rejects_non_string_values() {
        let context = RuntimeContext::with_globals(
            [("reason".into(), JavserValue::Int(4))].into()
        ).unwrap();
        assert_eq!(execute_throw("reason", &context).unwrap_err().code(), "E002");
    }

    #[test]
    fn custom_runtime_error_uses_registered_code() {
        let mut registry = ErrorCodeRegistry::new();
        registry.register("DatabaseError", "E101").unwrap();
        let error = custom_runtime_error("DatabaseError", "connection lost", &registry).unwrap();
        assert_eq!(error.code(), "E101");
        assert_eq!(error.message(), "connection lost");
    }
}
