use super::{JavserArray, JavserList, JavserMap, JavserObject, JavserValue};

fn items(value: &JavserValue) -> Result<&[JavserValue], String> {
    match value {
        JavserValue::Array(v) => Ok(v.items()),
        JavserValue::List(v) => Ok(v.items()),
        other => Err(format!("Expected array or list, found {}", other.type_name())),
    }
}

fn from_items(is_array: bool, values: Vec<JavserValue>) -> JavserValue {
    if is_array { JavserValue::Array(JavserArray::new(values)) }
    else { JavserValue::List(JavserList::new(values)) }
}

/// Returns a sorted copy. Supported elements are all-int, numeric (int/float), or all-string.
pub fn sort(value: &JavserValue) -> Result<JavserValue, String> {
    let source = items(value)?;
    let mut values = source.to_vec();
    let kind = values.first().map(JavserValue::type_name);
    match kind {
        None => {}
        Some("int") | Some("float") => {
            if !values.iter().all(|v| matches!(v, JavserValue::Int(_) | JavserValue::Float(_))) {
                return Err("sort requires a homogeneous numeric collection or strings".into());
            }
            values.sort_by(|a, b| {
                let number = |v: &JavserValue| match v {
                    JavserValue::Int(n) => *n as f64,
                    JavserValue::Float(n) => *n,
                    _ => unreachable!(),
                };
                number(a).total_cmp(&number(b))
            });
        }
        Some("string") => {
            if !values.iter().all(|v| matches!(v, JavserValue::String(_))) {
                return Err("sort requires a homogeneous numeric collection or strings".into());
            }
            values.sort_by(|a, b| match (a, b) {
                (JavserValue::String(a), JavserValue::String(b)) => a.cmp(b),
                _ => unreachable!(),
            });
        }
        Some(_) => return Err("sort supports only numeric and string values".into()),
    }
    Ok(from_items(matches!(value, JavserValue::Array(_)), values))
}

/// Returns a reversed copy without mutating the source.
pub fn reverse(value: &JavserValue) -> Result<JavserValue, String> {
    let mut values = items(value)?.to_vec();
    values.reverse();
    Ok(from_items(matches!(value, JavserValue::Array(_)), values))
}

pub fn contains(value: &JavserValue, needle: &JavserValue) -> Result<bool, String> {
    Ok(items(value)?.contains(needle))
}

pub fn find<F>(value: &JavserValue, mut predicate: F) -> Result<Option<&JavserValue>, String>
where F: FnMut(&JavserValue) -> bool {
    Ok(items(value)?.iter().find(|item| predicate(item)))
}

pub fn filter<F>(value: &JavserValue, mut predicate: F) -> Result<JavserValue, String>
where F: FnMut(&JavserValue) -> bool {
    let selected = items(value)?.iter().filter(|item| predicate(item)).cloned().collect();
    Ok(from_items(matches!(value, JavserValue::Array(_)), selected))
}

/// Maps array/list elements into a new list. The input is never mutated.
pub fn map<F>(value: &JavserValue, transform: F) -> Result<JavserList, String>
where F: FnMut(&JavserValue) -> JavserValue {
    Ok(JavserList::new(items(value)?.iter().map(transform).collect()))
}

/// Removes all entries from a mutable collection and returns the number removed.
pub fn clear(value: &mut JavserValue) -> Result<usize, String> {
    match value {
        JavserValue::Array(v) => { let n = v.len(); v.clear(); Ok(n) }
        JavserValue::List(v) => { let n = v.len(); v.clear(); Ok(n) }
        JavserValue::Object(v) => { let n = v.len(); v.clear(); Ok(n) }
        JavserValue::Map(v) => { let n = v.len(); v.clear(); Ok(n) }
        other => Err(format!("clear requires a collection, found {}", other.type_name())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ints() -> JavserValue {
        JavserValue::Array(JavserArray::new(vec![
            JavserValue::Int(3), JavserValue::Int(1), JavserValue::Int(2),
        ]))
    }

    #[test]
    fn sorts_numbers_without_mutating_input() {
        let input = ints();
        let sorted = sort(&input).unwrap();
        assert_eq!(items(&sorted).unwrap(), &[JavserValue::Int(1), JavserValue::Int(2), JavserValue::Int(3)]);
        assert_eq!(items(&input).unwrap()[0], JavserValue::Int(3));
    }

    #[test]
    fn reverses_and_preserves_collection_kind() {
        let result = reverse(&JavserValue::List(JavserList::new(vec![JavserValue::Int(1), JavserValue::Int(2)]))).unwrap();
        assert!(matches!(result, JavserValue::List(_)));
        assert_eq!(items(&result).unwrap(), &[JavserValue::Int(2), JavserValue::Int(1)]);
    }

    #[test]
    fn contains_and_find_work() {
        let input = ints();
        assert!(contains(&input, &JavserValue::Int(1)).unwrap());
        assert_eq!(find(&input, |v| *v == JavserValue::Int(2)).unwrap(), Some(&JavserValue::Int(2)));
        assert_eq!(find(&input, |v| *v == JavserValue::Int(9)).unwrap(), None);
    }

    #[test]
    fn filter_and_map_create_new_results() {
        let input = ints();
        let filtered = filter(&input, |v| matches!(v, JavserValue::Int(n) if *n > 1)).unwrap();
        assert_eq!(items(&filtered).unwrap(), &[JavserValue::Int(3), JavserValue::Int(2)]);
        let mapped = map(&input, |v| match v { JavserValue::Int(n) => JavserValue::Int(n * 2), other => other.clone() }).unwrap();
        assert_eq!(mapped.items(), &[JavserValue::Int(6), JavserValue::Int(2), JavserValue::Int(4)]);
    }

    #[test]
    fn clear_empties_collections_and_reports_count() {
        let mut value = ints();
        assert_eq!(clear(&mut value).unwrap(), 3);
        assert!(items(&value).unwrap().is_empty());
    }

    #[test]
    fn sort_rejects_unsupported_and_mixed_values() {
        assert!(sort(&JavserValue::Array(JavserArray::new(vec![JavserValue::Bool(true)]))).is_err());
        assert!(sort(&JavserValue::Array(JavserArray::new(vec![JavserValue::Int(1), JavserValue::String("x".into())]))).is_err());
    }
}
