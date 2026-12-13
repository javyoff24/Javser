//! Runtime foundation for executing Javser programs.
//!
//! The runtime owns execution state and shares the language's structured values
//! and diagnostics. Statement evaluation is added in later runtime milestones.

mod context;
mod conditionals;\nmod loops;
mod value;
mod variables;

pub use context::{RuntimeContext, RuntimeResult, RuntimeValue};
pub use conditionals::execute_conditionals;\npub use loops::execute_loops;
pub use value::{
    expect_bool, expect_float, expect_int, expect_number, expect_string, runtime_type,
    to_display_string,
};
pub use variables::execute_variable_declarations;
