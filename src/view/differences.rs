//! The page that compares two reports from `check`. What differs comes from [`compare`], and nothing
//! is judged again here. Both reports follow in full, with anchors of their own, so that each
//! difference can lead to its evidence and each claim to the same claim on the other side.
//!
//! [`compare`]: crate::modules::compare::compare

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::claims::{Page, Side, joined};
use super::html::{
    code, diagnostics, document, escape, field, item, list, names, quotation, status,
};
use super::saved::{Claim, Content, Reconstruction, Saved};
use crate::modules::compare::{Comparison, Difference, Sides, Support};

pub(super) const BEFORE: Side = Side {
    name: "Before",
    anchor: "before-",
};
pub(super) const AFTER: Side = Side {
    name: "After",
    anchor: "after-",
};

/// The page for two reports and what [`compare`](crate::modules::compare::compare) found in them.
/// `files` are the names to show.
///
/// # Errors
/// Returns a message if a report is not one that was compared.
pub fn page(
    comparison: &Comparison,
    reports: [&Saved; 2],
    files: [&str; 2],
) -> Result<String, String> {
    let view = Differences {
        comparison,
        before: Page::new(reconstruction(reports[0])?, Some(BEFORE)),
        after: Page::new(reconstruction(reports[1])?, Some(AFTER)),
    };
    let mut about = String::new();
    for (side, page, file) in [
        (BEFORE, &view.before, files[0]),
        (AFTER, &view.after, files[1]),
    ] {
        about += &field(
            side.name,
            &format!(
                "<a href=\"#{}report\">{}</a>, entry module {}",
                side.anchor,
                escape(file),
                code(&page.report.library.entry)
            ),
        );
    }
    about += &field(
        "Scope",
        "What supports each claim in the two reports. A claim can keep its outcome while its \
         grounds change. The comparison does not say which reading is better.",
    );

    let mut results = view.commitments() + &view.claims()?;
    let notes = (
        view.switches(&view.after, AFTER),
        view.switches(&view.before, BEFORE),
    );
    let Differences {
        mut before,
        mut after,
        ..
    } = view;
    before.notes = notes.0;
    after.notes = notes.1;
    for (side, page, report, file) in [
        (BEFORE, before, reports[0], files[0]),
        (AFTER, after, reports[1], files[1]),
    ] {
        let _ = write!(
            results,
            "<h2 id=\"{}report\">{}: {}</h2>\n<dl>\n{}{}</dl>\n{}",
            side.anchor,
            side.name,
            escape(file),
            status(report),
            page.about(),
            page.results()
        );
    }
    let title = format!("{} compared with {}", escape(files[0]), escape(files[1]));
    Ok(document(&title, "", &about, &results))
}

fn reconstruction(report: &Saved) -> Result<&Reconstruction, String> {
    match &report.content {
        Content::Reconstruction(reconstruction) => Ok(reconstruction),
        _ => Err("only reports from `check` can be compared".to_owned()),
    }
}

struct Differences<'a> {
    comparison: &'a Comparison<'a>,
    before: Page<'a>,
    after: Page<'a>,
}

/// The claim called `name` and its place in the report.
fn find<'a>(page: &Page<'a>, name: &str) -> Result<(usize, &'a Claim), String> {
    let mut claims = page.report.claims.iter().enumerate();
    claims
        .find(|(_, claim)| claim.name == name)
        .ok_or_else(|| format!("a report has no claim {name}"))
}

/// The outcomes, and whether the grounds alone changed.
fn outcomes(difference: &Difference) -> String {
    let Sides { before, after } = &difference.outcome;
    if before == after {
        format!("{} in both, on changed grounds", code(before))
    } else {
        format!("{} → {}", code(before), code(after))
    }
}

fn change_link(claim: usize, n: usize, changes: &[Support]) -> String {
    let change = &changes[n];
    format!(
        "<a href=\"#change-{}-{}\">{}</a>, {}",
        claim + 1,
        n + 1,
        escape(&change.result),
        change.change.unwrap_or_default()
    )
}

impl<'a> Differences<'a> {
    fn sides(&self) -> [(Side, &Page<'a>); 2] {
        [(BEFORE, &self.before), (AFTER, &self.after)]
    }

    /// A link to the differences of a claim, if it has any.
    fn difference(&self, name: &str) -> Option<String> {
        let mut claims = self.comparison.claims.iter();
        let n = claims.position(|d| d.claim == name)?;
        Some(format!(
            "<a href=\"#difference-{}\">{}</a>",
            n + 1,
            code(name)
        ))
    }

    /// Links to changed commitments, each on the side that enables it.
    fn because(&self, names: &BTreeSet<&str>) -> String {
        joined(names.iter().map(|name| {
            if self.comparison.commitments.lost.contains(name) {
                self.before.link(name)
            } else {
                self.after.link(name)
            }
        }))
    }

    /// The assumptions that one reading alone enables, with the claims that each affects.
    fn commitments(&self) -> String {
        let commitments = &self.comparison.commitments;
        let mut body = "<h2>Changed commitments</h2>\n<dl>\n".to_owned();
        for (title, names, page) in [
            ("Lost, enabled only before", &commitments.lost, &self.before),
            ("Added, enabled only after", &commitments.added, &self.after),
        ] {
            let mut rows = String::new();
            for name in names {
                let affected = self.comparison.claims.iter();
                let affected = affected.filter(|d| d.because.contains(name));
                let affected: Vec<_> = affected.filter_map(|d| self.difference(d.claim)).collect();
                let effect = if affected.is_empty() {
                    "explains no change".to_owned()
                } else {
                    format!("behind the change to {}", affected.join(", "))
                };
                let _ = writeln!(rows, "<li>{}: {effect}</li>", page.link(name));
            }
            let value = if rows.is_empty() {
                "None".to_owned()
            } else {
                format!("<ul>\n{rows}</ul>")
            };
            body += &field(title, &value);
        }
        body + "</dl>\n"
    }

    fn claims(&self) -> Result<String, String> {
        let claims = &self.comparison.claims;
        let mut body = list(
            "Differences",
            "difference",
            "No differences. Every claim has the same outcome and the same supports in both \
             reports.",
            claims.iter().map(|d| (escape(d.claim), outcomes(d))),
        );
        let same = self.before.report.claims.len().saturating_sub(claims.len());
        if !claims.is_empty() && same > 0 {
            let _ = writeln!(
                body,
                "<p>Claims with the same outcome and supports in both reports: {same}.</p>"
            );
        }
        for (n, d) in claims.iter().enumerate() {
            let title = format!("Difference in {}", escape(d.claim));
            body += &item("difference", n, &title, &self.described(n, d)?);
        }
        Ok(body)
    }

    fn described(&self, n: usize, d: &Difference) -> Result<String, String> {
        let mut body = d.source.map_or_default(quotation);
        body += "<dl>\n";
        if let Some(proposition) = d.demonstrates {
            body += &field("Demonstrates", &self.before.link(proposition));
        }
        for (side, page) in self.sides() {
            let (_, claim) = find(page, d.claim)?;
            let mut value = format!("{} {}", page.link(d.claim), code(&claim.outcome));
            if claim.warrants.is_empty() {
                value += ". It has no warrant here.";
                if let Some(reason) = &claim.reason {
                    let _ = write!(value, " Reason: {}", escape(reason));
                }
                if !claim.diagnostics.is_empty() {
                    value += "\n";
                    value += &diagnostics(&claim.diagnostics);
                }
            }
            body += &field(side.name, &value);
        }
        body += &field("Changed commitments behind this", &self.because(&d.because));
        body += "</dl>\n<h4>Changed supports</h4>\n";
        if d.changes.is_empty() {
            body += "<p>None. Neither report has a route to the target, so no support was lost or \
                     added. The checker came to a different end on the way, for the reasons \
                     above.</p>\n";
        }
        for (i, change) in d.changes.iter().enumerate() {
            let kind = match change.change {
                Some("lost") => "Lost",
                Some("added") => "Added",
                _ => "Changed",
            };
            let _ = write!(
                body,
                "<div class=\"fact\" id=\"change-{}-{}\">\n<h5>{kind}: {}</h5>\n<dl>\n{}</dl>\n\
                 </div>\n",
                n + 1,
                i + 1,
                code(&change.result),
                self.change((n, d), change)?
            );
        }
        body += "<h4>Unchanged warrants</h4>\n";
        if d.unchanged_warrants.is_empty() {
            body += "<p>None.</p>\n";
        }
        for warrant in &d.unchanged_warrants {
            body += "<dl>\n";
            body += &self.support(d.claim, warrant)?;
            body += "</dl>\n";
        }
        Ok(body)
    }

    /// The support, and where to find it in each report.
    fn support(&self, claim: &str, support: &Support) -> Result<String, String> {
        // Only the report that has the support is sure to declare what it uses.
        let page = if support.sides.before.is_some() {
            &self.before
        } else {
            &self.after
        };
        let by = support.declaration.map_or_else(
            || "a hypothesis".to_owned(),
            |name| format!("the {} {}", escape(support.via), page.link(name)),
        );
        let mut fields = field("Support", &format!("{} by {by}", code(&support.result)));
        let bindings = support.bindings.iter().map(|(p, v)| format!("{p} = {v}"));
        fields += &field("Bindings", &names(&bindings.collect::<Vec<_>>()));
        fields += &field("Required premises", &names(&support.requires));
        for ((side, page), found) in self
            .sides()
            .into_iter()
            .zip([&support.sides.before, &support.sides.after])
        {
            let (n, claim) = find(page, claim)?;
            let value = if let Some(found) = found {
                let standing = if found.verified {
                    "verified"
                } else {
                    "not verified, because it relies on a claim that is not"
                };
                let target = if claim.warrants.contains(&found.fact) {
                    ". This is a warrant for the target."
                } else {
                    ""
                };
                format!(
                    "{}, line {}, {standing}{target}",
                    page.fact_link(n, claim, found.fact),
                    found.line
                )
            } else {
                format!(
                    "This support is missing. The claim is not: {} is {}.",
                    page.link(&claim.name),
                    code(&claim.outcome)
                )
            };
            fields += &field(side.name, &value);
        }
        Ok(fields)
    }

    fn change(&self, (n, d): (usize, &Difference), change: &Support) -> Result<String, String> {
        let mut fields = self.support(d.claim, change)?;
        if let (Some(before), Some(after)) = (&change.sides.before, &change.sides.after) {
            let (a, b) = (before.rests_on, after.rests_on);
            for (title, a, b) in [
                ("Assumptions it rests on", &a.assumptions, &b.assumptions),
                ("Claims it waits for", &a.unresolved, &b.unresolved),
            ] {
                let lost: Vec<_> = a.difference(b).map(|name| self.before.link(name)).collect();
                let added: Vec<_> = b.difference(a).map(|name| self.after.link(name)).collect();
                let mut parts = vec![];
                if !lost.is_empty() {
                    parts.push(format!("only before: {}", lost.join(", ")));
                }
                if !added.is_empty() {
                    parts.push(format!("only after: {}", added.join(", ")));
                }
                if parts.is_empty() {
                    parts.push("the same in both".to_owned());
                }
                fields += &field(title, &parts.join("; "));
            }
        }
        fields += &field(
            "Changed commitments behind this",
            &self.because(&change.because),
        );
        Ok(fields + &field("Follow the change", &self.causes(n, d, change)))
    }

    /// One step back towards the commitment responsible.
    fn causes(&self, n: usize, d: &Difference, change: &Support) -> String {
        let mut rows = vec![];
        let commitments = &self.comparison.commitments;
        if let Some(name) = change.declaration {
            // An assumption that both readings enable can lose a premise, but is not the cause.
            let starts = match change.change {
                Some("lost") if commitments.lost.contains(name) => {
                    Some((&self.before, "only the reading before enables it"))
                }
                Some("added") if commitments.added.contains(name) => {
                    Some((&self.after, "only the reading after enables it"))
                }
                _ => None,
            };
            if let Some((page, why)) = starts {
                rows.push(format!("It starts here, with {}: {why}.", page.link(name)));
            }
        }
        // Numbers of one report are only ever looked up among the facts of that report.
        let mut premises = BTreeSet::new();
        for side in [
            |support: &Support| {
                support
                    .sides
                    .before
                    .as_ref()
                    .map(|s| (s.fact, s.inputs.concat()))
            },
            |support: &Support| {
                support
                    .sides
                    .after
                    .as_ref()
                    .map(|s| (s.fact, s.inputs.concat()))
            },
        ] {
            let inputs = side(change).map_or_default(|(_, inputs)| inputs);
            premises.extend(
                (0..d.changes.len()).filter(|&i| {
                    side(&d.changes[i]).is_some_and(|(fact, _)| inputs.contains(&fact))
                }),
            );
        }
        for i in premises {
            let link = change_link(n, i, &d.changes);
            rows.push(format!("A support for a required premise: {link}"));
        }
        if change.via == "claim"
            && change.change == Some("changed")
            && let Some(name) = change.declaration
            && let Some(earlier) = self.comparison.claims.iter().find(|e| e.claim == name)
            && !earlier.changes.is_empty()
            && let Some(link) = self.difference(name)
        {
            rows.push(format!(
                "The earlier claim that it applies: {link}, {}",
                outcomes(earlier)
            ));
        }
        if rows.is_empty() {
            return "No earlier difference is on a route to the target. Compare the required \
                    premises at the facts above."
                .to_owned();
        }
        format!("<ul>\n<li>{}</li>\n</ul>", rows.join("</li>\n<li>"))
    }

    /// For each claim, how to get to the same claim in `other` and to its differences.
    fn switches(&self, other: &Page<'a>, side: Side) -> BTreeMap<&'a str, String> {
        let claims = other.report.claims.iter();
        claims
            .map(|claim| {
                let difference = self.difference(&claim.name).map_or_else(
                    || "The outcome and supports are the same in both reports.".to_owned(),
                    |link| format!("What differs: {link}"),
                );
                let switch = format!(
                    "<p>Switch to {}: {} {}. {difference}</p>\n",
                    side.name.to_lowercase(),
                    other.link(&claim.name),
                    code(&claim.outcome)
                );
                (claim.name.as_str(), switch)
            })
            .collect()
    }
}
