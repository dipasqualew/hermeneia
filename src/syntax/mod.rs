//! Narration language: the syntax tree and the parser that builds it.

pub mod ast;
pub mod parser;

pub use ast::{Arg, Atom, Expression, Predication, Program, Span};
pub use parser::{DiagnosticCode, SyntaxDiagnostic, parse};
