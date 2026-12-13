use super::{JavserValue};

/// Borrowing iterator over array/list values.
pub struct JavserIter<'a> {
    inner: std::slice::Iter<'a, JavserValue>,
}

impl<'a> Iterator for JavserIter<'a> {
    type Item = &'a JavserValue;
    fn next(&mut self) -> Option<Self::Item> { self.inner.next() }
    fn size_hint(&self) -> (usize, Option<usize>) { self.inner.size_hint() }
}

impl ExactSizeIterator for JavserIter<'_> {}

/// Creates a borrowing iterator over an array or list.
pub fn iter(value: &JavserValue) -> Result<JavserIter<'_>, String> {
    let values = match value {
        JavserValue::Array(v) => v.items(),
        JavserValue::List(v) => v.items(),
        other => return Err(format!("iter requires an array or list, found {}", other.type_name())),
    };
    Ok(JavserIter { inner: values.iter() })
}

/// Creates an iterator yielding zero-based index/value pairs.
pub fn iter_enumerate(value: &JavserValue) -> Result<impl Iterator<Item = (usize, &JavserValue)>, String> {
    Ok(iter(value)?.enumerate())
}

/// Visits each array/list item in order with its zero-based index.
pub fn for_each<F>(value: &JavserValue, mut callback: F) -> Result<(), String>
where F: FnMut(usize, &JavserValue) {
    for (index, item) in iter_enumerate(value)? {
        callback(index, item);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::{JavserArray, JavserList};

    fn sample() -> JavserValue {
        JavserValue::Array(JavserArray::new(vec![
            JavserValue::String("a".into()),
            JavserValue::String("b".into()),
        ]))
    }

    #[test]
    fn iterator_yields_values_in_order() {
        let value = sample();
        let collected: Vec<_> = iter(&value).unwrap().cloned().collect();
        assert_eq!(collected, vec![JavserValue::String("a".into()), JavserValue::String("b".into())]);
    }

    #[test]
    fn enumerate_yields_indexes_and_values() {
        let value = sample();
        let pairs: Vec<_> = iter_enumerate(&value).unwrap().map(|(i, v)| (i, v.clone())).collect();
        assert_eq!(pairs, vec![(0, JavserValue::String("a".into())), (1, JavserValue::String("b".into()))]);
    }

    #[test]
    fn for_each_visits_every_item_once() {
        let value = sample();
        let mut seen = Vec::new();
        for_each(&value, |i, v| seen.push((i, v.clone()))).unwrap();
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[1].0, 1);
    }

    #[test]
    fn rejects_non_iterable_values() {
        assert!(iter(&JavserValue::Int(4)).is_err());
    }

    #[test]
    fn works_with_lists_and_empty_collections() {
        let list = JavserValue::List(JavserList::default());
        assert_eq!(iter(&list).unwrap().len(), 0);
    }
}
