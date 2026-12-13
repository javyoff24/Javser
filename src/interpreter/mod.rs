//! Direct AST interpreter for Javser source programs.
//!
//! This module evaluates parser-produced AST nodes directly. It does not format
//! source code or delegate program execution to the legacy runtime.
mod expressions;
mod program;

pub use expressions::{evaluate_expression, evaluate_expression_with};
pub use program::{execute_ast, execute_ast_source, AstInterpreter};

/// Default maximum number of interpreter operations in one execution.
pub const DEFAULT_STEP_LIMIT: u64 = 1_000_000;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::JavserValue;
    use crate::runtime::RuntimeContext;

    #[test]
    fn starts_with_fresh_context_and_default_limit() {
        let interpreter = AstInterpreter::new();
        assert_eq!(interpreter.context().scope_depth(), 1);
        assert_eq!(interpreter.step_limit(), DEFAULT_STEP_LIMIT);
        assert_eq!(interpreter.executed_steps(), 0);
    }

    #[test]
    fn accepts_an_existing_context() {
        let mut context = RuntimeContext::new();
        context.define_variable("seed", JavserValue::Int(7)).unwrap();
        let interpreter = AstInterpreter::with_context(context, 20);
        assert_eq!(interpreter.context().get_variable("seed").unwrap(), &JavserValue::Int(7));
        assert_eq!(interpreter.step_limit(), 20);
    }

    #[test]
    fn counts_operations_until_the_limit() {
        let mut interpreter = AstInterpreter::with_context(RuntimeContext::new(), 2);
        interpreter.consume_step().unwrap();
        interpreter.consume_step().unwrap();
        assert_eq!(interpreter.executed_steps(), 2);
        let error = interpreter.consume_step().unwrap_err();
        assert!(error.message().contains("step limit"));
        assert_eq!(interpreter.executed_steps(), 2);
    }

    #[test]
    fn clamps_zero_step_limit_to_one() {
        let mut interpreter = AstInterpreter::with_context(RuntimeContext::new(), 0);
        assert_eq!(interpreter.step_limit(), 1);
        interpreter.consume_step().unwrap();
        assert!(interpreter.consume_step().is_err());
    }
}
