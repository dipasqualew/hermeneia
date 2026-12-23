//! Hermeneia: a language and compiler for computational hermeneutics.

pub mod cli;
pub mod compile;
pub mod hermeneutic;
pub mod modules;
mod replay;
pub mod report;
pub mod syntax;
pub mod view;

/// The crate version, as declared in `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
