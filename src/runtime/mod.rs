//! Runtime foundation for executing Javser programs.
//!
//! The runtime owns execution state and shares the language's structured values
//! and diagnostics. Statement evaluation is added in later runtime milestones.

mod context;
mod expressions;
mod conditionals;
mod loops;
mod value;
mod variables;
mod functions;
mod exceptions;
mod program;
mod ast_runtime;
pub(crate) mod function_body;

pub use context::{RuntimeContext, RuntimeResult, RuntimeValue};
pub use expressions::evaluate_runtime_expression;
pub use conditionals::execute_conditionals;
pub use loops::execute_loops;
pub use value::{
    expect_bool, expect_float, expect_int, expect_number, expect_string, runtime_type,
    to_display_string,
};
pub use variables::execute_variable_declarations;
pub use functions::execute_function_call;
pub use exceptions::{custom_runtime_error, execute_throw, execute_try_catch, CatchMatcher};
pub use program::{execute_program, ExecutionReport};
pub use ast_runtime::execute_parsed_program;
