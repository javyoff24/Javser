use super::{JavserArray, JavserList, JavserValue};

fn items(value: &JavserValue) -> Result<&[JavserValue], String> {
    match value {
        JavserValue::Array(array) => Ok(array.items()),
        JavserValue::List(list) => Ok(list.items()),
        other => Err(format!("Expected array or list, found {}", other.type_name())),
    }
}

fn same_kind(source: &JavserValue, values: Vec<JavserValue>) -> JavserValue {
    if matches!(source, JavserValue::Array(_)) {
        JavserValue::Array(JavserArray::new(values))
    } else {
        JavserValue::List(JavserList::new(values))
    }
}

/// Sum an all-integer or mixed numeric collection. Integer overflow is reported.
pub fn sum(value: &JavserValue) -> Result<JavserValue, String> {
    let values = items(value)?;
    if values.iter().all(|item| matches!(item, JavserValue::Int(_))) {
        let total = values.iter().try_fold(0_i64, |acc, item| match item {
            JavserValue::Int(number) => acc.checked_add(*number),
            _ => None,
        }).ok_or_else(|| "Integer overflow while calculating sum".to_string())?;
        return Ok(JavserValue::Int(total));
    }

    if values.iter().all(|item| matches!(item, JavserValue::Int(_) | JavserValue::Float(_))) {
        let total = values.iter().fold(0.0, |acc, item| acc + match item {
            JavserValue::Int(number) => *number as f64,
            JavserValue::Float(number) => *number,
            _ => unreachable!(),
        });
        if !total.is_finite() {
            return Err("Non-finite result while calculating sum".into());
        }
        return Ok(JavserValue::Float(total));
    }

    if values.is_empty() {
        return Ok(JavserValue::Int(0));
    }
    Err("sum requires a collection containing only numbers".into())
}

/// Calculate the arithmetic mean. Empty collections return None.
pub fn average(value: &JavserValue) -> Result<Option<f64>, String> {
    let values = items(value)?;
    if values.is_empty() {
        return Ok(None);
    }
    if !values.iter().all(|item| matches!(item, JavserValue::Int(_) | JavserValue::Float(_))) {
        return Err("average requires a collection containing only numbers".into());
    }
    let total = values.iter().fold(0.0, |acc, item| acc + match item {
        JavserValue::Int(number) => *number as f64,
        JavserValue::Float(number) => *number,
        _ => unreachable!(),
    });
    let result = total / values.len() as f64;
    if !result.is_finite() {
        return Err("Non-finite result while calculating average".into());
    }
    Ok(Some(result))
}

/// Return true when at least one element satisfies the predicate.
pub fn any<F>(value: &JavserValue, predicate: F) -> Result<bool, String>
where
    F: FnMut(&JavserValue) -> bool,
{
    Ok(items(value)?.iter().any(predicate))
}

/// Return true when every element satisfies the predicate. Empty collections return true.
pub fn all<F>(value: &JavserValue, predicate: F) -> Result<bool, String>
where
    F: FnMut(&JavserValue) -> bool,
{
    Ok(items(value)?.iter().all(predicate))
}

/// Return the first N elements as a new collection of the same kind.
pub fn take(value: &JavserValue, count: usize) -> Result<JavserValue, String> {
    let selected = items(value)?.iter().take(count).cloned().collect();
    Ok(same_kind(value, selected))
}

/// Return all elements after skipping the first N, preserving collection kind.
pub fn skip(value: &JavserValue, count: usize) -> Result<JavserValue, String> {
    let selected = items(value)?.iter().skip(count).cloned().collect();
    Ok(same_kind(value, selected))
}

/// Fold values from left to right into an accumulator.
pub fn fold<F>(value: &JavserValue, initial: JavserValue, mut combine: F) -> Result<JavserValue, String>
where
    F: FnMut(JavserValue, &JavserValue) -> JavserValue,
{
    Ok(items(value)?.iter().fold(initial, |acc, item| combine(acc, item)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers() -> JavserValue {
        JavserValue::Array(JavserArray::new(vec![
            JavserValue::Int(1),
            JavserValue::Int(2),
            JavserValue::Int(3),
            JavserValue::Int(4),
        ]))
    }

    #[test]
    fn sums_integer_and_mixed_numeric_values() {
        assert_eq!(sum(&numbers()).unwrap(), JavserValue::Int(10));
        let mixed = JavserValue::List(JavserList::new(vec![
            JavserValue::Int(2), JavserValue::Float(0.5),
        ]));
        assert_eq!(sum(&mixed).unwrap(), JavserValue::Float(2.5));
        assert_eq!(sum(&JavserValue::Array(JavserArray::default())).unwrap(), JavserValue::Int(0));
    }

    #[test]
    fn reports_sum_overflow_and_non_numeric_values() {
        let overflow = JavserValue::Array(JavserArray::new(vec![
            JavserValue::Int(i64::MAX), JavserValue::Int(1),
        ]));
        assert!(sum(&overflow).is_err());
        assert!(sum(&JavserValue::Array(JavserArray::new(vec![JavserValue::Bool(true)]))).is_err());
    }

    #[test]
    fn calculates_average_and_handles_empty_collection() {
        assert_eq!(average(&numbers()).unwrap(), Some(2.5));
        let empty = JavserValue::List(JavserList::default());
        assert_eq!(average(&empty).unwrap(), None);
    }

    #[test]
    fn any_and_all_apply_predicates() {
        let values = numbers();
        assert!(any(&values, |item| matches!(item, JavserValue::Int(n) if *n > 3)).unwrap());
        assert!(!all(&values, |item| matches!(item, JavserValue::Int(n) if *n > 3)).unwrap());
        assert!(all(&JavserValue::Array(JavserArray::default()), |_| false).unwrap());
        assert!(!any(&JavserValue::Array(JavserArray::default()), |_| true).unwrap());
    }

    #[test]
    fn take_and_skip_preserve_collection_kind_and_order() {
        let values = numbers();
        let first = take(&values, 2).unwrap();
        let rest = skip(&values, 2).unwrap();
        assert!(matches!(first, JavserValue::Array(_)));
        let JavserValue::Array(first) = first else { unreachable!() };
        let JavserValue::Array(rest) = rest else { unreachable!() };
        assert_eq!(first.items(), &[JavserValue::Int(1), JavserValue::Int(2)]);
        assert_eq!(rest.items(), &[JavserValue::Int(3), JavserValue::Int(4)]);
        assert_eq!(take(&values, 0).unwrap(), JavserValue::Array(JavserArray::default()));
        assert_eq!(skip(&values, 99).unwrap(), JavserValue::Array(JavserArray::default()));
    }

    #[test]
    fn fold_accumulates_values() {
        let result = fold(&numbers(), JavserValue::Int(0), |acc, item| {
            match (acc, item) {
                (JavserValue::Int(a), JavserValue::Int(b)) => JavserValue::Int(a + b),
                _ => JavserValue::Null,
            }
        }).unwrap();
        assert_eq!(result, JavserValue::Int(10));
    }

    #[test]
    fn rejects_non_collection_inputs() {
        assert!(sum(&JavserValue::Null).is_err());
        assert!(average(&JavserValue::String("x".into())).is_err());
        assert!(take(&JavserValue::Bool(false), 1).is_err());
        assert!(skip(&JavserValue::Null, 1).is_err());
        assert!(any(&JavserValue::Null, |_| true).is_err());
        assert!(all(&JavserValue::Null, |_| true).is_err());
    }
}
