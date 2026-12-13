//! Cross-module integration tests for Part 6 public APIs.
use super::*;

fn sample_user() -> JavserValue {
    let mut profile = JavserObject::new();
    profile.set("name", JavserValue::String("Javy".into()));
    profile.set("age", JavserValue::Int(20));

    let mut settings = JavserMap::new();
    settings.insert("theme", JavserValue::String("dark".into()));

    let mut user = JavserObject::new();
    user.set("profile", JavserValue::Object(profile));
    user.set("settings", JavserValue::Map(settings));
    user.set(
        "scores",
        JavserValue::Array(JavserArray::new(vec![
            JavserValue::Int(8),
            JavserValue::Int(10),
            JavserValue::Int(6),
        ])),
    );
    JavserValue::Object(user)
}

#[test]
fn object_schema_nested_paths_and_json_round_trip_work_together() {
    let mut user = sample_user();
    let profile_schema = ObjectSchema::new(vec![
        FieldRule::required("name", ValueType::String),
        FieldRule::required("age", ValueType::Int),
    ]);
    let profile = get_path(&user, &[PathSegment::from("profile")]).unwrap();
    validate_object(profile, &profile_schema).unwrap();

    let name_path = [PathSegment::from("profile"), PathSegment::from("name")];
    assert_eq!(get_path(&user, &name_path).unwrap(), &JavserValue::String("Javy".into()));
    set_path(&mut user, &name_path, JavserValue::String("Javser".into())).unwrap();
    validate_string_length(get_path(&user, &name_path).unwrap(), 3, Some(24)).unwrap();

    let json = to_json_pretty(&user).unwrap();
    validate_json(&json).unwrap();
    let decoded = from_json(&json).unwrap();
    // JSON normalizes Map to Object, so compare the values that must survive
    // exactly and verify the documented container normalization separately.
    assert_eq!(get_path(&decoded, &name_path).unwrap(), &JavserValue::String("Javser".into()));
    let decoded_theme = [
        PathSegment::from("settings"),
        PathSegment::from("theme"),
    ];
    assert_eq!(get_path(&decoded, &decoded_theme).unwrap(), &JavserValue::String("dark".into()));
    assert!(matches!(get_key(&decoded, "settings").unwrap(), JavserValue::Object(_)));
}

#[test]
fn collection_operations_algorithms_and_validation_compose() {
    let scores = get_key(&sample_user(), "scores").unwrap().clone();
    validate_collection_items(&scores, ValueType::Int).unwrap();

    let ordered = sort(&scores).unwrap();
    assert_eq!(ordered, JavserValue::Array(JavserArray::new(vec![
        JavserValue::Int(6), JavserValue::Int(8), JavserValue::Int(10),
    ])));
    assert_eq!(sum(&ordered).unwrap(), JavserValue::Int(24));
    assert_eq!(average(&ordered).unwrap(), Some(8.0));
    assert!(any(&ordered, |item| matches!(item, JavserValue::Int(n) if *n == 10)).unwrap());
    assert!(all(&ordered, |item| matches!(item, JavserValue::Int(n) if *n >= 6)).unwrap());
    assert_eq!(length(&take(&ordered, 2).unwrap()).unwrap(), 2);
    assert_eq!(fold(&ordered, JavserValue::Int(0), |acc, item| {
        match (acc, item) {
            (JavserValue::Int(total), JavserValue::Int(value)) => JavserValue::Int(total + value),
            _ => JavserValue::Null,
        }
    }).unwrap(), JavserValue::Int(24));
}

#[test]
fn object_map_and_key_operations_preserve_distinct_kinds() {
    let mut value = sample_user();
    let theme_path = [PathSegment::from("settings"), PathSegment::from("theme")];
    assert_eq!(get_path(&value, &theme_path).unwrap(), &JavserValue::String("dark".into()));
    set_path(&mut value, &theme_path, JavserValue::String("light".into())).unwrap();
    assert_eq!(get_path(&value, &theme_path).unwrap(), &JavserValue::String("light".into()));

    let encoded = to_json(&value).unwrap();
    let decoded = from_json(&encoded).unwrap();
    // JSON objects normalize to JavserObject, while Javser maps remain maps only in memory.
    assert!(matches!(get_key(&decoded, "settings").unwrap(), JavserValue::Object(_)));
}

#[test]
fn iterators_and_collection_transforms_keep_order() {
    let values = JavserValue::List(JavserList::new(vec![
        JavserValue::Int(1), JavserValue::Int(2), JavserValue::Int(3), JavserValue::Int(4),
    ]));
    let collected: Vec<i64> = iter(&values).unwrap().map(|item| match item {
        JavserValue::Int(number) => *number,
        _ => 0,
    }).collect();
    assert_eq!(collected, vec![1, 2, 3, 4]);

    let evens = filter(&values, |item| matches!(item, JavserValue::Int(number) if number % 2 == 0)).unwrap();
    assert_eq!(evens, JavserValue::List(JavserList::new(vec![
        JavserValue::Int(2), JavserValue::Int(4),
    ])));
    let reversed = reverse(&evens).unwrap();
    assert_eq!(reversed, JavserValue::List(JavserList::new(vec![
        JavserValue::Int(4), JavserValue::Int(2),
    ])));
}

#[test]
fn mutations_report_results_and_invalid_operations_fail_safely() {
    let mut values = JavserValue::Array(JavserArray::new(vec![
        JavserValue::Int(1), JavserValue::Int(2),
    ]));
    assert_eq!(set_index(&mut values, 1, JavserValue::Int(5)).unwrap(), JavserValue::Int(2));
    assert_eq!(remove_index(&mut values, 0).unwrap(), JavserValue::Int(1));
    assert_eq!(clear(&mut values).unwrap(), 1);
    assert!(validate_collection_items(&values, ValueType::Int).is_ok());
    assert!(set_index(&mut values, 10, JavserValue::Null).is_err());
    assert!(validate_number_range(&JavserValue::Int(5), Some(0.0), Some(10.0)).is_ok());
}
