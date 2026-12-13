use std::collections::HashMap;

use crate::data_structures::JavserValue;
use crate::error_handling::{JavserError, JavserResult};
use crate::operators::{evaluate, Value as ExpressionValue};

use super::RuntimeContext;

/// Evaluate a Part 2 expression using variables stored in the runtime context.
///
/// Primitive values are bridged between the runtime and expression evaluator.
/// Null and collection values are intentionally rejected until the expression
/// language gains matching literal and operator semantics.
pub fn evaluate_runtime_expression(
    expression: &str,
    context: &RuntimeContext,
) -> JavserResult<JavserValue> {
    let mut variables = HashMap::new();

    for name in context.visible_variable_names() {
        let value = context.get_variable(&name)?;
        let expression_value = match value {
            JavserValue::Int(value) => ExpressionValue::Int(*value),
            JavserValue::Float(value) => ExpressionValue::Float(*value),
            JavserValue::Bool(value) => ExpressionValue::Bool(*value),
            JavserValue::String(value) => ExpressionValue::String(value.clone()),
            other => {
                return Err(JavserError::type_error(format!(
                    "Expression evaluation does not support runtime value type '{}'",
                    other.type_name()
                )));
            }
        };
        variables.insert(name, expression_value);
    }

    let result = evaluate(expression, &variables).map_err(|message| {
        if message.contains("require") || message.contains("Cannot compare") {
            JavserError::type_error(message)
        } else {
            JavserError::runtime(message)
        }
    })?;

    Ok(match result {
        ExpressionValue::Int(value) => JavserValue::Int(value),
        ExpressionValue::Float(value) => JavserValue::Float(value),
        ExpressionValue::Bool(value) => JavserValue::Bool(value),
        ExpressionValue::String(value) => JavserValue::String(value),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_arithmetic_with_runtime_variables() {
        let mut context = RuntimeContext::new();
        context.define_variable("price", JavserValue::Int(10)).unwrap();
        context.define_variable("quantity", JavserValue::Int(3)).unwrap();
        assert_eq!(
            evaluate_runtime_expression("price * quantity + 2", &context).unwrap(),
            JavserValue::Int(32)
        );
    }

    #[test]
    fn evaluates_comparisons_and_logical_operators() {
        let mut context = RuntimeContext::new();
        context.define_variable("age", JavserValue::Int(20)).unwrap();
        context.define_variable("active", JavserValue::Bool(true)).unwrap();
        assert_eq!(
            evaluate_runtime_expression("age >= 18 and active", &context).unwrap(),
            JavserValue::Bool(true)
        );
    }

    #[test]
    fn concatenates_runtime_strings() {
        let mut context = RuntimeContext::new();
        context.define_variable("name", JavserValue::String("Jav".into())).unwrap();
        assert_eq!(
            evaluate_runtime_expression(r#"\"Hello \" + name"#, &context).unwrap(),
            JavserValue::String("Hello Jav".into())
        );
    }

    #[test]
    fn preserves_integer_and_float_results() {
        let context = RuntimeContext::new();
        assert_eq!(evaluate_runtime_expression("8 / 2", &context).unwrap(), JavserValue::Int(4));
        assert_eq!(evaluate_runtime_expression("7 / 2", &context).unwrap(), JavserValue::Float(3.5));
    }

    #[test]
    fn reads_shadowed_variables_from_nearest_scope() {
        let mut context = RuntimeContext::new();
        context.define_variable("value", JavserValue::Int(1)).unwrap();
        context.push_scope();
        context.define_variable("value", JavserValue::Int(9)).unwrap();
        assert_eq!(evaluate_runtime_expression("value + 1", &context).unwrap(), JavserValue::Int(10));
    }

    #[test]
    fn reports_undefined_names_and_type_errors() {
        let context = RuntimeContext::new();
        assert_eq!(evaluate_runtime_expression("missing + 1", &context).unwrap_err().code(), "E003");
        let mut context = RuntimeContext::new();
        context.define_variable("flag", JavserValue::Bool(true)).unwrap();
        assert_eq!(evaluate_runtime_expression("flag + 1", &context).unwrap_err().code(), "E002");
    }

    #[test]
    fn rejects_null_and_collection_values_until_supported() {
        let mut context = RuntimeContext::new();
        context.define_variable("empty", JavserValue::Null).unwrap();
        assert_eq!(evaluate_runtime_expression("1 + 2", &context).unwrap_err().code(), "E002");
    }

    #[test]
    fn reports_division_by_zero_as_runtime_error() {
        let context = RuntimeContext::new();
        assert_eq!(evaluate_runtime_expression("5 / 0", &context).unwrap_err().code(), "E003");
    }
}
