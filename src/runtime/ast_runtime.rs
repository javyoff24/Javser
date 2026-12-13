use crate::ast::{format_program, validate_program};
use crate::error_handling::{JavserError, JavserResult, SourceLocation};
use crate::parser::parse_blocks;

use super::{execute_program, ExecutionReport, RuntimeContext};

/// Parse, validate, format, and execute source through the AST-backed pipeline.
///
/// The AST is the authoritative syntax representation for this entry point.
/// Execution currently bridges the canonical AST output into the established
/// runtime engine, keeping behavior compatible while runtime evaluation moves
/// from source adapters to direct node evaluation in a later milestone.
pub fn execute_parsed_program(
    source: &str,
    filename: &str,
    context: &mut RuntimeContext,
) -> JavserResult<ExecutionReport> {
    let program = parse_blocks(source).map_err(|errors| {
        let details = errors.iter().map(|error| {
            format!("{}:{}:{}: {}", filename, error.span.start.line, error.span.start.column, error.message)
        }).collect::<Vec<_>>().join("\n");
        JavserError::syntax(details)
            .at(SourceLocation::new(errors.first().map_or(1, |e| e.span.start.line), errors.first().map_or(1, |e| e.span.start.column)))
    })?;

    validate_program(&program).map_err(|errors| {
        let details = errors.iter().map(|error| {
            format!("{}:{}:{}: [{}] {}", filename, error.span.start.line, error.span.start.column, error.code, error.message)
        }).collect::<Vec<_>>().join("\n");
        JavserError::syntax(details)
            .at(SourceLocation::new(errors.first().map_or(1, |e| e.span.start.line), errors.first().map_or(1, |e| e.span.start.column)))
    })?;

    let canonical_source = format_program(&program);
    execute_program(&canonical_source, context)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::JavserValue;

    #[test]
    fn parses_validates_and_executes_ast_program() {
        let source = r#"
fn main() {
    let answer: int = 40
    answer += 2
}
"#;
        let mut context = RuntimeContext::new();
        let report = execute_parsed_program(source, "main.jvs", &mut context).unwrap();
        assert_eq!(report.declarations_executed, 1);
        assert_eq!(context.get_variable("answer").unwrap(), &JavserValue::Int(42));
    }

    #[test]
    fn rejects_ast_validation_errors_before_execution() {
        let source = "return 5\n";
        let error = execute_parsed_program(source, "invalid.jvs", &mut RuntimeContext::new()).unwrap_err();
        assert!(error.to_string().contains("A008"));
    }

    #[test]
    fn reports_parser_errors_with_filename_and_position() {
        let source = "if true {\n    let value =\n}\n";
        let error = execute_parsed_program(source, "broken.jvs", &mut RuntimeContext::new()).unwrap_err();
        assert!(error.to_string().contains("broken.jvs"));
    }
}
