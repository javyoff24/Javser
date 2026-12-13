use std::collections::HashSet;
use std::fmt;

use super::{JavserValue, JavserObject};

/// Runtime type categories supported by Javser values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueType {
    String,
    Int,
    Float,
    Bool,
    Null,
    Array,
    List,
    Object,
    Map,
}

impl ValueType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Int => "int",
            Self::Float => "float",
            Self::Bool => "bool",
            Self::Null => "null",
            Self::Array => "array",
            Self::List => "list",
            Self::Object => "object",
            Self::Map => "map",
        }
    }
}

impl fmt::Display for ValueType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Describes one named object field and whether it must be present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRule {
    pub name: String,
    pub value_type: ValueType,
    pub required: bool,
}

impl FieldRule {
    pub fn required(name: impl Into<String>, value_type: ValueType) -> Self {
        Self { name: name.into(), value_type, required: true }
    }

    pub fn optional(name: impl Into<String>, value_type: ValueType) -> Self {
        Self { name: name.into(), value_type, required: false }
    }
}

/// A shallow object schema. Nested values can be validated with another schema.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ObjectSchema {
    pub fields: Vec<FieldRule>,
    pub allow_unknown_fields: bool,
}

impl ObjectSchema {
    pub fn new(fields: Vec<FieldRule>) -> Self {
        Self { fields, allow_unknown_fields: false }
    }

    pub fn allowing_unknown_fields(mut self) -> Self {
        self.allow_unknown_fields = true;
        self
    }
}

/// Return the runtime type of a value.
pub fn value_type(value: &JavserValue) -> ValueType {
    match value {
        JavserValue::String(_) => ValueType::String,
        JavserValue::Int(_) => ValueType::Int,
        JavserValue::Float(_) => ValueType::Float,
        JavserValue::Bool(_) => ValueType::Bool,
        JavserValue::Null => ValueType::Null,
        JavserValue::Array(_) => ValueType::Array,
        JavserValue::List(_) => ValueType::List,
        JavserValue::Object(_) => ValueType::Object,
        JavserValue::Map(_) => ValueType::Map,
    }
}

/// Check a value against one exact runtime type.
pub fn is_type(value: &JavserValue, expected: ValueType) -> bool {
    value_type(value) == expected
}

/// Validate a value against one exact runtime type.
pub fn validate_type(value: &JavserValue, expected: ValueType) -> Result<(), String> {
    let actual = value_type(value);
    if actual == expected {
        Ok(())
    } else {
        Err(format!("Expected type {}, found {}", expected, actual))
    }
}

/// Validate an integer or float against optional inclusive bounds.
pub fn validate_number_range(
    value: &JavserValue,
    minimum: Option<f64>,
    maximum: Option<f64>,
) -> Result<(), String> {
    if let (Some(min), Some(max)) = (minimum, maximum) {
        if min > max {
            return Err("Invalid numeric range: minimum exceeds maximum".into());
        }
    }
    let number = match value {
        JavserValue::Int(number) => *number as f64,
        JavserValue::Float(number) => *number,
        other => return Err(format!("Expected numeric value, found {}", other.type_name())),
    };
    if !number.is_finite() {
        return Err("Numeric validation does not accept non-finite values".into());
    }
    if minimum.is_some_and(|min| number < min) {
        return Err(format!("Number {} is below minimum {}", number, minimum.unwrap()));
    }
    if maximum.is_some_and(|max| number > max) {
        return Err(format!("Number {} is above maximum {}", number, maximum.unwrap()));
    }
    Ok(())
}

/// Validate a string's Unicode character count against inclusive bounds.
pub fn validate_string_length(
    value: &JavserValue,
    minimum: usize,
    maximum: Option<usize>,
) -> Result<(), String> {
    if maximum.is_some_and(|max| minimum > max) {
        return Err("Invalid string length range: minimum exceeds maximum".into());
    }
    let text = match value {
        JavserValue::String(text) => text,
        other => return Err(format!("Expected string, found {}", other.type_name())),
    };
    let length = text.chars().count();
    if length < minimum {
        return Err(format!("String length {} is below minimum {}", length, minimum));
    }
    if maximum.is_some_and(|max| length > max) {
        return Err(format!("String length {} exceeds maximum {}", length, maximum.unwrap()));
    }
    Ok(())
}

/// Require every array/list element to have the same exact runtime type.
pub fn validate_collection_items(
    value: &JavserValue,
    expected: ValueType,
) -> Result<(), String> {
    let items = match value {
        JavserValue::Array(array) => array.items(),
        JavserValue::List(list) => list.items(),
        other => return Err(format!("Expected array or list, found {}", other.type_name())),
    };
    for (index, item) in items.iter().enumerate() {
        let actual = value_type(item);
        if actual != expected {
            return Err(format!(
                "Element at index {}: expected type {}, found {}",
                index, expected, actual
            ));
        }
    }
    Ok(())
}

/// Validate required/optional fields and reject unknown keys unless permitted.
pub fn validate_object(value: &JavserValue, schema: &ObjectSchema) -> Result<(), String> {
    let object: &JavserObject = match value {
        JavserValue::Object(object) => object,
        other => return Err(format!("Expected object, found {}", other.type_name())),
    };

    let mut names = HashSet::new();
    for rule in &schema.fields {
        if !names.insert(rule.name.as_str()) {
            return Err(format!("Schema contains duplicate field '{}'", rule.name));
        }
        match object.get(&rule.name) {
            Some(field_value) => {
                let actual = value_type(field_value);
                if actual != rule.value_type {
                    return Err(format!(
                        "Field '{}': expected type {}, found {}",
                        rule.name, rule.value_type, actual
                    ));
                }
            }
            None if rule.required => {
                return Err(format!("Missing required field '{}'", rule.name));
            }
            None => {}
        }
    }

    if !schema.allow_unknown_fields {
        for name in object.fields().keys() {
            if !names.contains(name.as_str()) {
                return Err(format!("Unknown object field '{}'", name));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::{JavserArray, JavserList};

    #[test]
    fn identifies_all_runtime_types() {
        let cases = [
            (JavserValue::String("x".into()), ValueType::String),
            (JavserValue::Int(1), ValueType::Int),
            (JavserValue::Float(1.5), ValueType::Float),
            (JavserValue::Bool(true), ValueType::Bool),
            (JavserValue::Null, ValueType::Null),
            (JavserValue::Array(JavserArray::default()), ValueType::Array),
            (JavserValue::List(JavserList::default()), ValueType::List),
            (JavserValue::Object(JavserObject::new()), ValueType::Object),
            (JavserValue::Map(crate::data_structures::JavserMap::new()), ValueType::Map),
        ];
        for (value, expected) in cases {
            assert_eq!(value_type(&value), expected);
            assert!(is_type(&value, expected));
        }
    }

    #[test]
    fn validates_exact_types_and_reports_mismatches() {
        assert!(validate_type(&JavserValue::Int(3), ValueType::Int).is_ok());
        assert!(validate_type(&JavserValue::Int(3), ValueType::Float).unwrap_err().contains("found int"));
    }

    #[test]
    fn validates_inclusive_numeric_ranges() {
        assert!(validate_number_range(&JavserValue::Int(10), Some(10.0), Some(10.0)).is_ok());
        assert!(validate_number_range(&JavserValue::Float(2.5), Some(2.0), Some(3.0)).is_ok());
        assert!(validate_number_range(&JavserValue::Int(9), Some(10.0), None).is_err());
        assert!(validate_number_range(&JavserValue::Int(11), None, Some(10.0)).is_err());
        assert!(validate_number_range(&JavserValue::Bool(true), None, None).is_err());
        assert!(validate_number_range(&JavserValue::Int(1), Some(2.0), Some(1.0)).is_err());
    }

    #[test]
    fn validates_unicode_string_lengths() {
        let text = JavserValue::String("salom🙂".into());
        assert!(validate_string_length(&text, 6, Some(6)).is_ok());
        assert!(validate_string_length(&text, 7, None).is_err());
        assert!(validate_string_length(&text, 0, Some(5)).is_err());
        assert!(validate_string_length(&JavserValue::Int(1), 0, None).is_err());
    }

    #[test]
    fn validates_array_and_list_element_types() {
        let array = JavserValue::Array(JavserArray::new(vec![JavserValue::Int(1), JavserValue::Int(2)]));
        assert!(validate_collection_items(&array, ValueType::Int).is_ok());
        let list = JavserValue::List(JavserList::new(vec![JavserValue::Int(1), JavserValue::String("x".into())]));
        assert!(validate_collection_items(&list, ValueType::Int).unwrap_err().contains("index 1"));
        assert!(validate_collection_items(&JavserValue::Null, ValueType::Int).is_err());
    }

    #[test]
    fn validates_required_optional_and_unknown_object_fields() {
        let mut object = JavserObject::new();
        object.set("name", JavserValue::String("Javy".into()));
        object.set("age", JavserValue::Int(20));
        let value = JavserValue::Object(object);
        let schema = ObjectSchema::new(vec![
            FieldRule::required("name", ValueType::String),
            FieldRule::optional("age", ValueType::Int),
        ]);
        assert!(validate_object(&value, &schema).is_ok());
        let missing = ObjectSchema::new(vec![FieldRule::required("email", ValueType::String)]);
        assert!(validate_object(&value, &missing).unwrap_err().contains("Missing required"));
        let wrong = ObjectSchema::new(vec![FieldRule::required("age", ValueType::String)]);
        assert!(validate_object(&value, &wrong).unwrap_err().contains("expected type string"));
    }

    #[test]
    fn object_schema_can_allow_unknown_fields_and_reject_duplicate_rules() {
        let mut object = JavserObject::new();
        object.set("name", JavserValue::String("Javy".into()));
        object.set("extra", JavserValue::Bool(true));
        let value = JavserValue::Object(object);
        let schema = ObjectSchema::new(vec![FieldRule::required("name", ValueType::String)]);
        assert!(validate_object(&value, &schema).is_err());
        assert!(validate_object(&value, &schema.allowing_unknown_fields()).is_ok());
        let duplicate = ObjectSchema::new(vec![
            FieldRule::required("name", ValueType::String),
            FieldRule::optional("name", ValueType::String),
        ]);
        assert!(validate_object(&value, &duplicate).unwrap_err().contains("duplicate"));
    }
}
