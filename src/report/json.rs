//! The JSON report.
//!
//! The types here are the report's contract. They mirror the compiler's types instead of
//! serialising them directly, so that a change inside the compiler cannot silently change the
//! report. Struct field order is the key order in the output.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::reading::Reading;
use crate::compile::{self, CompileResult, Severity};
use crate::hermeneutic::Hermeneutic;
use crate::syntax::{self, SyntaxDiagnostic};

/// A report, ready to serialise. The variant becomes the `status` key, which comes first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Report<'a> {
    /// The program compiled, whatever its relationships turned out to be.
    Compiled {
        hermeneutic: Box<Reading<'a>>,
        scope: &'a str,
        atoms: Vec<Atom<'a>>,
        relationships: Vec<Relationship<'a>>,
        unassessed: Vec<Move<'a>>,
        diagnostics: Vec<Diagnostic<'a>>,
    },
    /// The program could not be parsed. `atoms` and `relationships` are always empty.
    SyntaxError {
        hermeneutic: HermeneuticRef<'a>,
        atoms: [Atom<'a>; 0],
        relationships: [Relationship<'a>; 0],
        diagnostics: Vec<Diagnostic<'a>>,
    },
    /// The program's header names another hermeneutic, or another version of it, so the program was
    /// not compiled. `hermeneutic` is the one that was given.
    HermeneuticMismatch {
        hermeneutic: HermeneuticRef<'a>,
        atoms: [Atom<'a>; 0],
        relationships: [Relationship<'a>; 0],
        diagnostics: Vec<Diagnostic<'a>>,
    },
    /// The compiler itself failed. This says nothing about the program, so nothing is reported
    /// about it.
    InternalError {
        atoms: [Atom<'a>; 0],
        relationships: [Relationship<'a>; 0],
        diagnostics: Vec<Diagnostic<'a>>,
    },
}

/// Which hermeneutic was given, in a report that made no judgement under it. A successful report has
/// the whole [`Reading`] instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HermeneuticRef<'a> {
    pub id: &'a str,
    pub version: &'a str,
    /// The rules switched off for a control run. Left out of a normal report.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub disabled_rules: &'a BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Atom<'a> {
    pub id: &'a str,
    /// `null` when the atom has no `source` line.
    pub source: Option<&'a str>,
    /// Where the `source` line says the quotation is. Left out when it does not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_span: Option<SourceSpan>,
    /// The atom's inference markers. Left out when it has none.
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pub markers: &'a [String],
    /// What the translator is unsure of. Left out when there is nothing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub uncertainties: Vec<Uncertainty<'a>>,
    pub expression: Expression<'a>,
    pub span: Span,
}

/// Characters of the passage file, counted from 0. `end` is exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SourceSpan {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Uncertainty<'a> {
    /// `segmentation`, `reference` or `meaning`.
    pub about: &'static str,
    pub note: &'a str,
}

/// A wrapper is an object with its name as the only key, such as `{"not": …}`. A plain expression
/// has no such key, only `predicate` and `args` (AS-15). Opaque text is `{"opaque": "…"}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Expression<'a> {
    Opaque(&'a str),
    Not(Box<Expression<'a>>),
    Possibly(Box<Expression<'a>>),
    Must(Box<Expression<'a>>),
    Says {
        speaker: Arg<'a>,
        content: Box<Expression<'a>>,
    },
    #[serde(untagged)]
    Plain {
        predicate: &'a str,
        args: Vec<Arg<'a>>,
    },
}

/// An argument with its type, such as `{"constant": "Orpheus"}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Arg<'a> {
    Constant(&'a str),
    String(&'a str),
}

/// What a rule variable stands for.
///
/// A constant is written as its bare name, as in the brief. A quoted string keeps its type, as
/// in `{"string": "Orpheus"}`, because it is not the entity of the same name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Binding<'a> {
    Constant(&'a str),
    String { string: &'a str },
}

/// Lines and columns are 1-based, and `end_column` is exclusive (AS-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct Span {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Relationship<'a> {
    Licensed {
        from: &'a str,
        to: &'a str,
        kind: &'a str,
        rule: &'a str,
        bindings: BTreeMap<&'a str, Binding<'a>>,
        supporting_atoms: &'a [String],
    },
    Leap {
        from: &'a str,
        to: &'a str,
        kind: &'a str,
        /// Always `null`: no rule licenses a leap.
        rule: (),
        reason: Option<&'a str>,
    },
    Indeterminate {
        from: &'a str,
        to: &'a str,
        kind: &'a str,
        /// Always `null`: no rule was tried.
        rule: (),
        /// The endpoints with opaque content: one or both of `from` and `to`.
        opaque_atoms: &'a [String],
        reason: Option<&'a str>,
    },
}

/// A pair of atoms outside the scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Move<'a> {
    pub from: &'a str,
    pub to: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic<'a> {
    pub code: &'a str,
    pub severity: &'static str,
    pub message: &'a str,
    /// `null` when the diagnostic is not about a place in the program.
    pub span: Option<Span>,
}

/// The report for a program that compiled under `hermeneutic`.
#[must_use]
pub fn to_report<'a>(result: &'a CompileResult<'a>, hermeneutic: &'a Hermeneutic) -> Report<'a> {
    Report::Compiled {
        hermeneutic: Box::new(hermeneutic.into()),
        scope: result.scope,
        atoms: result.atoms.iter().map(Into::into).collect(),
        relationships: result.relationships.iter().map(Into::into).collect(),
        unassessed: result
            .unassessed
            .iter()
            .map(|mv| Move {
                from: &mv.from.id,
                to: &mv.to.id,
            })
            .collect(),
        diagnostics: result.diagnostics.iter().map(Into::into).collect(),
    }
}

/// The report for a program with syntax errors, in the order given. It has no relationships, so no leaps.
#[must_use]
pub fn syntax_error_report<'a>(
    errors: &'a [SyntaxDiagnostic],
    hermeneutic: &'a Hermeneutic,
) -> Report<'a> {
    Report::SyntaxError {
        hermeneutic: hermeneutic.into(),
        atoms: [],
        relationships: [],
        diagnostics: errors.iter().map(Into::into).collect(),
    }
}

/// The report for a program whose header does not agree with `hermeneutic`. It has no
/// relationships, so no leaps.
#[must_use]
pub fn mismatch_report<'a>(
    error: &'a compile::Diagnostic,
    hermeneutic: &'a Hermeneutic,
) -> Report<'a> {
    Report::HermeneuticMismatch {
        hermeneutic: hermeneutic.into(),
        atoms: [],
        relationships: [],
        diagnostics: vec![error.into()],
    }
}

/// The report for a failure inside the compiler. It has no relationships, so no leaps.
#[must_use]
pub fn internal_error_report(message: &str) -> Report<'_> {
    Report::InternalError {
        atoms: [],
        relationships: [],
        diagnostics: vec![Diagnostic {
            code: "I001",
            severity: severity_name(Severity::Error),
            message,
            span: None,
        }],
    }
}

/// Writes `report`, or a part of one such as a [`Reading`], as JSON with 2-space indentation and a
/// trailing newline.
///
/// The same report always gives the same text (AS-7).
///
/// # Panics
///
/// Never in practice: a report has only string keys and plain values, which always serialise.
#[must_use]
pub fn to_json(report: &impl Serialize) -> String {
    let mut json = serde_json::to_string_pretty(report).expect("a report always serialises");
    json.push('\n');
    json
}

const fn severity_name(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    }
}

impl<'a> From<&'a Hermeneutic> for HermeneuticRef<'a> {
    fn from(hermeneutic: &'a Hermeneutic) -> Self {
        Self {
            id: &hermeneutic.id,
            version: &hermeneutic.version,
            disabled_rules: &hermeneutic.disabled_rules,
        }
    }
}

impl<'a> From<&'a SyntaxDiagnostic> for Diagnostic<'a> {
    fn from(error: &'a SyntaxDiagnostic) -> Self {
        Self {
            code: error.code.as_str(),
            severity: severity_name(Severity::Error),
            message: &error.message,
            span: Some(error.span.into()),
        }
    }
}

impl<'a> From<&'a syntax::Atom> for Atom<'a> {
    fn from(atom: &'a syntax::Atom) -> Self {
        Self {
            id: &atom.id,
            source: atom.source.as_deref(),
            source_span: atom.source_span.map(Into::into),
            markers: &atom.markers,
            uncertainties: atom.uncertainties.iter().map(Into::into).collect(),
            expression: (&atom.expression).into(),
            span: atom.span.into(),
        }
    }
}

impl From<syntax::SourceSpan> for SourceSpan {
    fn from(span: syntax::SourceSpan) -> Self {
        Self {
            start: span.start,
            end: span.end,
        }
    }
}

impl<'a> From<&'a syntax::Uncertainty> for Uncertainty<'a> {
    fn from(uncertainty: &'a syntax::Uncertainty) -> Self {
        Self {
            about: match uncertainty.about {
                syntax::UncertainAspect::Segmentation => "segmentation",
                syntax::UncertainAspect::Reference => "reference",
                syntax::UncertainAspect::Meaning => "meaning",
            },
            note: &uncertainty.note,
        }
    }
}

impl<'a> From<&'a syntax::Expression> for Expression<'a> {
    fn from(expression: &'a syntax::Expression) -> Self {
        let boxed = |inner: &'a syntax::Expression| Box::new(inner.into());
        match expression {
            syntax::Expression::Plain(predication) => Self::Plain {
                predicate: &predication.predicate,
                args: predication.args.iter().map(Into::into).collect(),
            },
            syntax::Expression::Opaque(text) => Self::Opaque(text),
            syntax::Expression::Not(inner) => Self::Not(boxed(inner)),
            syntax::Expression::Possibly(inner) => Self::Possibly(boxed(inner)),
            syntax::Expression::Must(inner) => Self::Must(boxed(inner)),
            syntax::Expression::Says { speaker, content } => Self::Says {
                speaker: speaker.into(),
                content: boxed(content),
            },
        }
    }
}

impl<'a> From<&'a syntax::Arg> for Arg<'a> {
    fn from(arg: &'a syntax::Arg) -> Self {
        match arg {
            syntax::Arg::Constant(name) => Self::Constant(name),
            syntax::Arg::String(text) => Self::String(text),
        }
    }
}

impl<'a> From<&'a syntax::Arg> for Binding<'a> {
    fn from(arg: &'a syntax::Arg) -> Self {
        match arg {
            syntax::Arg::Constant(name) => Self::Constant(name),
            syntax::Arg::String(text) => Self::String { string: text },
        }
    }
}

impl From<syntax::Span> for Span {
    fn from(span: syntax::Span) -> Self {
        Self {
            line: span.line,
            column: span.column,
            end_line: span.end_line,
            end_column: span.end_column,
        }
    }
}

impl<'a> From<&'a compile::Relationship> for Relationship<'a> {
    fn from(relationship: &'a compile::Relationship) -> Self {
        let compile::Relationship {
            from,
            to,
            kind,
            rule,
            bindings,
            supporting_atoms,
            opaque_atoms,
            reason,
        } = relationship;
        match rule {
            Some(rule) => Self::Licensed {
                from,
                to,
                kind,
                rule,
                bindings: bindings
                    .iter()
                    .map(|(variable, arg)| (variable.as_str(), arg.into()))
                    .collect(),
                supporting_atoms,
            },
            None if !opaque_atoms.is_empty() => Self::Indeterminate {
                from,
                to,
                kind,
                rule: (),
                opaque_atoms,
                reason: reason.as_deref(),
            },
            None => Self::Leap {
                from,
                to,
                kind,
                rule: (),
                reason: reason.as_deref(),
            },
        }
    }
}

impl<'a> From<&'a compile::Diagnostic> for Diagnostic<'a> {
    fn from(diagnostic: &'a compile::Diagnostic) -> Self {
        Self {
            code: &diagnostic.code,
            severity: severity_name(diagnostic.severity),
            message: &diagnostic.message,
            span: Some(diagnostic.span.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::compile::{AdjacentForward, compile};
    use crate::hermeneutic::registry;
    use crate::syntax::parse;

    const PROGRAM: &str = include_str!("../../fixtures/backward-glance/program.hn");
    const REFERENCE: &str = include_str!("../../fixtures/backward-glance/expected.report.json");
    const CONTROL: &str =
        include_str!("../../fixtures/backward-glance/expected.no-return-rule.report.json");

    /// Compiles `text` from scratch and returns the JSON report.
    fn compile_to_json(text: &str, hermeneutic: &Hermeneutic) -> String {
        let program = parse(text).unwrap();
        let result = compile(&program, hermeneutic, &AdjacentForward);
        to_json(&to_report(&result, hermeneutic))
    }

    fn value(json: &str) -> Value {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn the_reference_run_equals_the_golden_report() {
        assert_eq!(
            compile_to_json(PROGRAM, &registry::get("orpheus").unwrap()),
            REFERENCE
        );
    }

    #[test]
    fn the_control_run_equals_the_golden_report() {
        let control = registry::get("orpheus")
            .unwrap()
            .without_rule("return_condition");
        assert_eq!(compile_to_json(PROGRAM, &control), CONTROL);
    }

    #[test]
    fn emitting_twice_gives_identical_text() {
        let hermeneutic = registry::get("orpheus").unwrap();
        let program = parse(PROGRAM).unwrap();
        let result = compile(&program, &hermeneutic, &AdjacentForward);
        let emit = || to_json(&to_report(&result, &hermeneutic));
        assert_eq!(emit(), emit());
    }

    #[test]
    fn an_atom_without_a_source_has_a_null_source() {
        let report = value(&compile_to_json(
            "A1 p(X)",
            &registry::get("orpheus").unwrap(),
        ));
        assert_eq!(report["atoms"][0].get("source"), Some(&Value::Null));
        assert_eq!(report["relationships"], json!([]));
    }

    #[test]
    fn a_string_binding_is_distinct_from_a_constant() {
        let report = value(&compile_to_json(
            "A1 looks_back_before_daylight(\"Orpheus\", Eurydice)\n\
             A2 loses_again(\"Orpheus\", Eurydice)",
            &registry::get("orpheus").unwrap(),
        ));
        assert_eq!(
            report["relationships"][0]["bindings"],
            json!({ "x": { "string": "Orpheus" }, "y": "Eurydice" })
        );
    }

    #[test]
    fn a_licensed_move_without_variables_keeps_empty_bindings() {
        let mut hermeneutic = registry::get("orpheus").unwrap();
        hermeneutic.rules[0].premise.args.clear();
        hermeneutic.rules[0].conclusion.args.clear();
        let report = value(&compile_to_json(
            "A1 looks_back_before_daylight()\nA2 loses_again()",
            &hermeneutic,
        ));
        assert_eq!(report["relationships"][0]["rule"], "return_condition");
        assert_eq!(report["relationships"][0]["bindings"], json!({}));
    }

    #[test]
    fn compile_diagnostics_are_reported() {
        let hermeneutic = registry::get("orpheus").unwrap();
        let program = parse("A1 p(X)").unwrap();
        let result = compile(&program, &hermeneutic, &AdjacentForward);
        assert_eq!(
            value(&to_json(&to_report(&result, &hermeneutic)))["diagnostics"],
            json!([{
                "code": "W001",
                "severity": "warning",
                "message": "predicate `p` is not in the vocabulary of orpheus v1",
                "span": { "line": 1, "column": 1, "end_line": 1, "end_column": 8 },
            }])
        );
    }

    #[test]
    fn a_syntax_error_is_located_and_has_no_relationships() {
        let errors = parse("A1 p(X)\nA2 p(\"open").unwrap_err();
        let expected = r#"{
  "status": "syntax_error",
  "hermeneutic": {
    "id": "orpheus",
    "version": "1"
  },
  "atoms": [],
  "relationships": [],
  "diagnostics": [
    {
      "code": "E002",
      "severity": "error",
      "message": "string has no closing `\"` on this line",
      "span": {
        "line": 2,
        "column": 6,
        "end_line": 2,
        "end_column": 11
      }
    }
  ]
}
"#;
        assert_eq!(
            to_json(&syntax_error_report(
                &errors,
                &registry::get("orpheus").unwrap()
            )),
            expected
        );
    }
}
