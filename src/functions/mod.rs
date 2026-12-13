pub mod functions;
pub mod calls;
pub mod parameters;
pub mod returns;

pub use functions::{parse_functions, validate_functions, Function};
pub use calls::{parse_function_calls, validate_function_calls, FunctionCall};
pub use parameters::{parse_parameters, Parameter};
pub use returns::{parse_return_statements, ReturnStatement};
pub mod results;
pub use results::{parse_function_results, validate_function_results, FunctionResult};
pub mod defaults;
pub use defaults::{required_parameter_count, validate_argument_count};

pub mod overloading;
pub use overloading::{infer_argument_type, resolve_overload};

pub mod recursion;
pub use recursion::{find_recursive_functions, validate_recursion};

pub mod scopes;
pub use scopes::validate_local_scopes;

pub mod nested;
pub use nested::validate_nested_function_calls;

pub mod validation;
pub use validation::{validate_all_functions, FunctionValidationReport};
