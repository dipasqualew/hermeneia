//! Compilation: chooses which moves between atoms to assess, then classifies each one.

pub mod assess;
pub mod compiler;
pub mod matching;
pub mod scope;

pub use assess::{HERMENEUTICAL_LEAP, INDETERMINATE, Relationship, assess};
pub use compiler::{CompileResult, Diagnostic, Severity, check_header, compile};
pub use matching::{Bindings, match_pattern};
pub use scope::{AdjacentForward, Move, ScopePolicy};
