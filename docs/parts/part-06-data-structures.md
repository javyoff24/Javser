# Part 6 — Data Structures

## Part 6.1: Foundation

Introduces the Rust-side data model for four collection kinds:

- **Array:** ordered, index-addressable sequence with read-only access in this milestone.
- **List:** ordered, growable sequence with push, insert, and remove operations.
- **Object:** named fields for structured records.
- **Map:** string-keyed values for dynamic key/value data.

Collections can contain any JavserValue, including nested collections. BTreeMap provides deterministic key ordering.

## Proposed Javser syntax

```javser
let numbers = [10, 20, 30]
let names = list["Javy", "Alex"]
let user = {
    name: "Javy",
    age: 18,
    active: true
}
let settings = map[
    "theme": "dark",
    "language": "uz"
]
```

This syntax is a proposal only. Part 6.1 does not parse or execute these declarations; Part 1 still accepts primitive literal declarations only.

## Rust API

- JavserArray::new, get, len, items
- JavserList::new, get, push, insert, remove
- JavserObject::set, get, remove
- JavserMap::insert, get, remove
- JavserValue::type_name

Run tests with cargo test.

## Not included yet

Collection literal parsing, indexing syntax, mutation syntax in .jvs, iteration, and runtime execution are planned for later milestones.

## Part 6.2: Collection operations

The Rust API now supports:

- `get_index(value, index)` — read an array/list element.
- `set_index(value, index, new_value)` — replace an element and return its old value.
- `remove_index(value, index)` — remove an element; following elements shift left.
- `get_key(value, key)` — read an object field or map entry.
- `set_key(value, key, new_value)` — insert or replace a named value.
- `remove_key(value, key)` — remove a named value.

Invalid indexes and using the wrong key/index kind return descriptive errors. Missing object fields and map keys also return errors for reads; removing a missing key returns `None`.

These are library-level operations only. Javser source syntax such as `items[0]` and `user.name` is not parsed or executed yet.
