use serde_json::{Map, Number, Value as JsonValue};

use super::values::{JavserArray, JavserValue};
use super::collections::JavserObject;

/// Convert a Javser value into standard JSON text.
///
/// Arrays/lists become JSON arrays. Objects/maps become JSON objects.
/// JSON itself has no distinction between these Javser collection pairs.
pub fn to_json(value: &JavserValue) -> Result<String, String> {
    let json = to_json_value(value)?;
    serde_json::to_string(&json).map_err(|error| format!("Could not encode JSON: {}", error))
}

/// Convert a Javser value into pretty-printed JSON text.
pub fn to_json_pretty(value: &JavserValue) -> Result<String, String> {
    let json = to_json_value(value)?;
    serde_json::to_string_pretty(&json)
        .map_err(|error| format!("Could not encode JSON: {}", error))
}

/// Parse standard JSON into Javser values.
///
/// JSON arrays are restored as JavserArray and JSON objects as JavserObject.
pub fn from_json(source: &str) -> Result<JavserValue, String> {
    let parsed: JsonValue = serde_json::from_str(source)
        .map_err(|error| format!("Invalid JSON: {}", error))?;
    from_json_value(parsed)
}

/// Check whether a string contains one complete, valid JSON value.
pub fn validate_json(source: &str) -> Result<(), String> {
    serde_json::from_str::<JsonValue>(source)
        .map(|_| ())
        .map_err(|error| format!("Invalid JSON: {}", error))
}

fn to_json_value(value: &JavserValue) -> Result<JsonValue, String> {
    match value {
        JavserValue::String(value) => Ok(JsonValue::String(value.clone())),
        JavserValue::Int(value) => Ok(JsonValue::Number(Number::from(*value))),
        JavserValue::Float(value) => {
            let number = Number::from_f64(*value)
                .ok_or_else(|| "JSON cannot represent a non-finite float".to_string())?;
            Ok(JsonValue::Number(number))
        }
        JavserValue::Bool(value) => Ok(JsonValue::Bool(*value)),
        JavserValue::Null => Ok(JsonValue::Null),
        JavserValue::Array(array) => {
            let values = array.items().iter().map(to_json_value).collect::<Result<Vec<_>, _>>()?;
            Ok(JsonValue::Array(values))
        }
        JavserValue::List(list) => {
            let values = list.items().iter().map(to_json_value).collect::<Result<Vec<_>, _>>()?;
            Ok(JsonValue::Array(values))
        }
        JavserValue::Object(object) => {
            let mut fields = Map::new();
            for (key, value) in object.fields() {
                fields.insert(key.clone(), to_json_value(value)?);
            }
            Ok(JsonValue::Object(fields))
        }
        JavserValue::Map(map) => {
            let mut fields = Map::new();
            for (key, value) in map.entries() {
                fields.insert(key.clone(), to_json_value(value)?);
            }
            Ok(JsonValue::Object(fields))
        }
    }
}

fn from_json_value(value: JsonValue) -> Result<JavserValue, String> {
    match value {
        JsonValue::Null => Ok(JavserValue::Null),
        JsonValue::Bool(value) => Ok(JavserValue::Bool(value)),
        JsonValue::String(value) => Ok(JavserValue::String(value)),
        JsonValue::Number(value) => {
            if let Some(integer) = value.as_i64() {
                Ok(JavserValue::Int(integer))
            } else if let Some(float) = value.as_f64() {
                if !float.is_finite() {
                    return Err("JSON number is outside the supported numeric range".to_string());
                }
                Ok(JavserValue::Float(float))
            } else {
                Err("JSON number is outside the supported numeric range".to_string())
            }
        }
        JsonValue::Array(values) => {
            let items = values.into_iter().map(from_json_value).collect::<Result<Vec<_>, _>>()?;
            Ok(JavserValue::Array(JavserArray::new(items)))
        }
        JsonValue::Object(fields) => {
            let mut object = JavserObject::new();
            for (key, value) in fields {
                object.set(key, from_json_value(value)?);
            }
            Ok(JavserValue::Object(object))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::{JavserList, JavserMap};

    #[test]
    fn serializes_primitive_values() {
        assert_eq!(to_json(&JavserValue::String("hello".into())).unwrap(), "\"hello\"");
        assert_eq!(to_json(&JavserValue::Int(42)).unwrap(), "42");
        assert_eq!(to_json(&JavserValue::Bool(true)).unwrap(), "true");
        assert_eq!(to_json(&JavserValue::Null).unwrap(), "null");
    }

    #[test]
    fn escapes_strings_using_json_rules() {
        let value = JavserValue::String("line 1\n\"quoted\"".into());
        let encoded = to_json(&value).unwrap();
        assert_eq!(from_json(&encoded).unwrap(), value);
    }

    #[test]
    fn serializes_nested_collections() {
        let mut object = JavserObject::new();
        object.set("name", JavserValue::String("Javy".into()));
        object.set(
            "scores",
            JavserValue::List(JavserList::new(vec![
                JavserValue::Int(10),
                JavserValue::Float(9.5),
            ])),
        );
        let value = JavserValue::Object(object);
        let encoded = to_json_pretty(&value).unwrap();
        let decoded = from_json(&encoded).unwrap();

        let expected = from_json(r#"{"name":"Javy","scores":[10,9.5]}"#).unwrap();
        assert_eq!(decoded, expected);
    }

    #[test]
    fn serializes_maps_as_json_objects() {
        let mut map = JavserMap::new();
        map.insert("enabled", JavserValue::Bool(true));
        let encoded = to_json(&JavserValue::Map(map)).unwrap();
        assert_eq!(encoded, r#"{"enabled":true}"#);
    }

    #[test]
    fn parses_all_json_value_kinds() {
        let value = from_json(r#"{"items":[1,"two",false,null],"ratio":1.25}"#).unwrap();
        let object = match value {
            JavserValue::Object(object) => object,
            other => panic!("expected object, got {}", other.type_name()),
        };
        assert_eq!(object.get("ratio"), Some(&JavserValue::Float(1.25)));
        assert!(matches!(object.get("items"), Some(JavserValue::Array(_))));
    }

    #[test]
    fn rejects_invalid_json() {
        assert!(from_json(r#"{"missing":}"#).is_err());
        assert!(validate_json("[1,]").is_err());
    }

    #[test]
    fn rejects_non_finite_floats() {
        assert!(to_json(&JavserValue::Float(f64::NAN)).is_err());
        assert!(to_json(&JavserValue::Float(f64::INFINITY)).is_err());
    }

    #[test]
    fn validates_complete_json_values() {
        assert!(validate_json(r#"{"ok":[1,2,3]}"#).is_ok());
        assert!(validate_json("true").is_ok());
        assert!(validate_json("true false").is_err());
    }
}
