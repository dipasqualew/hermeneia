//! Writes the page. It has no script and loads nothing. Every selection is a link within the page,
//! so the browser's Back button returns along the way the reader came.
//!
//! Text from the report goes through [`escape`]. Anchors are numbers, never names from the report.

use std::fmt::Write;

use super::saved::{
    Atom, Claim, Content, Diagnostic, Failure, Hermeneutic, Narration, Reconstruction,
    Relationship, Saved,
};
use super::visible;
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
        Content::Narration(narration) => narration_parts(narration),
        Content::Reconstruction(reconstruction) => reconstruction_parts(reconstruction),
        Content::Failure(failure) => failure_parts(failure, &report.status),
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
         <style>\n{STYLE}</style>\n\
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
    let moves = moves(&narration.relationships);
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
        atoms.iter().map(|atom| {
            let words = atom.source.as_deref().map_or_else(
                || code(&atom.expression.to_string()),
                |source| format!("<q dir=\"auto\">{}</q>", escape(source)),
            );
            (escape(&atom.id), words)
        }),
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
    for (n, atom) in atoms.iter().enumerate() {
        results += &item(
            "atom",
            n,
            &format!("Atom {}", escape(&atom.id)),
            &atom_body(atom),
        );
    }
    for (n, group) in moves.iter().enumerate() {
        results += &item(
            "move",
            n,
            &format!("Move {}", move_name(group[0])),
            &move_body(group, atoms),
        );
    }
    (about, results)
}

/// The relationships of each directed pair, in the order of the report.
fn moves(relationships: &[Relationship]) -> Vec<Vec<&Relationship>> {
    let mut moves: Vec<Vec<&Relationship>> = vec![];
    for relationship in relationships {
        let pair = (&relationship.from, &relationship.to);
        match moves.iter_mut().find(|m| (&m[0].from, &m[0].to) == pair) {
            Some(group) => group.push(relationship),
            None => moves.push(vec![relationship]),
        }
    }
    moves
}

fn move_name(relationship: &Relationship) -> String {
    format!(
        "{} → {}",
        escape(&relationship.from),
        escape(&relationship.to)
    )
}

fn atom_body(atom: &Atom) -> String {
    let words = atom.source.as_deref().map_or_else(
        || "<p>The program quotes no words for this atom.</p>\n".to_owned(),
        quotation,
    );
    format!(
        "{words}<dl>\n{}{}</dl>\n",
        field("Expression", &code(&atom.expression.to_string())),
        field("In the program", &place(None, atom.span))
    )
}

fn move_body(group: &[&Relationship], atoms: &[Atom]) -> String {
    let mut body = String::new();
    for (role, id) in [("From", &group[0].from), ("To", &group[0].to)] {
        let endpoint = match atoms.iter().position(|atom| atom.id == *id) {
            Some(n) => format!(
                "<p>{role} <a href=\"#atom-{}\">{}</a></p>\n{}",
                n + 1,
                escape(id),
                atoms[n].source.as_deref().map_or_else(
                    || format!("<p>{}</p>\n", code(&atoms[n].expression.to_string())),
                    quotation
                )
            ),
            None => format!(
                "<p>{role} {}, which is not in this report.</p>\n",
                escape(id)
            ),
        };
        body += &endpoint;
    }
    for relationship in group {
        body += "<dl>\n";
        body += &field("Outcome", &code(&relationship.kind));
        if let Some(rule) = &relationship.rule {
            body += &field("Rule", &code(rule));
        }
        if let Some(reason) = &relationship.reason {
            body += &field("Reason", &escape(reason));
        }
        body += "</dl>\n";
    }
    body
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

fn diagnostics(found: &[Diagnostic]) -> String {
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
fn place(module: Option<&str>, span: Span) -> String {
    let at = format!("line {}, column {}", span.line, span.column);
    match module {
        Some(module) => format!("{} {at}", code(module)),
        None => at,
    }
}

/// An ordered list of links to items. Each row is the place that its item returns to.
fn list(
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

fn item(kind: &str, n: usize, title: &str, body: &str) -> String {
    let n = n + 1;
    format!(
        "<section class=\"item\" id=\"{kind}-{n}\">\n<h3>{title}</h3>\n{body}\
         <p><a href=\"#{kind}-{n}-row\">Back to the list</a></p>\n</section>\n"
    )
}

/// `value` is HTML.
fn field(name: &str, value: &str) -> String {
    format!("<dt>{name}</dt>\n<dd>{value}</dd>\n")
}

fn names(names: &[String]) -> String {
    if names.is_empty() {
        return "None".to_owned();
    }
    let names: Vec<_> = names.iter().map(|name| code(name)).collect();
    names.join(", ")
}

fn quotation(text: &str) -> String {
    format!("<blockquote dir=\"auto\">{}</blockquote>\n", escape(text))
}

fn code(text: &str) -> String {
    format!("<code>{}</code>", escape(text))
}

/// `text` as HTML that shows it and does nothing else, in an element or a quoted attribute.
fn escape(text: &str) -> String {
    visible(text)
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
