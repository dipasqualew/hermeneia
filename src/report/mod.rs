//! Reports: what the compiler tells the reader about a narration.

pub mod json;
pub mod packet;
pub mod reading;
pub mod translation;

pub use json::{
    Report, internal_error_report, mismatch_report, syntax_error_report, to_json, to_report,
};
pub use packet::packet;
pub use reading::{Reading, one_line};
pub use translation::{SourceCheck, check_sources, unparsed};
