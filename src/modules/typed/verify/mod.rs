//! Has Lean judge the evidence for each move, and reports what it found.
//!
//! A verdict on evidence is only ever what the audit confirms. A failed attempt, a missing
//! dependency and a failure of Lean itself each stay what they are: none of them shows a gap.

mod lean;
mod lower;
mod text;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{
    Declaration, Ground, Location, Module, Move, Reason, Reconstruction, Role, Standing, Step,
};
use lean::{Finding, Lean};
use lower::{Index, Statement, obligation, stated};
pub use lower::{Obligation, Origin};
pub(crate) use text::{Names, formula, signature, term};

/// How a claimed move stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// A derivation checked.
    Verified,
    /// A countermodel checked, so the cited grounds do not warrant the claim: a hermeneutical leap.
    UnwarrantedInScope,
    /// A step of the derivation does not hold. Another derivation still might.
    RejectedStep,
    /// Nothing settles the move.
    Unresolved,
    /// Lean failed, so nothing is known about the move.
    NotJudged,
}

/// How one piece of evidence fared.
#[derive(Debug, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Attempt<'a> {
    Accepted {
        /// For a derivation, the grounds it uses. Empty for a countermodel, which uses its scope.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        used: Vec<Used<'a>>,
        /// The rules it applies, in the order of the calculus.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        rules: Vec<&'a str>,
    },
    Rejected {
        problem: Problem,
    },
    /// It relies on earlier claims that are not verified, so it was not checked.
    Waiting {
        #[serde(rename = "for")]
        claims: Vec<&'a str>,
    },
    /// It is beyond what can be checked.
    TooLarge,
    /// Lean could not be run, or failed.
    BackendError {
        reason: String,
    },
}

/// A ground that an accepted derivation rests on.
#[derive(Debug, Serialize)]
pub struct Used<'a> {
    pub ground: &'a str,
    /// The steps that repeat it.
    pub cited_by: Vec<&'a str>,
    /// The steps that apply a rule to those.
    pub consumed_by: Vec<&'a str>,
}

/// The first thing wrong with the evidence.
#[derive(Debug, Serialize)]
pub struct Problem {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual: Option<String>,
    #[serde(flatten)]
    pub location: Location,
}

#[derive(Debug, Serialize)]
pub struct Judged<'a> {
    pub name: &'a str,
    pub role: &'static str,
    pub adds: &'a [Ground],
    #[serde(flatten)]
    pub attempt: Attempt<'a>,
    /// The grounds it was judged on: those cited, except any that the entry does not assume.
    pub scope: Vec<&'a str>,
    /// Cited grounds that the entry does not assume.
    pub not_assumed: Vec<&'a str>,
    /// Earlier claims in the scope that are not verified. A countermodel grants them.
    pub not_verified: Vec<&'a str>,
    /// Grounds in the scope with the same formula as the claim.
    pub restate_target: Vec<&'a str>,
    /// Definitions that were replaced by what they stand for.
    pub definitions: Vec<&'a str>,
    pub obligation: Option<Obligation<'a>>,
}

#[derive(Debug, Serialize)]
pub struct JudgedMove<'a> {
    pub claim: &'a str,
    pub outcome: Outcome,
    /// The evidence that settles it.
    pub settled_by: Option<&'a str>,
    /// Why the outcome is what it is.
    pub reason: String,
    /// If the evidence waits for earlier claims, the ones where the trouble starts. The claims in
    /// between are open only because of these.
    pub held_up_by: Vec<&'a str>,
    pub from: &'a [Ground],
    /// For a verified claim, the premises and commitments behind it, through earlier claims.
    pub rests_on: Vec<&'a str>,
    /// Grounds that the entry assumes, but that nothing here cites or rests on.
    pub not_considered: Vec<&'a str>,
    pub evidence: Vec<Judged<'a>>,
    /// If no evidence has a file, one that states the move. Lean is not run on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_target: Option<Obligation<'a>>,
}

/// The report. All but `moves` is as `resolve` gives it.
#[derive(Debug, Serialize)]
pub struct Verification<'a> {
    pub status: &'static str,
    /// The pinned toolchain.
    pub lean: &'static str,
    pub entry: &'a str,
    pub hermeneutic: &'a str,
    pub enabled_rules: &'a [String],
    pub assumed: &'a [String],
    pub modules: &'a [Module],
    pub moves: Vec<JudgedMove<'a>>,
}

impl Verification<'_> {
    /// The first failure of Lean, if there was one.
    #[must_use]
    pub fn backend_error(&self) -> Option<&str> {
        let mut attempts = self.moves.iter().flat_map(|m| &m.evidence);
        attempts.find_map(|e| match &e.attempt {
            Attempt::BackendError { reason } => Some(reason.as_str()),
            _ => None,
        })
    }

    /// Every generated file.
    pub fn obligations(&self) -> impl Iterator<Item = &Obligation<'_>> {
        self.moves.iter().flat_map(|m| {
            let evidence = m.evidence.iter().filter_map(|e| e.obligation.as_ref());
            evidence.chain(&m.open_target)
        })
    }

    /// The report for people.
    #[must_use]
    pub fn text(&self) -> String {
        text::report(self)
    }
}

impl Reconstruction {
    /// Judges every move by the evidence offered for it.
    #[must_use]
    pub fn verify(&self) -> Verification<'_> {
        let declarations = self.modules.iter().flat_map(|m| &m.declarations);
        let index: Index = declarations.map(|d| (d.name.as_str(), d)).collect();
        let mut judge = Judge {
            of: self,
            index: &index,
            lean: None,
            outcomes: BTreeMap::new(),
        };
        let mut moves: Vec<Option<JudgedMove>> = self.moves.iter().map(|_| None).collect();
        // Claims do not depend on each other in circles, so each round judges at least one.
        while moves.iter().any(Option::is_none) {
            for (i, m) in self.moves.iter().enumerate() {
                if moves[i].is_none() && judge.is_ready(m) {
                    let files = self.moves[..i].iter().map(|m| m.evidence.len()).sum();
                    moves[i] = Some(judge.judge(m, files));
                }
            }
        }
        let mut report = Verification {
            status: "checked",
            lean: lean::toolchain(),
            entry: &self.entry,
            hermeneutic: &self.hermeneutic,
            enabled_rules: &self.enabled_rules,
            assumed: &self.assumed,
            modules: &self.modules,
            moves: moves.into_iter().flatten().collect(),
        };
        if report.backend_error().is_some() {
            report.status = "backend_error";
        }
        report
    }
}

struct Judge<'a, 'i> {
    of: &'a Reconstruction,
    index: &'i Index<'a>,
    /// Started when the first evidence needs it.
    lean: Option<Result<Lean, String>>,
    /// Each claim judged so far.
    outcomes: BTreeMap<&'a str, Settled<'a>>,
}

/// What later claims need to know of an earlier one.
struct Settled<'a> {
    outcome: Outcome,
    rests_on: Vec<&'a str>,
    /// Where the trouble starts for whatever waits for this claim.
    trouble: Vec<&'a str>,
}

/// The steps that repeat a ground, each with that ground.
fn repeating(d: &Declaration) -> impl Iterator<Item = (&str, &str)> {
    let steps: &[Step] = match &d.role {
        Role::Derivation { steps, .. } => steps,
        _ => &[],
    };
    steps.iter().filter_map(|step| match &step.reason {
        Reason::Ground { ground } => Some((step.id.as_str(), ground.as_str())),
        _ => None,
    })
}

fn repeated(d: &Declaration) -> impl Iterator<Item = &str> {
    repeating(d).map(|(_, ground)| ground)
}

/// The steps that the last one depends on, and itself. The others play no part.
fn needed(steps: &[Step]) -> impl Iterator<Item = &Step> {
    let mut needed: BTreeSet<&str> = steps.last().map(|s| s.id.as_str()).into_iter().collect();
    // Every step comes after those it cites.
    for step in steps.iter().rev() {
        if let Reason::Rule { steps, .. } = &step.reason
            && needed.contains(step.id.as_str())
        {
            needed.extend(steps.iter().map(String::as_str));
        }
    }
    steps.iter().filter(move |s| needed.contains(s.id.as_str()))
}

/// The grounds that the conclusion of a derivation depends on.
fn required(d: &Declaration) -> impl Iterator<Item = &str> {
    let steps: &[Step] = match &d.role {
        Role::Derivation { steps, .. } => steps,
        _ => &[],
    };
    needed(steps).filter_map(|step| match &step.reason {
        Reason::Ground { ground } => Some(ground.as_str()),
        _ => None,
    })
}

fn unique<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut seen = BTreeSet::new();
    names
        .into_iter()
        .filter(|name| seen.insert(*name))
        .collect()
}

impl<'a> Judge<'a, '_> {
    fn is_claim(&self, name: &str) -> bool {
        matches!(self.index[name].role, Role::Claim { .. })
    }

    /// Whether every claim that the move or its evidence cites is judged.
    fn is_ready(&self, m: &'a Move) -> bool {
        let added = m.evidence.iter().flat_map(|e| &e.adds);
        let cited = m.from.iter().chain(added).map(|g| g.name.as_str());
        let steps = m
            .evidence
            .iter()
            .flat_map(|e| repeated(self.index[e.name.as_str()]));
        cited
            .chain(steps)
            .all(|name| !self.is_claim(name) || self.outcomes.contains_key(name))
    }

    /// `files` is how many files come before those of this move.
    fn judge(&mut self, m: &'a Move, files: usize) -> JudgedMove<'a> {
        let evidence: Vec<_> = m
            .evidence
            .iter()
            .enumerate()
            .map(|(i, e)| self.evidence(m, e, files + i + 1))
            .collect();
        let (outcome, settled_by, reason) = self.settle(&evidence);
        let accepted = evidence.iter().find(|e| Some(e.name) == settled_by);
        let mut rests_on = vec![];
        if let Some(Attempt::Accepted { used, .. }) = accepted.map(|e| &e.attempt) {
            for ground in used.iter().map(|u| u.ground) {
                match self.outcomes.get(ground) {
                    Some(earlier) => rests_on.extend(&earlier.rests_on),
                    None => rests_on.push(ground),
                }
            }
        }
        let rests_on = unique(rests_on);
        let cited: BTreeSet<_> = evidence
            .iter()
            .flat_map(|e| e.scope.iter().copied())
            .chain(m.from.iter().map(|g| g.name.as_str()))
            .chain(rests_on.iter().copied())
            .collect();
        let assumed = self.of.assumed.iter().map(String::as_str);
        let not_considered = assumed.filter(|name| !cited.contains(name)).collect();
        let held_up_by = match settled_by {
            Some(_) => vec![],
            None => self.trouble(&evidence),
        };
        // A claim that only waits is not where the trouble starts.
        let only_waits = !held_up_by.is_empty()
            && evidence
                .iter()
                .all(|e| matches!(e.attempt, Attempt::Waiting { .. }));
        let own = (!only_waits).then_some(m.claim.as_str());
        let settled = Settled {
            outcome,
            rests_on: rests_on.clone(),
            trouble: own.into_iter().chain(held_up_by.iter().copied()).collect(),
        };
        self.outcomes.insert(&m.claim, settled);
        JudgedMove {
            claim: &m.claim,
            outcome,
            settled_by,
            reason,
            held_up_by,
            from: &m.from,
            rests_on,
            not_considered,
            open_target: self.open_target(m, &evidence),
            evidence,
        }
    }

    fn open_target(&self, m: &'a Move, evidence: &[Judged<'a>]) -> Option<Obligation<'a>> {
        if evidence.iter().any(|e| e.obligation.is_some()) {
            return None;
        }
        let assumed = m.from.iter().filter(|g| g.standing != Standing::NotAssumed);
        let statement = Statement {
            claim: self.index[m.claim.as_str()],
            rules: &self.of.enabled_rules,
            scope: &unique(assumed.map(|g| g.name.as_str())),
            uncited: &[],
        };
        let file = format!("open-{}.lean", m.claim);
        let lowered = obligation(self.index, &statement, None, file).ok()?;
        Some(lowered.obligation)
    }

    /// The claims at the start of each chain that the evidence waits for.
    fn trouble(&self, evidence: &[Judged<'a>]) -> Vec<&'a str> {
        let open = evidence.iter().flat_map(|e| match &e.attempt {
            Attempt::Waiting { claims } => claims.as_slice(),
            _ => &[],
        });
        unique(open.flat_map(|claim| self.outcomes[claim].trouble.iter().copied()))
    }

    fn is_open(&self, name: &str) -> bool {
        self.is_claim(name) && self.outcomes[name].outcome != Outcome::Verified
    }

    /// What the attempts amount to together. A verified derivation counts for more than a
    /// countermodel, which can only be about fewer grounds: the rules preserve truth.
    fn settle(&self, evidence: &[Judged<'a>]) -> (Outcome, Option<&'a str>, String) {
        let accepted = |role| {
            evidence
                .iter()
                .find(|e| e.role == role && matches!(e.attempt, Attempt::Accepted { .. }))
        };
        if let Some(e) = accepted("derivation") {
            let reason = "The enabled rules lead from the cited grounds to the claim.";
            return (Outcome::Verified, Some(e.name), reason.to_owned());
        }
        if let Some(e) = accepted("countermodel") {
            let reason = "In the countermodel every ground in the scope is true and the claim is \
                          false. No derivation leads from those grounds to the claim.";
            return (Outcome::UnwarrantedInScope, Some(e.name), reason.to_owned());
        }
        let open = |e: &Judged<'a>| match &e.attempt {
            Attempt::Waiting { claims } => claims.clone(),
            _ => vec![],
        };
        let waiting = unique(evidence.iter().flat_map(open));
        let failed = evidence
            .iter()
            .any(|e| matches!(e.attempt, Attempt::BackendError { .. }))
            || waiting
                .iter()
                .any(|claim| self.outcomes[claim].outcome == Outcome::NotJudged);
        let (outcome, reason) = if failed {
            let reason = "Lean could not be run or failed. This says nothing about the move.";
            (Outcome::NotJudged, reason.to_owned())
        } else if !waiting.is_empty() {
            let reason = format!(
                "The evidence relies on what is not verified: {}.",
                waiting.join(", ")
            );
            (Outcome::Unresolved, reason)
        } else if evidence.is_empty() {
            let reason = "Nobody has offered any evidence.";
            (Outcome::Unresolved, reason.to_owned())
        } else if evidence
            .iter()
            .any(|e| matches!(e.attempt, Attempt::TooLarge))
        {
            let reason = "With its definitions expanded, the evidence is too large to check.";
            (Outcome::Unresolved, reason.to_owned())
        } else if evidence.iter().any(|e| e.role == "derivation") {
            let reason = "A step of the derivation does not hold. This does not show that the \
                          claim lacks a warrant.";
            (Outcome::RejectedStep, reason.to_owned())
        } else {
            let reason = "The countermodel does not do what it should. This shows neither a gap \
                          nor a warrant.";
            (Outcome::Unresolved, reason.to_owned())
        };
        (outcome, None, reason)
    }

    fn evidence(&mut self, m: &'a Move, e: &'a super::Evidence, file: usize) -> Judged<'a> {
        let d = self.index[e.name.as_str()];
        let (mut scope, mut not_assumed) = (vec![], vec![]);
        for ground in m.from.iter().chain(&e.adds) {
            match ground.standing {
                Standing::NotAssumed => not_assumed.push(ground.name.as_str()),
                Standing::Assumed | Standing::Claimed => scope.push(ground.name.as_str()),
            }
        }
        let scope = unique(scope);
        let mut judged = Judged {
            name: &e.name,
            role: e.role,
            adds: &e.adds,
            attempt: Attempt::TooLarge,
            not_verified: scope.iter().copied().filter(|g| self.is_open(g)).collect(),
            scope,
            not_assumed: unique(not_assumed),
            restate_target: vec![],
            definitions: vec![],
            obligation: None,
        };
        // A countermodel shows a gap even if every cited claim is granted. A derivation needs them.
        let claims = unique(required(d).filter(|name| judged.not_verified.contains(name)));
        if !claims.is_empty() {
            judged.attempt = Attempt::Waiting { claims };
            return judged;
        }
        let is_assumed = |name: &&str| self.of.assumed.iter().any(|a| a == name);
        let uncited = unique(
            repeated(d)
                .filter(|name| !judged.scope.contains(name))
                .filter(|name| is_assumed(name) || self.is_claim(name)),
        );
        let statement = Statement {
            claim: self.index[m.claim.as_str()],
            rules: &self.of.enabled_rules,
            scope: &judged.scope,
            uncited: &uncited,
        };
        let file = format!("{file}-{}.lean", e.name);
        let Ok(lowered) = obligation(self.index, &statement, Some(d), file) else {
            return judged;
        };
        judged.restate_target = lowered.restate_target.into_iter().collect();
        judged.definitions = lowered.definitions.into_iter().collect();
        let verdict = match e.role {
            "derivation" => "derivable",
            _ => "unwarranted",
        };
        let lean = self.lean.get_or_insert_with(Lean::start);
        let found = match lean {
            Ok(lean) => lean.judge(&lowered.obligation.lean, verdict),
            Err(reason) => Err(reason.clone()),
        };
        judged.attempt = match found {
            Ok(Finding::Accepted(used)) => accepted(d, &used),
            Ok(Finding::Rejected(words)) => match problem(d, &words) {
                Some(problem) => Attempt::Rejected { problem },
                None => Attempt::BackendError {
                    reason: format!("the generated file is faulty: {}", words.join(" ")),
                },
            },
            Err(reason) => Attempt::BackendError { reason },
        };
        judged.obligation = Some(lowered.obligation);
        judged
    }
}

/// Describes an accepted derivation: how it uses the grounds that the checker says it rests on.
fn accepted<'a>(d: &'a Declaration, grounds: &[String]) -> Attempt<'a> {
    let Role::Derivation { steps, .. } = &d.role else {
        return Attempt::Accepted {
            used: vec![],
            rules: vec![],
        };
    };
    let steps: Vec<&Step> = needed(steps).collect();
    let used = unique(repeated(d))
        .into_iter()
        .filter(|name| grounds.iter().any(|g| g == name))
        .map(|name| {
            let ids = |wanted: &dyn Fn(&Reason) -> bool| {
                let found = steps.iter().filter(|s| wanted(&s.reason));
                found.map(|s| s.id.as_str()).collect::<Vec<_>>()
            };
            let cited_by = ids(&|r| matches!(r, Reason::Ground { ground } if ground == name));
            let consumed_by = ids(&|r| match r {
                Reason::Rule { steps, .. } => steps.iter().any(|s| cited_by.contains(&s.as_str())),
                _ => false,
            });
            Used {
                ground: name,
                cited_by,
                consumed_by,
            }
        })
        .collect();
    let applied = |name: &str| {
        steps
            .iter()
            .any(|s| matches!(&s.reason, Reason::Rule { rule, .. } if rule == name))
    };
    let rules = super::CLASSICAL.rules.iter().map(|r| r.name);
    Attempt::Accepted {
        used,
        rules: rules.filter(|name| applied(name)).collect(),
    }
}

/// Explains a problem that the checker found (`Problem.words` in `Check.lean`). `None` means that
/// the fault is in the generated file, because `resolve` has excluded it from the evidence.
fn problem(d: &Declaration, words: &[String]) -> Option<Problem> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut difference = (None, None);
    let mut differ = |expected: &str, actual: &str| {
        difference = (Some(expected.to_owned()), Some(actual.to_owned()));
    };
    let mut at = None;
    let message = match words[1..] {
        [] => match words[0] {
            "no_steps" => "the derivation has no steps".to_owned(),
            "target_true" => "the claim is true in this model".to_owned(),
            _ => return None,
        },
        [name] => match words[0] {
            "unknown_ground" => {
                at = repeating(d).find(|(_, g)| *g == name).map(|(step, _)| step);
                format!("{name} is not available, because the entry module does not assume it")
            }
            "supposition_not_discharged" => {
                at = Some(name);
                format!("the conclusion still rests on the supposition {name}")
            }
            "empty_type" => format!("the model has no thing of the type {name}"),
            "no_denotation" => format!("the model does not say which thing {name} is"),
            "duplicate_id" => format!("{name} is given twice"),
            "ground_false" => format!("{name} is false in this model"),
            _ => return None,
        },
        [step, cited] => {
            at = Some(step);
            match words[0] {
                "rule_not_enabled" => format!("the entry module does not enable {cited}"),
                "ground_not_cited" => {
                    format!("neither the claim nor this evidence cites {cited}")
                }
                "not_a_supposition" => format!("{cited} is not a supposition"),
                _ => return None,
            }
        }
        [step, first, second] => {
            at = Some(step);
            match words[0] {
                "wrong_type" => {
                    differ(first, second);
                    "the rule is applied to a thing of the wrong type".to_owned()
                }
                "mismatch" => {
                    differ(first, second);
                    "the formulas do not fit together as the reason requires".to_owned()
                }
                "wrong_conclusion" => {
                    differ(first, second);
                    "the last step does not conclude the claim".to_owned()
                }
                "witness_not_fresh" => format!(
                    "{first} has to stand for an unknown thing, but {second} says something of it"
                ),
                _ => return None,
            }
        }
        [step, cited, expected, actual] if words[0] == "wrong_form" => {
            at = Some(step);
            differ(&format!("a formula with `{expected}`"), actual);
            format!("{cited} does not have the form that the rule needs")
        }
        _ => return None,
    };
    let mut location = d.location.clone();
    if let (Some(id), Role::Derivation { steps, .. }) = (at, &d.role)
        && let Some(step) = steps.iter().find(|s| s.id == id)
    {
        location.span = step.span;
    }
    Some(Problem {
        code: words[0].to_owned(),
        message,
        step: at.map(str::to_owned),
        expected: difference.0,
        actual: difference.1,
        location,
    })
}
