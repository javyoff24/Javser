//! Runtime foundation for executing Javser programs.
//!
//! The runtime owns execution state and shares the language's structured values
//! and diagnostics. Statement evaluation is added in later runtime milestones.

mod context;

pub use context::{RuntimeContext, RuntimeResult, RuntimeValue};
