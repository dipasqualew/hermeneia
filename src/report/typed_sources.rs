//! The source check for typed modules: whether the words they quote are in the editions they cite
//! (E15-02).
//!
//! It compares text and nothing else. It needs no hermeneutic, judges no formula, and no result here
//! changes what `verify` finds.

use std::collections::BTreeMap;
use std::fmt::Write;

use serde::Serialize;

use super::translation::{DefectCode, Occurrence, occurrences, quotation_defects};
use crate::modules::Location;
use crate::modules::typed::{Declaration, Module, Quotation, Role};

/// The local copy of an edition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Text {
    Read {
        file: String,
        text: String,
    },
    /// A file was given, and it could not be read.
    Unreadable {
        file: String,
        error: String,
    },
}

#[derive(Debug, Serialize)]
pub struct TypedSourceCheck<'a> {
    /// `passed`, `defects_found`, or `incomplete` when nothing is known to be wrong but the text of
    /// an edition is missing.
    pub status: &'static str,
    pub entry: &'a str,
    /// Every edition that is quoted or was given a file, by full name.
    pub editions: Vec<Edition<'a>>,
    pub quotations: Vec<Quoted<'a>>,
    pub defects: Vec<TypedDefect<'a>>,
}

#[derive(Debug, Serialize)]
pub struct Edition<'a> {
    pub name: &'a str,
    /// `read`, `not_supplied` or `unreadable`.
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<&'a str>,
    /// The length of the file in Unicode scalar values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<usize>,
}

/// One `source` line, and where its words are in the edition that it cites.
#[derive(Debug, Serialize)]
pub struct Quoted<'a> {
    pub declaration: &'a str,
    pub role: &'static str,
    #[serde(flatten)]
    pub quotation: &'a Quotation,
    /// `None` when there is no text to look in.
    pub occurrences: Option<Vec<Occurrence>>,
    #[serde(flatten)]
    pub location: Location,
}

#[derive(Debug, Serialize)]
pub struct TypedDefect<'a> {
    pub code: DefectCode,
    pub declaration: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition: Option<&'a str>,
    pub message: String,
    /// The `source` line, or the declaration if it has none.
    #[serde(flatten)]
    pub location: Location,
}

/// Checks every quotation of `modules` against the `texts` of the editions, by full name.
#[must_use]
pub fn check_typed_sources<'a>(
    entry: &'a str,
    modules: &'a [Module],
    texts: &'a BTreeMap<String, Text>,
) -> TypedSourceCheck<'a> {
    let passages: BTreeMap<&str, Vec<char>> = texts
        .iter()
        .filter_map(|(name, text)| match text {
            Text::Read { text, .. } => Some((name.as_str(), text.chars().collect())),
            Text::Unreadable { .. } => None,
        })
        .collect();

    let mut quotations = vec![];
    let mut defects = vec![];
    for (module, d) in modules
        .iter()
        .flat_map(|m| m.declarations.iter().map(move |d| (m, d)))
    {
        if d.sources.is_empty() && needs_source(d) {
            defects.push(TypedDefect {
                code: DefectCode::MissingEvidence,
                declaration: &d.name,
                edition: None,
                message: format!("the {} has no `source` line", d.role_name()),
                location: d.location.clone(),
            });
        }
        for quotation in &d.sources {
            let location = Location {
                module: module.name.clone(),
                span: quotation.at,
            };
            let edition = quotation.edition.as_str();
            let (found, wrong) = match passages.get(edition) {
                Some(passage) => compare(quotation, passage, &passages),
                None => (None, vec![unavailable(edition, texts)]),
            };
            defects.extend(wrong.into_iter().map(|(code, message)| TypedDefect {
                code,
                declaration: &d.name,
                edition: Some(edition),
                message,
                location: location.clone(),
            }));
            quotations.push(Quoted {
                declaration: &d.name,
                role: d.role_name(),
                quotation,
                occurrences: found,
                location,
            });
        }
    }

    let is_quoted = |name: &str| quotations.iter().any(|q| q.quotation.edition == name);
    let editions = modules
        .iter()
        .flat_map(|m| &m.declarations)
        .filter(|d| matches!(d.role, Role::Edition { .. }))
        .filter(|d| is_quoted(&d.name) || texts.contains_key(&d.name))
        .map(|d| {
            let (status, file) = match texts.get(&d.name) {
                Some(Text::Read { file, .. }) => ("read", Some(file.as_str())),
                Some(Text::Unreadable { file, .. }) => ("unreadable", Some(file.as_str())),
                None => ("not_supplied", None),
            };
            Edition {
                name: &d.name,
                status,
                file,
                length: passages.get(d.name.as_str()).map(Vec::len),
            }
        })
        .collect::<Vec<_>>();
    let status = if defects.iter().any(|d| !d.code.is_unchecked()) {
        "defects_found"
    } else if is_complete(&editions) {
        "passed"
    } else {
        "incomplete"
    };
    TypedSourceCheck {
        status,
        entry,
        editions,
        quotations,
        defects,
    }
}

/// Whether there is a text for every edition listed.
fn is_complete(editions: &[Edition]) -> bool {
    editions.iter().all(|e| e.status == "read")
}

impl TypedSourceCheck<'_> {
    /// Whether the text of every edition was there to compare with.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        is_complete(&self.editions)
    }

    /// The files given for editions that nothing quotes, if they cannot be read. No defect names
    /// them.
    pub fn unread_and_unquoted(&self) -> impl Iterator<Item = &Edition<'_>> {
        let is_quoted = |name| self.quotations.iter().any(|q| q.quotation.edition == name);
        self.editions
            .iter()
            .filter(move |e| e.status == "unreadable" && !is_quoted(e.name))
    }
}

/// What the text is said to assert or infer. Other declarations can go without a quotation.
fn needs_source(d: &Declaration) -> bool {
    matches!(d.role, Role::Premise { .. } | Role::Claim { .. })
}

type Compared = (Option<Vec<Occurrence>>, Vec<(DefectCode, String)>);

fn compare(
    quotation: &Quotation,
    passage: &[char],
    passages: &BTreeMap<&str, Vec<char>>,
) -> Compared {
    let words = &quotation.words;
    let found = occurrences(passage, words);
    let span = Some((quotation.start, quotation.end));
    let mut defects = quotation_defects(words, span, passage, &found);
    for (code, message) in &mut defects {
        if *code != DefectCode::QuotationAbsent {
            continue;
        }
        *message = format!("{} does not have “{words}”", quotation.edition);
        // The words may be right and the edition wrong.
        for (other, text) in passages {
            if let Some(at) = occurrences(text, words).first() {
                let _ = write!(message, ", but {other} has it at {}..{}", at.start, at.end);
            }
        }
    }
    (Some(found), defects)
}

fn unavailable(edition: &str, texts: &BTreeMap<String, Text>) -> (DefectCode, String) {
    match texts.get(edition) {
        Some(Text::Unreadable { file, error }) => (
            DefectCode::EditionUnreadable,
            format!("not checked: cannot read {file} for {edition}: {error}"),
        ),
        _ => (
            DefectCode::EditionNotSupplied,
            format!("not checked: no file was given for {edition}"),
        ),
    }
}
