use crate::data_structures::{to_json, value_type, JavserValue, ValueType};
use crate::error_handling::{JavserError, JavserResult};

/// Return the declared runtime type of a value.
pub fn runtime_type(value: &JavserValue) -> ValueType {
    value_type(value)
}

/// Require a string value without performing implicit conversions.
pub fn expect_string(value: &JavserValue) -> JavserResult<&str> {
    match value {
        JavserValue::String(value) => Ok(value),
        other => Err(type_mismatch("string", other)),
    }
}

/// Require an integer value without truncating floats.
pub fn expect_int(value: &JavserValue) -> JavserResult<i64> {
    match value {
        JavserValue::Int(value) => Ok(*value),
        other => Err(type_mismatch("int", other)),
    }
}

/// Require a floating-point value without converting integers.
pub fn expect_float(value: &JavserValue) -> JavserResult<f64> {
    match value {
        JavserValue::Float(value) => Ok(*value),
        other => Err(type_mismatch("float", other)),
    }
}

/// Read either numeric representation as f64.
pub fn expect_number(value: &JavserValue) -> JavserResult<f64> {
    match value {
        JavserValue::Int(value) => Ok(*value as f64),
        JavserValue::Float(value) => Ok(*value),
        other => Err(JavserError::type_error(format!(
            "Expected numeric value (int or float), found {}",
            other.type_name()
        ))),
    }
}

/// Require a boolean value; truthiness conversion is intentionally not implicit.
pub fn expect_bool(value: &JavserValue) -> JavserResult<bool> {
    match value {
        JavserValue::Bool(value) => Ok(*value),
        other => Err(type_mismatch("bool", other)),
    }
}

/// Convert a value to its user-facing textual representation.
///
/// Strings are returned without quotes. Structured values use compact JSON.
pub fn to_display_string(value: &JavserValue) -> JavserResult<String> {
    match value {
        JavserValue::String(value) => Ok(value.clone()),
        JavserValue::Int(value) => Ok(value.to_string()),
        JavserValue::Float(value) => Ok(value.to_string()),
        JavserValue::Bool(value) => Ok(value.to_string()),
        JavserValue::Null => Ok("null".into()),
        JavserValue::Array(_)
        | JavserValue::List(_)
        | JavserValue::Object(_)
        | JavserValue::Map(_) => to_json(value).map_err(|message| {
            JavserError::runtime(format!("Could not format runtime value: {}", message))
        }),
    }
}

fn type_mismatch(expected: &str, actual: &JavserValue) -> JavserError {
    JavserError::type_error(format!(
        "Expected value of type {}, found {}",
        expected,
        actual.type_name()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::{JavserArray, JavserList, JavserMap, JavserObject};

    #[test]
    fn reports_all_supported_runtime_types() {
        let values = [
            (JavserValue::String("x".into()), ValueType::String),
            (JavserValue::Int(1), ValueType::Int),
            (JavserValue::Float(1.5), ValueType::Float),
            (JavserValue::Bool(true), ValueType::Bool),
            (JavserValue::Null, ValueType::Null),
            (JavserValue::Array(JavserArray::default()), ValueType::Array),
            (JavserValue::List(JavserList::default()), ValueType::List),
            (JavserValue::Object(JavserObject::new()), ValueType::Object),
            (JavserValue::Map(JavserMap::new()), ValueType::Map),
        ];
        for (value, expected) in values {
            assert_eq!(runtime_type(&value), expected);
        }
    }

    #[test]
    fn reads_strict_primitive_values() {
        assert_eq!(expect_string(&JavserValue::String("hi".into())).unwrap(), "hi");
        assert_eq!(expect_int(&JavserValue::Int(7)).unwrap(), 7);
        assert_eq!(expect_float(&JavserValue::Float(2.5)).unwrap(), 2.5);
        assert_eq!(expect_number(&JavserValue::Int(7)).unwrap(), 7.0);
        assert_eq!(expect_number(&JavserValue::Float(2.5)).unwrap(), 2.5);
        assert!(expect_bool(&JavserValue::Bool(true)).unwrap());
    }

    #[test]
    fn rejects_implicit_primitive_conversions_with_type_errors() {
        let error = expect_int(&JavserValue::Float(4.0)).unwrap_err();
        assert_eq!(error.code(), "E002");
        assert!(expect_string(&JavserValue::Int(1)).is_err());
        assert!(expect_float(&JavserValue::Int(1)).is_err());
        assert!(expect_bool(&JavserValue::String("true".into())).is_err());
        assert!(expect_number(&JavserValue::Bool(false)).is_err());
    }

    #[test]
    fn formats_primitive_values_for_display() {
        assert_eq!(to_display_string(&JavserValue::String("hello".into())).unwrap(), "hello");
        assert_eq!(to_display_string(&JavserValue::Int(42)).unwrap(), "42");
        assert_eq!(to_display_string(&JavserValue::Float(1.5)).unwrap(), "1.5");
        assert_eq!(to_display_string(&JavserValue::Bool(false)).unwrap(), "false");
        assert_eq!(to_display_string(&JavserValue::Null).unwrap(), "null");
    }

    #[test]
    fn formats_structured_values_as_json() {
        let value = JavserValue::Array(JavserArray::new(vec![
            JavserValue::Int(1),
            JavserValue::String("two".into()),
        ]));
        assert_eq!(to_display_string(&value).unwrap(), r#"[1,"two"]"#);
    }

    #[test]
    fn reports_non_finite_structured_values_as_runtime_errors() {
        let value = JavserValue::Array(JavserArray::new(vec![
            JavserValue::Float(f64::NAN),
        ]));
        let error = to_display_string(&value).unwrap_err();
        assert_eq!(error.code(), "E003");
    }
}
