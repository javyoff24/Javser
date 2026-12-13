# Part 6 — Data Structures

## Part 6.1: Foundation

Introduces the Rust-side data model for four collection kinds:

- **Array:** ordered, index-addressable sequence.
- **List:** ordered, growable sequence with push, insert, and remove operations.
- **Object:** named fields for structured records.
- **Map:** string-keyed values for dynamic key/value data.

Collections can contain any JavserValue, including nested collections. BTreeMap provides deterministic key ordering.

The proposed syntax in the part6_data_structures.jvs example is documentation only; the source parser does not parse or execute collection declarations.

## Part 6.2: Collection operations

- get_index / set_index / remove_index — array and list access by zero-based index.
- get_key / set_key / remove_key — object and map access by string key.

Invalid indexes and wrong collection kinds return descriptive errors.

## Part 6.3: Nested data structures

- PathSegment::Index(usize) selects an array/list element.
- PathSegment::Key(String) selects an object field/map entry.
- get_path, set_path, and remove_path read, update, and remove deep values.

Paths must be non-empty. Intermediate containers must exist and match the segment kind; missing intermediate containers are not created automatically.

## Part 6.4: Collection utilities

- sort — sorted copy of homogeneous numeric or string values.
- reverse — reversed copy.
- contains — equality membership check.
- find — first item matching a Rust predicate.
- filter — new collection containing matching items.
- map — transforms items into a new list.
- clear — empties an array, list, object, or map and returns the removed item count.

Sorting supports integers, floats, mixed numeric values, and strings. These helpers are Rust APIs, not executable .jvs built-ins.

## Part 6.5: Collection iterators

Arrays and lists expose borrowing iteration:

- iter(value) — visits values in insertion order without cloning.
- iter_enumerate(value) — yields zero-based index/value pairs.
- for_each(value, callback) — invokes a callback once per element in order.
- JavserIter implements Iterator and ExactSizeIterator.

Only arrays and lists are iterable in this milestone. Iterators borrow the source and do not mutate or take ownership of it.

## Part 6.6: JSON serialization

The serialization module exposes four public functions:

- to_json(&JavserValue) — compact JSON string.
- to_json_pretty(&JavserValue) — readable, indented JSON string.
- from_json(&str) — parse JSON into a JavserValue.
- validate_json(&str) — validate one complete JSON value.

### Type mapping

| Javser value | JSON representation | Parsed Javser value |
|---|---|---|
| String | string | String |
| Int / Float | number | Int / Float |
| Bool | boolean | Bool |
| Null | null | Null |
| Array / List | array | Array |
| Object / Map | object | Object |

Standard JSON does not encode whether an array originated as a Javser Array or List, nor whether an object originated as Object or Map. Parsing therefore normalizes JSON arrays to JavserArray and JSON objects to JavserObject.

Non-finite floats (NaN and positive/negative infinity) cannot be represented by standard JSON and return an error during serialization. Invalid JSON and unsupported numeric ranges also return descriptive errors.

### Rust example

~~~rust
use javser::part6::{from_json, to_json, JavserValue};

let original = JavserValue::Int(42);
let encoded = to_json(&original)?;
let decoded = from_json(&encoded)?;
assert_eq!(original, decoded);
~~~

These APIs operate on Rust-side values. Collection literals and JSON functions in the .jvs example remain proposed syntax and are not parsed or executed by the language runtime yet.

## Part 6.7: Search and advanced operations

The advanced module exports:

- count(collection, value) — number of equal elements.
- index_of(collection, value) — first zero-based matching index.
- last_index_of(collection, value) — last zero-based matching index.
- min(collection) / max(collection) — smallest/largest numeric or string element; empty collections return None.
- unique(collection) — removes duplicates while preserving first occurrence order and collection kind.
- length(collection) — number of elements in an array or list.

Search and length operations accept arrays and lists. min/max accept all-numeric or all-string collections; mixed types and unsupported values return errors. Numeric comparisons support mixed integers and floats. These are Rust library APIs, not executable .jvs built-ins yet.

## Part 6.8: Collection algorithms

The algorithms module exports:

- sum(collection) — sum of integer or mixed numeric elements. Integer overflow and non-finite floating-point results return errors; an empty collection sums to integer zero.
- average(collection) — arithmetic mean as f64; empty collections return None.
- any(collection, predicate) — true if at least one element matches.
- all(collection, predicate) — true if every element matches; empty collections return true.
- take(collection, n) — first n elements in a new collection.
- skip(collection, n) — collection after skipping the first n elements.
- fold(collection, initial, callback) — left-to-right accumulation into a single value.

All operations accept arrays and lists. take and skip preserve the input collection kind and do not mutate the source. Predicates and fold callbacks are Rust closures; these APIs are not executable .jvs built-ins yet.

## Part 6.9: Data validation and type safety

The validation module provides reusable checks for values before application code consumes them.

- `ValueType` — enum describing all nine Javser runtime value kinds.
- `value_type(value)` — inspect a value's exact runtime type.
- `is_type(value, expected)` / `validate_type(value, expected)` — boolean or error-returning exact type check.
- `validate_number_range(value, min, max)` — inclusive numeric bounds for integers and floats. Either bound may be omitted; invalid ranges and non-finite values are rejected.
- `validate_string_length(value, min, max)` — inclusive Unicode character-count bounds.
- `validate_collection_items(value, expected)` — require every Array/List element to have one exact type; errors include the failing index.
- `FieldRule::required` / `FieldRule::optional` — define required and optional object fields.
- `ObjectSchema::new(fields)` — define a schema; unknown fields are rejected by default. Call `allowing_unknown_fields()` to permit them.
- `validate_object(value, schema)` — check required fields, field types, duplicate schema rules, and unknown fields.

Object schemas validate one level of fields. Nested objects can be checked by applying another schema to the nested value. These validation functions are Rust library APIs; the proposed syntax in `examples/part6_validation.jvs` is documentation only and is not yet parsed or executed by the language runtime.

## Part 6.10: Integration and completion

The cross-module integration tests exercise combinations of the public APIs rather than testing each module in isolation:

- Validate object fields, read and update nested paths, then serialize and parse the complete object.
- Validate collection element types, sort values, calculate sum and average, run predicates, slice, and fold.
- Verify that object and map distinctions behave as expected in memory and normalize to objects after JSON parsing.
- Iterate lists and apply filtering and reversing while preserving order and collection kind.
- Combine indexed mutation, removal, clearing, and validation, including safe failure on invalid indexes.

Run the complete suite with `cargo test --all-targets`, or only the integration tests with `cargo test --lib part6::integration_tests`.

Part 6 is complete as a Rust-side data-structures library milestone. Collection syntax in the .jvs examples remains documentation only; the source parser/runtime does not yet parse or execute these collection expressions. Runtime integration is a separate future compiler milestone.
