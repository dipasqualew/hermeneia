//! The report for people. It says nothing that the JSON does not.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::super::{Binder, Formula, Role, Term};
use super::{
    Attempt, Declaration, Index, Judged, JudgedMove, Outcome, Problem, Reason, Verification, stated,
};

/// A formula in the syntax of `.hn`, with brackets around every compound part.
pub(crate) fn formula(f: &Formula) -> String {
    let part = |f: &Formula| match f {
        Formula::Holds { .. } | Formula::Not(_) => formula(f),
        _ => format!("({})", formula(f)),
    };
    let quantified = |word, b: &Binder| {
        let v = &b.variable;
        format!("{word} {}: {}, {}", v.name, v.kind, formula(&b.body))
    };
    match f {
        Formula::Holds { predicate, args } => {
            let args: Vec<_> = args.iter().map(term).collect();
            format!("{predicate}({})", args.join(", "))
        }
        Formula::And(a, b) => format!("{} and {}", part(a), part(b)),
        Formula::Implies { condition, result } => {
            format!("{} implies {}", part(condition), part(result))
        }
        Formula::Not(a) => format!("not {}", part(a)),
        Formula::Every(b) => quantified("every", b),
        Formula::Some(b) => quantified("some", b),
    }
}

pub(crate) fn term(t: &Term) -> &str {
    let (Term::Variable(name) | Term::Witness(name) | Term::Subject(name)) = t;
    name
}

/// The name of a declaration, with the types of its parameters or of the subject.
pub(crate) fn signature(d: &Declaration) -> String {
    match &d.role {
        Role::Subject { kind } => format!("{}: {kind}", d.name),
        Role::Primitive { parameters } | Role::Definition { parameters, .. } => {
            let types = parameters.iter().map(|p| format!("{}: {}", p.name, p.kind));
            format!("{}({})", d.name, types.collect::<Vec<_>>().join(", "))
        }
        _ => d.name.clone(),
    }
}

/// The last part of each full name that no other declaration shares.
pub(crate) struct Names<'a>(BTreeMap<&'a str, &'a str>);

impl<'a> Names<'a> {
    pub(crate) fn new(all: impl Iterator<Item = &'a str> + Clone) -> Self {
        let local = |name: &'a str| name.rsplit('.').next().unwrap_or(name);
        let mut count: BTreeMap<&str, usize> = BTreeMap::new();
        for name in all.clone() {
            *count.entry(local(name)).or_default() += 1;
        }
        let names = all.map(|name| (name, local(name)));
        Self(names.filter(|(_, short)| count[*short] == 1).collect())
    }

    /// Shortens every full name in the text.
    pub(crate) fn short(&self, text: &str) -> String {
        let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
        let mut out = String::new();
        let mut rest = text;
        while let Some(start) = rest.find(is_name) {
            out.push_str(&rest[..start]);
            rest = &rest[start..];
            let end = rest.find(|c| !is_name(c)).unwrap_or(rest.len());
            // A full stop can also end a sentence.
            let name = rest[..end].trim_end_matches('.');
            out.push_str(self.0.get(name).unwrap_or(&name));
            rest = &rest[name.len().max(1)..];
            if name.is_empty() {
                out.push('.');
            }
        }
        out + rest
    }

    fn list(&self, names: &[impl AsRef<str>]) -> String {
        let names: Vec<_> = names.iter().map(|n| self.short(n.as_ref())).collect();
        if names.is_empty() {
            "none".to_owned()
        } else {
            names.join(", ")
        }
    }
}

struct Page<'a> {
    names: Names<'a>,
    moves: &'a [JudgedMove<'a>],
    index: Index<'a>,
    text: String,
}

pub(super) fn report(v: &Verification) -> String {
    let declarations = v.modules.iter().flat_map(|m| &m.declarations);
    let index: Index = declarations.map(|d| (d.name.as_str(), d)).collect();
    let mut page = Page {
        names: Names::new(index.keys().copied()),
        index,
        moves: &v.moves,
        text: String::new(),
    };
    page.line(
        0,
        &format!("{}, checked by Lean under `{}`", v.entry, v.hermeneutic),
    );
    page.line(0, "");
    page.line(
        0,
        &format!("Rules enabled   {}", page.names.list(v.enabled_rules)),
    );
    page.line(
        0,
        &format!("Assumed         {}", page.names.list(v.assumed)),
    );
    page.line(0, &format!("Toolchain       {}", v.lean));
    if let Some(reason) = v.backend_error() {
        page.line(0, "");
        page.line(0, &format!("LEAN FAILED. {reason}"));
    }
    for m in &v.moves {
        page.judged_move(m);
    }
    page.vocabulary(v);
    page.text
}

impl Page<'_> {
    fn line(&mut self, indent: usize, text: &str) {
        // A failure of Lean can have several lines.
        for line in text.split('\n') {
            let line = format!("{:indent$}{line}", "", indent = 2 * indent);
            let _ = writeln!(self.text, "{}", line.trim_end());
        }
    }

    /// A line in which full names are shortened.
    fn say(&mut self, indent: usize, text: &str) {
        let text = self.names.short(text);
        self.line(indent, &text);
    }

    /// Where a declaration is, what it quotes and what its author says of it.
    fn origin(&mut self, indent: usize, d: &Declaration) {
        for s in &d.sources {
            let quotation = format!("“{}”", s.words);
            let edition = self.names.short(&s.edition);
            let place = format!("{edition} {}, {}..{}", s.locator, s.start, s.end);
            self.line(indent, &format!("{quotation} ({place})"));
        }
        if let Some(note) = &d.note {
            self.line(indent, &format!("Note: {note}"));
        }
        let at = &d.location;
        self.line(indent, &format!("At {}:{}", at.module, at.span.line));
    }

    fn judged_move(&mut self, m: &JudgedMove) {
        let claim = self.index[m.claim];
        let outcome = outcome(m.outcome);
        self.line(0, "");
        self.say(0, &format!("Claim {}: {outcome}", m.claim));
        self.say(1, &formula(stated(claim)));
        self.origin(1, claim);
        self.line(0, "");
        self.say(1, &m.reason);
        for name in &m.held_up_by {
            self.trouble(name);
        }
        if !m.rests_on.is_empty() {
            let grounds = self.names.list(&m.rests_on);
            self.line(1, &format!("In the end it rests on: {grounds}"));
        }
        if !m.not_considered.is_empty() {
            let grounds = self.names.list(&m.not_considered);
            self.line(1, &format!("Assumed, but not considered here: {grounds}"));
        }
        if m.evidence.is_empty() {
            self.line(
                1,
                &format!("The text gives: {}", self.names.list(&names(m.from))),
            );
        }
        if let Some(target) = &m.open_target {
            self.line(1, &format!("Lean target, not proved: {}", target.file));
        }
        for e in &m.evidence {
            self.evidence(e);
        }
    }

    /// Names the claim that holds another up, and the first thing wrong with each attempt at it.
    fn trouble(&mut self, name: &str) {
        let Some(m) = self.moves.iter().find(|m| m.claim == name) else {
            return;
        };
        let at = &self.index[name].location;
        let outcome = outcome(m.outcome);
        let line = format!("{}:{}", at.module, at.span.line);
        let heading = self
            .names
            .short(&format!("The trouble starts at {name}: {outcome}"));
        self.line(1, &format!("{heading} (at {line})"));
        for e in &m.evidence {
            if let Attempt::Rejected { problem } = &e.attempt {
                self.problem(2, problem);
            }
        }
    }

    fn problem(&mut self, indent: usize, problem: &Problem) {
        let at = &problem.location;
        let place = format!("{}:{}", at.module, at.span.line);
        let step = problem.step.as_ref().map(|s| format!(" step {s}"));
        let step = step.unwrap_or_default();
        self.say(
            indent,
            &format!("Problem at {place}{step}: {}", problem.message),
        );
        for (label, text) in [
            ("Expected", &problem.expected),
            ("Found   ", &problem.actual),
        ] {
            if let Some(text) = text {
                self.say(indent + 1, &format!("{label} {text}"));
            }
        }
    }

    fn evidence(&mut self, e: &Judged) {
        let d = self.index[e.name];
        let result = match &e.attempt {
            Attempt::Accepted { .. } => "accepted",
            Attempt::Rejected { .. } => "rejected",
            Attempt::Waiting { .. } => "not checked, because it relies on open claims",
            Attempt::TooLarge => "not checked, because it is too large",
            Attempt::BackendError { .. } => "not checked, because Lean failed",
        };
        self.line(0, "");
        self.say(1, &format!("{} {}: {result}", capital(e.role), e.name));
        self.origin(2, d);
        if let Attempt::Rejected { problem } = &e.attempt {
            self.problem(2, problem);
        }
        self.scope(e);
        self.content(d);
        if let Attempt::Accepted { rules, .. } = &e.attempt
            && !rules.is_empty()
        {
            self.line(2, &format!("Rules used: {}", rules.join(", ")));
        }
        if !e.definitions.is_empty() {
            let definitions = self.names.list(&e.definitions);
            self.line(2, &format!("Definitions expanded: {definitions}"));
        }
        if let Some(obligation) = &e.obligation {
            self.line(2, &format!("Lean file: {}", obligation.file));
        }
    }

    /// The grounds, with what the evidence does with each.
    fn scope(&mut self, e: &Judged) {
        self.line(2, "Scope, the grounds it is judged on:");
        if e.scope.is_empty() {
            self.line(3, "none");
        }
        let added = names(e.adds);
        for name in &e.scope {
            let d = self.index[name];
            let role = match &d.role {
                Role::Premise { .. } => "premise",
                Role::Commitment { .. } => "commitment",
                _ if e.not_verified.contains(name) => "earlier claim, not verified",
                _ => "earlier claim",
            };
            let by = if added.contains(name) {
                ", added by this evidence"
            } else {
                ""
            };
            self.say(3, &format!("{name} ({role}{by})"));
            self.say(4, &formula(stated(d)));
            self.origin(4, d);
            if e.restate_target.contains(name) {
                self.line(4, "This says the same as the claim.");
            }
            let Attempt::Accepted { used, .. } = &e.attempt else {
                continue;
            };
            if e.role == "countermodel" {
                let granted = if e.not_verified.contains(name) {
                    "True in the model, so it is granted here although it is not verified."
                } else {
                    "True in the model."
                };
                self.line(4, granted);
            } else if let Some(u) = used.iter().find(|u| u.ground == *name) {
                let mut text = format!("Cited by {}", steps(&u.cited_by));
                if !u.consumed_by.is_empty() {
                    let _ = write!(text, ", consumed by {}", steps(&u.consumed_by));
                }
                self.line(4, &format!("{text}."));
            } else {
                self.line(4, "Not used.");
            }
        }
        if !e.not_assumed.is_empty() {
            let missing = self.names.list(&e.not_assumed);
            self.line(
                2,
                &format!("Cited, but not assumed by the entry: {missing}"),
            );
        }
    }

    /// The steps or the model, as written.
    fn content(&mut self, d: &Declaration) {
        match &d.role {
            Role::Derivation { steps, .. } => {
                self.line(2, "Steps:");
                for step in steps {
                    let reason = match &step.reason {
                        Reason::Ground { ground } => format!("ground {ground}"),
                        Reason::Suppose => "suppose".to_owned(),
                        Reason::Rule {
                            rule,
                            steps,
                            subject,
                        } => {
                            let subject = subject.as_ref().map(|t| format!(" with {}", term(t)));
                            let subject = subject.unwrap_or_default();
                            format!("{rule} {}{subject}", steps.join(", "))
                        }
                    };
                    let line = format!("{}: {} by {reason}", step.id, formula(&step.concludes));
                    self.say(3, &line);
                }
            }
            Role::Countermodel {
                things,
                denotations,
                facts,
                ..
            } => {
                self.line(2, "Model:");
                for thing in things {
                    self.say(3, &format!("{} is a {}", thing.name, thing.kind));
                }
                for d in denotations {
                    self.say(3, &format!("{} is {}", d.subject, d.thing));
                }
                for fact in facts {
                    let things = fact.things.join(", ");
                    self.say(3, &format!("{}({things}) is true", fact.predicate));
                }
                self.line(3, "Nothing else is true");
            }
            _ => (),
        }
    }

    /// What the words used in the claims mean.
    fn vocabulary(&mut self, v: &Verification) {
        self.line(0, "");
        self.line(0, "Vocabulary");
        for d in v.modules.iter().flat_map(|m| &m.declarations) {
            let heading = match &d.role {
                Role::Type => "type",
                Role::Subject { .. } => "subject",
                Role::Primitive { .. } => "primitive",
                Role::Definition { .. } => "define",
                _ => continue,
            };
            let mut heading = format!("{heading} {}", signature(d));
            if let Role::Definition { formula: f, .. } = &d.role {
                let _ = write!(heading, " := {}", formula(f));
            }
            self.say(1, &heading);
            self.origin(2, d);
        }
    }
}

fn outcome(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Verified => "VERIFIED",
        Outcome::UnwarrantedInScope => "UNWARRANTED IN SCOPE (a hermeneutical leap)",
        Outcome::RejectedStep => "REJECTED STEP",
        Outcome::Unresolved => "UNRESOLVED",
        Outcome::NotJudged => "NOT JUDGED",
    }
}

fn names(grounds: &[super::Ground]) -> Vec<&str> {
    let names: BTreeSet<_> = grounds.iter().map(|g| g.name.as_str()).collect();
    names.into_iter().collect()
}

fn steps(ids: &[&str]) -> String {
    let word = if ids.len() == 1 { "step" } else { "steps" };
    format!("{word} {}", ids.join(", "))
}

fn capital(word: &str) -> String {
    let (first, rest) = word.split_at(1);
    first.to_uppercase() + rest
}
