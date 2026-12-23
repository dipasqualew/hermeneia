//! The parts of a saved report from `verify` that the page shows.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::modules::Location;
use crate::modules::typed::verify::Outcome;
use crate::modules::typed::{Denotation, Fact, Formula, Step, Variable};
use crate::report::json::Span;

#[derive(Debug, Deserialize)]
pub(super) struct Verification {
    /// The pinned toolchain.
    pub lean: String,
    pub entry: String,
    pub hermeneutic: String,
    pub enabled_rules: Vec<String>,
    pub assumed: Vec<String>,
    pub modules: Vec<Module>,
    pub moves: Vec<Move>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Module {
    pub name: String,
    pub imports: Vec<Named>,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Named {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Declaration {
    pub name: String,
    #[serde(flatten)]
    pub role: Role,
    #[serde(default)]
    pub only_under: Vec<String>,
    #[serde(default)]
    pub sources: Vec<Quotation>,
    pub note: Option<String>,
    #[serde(flatten)]
    pub location: Location,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "role", rename_all = "snake_case")]
pub(super) enum Role {
    Edition {
        work: Option<String>,
        translator: Option<String>,
        url: Option<String>,
        passage: Option<String>,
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
    Premise {
        formula: Formula,
    },
    Commitment {
        formula: Formula,
    },
    Claim {
        formula: Formula,
    },
    Derivation {
        witnesses: Vec<Variable>,
        steps: Vec<Step>,
    },
    Countermodel {
        things: Vec<Variable>,
        denotations: Vec<Denotation>,
        facts: Vec<Fact>,
    },
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
pub(super) struct Quotation {
    pub words: String,
    pub start: u32,
    pub end: u32,
    pub edition: String,
    pub locator: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Move {
    pub claim: String,
    pub outcome: Outcome,
    pub settled_by: Option<String>,
    pub reason: String,
    /// Missing from reports saved before E14-04.
    #[serde(default)]
    pub held_up_by: Vec<String>,
    pub from: Vec<Ground>,
    pub rests_on: Vec<String>,
    pub not_considered: Vec<String>,
    pub evidence: Vec<Evidence>,
    /// Of a move that no evidence has a file for. Missing from reports saved before E19-02.
    pub open_target: Option<Obligation>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Ground {
    pub name: String,
    pub standing: Standing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Standing {
    Assumed,
    NotAssumed,
    Claimed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Attempt {
    Accepted,
    Rejected,
    Waiting,
    TooLarge,
    BackendError,
}

#[derive(Debug, Deserialize)]
pub(super) struct Evidence {
    pub name: String,
    pub adds: Vec<Named>,
    #[serde(rename = "result")]
    pub attempt: Attempt,
    /// Of an accepted derivation.
    #[serde(default)]
    pub used: Vec<Used>,
    #[serde(default)]
    pub rules: Vec<String>,
    /// Of rejected evidence.
    pub problem: Option<Problem>,
    /// The open claims that waiting evidence needs.
    #[serde(default, rename = "for")]
    pub waits_for: Vec<String>,
    /// How Lean failed.
    pub reason: Option<String>,
    pub scope: Vec<String>,
    pub not_assumed: Vec<String>,
    /// Missing from reports saved before E14-04.
    #[serde(default)]
    pub not_verified: Vec<String>,
    pub restate_target: Vec<String>,
    pub definitions: Vec<String>,
    pub obligation: Option<Obligation>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Used {
    pub ground: String,
    pub cited_by: Vec<String>,
    pub consumed_by: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Problem {
    pub code: String,
    pub message: String,
    pub step: Option<String>,
    pub expected: Option<String>,
    pub actual: Option<String>,
    #[serde(flatten)]
    pub location: Location,
}

#[derive(Debug, Deserialize)]
pub(super) struct Obligation {
    pub file: String,
    pub map: Vec<Origin>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Origin {
    pub line: usize,
    pub item: String,
    pub id: String,
    pub module: String,
    pub span: Span,
}

impl Declaration {
    /// The formula of a premise, commitment or claim.
    pub fn stated(&self) -> Option<&Formula> {
        match &self.role {
            Role::Premise { formula } | Role::Commitment { formula } | Role::Claim { formula } => {
                Some(formula)
            }
            _ => None,
        }
    }

    fn is_evidence(&self) -> bool {
        matches!(
            self.role,
            Role::Derivation { .. } | Role::Countermodel { .. }
        )
    }
}

impl Verification {
    pub fn declarations(&self) -> impl Iterator<Item = &Declaration> + Clone {
        self.modules.iter().flat_map(|m| &m.declarations)
    }

    /// Checks that the report declares what its moves are about, so that the page can show it.
    pub fn validate(&self) -> Result<(), String> {
        let mut index = BTreeMap::new();
        for d in self.declarations() {
            if index.insert(d.name.as_str(), d).is_some() {
                return Err(format!("the report declares {} twice", d.name));
            }
        }
        let expect = |name: &str, ok: &dyn Fn(&Declaration) -> bool| match index.get(name) {
            Some(d) if ok(d) => Ok(()),
            _ => Err(format!(
                "the report is incomplete: it does not say what {name} is"
            )),
        };
        let mut judged = BTreeSet::new();
        for m in &self.moves {
            expect(&m.claim, &|d| matches!(d.role, Role::Claim { .. }))?;
            for e in &m.evidence {
                expect(&e.name, &Declaration::is_evidence)?;
                for ground in &e.scope {
                    expect(ground, &|d| d.stated().is_some())?;
                }
            }
            let evidence = m.evidence.iter().map(|e| &e.name);
            for name in evidence.chain([&m.claim]) {
                if !judged.insert(name) {
                    return Err(format!("the report judges {name} twice"));
                }
            }
        }
        Ok(())
    }
}
