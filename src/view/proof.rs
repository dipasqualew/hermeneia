//! The routes behind a claim, one fact at a time. Each fact is described once, in the claim that it
//! belongs to, and everything that uses it links there. So a shared proof is never repeated, and no
//! combination of alternatives is written out.

use std::collections::BTreeSet;
use std::fmt::Write;

use super::claims::{Page, joined};
use super::html::{code, diagnostics, escape, field, names, place};
use super::saved::{Claim, Declaration, Fact, Reconstruction};

/// The definitions behind each fact of each claim, by position. The report pools the assumptions
/// and unresolved claims in `rests_on`, but not these.
pub(super) type Definitions<'a> = Vec<Vec<BTreeSet<&'a str>>>;

/// A report lists what a fact relies on before the fact, so one pass is enough.
pub(super) fn definitions(report: &Reconstruction) -> Definitions<'_> {
    let mut all: Definitions = vec![];
    for claim in &report.claims {
        let mut own: Vec<BTreeSet<&str>> = vec![];
        for fact in &claim.facts {
            let mut found: BTreeSet<&str> = BTreeSet::new();
            for id in fact.inputs.iter().flatten() {
                if let Some(behind) = position(claim, *id).and_then(|i| own.get(i)) {
                    found.extend(behind);
                }
            }
            match (fact.via.as_str(), &fact.declaration) {
                ("definition", Some(name)) => {
                    found.insert(name);
                }
                ("claim", Some(name)) => {
                    let earlier = report.claims.iter().position(|c| c.name == *name);
                    if let Some((n, facts)) = earlier.and_then(|n| Some((n, all.get(n)?))) {
                        let earlier = &report.claims[n];
                        for id in &earlier.warrants {
                            if let Some(i) = position(earlier, *id) {
                                found.extend(&facts[i]);
                            }
                        }
                    }
                }
                _ => {}
            }
            own.push(found);
        }
        all.push(own);
    }
    all
}

/// Where a claim has the fact with this number.
fn position(claim: &Claim, id: usize) -> Option<usize> {
    claim.facts.iter().position(|fact| fact.id == id)
}

/// The numbers of the facts on some route to the target.
fn on_a_route(claim: &Claim) -> BTreeSet<usize> {
    let mut open = claim.warrants.clone();
    let mut seen = BTreeSet::new();
    while let Some(id) = open.pop() {
        if seen.insert(id)
            && let Some(i) = position(claim, id)
        {
            open.extend(claim.facts[i].inputs.iter().flatten());
        }
    }
    seen
}

impl Page<'_> {
    /// A link to a fact of claim `n`, or a message that names the claim that lacks it.
    pub(super) fn fact_link(&self, n: usize, claim: &Claim, id: usize) -> String {
        match position(claim, id) {
            Some(i) => {
                let kind = self.kind("fact");
                format!("<a href=\"#{kind}-{}-{i}\">Fact {id}</a>", n + 1)
            }
            None => format!("Fact {id}, which is missing from {}", code(&claim.name)),
        }
    }

    /// Every fact of claim `n`, with links to what it needs and to what needs it.
    pub(super) fn proof(&self, n: usize, claim: &Claim) -> String {
        if claim.facts.is_empty() {
            return "<p>The claim has no facts.</p>\n".to_owned();
        }
        let declaration = self.index.get(claim.name.as_str()).copied();
        let used = on_a_route(claim);
        let mut body = "<p>Start at a warrant and follow the links. Fact numbers belong to this \
                        claim only. The browser's Back button returns to the branch you left.</p>\n"
            .to_owned();
        for (i, fact) in claim.facts.iter().enumerate() {
            let _ = write!(
                body,
                "<div class=\"fact\" id=\"{}-{}-{i}\">\n<h5>Fact {}: {}</h5>\n<dl>\n{}</dl>\n\
                 </div>\n",
                self.kind("fact"),
                n + 1,
                fact.id,
                code(&fact.result.to_string()),
                self.described_fact((n, claim), fact, declaration, used.contains(&fact.id))
            );
        }
        body
    }

    fn described_fact(
        &self,
        (n, claim): (usize, &Claim),
        fact: &Fact,
        declaration: Option<&Declaration>,
        used: bool,
    ) -> String {
        let mut fields = field("Result", &self.fact(fact));
        let module = declaration.map(|d| code(&d.location.module));
        let step = declaration.and_then(|d| d.steps.iter().find(|s| s.span.line == fact.line));
        let at = match (step, module) {
            (Some(step), _) => {
                let module = declaration.map(|d| d.location.module.as_str());
                format!("{}: {}", place(module, step.span), self.step(step))
            }
            (None, Some(module)) => format!("{module} line {}", fact.line),
            (None, None) => format!("line {}, in a module that is not named", fact.line),
        };
        fields += &field("Written at", &at);
        if fact.via == "hypothesis" {
            fields += &field(
                "Required premises",
                "None. The route ends at this hypothesis. A claim that applies this one has to \
                 support it.",
            );
        } else {
            let bindings = fact.bindings.iter().map(|(p, v)| format!("{p} = {v}"));
            fields += &field("Bindings", &names(&bindings.collect::<Vec<_>>()));
            fields += &field("Required premises", &self.premises(n, claim, fact));
        }
        if fact.via == "claim"
            && let Some(name) = &fact.declaration
        {
            fields += &field("Earlier claim", &self.earlier(name));
        }
        let users = claim.facts.iter().filter(|other| {
            let mut inputs = other.inputs.iter().flatten();
            inputs.any(|id| *id == fact.id)
        });
        let mut users: Vec<_> = users.map(|f| self.fact_link(n, claim, f.id)).collect();
        if claim.warrants.contains(&fact.id) {
            users.push("the target, as a warrant".to_owned());
        }
        let mut users = joined(users);
        if !used {
            users += ". It is on no route to the target, so it does not support the claim.";
        }
        fields + &field("Used by", &users)
    }

    /// One item for each required premise, with its alternatives inside.
    fn premises(&self, n: usize, claim: &Claim, fact: &Fact) -> String {
        if fact.inputs.is_empty() {
            return "None".to_owned();
        }
        let mut rows = String::new();
        for group in &fact.inputs {
            let found: Vec<_> = group.iter().map(|id| (*id, position(claim, *id))).collect();
            let mut present = found.iter().filter_map(|(_, i)| Some(&claim.facts[(*i)?]));
            let premise = present.clone().next().map_or_else(
                || "Unknown premise".to_owned(),
                |fact| code(&fact.result.to_string()),
            );
            let standing = if present.any(|fact| fact.verified) {
                "satisfied by a verified support"
            } else if found.iter().any(|(_, i)| i.is_none()) {
                "no verified support found, and the report is missing one"
            } else {
                "not satisfied by a verified support"
            };
            let count = match group.len() {
                1 => "1 support".to_owned(),
                count => format!("{count} alternative supports"),
            };
            let _ = write!(rows, "<li>{premise}: {standing}. {count}:\n<ul>\n");
            for (id, i) in found {
                let link = self.fact_link(n, claim, id);
                let _ = match i {
                    Some(i) => writeln!(
                        rows,
                        "<li>{link}, {}{}</li>",
                        self.support(&claim.facts[i]),
                        self.rests_on(n, i, &claim.facts[i])
                    ),
                    None => writeln!(rows, "<li>{link}</li>"),
                };
            }
            rows += "</ul>\n</li>\n";
        }
        format!(
            "Each premise in this list is required. Within a premise, any one verified support is \
             enough.\n<ol>\n{rows}</ol>"
        )
    }

    /// What all routes behind fact `i` of claim `n` use, and where they stop.
    fn rests_on(&self, n: usize, i: usize, fact: &Fact) -> String {
        let definitions = self.definitions[n][i].iter().map(|name| self.link(name));
        let definitions: Vec<_> = definitions.collect();
        let mut rows = String::new();
        for (title, links) in [
            ("Assumptions", self.each(&fact.rests_on.assumptions)),
            ("Definitions", definitions),
            (
                "Some route ends at a claim without a warrant",
                self.each(&fact.rests_on.unresolved),
            ),
        ] {
            if !links.is_empty() {
                let _ = write!(rows, "<br>\n{title}: {}", links.join(", "));
            }
        }
        rows
    }

    /// Where a route goes on in the claim that a step applies.
    fn earlier(&self, name: &str) -> String {
        let link = self.link(name);
        let mut claims = self.report.claims.iter().enumerate();
        let Some((n, claim)) = claims.find(|(_, c)| c.name == name) else {
            return format!("{link}, which is not in this report");
        };
        let outcome = code(&claim.outcome);
        if claim.warrants.is_empty() {
            let reason = claim.reason.as_deref().map_or_default(escape);
            let mut end = format!(
                "{link}, {outcome}. The route ends there, because that claim has no warrant. \
                 {reason}"
            );
            if !claim.diagnostics.is_empty() {
                end += "\n";
                end += &diagnostics(&claim.diagnostics);
            }
            return end;
        }
        let warrants = claim.warrants.iter().map(|id| {
            let standing = match position(claim, *id) {
                Some(i) if claim.facts[i].verified => " (verified)",
                Some(_) => " (not verified)",
                None => "",
            };
            self.fact_link(n, claim, *id) + standing
        });
        format!(
            "{link}, {outcome}. The premises above support its hypotheses, in the same order. Go \
             on at its warrants, any one of which can be followed: {}",
            joined(warrants)
        )
    }

    /// The steps of other claims that apply this one, so that a reader can go back to them.
    pub(super) fn applied_by(&self, name: &str) -> String {
        let mut rows = String::new();
        for (n, claim) in self.report.claims.iter().enumerate() {
            for fact in &claim.facts {
                if fact.via == "claim" && fact.declaration.as_deref() == Some(name) {
                    let _ = writeln!(
                        rows,
                        "<li>{} of {}</li>",
                        self.fact_link(n, claim, fact.id),
                        self.link(&claim.name)
                    );
                }
            }
        }
        if rows.is_empty() {
            return "<p>No other claim in this report.</p>\n".to_owned();
        }
        format!("<ul>\n{rows}</ul>\n")
    }
}
