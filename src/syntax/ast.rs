//! The syntax tree of a narration program.
//!
//! These are plain value types. The parser builds them once and nothing changes them afterwards.

/// A region of the program text.
///
/// Lines and columns are 1-based, and columns count Unicode scalar values. `end_column` is
/// exclusive: it is one past the last character (AS-9). A zero-width span has
/// `column == end_column` on the same line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

/// A parsed narration program: its atoms, in textual order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub atoms: Vec<Atom>,
}

/// One narrative atom, such as `A1 loses_again(Orpheus, Eurydice)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atom {
    /// The atom's ID, such as `A1`: as written, or assigned by position when the program has none.
    pub id: String,
    pub expression: Expression,
    /// The quotation from the passage on the atom's `source` line, unescaped.
    pub source: Option<String>,
    /// The words that present the atom as an inference, such as `Therefore`, in textual order.
    /// They are evidence of what the narrator claims, never a warrant for it (FL-3).
    pub markers: Vec<String>,
    /// From the start of the atom's first line to the end of the atom's last line (AS-9).
    pub span: Span,
}

/// A predicate applied to ground arguments, such as `loses_again(Orpheus, Eurydice)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    pub predicate: String,
    pub args: Vec<Arg>,
}

/// A ground argument of an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arg {
    /// A named entity, such as `Orpheus`.
    Constant(String),
    /// A quoted string, unescaped.
    String(String),
}
