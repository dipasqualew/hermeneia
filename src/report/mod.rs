//! Reports: what the compiler tells the reader about a narration.

pub mod json;

pub use json::{Report, syntax_error_report, to_json, to_report};
