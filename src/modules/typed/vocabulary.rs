//! Looks up what the typed modules of some directories declare: each sense with its meaning, what it
//! depends on, where it is permitted and what uses it.
//!
//! No hermeneutic is selected here, so a restriction is shown and not enforced. `resolve` does that.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;

use super::super::{catalogue, parse::start};
use super::verify::{formula, signature};
use super::{
    Declaration, Diagnostic, Formula, Location, Quotation, Reason, Role, Term, Variable, closure,
    parse, resolve,
};

/// Every declaration of the modules that could be read.
#[derive(Debug)]
pub struct Vocabulary {
    declarations: Vec<Declaration>,
    /// What each declaration names in its types, formulas and evidence, in order.
    mentions: BTreeMap<String, Vec<String>>,
    /// What is wrong with the other modules.
    pub diagnostics: Vec<Diagnostic>,
}

/// What a lookup found.
#[derive(Debug, Serialize)]
pub struct Found<'a> {
    /// `incomplete` when some modules could not be read. They may have more senses or uses.
    pub status: &'static str,
    pub senses: Vec<Sense<'a>>,
    pub diagnostics: &'a [Diagnostic],
}

/// A type, subject or predicate sense.
#[derive(Debug, Serialize)]
pub struct Sense<'a> {
    pub id: &'a str,
    /// `type`, `subject`, `primitive` or `definition`.
    pub role: &'static str,
    pub signature: String,
    /// What a definition stands for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
    pub note: Option<&'a str>,
    pub sources: &'a [Quotation],
    #[serde(flatten)]
    pub location: &'a Location,
    /// What it names itself.
    pub depends_on: &'a [String],
    /// The hermeneutics that may use it, with every restriction that it inherits. `None` means any.
    pub permitted_under: Option<Vec<&'a str>>,
    /// The senses that restrict it: itself, or something that it is built from.
    pub restricted_by: Vec<&'a str>,
    pub uses: Vec<Use<'a>>,
}

/// A declaration that uses a sense.
#[derive(Debug, Serialize)]
pub struct Use<'a> {
    pub by: &'a str,
    pub role: &'static str,
    /// The definition that brings the sense in, when it is not named directly.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub through: Option<&'a str>,
    /// What the declaration quotes.
    pub words: Vec<&'a str>,
    #[serde(flatten)]
    pub location: &'a Location,
}

impl Vocabulary {
    /// Reads the typed modules among the `.hn` files directly inside `directories`. Other files are
    /// passed over. A module is left out if it or something that it imports is faulty.
    ///
    /// # Errors
    /// Returns a message if a directory cannot be read.
    pub fn load(directories: &[&Path]) -> Result<Self, String> {
        let mut diagnostics = vec![];
        let mut texts: BTreeMap<String, String> = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for directory in directories {
            let unreadable = |e| format!("cannot read {}: {e}", directory.display());
            if !seen.insert(directory.canonicalize().map_err(unreadable)?) {
                continue;
            }
            for path in catalogue::sources(directory).map_err(unreadable)? {
                let at = start(&path.to_string_lossy());
                let text = match std::fs::read_to_string(&path) {
                    Ok(text) if parse::is_typed(&text) => text,
                    Ok(_) => continue,
                    Err(e) => {
                        diagnostics.push(at.error("read_error", e.to_string()));
                        continue;
                    }
                };
                match parse::module(&at.module, &text) {
                    Ok(m) if texts.contains_key(&m.name) => {
                        let message = format!("another file has a module {} too", m.name);
                        diagnostics.push(at.error("duplicate_module", message));
                    }
                    Ok(m) => {
                        texts.insert(m.name, text);
                    }
                    Err(error) => diagnostics.push(error),
                }
            }
        }

        let mut declarations = vec![];
        for (name, text) in &texts {
            let read = |import: &str| {
                let text = texts.get(import).cloned();
                text.ok_or_else(|| ErrorKind::NotFound.into())
            };
            let settled = closure(name, text, read, parse::module)
                .map_err(Vec::from)
                .and_then(|(entry, modules)| resolve::module(&entry, modules));
            match settled {
                Ok(module) => declarations.extend(module.declarations),
                Err(errors) => diagnostics.extend(errors),
            }
        }
        // A fault is met again in every module that imports the faulty one.
        let mut seen = BTreeSet::new();
        diagnostics.retain(|d| {
            let at = &d.location;
            seen.insert((d.code, at.module.clone(), at.span.line, d.message.clone()))
        });
        let mentions = declarations
            .iter()
            .map(|d| (d.name.clone(), mentions(d)))
            .collect();
        Ok(Self {
            declarations,
            mentions,
            diagnostics,
        })
    }

    /// The sense with this full name. If there is none, those with every one of the `words` in their
    /// name, note or quotations, and first any that the words name. Case makes no difference.
    #[must_use]
    pub fn find(&self, words: &[String]) -> Found<'_> {
        let words: Vec<_> = words.iter().map(|w| w.to_lowercase()).collect();
        let named = |name: &str| matches!(&words[..], [word] if name.to_lowercase() == *word);
        let is_described = |d: &&Declaration| {
            let quoted = d.sources.iter().map(|s| s.words.as_str());
            let mut text = vec![d.name.as_str(), d.note.as_deref().unwrap_or_default()];
            text.extend(quoted);
            let text = text.join("\n").to_lowercase();
            words.iter().all(|word| text.contains(word))
        };
        let senses = || self.declarations.iter().filter(|d| is_sense(d));
        let mut found: Vec<_> = senses().filter(|d| named(&d.name)).collect();
        if found.is_empty() {
            found = senses().filter(is_described).collect();
            // The sort is stable, so the rest stay in order.
            found.sort_by_key(|d| !d.name.rsplit('.').next().is_some_and(named));
        }
        Found {
            status: if self.diagnostics.is_empty() {
                "ok"
            } else {
                "incomplete"
            },
            senses: found.into_iter().map(|d| self.sense(d)).collect(),
            diagnostics: &self.diagnostics,
        }
    }

    fn sense<'a>(&'a self, d: &'a Declaration) -> Sense<'a> {
        let behind = self.behind(&d.name);
        let restrictions: Vec<_> = self
            .declarations
            .iter()
            .filter(|other| other.name == d.name || behind.contains(other.name.as_str()))
            .filter(|other| !other.only_under.is_empty())
            .collect();
        let permitted_under = restrictions.split_first().map(|(first, rest)| {
            let allowed = first.only_under.iter();
            allowed
                .filter(|name| rest.iter().all(|other| other.only_under.contains(name)))
                .map(String::as_str)
                .collect()
        });
        Sense {
            id: &d.name,
            role: role(d),
            signature: signature(d),
            definition: match &d.role {
                Role::Definition { formula: f, .. } => Some(formula(f)),
                _ => None,
            },
            note: d.note.as_deref(),
            sources: &d.sources,
            location: &d.location,
            depends_on: &self.mentions[&d.name],
            permitted_under,
            restricted_by: restrictions.iter().map(|r| r.name.as_str()).collect(),
            uses: self.uses(d),
        }
    }

    /// Everything that a declaration depends on, however indirectly.
    fn behind(&self, name: &str) -> BTreeSet<&str> {
        let mut behind = BTreeSet::new();
        let mut pending = vec![name];
        while let Some(name) = pending.pop() {
            for other in &self.mentions[name] {
                if behind.insert(other.as_str()) {
                    pending.push(other);
                }
            }
        }
        behind
    }

    fn uses<'a>(&'a self, sense: &Declaration) -> Vec<Use<'a>> {
        // Nearly everything depends on a type in the end, so only what names it is of interest.
        let is_traced = !matches!(sense.role, Role::Type);
        let through =
            |mentioned: &&String| is_traced && self.behind(mentioned).contains(sense.name.as_str());
        let mut uses = vec![];
        for d in &self.declarations {
            let mentions = &self.mentions[&d.name];
            let through = if mentions.contains(&sense.name) {
                None
            } else if let Some(definition) = mentions.iter().find(through) {
                Some(definition.as_str())
            } else {
                continue;
            };
            uses.push(Use {
                by: &d.name,
                role: role(d),
                through,
                words: d.sources.iter().map(|s| s.words.as_str()).collect(),
                location: &d.location,
            });
        }
        uses
    }
}

fn is_sense(d: &Declaration) -> bool {
    matches!(
        d.role,
        Role::Type | Role::Subject { .. } | Role::Primitive { .. } | Role::Definition { .. }
    )
}

fn role(d: &Declaration) -> &'static str {
    resolve::Kind::of(&d.role).name()
}

/// The types, subjects and predicates that a declaration names, each once.
fn mentions(d: &Declaration) -> Vec<String> {
    let mut names = Mentions(vec![]);
    match &d.role {
        Role::Edition { .. } | Role::Type => (),
        Role::Subject { kind } => names.add(kind),
        Role::Primitive { parameters } => names.types(parameters),
        Role::Definition {
            parameters,
            formula,
        } => {
            names.types(parameters);
            names.formula(formula);
        }
        Role::Premise { formula } | Role::Commitment { formula } | Role::Claim { formula, .. } => {
            names.formula(formula);
        }
        Role::Derivation {
            witnesses, steps, ..
        } => {
            names.types(witnesses);
            for step in steps {
                names.formula(&step.concludes);
                if let Reason::Rule {
                    subject: Some(subject),
                    ..
                } = &step.reason
                {
                    names.term(subject);
                }
            }
        }
        Role::Countermodel {
            things,
            denotations,
            facts,
            ..
        } => {
            names.types(things);
            for denotation in denotations {
                names.add(&denotation.subject);
            }
            for fact in facts {
                names.add(&fact.predicate);
            }
        }
    }
    names.0
}

struct Mentions(Vec<String>);

impl Mentions {
    fn add(&mut self, name: &String) {
        if !self.0.contains(name) {
            self.0.push(name.clone());
        }
    }

    fn types(&mut self, variables: &[Variable]) {
        for v in variables {
            self.add(&v.kind);
        }
    }

    fn term(&mut self, term: &Term) {
        if let Term::Subject(name) = term {
            self.add(name);
        }
    }

    fn formula(&mut self, f: &Formula) {
        match f {
            Formula::Holds { predicate, args } => {
                self.add(predicate);
                for arg in args {
                    self.term(arg);
                }
            }
            Formula::And(a, b)
            | Formula::Implies {
                condition: a,
                result: b,
            } => {
                self.formula(a);
                self.formula(b);
            }
            Formula::Not(a) => self.formula(a),
            Formula::Every(b) | Formula::Some(b) => {
                self.add(&b.variable.kind);
                self.formula(&b.body);
            }
        }
    }
}

/// The result for people, with full names so that they can be copied into a module.
impl fmt::Display for Found<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, sense) in self.senses.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{sense}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Sense<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} {}", self.role, self.signature)?;
        if let Some(definition) = &self.definition {
            writeln!(f, "  Stands for: {definition}")?;
        }
        if let Some(note) = self.note {
            writeln!(f, "  Note: {note}")?;
        }
        for s in self.sources {
            let (words, edition, locator) = (&s.words, &s.edition, &s.locator);
            writeln!(
                f,
                "  Source: “{words}” ({edition} {locator}, {}..{})",
                s.start, s.end
            )?;
        }
        writeln!(f, "  Declared at {}", place(self.location))?;
        if !self.depends_on.is_empty() {
            writeln!(f, "  Depends on: {}", self.depends_on.join(", "))?;
        }
        match self.permitted_under.as_deref() {
            None => writeln!(f, "  Permitted under: any hermeneutic")?,
            Some(allowed) => {
                let allowed = if allowed.is_empty() {
                    "none".to_owned()
                } else {
                    allowed.join(", ")
                };
                let by = self.restricted_by.join(", ");
                writeln!(f, "  Permitted under: {allowed} (restricted by {by})")?;
            }
        }
        if self.uses.is_empty() {
            return writeln!(f, "  Used by: nothing here");
        }
        writeln!(f, "  Used by:")?;
        for u in &self.uses {
            write!(f, "    {} {}", u.role, u.by)?;
            if let Some(through) = u.through {
                write!(f, ", through {through}")?;
            }
            writeln!(f, " (at {})", place(u.location))?;
            for words in &u.words {
                writeln!(f, "      “{words}”")?;
            }
        }
        Ok(())
    }
}

fn place(at: &Location) -> String {
    format!("{}:{}", at.module, at.span.line)
}
