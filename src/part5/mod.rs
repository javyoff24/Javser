pub mod functions;
pub mod parameters;
pub mod returns;

pub use functions::{parse_functions, validate_functions, Function};
pub use parameters::{parse_parameters, Parameter};
pub use returns::{parse_return_statements, ReturnStatement};
