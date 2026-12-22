//! Reports: what the compiler tells the reader about a narration.

pub mod json;

pub use json::{
    Report, internal_error_report, mismatch_report, syntax_error_report, to_json, to_report,
};
