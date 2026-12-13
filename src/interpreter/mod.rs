//! Direct AST interpreter foundation for Javser.
//!
//! This module owns interpreter execution state. AST evaluation is added in
//! subsequent Part 10 milestones; this foundation deliberately does not
//! route through the source formatter or the legacy source runtime.

mod expressions;
pub use expressions::evaluate_expression;

use crate::runtime::RuntimeContext;
use crate::error_handling::{JavserError, JavserResult};

/// Default maximum number of interpreter operations in one execution.
pub const DEFAULT_STEP_LIMIT: u64 = 1_000_000;

/// State shared by direct AST evaluation.
#[derive(Debug, Clone, PartialEq)]
pub struct AstInterpreter {
    context: RuntimeContext,
    step_limit: u64,
    executed_steps: u64,
}

impl AstInterpreter {
    /// Create an interpreter with an empty global scope and the default limit.
    pub fn new() -> Self {
        Self::with_context(RuntimeContext::new(), DEFAULT_STEP_LIMIT)
    }

    /// Create an interpreter around an existing runtime context.
    pub fn with_context(context: RuntimeContext, step_limit: u64) -> Self {
        Self {
            context,
            step_limit: step_limit.max(1),
            executed_steps: 0,
        }
    }

    /// Borrow the current runtime context.
    pub fn context(&self) -> &RuntimeContext {
        &self.context
    }

    /// Mutably borrow the current runtime context.
    pub fn context_mut(&mut self) -> &mut RuntimeContext {
        &mut self.context
    }

    /// Return the configured operation limit.
    pub fn step_limit(&self) -> u64 {
        self.step_limit
    }

    /// Return the number of operations consumed so far.
    pub fn executed_steps(&self) -> u64 {
        self.executed_steps
    }

    /// Account for one interpreter operation and enforce the execution limit.
    pub fn consume_step(&mut self) -> JavserResult<()> {
        if self.executed_steps >= self.step_limit {
            return Err(JavserError::runtime(format!(
                "Interpreter step limit ({}) exceeded",
                self.step_limit
            )));
        }
        self.executed_steps += 1;
        Ok(())
    }
}

impl Default for AstInterpreter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::RuntimeValue;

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
        context.define_variable("seed", RuntimeValue::Int(7)).unwrap();
        let interpreter = AstInterpreter::with_context(context, 20);
        assert_eq!(interpreter.context().get_variable("seed").unwrap(), &RuntimeValue::Int(7));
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
