//! The parts of the page for a report from `verify`. It repeats what Lean found and judges nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::claims::{Side, joined};
use super::graph::{Edge, Node, draw};
use super::html::{code, escape, field, item, list, names, place, quotation};
use super::verified::{
    Attempt, Declaration, Evidence, Module, Move, Obligation, Problem, Quotation, Role, Standing,
    Verification,
};
use crate::modules::typed::verify::{Names, Outcome, formula, term};
use crate::modules::typed::{CLASSICAL, Denotation, Fact, Formula, Reason, Step, Variable};

/// What these pages need beyond the style of every page.
pub(super) const STYLE: &str = "\
h4 { margin-top: 2rem; }
p.formula { font-size: 1.1rem; }
.quote { margin: .5rem 0; }
.quote blockquote { margin: 0; }
.ground, .thing { border: 1px solid; border-radius: 5px; padding: .5rem .75rem; margin: .5rem 0; }
.premise { --ink: light-dark(#1d5fa8, #84b8f0); }
.commitment { --ink: light-dark(#9a5200, #f0b060); }
.earlier { --ink: light-dark(#6a3fa0, #c4a4f0); }
.supposition { --ink: light-dark(#4a6a50, #a0c8a8); }
.problem { --ink: light-dark(#b3182a, #ff8f98); }
.ground { border: 2px solid var(--ink); }
.ground.commitment { border-style: dashed; }
.ground.earlier { border-style: double; border-width: 4px; }
p.problem { border-left: 4px solid var(--ink); padding-left: .75rem; }
.things { display: flex; flex-wrap: wrap; gap: 0 1rem; }
.false { opacity: .75; }
.wide { overflow-x: auto; }
figure { margin: 1rem 0; }
pre { white-space: pre-wrap; overflow-wrap: anywhere; }
table { border-collapse: collapse; }
th, td { text-align: left; vertical-align: top; padding: .2rem .75rem .2rem 0; border-bottom: 1px solid; }
svg text { font: 12px ui-monospace, Menlo, Consolas, monospace; fill: CanvasText; }
svg .kind { font-size: 11px; font-style: italic; fill: var(--ink, CanvasText); }
svg .name { font-weight: bold; }
svg rect { fill: Canvas; stroke: var(--ink, GrayText); stroke-width: 1.5; }
svg .commitment rect { stroke-dasharray: 7 4; stroke-width: 2; }
svg .supposition rect { stroke-dasharray: 2 3; }
svg .earlier rect, svg .problem rect { stroke-width: 3.5; }
svg .target rect { stroke: CanvasText; stroke-width: 2.5; }
svg .edge path { fill: none; stroke: GrayText; stroke-width: 1.5; }
svg .edge path.head { fill: GrayText; stroke: none; }
svg .drops path:first-child { stroke-dasharray: 5 4; }
svg .open path:first-child { stroke-dasharray: 1 5; }
";

/// Above this many steps, a drawing explains less than the list.
const DRAWN_STEPS: usize = 100;

pub(super) struct Page<'a> {
    pub(super) report: &'a Verification,
    pub(super) names: Names<'a>,
    pub(super) index: BTreeMap<&'a str, &'a Declaration>,
    /// Where the page describes each declaration.
    anchors: BTreeMap<&'a str, String>,
    /// The rules that are enabled or applied. The page describes them if it has only this report.
    rules: Vec<&'a str>,
    /// What waits for each claim, as HTML.
    waiting: BTreeMap<&'a str, Vec<String>>,
    /// `None` when the page has only this report.
    side: Option<Side>,
    /// The folder of the generated files, as a link from the page.
    lean: Option<String>,
    /// HTML to start the description of a claim with, by the claim's name.
    pub(super) notes: BTreeMap<&'a str, String>,
}

/// A piece of evidence with its number, which its anchors contain.
pub(super) struct Offered<'a> {
    n: usize,
    /// Starts every anchor.
    prefix: &'static str,
    pub(super) claim: &'a Declaration,
    pub(super) evidence: &'a Evidence,
    pub(super) declaration: &'a Declaration,
}

/// What the page says about the whole report, and its results.
/// `lean` is where the generated files are, as a link from the page, if they were saved.
pub(super) fn parts(v: &Verification, lean: Option<&str>) -> (String, String) {
    let mut page = Page::new(v, None);
    page.lean = lean.map(str::to_owned);
    (page.about(), page.overview() + &page.results())
}

fn declared(v: &Verification, wanted: fn(&Role) -> bool) -> Vec<&Declaration> {
    v.declarations().filter(|d| wanted(&d.role)).collect()
}

pub(super) fn grounds(v: &Verification) -> Vec<&Declaration> {
    declared(v, |r| {
        matches!(r, Role::Premise { .. } | Role::Commitment { .. })
    })
}

/// Those enabled, then any others that a derivation tries.
fn rules(v: &Verification) -> Vec<&str> {
    let mut rules: Vec<&str> = v.enabled_rules.iter().map(String::as_str).collect();
    for d in v.declarations() {
        let Role::Derivation { steps, .. } = &d.role else {
            continue;
        };
        for step in steps {
            if let Reason::Rule { rule, .. } = &step.reason
                && !rules.contains(&rule.as_str())
            {
                rules.push(rule);
            }
        }
    }
    rules
}

fn words(v: &Verification) -> Vec<&Declaration> {
    declared(v, |r| {
        matches!(
            r,
            Role::Type | Role::Subject { .. } | Role::Primitive { .. } | Role::Definition { .. }
        )
    })
}

fn editions(v: &Verification) -> Vec<&Declaration> {
    declared(v, |r| matches!(r, Role::Edition { .. }))
}

pub(super) fn outcome_name(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Verified => "verified",
        Outcome::UnwarrantedInScope => "unwarranted_in_scope",
        Outcome::RejectedStep => "rejected_step",
        Outcome::Unresolved => "unresolved",
        Outcome::NotJudged => "not_judged",
    }
}

/// The outcome, and what it means. Only one of them is a leap.
pub(super) fn outcome(outcome: Outcome) -> String {
    let meaning = match outcome {
        Outcome::Verified => "A derivation leads from its scope to the claim.",
        Outcome::UnwarrantedInScope => {
            "A hermeneutical leap, relative to the grounds in the scope."
        }
        Outcome::RejectedStep => "The derivation offered does not hold. Another one still might.",
        Outcome::Unresolved => "Nothing settles the claim.",
        Outcome::NotJudged => "No verdict, because Lean did not give one.",
    };
    format!("{}. {meaning}", code(outcome_name(outcome)))
}

fn modules(title: &str, modules: &[Module]) -> String {
    let mut rows = String::new();
    for module in modules {
        let imports: Vec<_> = module.imports.iter().map(|i| i.name.clone()).collect();
        let _ = writeln!(
            rows,
            "<li>{}. Imports: {}</li>",
            code(&module.name),
            names(&imports)
        );
    }
    format!("<h2>{title}</h2>\n<ul>\n{rows}</ul>\n")
}

pub(super) fn role(d: &Declaration) -> (&'static str, &'static str) {
    match d.role {
        Role::Premise { .. } => ("premise", "premise of the text"),
        Role::Commitment { .. } => ("commitment", "commitment, added by the editor"),
        Role::Claim { .. } => ("earlier", "earlier claim"),
        Role::Type => ("", "type"),
        Role::Subject { .. } => ("", "subject"),
        Role::Primitive { .. } => ("", "primitive"),
        Role::Definition { .. } => ("", "definition"),
        Role::Edition { .. } => ("", "edition"),
        Role::Derivation { .. } => ("", "derivation"),
        Role::Countermodel { .. } => ("", "countermodel"),
    }
}

/// The kind of evidence, as a heading.
pub(super) fn evidence_kind(d: &Declaration) -> &'static str {
    match d.role {
        Role::Countermodel { .. } => "Countermodel",
        _ => "Derivation",
    }
}

/// How the evidence fared, and what that means.
pub(super) fn attempt(attempt: Attempt) -> String {
    let meaning = match attempt {
        Attempt::Accepted => "Lean accepted it.",
        Attempt::Rejected => "Lean found a problem in it. This settles nothing by itself.",
        Attempt::Waiting => "It was not checked, because it relies on claims that are open.",
        Attempt::TooLarge => "It was not checked, because it is too large.",
        Attempt::BackendError => "Lean could not be run or failed, so there is no verdict.",
    };
    format!("{}. {meaning}", code(attempt_name(attempt)))
}

pub(super) fn attempt_name(attempt: Attempt) -> &'static str {
    match attempt {
        Attempt::Accepted => "accepted",
        Attempt::Rejected => "rejected",
        Attempt::Waiting => "waiting",
        Attempt::TooLarge => "too_large",
        Attempt::BackendError => "backend_error",
    }
}

impl<'a> Page<'a> {
    pub(super) fn new(v: &'a Verification, side: Option<Side>) -> Self {
        let mut page = Self {
            report: v,
            names: Names::new(v.declarations().map(|d| d.name.as_str())),
            index: v.declarations().map(|d| (d.name.as_str(), d)).collect(),
            anchors: BTreeMap::new(),
            rules: rules(v),
            waiting: BTreeMap::new(),
            side,
            lean: None,
            notes: BTreeMap::new(),
        };
        let kinds = [
            ("ground", grounds(v)),
            ("word", words(v)),
            ("edition", editions(v)),
        ];
        for (kind, all) in kinds {
            page.anchor(kind, all.iter().map(|d| d.name.as_str()));
        }
        page.anchor("claim", v.moves.iter().map(|m| m.claim.as_str()));
        let evidence = v.moves.iter().flat_map(|m| &m.evidence);
        page.anchor("evidence", evidence.map(|e| e.name.as_str()));
        for m in &v.moves {
            for e in &m.evidence {
                for claim in &e.waits_for {
                    let row = format!(
                        "{} of {} (claim {})",
                        page.link(&e.name),
                        page.link(&m.claim),
                        code(outcome_name(m.outcome))
                    );
                    page.waiting.entry(claim).or_default().push(row);
                }
            }
        }
        page
    }

    fn anchor(&mut self, kind: &str, names: impl Iterator<Item = &'a str>) {
        for (n, name) in names.enumerate() {
            let anchor = format!("{}{kind}-{}", self.prefix(), n + 1);
            self.anchors.insert(name, anchor);
        }
    }

    fn prefix(&self) -> &'static str {
        self.side.map_or("", |side| side.anchor)
    }

    pub(super) fn rule_names(&self) -> &[&'a str] {
        &self.rules
    }

    /// A rule, which leads to the other places that apply it.
    pub(super) fn rule(&self, rule: &str) -> String {
        let n = self.rules.iter().position(|r| *r == rule);
        match (self.side, n) {
            (None, Some(n)) => format!("<a href=\"#rule-{}\">{}</a>", n + 1, code(rule)),
            _ => code(rule),
        }
    }

    fn title(&self, title: &str) -> String {
        match self.side {
            Some(side) => format!("{} · {title}", side.name),
            None => title.to_owned(),
        }
    }

    pub(super) fn results(&self) -> String {
        let v = self.report;
        let kind = |kind: &str| format!("{}{kind}", self.prefix());
        let mut results = list(
            &self.title("Claims"),
            &kind("claim"),
            "The report has no claims.",
            v.moves
                .iter()
                .map(|m| (escape(&m.claim), outcome(m.outcome))),
        );
        for (n, m) in v.moves.iter().enumerate() {
            let title = self.title(&format!("Claim {}", escape(&m.claim)));
            results += &item(&kind("claim"), n, &title, &self.judged_move(m));
        }
        for (title, name, all) in [
            ("Premises and commitments", "ground", grounds(v)),
            ("Vocabulary", "word", words(v)),
            ("Editions", "edition", editions(v)),
        ] {
            let rows = all.iter().map(|d| (escape(&d.name), self.summary(d)));
            results += &list(&self.title(title), &kind(name), "None.", rows);
            for (n, d) in all.iter().enumerate() {
                let title = self.title(&escape(&d.name));
                results += &item(&kind(name), n, &title, &self.described(d));
            }
        }
        results + &modules(&self.title("Modules"), &v.modules)
    }

    pub(super) fn about(&self) -> String {
        let v = self.report;
        let mut about = field("Checker", &format!("Lean, {}", code(&v.lean)))
            + &field("Calculus", &code(&v.hermeneutic))
            + &field("Enabled rules", &names(&v.enabled_rules))
            + &field("Entry module", &code(&v.entry))
            + &field("Assumed grounds", &self.links(&v.assumed))
            + &field(
                "Scope",
                "Each piece of evidence is judged on the grounds that it and its claim cite and \
                 the entry module assumes.",
            );
        let mut evidence = v.moves.iter().flat_map(|m| &m.evidence);
        if let Some(reason) = evidence.find_map(|e| e.reason.as_ref()) {
            about += &field("Failure of Lean", &format!("<pre>{}</pre>", escape(reason)));
        }
        about
    }

    /// A formula with short names.
    pub(super) fn formula(&self, f: &Formula) -> String {
        code(&self.names.short(&formula(f)))
    }

    /// `words`, which lead to the description of a declared name.
    pub(super) fn linked(&self, name: &str, words: &str) -> String {
        match self.anchors.get(name) {
            Some(anchor) => format!("<a href=\"#{anchor}\">{words}</a>"),
            None => words.to_owned(),
        }
    }

    /// A declared name, which leads to its description.
    pub(super) fn link(&self, name: &str) -> String {
        self.linked(name, &code(&self.names.short(name)))
    }

    pub(super) fn links(&self, names: &[String]) -> String {
        joined(names.iter().map(|name| self.link(name)))
    }

    pub(super) fn quoted(&self, q: &Quotation) -> String {
        format!(
            "<div class=\"quote\">{}{} {}, characters {} up to, but not including, {}</div>\n",
            quotation(&q.words),
            self.link(&q.edition),
            escape(&q.locator),
            q.start,
            q.end
        )
    }

    /// What a declaration quotes, what its author says of it, and where it is.
    fn origin(&self, d: &Declaration) -> String {
        let mut origin: String = d.sources.iter().map(|q| self.quoted(q)).collect();
        origin += "<dl>\n";
        if let Some(note) = &d.note {
            origin += &field("Note", &escape(note));
        }
        if !d.only_under.is_empty() {
            origin += &field("Only under", &names(&d.only_under));
        }
        let at = &d.location;
        origin + &field("Declared at", &place(Some(&at.module), at.span)) + "</dl>\n"
    }

    fn parameters(&self, d: &Declaration, parameters: &[Variable]) -> String {
        let types = parameters.iter().map(|p| format!("{}: {}", p.name, p.kind));
        let types: Vec<_> = types.collect();
        self.names
            .short(&format!("{}({})", d.name, types.join(", ")))
    }

    /// One line about a declaration that is not evidence.
    pub(super) fn summary(&self, d: &Declaration) -> String {
        let detail = match &d.role {
            Role::Subject { kind } => code(&self.names.short(kind)),
            Role::Primitive { parameters } => code(&self.parameters(d, parameters)),
            Role::Definition {
                parameters,
                formula: f,
            } => code(&format!(
                "{} := {}",
                self.parameters(d, parameters),
                self.names.short(&formula(f))
            )),
            Role::Edition { work, .. } => work.as_deref().map_or_default(escape),
            _ => d.stated().map_or_default(|f| self.formula(f)),
        };
        let role = role(d).1;
        if detail.is_empty() {
            role.to_owned()
        } else {
            format!("{role}: {detail}")
        }
    }

    fn described(&self, d: &Declaration) -> String {
        let mut body = format!("<p>{}</p>\n", self.summary(d));
        if let Role::Edition {
            translator,
            url,
            passage,
            ..
        } = &d.role
        {
            body += "<dl>\n";
            for (name, value) in [
                ("Translator", translator),
                ("Address", url),
                ("Passage file", passage),
            ] {
                if let Some(value) = value {
                    body += &field(name, &escape(value));
                }
            }
            body += "</dl>\n";
        }
        let dependents = self.dependents_field(&d.name) + &self.uses_field(&d.name);
        if !dependents.is_empty() {
            let _ = write!(body, "<dl>\n{dependents}</dl>\n");
        }
        body + &self.origin(d)
    }

    /// A claim where the trouble starts, with the first problem in each piece of its evidence.
    fn trouble(&self, name: &str) -> String {
        let mut shown = self.link(name);
        let found = self.report.moves.iter().find(|m| m.claim == name);
        for e in found.iter().flat_map(|m| &m.evidence) {
            if let Some(problem) = &e.problem {
                let step = problem.step.as_ref();
                let step = step.map_or_else(String::new, |id| format!("step {}, ", code(id)));
                let at = &problem.location;
                let _ = write!(
                    shown,
                    " ({} has a problem: {step}{})",
                    self.link(&e.name),
                    place(Some(&at.module), at.span)
                );
            }
        }
        shown
    }

    /// The evidence for a move of this report. It is numbered across all moves.
    pub(super) fn evidence(&self, m: &'a Move) -> Vec<Offered<'a>> {
        let earlier = self.report.moves.iter().take_while(|e| e.claim != m.claim);
        let before: usize = earlier.map(|m| m.evidence.len()).sum();
        let evidence = m.evidence.iter().enumerate();
        evidence
            .map(|(i, evidence)| Offered {
                n: before + i + 1,
                prefix: self.prefix(),
                claim: self.index[m.claim.as_str()],
                evidence,
                declaration: self.index[evidence.name.as_str()],
            })
            .collect()
    }

    fn judged_move(&self, m: &'a Move) -> String {
        let claim = self.index[m.claim.as_str()];
        let mut body = self
            .notes
            .get(m.claim.as_str())
            .cloned()
            .unwrap_or_default();
        if let Some(f) = claim.stated() {
            let _ = writeln!(body, "<p class=\"formula\">{}</p>", self.formula(f));
        }
        body += &self.origin(claim);
        body += "<h4>Verdict</h4>\n<dl>\n";
        body += &field("Outcome", &outcome(m.outcome));
        body += &field("Reason", &escape(&m.reason));
        if let Some(name) = &m.settled_by {
            body += &field("Settled by", &self.link(name));
        }
        if !m.held_up_by.is_empty() {
            let starts = m.held_up_by.iter().map(|name| self.trouble(name));
            body += &field("The trouble starts at", &joined(starts));
        }
        if let Some(waiting) = self.waiting.get(m.claim.as_str()) {
            body += &field(
                "Evidence that waits for this claim",
                &joined(waiting.clone()),
            );
        }
        body += &self.dependents_field(&m.claim);
        if !m.rests_on.is_empty() {
            body += &field("In the end it rests on", &self.links(&m.rests_on));
        }
        let from = m.from.iter().map(|ground| {
            let standing = match ground.standing {
                Standing::Assumed => "assumed",
                Standing::NotAssumed => "not assumed by the entry module",
                Standing::Claimed => "an earlier claim",
            };
            format!("{} ({standing})", self.link(&ground.name))
        });
        body += &field("Grounds that the claim cites", &joined(from));
        if !m.not_considered.is_empty() {
            body += &field(
                "Assumed, but not considered here",
                &self.links(&m.not_considered),
            );
        }
        body += "</dl>\n";
        if m.evidence.is_empty() {
            body += "<h4>Evidence</h4>\n<p>None is offered.</p>\n";
        }
        if let Some(target) = &m.open_target {
            let _ = writeln!(
                body,
                "<p>{} states this claim in Lean and proves nothing. \
                 <code>verify --obligations</code> saves it.</p>",
                self.file(&target.file)
            );
        }
        for offered in self.evidence(m) {
            body += &self.offered(&offered);
        }
        body
    }

    fn offered(&self, o: &Offered) -> String {
        let (e, d) = (o.evidence, o.declaration);
        let mut body = format!(
            "<div id=\"{}evidence-{}\">\n<h4>{} {}</h4>\n<dl>\n",
            o.prefix,
            o.n,
            evidence_kind(d),
            escape(&e.name)
        );
        body += &field("Argues for", &self.link(&o.claim.name));
        body += &field("Result", &attempt(e.attempt));
        if !e.waits_for.is_empty() {
            body += &field("Open claims", &self.links(&e.waits_for));
        }
        if let Some(reason) = &e.reason {
            body += &field("Failure of Lean", &format!("<pre>{}</pre>", escape(reason)));
        }
        body += "</dl>\n";
        if let Some(problem) = &e.problem {
            body += &self.problem(o, problem);
        }
        body += &self.origin(d);
        body += &self.scope(o);
        body += &match &d.role {
            Role::Derivation { witnesses, steps } => self.derivation(o, witnesses, steps),
            Role::Countermodel {
                things,
                denotations,
                facts,
            } => self.countermodel(o, things, denotations, facts),
            _ => String::new(),
        };
        let mut fields = String::new();
        if !e.rules.is_empty() {
            fields += &field("Rules used", &names(&e.rules));
        }
        if !e.definitions.is_empty() {
            fields += &field("Definitions expanded", &self.links(&e.definitions));
        }
        if !fields.is_empty() {
            let _ = write!(body, "<dl>\n{fields}</dl>\n");
        }
        body += &match &e.obligation {
            Some(obligation) => self.lean_file(o, obligation),
            None => "<h5>Lean file</h5>\n<p>None was made.</p>\n".to_owned(),
        };
        body + "</div>\n"
    }

    fn problem(&self, o: &Offered, problem: &Problem) -> String {
        let at = &problem.location;
        let step = problem.step.as_ref();
        let step = step.map_or_else(String::new, |id| format!(" in step {}", o.step(id)));
        let mut shown = format!(
            "<p class=\"problem\"><strong>Problem{step}</strong> {} at {}: {}",
            code(&problem.code),
            place(Some(&at.module), at.span),
            escape(&self.names.short(&problem.message))
        );
        for (label, found) in [("Expected", &problem.expected), ("Found", &problem.actual)] {
            if let Some(found) = found {
                let _ = write!(shown, "<br>\n{label}: {}", code(&self.names.short(found)));
            }
        }
        shown + "</p>\n<p>Only the first problem is reported.</p>\n"
    }

    /// The grounds with their words, and what the evidence does with each.
    fn scope(&self, o: &Offered) -> String {
        let e = o.evidence;
        let mut body = "<h5>Scope: the grounds it is judged on</h5>\n".to_owned();
        if e.scope.is_empty() {
            body += "<p>None.</p>\n";
        }
        let is_model = matches!(o.declaration.role, Role::Countermodel { .. });
        for name in &e.scope {
            let d = self.index[name.as_str()];
            let (class, role) = role(d);
            let added = e.adds.iter().any(|a| a.name == *name);
            let added = if added {
                ". This evidence cites it, not the claim"
            } else {
                ""
            };
            let _ = write!(
                body,
                "<div class=\"ground {class}\">\n{} ({role}{added})<br>\n{}\n{}",
                self.link(name),
                d.stated().map_or_default(|f| self.formula(f)),
                self.origin(d)
            );
            if e.not_verified.contains(name) {
                body += if is_model && e.attempt == Attempt::Accepted {
                    "<p>Not verified. The countermodel grants it all the same.</p>\n"
                } else {
                    "<p>Not verified.</p>\n"
                };
            }
            if e.restate_target.contains(name) {
                body += "<p>This says the same as the claim.</p>\n";
            }
            if e.attempt == Attempt::Accepted && !is_model {
                let usage = e.used.iter().find(|u| u.ground == *name).map_or_else(
                    || "Not used.".to_owned(),
                    |u| {
                        let cited = format!("Cited by {}", o.steps(&u.cited_by));
                        if u.consumed_by.is_empty() {
                            cited + "."
                        } else {
                            format!("{cited}, consumed by {}.", o.steps(&u.consumed_by))
                        }
                    },
                );
                let _ = writeln!(body, "<p>{usage}</p>");
            }
            body += "</div>\n";
        }
        if !e.not_assumed.is_empty() {
            let _ = writeln!(
                body,
                "<p>Cited, but not assumed by the entry module: {}</p>",
                self.links(&e.not_assumed)
            );
        }
        body
    }

    fn derivation(&self, o: &Offered, witnesses: &[Variable], steps: &[Step]) -> String {
        let mut body = "<h5>From the grounds to the claim</h5>\n".to_owned();
        if steps.is_empty() {
            return body + "<p>The derivation has no steps.</p>\n";
        }
        if steps.len() > DRAWN_STEPS {
            body += "<p>There are too many steps to draw. They are listed below.</p>\n";
        } else {
            let _ = write!(
                body,
                "<figure>\n<div class=\"wide\">\n{}</div>\n<figcaption>Read from top to bottom. \
                 Select a box to see its words. A dashed line leads from a supposition to the \
                 step that drops it. The list below says the same.</figcaption>\n</figure>\n",
                self.graph(o, steps)
            );
        }
        if !witnesses.is_empty() {
            let unknown = witnesses.iter().map(|w| format!("{}: {}", w.name, w.kind));
            let unknown = unknown.map(|w| code(&self.names.short(&w)));
            let _ = writeln!(body, "<p>Names for unknown things: {}</p>", joined(unknown));
        }
        body += "<ol>\n";
        for (i, step) in steps.iter().enumerate() {
            let problem = o.is_problem(step);
            let class = if problem { " class=\"problem\"" } else { "" };
            let users = steps.iter().filter(|s| cited(s).contains(&step.id));
            let users: Vec<_> = users.map(|s| s.id.clone()).collect();
            let _ = write!(
                body,
                "<li id=\"{}step-{}-{}\"{class}>{}: {}<br>\n{}",
                o.prefix,
                o.n,
                i + 1,
                code(&step.id),
                self.formula(&step.concludes),
                self.reason(o, &step.reason)
            );
            if !users.is_empty() {
                let _ = write!(body, " Used by {}.", o.steps(&users));
            }
            let senses = self.senses(step);
            if !senses.is_empty() {
                let _ = write!(body, " Senses: {senses}.");
            }
            if i + 1 == steps.len() {
                body += " This is the last step, which has to conclude the claim.";
            }
            if problem {
                body += " <strong>This step has the problem described above.</strong>";
            }
            let _ = writeln!(body, "<br>\n{}</li>", o.places(step.span, "step", &step.id));
        }
        body + "</ol>\n"
    }

    /// Why a step holds, according to its author.
    fn reason(&self, o: &Offered, reason: &Reason) -> String {
        match reason {
            Reason::Ground { ground } => {
                let kind = self
                    .index
                    .get(ground.as_str())
                    .map_or("ground", |d| role(d).1);
                let scope = if o.evidence.scope.contains(ground) {
                    ""
                } else {
                    ", which is not in the scope"
                };
                format!("Repeats {} ({kind}){scope}.", self.link(ground))
            }
            Reason::Suppose => "A supposition.".to_owned(),
            Reason::Rule {
                rule,
                steps,
                subject,
            } => {
                let steps = steps.iter().enumerate().map(|(i, id)| match part(rule, i) {
                    Some(part) => format!("{} as the {part}", o.step(id)),
                    None => o.step(id),
                });
                let subject = subject.as_ref().map_or_else(String::new, |t| {
                    format!(", for {}", code(&self.names.short(term(t))))
                });
                format!("By {} from {}{subject}.", self.rule(rule), joined(steps))
            }
        }
    }

    fn graph(&self, o: &Offered, steps: &[Step]) -> String {
        let mut grounds: Vec<&str> = vec![];
        for step in steps {
            if let Reason::Ground { ground } = &step.reason
                && !grounds.contains(&ground.as_str())
            {
                grounds.push(ground);
            }
        }
        let mut nodes: Vec<Node> = grounds
            .iter()
            .map(|name| {
                let d = self.index.get(name);
                let (class, kind) = d.map_or(("", "ground"), |d| role(d));
                let in_scope = o.evidence.scope.iter().any(|s| s == name);
                let missing = if in_scope { "" } else { ", not in the scope" };
                let stated = d.and_then(|d| d.stated()).map(formula);
                Node {
                    kind: format!("{kind}{missing}"),
                    name: self.names.short(name),
                    text: self.names.short(&stated.unwrap_or_default()),
                    class,
                    link: self.anchors.get(name).cloned(),
                }
            })
            .collect();
        let mut edges: Vec<Edge> = vec![];
        for (i, step) in steps.iter().enumerate() {
            let to = nodes.len();
            let (kind, class) = match &step.reason {
                Reason::Ground { ground } => {
                    let from = grounds.iter().position(|g| g == ground);
                    edges.extend(from.map(|from| Edge {
                        from,
                        to,
                        class: "",
                    }));
                    ("repeats the ground".to_owned(), "")
                }
                Reason::Suppose => ("supposition".to_owned(), "supposition"),
                Reason::Rule { rule, subject, .. } => {
                    for (place, id) in cited(step).iter().enumerate() {
                        let from = steps[..i].iter().position(|s| s.id == *id);
                        let Some(from) = from.map(|n| grounds.len() + n) else {
                            continue;
                        };
                        let is_dropped = part(rule, place) == Some("supposition");
                        let class = if is_dropped { "drops" } else { "" };
                        let edge = Edge { from, to, class };
                        if !edges.contains(&edge) {
                            edges.push(edge);
                        }
                    }
                    let subject = subject.as_ref().map(|t| format!(" for {}", term(t)));
                    let subject = self.names.short(&subject.unwrap_or_default());
                    (format!("by {rule}{subject}"), "")
                }
            };
            let (kind, class) = if o.is_problem(step) {
                (format!("✗ problem, {kind}"), "problem")
            } else {
                (kind, class)
            };
            nodes.push(Node {
                kind,
                name: step.id.clone(),
                text: self.names.short(&formula(&step.concludes)),
                class,
                link: Some(format!("{}step-{}-{}", o.prefix, o.n, i + 1)),
            });
        }
        let accepted = o.evidence.attempt == Attempt::Accepted;
        edges.push(Edge {
            from: nodes.len() - 1,
            to: nodes.len(),
            class: if accepted { "" } else { "open" },
        });
        nodes.push(Node {
            kind: match o.evidence.attempt {
                Attempt::Accepted => "claim, reached",
                Attempt::Rejected => "claim, not reached",
                Attempt::Waiting | Attempt::TooLarge => "claim, not checked",
                Attempt::BackendError => "claim, no verdict",
            }
            .to_owned(),
            name: self.names.short(&o.claim.name),
            text: self.names.short(&o.claim.stated().map_or_default(formula)),
            class: "target",
            link: self.anchors.get(o.claim.name.as_str()).cloned(),
        });
        let label = format!("Graph of the derivation {}", escape(&o.evidence.name));
        draw(&label, &nodes, &edges)
    }

    fn countermodel(
        &self,
        o: &Offered,
        things: &[Variable],
        denotations: &[Denotation],
        facts: &[Fact],
    ) -> String {
        let accepted = o.evidence.attempt == Attempt::Accepted;
        let mut body = "<h5>The model</h5>\n".to_owned();
        if !accepted {
            body += "<p>This is the model as offered. It was not accepted, so it shows nothing \
                     about the claim.</p>\n";
        }
        if things.is_empty() {
            body += "<p>It has no things.</p>\n";
        }
        // What the claim and the scope speak of, so that a thing can lack it.
        let mut spoken = BTreeSet::new();
        let scope = o.evidence.scope.iter().map(|n| self.index[n.as_str()]);
        for d in scope.chain([o.claim]) {
            if let Some(f) = d.stated() {
                self.predicates(f, &mut spoken);
            }
        }
        body += "<div class=\"things\">\n";
        for thing in things {
            let _ = write!(
                body,
                "<div class=\"thing\">\n<strong>{}</strong>, a {}\n<ul>\n",
                code(&thing.name),
                self.link(&thing.kind)
            );
            for d in denotations.iter().filter(|d| d.thing == thing.name) {
                let _ = writeln!(body, "<li>It is {}</li>", self.link(&d.subject));
            }
            for fact in facts.iter().filter(|f| f.things.contains(&thing.name)) {
                let _ = writeln!(body, "<li>{} is true</li>", self.fact(fact));
            }
            for predicate in &spoken {
                let Some(Role::Primitive { parameters }) =
                    self.index.get(predicate).map(|d| &d.role)
                else {
                    continue;
                };
                let applies = matches!(&parameters[..], [only] if only.kind == thing.kind);
                let is_true = |f: &Fact| f.predicate == *predicate && f.things == [&*thing.name];
                if applies && !facts.iter().any(is_true) {
                    let absent = format!("{predicate}({})", thing.name);
                    let _ = writeln!(
                        body,
                        "<li class=\"false\">{} is false</li>",
                        code(&self.names.short(&absent))
                    );
                }
            }
            body += "</ul>\n</div>\n";
        }
        body += "</div>\n<p>Nothing else is true.</p>\n";
        if accepted {
            body += "<table>\n<tr><th>In this model</th><th></th><th></th></tr>\n";
            for name in &o.evidence.scope {
                body += &self.truth("Ground", self.index[name.as_str()], "true");
            }
            body += &self.truth("Claim", o.claim, "false");
            body += "</table>\n";
        }
        body += "<p>As written:</p>\n<ul>\n";
        for thing in things {
            let written = self.names.short(&format!("{}: {}", thing.name, thing.kind));
            let _ = writeln!(body, "<li>thing {}</li>", code(&written));
        }
        for d in denotations {
            let _ = writeln!(
                body,
                "<li>{} is {}. {}</li>",
                self.link(&d.subject),
                code(&d.thing),
                o.places(d.span, "denotation", &d.subject)
            );
        }
        for fact in facts {
            let id = format!("{}({})", fact.predicate, fact.things.join(", "));
            let _ = writeln!(
                body,
                "<li>fact {}. {}</li>",
                self.fact(fact),
                o.places(fact.span, "fact", &id)
            );
        }
        body + "</ul>\n"
    }

    fn truth(&self, kind: &str, d: &Declaration, value: &str) -> String {
        format!(
            "<tr><td>{kind} {}</td><td>{}</td><td><strong>{value}</strong></td></tr>\n",
            self.link(&d.name),
            d.stated().map_or_default(|f| self.formula(f))
        )
    }

    pub(super) fn fact(&self, fact: &Fact) -> String {
        let fact = format!("{}({})", fact.predicate, fact.things.join(", "));
        code(&self.names.short(&fact))
    }

    /// Adds the predicates of a formula and of the definitions it uses.
    fn predicates(&self, f: &'a Formula, found: &mut BTreeSet<&'a str>) {
        match f {
            Formula::Holds { predicate, .. } => {
                if found.insert(predicate)
                    && let Some(Role::Definition { formula, .. }) =
                        self.index.get(predicate.as_str()).map(|d| &d.role)
                {
                    self.predicates(formula, found);
                }
            }
            Formula::And(a, b)
            | Formula::Implies {
                condition: a,
                result: b,
            } => {
                self.predicates(a, found);
                self.predicates(b, found);
            }
            Formula::Not(a) => self.predicates(a, found),
            Formula::Every(binder) | Formula::Some(binder) => self.predicates(&binder.body, found),
        }
    }

    /// The map from the lines of the generated file, whose text is not in the report.
    fn lean_file(&self, o: &Offered, obligation: &Obligation) -> String {
        let mut rows = String::new();
        for (i, origin) in obligation.map.iter().enumerate() {
            let name = match origin.item.as_str() {
                "step" => o.step(&origin.id),
                "ground" | "target" | "denotation" => self.link(&origin.id),
                _ => code(&self.names.short(&origin.id)),
            };
            let _ = writeln!(
                rows,
                "<tr id=\"{}lean-{}-{}\"><td>{}</td><td>{} {name}</td><td>{}</td></tr>",
                o.prefix,
                o.n,
                i + 1,
                origin.line,
                escape(&origin.item),
                place(Some(&origin.module), origin.span)
            );
        }
        format!(
            "<h5>Lean file</h5>\n<p>{}. The report has its line numbers but not its text, which \
             <code>verify --obligations</code> saves.</p>\n<div class=\"wide\">\n<table>\n\
             <tr><th>Line</th><th>What it states</th><th>Written at</th></tr>\n{rows}</table>\n\
             </div>\n",
            self.file(&obligation.file)
        )
    }

    /// The name of a generated file, which opens it if it was saved.
    fn file(&self, file: &str) -> String {
        match &self.lean {
            Some(folder) => format!(
                "<a href=\"{}\">{}</a>",
                escape(&format!("{folder}/{file}")),
                code(file)
            ),
            None => code(file),
        }
    }
}

/// The steps that a step applies a rule to.
fn cited(step: &Step) -> &[String] {
    match &step.reason {
        Reason::Rule { steps, .. } => steps,
        _ => &[],
    }
}

/// What the rule takes the step it cites in this place to be.
fn part(rule: &str, place: usize) -> Option<&'static str> {
    let rule = CLASSICAL.rules.iter().find(|r| r.name == rule)?;
    rule.steps.get(place).copied()
}

impl Offered<'_> {
    /// A step of this derivation, which leads to its row in the list.
    pub(super) fn step(&self, id: &str) -> String {
        let steps = match &self.declaration.role {
            Role::Derivation { steps, .. } => &steps[..],
            _ => &[],
        };
        match steps.iter().position(|s| s.id == id) {
            Some(i) => format!(
                "<a href=\"#{}step-{}-{}\">{}</a>",
                self.prefix,
                self.n,
                i + 1,
                code(id)
            ),
            None => code(id),
        }
    }

    pub(super) fn steps(&self, ids: &[String]) -> String {
        let word = if ids.len() == 1 { "step" } else { "steps" };
        let ids = ids.iter().map(|id| self.step(id));
        format!("{word} {}", joined(ids))
    }

    fn is_problem(&self, step: &Step) -> bool {
        let problem = self.evidence.problem.as_ref();
        problem.and_then(|p| p.step.as_ref()) == Some(&step.id)
    }

    /// The anchor of an item in the map of the generated file, and its line there.
    pub(super) fn lean_line(&self, item: &str, id: &str) -> Option<(String, usize)> {
        let mut map = self.evidence.obligation.iter().flat_map(|o| &o.map);
        let i = map.position(|origin| origin.item == item && origin.id == id)?;
        let origin = self
            .evidence
            .obligation
            .iter()
            .flat_map(|o| &o.map)
            .nth(i)?;
        let anchor = format!("{}lean-{}-{}", self.prefix, self.n, i + 1);
        Some((anchor, origin.line))
    }

    /// Where an item is in the `.hn` file and in the generated file.
    fn places(&self, span: crate::report::json::Span, item: &str, id: &str) -> String {
        let written = place(Some(&self.declaration.location.module), span);
        match self.lean_line(item, id) {
            Some((anchor, line)) => {
                format!("At {written}, <a href=\"#{anchor}\">line {line} of the Lean file</a>")
            }
            None => format!("At {written}"),
        }
    }
}
