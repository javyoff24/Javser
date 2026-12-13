//! Part 7: error handling foundations and source validation.
pub mod errors;
pub mod try_catch;

pub use errors::{ErrorKind, JavserError, JavserResult, SourceLocation};
pub use try_catch::{validate_try_catch, TryCatchBlock};
