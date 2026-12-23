//! Writes the page. It has no script and loads nothing. Every selection is a link within the page,
//! so the browser's Back button returns along the way the reader came.
//!
//! Text from the report goes through [`escape`]. Anchors are numbers, never names from the report.

use std::fmt::Write;

use super::saved::{
    Atom, Claim, Content, Diagnostic, Failure, Hermeneutic, Narration, Reconstruction,
    Relationship, Saved,
};
use super::{verdict, visible};
use crate::report::json::Span;

const STYLE: &str = "\
:root { color-scheme: light dark; }
body { font: 1rem/1.5 system-ui, sans-serif; max-width: 52rem; margin: 2rem auto; padding: 0 1rem; }
code { overflow-wrap: anywhere; }
dt { font-weight: bold; }
dd { margin: 0 0 .5rem 1rem; }
blockquote { margin: .5rem 0; padding-left: 1rem; border-left: 3px solid; white-space: pre-wrap; }
li { padding: .15rem .3rem; }
section.item { border-top: 1px solid; padding: 0 .75rem .75rem; }
:target { outline: 3px solid Highlight; }
";

/// The page for a report. `file` is the name to show for it.
#[must_use]
pub fn page(report: &Saved, file: &str) -> String {
    let (about, results) = match &report.content {
        Content::Verification(verification) => verdict::parts(verification),
        Content::Narration(narration) => narration_parts(narration),
        Content::Reconstruction(reconstruction) => reconstruction_parts(reconstruction),
        Content::Failure(failure) => failure_parts(failure, &report.status),
    };
    let extra = match &report.content {
        Content::Verification(_) => verdict::STYLE,
        _ => "",
    };
    let file = escape(file);
    let status = field("Status", &status(report));
    format!(
        "<!DOCTYPE html>\n\
         <html lang=\"en\">\n\
         <head>\n\
         <meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; \
         style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\">\n\
         <meta name=\"viewport\" content=\"width=device-width\">\n\
         <title>{file} · Hermeneia</title>\n\
         <style>\n{STYLE}{extra}</style>\n\
         </head>\n\
         <body>\n\
         <h1>{file}</h1>\n\
         <dl>\n{status}{about}</dl>\n\
         {results}</body>\n\
         </html>\n"
    )
}

fn status(report: &Saved) -> String {
    let meaning = match (&report.content, report.status.as_str()) {
        (Content::Narration(_), _) => {
            "The narration compiled. This does not mean that its moves are licensed."
        }
        (Content::Reconstruction(_), "compiled") => {
            "The reconstruction was checked. This does not mean that its claims are verified."
        }
        (Content::Reconstruction(_), _) => {
            "This report is partial. Circular evidence was rejected, and the rest was checked."
        }
        (Content::Verification(_), "checked") => {
            "Lean judged the evidence. This does not mean that the claims are verified."
        }
        (Content::Verification(_), _) => {
            "Lean could not be run or failed. The claims concerned have no verdict."
        }
        (_, "syntax_error") => "The source could not be parsed, so nothing was assessed.",
        (_, "hermeneutic_mismatch") => {
            "The program names another reading or version, so nothing was assessed."
        }
        (_, "hermeneutic_error") => "The reading has an error, so nothing was assessed.",
        (_, "declaration_error") => "A module has an error, so nothing was assessed.",
        (_, "read_error") => "A file could not be read, so nothing was assessed.",
        _ => "The compiler failed. This says nothing about the program.",
    };
    format!("{}. {meaning}", code(&report.status))
}

fn narration_parts(narration: &Narration) -> (String, String) {
    let atoms = &narration.atoms;
    let moves = moves(narration);
    let about = reading(&narration.hermeneutic)
        + &field(
            "Scope",
            &format!(
                "{}. Each atom is assessed with the next one only.",
                code(&narration.scope)
            ),
        );

    let mut results = diagnostics_section(&narration.diagnostics);
    results += &list(
        "Atoms",
        "atom",
        "The report has no atoms.",
        atoms.iter().map(|atom| (escape(&atom.id), words(atom))),
    );
    results += &list(
        "Moves",
        "move",
        "The report has no moves.",
        moves.iter().map(|group| {
            let kinds: Vec<_> = group.iter().map(|r| code(&r.kind)).collect();
            (move_name(group[0]), kinds.join(", "))
        }),
    );
    results += &unassessed_section(atoms);
    for (n, atom) in atoms.iter().enumerate() {
        results += &item(
            "atom",
            n,
            &format!("Atom {}", escape(&atom.id)),
            &(atom_body(atom, &narration.diagnostics) + &moves_of(&atom.id, &moves)),
        );
    }
    for (n, group) in moves.iter().enumerate() {
        results += &item(
            "move",
            n,
            &format!("Move {}", move_name(group[0])),
            &move_body(group, narration),
        );
    }
    (about, results)
}

/// The relationships of each directed pair. The pairs are in narrative order, and the relationships
/// of one pair in the order of the report, which is that of the rules (AS-17).
fn moves(narration: &Narration) -> Vec<Vec<&Relationship>> {
    let mut moves: Vec<Vec<&Relationship>> = vec![];
    for relationship in &narration.relationships {
        let pair = (&relationship.from, &relationship.to);
        match moves.iter_mut().find(|m| (&m[0].from, &m[0].to) == pair) {
            Some(group) => group.push(relationship),
            None => moves.push(vec![relationship]),
        }
    }
    let place = |id: &str| {
        let found = narration.atoms.iter().position(|atom| atom.id == id);
        found.unwrap_or(usize::MAX)
    };
    moves.sort_by_key(|group| (place(&group[0].from), place(&group[0].to)));
    moves
}

fn move_name(relationship: &Relationship) -> String {
    format!(
        "{} → {}",
        escape(&relationship.from),
        escape(&relationship.to)
    )
}

/// The pairs outside the scope, which follow from the order of the atoms (AS-4).
fn unassessed_section(atoms: &[Atom]) -> String {
    let mut rows = String::new();
    for (n, atom) in atoms.iter().enumerate() {
        let later: Vec<_> = (n + 2..atoms.len()).map(|m| atom_link(m, atoms)).collect();
        if !later.is_empty() {
            let _ = writeln!(
                rows,
                "<li>From {} to {}</li>",
                escape(&atom.id),
                later.join(", ")
            );
        }
    }
    let pairs = if rows.is_empty() {
        "<p>None. No two atoms are further apart than neighbours.</p>\n".to_owned()
    } else {
        format!(
            "<p>These atoms are not neighbours, so they are outside the scope and no rule was \
             tried. An unassessed pair is not a leap.</p>\n<ul>\n{rows}</ul>\n"
        )
    };
    format!(
        "<h2>Unassessed pairs</h2>\n{pairs}\
         <p>Moves go forward only. No later atom is assessed as a ground for an earlier one.</p>\n"
    )
}

fn atom_link(n: usize, atoms: &[Atom]) -> String {
    format!("<a href=\"#atom-{}\">{}</a>", n + 1, escape(&atoms[n].id))
}

/// A link to the atom called `id`, with its words. The report may name an atom it does not have.
fn atom_reference(id: &str, atoms: &[Atom]) -> String {
    match atoms.iter().position(|atom| atom.id == id) {
        Some(n) => format!("{} {}", atom_link(n, atoms), words(&atoms[n])),
        None => format!("{}, which is not in this report", escape(id)),
    }
}

/// The atom's quotation, or its expression when it has none, on one line.
fn words(atom: &Atom) -> String {
    atom.source.as_deref().map_or_else(
        || code(&atom.expression.to_string()),
        |source| format!("<q dir=\"auto\">{}</q>", escape(source)),
    )
}

/// What the passage says, then what the translator made of it.
fn atom_body(atom: &Atom, found: &[Diagnostic]) -> String {
    let source = atom.source.as_deref().map_or_else(
        || "<p>The program quotes no words for this atom.</p>\n".to_owned(),
        quotation,
    );
    let mut fields = String::new();
    if let Some(span) = &atom.source_span {
        fields += &field(
            "In the passage",
            &format!(
                "from character {} up to, but not including, {}, counted from 0",
                span.start, span.end
            ),
        );
    }
    if !atom.markers.is_empty() {
        let markers: Vec<_> = atom
            .markers
            .iter()
            .map(|marker| format!("<q dir=\"auto\">{}</q>", escape(marker)))
            .collect();
        fields += &field(
            "Inference markers",
            &format!(
                "{}. The report does not say which atom this refers to, and it does not affect \
                 the assessment.",
                markers.join(", ")
            ),
        );
    }
    fields += &field("Expression", &code(&atom.expression.to_string()));
    if !atom.uncertainties.is_empty() {
        let mut notes = String::new();
        for doubt in &atom.uncertainties {
            let _ = writeln!(
                notes,
                "<li>{}: {}</li>",
                escape(&doubt.about),
                escape(&doubt.note)
            );
        }
        fields += &field("Uncertainties", &format!("<ul>\n{notes}</ul>"));
    }
    // A warning about an atom has the span of that atom (AS-28).
    let warnings: Vec<_> = found
        .iter()
        .filter(|diagnostic| diagnostic.span == Some(atom.span))
        .collect();
    if !warnings.is_empty() {
        fields += &field("Warnings", &diagnostics(warnings));
    }
    fields += &field("In the program", &place(None, atom.span));
    format!("{source}<dl>\n{fields}</dl>\n")
}

/// Links to the moves that the atom called `id` is part of.
fn moves_of(id: &str, moves: &[Vec<&Relationship>]) -> String {
    let links: Vec<_> = moves
        .iter()
        .enumerate()
        .filter(|(_, group)| group[0].from == id || group[0].to == id)
        .map(|(n, group)| format!("<a href=\"#move-{}\">{}</a>", n + 1, move_name(group[0])))
        .collect();
    if links.is_empty() {
        return String::new();
    }
    format!("<p>Moves: {}</p>\n", links.join(", "))
}

fn move_body(group: &[&Relationship], narration: &Narration) -> String {
    let atoms = &narration.atoms;
    let mut body = String::new();
    for (role, id) in [("From", &group[0].from), ("To", &group[0].to)] {
        let endpoint = match atoms.iter().position(|atom| atom.id == *id) {
            Some(n) => format!(
                "<h4>{role} {}</h4>\n{}",
                atom_link(n, atoms),
                atom_body(&atoms[n], &narration.diagnostics)
            ),
            None => format!(
                "<h4>{role} {}</h4>\n<p>This atom is not in the report.</p>\n",
                escape(id)
            ),
        };
        body += &endpoint;
    }
    let _ = writeln!(
        body,
        "<h4>Assessment under {}</h4>",
        code(&narration.hermeneutic.id)
    );
    for relationship in group {
        body += "<dl>\n";
        body += &assessment(relationship, narration);
        body += "</dl>\n";
    }
    body
}

/// One warrant, or why there is none.
fn assessment(relationship: &Relationship, narration: &Narration) -> String {
    let references = |ids: &[String]| {
        let atoms: Vec<_> = ids
            .iter()
            .map(|id| atom_reference(id, &narration.atoms))
            .collect();
        atoms.join("<br>\n")
    };
    let kind = code(&relationship.kind);
    let mut fields = String::new();
    if let Some(name) = &relationship.rule {
        fields += &field("Kind", &kind);
        fields += &field("Rule", &code(name));
        let rules = &narration.hermeneutic.rules;
        if let Some(rule) = rules.iter().find(|rule| rule.name == *name) {
            let gloss = rule.gloss.as_deref();
            fields += &field("Gloss", &gloss.map_or_else(|| "None".to_owned(), escape));
            let pattern = format!("{} => {}", rule.premise, rule.conclusion);
            fields += &field("Condition", &code(&pattern));
        } else {
            fields += &field("Gloss", "The report does not describe this rule.");
        }
        let bindings: Vec<_> = relationship
            .bindings
            .iter()
            .map(|(variable, value)| format!("{variable} = {value}"))
            .collect();
        fields += &field("Bindings", &names(&bindings));
        fields += &field(
            "Supporting atoms",
            &references(&relationship.supporting_atoms),
        );
    } else {
        fields += &field("Outcome", &kind);
    }
    if !relationship.opaque_atoms.is_empty() {
        fields += &field("Opaque atoms", &references(&relationship.opaque_atoms));
    }
    if let Some(reason) = &relationship.reason {
        fields += &field("Reason", &escape(reason));
    }
    fields
}

fn reconstruction_parts(reconstruction: &Reconstruction) -> (String, String) {
    let about = field("Entry module", &code(&reconstruction.library.entry))
        + &field(
            "Enabled assumptions",
            &names(&reconstruction.enabled_assumptions),
        )
        + &field(
            "Scope",
            &format!(
                "{}. Only the steps written in a claim are checked.",
                code(&reconstruction.scope)
            ),
        );
    let claims = &reconstruction.claims;
    let mut results = diagnostics_section(&reconstruction.diagnostics);
    results += &list(
        "Claims",
        "claim",
        "The report has no claims.",
        claims
            .iter()
            .map(|claim| (escape(&claim.name), code(&claim.outcome))),
    );
    for (n, claim) in claims.iter().enumerate() {
        results += &item(
            "claim",
            n,
            &format!("Claim {}", escape(&claim.name)),
            &claim_body(claim),
        );
    }
    (about, results)
}

fn claim_body(claim: &Claim) -> String {
    let target = claim.target.as_ref().map_or_else(
        || "None. The statement was not translated.".to_owned(),
        |target| code(&target.to_string()),
    );
    let mut body = field("Outcome", &code(&claim.outcome)) + &field("Target", &target);
    if let Some(reason) = &claim.reason {
        body += &field("Reason", &escape(reason));
    }
    if !claim.diagnostics.is_empty() {
        body += &field("Diagnostics", &diagnostics(&claim.diagnostics));
    }
    format!("<dl>\n{body}</dl>\n")
}

fn failure_parts(failure: &Failure, status: &str) -> (String, String) {
    let about = match &failure.hermeneutic {
        Some(hermeneutic) => reading(hermeneutic),
        None if status == "hermeneutic_error" => field("Reading", "Not named in the report."),
        None => String::new(),
    };
    let about = about + &field("Scope", "None. Nothing was assessed.");
    (about, diagnostics_section(&failure.diagnostics))
}

fn reading(hermeneutic: &Hermeneutic) -> String {
    let mut about = code(&hermeneutic.id);
    if let Some(description) = &hermeneutic.description {
        about = format!("{about}. {}", escape(description));
    }
    field("Reading", &about)
        + &field("Version", &code(&hermeneutic.version))
        + &field("Disabled rules", &names(&hermeneutic.disabled_rules))
}

fn diagnostics_section(found: &[Diagnostic]) -> String {
    let body = if found.is_empty() {
        "<p>None.</p>\n".to_owned()
    } else {
        diagnostics(found)
    };
    format!("<h2>Diagnostics</h2>\n{body}")
}

pub(super) fn diagnostics<'a>(found: impl IntoIterator<Item = &'a Diagnostic>) -> String {
    let mut items = String::new();
    for diagnostic in found {
        let severity = diagnostic
            .severity
            .as_ref()
            .map_or_else(String::new, |severity| format!("{} ", escape(severity)));
        let at = diagnostic.span.map_or_else(
            || "with no location".to_owned(),
            |span| format!("at {}", place(diagnostic.module.as_deref(), span)),
        );
        let _ = write!(
            items,
            "<li>{severity}{} {at}: {}",
            code(&diagnostic.code),
            escape(&diagnostic.message)
        );
        if !diagnostic.rejected.is_empty() {
            items += "\n<ul>\n";
            for link in &diagnostic.rejected {
                let _ = writeln!(
                    items,
                    "<li>Rejected: {} → {} at {}</li>",
                    code(&link.from),
                    code(&link.to),
                    place(Some(&link.module), link.span)
                );
            }
            items += "</ul>\n";
        }
        items += "</li>\n";
    }
    format!("<ul>\n{items}</ul>\n")
}

/// A place in a module, or in the narration program.
pub(super) fn place(module: Option<&str>, span: Span) -> String {
    let at = format!("line {}, column {}", span.line, span.column);
    match module {
        Some(module) => format!("{} {at}", code(module)),
        None => at,
    }
}

/// An ordered list of links to items. Each row is the place that its item returns to.
pub(super) fn list(
    title: &str,
    kind: &str,
    empty: &str,
    rows: impl ExactSizeIterator<Item = (String, String)>,
) -> String {
    if rows.len() == 0 {
        return format!("<h2>{title}</h2>\n<p>{empty}</p>\n");
    }
    let mut items = String::new();
    for (n, (name, summary)) in rows.enumerate() {
        let n = n + 1;
        let _ = writeln!(
            items,
            "<li id=\"{kind}-{n}-row\"><a href=\"#{kind}-{n}\">{name}</a> {summary}</li>"
        );
    }
    format!("<h2>{title}</h2>\n<ol>\n{items}</ol>\n")
}

pub(super) fn item(kind: &str, n: usize, title: &str, body: &str) -> String {
    let n = n + 1;
    format!(
        "<section class=\"item\" id=\"{kind}-{n}\">\n<h3>{title}</h3>\n{body}\
         <p><a href=\"#{kind}-{n}-row\">Back to the list</a></p>\n</section>\n"
    )
}

/// `value` is HTML.
pub(super) fn field(name: &str, value: &str) -> String {
    format!("<dt>{name}</dt>\n<dd>{value}</dd>\n")
}

pub(super) fn names(names: &[String]) -> String {
    if names.is_empty() {
        return "None".to_owned();
    }
    let names: Vec<_> = names.iter().map(|name| code(name)).collect();
    names.join(", ")
}

pub(super) fn quotation(text: &str) -> String {
    format!("<blockquote dir=\"auto\">{}</blockquote>\n", escape(text))
}

pub(super) fn code(text: &str) -> String {
    format!("<code>{}</code>", escape(text))
}

/// `text` as HTML that shows it and does nothing else, in an element or a quoted attribute.
pub(super) fn escape(text: &str) -> String {
    visible(text)
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
