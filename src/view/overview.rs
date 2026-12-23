//! The start of the page for a report from `verify`: how the claims depend on each other, and where
//! each rule is applied. It only collects what the report says, so it needs neither Lean nor a model.

use std::fmt::Write;

use super::claims::joined;
use super::html::{code, escape, field, item};
use super::verdict::{Offered, Page, attempt_name, outcome_name};
use super::verified::{Attempt, Declaration, Move, Role};
use crate::modules::typed::verify::Outcome;
use crate::modules::typed::{Reason, Step};

pub(super) const STYLE: &str = "\
.arc path { fill: none; stroke: var(--ink, GrayText); stroke-width: 1.5; }
.arc path.head { fill: var(--ink, GrayText); stroke: none; }
.arc.unused path:first-of-type { stroke-dasharray: 3 4; }
.arc.supplied { --ink: light-dark(#9a5200, #f0b060); }
.arc:hover path { stroke: Highlight; stroke-width: 4; }
.bar { display: inline-block; height: .8rem; background: light-dark(#1d5fa8, #84b8f0); }
.bars td:nth-child(2) { width: 16rem; }
";

const ROW: f64 = 24.0;
/// The room for the arcs, to the left of the names.
const ARCS: f64 = 260.0;
const WIDTH: f64 = 720.0;

/// How a claim depends on a ground.
struct Link<'a> {
    ground: &'a str,
    /// The claim cites it, as the text does.
    cited: bool,
    /// An accepted derivation uses it.
    used: bool,
}

/// The steps of one piece of evidence that apply a rule.
struct Applied<'a> {
    offered: Offered<'a>,
    steps: Vec<&'a str>,
}

fn real(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::MAX, f64::from)
}

fn links(m: &Move) -> Vec<Link<'_>> {
    let uses = |name: &str| {
        let mut used = m.evidence.iter().flat_map(|e| &e.used);
        used.any(|u| u.ground == name)
    };
    let mut links: Vec<Link> = vec![];
    let cited = m.from.iter().map(|g| (&g.name, true));
    let added = m.evidence.iter().flat_map(|e| &e.adds);
    for (name, cited) in cited.chain(added.map(|a| (&a.name, false))) {
        if !links.iter().any(|l| l.ground == name) {
            links.push(Link {
                ground: name,
                cited,
                used: uses(name),
            });
        }
    }
    links
}

fn is_commitment(d: &Declaration) -> bool {
    matches!(d.role, Role::Commitment { .. })
}

impl<'a> Page<'a> {
    pub(super) fn overview(&self) -> String {
        if self.report.moves.is_empty() {
            return String::new();
        }
        self.dependencies() + &self.rules()
    }

    /// Premises of the text and claims, in the order of the reading.
    fn passages(&self) -> Vec<&'a Declaration> {
        let all = self.report.declarations();
        all.filter(|d| matches!(d.role, Role::Premise { .. } | Role::Claim { .. }))
            .collect()
    }

    fn judged(&self, name: &str) -> Option<&'a Move> {
        self.report.moves.iter().find(|m| m.claim == name)
    }

    fn dependencies(&self) -> String {
        let passages = self.passages();
        let moves = &self.report.moves;
        let open = moves.iter().filter(|m| m.outcome != Outcome::Verified);
        let open: Vec<_> = open
            .map(|m| {
                let outcome = code(outcome_name(m.outcome));
                format!("{} ({outcome})", self.link(&m.claim))
            })
            .collect();
        let mut rows = String::new();
        for d in &passages {
            let _ = writeln!(rows, "{}", self.row(d));
        }
        format!(
            "<h2 id=\"overview\">Dependencies</h2>\n\
             <p>Premises of the text and claims, in the order of the modules. An arrow leads from a \
             ground to a claim that depends on it. Select a name to see its words.</p>\n<ul>\n\
             <li><strong>Solid, grey:</strong> the claim cites the ground, and a checked proof uses \
             it. What a claim cites is the editor's record of the citations in the text.</li>\n\
             <li><strong>Dashed:</strong> no checked proof uses the ground.</li>\n\
             <li><strong>Coloured:</strong> a derivation names the ground, not the claim. Where a \
             claim has several demonstrations, the text may still cite it in one of them.</li>\n\
             <li><strong>+ n added:</strong> principles that the editor adds. They are in the table \
             below.</li>\n</ul>\n\
             <p>Definitions are part of the formulas, so they have no arrows.</p>\n\
             <p id=\"open-claims\">Claims that are not verified: {}</p>\n\
             <figure>\n<div class=\"wide\">\n{}</div>\n</figure>\n\
             <div class=\"wide\">\n<table>\n<tr><th>Passage</th><th>Result</th>\
             <th>Depends on</th><th>What depends on it</th></tr>\n{rows}</table>\n</div>\n",
            joined(open),
            self.arcs(&passages)
        )
    }

    fn arcs(&self, passages: &[&Declaration]) -> String {
        let y = |n: usize| ROW * (real(n) + 0.5);
        let furthest = real(passages.len().max(2) - 1);
        let (mut arcs, mut labels) = (String::new(), String::new());
        for (to, d) in passages.iter().enumerate() {
            let found = self.judged(&d.name);
            let mut added = 0;
            for link in found.map_or_default(links) {
                let Some(from) = passages.iter().position(|p| p.name == link.ground) else {
                    added += 1;
                    continue;
                };
                let bend = ARCS - 24.0 - 300.0 * (real(from.abs_diff(to)) / furthest).sqrt();
                let class = match (link.cited, link.used) {
                    (true, true) => "",
                    (true, false) => "unused",
                    (false, true) => "supplied",
                    (false, false) => "supplied unused",
                };
                let (start, end, tip) = (y(from) + 4.0, y(to) - 3.0, ARCS - 9.0);
                let _ = writeln!(
                    arcs,
                    "<g class=\"arc {class}\"><title>{} → {}</title><path d=\"M{ARCS} {start:.1} \
                     C{bend:.1} {start:.1} {bend:.1} {end:.1} {tip} {end:.1}\"/><path class=\"head\" \
                     d=\"M{ARCS} {end:.1} l-9 -4 v8 Z\"/></g>",
                    escape(&self.names.short(link.ground)),
                    escape(&self.names.short(&d.name))
                );
            }
            let mut text = match found {
                Some(m) => outcome_name(m.outcome).to_owned(),
                None => "premise".to_owned(),
            };
            if added > 0 {
                let _ = write!(text, ", + {added} added");
            }
            let mark = match found.map(|m| m.outcome) {
                None => "·",
                Some(Outcome::Verified) => "✓",
                Some(Outcome::Unresolved | Outcome::NotJudged) => "○",
                Some(Outcome::UnwarrantedInScope | Outcome::RejectedStep) => "✗",
            };
            let label = format!(
                "<text x=\"{:.0}\" y=\"{:.1}\">{mark} <tspan class=\"name\">{}</tspan> {text}</text>",
                ARCS + 6.0,
                y(to) + 4.0,
                escape(&self.names.short(&d.name)),
            );
            let _ = writeln!(labels, "{}", self.linked(&d.name, &label));
        }
        let height = ROW * real(passages.len());
        format!(
            "<svg role=\"group\" aria-label=\"Dependencies between passages\" width=\"{WIDTH}\" \
             height=\"{height}\" viewBox=\"0 0 {WIDTH} {height}\">\n{arcs}{labels}</svg>\n"
        )
    }

    fn row(&self, d: &'a Declaration) -> String {
        let locator = d.sources.first().map_or("", |q| &q.locator);
        let mut row = format!("<tr><td>{}<br>{}</td>", self.link(&d.name), escape(locator));
        if let Some(m) = self.judged(&d.name) {
            let _ = write!(row, "<td>{}</td><td>", code(outcome_name(m.outcome)));
            for o in self.evidence(m) {
                let e = o.evidence;
                let _ = write!(
                    row,
                    "{} ({}): {}<br>",
                    self.link(&e.name),
                    attempt_name(e.attempt),
                    if e.attempt == Attempt::Accepted && !e.used.is_empty() {
                        let used = e.used.iter().map(|u| {
                            let added = self.index.get(u.ground.as_str());
                            let added = added.is_some_and(|d| is_commitment(d));
                            let kind = if added { " (added by the editor)" } else { "" };
                            self.link(&u.ground) + kind
                        });
                        format!("uses {}", joined(used))
                    } else {
                        "no ground in a checked proof".to_owned()
                    }
                );
            }
            let unused = links(m).into_iter().filter(|l| l.cited && !l.used);
            let unused: Vec<_> = unused.map(|l| self.link(l.ground)).collect();
            if !unused.is_empty() {
                let _ = write!(row, "Cited, but not used: {}", joined(unused));
            }
            row += "</td>";
        } else {
            row += "<td>premise</td><td></td>";
        }
        let _ = write!(row, "<td>{}</td></tr>", joined(self.dependents(&d.name)));
        row
    }

    /// The derivations that use a ground, and the claims that only cite it.
    fn dependents(&self, name: &str) -> Vec<String> {
        let mut found = vec![];
        for m in &self.report.moves {
            let uses = m.evidence.iter();
            let uses = uses.filter(|e| e.used.iter().any(|u| u.ground == name));
            let uses: Vec<_> = uses.map(|e| self.link(&e.name)).collect();
            if !uses.is_empty() {
                found.push(format!("{} by {}", self.link(&m.claim), uses.join(" and ")));
            } else if m.from.iter().any(|g| g.name == name) {
                found.push(format!("{} (only cites it)", self.link(&m.claim)));
            }
        }
        found
    }

    /// What depends on a ground, as a field of its description.
    pub(super) fn dependents_field(&self, name: &str) -> String {
        let found = self.dependents(name);
        if found.is_empty() {
            return String::new();
        }
        field("What depends on it", &joined(found))
    }

    /// Every application of a rule, once for each step, however many claims depend on it.
    fn applied(&self, rule: &str) -> Vec<Applied<'a>> {
        let offered = self.report.moves.iter().flat_map(|m| self.evidence(m));
        let applied = offered.map(|offered| {
            let steps: &'a [Step] = match &offered.declaration.role {
                Role::Derivation { steps, .. } => steps,
                _ => &[],
            };
            let applies =
                |s: &&Step| matches!(&s.reason, Reason::Rule { rule: r, .. } if r == rule);
            let steps = steps.iter().filter(applies).map(|s| s.id.as_str());
            let steps = steps.collect();
            Applied { offered, steps }
        });
        applied.filter(|a| !a.steps.is_empty()).collect()
    }

    fn rules(&self) -> String {
        let count = |all: &[Applied]| all.iter().map(|a| a.steps.len()).sum::<usize>();
        let rules = self.rule_names();
        let found: Vec<_> = rules
            .iter()
            .map(|rule| {
                let applied = self.applied(rule).into_iter();
                applied.partition::<Vec<_>, _>(|a| a.offered.evidence.attempt == Attempt::Accepted)
            })
            .collect();
        let most = found.iter().map(|(a, _)| count(a)).max().unwrap_or(0);
        let (mut rows, mut items) = (String::new(), String::new());
        for (n, (rule, (accepted, others))) in rules.iter().zip(&found).enumerate() {
            let total = count(accepted);
            let enabled = if self.report.enabled_rules.iter().any(|r| r == rule) {
                ""
            } else {
                " (not enabled)"
            };
            let _ = writeln!(
                rows,
                "<tr id=\"rule-{0}-row\"><td><a href=\"#rule-{0}\">{1}</a>{enabled}</td>\
                 <td><span class=\"bar\" style=\"width: {2:.1}%\"></span></td><td>{total}</td>\
                 <td>{3}</td></tr>",
                n + 1,
                code(rule),
                100.0 * real(total) / real(most.max(1)),
                count(others)
            );
            let mut body = format!("<p>Applications in accepted derivations: {total}</p>\n");
            body += &self.applications(accepted);
            if !others.is_empty() {
                let _ = writeln!(
                    body,
                    "<p>In attempts that did not check, and not in the total: {}</p>",
                    count(others)
                );
                body += &self.applications(others);
            }
            items += &item("rule", n, &format!("Rule {}", code(rule)), &body);
        }
        format!(
            "<h2 id=\"rules\">Rules of the reconstruction</h2>\n\
             <p>How often the accepted derivations apply each enabled rule. Each step counts once. \
             The rules belong to this reconstruction, not to the author of the text.</p>\n\
             <div class=\"wide\">\n<table class=\"bars\">\n<tr><th>Rule</th><th></th>\
             <th>Accepted</th><th>In attempts that did not check</th></tr>\n{rows}</table>\n</div>\n\
             {items}"
        )
    }

    fn applications(&self, all: &[Applied]) -> String {
        let mut rows = String::new();
        for Applied { offered: o, steps } in all {
            let locator = o.claim.sources.first().map_or("", |q| &q.locator);
            let steps = steps.iter().map(|id| match o.lean_line("step", id) {
                Some((anchor, line)) => {
                    format!("{} (<a href=\"#{anchor}\">Lean {line}</a>)", o.step(id))
                }
                None => o.step(id),
            });
            let _ = writeln!(
                rows,
                "<li>{} {}, {} ({}), {}: {}</li>",
                self.link(&o.claim.name),
                escape(locator),
                self.link(&o.evidence.name),
                attempt_name(o.evidence.attempt),
                steps.len(),
                joined(steps)
            );
        }
        if rows.is_empty() {
            return rows;
        }
        format!("<ul>\n{rows}</ul>\n")
    }
}
