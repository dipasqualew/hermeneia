//! The source check: whether a narration's evidence is in the passage (E5-03).
//!
//! It compares text and nothing else. Whether an atom says what its quotation says is for a person
//! to judge, and no result here changes how `compile` classifies a move.

use serde::Serialize;

use super::json::{Diagnostic, SourceSpan, Span};
use crate::syntax::{self, Program, SyntaxDiagnostic};

/// The result of a source check. The variant becomes the `status` key, which comes first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SourceCheck<'a> {
    /// Every atom has a quotation, and every quotation, span and marker is as stated.
    Passed(Evidence<'a>),
    DefectsFound(Evidence<'a>),
    /// The program could not be parsed, so nothing was checked.
    SyntaxError {
        diagnostics: Vec<Diagnostic<'a>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence<'a> {
    /// The length of the passage file in Unicode scalar values.
    pub passage_length: usize,
    pub atoms: Vec<AtomEvidence<'a>>,
    pub defects: Vec<Defect<'a>>,
}

/// What an atom cites, and where that is in the passage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AtomEvidence<'a> {
    pub id: &'a str,
    pub source: Option<&'a str>,
    /// The span as the program gives it. Left out when it gives none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_span: Option<SourceSpan>,
    /// Every place where the passage has the quotation, including overlapping ones.
    pub occurrences: Vec<Occurrence>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pub markers: &'a [String],
}

/// Characters of the passage file, counted from 0. `end` is exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Occurrence {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Defect<'a> {
    pub code: DefectCode,
    pub atom: &'a str,
    pub message: String,
    /// The atom's place in the program.
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum DefectCode {
    /// No quotation, or a blank one.
    #[serde(rename = "T001")]
    MissingEvidence,
    /// The passage does not have the quotation.
    #[serde(rename = "T002")]
    QuotationAbsent,
    /// The passage has the quotation, but not at the span given.
    #[serde(rename = "T003")]
    WrongSpan,
    /// The span goes past the end of the passage.
    #[serde(rename = "T004")]
    SpanOutOfRange,
    /// The quotation does not have the marker.
    #[serde(rename = "T005")]
    MarkerAbsent,
}

impl DefectCode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MissingEvidence => "T001",
            Self::QuotationAbsent => "T002",
            Self::WrongSpan => "T003",
            Self::SpanOutOfRange => "T004",
            Self::MarkerAbsent => "T005",
        }
    }
}

/// Checks the evidence of each atom against the exact text of the passage.
#[must_use]
pub fn check_sources<'a>(program: &'a Program, passage: &str) -> SourceCheck<'a> {
    let passage: Vec<char> = passage.chars().collect();
    let mut atoms = vec![];
    let mut defects = vec![];
    for atom in &program.atoms {
        let occurrences = atom
            .source
            .as_deref()
            .map_or_else(Vec::new, |source| occurrences(&passage, source));
        defects.extend(atom_defects(atom, &passage, &occurrences).into_iter().map(
            |(code, message)| Defect {
                code,
                atom: &atom.id,
                message,
                span: atom.span.into(),
            },
        ));
        atoms.push(AtomEvidence {
            id: &atom.id,
            source: atom.source.as_deref(),
            source_span: atom.source_span.map(Into::into),
            occurrences,
            markers: &atom.markers,
        });
    }
    let passed = defects.is_empty();
    let evidence = Evidence {
        passage_length: passage.len(),
        atoms,
        defects,
    };
    if passed {
        SourceCheck::Passed(evidence)
    } else {
        SourceCheck::DefectsFound(evidence)
    }
}

/// The result for a program with syntax errors, in the order given.
#[must_use]
pub fn unparsed(errors: &[SyntaxDiagnostic]) -> SourceCheck<'_> {
    SourceCheck::SyntaxError {
        diagnostics: errors.iter().map(Into::into).collect(),
    }
}

fn atom_defects(
    atom: &syntax::Atom,
    passage: &[char],
    occurrences: &[Occurrence],
) -> Vec<(DefectCode, String)> {
    let mut defects = vec![];
    let source = atom.source.as_deref().unwrap_or_default();
    let blank = source.trim().is_empty();
    if blank {
        let message = if atom.source.is_none() {
            "no `source` line"
        } else {
            "the `source` quotation is blank"
        };
        defects.push((DefectCode::MissingEvidence, message.to_owned()));
    } else if occurrences.is_empty() {
        defects.push((
            DefectCode::QuotationAbsent,
            format!("the passage does not have “{source}”"),
        ));
    }

    if let Some(syntax::SourceSpan { start, end }) = atom.source_span {
        let words = usize::try_from(start)
            .ok()
            .zip(usize::try_from(end).ok())
            .and_then(|(start, end)| passage.get(start..end));
        match words {
            None => defects.push((
                DefectCode::SpanOutOfRange,
                format!(
                    "span {start}..{end} goes past the end of the passage, which has {} characters",
                    passage.len()
                ),
            )),
            // Without a quotation in the passage, no span could be right.
            Some(words) if !blank && !occurrences.is_empty() => {
                if !words.iter().copied().eq(source.chars()) {
                    let words: String = words.iter().collect();
                    let places: Vec<_> = occurrences
                        .iter()
                        .map(|at| format!("{}..{}", at.start, at.end))
                        .collect();
                    defects.push((
                        DefectCode::WrongSpan,
                        // Debug formatting keeps a line break in the passage on one line.
                        format!(
                            "span {start}..{end} is {words:?}, but the quotation is at {}",
                            places.join(", ")
                        ),
                    ));
                }
            }
            Some(_) => {}
        }
    }

    for marker in &atom.markers {
        if marker.trim().is_empty() {
            defects.push((DefectCode::MarkerAbsent, "a marker is blank".to_owned()));
        } else if !source.contains(marker.as_str()) {
            defects.push((
                DefectCode::MarkerAbsent,
                format!("the quotation does not have the marker “{marker}”"),
            ));
        }
    }
    defects
}

fn occurrences(passage: &[char], quotation: &str) -> Vec<Occurrence> {
    if quotation.trim().is_empty() {
        return vec![];
    }
    let quotation: Vec<char> = quotation.chars().collect();
    passage
        .windows(quotation.len())
        .enumerate()
        .filter(|(_, words)| *words == quotation)
        .map(|(start, words)| Occurrence {
            start,
            end: start + words.len(),
        })
        .collect()
}
