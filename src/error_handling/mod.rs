//! Part 7: error handling foundations and source validation.
pub mod errors;
pub mod try_catch;
pub mod throwing;
pub mod finally_block;
pub mod custom_errors;

pub use errors::{ErrorKind, JavserError, JavserResult, SourceLocation};
pub use try_catch::{validate_try_catch, TryCatchBlock};
pub use throwing::{throw_error, validate_throw, ThrowStatement};
pub use finally_block::{validate_finally, FinallyBlock};
pub use custom_errors::{validate_custom_error_declarations, CustomError, CustomErrorDeclaration};
pub mod error_codes;
pub use error_codes::{validate_error_code_declarations, ErrorCodeDeclaration, ErrorCodeRegistry};
pub mod function_integration;
pub use function_integration::{call_with_error_context, catch_function_error, propagate_function_error, validate_function_error_integration, FunctionErrorReport};
pub mod diagnostics;
pub use diagnostics::render_diagnostic;

#[cfg(test)]
mod integration_tests;
