//! Turns an entry module into a hermeneutic for narrations.
//!
//! A narration matches one plain atom against another (AS-5, AS-13). A selected rule that needs
//! more than that is an error here, because a rule that can never match would look like a leap.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{Declaration, Diagnostic, Library, Literal, Module, Role, parse};
use crate::hermeneutic::{Hermeneutic, Pattern, PatternArg, PredicateSig, Rule};

/// The name a declaration has inside its own module.
fn local(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(_, local)| local)
}

/// The modules that `entry` imports directly, in the order written, each of them once.
fn imports(entry: &Module) -> Vec<String> {
    let mut names = vec![];
    for import in &entry.imports {
        if !names.contains(&import.name) {
            names.push(import.name.clone());
        }
    }
    names
}

/// Whether a narration can write `name` as a predicate. The narration parser decides, so that its
/// reserved words need no second list.
fn is_narratable(name: &str) -> bool {
    crate::syntax::parse(&format!("{name}()"))
        .is_ok_and(|program| program.atoms[0].expression.as_plain().is_some())
}

fn gloss(d: &Declaration) -> String {
    d.note.clone().unwrap_or_default()
}

/// The predicates a narration can name, by their unqualified name.
type Vocabulary<'a> = BTreeMap<&'a str, &'a Declaration>;

fn pattern(
    literal: &Literal,
    vocabulary: &Vocabulary<'_>,
    rule: &Declaration,
) -> Result<Pattern, Diagnostic> {
    let at = &rule.location;
    let full = &literal.predicate;
    let name = local(full);
    if literal.negative {
        return Err(at.error(
            "unsupported_rule",
            format!("a narrative rule cannot match a denial: {literal}"),
        ));
    }
    if !is_narratable(name) {
        return Err(at.error(
            "unsupported_rule",
            format!("a narration cannot write `{name}` as a predicate"),
        ));
    }
    if vocabulary.get(name).is_none_or(|d| d.name != *full) {
        return Err(at.error(
            "unbound_name",
            format!("the reading must import the module that declares {full}"),
        ));
    }
    Ok(Pattern {
        predicate: name.to_owned(),
        args: literal.args.iter().cloned().map(PatternArg::Var).collect(),
    })
}

fn narrative_rule(
    d: &Declaration,
    vocabulary: &Vocabulary<'_>,
) -> Result<Option<Rule>, Diagnostic> {
    let Role::Rule {
        kind,
        premises,
        conclusion,
    } = &d.role
    else {
        return Ok(None);
    };
    let [premise] = premises.as_slice() else {
        return Err(d.location.error(
            "unsupported_rule",
            "a rule for adjacent narration has exactly one premise",
        ));
    };
    Ok(Some(Rule {
        name: local(&d.name).to_owned(),
        module: d.location.module.clone(),
        premise: pattern(premise, vocabulary, d)?,
        conclusion: pattern(conclusion, vocabulary, d)?,
        kind: kind.clone(),
        gloss: gloss(d),
    }))
}

impl Library {
    /// Loads the entry file at `path` as a reading.
    ///
    /// # Errors
    /// Returns the first diagnostic from [`Library::load`] or [`Library::reading`].
    pub fn load_reading(path: &Path, library: Option<&Path>) -> Result<Hermeneutic, Diagnostic> {
        Self::load(path, library)
            .map_err(|mut errors| errors.remove(0))?
            .reading()
    }

    /// The hermeneutic that the entry module selects for narrations.
    ///
    /// Its vocabulary is what the entry declares or imports directly. Its rules are the narrative
    /// rules the entry enables, in declaration order (AS-17). Enabled assumptions are formal, so
    /// they license nothing here.
    ///
    /// # Errors
    /// Returns a located diagnostic if the entry has no `reading` line, if two predicates or two
    /// selected rules would share a name, or if a selected rule needs more than one plain premise.
    /// A cycle anywhere in the library is an error too, even if no selected rule depends on it.
    ///
    /// # Panics
    /// Never in practice: a loaded library always contains its entry, and the checks on modules
    /// leave nothing for [`Hermeneutic::validate`] to find. A fault that only it finds is a bug in
    /// the compiler, so it must not look like a fault in the reading.
    pub fn reading(&self) -> Result<Hermeneutic, Diagnostic> {
        if let Some(cycle) = self.diagnostics.first() {
            return Err(cycle.clone());
        }
        let entry = self
            .modules
            .iter()
            .find(|m| m.name == self.entry)
            .expect("a library contains its entry");
        let Some((id, version)) = &entry.reading else {
            return Err(parse::start(&entry.name).error(
                "missing_reading",
                format!("{} has no `reading ID VERSION` line", entry.name),
            ));
        };

        let visible =
            |m: &&Module| m.name == entry.name || entry.imports.iter().any(|i| i.name == m.name);
        let mut vocabulary = Vocabulary::new();
        let mut predicates = vec![];
        for d in self
            .modules
            .iter()
            .filter(visible)
            .flat_map(|m| &m.declarations)
        {
            let name = local(&d.name);
            if !matches!(d.role, Role::Primitive | Role::Definition { .. }) || !is_narratable(name)
            {
                continue;
            }
            if let Some(other) = vocabulary.insert(name, d) {
                return Err(d.location.error(
                    "ambiguous_name",
                    format!(
                        "a narration cannot tell {} from {}: both are written `{name}`",
                        d.name, other.name
                    ),
                ));
            }
            predicates.push(PredicateSig {
                name: name.to_owned(),
                module: d.location.module.clone(),
                arity: d.parameters.len(),
                roles: d.parameters.clone(),
                gloss: gloss(d),
            });
        }

        let mut rules: Vec<Rule> = vec![];
        for d in self.modules.iter().flat_map(|m| &m.declarations) {
            if !entry.enable.iter().any(|r| r.name == d.name) {
                continue;
            }
            let Some(rule) = narrative_rule(d, &vocabulary)? else {
                continue;
            };
            if rules.iter().any(|other| other.name == rule.name) {
                return Err(d.location.error(
                    "ambiguous_name",
                    format!("two selected rules are called `{}`", rule.name),
                ));
            }
            rules.push(rule);
        }

        let hermeneutic = Hermeneutic {
            id: id.clone(),
            version: version.clone(),
            description: entry.description.clone().unwrap_or_default(),
            module: entry.name.clone(),
            imports: imports(entry),
            predicates,
            rules,
            disabled_rules: BTreeSet::new(),
        };
        if let Err(error) = hermeneutic.validate() {
            panic!("the checks on {} missed a fault: {error}", entry.name);
        }
        Ok(hermeneutic)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STORY: &str = "\
module Story
primitive falls(who)
  note \"Someone falls.\"
primitive lands(who)
primitive Weighs(who)
rule consequence second(x): lands(x) => falls(x)
rule consequence first(x): falls(x) => lands(x)
  note \"What falls lands.\"
rule consequence joint(x): falls(x) and lands(x) => falls(x)
rule consequence denied(x): not falls(x) => lands(x)
rule consequence formal(x): Weighs(x) => falls(x)
assumption Gravity(x): falls(x) => lands(x)";

    fn reading(text: &str) -> Result<Hermeneutic, Diagnostic> {
        Library::from_source("Entry.hn", text, |name| match name {
            "Story" => Ok(STORY.to_owned()),
            "Rival" => Ok("module Rival\nimport Story\nprimitive falls(who)\n\
                 rule consequence first(x): Story.falls(x) => lands(x)"
                .to_owned()),
            "Wrapper" => Ok(
                "module Wrapper\nimport Story\nrule consequence remote(x): falls(x) => lands(x)"
                    .to_owned(),
            ),
            _ => Err(std::io::ErrorKind::NotFound.into()),
        })
        .map_err(|mut errors| errors.remove(0))?
        .reading()
    }

    #[test]
    fn a_reading_has_its_vocabulary_and_only_the_rules_it_enables() {
        let h = reading(
            "module Entry\nimport Story\nreading gravity 2\n  note \"What goes up.\"\n\
             enable first\nenable Gravity",
        )
        .unwrap();
        assert_eq!((h.id.as_str(), h.version.as_str()), ("gravity", "2"));
        assert_eq!(h.description, "What goes up.");
        let names: Vec<_> = h.predicates.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["falls", "lands"]);
        assert_eq!(h.predicates[0].roles, ["who"]);
        assert_eq!(h.predicates[0].gloss, "Someone falls.");
        assert_eq!(h.predicates[0].module, "Story");
        assert_eq!(h.module, "Entry");
        assert_eq!(h.imports, ["Story"]);
        let [rule] = h.rules.as_slice() else {
            panic!("expected one rule: {:?}", h.rules);
        };
        assert_eq!(rule.name, "first");
        assert_eq!(rule.gloss, "What falls lands.");
        assert_eq!(rule.module, "Story");
        assert_eq!(h.validate(), Ok(()));
    }

    #[test]
    fn importing_enables_nothing_and_rules_keep_declaration_order() {
        let none = reading("module Entry\nimport Story\nreading r 1").unwrap();
        assert_eq!(none.rules, []);
        let both = reading("module Entry\nimport Story\nreading r 1\nenable first\nenable second")
            .unwrap();
        let names: Vec<_> = both.rules.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["second", "first"]);
    }

    #[test]
    fn a_reading_that_narrations_cannot_use_is_a_located_error() {
        for (body, code, module, line) in [
            ("import Story", "missing_reading", "Entry", 1),
            (
                "import Story\nreading r 1\nenable joint",
                "unsupported_rule",
                "Story",
                9,
            ),
            (
                "import Story\nreading r 1\nenable denied",
                "unsupported_rule",
                "Story",
                10,
            ),
            (
                "import Story\nreading r 1\nenable formal",
                "unsupported_rule",
                "Story",
                11,
            ),
            (
                "import Story\nimport Rival\nreading r 1",
                "ambiguous_name",
                "Rival",
                3,
            ),
            (
                "import Wrapper\nreading r 1\nenable remote",
                "unbound_name",
                "Wrapper",
                3,
            ),
            (
                "import Story\nreading r 1\nenable Story.first\nenable Entry.first\n\
                 rule consequence first(x): falls(x) => lands(x)",
                "ambiguous_name",
                "Entry",
                6,
            ),
        ] {
            let error = reading(&format!("module Entry\n{body}")).unwrap_err();
            let at = &error.location;
            assert_eq!(
                (error.code, at.module.as_str(), at.span.line),
                (code, module, line),
                "{body}: {}",
                error.message
            );
        }
    }

    #[test]
    fn a_rule_cannot_pass_itself_off_as_an_outcome() {
        for kind in ["hermeneutical_leap", "indeterminate", "unassessed"] {
            let error = reading(&format!(
                "module Entry\nimport Story\nrule {kind} fake(x): falls(x) => lands(x)"
            ))
            .unwrap_err();
            assert_eq!((error.code, error.location.span.line), ("syntax_error", 3));
        }
    }
}
