# Part 6 — Data Structures

## Part 6.1: Foundation

Introduces the Rust-side data model for four collection kinds:

- **Array:** ordered, index-addressable sequence.
- **List:** ordered, growable sequence with push, insert, and remove operations.
- **Object:** named fields for structured records.
- **Map:** string-keyed values for dynamic key/value data.

Collections can contain any JavserValue, including nested collections. BTreeMap provides deterministic key ordering.

## Proposed Javser syntax

See [examples/part6_data_structures.jvs](../../examples/part6_data_structures.jvs). This syntax is a proposal only. The current source parser does not parse or execute collection declarations.

## Rust API

- JavserArray: new, get, get_mut, set, remove, len, items
- JavserList: new, get, get_mut, push, insert, set, remove
- JavserObject: set, get, get_mut, remove
- JavserMap: insert, get, get_mut, remove
- JavserValue::type_name

## Part 6.2: Collection operations

- get_index / set_index / remove_index — array and list access by zero-based index.
- get_key / set_key / remove_key — object and map access by string key.

Invalid indexes and wrong collection kinds return descriptive errors. Missing key reads return errors; removing a missing key returns None.

## Part 6.3: Nested data structures

Nested collections can now be traversed using a typed path:

- PathSegment::Index(usize) selects an array/list element.
- PathSegment::Key(String) selects an object field/map entry.
- get_path(root, path) reads a deeply nested value.
- set_path(root, path, value) replaces a leaf and returns the old value.
- remove_path(root, path) removes a leaf and returns it.

Example Rust path: object -> list index 0 -> map key "profile" -> object key "name".

Paths must be non-empty. Every intermediate container must exist and match the segment kind; the API does not create missing intermediate containers automatically. Missing object/map keys are errors for deep replacement/removal.

These APIs operate on Rust values only. Nested access syntax shown in the .jvs example is documentation for a future parser/runtime milestone, not executable language syntax.

Run the full test suite with cargo test.


## Part 6.4: Collection utilities

The Rust API now provides non-mutating helpers for arrays and lists:

- `sort` — sorted copy of homogeneous numeric or string values.
- `reverse` — reversed copy.
- `contains` — equality membership check.
- `find` — first item matching a Rust predicate.
- `filter` — new collection containing matching items.
- `map` — transforms items into a new list.
- `clear` — empties an array, list, object, or map and returns the removed item count.

Sorting supports integers, floats, mixed numeric values, and strings; unsupported or mixed string/numeric collections return errors. The copy-producing operations do not mutate their input. These are Rust library APIs, not executable .jvs built-ins yet.


## Part 6.5: Collection iterators

Arrays and lists now expose borrowing iteration through the Rust API:

- `iter(value)` — visits values in insertion order without cloning.
- `iter_enumerate(value)` — yields zero-based index/value pairs.
- `for_each(value, callback)` — invokes a callback once per element in order.
- `JavserIter` implements `Iterator` and `ExactSizeIterator`.

Only arrays and lists are iterable in this milestone. Other values return a descriptive error. Iterators borrow the source, so they do not mutate or take ownership of it. These are Rust APIs; .jvs loop execution remains a future runtime feature.
