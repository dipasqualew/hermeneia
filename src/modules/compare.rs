//! Compares two saved `check` reports over the same work, support by support.
//!
//! Only facts on a route to a claim's target count. A support is identified by its step, the
//! declaration used and the result, never by its number or by its place in the report.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Literal;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) struct Grounds {
    pub(crate) assumptions: BTreeSet<String>,
    pub(crate) unresolved: BTreeSet<String>,
}

#[derive(Debug, Deserialize)]
struct Fact {
    id: usize,
    line: usize,
    result: Literal,
    via: String,
    declaration: Option<String>,
    bindings: BTreeMap<String, String>,
    inputs: Vec<Vec<usize>>,
    verified: bool,
    rests_on: Grounds,
}

#[derive(Debug, Deserialize)]
struct Claim {
    #[serde(rename = "claim")]
    name: String,
    outcome: String,
    warrants: Vec<usize>,
    facts: Vec<Fact>,
}

#[derive(Debug, Deserialize)]
struct Module {
    declarations: Vec<Declaration>,
}

#[derive(Debug, Deserialize)]
struct SavedLibrary {
    entry: String,
    modules: Vec<Module>,
}

#[derive(Debug, Deserialize)]
struct Lines {
    line: usize,
}

#[derive(Debug, Deserialize)]
struct Step {
    span: Lines,
    #[serde(flatten)]
    content: BTreeMap<String, Value>,
}

#[derive(Debug, Deserialize)]
struct Declaration {
    name: String,
    source: Option<String>,
    module: String,
    span: Lines,
    #[serde(default)]
    demonstrates: Option<String>,
    #[serde(default)]
    steps: Vec<Step>,
    #[serde(flatten)]
    rest: BTreeMap<String, Value>,
}

impl Declaration {
    /// Whether both say the same thing. Places, notes, sources and citations support nothing.
    fn agrees(&self, other: &Self) -> bool {
        let formal = ["role", "parameters", "premises", "conclusion", "expansion"];
        formal
            .iter()
            .all(|&key| self.rest.get(key) == other.rest.get(key))
            && self.demonstrates == other.demonstrates
            && self.steps.len() == other.steps.len()
            && (self.steps.iter().zip(&other.steps)).all(|(a, b)| a.content == b.content)
    }
}

/// A `check` report read back from JSON.
#[derive(Debug, Deserialize)]
pub struct Saved {
    library: SavedLibrary,
    enabled_assumptions: BTreeSet<String>,
    claims: Vec<Claim>,
}

impl Saved {
    /// Reads a report that `check` completed.
    ///
    /// # Errors
    /// Returns a message if the text is anything else, or if a link in it leads nowhere.
    pub fn parse(text: &str) -> Result<Self, String> {
        let report: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if report["status"] != "compiled" || report["scope"] != "explicit_steps" {
            return Err("not the report of a successful `check`".to_owned());
        }
        let saved: Self = serde_json::from_value(report).map_err(|e| e.to_string())?;
        let declarations = saved.declarations();
        for claim in &saved.claims {
            let sound = declarations.get(claim.name.as_str()).is_some_and(|d| {
                claim.warrants.iter().all(|&id| id < claim.facts.len())
                    && claim.facts.iter().enumerate().all(|(id, fact)| {
                        fact.id == id
                            && (fact.via == "hypothesis" || position(d, fact).is_some())
                            && fact.inputs.iter().all(|group| {
                                !group.is_empty() && group.iter().all(|&input| input < id)
                            })
                    })
            });
            if !sound {
                return Err(format!("the links of {} do not resolve", claim.name));
            }
        }
        Ok(saved)
    }

    fn declarations(&self) -> BTreeMap<&str, &Declaration> {
        let modules = self.library.modules.iter();
        modules
            .flat_map(|m| &m.declarations)
            .map(|d| (d.name.as_str(), d))
            .collect()
    }

    fn claims(&self) -> BTreeMap<&str, &Claim> {
        self.claims.iter().map(|c| (c.name.as_str(), c)).collect()
    }

    fn reading(&self) -> Reading<'_> {
        Reading {
            entry: &self.library.entry,
            enabled_assumptions: &self.enabled_assumptions,
        }
    }
}

/// The place of the fact's step in its claim, or `None` for a hypothesis.
fn position(claim: &Declaration, fact: &Fact) -> Option<usize> {
    if fact.via == "hypothesis" {
        return None;
    }
    claim.steps.iter().position(|s| s.span.line == fact.line)
}

/// Step, declaration and result.
type Key<'a> = (Option<usize>, Option<&'a str>, String);

impl Claim {
    fn supports(&self, declaration: &Declaration) -> BTreeMap<Key<'_>, &Fact> {
        let key = |fact: &Fact| (position(declaration, fact), fact.result.to_string());
        self.facts
            .iter()
            .map(|fact| {
                let (step, result) = key(fact);
                ((step, fact.declaration.as_deref(), result), fact)
            })
            .collect()
    }

    /// The facts on some route to the target.
    fn used(&self) -> BTreeSet<usize> {
        let mut used: BTreeSet<_> = self.warrants.iter().copied().collect();
        // Inputs come before the facts that use them.
        for fact in self.facts.iter().rev() {
            if used.contains(&fact.id) {
                used.extend(fact.inputs.iter().flatten());
            }
        }
        used
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct Reading<'a> {
    pub(crate) entry: &'a str,
    pub(crate) enabled_assumptions: &'a BTreeSet<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Commitments<'a> {
    pub(crate) lost: BTreeSet<&'a str>,
    pub(crate) added: BTreeSet<&'a str>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Sides<T> {
    pub(crate) before: T,
    pub(crate) after: T,
}

/// Where to find a support in one of the reports, and what it rests on there.
#[derive(Debug, Serialize)]
pub(crate) struct Side<'a> {
    pub(crate) fact: usize,
    pub(crate) line: usize,
    pub(crate) inputs: &'a [Vec<usize>],
    pub(crate) verified: bool,
    pub(crate) rests_on: &'a Grounds,
}

#[derive(Debug, Serialize)]
pub(crate) struct Support<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) change: Option<&'static str>,
    pub(crate) result: String,
    pub(crate) via: &'a str,
    pub(crate) declaration: Option<&'a str>,
    pub(crate) bindings: &'a BTreeMap<String, String>,
    /// The formula that each group of inputs supports.
    pub(crate) requires: Vec<String>,
    /// The changed commitments behind this difference.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub(crate) because: BTreeSet<&'a str>,
    #[serde(flatten)]
    pub(crate) sides: Sides<Option<Side<'a>>>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Difference<'a> {
    pub(crate) claim: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) demonstrates: Option<&'a str>,
    pub(crate) source: Option<&'a str>,
    pub(crate) outcome: Sides<&'a str>,
    pub(crate) because: BTreeSet<&'a str>,
    pub(crate) changes: Vec<Support<'a>>,
    pub(crate) unchanged_warrants: Vec<Support<'a>>,
}

/// What differs between two reports.
#[derive(Debug, Serialize)]
pub struct Comparison<'a> {
    pub(crate) status: &'static str,
    #[serde(flatten)]
    pub(crate) readings: Sides<Reading<'a>>,
    pub(crate) commitments: Commitments<'a>,
    pub(crate) claims: Vec<Difference<'a>>,
}

/// The changed commitments that either of the two facts rests on.
fn because<'a>(
    before: Option<&'a Fact>,
    after: Option<&'a Fact>,
    changed: &Commitments<'a>,
) -> BTreeSet<&'a str> {
    let among = |fact: Option<&'a Fact>, names: &BTreeSet<&'a str>| -> Vec<&'a str> {
        let assumptions = fact.into_iter().flat_map(|f| &f.rests_on.assumptions);
        assumptions
            .map(String::as_str)
            .filter(|name| names.contains(name))
            .collect()
    };
    let mut names = BTreeSet::from_iter(among(before, &changed.lost));
    names.extend(among(after, &changed.added));
    names
}

/// The change to a support, if any.
///
/// Both reports check the same steps, so a route can only appear or disappear with an assumption
/// that one reading lacks. That assumption is then in `rests_on` on one side alone, for the support
/// itself and for all that is built on it. Comparing `rests_on` therefore finds every change, however
/// many claims lie between.
fn change(before: Option<&Fact>, after: Option<&Fact>) -> Option<&'static str> {
    match (before, after) {
        (Some(_), None) => Some("lost"),
        (None, Some(_)) => Some("added"),
        (Some(a), Some(b)) if a.rests_on != b.rests_on => Some("changed"),
        _ => None,
    }
}

fn support<'a>(
    claims: (&'a Claim, &'a Claim),
    facts: (Option<&'a Fact>, Option<&'a Fact>),
    commitments: &Commitments<'a>,
) -> Option<Support<'a>> {
    let side = |fact: &'a Fact| Side {
        fact: fact.id,
        line: fact.line,
        inputs: &fact.inputs,
        verified: fact.verified,
        rests_on: &fact.rests_on,
    };
    let (claim, fact) = match facts {
        (Some(fact), _) => (claims.0, fact),
        (None, Some(fact)) => (claims.1, fact),
        (None, None) => return None,
    };
    let required = fact.inputs.iter().map(|group| group[0]);
    Some(Support {
        change: change(facts.0, facts.1),
        result: fact.result.to_string(),
        via: &fact.via,
        declaration: fact.declaration.as_deref(),
        bindings: &fact.bindings,
        requires: required
            .map(|id| claim.facts[id].result.to_string())
            .collect(),
        because: because(facts.0, facts.1, commitments),
        sides: Sides {
            before: facts.0.map(side),
            after: facts.1.map(side),
        },
    })
}

fn difference<'a>(
    declarations: (&'a Declaration, &'a Declaration),
    (before, after): (&'a Claim, &'a Claim),
    commitments: &Commitments<'a>,
) -> Option<Difference<'a>> {
    let supports = (
        before.supports(declarations.0),
        after.supports(declarations.1),
    );
    let used = (before.used(), after.used());
    let keys: BTreeSet<_> = supports.0.keys().chain(supports.1.keys()).collect();

    let (mut changes, mut unchanged_warrants) = (vec![], vec![]);
    let mut behind = BTreeSet::new();
    let mut behind_unused = BTreeSet::new();
    for key in keys {
        let facts = (supports.0.get(key).copied(), supports.1.get(key).copied());
        let differs = change(facts.0, facts.1).is_some();
        // A support that both reports have but only one uses is not a change by itself. The support
        // that stopped or started using it is.
        if facts.0.is_some_and(|f| used.0.contains(&f.id))
            || facts.1.is_some_and(|f| used.1.contains(&f.id))
        {
            if differs {
                behind.extend(because(facts.0, facts.1, commitments));
                changes.extend(support((before, after), facts, commitments));
            } else if facts.0.is_some_and(|f| before.warrants.contains(&f.id)) {
                unchanged_warrants.extend(support((before, after), facts, commitments));
            }
        } else if differs {
            behind_unused.extend(because(facts.0, facts.1, commitments));
        }
    }
    if changes.is_empty() {
        if before.outcome == after.outcome {
            return None;
        }
        // No route in either report, but assessment got to a different step.
        behind = behind_unused;
    }
    Some(Difference {
        claim: &before.name,
        demonstrates: declarations.0.demonstrates.as_deref(),
        source: declarations.0.source.as_deref(),
        outcome: Sides {
            before: &before.outcome,
            after: &after.outcome,
        },
        because: behind,
        changes,
        unchanged_warrants,
    })
}

/// Compares two reports over the same work.
///
/// # Errors
/// Returns a message if the reports check different claims, or if they declare something in
/// different ways. A difference could then come from the work and not from the reading.
pub fn compare<'a>(before: &'a Saved, after: &'a Saved) -> Result<Comparison<'a>, String> {
    let declarations = (before.declarations(), after.declarations());
    for (name, declaration) in &declarations.0 {
        if let Some(other) = declarations.1.get(name)
            && !declaration.agrees(other)
        {
            return Err(format!("the reports declare {name} differently"));
        }
    }
    let claims = (before.claims(), after.claims());
    for (these, those) in [(&claims.0, &claims.1), (&claims.1, &claims.0)] {
        if let Some(name) = these.keys().find(|name| !those.contains_key(*name)) {
            return Err(format!("only one of the reports checks {name}"));
        }
    }

    let only = |these: &'a Saved, those: &'a Saved| {
        let names = these
            .enabled_assumptions
            .difference(&those.enabled_assumptions);
        names.map(String::as_str).collect()
    };
    let commitments = Commitments {
        lost: only(before, after),
        added: only(after, before),
    };
    let mut names: Vec<_> = claims.0.keys().copied().collect();
    // The order of modules in a report depends on the entry's imports.
    names.sort_by_key(|name| {
        let d = declarations.0[name];
        (&d.module, d.span.line)
    });
    Ok(Comparison {
        status: "compared",
        claims: names
            .into_iter()
            .filter_map(|name| {
                difference(
                    (declarations.0[name], declarations.1[name]),
                    (claims.0[name], claims.1[name]),
                    &commitments,
                )
            })
            .collect(),
        readings: Sides {
            before: before.reading(),
            after: after.reading(),
        },
        commitments,
    })
}
