//! The index of senses in the page for a report from `verify`: what each one means, how to import
//! it and where the reading uses it. It has only what the report declares.

use std::fmt::Write;

use super::claims::joined;
use super::html::{code, escape, field};
use super::verdict::{Page, outcome_name};
use super::verified::{Attempt, Declaration, Role};
use crate::modules::typed::{Formula, Reason, Step, Term};

/// The predicates and subjects that a formula names itself, each once, in order.
fn named<'f>(f: &'f Formula, found: &mut Vec<&'f str>) {
    let mut add = |name: &'f str| {
        if !found.contains(&name) {
            found.push(name);
        }
    };
    match f {
        Formula::Holds { predicate, args } => {
            add(predicate);
            for arg in args {
                if let Term::Subject(name) = arg {
                    add(name);
                }
            }
        }
        Formula::And(a, b)
        | Formula::Implies {
            condition: a,
            result: b,
        } => {
            named(a, found);
            named(b, found);
        }
        Formula::Not(a) => named(a, found),
        Formula::Every(binder) | Formula::Some(binder) => named(&binder.body, found),
    }
}

fn names(f: &Formula, sense: &str) -> bool {
    let mut found = vec![];
    named(f, &mut found);
    found.contains(&sense)
}

/// A name such as `CausedFromOutside` as words, so that a search for a word finds it.
fn spaced(name: &str) -> String {
    let mut words = String::new();
    for c in name.chars() {
        if c.is_uppercase() && !words.is_empty() {
            words.push(' ');
        }
        words.extend(c.to_lowercase());
    }
    words
}

fn last(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

impl<'a> Page<'a> {
    /// The definitions, premises, commitments and claims whose formula names a sense.
    fn uses(&self, sense: &str) -> Vec<&'a Declaration> {
        let all = self.report.declarations();
        all.filter(|d| match &d.role {
            Role::Definition { formula, .. } => names(formula, sense),
            _ => d.stated().is_some_and(|f| names(f, sense)),
        })
        .collect()
    }

    /// The senses that a step names.
    pub(super) fn senses(&self, step: &Step) -> String {
        let mut found = vec![];
        named(&step.concludes, &mut found);
        joined(found.into_iter().map(|name| self.link(name)))
    }

    pub(super) fn sense_index(&self) -> String {
        let mut senses: Vec<_> = self
            .report
            .declarations()
            .filter(|d| {
                matches!(
                    d.role,
                    Role::Type
                        | Role::Subject { .. }
                        | Role::Primitive { .. }
                        | Role::Definition { .. }
                )
            })
            .collect();
        senses.sort_by_key(|d| (last(&d.name).to_lowercase(), &d.name));
        let mut rows = String::new();
        for d in senses {
            let uses = self.uses(&d.name);
            let uses = if matches!(d.role, Role::Type) {
                "in the types of other senses".to_owned()
            } else {
                joined(uses.iter().map(|u| self.link(&u.name)))
            };
            let _ = writeln!(
                rows,
                "<tr><td>{}<br>{}</td><td>{}<br>{}</td><td>{}</td><td>{uses}</td></tr>",
                self.link(&d.name),
                escape(&spaced(last(&d.name))),
                d.note.as_deref().map_or_default(escape),
                self.summary(d),
                code(&format!("import {}", d.location.module)),
            );
        }
        format!(
            "<h2 id=\"index\">Index of senses</h2>\n\
             <p>The types, subjects and predicates of this reading, in alphabetical order. Search \
             the page for a word of the text. Select a name for its uses, with the words quoted \
             and a checked step. Modules that start with <code>Std.</code> are the shared \
             library.</p>\n<div class=\"wide\">\n<table>\n<tr><th>Sense</th><th>Meaning</th>\
             <th>To use it</th><th>Used by</th></tr>\n{rows}</table>\n</div>\n"
        )
    }

    /// The uses of a sense with their words, as a field of its description.
    pub(super) fn uses_field(&self, sense: &str) -> String {
        let mut rows = String::new();
        for d in self.uses(sense) {
            let _ = write!(rows, "<li>{}", self.link(&d.name));
            if let Some(q) = d.sources.first() {
                let words = escape(&q.words);
                let _ = write!(rows, " {}: <q dir=\"auto\">{words}</q>", escape(&q.locator));
            }
            if let Some(m) = self.report.moves.iter().find(|m| m.claim == d.name) {
                let _ = write!(rows, " ({})", code(outcome_name(m.outcome)));
                let checked = self.evidence(m).into_iter();
                let checked = checked.filter(|o| o.evidence.attempt == Attempt::Accepted);
                let step = checked.into_iter().find_map(|o| {
                    let Role::Derivation { steps, .. } = &o.declaration.role else {
                        return None;
                    };
                    steps.iter().find_map(|s| match &s.reason {
                        Reason::Rule { rule, .. } if names(&s.concludes, sense) => {
                            Some(format!("{} by {}", o.step(&s.id), self.rule(rule)))
                        }
                        _ => None,
                    })
                });
                if let Some(step) = step {
                    let _ = write!(rows, ". A checked step: {step}");
                }
            }
            rows += "</li>\n";
        }
        if rows.is_empty() {
            return String::new();
        }
        field("Used by", &format!("<ul>\n{rows}</ul>"))
    }
}
