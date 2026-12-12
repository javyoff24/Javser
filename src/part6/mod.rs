//! Part 6: data structures foundation.
pub mod collections;
pub mod values;
#[cfg(test)]
mod tests;
pub use collections::{JavserList, JavserMap, JavserObject};
pub use values::{JavserArray, JavserValue};
