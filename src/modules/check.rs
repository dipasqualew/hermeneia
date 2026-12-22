//! Each claim has its own append-only proof. References point backwards, so two
//! independent derivations of a premise can be preserved without copying proofs.
use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use super::{Declaration, Diagnostic, Library, Literal, Location, Operation, Role, Step};

type Bindings = BTreeMap<String, String>;

impl std::fmt::Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sign = if self.negative { "not " } else { "" };
        write!(f, "{sign}{}({})", self.predicate, self.args.join(", "))
    }
}

fn bind(patterns: &[Literal], inputs: &[Literal]) -> Option<Bindings> {
    if patterns.len() != inputs.len() {
        return None;
    }
    let mut bindings = Bindings::new();
    for (pattern, input) in patterns.iter().zip(inputs) {
        if pattern.predicate != input.predicate || pattern.negative != input.negative {
            return None;
        }
        // Resolution guarantees equal arities. A variable has just one binding
        // across the entire joint premise, including repeated arguments.
        for (variable, value) in pattern.args.iter().zip(&input.args) {
            if bindings
                .entry(variable.clone())
                .or_insert_with(|| value.clone())
                != value
            {
                return None;
            }
        }
    }
    Some(bindings)
}

fn instantiate(pattern: &Literal, bindings: &Bindings) -> Literal {
    Literal {
        predicate: pattern.predicate.clone(),
        negative: pattern.negative,
        args: pattern
            .args
            .iter()
            .map(|arg| bindings[arg].clone())
            .collect(),
    }
}

/// Everything at the far end of the routes behind a fact or a claim, through any number of earlier
/// claims. Alternatives are pooled, so a verified fact can have unresolved grounds. The `inputs` of
/// each fact keep the alternatives apart.
#[derive(Debug, Clone, Default, Serialize)]
struct Grounds<'a> {
    assumptions: BTreeSet<&'a str>,
    /// The claims without any warrant at which a route ends.
    unresolved: BTreeSet<&'a str>,
}

impl<'a> Grounds<'a> {
    fn extend(&mut self, other: &Self) {
        self.assumptions.extend(&other.assumptions);
        self.unresolved.extend(&other.unresolved);
    }

    fn of<'f>(facts: impl IntoIterator<Item = &'f Fact<'a>>) -> Self
    where
        'a: 'f,
    {
        let mut grounds = Self::default();
        for fact in facts {
            grounds.extend(&fact.rests_on);
        }
        grounds
    }
}

#[derive(Debug, Serialize)]
struct Fact<'a> {
    id: usize,
    line: usize,
    result: Literal,
    via: &'static str,
    declaration: Option<&'a str>,
    bindings: Bindings,
    /// One group per required premise. Any one ID within a group suffices.
    inputs: Vec<Vec<usize>>,
    verified: bool,
    rests_on: Grounds<'a>,
}

#[derive(Debug, Serialize)]
pub struct Assessment<'a> {
    claim: &'a str,
    outcome: &'static str,
    /// `None` when the statement was not translated.
    target: Option<&'a Literal>,
    warrants: Vec<usize>,
    facts: Vec<Fact<'a>>,
    diagnostics: Vec<Diagnostic>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

/// The claims that demonstrate one proposition. Each keeps its own assessment, and there is no
/// outcome for the proposition as a whole.
#[derive(Debug, Serialize)]
struct Demonstrations<'a> {
    proposition: &'a str,
    demonstrations: Vec<&'a str>,
}

#[derive(Debug, Serialize)]
pub struct Report<'a> {
    status: &'static str,
    scope: &'static str,
    library: &'a Library,
    /// Left out when there are none. A claim's own diagnostics are with the claim.
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    diagnostics: &'a [Diagnostic],
    enabled_assumptions: Vec<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    propositions: Vec<Demonstrations<'a>>,
    claims: Vec<Assessment<'a>>,
}

/// What an application of an assessed claim adds to a proof.
struct Assessed<'a> {
    verified: bool,
    grounds: Grounds<'a>,
}

struct Context<'a> {
    index: BTreeMap<&'a str, &'a Declaration>,
    /// What the entry selects, including `rejected` ones.
    enabled: Vec<&'a str>,
    /// The selected assumptions that a cycle makes unusable, with the reason.
    rejected: BTreeMap<&'a str, &'a str>,
    assessed: BTreeMap<&'a str, Assessed<'a>>,
}

impl<'a> Context<'a> {
    fn apply(
        &self,
        proof: &mut Assessment<'a>,
        at: &Location,
        rule: &str,
        inputs: &[Literal],
        supports: &[Vec<usize>],
    ) {
        let all = rule == "*";
        let candidates = if all {
            self.enabled.as_slice()
        } else {
            std::slice::from_ref(&rule)
        };
        for name in candidates {
            let d = self.index[name];
            let mut rests_on = proof.grounds(supports);
            let (premises, conclusion, via, checked) = match &d.role {
                Role::Assumption {
                    premises,
                    conclusion,
                } => {
                    if !all && !self.enabled.contains(name) {
                        proof
                            .diagnostics
                            .push(at.error("inactive_assumption", *name));
                        continue;
                    }
                    if let Some(reason) = self.rejected.get(name) {
                        // Under `*`, only a principle that would have applied is worth a mention.
                        if !all || bind(premises, inputs).is_some() {
                            proof
                                .diagnostics
                                .push(at.error("rejected_evidence", *reason));
                        }
                        continue;
                    }
                    rests_on.assumptions.insert(&d.name);
                    (premises, conclusion, "assumption", true)
                }
                Role::Claim {
                    premises,
                    conclusion: Some(conclusion),
                    ..
                } => {
                    let earlier = &self.assessed[d.name.as_str()];
                    rests_on.extend(&earlier.grounds);
                    (premises, conclusion, "claim", earlier.verified)
                }
                _ => unreachable!("resolution restricts formal applications"),
            };
            if let Some(bindings) = bind(premises, inputs) {
                proof.facts.push(Fact {
                    id: proof.facts.len(),
                    line: at.span.line,
                    result: instantiate(conclusion, &bindings),
                    via,
                    declaration: Some(&d.name),
                    bindings,
                    inputs: supports.to_vec(),
                    verified: checked && proof.supported(supports),
                    rests_on,
                });
            } else if !all {
                proof.diagnostics.push(at.error(
                    "premise_mismatch",
                    format!("inputs do not jointly instantiate {name}"),
                ));
            }
        }
    }

    fn step(&self, proof: &mut Assessment<'a>, module: &str, step: &Step) {
        let at = Location {
            module: module.to_owned(),
            span: step.span,
        };
        if let Some(reason) = &step.rejected {
            proof
                .diagnostics
                .push(at.error("rejected_evidence", reason));
            return;
        }
        match &step.operation {
            Operation::Opaque { reason } => proof
                .diagnostics
                .push(at.error("opaque_translation", reason)),
            Operation::Unsupported { reason } => proof
                .diagnostics
                .push(at.error("unsupported_inference", reason)),
            Operation::Unfold { input } => {
                let Some(inputs) = proof.inputs(&at, std::slice::from_ref(input)) else {
                    return;
                };
                let d = self.index[input.predicate.as_str()];
                let Role::Definition { expansion } = &d.role else {
                    unreachable!()
                };
                let bindings: Bindings = d
                    .parameters
                    .iter()
                    .cloned()
                    .zip(input.args.iter().cloned())
                    .collect();
                for pattern in expansion {
                    proof.facts.push(Fact {
                        id: proof.facts.len(),
                        line: at.span.line,
                        result: instantiate(pattern, &bindings),
                        via: "definition",
                        declaration: Some(&d.name),
                        bindings: bindings.clone(),
                        verified: proof.supported(&inputs),
                        rests_on: proof.grounds(&inputs),
                        inputs: inputs.clone(),
                    });
                }
            }
            Operation::Apply { rule, inputs } => {
                if let Some(supports) = proof.inputs(&at, inputs) {
                    self.apply(proof, &at, rule, inputs, &supports);
                }
            }
        }
    }
}

impl<'a> Assessment<'a> {
    fn matching(&self, input: &Literal) -> Vec<usize> {
        self.facts
            .iter()
            .filter(|f| f.result == *input)
            .map(|f| f.id)
            .collect()
    }

    fn inputs(&mut self, at: &Location, inputs: &[Literal]) -> Option<Vec<Vec<usize>>> {
        let mut groups = vec![];
        for input in inputs {
            let matches = self.matching(input);
            if matches.is_empty() {
                self.diagnostics
                    .push(at.error("missing_premise", format!("{input} has no earlier support")));
                return None;
            }
            groups.push(matches);
        }
        Some(groups)
    }

    fn supported(&self, groups: &[Vec<usize>]) -> bool {
        groups
            .iter()
            .all(|group| group.iter().any(|&id| self.facts[id].verified))
    }

    fn grounds(&self, groups: &[Vec<usize>]) -> Grounds<'a> {
        Grounds::of(groups.iter().flatten().map(|&id| &self.facts[id]))
    }

    /// What a later application of this claim rests on. A claim without a warrant has nothing
    /// further back to follow, so it is itself the unresolved ground.
    fn assessed(&self) -> Assessed<'a> {
        let mut grounds = Grounds::of(self.warrants.iter().map(|&id| &self.facts[id]));
        if self.warrants.is_empty() {
            grounds.unresolved.insert(self.claim);
        }
        Assessed {
            verified: self.outcome == "verified",
            grounds,
        }
    }

    /// The statement itself needs rejected evidence, so no step is tried and nothing is a warrant.
    fn reject(&mut self, diagnostic: Diagnostic) {
        self.facts.clear();
        self.outcome = "indeterminate";
        self.reason = Some("The statement relies on circular evidence.".into());
        self.diagnostics.push(diagnostic);
    }

    fn finish(&mut self) {
        let Some(target) = self.target else {
            self.outcome = "indeterminate";
            self.reason = Some("The statement is not translated. See the step diagnostics.".into());
            return;
        };
        self.warrants = self.matching(target);
        self.outcome = if self.warrants.iter().any(|&id| self.facts[id].verified) {
            "verified"
        } else if !self.warrants.is_empty() {
            self.reason = Some("Every supplied path relies on an unresolved claim.".into());
            "conditional"
        } else if !self.diagnostics.is_empty() {
            self.reason = Some("Assessment incomplete. See the step diagnostics.".into());
            "indeterminate"
        } else {
            self.reason = Some(format!(
                "No supplied step yields {target} from the available facts under this reading."
            ));
            "hermeneutical_leap"
        };
    }
}

impl Library {
    /// Every proposition with its demonstrations, both in dependency order.
    fn propositions(&self) -> Vec<Demonstrations<'_>> {
        let declarations = || self.modules.iter().flat_map(|m| &m.declarations);
        let mut found: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for d in declarations() {
            if let Role::Claim {
                demonstrates: Some(proposition),
                ..
            } = &d.role
            {
                found.entry(proposition).or_default().push(&d.name);
            }
        }
        declarations()
            .filter(|d| matches!(d.role, Role::Proposition))
            .map(|d| Demonstrations {
                proposition: &d.name,
                demonstrations: found.remove(d.name.as_str()).unwrap_or_default(),
            })
            .collect()
    }

    /// Checks only the written steps. Imported modules' own selections never
    /// change the reading chosen by the entry file.
    ///
    /// Evidence from a cycle supports nothing, and a step or claim that needs it says so in its
    /// diagnostics, so that it is never a leap. Everything else is checked as usual.
    #[must_use]
    pub fn check(&self) -> Report<'_> {
        let index = self.index();
        let selections: Vec<_> = self
            .modules
            .iter()
            .filter(|m| m.name == self.entry)
            .flat_map(|m| &m.enable)
            .filter(|r| matches!(index[r.name.as_str()].role, Role::Assumption { .. }))
            .collect();
        let rejected = selections
            .iter()
            .filter_map(|r| {
                let reason = r.rejected.as_ref();
                let reason = reason.or(index[r.name.as_str()].rejected.as_ref())?;
                Some((r.name.as_str(), reason.as_str()))
            })
            .collect();
        let mut context = Context {
            index,
            enabled: selections.iter().map(|r| r.name.as_str()).collect(),
            rejected,
            assessed: BTreeMap::new(),
        };
        let mut claims = vec![];
        for d in self.modules.iter().flat_map(|m| &m.declarations) {
            let Role::Claim {
                premises,
                conclusion,
                steps,
                ..
            } = &d.role
            else {
                continue;
            };
            let facts = premises
                .iter()
                .enumerate()
                .map(|(id, input)| Fact {
                    id,
                    line: d.location.span.line,
                    result: input.clone(),
                    via: "hypothesis",
                    declaration: None,
                    bindings: Bindings::new(),
                    inputs: vec![],
                    verified: true,
                    rests_on: Grounds::default(),
                })
                .collect();
            let mut proof = Assessment {
                claim: &d.name,
                outcome: "unassessed",
                target: conclusion.as_ref(),
                warrants: vec![],
                facts,
                diagnostics: vec![],
                reason: None,
            };
            if let Some(reason) = &d.rejected {
                proof.reject(d.location.error("rejected_evidence", reason));
            } else {
                for step in steps {
                    context.step(&mut proof, &d.location.module, step);
                }
                proof.finish();
            }
            context.assessed.insert(&d.name, proof.assessed());
            claims.push(proof);
        }
        Report {
            status: if self.diagnostics.is_empty() {
                "compiled"
            } else {
                "declaration_error"
            },
            scope: "explicit_steps",
            library: self,
            diagnostics: &self.diagnostics,
            enabled_assumptions: context
                .enabled
                .into_iter()
                .filter(|name| !context.rejected.contains_key(name))
                .collect(),
            propositions: self.propositions(),
            claims,
        }
    }
}
