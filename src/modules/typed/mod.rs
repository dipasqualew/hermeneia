//! Typed reconstructions: arguments whose moves are to be checked under a named calculus.
//!
//! Loading resolves names, types, scope, permissions and grounds, and gives no verdict on any claim.
//! [`verify`] has the Lean checker judge them (decision 002).

mod parse;
mod resolve;
pub mod verify;
pub mod vocabulary;

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Diagnostic, Location, Reference, Source, Span, closure, open, reader};

/// A calculus that the Lean checker implements.
#[derive(Debug)]
pub struct Calculus {
    pub name: &'static str,
    pub rules: &'static [Rule],
}

/// An inference rule, and what an application of it must supply.
#[derive(Debug)]
pub struct Rule {
    pub name: &'static str,
    /// What each cited step has to be, in order.
    pub steps: &'static [&'static str],
    /// Whether the application names a subject or witness.
    pub names_subject: bool,
    /// What it licenses, for people. The checker has the exact statement.
    pub licenses: &'static str,
    /// Whether it drops a supposition, so that a derivation can make one.
    pub discharges: bool,
}

impl Rule {
    /// How a step applies the rule, such as `someIntro instance with SUBJECT`.
    #[must_use]
    pub fn form(&self) -> String {
        let subject = if self.names_subject {
            " with SUBJECT"
        } else {
            ""
        };
        format!("{} {}{subject}", self.name, self.steps.join(", "))
    }
}

/// The rules in `lean/Hermeneia/Classical.lean`. A test compares the two.
pub const CLASSICAL: Calculus = Calculus {
    name: "classical",
    rules: &[
        Rule {
            name: "andIntro",
            steps: &["left", "right"],
            names_subject: false,
            licenses: "From P and from Q, conclude `P and Q`, in that order.",
            discharges: false,
        },
        Rule {
            name: "impliesElim",
            steps: &["conditional", "condition"],
            names_subject: false,
            licenses: "From `P implies Q` and from P, conclude Q.",
            discharges: false,
        },
        Rule {
            name: "everyElim",
            steps: &["universal"],
            names_subject: true,
            licenses: "From `every x: T, P(x)`, conclude `P(s)`. The subject or witness `s` must have the type T.",
            discharges: false,
        },
        Rule {
            name: "someIntro",
            steps: &["instance"],
            names_subject: true,
            licenses: "From `P(s)`, conclude `some x: T, P(x)`. The subject or witness `s` must have the type T.",
            discharges: false,
        },
        Rule {
            name: "someElim",
            steps: &["existential", "supposition", "conclusion"],
            names_subject: true,
            licenses: "From `some x: T, P(x)`, and from C reached on the supposition `P(w)`, conclude C and drop that supposition. The witness `w` must have the type T. It must not occur in `some x: T, P(x)`, in C, or in any other supposition or ground that C rests on.",
            discharges: true,
        },
        Rule {
            name: "andElimLeft",
            steps: &["conjunction"],
            names_subject: false,
            licenses: "From `P and Q`, conclude P.",
            discharges: false,
        },
        Rule {
            name: "andElimRight",
            steps: &["conjunction"],
            names_subject: false,
            licenses: "From `P and Q`, conclude Q.",
            discharges: false,
        },
        Rule {
            name: "notIntro",
            steps: &["supposition", "affirmation", "denial"],
            names_subject: false,
            licenses: "From Q and from `not Q`, reached on the supposition P, conclude `not P` and drop that supposition. Either of the two may do without the supposition.",
            discharges: true,
        },
    ],
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Term {
    /// A name as written, until it is resolved. Afterwards, a variable bound around the term.
    Variable(String),
    /// A name that the derivation introduces for an unknown thing.
    Witness(String),
    /// A declared subject.
    Subject(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Formula {
    Holds {
        predicate: String,
        args: Vec<Term>,
    },
    And(Box<Formula>, Box<Formula>),
    Implies {
        condition: Box<Formula>,
        result: Box<Formula>,
    },
    Not(Box<Formula>),
    Every(Binder),
    Some(Binder),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binder {
    #[serde(flatten)]
    pub variable: Variable,
    pub body: Box<Formula>,
}

/// A name with its type: a bound variable, a parameter, a witness or a thing in a countermodel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variable {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
}

/// Words quoted from an edition. The passage is not read here: `check-sources` compares the two.
#[derive(Debug, Serialize)]
pub struct Quotation {
    pub words: String,
    /// Unicode scalar values of the edition's passage file, from 0. `end` is exclusive.
    pub start: u32,
    pub end: u32,
    pub edition: String,
    pub locator: String,
    #[serde(skip)]
    pub at: Span,
}

/// A ground that a claim or its evidence cites.
#[derive(Debug, Serialize)]
pub struct Citation {
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Reason {
    Ground {
        ground: String,
    },
    Suppose,
    Rule {
        rule: String,
        steps: Vec<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        subject: Option<Term>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Step {
    pub id: String,
    pub concludes: Formula,
    pub reason: Reason,
    pub span: Span,
}

/// A thing of the model that a declared subject is.
#[derive(Debug, Serialize, Deserialize)]
pub struct Denotation {
    pub subject: String,
    pub thing: String,
    pub span: Span,
}

/// An atomic proposition that is true in the model. Any that is not listed is false.
#[derive(Debug, Serialize, Deserialize)]
pub struct Fact {
    pub predicate: String,
    pub things: Vec<String>,
    pub span: Span,
}

#[derive(Debug, Serialize)]
#[serde(tag = "role", rename_all = "snake_case")]
pub enum Role {
    Edition {
        #[serde(flatten)]
        details: BTreeMap<String, String>,
    },
    Type,
    Subject {
        #[serde(rename = "type")]
        kind: String,
    },
    Primitive {
        parameters: Vec<Variable>,
    },
    Definition {
        parameters: Vec<Variable>,
        formula: Formula,
    },
    /// Something that the text asserts.
    Premise {
        formula: Formula,
    },
    /// Something that the editor adds.
    Commitment {
        formula: Formula,
    },
    /// A move that the text makes. It establishes nothing until its evidence is checked.
    Claim {
        formula: Formula,
        from: Vec<Citation>,
    },
    Derivation {
        of: String,
        adds: Vec<Citation>,
        witnesses: Vec<Variable>,
        steps: Vec<Step>,
    },
    Countermodel {
        of: String,
        adds: Vec<Citation>,
        things: Vec<Variable>,
        denotations: Vec<Denotation>,
        facts: Vec<Fact>,
    },
}

#[derive(Debug, Serialize)]
pub struct Declaration {
    pub name: String,
    #[serde(flatten)]
    pub role: Role,
    /// The hermeneutics that may use this sense. Left out when any may.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub only_under: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<Quotation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(flatten)]
    pub location: Location,
}

#[derive(Debug, Serialize)]
pub struct Module {
    pub name: String,
    pub imports: Vec<Reference>,
    /// What this module selects when it is the entry. Otherwise it has no effect.
    #[serde(skip)]
    hermeneutic: Option<Reference>,
    #[serde(skip)]
    enable: Vec<Reference>,
    #[serde(skip)]
    assume: Vec<Reference>,
    pub declarations: Vec<Declaration>,
}

impl Declaration {
    /// What it is, as the keyword or `definition`.
    #[must_use]
    pub fn role_name(&self) -> &'static str {
        resolve::Kind::of(&self.role).name()
    }
}

impl Source for Module {
    fn name(&self) -> &str {
        &self.name
    }

    fn imports(&self) -> &[Reference] {
        &self.imports
    }
}

/// How a cited ground stands before any claim is judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// A premise or commitment that the entry assumes.
    Assumed,
    /// One that it does not, so no evidence can use it.
    NotAssumed,
    /// An earlier claim, which stands or falls with its own evidence.
    Claimed,
}

#[derive(Debug, Serialize)]
pub struct Ground {
    pub name: String,
    /// `premise`, `commitment` or `claim`.
    pub role: &'static str,
    pub standing: Standing,
}

#[derive(Debug, Serialize)]
pub struct Evidence {
    pub name: String,
    pub role: &'static str,
    /// The grounds it uses beyond those of the claim.
    pub adds: Vec<Ground>,
}

/// A claimed move with its grounds and the evidence offered for it, all unchecked.
#[derive(Debug, Serialize)]
pub struct Move {
    pub claim: String,
    pub from: Vec<Ground>,
    /// Empty when nobody has offered any. The claim is then unproved.
    pub evidence: Vec<Evidence>,
}

/// A reconstruction whose every name, type and permission is settled.
#[derive(Debug, Serialize)]
pub struct Reconstruction {
    pub entry: String,
    pub hermeneutic: String,
    /// In the order of the calculus.
    pub enabled_rules: Vec<String>,
    /// The premises and commitments that the entry assumes, in the order of `modules`.
    pub assumed: Vec<String>,
    /// In dependency order, with each shared module represented once.
    pub modules: Vec<Module>,
    pub moves: Vec<Move>,
}

impl Reconstruction {
    /// Loads and resolves the entry file and its imports, which can also come from `library`.
    ///
    /// # Errors
    /// Returns located diagnostics if anything is malformed, unresolved, ill-typed, not permitted or
    /// circular. There is always at least one.
    pub fn load(path: &Path, library: Option<&Path>) -> Result<Self, Vec<Diagnostic>> {
        let (file, text) = open(path)?;
        Self::from_source(&file, &text, reader(path, library))
    }

    fn from_source(
        file: &str,
        text: &str,
        read: impl FnMut(&str) -> std::io::Result<String>,
    ) -> Result<Self, Vec<Diagnostic>> {
        let (entry, modules) = closure(file, text, read, parse::module)?;
        resolve::reconstruction(entry, modules)
    }
}

/// The modules of an entry and its imports, with only the editions of their quotations settled.
#[derive(Debug)]
pub struct Quotations {
    pub entry: String,
    /// In dependency order. Names inside formulas and evidence are as written.
    pub modules: Vec<Module>,
}

impl Quotations {
    /// Loads what `Reconstruction::load` does, but settles only what a source check needs. So a
    /// fault in an argument, or an entry without a hermeneutic, does not prevent the check.
    ///
    /// # Errors
    /// Returns located diagnostics if a module cannot be read or parsed, imports are circular, or a
    /// quotation cites something that is not a visible edition. There is always at least one.
    pub fn load(path: &Path, library: Option<&Path>) -> Result<Self, Vec<Diagnostic>> {
        let (file, text) = open(path)?;
        let (entry, modules) = closure(&file, &text, reader(path, library), parse::module)?;
        let modules = resolve::quotations(modules)?;
        Ok(Self { entry, modules })
    }

    /// The full names of the editions that `name` can mean: itself, or the last part of them.
    #[must_use]
    pub fn editions(&self, name: &str) -> Vec<&str> {
        let editions = self.modules.iter().flat_map(|m| {
            let declared = m.declarations.iter();
            declared
                .filter(|d| matches!(d.role, Role::Edition { .. }))
                .filter(|d| d.name == name || d.name.rsplit('.').next() == Some(name))
        });
        editions.map(|d| d.name.as_str()).collect()
    }
}

#[cfg(test)]
mod tests;
