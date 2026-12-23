//! Reports: what the compiler tells the reader about a narration.

pub mod json;
pub mod packet;
pub mod reading;
pub mod translation;
pub mod typed_packet;
pub mod typed_sources;

pub use json::{
    Report, internal_error_report, mismatch_report, syntax_error_report, to_json, to_report,
};
pub use packet::packet;
pub use reading::{Reading, one_line};
pub use translation::{SourceCheck, check_sources, unparsed};
pub use typed_packet::typed_packet;
pub use typed_sources::{Text, TypedSourceCheck, check_typed_sources};
