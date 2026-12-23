//! The packet for typed reconstructions: what a model needs to propose modules that `resolve` and
//! `verify` read, under one calculus (E15-01).
//!
//! Only the enabled rules are named, in the instructions and in the worked example alike. Senses are
//! listed without what uses or quotes them, so that no reconstruction beside them is given away.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::packet::fenced;
use crate::modules::typed::Rule;
use crate::modules::typed::vocabulary::Sense;

const TEMPLATE: &str = include_str!("typed_packet.md");

/// The rules that the derivation in the worked example applies.
const EXAMPLE_RULES: [&str; 2] = ["everyElim", "impliesElim"];

/// The packet for `calculus` with the `enabled` rules, as Markdown. Senses that the calculus may not
/// use are left out.
#[must_use]
pub fn typed_packet(calculus: &str, enabled: &[&Rule], senses: &[Sense]) -> String {
    let mut selection = format!("hermeneutic {calculus}");
    let mut rules = String::from("| Reason | What it licenses |\n| - | - |");
    for rule in enabled {
        let _ = write!(selection, "\nenable {}", rule.name);
        let _ = write!(rules, "\n| `{}` | {} |", rule.form(), rule.licenses);
    }
    if enabled.is_empty() {
        "No rule is enabled, so a derivation can only repeat a ground.".clone_into(&mut rules);
    }
    let available: Vec<_> = senses
        .iter()
        .filter(|sense| {
            let permitted = sense.permitted_under.as_ref();
            permitted.is_none_or(|allowed| allowed.contains(&calculus))
        })
        .collect();

    let has = |name: &str| enabled.iter().any(|rule| rule.name == name);
    let derives = EXAMPLE_RULES.iter().all(|name| has(name));
    let mut text = TEMPLATE.to_owned();
    for (name, keep) in [
        ("suppositions", enabled.iter().any(|rule| rule.discharges)),
        ("derivation", derives),
        ("no derivation", !derives),
        ("senses", !available.is_empty()),
        ("no senses", available.is_empty()),
    ] {
        text = part(&text, name, keep);
    }
    // The senses go in last, so that a note among them is never taken for a placeholder.
    text.replace("{{calculus}}", calculus)
        .replace("{{selection}}", &selection)
        .replace("{{rules}}", &rules)
        .replace("{{vocabulary}}", &fenced(&vocabulary(&available)))
}

/// Keeps or drops the lines between `{{#NAME}}` and `{{/NAME}}`, wherever they occur.
fn part(text: &str, name: &str, keep: bool) -> String {
    let (open, close) = (format!("{{{{#{name}}}}}\n"), format!("{{{{/{name}}}}}\n"));
    let mut pieces = text.split(open.as_str());
    let mut out = pieces.next().unwrap_or_default().to_owned();
    for piece in pieces {
        let (inside, after) = piece.split_once(&close).expect("the part is closed");
        if keep {
            out += inside;
        }
        out += after;
    }
    out
}

/// The senses by module, each with the imports that naming its types takes.
fn vocabulary(senses: &[&Sense]) -> String {
    let mut modules: BTreeMap<&str, Vec<&Sense>> = BTreeMap::new();
    for sense in senses {
        let module = sense.location.module.as_str();
        modules.entry(module).or_default().push(sense);
    }
    let home: BTreeMap<_, _> = senses
        .iter()
        .map(|sense| (sense.id, sense.location.module.as_str()))
        .collect();
    let mut text = String::new();
    for (module, senses) in modules {
        if !text.is_empty() {
            text.push('\n');
        }
        let needed: BTreeSet<_> = senses
            .iter()
            .flat_map(|sense| sense.depends_on)
            .filter_map(|name| home.get(name.as_str()))
            .filter(|other| **other != module)
            .collect();
        let _ = writeln!(text, "import {module}");
        for other in needed {
            let _ = writeln!(
                text,
                "  also import {other} to name what these are built from"
            );
        }
        for sense in senses {
            let _ = writeln!(text, "  {} {}", sense.role, sense.signature);
            if let Some(definition) = &sense.definition {
                let _ = writeln!(text, "    stands for: {definition}");
            }
            if let Some(note) = sense.note {
                let _ = writeln!(text, "    note: {note}");
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_kept_or_dropped_everywhere() {
        let text = "a\n{{#x}}\nb\n{{/x}}\nc\n{{#x}}\nd\n{{/x}}\n";
        assert_eq!(part(text, "x", true), "a\nb\nc\nd\n");
        assert_eq!(part(text, "x", false), "a\nc\n");
    }
}
