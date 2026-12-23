//! Reads a saved report from `compile`, `check` or `verify` back from JSON.
//!
//! Only what the page shows is read, so other fields can change freely.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::verified::Verification;
use super::visible;
use crate::modules::{Literal, Location};
use crate::report::json::Span;

/// A saved report.
#[derive(Debug)]
pub struct Saved {
    pub(super) status: String,
    pub(super) content: Content,
}

#[derive(Debug)]
pub(super) enum Content {
    Narration(Narration),
    /// Also a partial report after a cycle, which has its own status.
    Reconstruction(Reconstruction),
    /// Lean judged the claims, or failed to.
    Verification(Verification),
    /// The run stopped before it assessed anything.
    Failure(Failure),
}

#[derive(Debug, Deserialize)]
pub(super) struct Narration {
    pub hermeneutic: Hermeneutic,
    pub scope: String,
    pub atoms: Vec<Atom>,
    pub relationships: Vec<Relationship>,
    pub diagnostics: Vec<Diagnostic>,
}

/// A failed report has only the ID, the version and the disabled rules.
#[derive(Debug, Deserialize)]
pub(super) struct Hermeneutic {
    pub id: String,
    pub version: String,
    pub description: Option<String>,
    #[serde(default)]
    pub disabled_rules: Vec<String>,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Rule {
    pub name: String,
    pub premise: Pattern,
    pub conclusion: Pattern,
    pub gloss: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Pattern {
    pub predicate: String,
    pub args: Vec<PatternArg>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum PatternArg {
    Variable(String),
    Constant(String),
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let args: Vec<_> = self
            .args
            .iter()
            .map(|arg| match arg {
                PatternArg::Variable(name) | PatternArg::Constant(name) => name.as_str(),
            })
            .collect();
        write!(f, "{}({})", self.predicate, args.join(", "))
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Atom {
    pub id: String,
    pub source: Option<String>,
    pub source_span: Option<SourceSpan>,
    #[serde(default)]
    pub markers: Vec<String>,
    #[serde(default)]
    pub uncertainties: Vec<Uncertainty>,
    pub expression: Expression,
    pub span: Span,
}

/// Characters of the passage, counted from 0. `end` is exclusive.
#[derive(Debug, Deserialize)]
pub(super) struct SourceSpan {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Deserialize)]
pub(super) struct Uncertainty {
    pub about: String,
    pub note: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Expression {
    Opaque(String),
    Not(Box<Expression>),
    Possibly(Box<Expression>),
    Must(Box<Expression>),
    Says {
        speaker: Arg,
        content: Box<Expression>,
    },
    #[serde(untagged)]
    Plain {
        predicate: String,
        args: Vec<Arg>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Arg {
    Constant(String),
    String(String),
}

/// As the program writes it.
impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Opaque(text) => write!(f, "opaque({})", quoted(text)),
            Self::Not(inner) => write!(f, "not({inner})"),
            Self::Possibly(inner) => write!(f, "possibly({inner})"),
            Self::Must(inner) => write!(f, "must({inner})"),
            Self::Says { speaker, content } => write!(f, "says({speaker}, {content})"),
            Self::Plain { predicate, args } => {
                let args: Vec<_> = args.iter().map(ToString::to_string).collect();
                write!(f, "{predicate}({})", args.join(", "))
            }
        }
    }
}

impl fmt::Display for Arg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Constant(name) => f.write_str(name),
            Self::String(text) => f.write_str(&quoted(text)),
        }
    }
}

/// A string as the program writes it, so that a quote inside it does not seem to end it.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', r"\\").replace('"', "\\\""))
}

#[derive(Debug, Deserialize)]
pub(super) struct Relationship {
    pub from: String,
    pub to: String,
    pub kind: String,
    pub rule: Option<String>,
    #[serde(default)]
    pub bindings: BTreeMap<String, Binding>,
    #[serde(default)]
    pub supporting_atoms: Vec<String>,
    #[serde(default)]
    pub opaque_atoms: Vec<String>,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum Binding {
    Constant(String),
    String { string: String },
}

impl fmt::Display for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Constant(name) => f.write_str(name),
            Self::String { string } => f.write_str(&quoted(string)),
        }
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Reconstruction {
    pub scope: String,
    pub library: Library,
    pub enabled_assumptions: Vec<String>,
    /// Left out when no module declares one.
    #[serde(default)]
    pub propositions: Vec<Proposition>,
    pub claims: Vec<Claim>,
    #[serde(default)]
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Library {
    pub entry: String,
    pub modules: Vec<Module>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Module {
    pub declarations: Vec<Declaration>,
}

/// Which of the later fields there are depends on the `role`.
#[derive(Debug, Deserialize)]
pub(super) struct Declaration {
    pub name: String,
    pub parameters: Vec<String>,
    pub label: Option<String>,
    pub source: Option<String>,
    pub note: Option<String>,
    pub cited_grounds: Vec<String>,
    #[serde(flatten)]
    pub location: Location,
    pub role: String,
    #[serde(default)]
    pub expansion: Vec<Literal>,
    #[serde(default)]
    pub premises: Vec<Literal>,
    pub conclusion: Option<Literal>,
    pub demonstrates: Option<String>,
    #[serde(default)]
    pub steps: Vec<Step>,
}

/// A step as written. Which of the later fields there are depends on the `operation`.
#[derive(Debug, Deserialize)]
pub(super) struct Step {
    pub span: Span,
    pub operation: String,
    pub rule: Option<String>,
    pub input: Option<Literal>,
    #[serde(default)]
    pub inputs: Vec<Literal>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Proposition {
    #[serde(rename = "proposition")]
    pub name: String,
    pub demonstrations: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Claim {
    #[serde(rename = "claim")]
    pub name: String,
    pub outcome: String,
    pub target: Option<Literal>,
    pub reason: Option<String>,
    /// The facts that equal the target.
    pub warrants: Vec<usize>,
    pub facts: Vec<Fact>,
    pub diagnostics: Vec<Diagnostic>,
}

/// A hypothesis, or what one step gives.
#[derive(Debug, Deserialize)]
pub(super) struct Fact {
    /// Its number, which means nothing in another claim.
    pub id: usize,
    pub line: usize,
    pub result: Literal,
    pub via: String,
    pub declaration: Option<String>,
    /// What each parameter of the declaration stands for here.
    pub bindings: BTreeMap<String, String>,
    /// One group for each required premise. The facts in a group are alternatives.
    pub inputs: Vec<Vec<usize>>,
    pub verified: bool,
    pub rests_on: Grounds,
}

/// What all routes behind a fact lead to, with alternatives pooled.
#[derive(Debug, Deserialize)]
pub(super) struct Grounds {
    pub assumptions: Vec<String>,
    pub unresolved: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Failure {
    pub hermeneutic: Option<Hermeneutic>,
    pub diagnostics: Vec<Diagnostic>,
}

/// One from a narration has a `severity`, and one from a module has a `module`.
#[derive(Debug, Deserialize)]
pub(super) struct Diagnostic {
    pub code: String,
    pub severity: Option<String>,
    pub message: String,
    pub module: Option<String>,
    pub span: Option<Span>,
    #[serde(default)]
    pub rejected: Vec<Link>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Link {
    pub from: String,
    pub to: String,
    pub module: String,
    pub span: Span,
}

impl Saved {
    /// Whether the report is one in which Lean judged the claims, or failed to.
    #[must_use]
    pub fn is_verification(&self) -> bool {
        matches!(self.content, Content::Verification(_))
    }

    /// Reads a report that `compile`, `check` or `verify` saved, whether or not the run succeeded.
    ///
    /// # Errors
    /// Returns a message if the text is anything else. It is safe to print to a terminal.
    pub fn parse(text: &str) -> Result<Self, String> {
        let report: Value = serde_json::from_str(text)
            .map_err(|error| visible(&format!("it is not valid JSON: {error}")))?;
        let has = |key: &str| report.get(key).is_some();
        let status = report["status"].as_str().unwrap_or_default().to_owned();
        let scope = report["scope"].as_str().unwrap_or_default();

        let content = match (status.as_str(), scope) {
            ("compiled", "adjacent_forward") => Content::Narration(read(report)?),
            ("compiled" | "declaration_error", "explicit_steps") => {
                Content::Reconstruction(read(report)?)
            }
            ("checked" | "backend_error", "") if has("moves") => {
                let verification: Verification = read(report)?;
                verification.validate().map_err(|error| visible(&error))?;
                Content::Verification(verification)
            }
            // `check-translation` also has a `syntax_error`, but no lists of results.
            (
                "syntax_error" | "hermeneutic_mismatch" | "hermeneutic_error" | "internal_error",
                "",
            ) if has("atoms") && has("relationships") => Content::Failure(read(report)?),
            ("syntax_error" | "declaration_error" | "read_error", "") if has("claims") => {
                Content::Failure(read(report)?)
            }
            // From `verify` or `resolve`, whose diagnostics name a module.
            ("syntax_error" | "declaration_error" | "read_error", "")
                if report["diagnostics"].as_array().is_some_and(|found| {
                    !found.is_empty() && found.iter().all(|d| d.get("module").is_some())
                }) =>
            {
                Content::Failure(read(report)?)
            }
            _ => {
                let found = match (status.as_str(), scope) {
                    ("", _) => "it has no `status`".to_owned(),
                    (status, "") => format!("its status is `{status}`"),
                    (status, scope) => format!("its status is `{status}` and its scope `{scope}`"),
                };
                return Err(visible(&format!(
                    "it is not a report that this version can show ({found}). \
                     Give a report saved by `compile`, `check` or `verify`"
                )));
            }
        };
        Ok(Self { status, content })
    }
}

fn read<T: DeserializeOwned>(report: Value) -> Result<T, String> {
    serde_json::from_value(report).map_err(|error| {
        visible(&format!(
            "the report is incomplete or from another version ({error}). \
             Save it again with the command that made it"
        ))
    })
}
