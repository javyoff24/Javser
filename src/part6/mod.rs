//! Part 6: data structures foundation and utilities.
pub mod advanced;
pub mod algorithms;
pub mod collections;
pub mod nested;
pub mod operations;
pub mod utilities;
pub mod iterators;
pub mod serialization;
pub mod validation;
pub mod values;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod integration_tests;
pub use algorithms::{all, any, average, fold, skip, sum, take};
pub use advanced::{count, index_of, last_index_of, length, max, min, unique};
pub use collections::{JavserList, JavserMap, JavserObject};
pub use values::{JavserArray, JavserValue};
pub use operations::{get_index, get_key, remove_index, remove_key, set_index, set_key};
pub use nested::{get_path, remove_path, set_path, PathSegment};
pub use utilities::{clear, contains, filter, find, map, reverse, sort};
pub use iterators::{for_each, iter, iter_enumerate, JavserIter};
pub use serialization::{from_json, to_json, to_json_pretty, validate_json};
pub use validation::{
    is_type, validate_collection_items, validate_number_range, validate_object,
    validate_string_length, validate_type, value_type, FieldRule, ObjectSchema, ValueType,
};
