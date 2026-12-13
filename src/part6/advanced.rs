use super::{JavserArray, JavserList, JavserValue};

fn collection_items(value: &JavserValue) -> Result<&[JavserValue], String> {
    match value {
        JavserValue::Array(array) => Ok(array.items()),
        JavserValue::List(list) => Ok(list.items()),
        other => Err(format!("Expected array or list, found {}", other.type_name())),
    }
}

/// Count values equal to needle.
pub fn count(value: &JavserValue, needle: &JavserValue) -> Result<usize, String> {
    Ok(collection_items(value)?.iter().filter(|item| *item == needle).count())
}

/// Return the first zero-based position of needle, if present.
pub fn index_of(value: &JavserValue, needle: &JavserValue) -> Result<Option<usize>, String> {
    Ok(collection_items(value)?.iter().position(|item| item == needle))
}

/// Return the last zero-based position of needle, if present.
pub fn last_index_of(value: &JavserValue, needle: &JavserValue) -> Result<Option<usize>, String> {
    Ok(collection_items(value)?.iter().rposition(|item| item == needle))
}

/// Return the minimum numeric or string element. Empty collections return None.
pub fn min(value: &JavserValue) -> Result<Option<&JavserValue>, String> {
    extremum(value, false)
}

/// Return the maximum numeric or string element. Empty collections return None.
pub fn max(value: &JavserValue) -> Result<Option<&JavserValue>, String> {
    extremum(value, true)
}

fn extremum(value: &JavserValue, maximum: bool) -> Result<Option<&JavserValue>, String> {
    let items = collection_items(value)?;
    let Some(first) = items.first() else { return Ok(None); };
    match first {
        JavserValue::Int(_) | JavserValue::Float(_) => {
            if !items.iter().all(|item| matches!(item, JavserValue::Int(_) | JavserValue::Float(_))) {
                return Err("min/max requires all numeric values or all strings".into());
            }
            let number = |item: &JavserValue| match item {
                JavserValue::Int(n) => *n as f64,
                JavserValue::Float(n) => *n,
                _ => unreachable!(),
            };
            let mut best = first;
            for item in &items[1..] {
                let ordering = number(item).total_cmp(&number(best));
                if (maximum && ordering.is_gt()) || (!maximum && ordering.is_lt()) {
                    best = item;
                }
            }
            Ok(Some(best))
        }
        JavserValue::String(_) => {
            if !items.iter().all(|item| matches!(item, JavserValue::String(_))) {
                return Err("min/max requires all numeric values or all strings".into());
            }
            let mut best = first;
            for item in &items[1..] {
                let (JavserValue::String(candidate), JavserValue::String(current)) = (item, best) else { unreachable!() };
                let ordering = candidate.cmp(current);
                if (maximum && ordering.is_gt()) || (!maximum && ordering.is_lt()) {
                    best = item;
                }
            }
            Ok(Some(best))
        }
        _ => Err("min/max supports only numeric or string values".into()),
    }
}

/// Return a new collection with duplicates removed, preserving first occurrence order.
pub fn unique(value: &JavserValue) -> Result<JavserValue, String> {
    let source = collection_items(value)?;
    let mut result = Vec::new();
    for item in source {
        if !result.contains(item) {
            result.push(item.clone());
        }
    }
    if matches!(value, JavserValue::Array(_)) {
        Ok(JavserValue::Array(JavserArray::new(result)))
    } else {
        Ok(JavserValue::List(JavserList::new(result)))
    }
}

/// Return the number of elements in an array or list.
pub fn length(value: &JavserValue) -> Result<usize, String> {
    Ok(collection_items(value)?.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> JavserValue {
        JavserValue::List(JavserList::new(vec![
            JavserValue::Int(4),
            JavserValue::Int(2),
            JavserValue::Int(4),
            JavserValue::Int(1),
            JavserValue::Int(2),
        ]))
    }

    #[test]
    fn counts_and_finds_first_and_last_positions() {
        let value = sample();
        assert_eq!(count(&value, &JavserValue::Int(4)).unwrap(), 2);
        assert_eq!(index_of(&value, &JavserValue::Int(2)).unwrap(), Some(1));
        assert_eq!(last_index_of(&value, &JavserValue::Int(2)).unwrap(), Some(4));
        assert_eq!(index_of(&value, &JavserValue::Int(99)).unwrap(), None);
    }

    #[test]
    fn finds_numeric_minimum_and_maximum() {
        let value = sample();
        assert_eq!(min(&value).unwrap(), Some(&JavserValue::Int(1)));
        assert_eq!(max(&value).unwrap(), Some(&JavserValue::Int(4)));
    }

    #[test]
    fn finds_string_extremes() {
        let value = JavserValue::Array(JavserArray::new(vec![
            JavserValue::String("pear".into()),
            JavserValue::String("apple".into()),
        ]));
        assert_eq!(min(&value).unwrap(), Some(&JavserValue::String("apple".into())));
        assert_eq!(max(&value).unwrap(), Some(&JavserValue::String("pear".into())));
    }

    #[test]
    fn unique_preserves_first_occurrence_and_kind() {
        let value = sample();
        let result = unique(&value).unwrap();
        assert!(matches!(result, JavserValue::List(_)));
        let JavserValue::List(list) = result else { unreachable!() };
        assert_eq!(list.items(), &[JavserValue::Int(4), JavserValue::Int(2), JavserValue::Int(1)]);
    }

    #[test]
    fn length_and_empty_extrema_work() {
        let value = JavserValue::Array(JavserArray::default());
        assert_eq!(length(&value).unwrap(), 0);
        assert_eq!(min(&value).unwrap(), None);
        assert_eq!(max(&value).unwrap(), None);
    }

    #[test]
    fn rejects_unsupported_collection_and_mixed_extrema() {
        assert!(count(&JavserValue::Null, &JavserValue::Null).is_err());
        let mixed = JavserValue::Array(JavserArray::new(vec![
            JavserValue::Int(1), JavserValue::String("x".into()),
        ]));
        assert!(min(&mixed).is_err());
        assert!(max(&mixed).is_err());
    }
}
