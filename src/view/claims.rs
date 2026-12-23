//! The parts of the page for a report from `check`. It joins each assessment to its declaration, so
//! that the words, what the text cites, the written steps and the outcome can be told apart.

use std::collections::BTreeMap;
use std::fmt::Write;

use super::html::{
    code, diagnostics, diagnostics_section, escape, field, item, list, names, place, quotation,
};
use super::proof::{Definitions, definitions};
use super::saved::{Claim, Declaration, Fact, Proposition, Reconstruction, Step};
use crate::modules::Literal;

/// Which of two compared reports a page part is for. It keeps their anchors and headings apart.
#[derive(Clone, Copy)]
pub(super) struct Side {
    pub(super) name: &'static str,
    /// Starts every anchor.
    pub(super) anchor: &'static str,
}

pub(super) struct Page<'a> {
    pub(super) report: &'a Reconstruction,
    pub(super) index: BTreeMap<&'a str, &'a Declaration>,
    pub(super) definitions: Definitions<'a>,
    /// Where the page describes each declaration.
    anchors: BTreeMap<&'a str, String>,
    /// `None` when the page has only this report.
    side: Option<Side>,
    /// HTML to start the description of a claim with, by the claim's name.
    pub(super) notes: BTreeMap<&'a str, String>,
}

fn declarations<'a>(report: &'a Reconstruction, roles: &[&str]) -> Vec<&'a Declaration> {
    let all = report.library.modules.iter().flat_map(|m| &m.declarations);
    all.filter(|d| roles.contains(&d.role.as_str())).collect()
}

const ASSUMPTIONS: &[&str] = &["assumption"];
const WORDS: &[&str] = &["primitive", "definition", "rule"];

/// The place in the work that a source starts with, as in `I P15 dem — therefore, …` (AS-29).
fn locator(d: &Declaration) -> Option<&str> {
    let (locator, _) = d.source.as_deref()?.split_once(" — ")?;
    Some(locator)
}

pub(super) fn joined(items: impl IntoIterator<Item = String>) -> String {
    let items: Vec<_> = items.into_iter().collect();
    if items.is_empty() {
        "None".to_owned()
    } else {
        items.join(", ")
    }
}

fn conjunction(literals: &[Literal]) -> String {
    let literals: Vec<_> = literals.iter().map(ToString::to_string).collect();
    literals.join(" and ")
}

impl<'a> Page<'a> {
    pub(super) fn new(report: &'a Reconstruction, side: Option<Side>) -> Self {
        let mut page = Self {
            report,
            index: BTreeMap::new(),
            definitions: definitions(report),
            anchors: BTreeMap::new(),
            side,
            notes: BTreeMap::new(),
        };
        for d in report.library.modules.iter().flat_map(|m| &m.declarations) {
            page.index.entry(&d.name).or_insert(d);
        }
        let propositions = report.propositions.iter().map(|p| p.name.as_str());
        page.anchor("proposition", propositions);
        page.anchor("claim", report.claims.iter().map(|c| c.name.as_str()));
        for (kind, roles) in [("assumption", ASSUMPTIONS), ("word", WORDS)] {
            let found = declarations(report, roles);
            page.anchor(kind, found.iter().map(|d| d.name.as_str()));
        }
        page
    }

    fn anchor(&mut self, kind: &str, names: impl Iterator<Item = &'a str>) {
        let kind = self.kind(kind);
        for (n, name) in names.enumerate() {
            let anchor = format!("{kind}-{}", n + 1);
            self.anchors.entry(name).or_insert(anchor);
        }
    }

    /// What the anchors of these items start with.
    pub(super) fn kind(&self, kind: &str) -> String {
        format!("{}{kind}", self.side.map_or("", |side| side.anchor))
    }

    fn title(&self, title: &str) -> String {
        match self.side {
            Some(side) => format!("{} · {title}", side.name),
            None => title.to_owned(),
        }
    }

    fn list(
        &self,
        title: &str,
        kind: &str,
        empty: &str,
        rows: impl ExactSizeIterator<Item = (String, String)>,
    ) -> String {
        list(&self.title(title), &self.kind(kind), empty, rows)
    }

    fn item(&self, kind: &str, n: usize, title: &str, body: &str) -> String {
        item(&self.kind(kind), n, &self.title(title), body)
    }

    /// The lists of what the report has, and then each item.
    pub(super) fn results(&self) -> String {
        let report = self.report;
        let mut results = diagnostics_section(&report.diagnostics);
        if !report.propositions.is_empty() {
            let rows = report.propositions.iter();
            results += &self.list(
                "Propositions",
                "proposition",
                "",
                rows.map(|p| (escape(&p.name), self.words(&p.name))),
            );
        }
        let rows = report.claims.iter();
        results += &self.list(
            "Claims",
            "claim",
            "The report has no claims.",
            rows.map(|claim| (escape(&claim.name), code(&claim.outcome))),
        );
        for (n, p) in report.propositions.iter().enumerate() {
            let title = format!("Proposition {}", escape(&p.name));
            results += &self.item("proposition", n, &title, &self.proposition(p));
        }
        for (n, claim) in report.claims.iter().enumerate() {
            let title = format!("Claim {}", escape(&claim.name));
            results += &self.item("claim", n, &title, &self.claim(n, claim));
        }
        for (title, kind, roles) in [
            ("Assumptions", "assumption", ASSUMPTIONS),
            ("Vocabulary and narrative rules", "word", WORDS),
        ] {
            let all = declarations(report, roles);
            let rows = all.iter().map(|d| (escape(&d.name), self.summary(d)));
            results += &self.list(title, kind, "None.", rows);
            for (n, d) in all.iter().enumerate() {
                let body = format!("<p>{}</p>\n{}", self.summary(d), self.origin(d, ""));
                results += &self.item(kind, n, &escape(&d.name), &body);
            }
        }
        results
    }

    pub(super) fn about(&self) -> String {
        let report = self.report;
        field(
            "Checker",
            "Hermeneia. It follows the written steps, and Lean has not judged these claims.",
        ) + &field("Entry module", &code(&report.library.entry))
            + &field(
                "Enabled assumptions",
                &self.links(&report.enabled_assumptions),
            )
            + &field(
                "Scope",
                &format!(
                    "{}. Only the steps written in a claim are checked. A verified claim follows \
                     once the enabled assumptions are granted.",
                    code(&report.scope)
                ),
            )
    }

    /// A declared name, which leads to its description.
    pub(super) fn link(&self, name: &str) -> String {
        match self.anchors.get(name) {
            Some(anchor) => format!("<a href=\"#{anchor}\">{}</a>", code(name)),
            None => code(name),
        }
    }

    fn links(&self, names: &[String]) -> String {
        joined(self.each(names))
    }

    pub(super) fn each(&self, names: &[String]) -> Vec<String> {
        names.iter().map(|name| self.link(name)).collect()
    }

    /// The words that a declaration quotes, on one line.
    fn words(&self, name: &str) -> String {
        let source = self.index.get(name).and_then(|d| d.source.as_deref());
        source.map_or_else(String::new, |source| {
            format!("<q dir=\"auto\">{}</q>", escape(source))
        })
    }

    /// What a declaration quotes, what its author says of it, and where it is. `more` is HTML for
    /// further fields.
    fn origin(&self, d: &Declaration, more: &str) -> String {
        let mut origin = d.source.as_deref().map_or_else(
            || "<p>The module quotes no words for this.</p>\n".to_owned(),
            quotation,
        );
        origin += "<dl>\n";
        if let Some(note) = &d.note {
            origin += &field("Note", &escape(note));
        }
        if !d.cited_grounds.is_empty() {
            origin += &field(
                "Cited by the text",
                &format!(
                    "{}. A citation is not a step and supports nothing by itself.",
                    self.links(&d.cited_grounds)
                ),
            );
        }
        let at = &d.location;
        origin + more + &field("Declared at", &place(Some(&at.module), at.span)) + "</dl>\n"
    }

    /// One line about an assumption, a rule or a predicate.
    fn summary(&self, d: &Declaration) -> String {
        let signature = format!("{}({})", d.name, d.parameters.join(", "));
        let formula = || {
            let conclusion = d.conclusion.as_ref().map(ToString::to_string);
            code(&format!(
                "{} => {}",
                conjunction(&d.premises),
                conclusion.unwrap_or_default()
            ))
        };
        let summary = match d.role.as_str() {
            "assumption" if self.report.enabled_assumptions.contains(&d.name) => {
                format!("enabled: {}", formula())
            }
            "assumption" => format!("not enabled, so no step can use it: {}", formula()),
            "rule" => format!("rule for narrations, which no claim can use: {}", formula()),
            "definition" => format!(
                "definition: {}",
                code(&format!("{signature} := {}", conjunction(&d.expansion)))
            ),
            role => format!("{}: {}", escape(role), code(&signature)),
        };
        match &d.label {
            Some(label) => format!("{}, {summary}", code(label)),
            None => summary,
        }
    }

    fn proposition(&self, p: &Proposition) -> String {
        let mut body = match self.index.get(p.name.as_str()) {
            Some(d) => self.origin(d, ""),
            None => "<p>The report does not declare this proposition.</p>\n".to_owned(),
        };
        body += "<p>A proposition as a whole has no outcome. Each claim below has its own.</p>\n";
        body += "<h4>Demonstrations</h4>\n";
        body += &self.outcomes(p.demonstrations.iter().map(String::as_str));

        let partial = self.report.claims.iter().filter_map(|claim| {
            let d = self.index.get(claim.name.as_str())?;
            (d.demonstrates.is_none() && self.place_of(d) == Some(p.name.as_str()))
                .then_some(claim.name.as_str())
        });
        let partial: Vec<_> = partial.collect();
        if !partial.is_empty() {
            body += "<h4>Other claims from the same place in the work</h4>\n\
                     <p>Found by the locators in their sources. They are not demonstrations of the \
                     proposition, and may check only a part or a supposition. Each note says \
                     what.</p>\n";
            body += &self.outcomes(partial.into_iter());
        }
        body
    }

    /// The proposition whose locator is that of `d`, or the longest beginning of it.
    fn place_of(&self, d: &Declaration) -> Option<&'a str> {
        let place = locator(d)?;
        let propositions = self.report.propositions.iter().filter_map(|p| {
            let start = locator(self.index.get(p.name.as_str())?)?;
            let rest = place.strip_prefix(start)?;
            (rest.is_empty() || rest.starts_with(' ')).then_some((start.len(), p.name.as_str()))
        });
        Some(propositions.max_by_key(|(length, _)| *length)?.1)
    }

    /// Claims with their outcomes and words.
    fn outcomes<'n>(&self, claims: impl Iterator<Item = &'n str>) -> String {
        let mut rows = String::new();
        for name in claims {
            let found = self.report.claims.iter().find(|c| c.name == name);
            let outcome = found.map_or_else(
                || "not in this report".to_owned(),
                |claim| code(&claim.outcome),
            );
            let _ = writeln!(
                rows,
                "<li>{} {outcome} {}</li>",
                self.link(name),
                self.words(name)
            );
        }
        if rows.is_empty() {
            return "<p>None in this report.</p>\n".to_owned();
        }
        format!("<ul>\n{rows}</ul>\n")
    }

    fn claim(&self, n: usize, claim: &Claim) -> String {
        let declaration = self.index.get(claim.name.as_str()).copied();
        let note = self.notes.get(claim.name.as_str());
        let mut body = note.cloned().unwrap_or_default();
        body += &match declaration {
            Some(d) => self.origin(d, &self.demonstrates(d)),
            None => "<p>The report does not declare this claim, so its words, hypotheses and \
                     steps are missing.</p>\n"
                .to_owned(),
        };

        body += "<h4>Formal claim</h4>\n<dl>\n";
        if let Some(d) = declaration {
            let hypotheses: Vec<_> = d.premises.iter().map(ToString::to_string).collect();
            body += &field("Hypotheses", &names(&hypotheses));
        }
        let target = claim.target.as_ref().map_or_else(
            || "None. The statement was not translated.".to_owned(),
            |target| code(&target.to_string()),
        );
        body += &field("Target", &target);

        body += "</dl>\n<h4>Assessment</h4>\n<dl>\n";
        body += &field("Outcome", &code(&claim.outcome));
        if let Some(reason) = &claim.reason {
            body += &field("Reason", &escape(reason));
        }
        if !claim.diagnostics.is_empty() {
            body += &field("Diagnostics", &diagnostics(&claim.diagnostics));
        }
        body += "</dl>\n<h4>Warrants for the target</h4>\n";
        body += &self.warrants(n, claim);
        if let Some(d) = declaration {
            body += "<h4>Written steps</h4>\n";
            body += &self.steps(n, claim, d);
        }
        body += "<h4>Proof, fact by fact</h4>\n";
        body += &self.proof(n, claim);
        body += "<h4>Applied by</h4>\n";
        body + &self.applied_by(&claim.name)
    }

    /// Whether the claim is a demonstration. Only worth saying where there are propositions.
    fn demonstrates(&self, d: &Declaration) -> String {
        let value = if let Some(proposition) = &d.demonstrates {
            self.link(proposition)
        } else if let Some(proposition) = self.place_of(d) {
            format!(
                "No proposition. The locator in its source belongs to {}, but this outcome is not \
                 one of a demonstration of it.",
                self.link(proposition)
            )
        } else if self.report.propositions.is_empty() {
            return String::new();
        } else {
            "No proposition".to_owned()
        };
        field("Demonstrates", &value)
    }

    fn warrants(&self, n: usize, claim: &Claim) -> String {
        if claim.warrants.is_empty() {
            return if claim.target.is_none() {
                "<p>None. Without a target, nothing can be a warrant.</p>\n"
            } else {
                "<p>None. No written step gives the target.</p>\n"
            }
            .to_owned();
        }
        let mut body = "<p>Any one verified warrant is enough. The grounds of a warrant are those \
                        of all routes behind it, so some of them may not be necessary.</p>\n"
            .to_owned();
        for id in &claim.warrants {
            body += "<dl>\n";
            if let Some(i) = claim.facts.iter().position(|fact| fact.id == *id) {
                let fact = &claim.facts[i];
                let name = format!("Fact {id}, from line {}", fact.line);
                body += &field(&name, &self.fact(fact));
                body += &field("Follow the proof", &self.fact_link(n, claim, *id));
                body += &field("Assumptions used", &self.links(&fact.rests_on.assumptions));
                let definitions = self.definitions[n][i].iter().map(|name| self.link(name));
                body += &field("Definitions used", &joined(definitions));
                body += &field(
                    "Unresolved claims on its routes",
                    &self.links(&fact.rests_on.unresolved),
                );
            } else {
                body += &field("Missing", &self.fact_link(n, claim, *id));
            }
            body += "</dl>\n";
        }
        body
    }

    /// The result of a fact, where it comes from and its standing.
    pub(super) fn fact(&self, fact: &Fact) -> String {
        format!("{} {}", code(&fact.result.to_string()), self.support(fact))
    }

    /// Where a fact comes from and its standing.
    pub(super) fn support(&self, fact: &Fact) -> String {
        let by = match &fact.declaration {
            Some(name) => format!("by the {} {}", escape(&fact.via), self.link(name)),
            None => format!("as a {}", escape(&fact.via)),
        };
        let standing = if fact.verified {
            "verified"
        } else {
            "not verified, because it relies on a claim that is not"
        };
        format!("{by}: {standing}")
    }

    /// Each step as written, with what came of it.
    fn steps(&self, n: usize, claim: &Claim, d: &Declaration) -> String {
        if d.steps.is_empty() {
            return "<p>None.</p>\n".to_owned();
        }
        let mut rows = String::new();
        for step in &d.steps {
            let mut results = String::new();
            // Each step has a line of its own. The hypotheses have the line of the claim.
            for fact in claim.facts.iter().filter(|f| f.line == step.span.line) {
                let target = if claim.warrants.contains(&fact.id) {
                    ". This is the target."
                } else {
                    ""
                };
                let _ = writeln!(
                    results,
                    "<li>{}: {}{target}</li>",
                    self.fact_link(n, claim, fact.id),
                    self.fact(fact)
                );
            }
            for found in &claim.diagnostics {
                if found.span == Some(step.span) {
                    let _ = writeln!(
                        results,
                        "<li>{}: {}</li>",
                        code(&found.code),
                        escape(&found.message)
                    );
                }
            }
            if results.is_empty() {
                let why = if claim.target.is_some() && claim.facts.is_empty() {
                    "Not tried, because the statement itself cannot be used."
                } else if step.rule.as_deref() == Some("*") {
                    "Gives nothing. No enabled assumption applies to these premises."
                } else {
                    "The report records no result."
                };
                let _ = writeln!(results, "<li>{why}</li>");
            }
            let _ = writeln!(
                rows,
                "<li>Line {}: {}\n<ul>\n{results}</ul>\n</li>",
                step.span.line,
                self.step(step)
            );
        }
        format!("<ol>\n{rows}</ol>\n")
    }

    pub(super) fn step(&self, step: &Step) -> String {
        match (&step.rule, &step.input) {
            (Some(rule), _) => {
                let rule = if rule == "*" {
                    "every enabled assumption".to_owned()
                } else {
                    self.link(rule)
                };
                format!("apply {rule} from {}", code(&conjunction(&step.inputs)))
            }
            (None, Some(input)) => format!("unfold {}", code(&input.to_string())),
            // The reason is in the diagnostic for the step.
            (None, None) => escape(&step.operation),
        }
    }
}
