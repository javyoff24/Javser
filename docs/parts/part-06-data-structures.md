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
