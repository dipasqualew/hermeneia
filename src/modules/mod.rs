//! File-based vocabulary, readings and explicit reconstructions.

pub mod catalogue;
mod check;
pub mod compare;
mod cycles;
pub use check::{Assessment, Report};
mod parse;
mod reading;
mod resolve;
pub mod typed;

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::report::json::Span;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub module: String,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    #[serde(flatten)]
    pub location: Location,
    /// For a cycle, every link in it. None of them supports anything.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rejected: Vec<Link>,
}

/// An import, a term of a definition or an application of a claim.
#[derive(Debug, Clone, Serialize)]
pub struct Link {
    pub from: String,
    pub to: String,
    #[serde(flatten)]
    pub location: Location,
}

/// So that `?` can report one error where several are possible.
impl From<Diagnostic> for Vec<Diagnostic> {
    fn from(diagnostic: Diagnostic) -> Self {
        vec![diagnostic]
    }
}

impl Location {
    fn error(&self, code: &'static str, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            code,
            message: message.into(),
            location: self.clone(),
            rejected: vec![],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Literal {
    pub predicate: String,
    pub args: Vec<String>,
    pub negative: bool,
}

#[derive(Debug, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum Operation {
    Unfold { input: Literal },
    Apply { rule: String, inputs: Vec<Literal> },
    Opaque { reason: String },
    Unsupported { reason: String },
}

#[derive(Debug, Serialize)]
pub struct Step {
    pub span: Span,
    #[serde(flatten)]
    pub operation: Operation,
    /// Why the step cannot be used, when it needs evidence from a cycle.
    #[serde(skip)]
    pub rejected: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "role", rename_all = "snake_case")]
pub enum Role {
    Primitive,
    /// A statement of the work, which claims can demonstrate. It has no formula and proves nothing.
    Proposition,
    Definition {
        expansion: Vec<Literal>,
    },
    Assumption {
        premises: Vec<Literal>,
        conclusion: Literal,
    },
    Rule {
        kind: String,
        premises: Vec<Literal>,
        conclusion: Literal,
    },
    Claim {
        premises: Vec<Literal>,
        /// `None` when the statement could not be translated. There are then no premises either.
        conclusion: Option<Literal>,
        /// The proposition that this claim is a demonstration of. It grants no step.
        #[serde(skip_serializing_if = "Option::is_none")]
        demonstrates: Option<String>,
        steps: Vec<Step>,
    },
}

#[derive(Debug, Serialize)]
pub struct Declaration {
    pub name: String,
    pub parameters: Vec<String>,
    pub label: Option<String>,
    pub source: Option<String>,
    pub note: Option<String>,
    pub cited_grounds: Vec<String>,
    #[serde(flatten)]
    pub location: Location,
    #[serde(flatten)]
    pub role: Role,
    /// Why the formula cannot be used, when it needs evidence from a cycle.
    #[serde(skip)]
    pub rejected: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Reference {
    pub name: String,
    pub span: Span,
    /// Why the entry's selection has no effect, when it needs evidence from a cycle.
    #[serde(skip)]
    pub rejected: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Module {
    pub name: String,
    pub imports: Vec<Reference>,
    pub enable: Vec<Reference>,
    /// The ID and version this module has when it is used as a reading.
    pub reading: Option<(String, String)>,
    /// The note under the `reading` line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Serialize)]
pub struct Library {
    pub entry: String,
    /// In dependency order, with each shared module represented once.
    pub modules: Vec<Module>,
    /// The cycles, and what they make unusable outside claims. What is left can still be checked.
    #[serde(skip)]
    pub diagnostics: Vec<Diagnostic>,
}

impl Library {
    #[must_use]
    pub fn index(&self) -> BTreeMap<&str, &Declaration> {
        self.modules
            .iter()
            .flat_map(|m| &m.declarations)
            .map(|d| (d.name.as_str(), d))
            .collect()
    }

    /// Loads a work from the entry file and optional additional library directory.
    ///
    /// Cycles do not prevent loading. They are in `diagnostics`.
    ///
    /// # Errors
    /// Returns a located diagnostic if parsing, imports or declaration checks fail, after those for
    /// any cycles already found. There is always at least one.
    pub fn load(path: &Path, library: Option<&Path>) -> Result<Self, Vec<Diagnostic>> {
        let (file, source) = open(path)?;
        Self::from_source(&file, &source, reader(path, library))
    }

    pub(crate) fn from_source(
        file: &str,
        text: &str,
        read: impl FnMut(&str) -> std::io::Result<String>,
    ) -> Result<Self, Vec<Diagnostic>> {
        let (entry, modules) = closure(file, text, read, parse::module)?;
        resolve::library(entry, modules)
    }
}

/// A parsed module, whichever grammar it has.
trait Source {
    fn name(&self) -> &str;
    fn imports(&self) -> &[Reference];
}

impl Source for Module {
    fn name(&self) -> &str {
        &self.name
    }

    fn imports(&self) -> &[Reference] {
        &self.imports
    }
}

/// The name and text of an entry file.
fn open(path: &Path) -> Result<(String, String), Diagnostic> {
    let file = path.file_name().unwrap_or_default().to_string_lossy();
    match std::fs::read_to_string(path) {
        Ok(text) => Ok((file.into_owned(), text)),
        Err(e) => Err(parse::start(&file).error("read_error", e.to_string())),
    }
}

/// Reads a module by name, next to the entry file and then in the library directory.
fn reader(path: &Path, library: Option<&Path>) -> impl Fn(&str) -> std::io::Result<String> {
    let root = path.parent().unwrap_or(Path::new("."));
    move |name| {
        let filename = format!("{name}.hn");
        match std::fs::read_to_string(root.join(&filename)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && library.is_some() => {
                std::fs::read_to_string(library.unwrap_or(root).join(filename))
            }
            result => result,
        }
    }
}

/// Parses the entry module and everything it imports, each once. Returns the entry's name too.
fn closure<M: Source>(
    file: &str,
    text: &str,
    mut read: impl FnMut(&str) -> std::io::Result<String>,
    parse: impl Fn(&str, &str) -> Result<M, Diagnostic>,
) -> Result<(String, BTreeMap<String, M>), Diagnostic> {
    let first = parse(file, text)?;
    let entry = first.name().to_owned();
    let mut pending = vec![first];
    let mut modules = BTreeMap::new();
    let mut seen = std::collections::BTreeSet::from([entry.clone()]);
    while let Some(module) = pending.pop() {
        for import in module.imports() {
            let name = &import.name;
            if !seen.insert(name.clone()) {
                continue;
            }
            let at = Location {
                module: module.name().to_owned(),
                span: import.span,
            };
            let source = read(name)
                .map_err(|e| at.error("missing_import", format!("cannot read {name}.hn: {e}")))?;
            let loaded = parse(name, &source)?;
            if loaded.name() != name {
                let message = format!("expected {name}, found {}", loaded.name());
                return Err(at.error("wrong_module", message));
            }
            pending.push(loaded);
        }
        modules.insert(module.name().to_owned(), module);
    }
    Ok((entry, modules))
}

/// The links between modules, for finding circular imports.
fn import_graph<M: Source>(modules: &BTreeMap<String, M>) -> cycles::Graph {
    let edges = |name: &String, m: &M| {
        let edge = |r: &Reference| {
            let at = Location {
                module: name.clone(),
                span: r.span,
            };
            (r.name.clone(), at)
        };
        m.imports().iter().map(edge).collect()
    };
    modules
        .iter()
        .map(|(name, m)| (name.clone(), edges(name, m)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(text: &str) -> Result<Library, Vec<Diagnostic>> {
        Library::from_source("Work.hn", text, |name| match name {
            "A" | "B" => Ok(format!(
                "module {name}\nprimitive P(x)\ndefine D Q(x) := P(x)\nassumption R(x): P(x) => Q(x)\nenable R"
            )),
            "Loop" => Ok("module Loop\nimport Work".into()),
            _ => Err(std::io::ErrorKind::NotFound.into()),
        })
    }

    #[test]
    fn citations_resolve_and_imports_do_not_activate_principles() {
        let lib=load("module Work\nimport A\nimport B\nclaim Test(x): A.Q(x) => B.Q(x)\n  cited_grounds A.D, B.D").unwrap();
        let index = lib.index();
        assert_eq!(index["Work.Test"].cited_grounds, ["A.Q", "B.Q"]);
        assert!(lib.modules.last().unwrap().enable.is_empty());
        assert_eq!(index["Work.Test"].location.span.end_line, 5);
    }

    #[test]
    fn invalid_libraries_have_located_diagnostics() {
        for (source, code) in [
            ("import Missing", "missing_import"),
            ("import Loop", "circular_import"),
            ("import A\nimport B\ndefine C(x) := P(x)", "ambiguous_name"),
            ("define R(x) := A.P(x)", "unbound_name"),
            ("import A\ndefine R(x) := P(y)", "unbound_variable"),
            ("import A\ndefine R(x) := P(x,x)", "arity"),
            ("primitive P(x)\nprimitive P(x)", "duplicate_name"),
            (
                "define P(x) := Q(x)\ndefine Q(x) := P(x)",
                "circular_justification",
            ),
            (
                "import A\nclaim C(x): P(x) => Q(x)\n  apply F from P(x)\nclaim F(x): P(x) => Q(x)\n  apply C from P(x)",
                "circular_justification",
            ),
            (
                "import A\nassumption S(x,y): P(x) => Q(y)",
                "unbound_premise_variable",
            ),
            ("import ../Outside", "syntax_error"),
            (
                "import A\nproposition S\nclaim C(x): P(x) => Q(x)\n  apply S from P(x)",
                "unsupported_inference",
            ),
            (
                "import A\nclaim S\n  opaque \"image\"\nclaim C(x): P(x) => Q(x)\n  apply S from P(x)",
                "unsupported_inference",
            ),
            (
                "import A\nclaim C(x): P(x) => Q(x)\n  demonstrates D",
                "expected_proposition",
            ),
            (
                "import A\nclaim C(x): P(x) => Q(x)\n  demonstrates Missing",
                "unbound_name",
            ),
            (
                "proposition S\nclaim C\n  demonstrates S\n  demonstrates S",
                "syntax_error",
            ),
            ("proposition S\nclaim C\n  demonstrates S", "missing_reason"),
            ("proposition S\nproposition S", "duplicate_name"),
            ("proposition S(x)", "syntax_error"),
            ("proposition S\n  opaque \"image\"", "syntax_error"),
            ("import A\nclaim C\n  apply R from P(x)", "syntax_error"),
        ] {
            let found = match load(&format!("module Work\n{source}")) {
                Ok(library) => library.diagnostics,
                Err(errors) => errors,
            };
            let error = &found[0];
            assert_eq!(error.code, code, "{source}");
            assert!(error.location.span.line >= 2);
        }
    }

    #[test]
    fn a_reading_with_a_cycle_anywhere_is_refused() {
        for (body, code) in [
            ("import Loop", "circular_import"),
            (
                "import A\nclaim C(x): P(x) => Q(x)\n  apply C from P(x)",
                "circular_justification",
            ),
        ] {
            let library = load(&format!("module Work\nreading r 1\n{body}")).unwrap();
            assert_eq!(library.reading().unwrap_err().code, code);
        }
    }

    #[test]
    fn another_error_beside_a_cycle_is_reported_after_it() {
        let circular = "import A\nclaim C(x): P(x) => Q(x)\n  apply C from P(x)";
        let forward = "claim D(x): P(x) => Q(x)\n  apply E from P(x)\n\
                       claim E(x): P(x) => Q(x)\n  apply R from P(x)";
        for (source, expected) in [
            (
                "import Loop\ndefine C(x) := Missing(x)".to_owned(),
                ["circular_import", "unbound_name"],
            ),
            (
                format!("{circular}\n{forward}"),
                ["circular_justification", "forward_reference"],
            ),
        ] {
            let errors = load(&format!("module Work\n{source}")).unwrap_err();
            let codes: Vec<_> = errors.iter().map(|e| e.code).collect();
            assert_eq!(codes, expected);
        }
    }
}
