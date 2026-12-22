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

/// A parsed narration program: its optional header, and its atoms in textual order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// The hermeneutic that the program says it was written for.
    pub header: Option<Header>,
    pub atoms: Vec<Atom>,
}

/// The line `hermeneutic ID VERSION`, such as `hermeneutic orpheus 1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub id: String,
    /// The digits as written.
    pub version: String,
    /// From `hermeneutic` to the end of the version.
    pub span: Span,
}

/// One narrative atom, such as `A1 loses_again(Orpheus, Eurydice)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atom {
    /// The atom's ID, such as `A1`: as written, or assigned by position when the program has none.
    pub id: String,
    pub expression: Expression,
    /// The quotation from the passage on the atom's `source` line, unescaped.
    pub source: Option<String>,
    /// Where the quotation is in the passage, when the `source` line says so. The compiler does
    /// not read the passage, so this is the translator's claim, not a checked fact.
    pub source_span: Option<SourceSpan>,
    /// The words that present the atom as an inference, such as `Therefore`, in textual order.
    /// They are evidence of what the narrator claims, never a warrant for it (FL-3).
    pub markers: Vec<String>,
    /// What the translator is unsure of, in textual order. The expression can still be assessed.
    pub uncertainties: Vec<Uncertainty>,
    /// From the start of the atom's first line to the end of the atom's last line (AS-9).
    pub span: Span,
}

/// A range of characters in the passage file, such as `at 0..61`.
///
/// Unlike a [`Span`], it counts Unicode scalar values from 0, across the whole file. `end` is
/// exclusive, and never less than `start`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceSpan {
    pub start: u32,
    pub end: u32,
}

/// Something the translator is unsure of, such as `uncertain reference "…"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uncertainty {
    pub about: UncertainAspect,
    /// The translator's explanation, unescaped.
    pub note: String,
}

/// The part of the translation that an [`Uncertainty`] is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncertainAspect {
    /// Where one atom ends and the next begins.
    Segmentation,
    /// Who or what a word stands for.
    Reference,
    /// What the words say.
    Meaning,
}

/// What an atom says: a plain statement, opaque text, or either of these wrapped in negation,
/// modality or attribution.
///
/// A wrapped statement is not the plain one, so a rule for the plain one never applies to it
/// (AS-13). Wrappers nest, and their order is kept: `not(possibly(…))` is not `possibly(not(…))`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Plain(Predication),
    /// `opaque("…")`: words that the translator could not formalise, unescaped.
    Opaque(String),
    /// `not(…)`: it did not happen, or is not so.
    Not(Box<Expression>),
    /// `possibly(…)`: it may be so.
    Possibly(Box<Expression>),
    /// `must(…)`: it has to be so.
    Must(Box<Expression>),
    /// `says(speaker, …)`: someone says it is so.
    Says {
        speaker: Arg,
        content: Box<Expression>,
    },
}

impl Expression {
    /// The statement itself when nothing wraps it.
    #[must_use]
    pub fn as_plain(&self) -> Option<&Predication> {
        match self {
            Self::Plain(predication) => Some(predication),
            _ => None,
        }
    }

    /// The statement inside every wrapper, or nothing when the content is opaque. The speaker in
    /// `says` is an argument of the wrapper, not part of the statement.
    #[must_use]
    pub fn predication(&self) -> Option<&Predication> {
        match self {
            Self::Plain(predication) => Some(predication),
            Self::Opaque(_) => None,
            Self::Not(inner) | Self::Possibly(inner) | Self::Must(inner) => inner.predication(),
            Self::Says { content, .. } => content.predication(),
        }
    }

    /// Whether any part of the expression is opaque, however many wrappers are around it.
    #[must_use]
    pub fn has_opaque_content(&self) -> bool {
        match self {
            Self::Plain(_) => false,
            Self::Opaque(_) => true,
            Self::Not(inner) | Self::Possibly(inner) | Self::Must(inner) => {
                inner.has_opaque_content()
            }
            Self::Says { content, .. } => content.has_opaque_content(),
        }
    }

    /// The word the expression starts with: its predicate, `opaque`, or its outermost wrapper.
    #[must_use]
    pub fn first_word(&self) -> &str {
        match self {
            Self::Plain(predication) => &predication.predicate,
            Self::Opaque(_) => "opaque",
            Self::Not(_) => "not",
            Self::Possibly(_) => "possibly",
            Self::Must(_) => "must",
            Self::Says { .. } => "says",
        }
    }
}

/// A predicate applied to ground arguments, such as `loses_again(Orpheus, Eurydice)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Predication {
    pub predicate: String,
    pub args: Vec<Arg>,
}

/// A ground argument of a predicate, or the speaker in `says`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arg {
    /// A named entity, such as `Orpheus`.
    Constant(String),
    /// A quoted string, unescaped.
    String(String),
}
