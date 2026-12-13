//! Useful collection algorithms over Javser values.
use crate::data_structures::JavserValue;
pub fn unique(values: &[JavserValue]) -> Vec<JavserValue> {
    let mut result = Vec::new();
    for value in values { if !result.contains(value) { result.push(value.clone()); } }
    result
}
pub fn flatten_one_level(values: &[JavserValue]) -> Vec<JavserValue> {
    let mut result = Vec::new();
    for value in values {
        match value {
            JavserValue::Array(items) => result.extend(items.items().iter().cloned()),
            JavserValue::List(items) => result.extend(items.items().iter().cloned()),
            other => result.push(other.clone()),
        }
    }
    result
}
pub fn chunk<T: Clone>(values: &[T], size: usize) -> Result<Vec<Vec<T>>, String> {
    if size == 0 { return Err("chunk size must be greater than zero".into()); }
    Ok(values.chunks(size).map(|part| part.to_vec()).collect())
}
pub fn zip<T: Clone, U: Clone>(left: &[T], right: &[U]) -> Vec<(T, U)> {
    left.iter().cloned().zip(right.iter().cloned()).collect()
}
pub fn partition<T: Clone>(values: &[T], mut predicate: impl FnMut(&T) -> bool) -> (Vec<T>, Vec<T>) {
    let mut yes = Vec::new(); let mut no = Vec::new();
    for value in values { if predicate(value) { yes.push(value.clone()); } else { no.push(value.clone()); } }
    (yes, no)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_structures::{JavserArray, JavserList};
    #[test] fn collection_helpers_work() {
        let vals = vec![JavserValue::Int(1), JavserValue::Int(1), JavserValue::Int(2)];
        assert_eq!(unique(&vals), vec![JavserValue::Int(1), JavserValue::Int(2)]);
        let nested = vec![JavserValue::Array(JavserArray::new(vec![JavserValue::Int(3)])), JavserValue::List(JavserList::new(vec![JavserValue::Int(4)]))];
        assert_eq!(flatten_one_level(&nested), vec![JavserValue::Int(3), JavserValue::Int(4)]);
        assert_eq!(chunk(&[1,2,3], 2).unwrap(), vec![vec![1,2], vec![3]]);
    }
}
