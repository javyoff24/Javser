//! Part 6: data structures foundation.
pub mod collections;
pub mod operations;
pub mod values;
#[cfg(test)]
mod tests;
pub use collections::{JavserList, JavserMap, JavserObject};
pub use values::{JavserArray, JavserValue};
pub use operations::{get_index, get_key, remove_index, remove_key, set_index, set_key};
