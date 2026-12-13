use super::{JavserValue, get_index, get_key, remove_index, remove_key, set_index, set_key};

/// One step in a nested collection path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathSegment {
    Index(usize),
    Key(String),
}

impl From<usize> for PathSegment {
    fn from(index: usize) -> Self { Self::Index(index) }
}
impl From<&str> for PathSegment {
    fn from(key: &str) -> Self { Self::Key(key.to_owned()) }
}

/// Read a value at a path such as object -> array -> object.
pub fn get_path<'a>(root: &'a JavserValue, path: &[PathSegment]) -> Result<&'a JavserValue, String> {
    let (first, rest) = path.split_first().ok_or_else(|| "Path cannot be empty".to_string())?;
    let child = match first {
        PathSegment::Index(index) => get_index(root, *index)?,
        PathSegment::Key(key) => get_key(root, key)?,
    };
    if rest.is_empty() { Ok(child) } else { get_path(child, rest) }
}

/// Replace the value at a nested path and return the previous value.
/// Intermediate containers must already exist; they are never created implicitly.
pub fn set_path(root: &mut JavserValue, path: &[PathSegment], value: JavserValue) -> Result<JavserValue, String> {
    let (first, rest) = path.split_first().ok_or_else(|| "Path cannot be empty".to_string())?;
    if rest.is_empty() {
        return match first {
            PathSegment::Index(index) => set_index(root, *index, value),
            PathSegment::Key(key) => {
                get_key(root, key)?;
                set_key(root, key.clone(), value)?
                    .ok_or_else(|| format!("Cannot replace missing key '{}'", key))
            },
        };
    }
    let child = get_child_mut(root, first)?;
    set_path(child, rest, value)
}

/// Remove the value at a nested path and return it.
pub fn remove_path(root: &mut JavserValue, path: &[PathSegment]) -> Result<JavserValue, String> {
    let (first, rest) = path.split_first().ok_or_else(|| "Path cannot be empty".to_string())?;
    if rest.is_empty() {
        return match first {
            PathSegment::Index(index) => remove_index(root, *index),
            PathSegment::Key(key) => remove_key(root, key)?
                .ok_or_else(|| format!("Cannot remove missing key '{}'", key)),
        };
    }
    let child = get_child_mut(root, first)?;
    remove_path(child, rest)
}

fn get_child_mut<'a>(value: &'a mut JavserValue, segment: &PathSegment) -> Result<&'a mut JavserValue, String> {
    match (value, segment) {
        (JavserValue::Array(items), PathSegment::Index(index)) =>
            items.get_mut(*index).ok_or_else(|| format!("Array index {} is out of bounds", index)),
        (JavserValue::List(items), PathSegment::Index(index)) =>
            items.get_mut(*index).ok_or_else(|| format!("List index {} is out of bounds", index)),
        (JavserValue::Object(object), PathSegment::Key(key)) =>
            object.get_mut(key).ok_or_else(|| format!("Object field '{}' was not found", key)),
        (JavserValue::Map(map), PathSegment::Key(key)) =>
            map.get_mut(key).ok_or_else(|| format!("Map key '{}' was not found", key)),
        (other, PathSegment::Index(_)) => Err(format!("Cannot use numeric index on {}", other.type_name())),
        (other, PathSegment::Key(_)) => Err(format!("Cannot use string key on {}", other.type_name())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::{JavserArray, JavserList, JavserMap, JavserObject};

    fn sample() -> JavserValue {
        let mut profile = JavserObject::new();
        profile.set("name", JavserValue::String("Javy".into()));
        let mut settings = JavserMap::new();
        settings.insert("profile", JavserValue::Object(profile));
        let mut users = JavserList::new(vec![JavserValue::Map(settings)]);
        let mut root = JavserObject::new();
        root.set("users", JavserValue::List(users));
        JavserValue::Object(root)
    }

    #[test]
    fn reads_deep_object_list_map_object_path() {
        let value = sample();
        let path = [PathSegment::from("users"), PathSegment::Index(0),
            PathSegment::from("profile"), PathSegment::from("name")];
        assert_eq!(get_path(&value, &path).unwrap(), &JavserValue::String("Javy".into()));
    }

    #[test]
    fn updates_and_removes_deep_values() {
        let mut value = sample();
        let path = [PathSegment::from("users"), PathSegment::Index(0),
            PathSegment::from("profile"), PathSegment::from("name")];
        assert_eq!(set_path(&mut value, &path, JavserValue::String("Javser".into())).unwrap(),
            JavserValue::String("Javy".into()));
        assert_eq!(remove_path(&mut value, &path).unwrap(), JavserValue::String("Javser".into()));
        assert!(get_path(&value, &path).is_err());
    }

    #[test]
    fn supports_nested_array_access() {
        let mut value = JavserValue::Array(JavserArray::new(vec![
            JavserValue::Array(JavserArray::new(vec![JavserValue::Int(7)]))
        ]));
        let path = [PathSegment::Index(0), PathSegment::Index(0)];
        assert_eq!(get_path(&value, &path).unwrap(), &JavserValue::Int(7));
        set_path(&mut value, &path, JavserValue::Int(9)).unwrap();
        assert_eq!(get_path(&value, &path).unwrap(), &JavserValue::Int(9));
    }

    #[test]
    fn rejects_empty_missing_and_mismatched_paths() {
        let mut value = sample();
        assert!(get_path(&value, &[]).is_err());
        assert!(set_path(&mut value, &[], JavserValue::Null).is_err());
        assert!(get_path(&value, &[PathSegment::Index(0)]).is_err());
        assert!(get_path(&value, &[PathSegment::from("missing")]).is_err());
    }
}
