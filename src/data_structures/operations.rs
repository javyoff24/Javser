use super::{JavserValue};

/// Read an element from an array or list by zero-based index.
pub fn get_index(value: &JavserValue, index: usize) -> Result<&JavserValue, String> {
    match value {
        JavserValue::Array(items) => items.get(index).ok_or_else(|| format!("Array index {} is out of bounds", index)),
        JavserValue::List(items) => items.get(index).ok_or_else(|| format!("List index {} is out of bounds", index)),
        other => Err(format!("Cannot use numeric index on {}", other.type_name())),
    }
}

/// Replace an array/list element and return the previous value.
pub fn set_index(value: &mut JavserValue, index: usize, new_value: JavserValue) -> Result<JavserValue, String> {
    match value {
        JavserValue::Array(items) => items.set(index, new_value),
        JavserValue::List(items) => items.set(index, new_value),
        other => Err(format!("Cannot assign numeric index on {}", other.type_name())),
    }
}

/// Remove an array/list element and return it. Later elements shift left.
pub fn remove_index(value: &mut JavserValue, index: usize) -> Result<JavserValue, String> {
    match value {
        JavserValue::Array(items) => items.remove(index),
        JavserValue::List(items) => items.remove(index),
        other => Err(format!("Cannot remove numeric index from {}", other.type_name())),
    }
}

/// Read a named field from an object or a string-keyed map.
pub fn get_key<'a>(value: &'a JavserValue, key: &str) -> Result<&'a JavserValue, String> {
    match value {
        JavserValue::Object(object) => object.get(key).ok_or_else(|| format!("Object field '{}' was not found", key)),
        JavserValue::Map(map) => map.get(key).ok_or_else(|| format!("Map key '{}' was not found", key)),
        other => Err(format!("Cannot use string key on {}", other.type_name())),
    }
}

/// Set an object field or map entry and return the previous value, if any.
pub fn set_key(value: &mut JavserValue, key: impl Into<String>, new_value: JavserValue) -> Result<Option<JavserValue>, String> {
    let key = key.into();
    match value {
        JavserValue::Object(object) => Ok(object.set(key, new_value)),
        JavserValue::Map(map) => Ok(map.insert(key, new_value)),
        other => Err(format!("Cannot assign string key on {}", other.type_name())),
    }
}

/// Remove an object field or map entry.
pub fn remove_key(value: &mut JavserValue, key: &str) -> Result<Option<JavserValue>, String> {
    match value {
        JavserValue::Object(object) => Ok(object.remove(key)),
        JavserValue::Map(map) => Ok(map.remove(key)),
        other => Err(format!("Cannot remove string key from {}", other.type_name())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::{JavserArray, JavserList, JavserMap, JavserObject};

    #[test]
    fn array_index_can_be_read_updated_and_removed() {
        let mut value = JavserValue::Array(JavserArray::new(vec![JavserValue::Int(5), JavserValue::Int(8)]));
        assert_eq!(get_index(&value, 1).unwrap(), &JavserValue::Int(8));
        assert_eq!(set_index(&mut value, 1, JavserValue::Int(9)).unwrap(), JavserValue::Int(8));
        assert_eq!(remove_index(&mut value, 0).unwrap(), JavserValue::Int(5));
        assert_eq!(get_index(&value, 0).unwrap(), &JavserValue::Int(9));
    }

    #[test]
    fn list_index_operations_work() {
        let mut value = JavserValue::List(JavserList::new(vec![JavserValue::Bool(true)]));
        set_index(&mut value, 0, JavserValue::Bool(false)).unwrap();
        assert_eq!(get_index(&value, 0).unwrap(), &JavserValue::Bool(false));
    }

    #[test]
    fn object_and_map_support_key_operations() {
        let mut object = JavserObject::new();
        object.set("name", JavserValue::String("Javy".into()));
        let mut object_value = JavserValue::Object(object);
        assert_eq!(get_key(&object_value, "name").unwrap(), &JavserValue::String("Javy".into()));
        set_key(&mut object_value, "age", JavserValue::Int(18)).unwrap();
        assert_eq!(remove_key(&mut object_value, "age").unwrap(), Some(JavserValue::Int(18)));

        let mut map = JavserMap::new();
        map.insert("enabled", JavserValue::Bool(true));
        let mut map_value = JavserValue::Map(map);
        assert_eq!(get_key(&map_value, "enabled").unwrap(), &JavserValue::Bool(true));
        assert_eq!(remove_key(&mut map_value, "enabled").unwrap(), Some(JavserValue::Bool(true)));
    }

    #[test]
    fn invalid_indexes_and_value_kinds_return_errors() {
        let mut value = JavserValue::Array(JavserArray::default());
        assert!(get_index(&value, 0).is_err());
        assert!(set_index(&mut value, 0, JavserValue::Null).is_err());
        assert!(get_key(&value, "x").is_err());
        assert!(remove_index(&mut JavserValue::Null, 0).is_err());
    }
}
