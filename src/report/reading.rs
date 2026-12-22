//! The description of a reading, as JSON and as text: what it recognises, and what it can license.
//!
//! There is one description for every place that shows a reading, so that they cannot disagree
//! (AS-26). As in [`super::json`], struct field order is the key order in the output.

use std::collections::BTreeSet;
use std::fmt;

use serde::Serialize;

use crate::hermeneutic::{self, Hermeneutic};

/// A hermeneutic, with the settings of the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reading<'a> {
    pub id: &'a str,
    pub version: &'a str,
    /// `null` when the reading has no note.
    pub description: Option<&'a str>,
    /// The entry module's name, never its path.
    pub module: &'a str,
    /// The modules that the entry imports directly, in the order written.
    pub imports: &'a [String],
    /// The predicates a narration can use. A module comes after those it imports, and its
    /// predicates are in declaration order.
    pub vocabulary: Vec<Predicate<'a>>,
    /// The rules the reading selects, in the same order as the vocabulary. Rules that are only
    /// imported are not here.
    pub rules: Vec<Rule<'a>>,
    /// The names of the active rules that license exactly the same moves, in groups of two or more.
    /// They are different explanations, not independent evidence. Left out when there are none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shared_conditions: Vec<Vec<&'a str>>,
    /// The names of the rules that are not active, sorted. Left out when all of them are.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub disabled_rules: &'a BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Predicate<'a> {
    pub name: &'a str,
    /// The module that declares it.
    pub module: &'a str,
    pub arity: usize,
    /// The role of each argument, in order.
    pub roles: &'a [String],
    /// `null` when the declaration has no note.
    pub gloss: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rule<'a> {
    pub name: &'a str,
    /// The module that declares it.
    pub module: &'a str,
    /// Whether the rule was tried. `false` when it was switched off for a control run.
    pub active: bool,
    pub kind: &'a str,
    pub premise: Pattern<'a>,
    pub conclusion: Pattern<'a>,
    /// `null` when the declaration has no note.
    pub gloss: Option<&'a str>,
}

/// A predicate with its arguments in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pattern<'a> {
    pub predicate: &'a str,
    pub args: Vec<PatternArg<'a>>,
}

/// An argument with its type, such as `{"variable": "x"}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PatternArg<'a> {
    Variable(&'a str),
    Constant(&'a str),
}

impl fmt::Display for Pattern<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let args: Vec<_> = self
            .args
            .iter()
            .map(|arg| match arg {
                PatternArg::Variable(name) | PatternArg::Constant(name) => *name,
            })
            .collect();
        write!(f, "{}({})", self.predicate, args.join(", "))
    }
}

/// The description as text for people. It has everything that the JSON has.
impl fmt::Display for Reading<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} {}", self.id, self.version)?;
        write_note(f, "  ", self.description)?;
        writeln!(f, "  module: {}", self.module)?;
        writeln!(f, "  imports: {}", list_or_none(self.imports))?;
        if !self.disabled_rules.is_empty() {
            let names: Vec<_> = self.disabled_rules.iter().map(String::as_str).collect();
            writeln!(f, "  disabled rules: {}", names.join(", "))?;
        }

        writeln!(f, "\nvocabulary:")?;
        if self.vocabulary.is_empty() {
            writeln!(f, "  none")?;
        }
        for predicate in &self.vocabulary {
            let roles = predicate.roles.join(", ");
            writeln!(f, "  {}({roles})", predicate.name)?;
            write_note(f, "    ", predicate.gloss)?;
            writeln!(f, "    from {}", predicate.module)?;
        }

        writeln!(f, "\nselected rules:")?;
        if self.rules.is_empty() {
            writeln!(f, "  none")?;
        }
        for rule in &self.rules {
            let state = if rule.active { "" } else { " (disabled)" };
            writeln!(f, "  {}{state}", rule.name)?;
            writeln!(f, "    {} => {}", rule.premise, rule.conclusion)?;
            writeln!(f, "    kind: {}", rule.kind)?;
            write_note(f, "    ", rule.gloss)?;
            writeln!(f, "    from {}", rule.module)?;
        }

        if !self.shared_conditions.is_empty() {
            writeln!(f, "\nrules with the same condition:")?;
            for names in &self.shared_conditions {
                writeln!(f, "  {}", names.join(", "))?;
            }
        }
        Ok(())
    }
}

fn list_or_none(names: &[String]) -> String {
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join(", ")
    }
}

fn write_note(f: &mut fmt::Formatter<'_>, indent: &str, note: Option<&str>) -> fmt::Result {
    match note.map(one_line) {
        Some(note) if !note.is_empty() => writeln!(f, "{indent}{note}"),
        _ => Ok(()),
    }
}

/// A note on one line. It can contain line breaks, which would look like more of the output, and
/// control characters, which a terminal would obey.
#[must_use]
pub fn one_line(note: &str) -> String {
    let words: Vec<_> = note
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    words.join(" ")
}

/// The model writes a missing note as an empty string.
fn note(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
}

impl<'a> From<&'a Hermeneutic> for Reading<'a> {
    fn from(hermeneutic: &'a Hermeneutic) -> Self {
        Self {
            id: &hermeneutic.id,
            version: &hermeneutic.version,
            description: note(&hermeneutic.description),
            module: &hermeneutic.module,
            imports: &hermeneutic.imports,
            vocabulary: hermeneutic.predicates.iter().map(Into::into).collect(),
            rules: hermeneutic
                .rules
                .iter()
                .map(|rule| Rule {
                    name: &rule.name,
                    module: &rule.module,
                    active: hermeneutic.is_active(rule),
                    kind: &rule.kind,
                    premise: (&rule.premise).into(),
                    conclusion: (&rule.conclusion).into(),
                    gloss: note(&rule.gloss),
                })
                .collect(),
            shared_conditions: hermeneutic
                .shared_conditions()
                .into_iter()
                .map(|rules| rules.into_iter().map(|rule| rule.name.as_str()).collect())
                .collect(),
            disabled_rules: &hermeneutic.disabled_rules,
        }
    }
}

impl<'a> From<&'a hermeneutic::PredicateSig> for Predicate<'a> {
    fn from(predicate: &'a hermeneutic::PredicateSig) -> Self {
        Self {
            name: &predicate.name,
            module: &predicate.module,
            arity: predicate.arity,
            roles: &predicate.roles,
            gloss: note(&predicate.gloss),
        }
    }
}

impl<'a> From<&'a hermeneutic::Pattern> for Pattern<'a> {
    fn from(pattern: &'a hermeneutic::Pattern) -> Self {
        Self {
            predicate: &pattern.predicate,
            args: pattern
                .args
                .iter()
                .map(|arg| match arg {
                    hermeneutic::PatternArg::Var(name) => PatternArg::Variable(name),
                    hermeneutic::PatternArg::Constant(name) => PatternArg::Constant(name),
                })
                .collect(),
        }
    }
}
