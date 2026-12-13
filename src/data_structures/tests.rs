use super::*;

#[test]
fn array_preserves_order_and_supports_lookup() {
    let array = JavserArray::new(vec![JavserValue::Int(4), JavserValue::Int(9)]);
    assert_eq!(array.len(), 2);
    assert_eq!(array.get(0), Some(&JavserValue::Int(4)));
    assert_eq!(array.get(1), Some(&JavserValue::Int(9)));
}

#[test]
fn collection_values_report_types() {
    assert_eq!(JavserValue::Array(JavserArray::default()).type_name(), "array");
    assert_eq!(JavserValue::List(JavserList::default()).type_name(), "list");
    assert_eq!(JavserValue::Object(JavserObject::default()).type_name(), "object");
    assert_eq!(JavserValue::Map(JavserMap::default()).type_name(), "map");
}
