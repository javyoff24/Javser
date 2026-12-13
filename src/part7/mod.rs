//! Part 7: error handling foundations and source validation.
pub mod errors;
pub mod try_catch;
pub mod throwing;

pub use errors::{ErrorKind, JavserError, JavserResult, SourceLocation};
pub use try_catch::{validate_try_catch, TryCatchBlock};
pub use throwing::{throw_error, validate_throw, ThrowStatement};
