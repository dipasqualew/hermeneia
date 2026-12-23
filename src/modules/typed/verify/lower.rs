//! Lowers a move and the evidence offered for it to a Lean file (decision 002).
//!
//! The file is data for the checker. Every name in it is an ASCII identifier, so none needs
//! escaping, and nothing a user writes becomes a Lean command.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde::Serialize;

use super::super::{Declaration, Formula, Location, Quotation, Reason, Role, Span, Term, Variable};
use super::text;

/// How deep a formula can be, and how many parts a file can have, once definitions are expanded.
/// Expansion can double a formula at each definition.
const DEPTH: usize = 128;
const PARTS: usize = 10_000;

pub(super) type Index<'a> = BTreeMap<&'a str, &'a Declaration>;

/// The formulas are too large to check once their definitions are expanded.
#[derive(Debug)]
pub(super) struct TooLarge;

/// Where one line of a generated file comes from.
#[derive(Debug, Clone, Serialize)]
pub struct Origin<'a> {
    /// The line of the generated file.
    pub line: usize,
    /// `target`, `ground`, `step`, `thing`, `denotation` or `fact`.
    pub item: &'static str,
    pub id: String,
    /// The steps, or the ground, that a step cites.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cites: Vec<&'a str>,
    #[serde(flatten)]
    pub location: Location,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pub sources: &'a [Quotation],
}

/// A generated file, with a map back to the reconstruction.
#[derive(Debug, Clone, Serialize)]
pub struct Obligation<'a> {
    pub file: String,
    #[serde(skip)]
    pub lean: String,
    pub map: Vec<Origin<'a>>,
}

pub(super) struct Lowered<'a> {
    pub obligation: Obligation<'a>,
    /// The definitions that were expanded.
    pub definitions: BTreeSet<&'a str>,
    /// The available grounds that say the same as the target.
    pub restate_target: BTreeSet<&'a str>,
}

/// What a move is to be judged on.
pub(super) struct Statement<'a, 's> {
    pub claim: &'a Declaration,
    pub rules: &'s [String],
    /// Cited, and assumed or claimed earlier.
    pub scope: &'s [&'a str],
    /// Grounds that a step names although nothing cites them. The checker refuses them.
    pub uncited: &'s [&'a str],
}

/// What a variable stands for. A level counts binders from the outermost.
#[derive(Clone)]
enum Value<'a> {
    Level(usize),
    Subject { name: &'a str, kind: &'a str },
}

type Scope<'a> = Vec<(&'a str, Value<'a>)>;

/// Collects the vocabulary that the formulas use, so that a countermodel need not interpret more.
struct Lowering<'a, 'i> {
    index: &'i Index<'a>,
    witnesses: &'a [Variable],
    types: BTreeSet<&'a str>,
    predicates: BTreeMap<&'a str, &'a [Variable]>,
    subjects: BTreeMap<&'a str, &'a str>,
    definitions: BTreeSet<&'a str>,
    parts: usize,
}

impl<'a, 'i> Lowering<'a, 'i> {
    fn new(index: &'i Index<'a>, witnesses: &'a [Variable]) -> Self {
        Self {
            index,
            witnesses,
            types: BTreeSet::new(),
            predicates: BTreeMap::new(),
            subjects: BTreeMap::new(),
            definitions: BTreeSet::new(),
            parts: 0,
        }
    }

    fn closed(&mut self, f: &'a Formula) -> Result<String, TooLarge> {
        self.formula(f, &mut vec![], 0, 0)
    }

    /// `binders` counts the quantifiers around `f`, and `depth` everything around it.
    fn formula(
        &mut self,
        f: &'a Formula,
        scope: &mut Scope<'a>,
        binders: usize,
        depth: usize,
    ) -> Result<String, TooLarge> {
        self.parts += 1;
        if depth > DEPTH || self.parts > PARTS {
            return Err(TooLarge);
        }
        let mut part = |f, scope: &mut Scope<'a>| self.formula(f, scope, binders, depth + 1);
        Ok(match f {
            Formula::And(a, b) => format!(".and ({}) ({})", part(a, scope)?, part(b, scope)?),
            Formula::Implies { condition, result } => {
                let (condition, result) = (part(condition, scope)?, part(result, scope)?);
                format!(".implies ({condition}) ({result})")
            }
            Formula::Not(a) => format!(".not ({})", part(a, scope)?),
            Formula::Every(binder) | Formula::Some(binder) => {
                let word = if matches!(f, Formula::Every(_)) {
                    "every"
                } else {
                    "some"
                };
                let Variable { name, kind } = &binder.variable;
                self.types.insert(kind);
                scope.push((name, Value::Level(binders)));
                let body = self.formula(&binder.body, scope, binders + 1, depth + 1)?;
                scope.pop();
                format!(".{word} \"{kind}\" ({body})")
            }
            Formula::Holds { predicate, args } => {
                let args: Vec<_> = args.iter().map(|t| self.value(t, scope)).collect();
                match &self.index[predicate.as_str()].role {
                    Role::Definition {
                        parameters,
                        formula,
                    } => {
                        self.definitions.insert(predicate);
                        let names = parameters.iter().map(|p| p.name.as_str());
                        let mut scope = names.zip(args).collect();
                        return self.formula(formula, &mut scope, binders, depth + 1);
                    }
                    _ => self.primitive(predicate),
                }
                let args: Vec<_> = args
                    .iter()
                    .map(|arg| match arg {
                        Value::Level(level) => format!(".bound {}", binders - 1 - level),
                        Value::Subject { name, kind } => format!(".subject {}", pair(name, kind)),
                    })
                    .collect();
                format!(".holds \"{predicate}\" [{}]", args.join(", "))
            }
        })
    }

    fn value(&mut self, term: &'a Term, scope: &Scope<'a>) -> Value<'a> {
        match term {
            Term::Variable(name) => {
                let bound = scope.iter().rev().find(|(other, _)| other == name);
                bound.expect("a resolved variable is bound").1.clone()
            }
            Term::Witness(name) | Term::Subject(name) => {
                let kind = self.subject(term);
                Value::Subject { name, kind }
            }
        }
    }

    /// The type of a witness or declared subject.
    fn subject(&mut self, term: &'a Term) -> &'a str {
        let kind = match term {
            Term::Subject(name) => {
                let Role::Subject { kind } = &self.index[name.as_str()].role else {
                    unreachable!("{name} is a subject")
                };
                self.subjects.insert(name, kind);
                kind
            }
            Term::Witness(name) | Term::Variable(name) => {
                let witness = self.witnesses.iter().find(|w| w.name == *name);
                &witness.expect("a resolved witness is declared").kind
            }
        };
        self.types.insert(kind);
        kind
    }

    fn primitive(&mut self, name: &'a str) {
        let Role::Primitive { parameters } = &self.index[name].role else {
            unreachable!("{name} is a primitive")
        };
        self.types
            .extend(parameters.iter().map(|p| p.kind.as_str()));
        self.predicates.insert(name, parameters);
    }

    fn reason(&mut self, reason: &'a Reason) -> String {
        match reason {
            Reason::Ground { ground } => format!(".ground \"{ground}\""),
            Reason::Suppose => ".suppose".to_owned(),
            Reason::Rule {
                rule,
                steps,
                subject,
            } => {
                let mut arguments: Vec<_> = steps.iter().map(|id| quoted(id)).collect();
                if let Some(term) = subject {
                    let kind = self.subject(term);
                    let (Term::Variable(name) | Term::Witness(name) | Term::Subject(name)) = term;
                    // Every rule that names a subject has it after the first step.
                    arguments.insert(1, pair(name, kind));
                }
                format!(".{rule} {}", arguments.join(" "))
            }
        }
    }
}

fn quoted(name: &str) -> String {
    format!("\"{name}\"")
}

fn pair(name: &str, kind: &str) -> String {
    format!("⟨\"{name}\", \"{kind}\"⟩")
}

fn list<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    let names: Vec<_> = names.into_iter().map(quoted).collect();
    format!("[{}]", names.join(", "))
}

/// A Lean file under construction, which knows the number of its next line.
#[derive(Default)]
struct File<'a> {
    text: String,
    map: Vec<Origin<'a>>,
}

impl<'a> File<'a> {
    fn line(&mut self, line: impl AsRef<str>) {
        self.text.push_str(line.as_ref());
        self.text.push('\n');
    }

    /// Notes that the next line is about this item.
    fn mark(
        &mut self,
        item: &'static str,
        id: impl Into<String>,
        cites: Vec<&'a str>,
        location: Location,
        sources: &'a [Quotation],
    ) {
        self.map.push(Origin {
            line: self.text.lines().count() + 1,
            item,
            id: id.into(),
            cites,
            location,
            sources,
        });
    }

    /// Writes the lines of a list, each with what it is about.
    fn items(&mut self, open: &str, items: Items<'a>, close: &str) {
        self.line(open);
        let last = items.len();
        for (i, (mark, item)) in items.into_iter().enumerate() {
            let comma = if i + 1 < last { "," } else { "" };
            if let Some(comment) = mark.comment {
                self.line(format!("    -- {comment}"));
            }
            self.mark(mark.item, mark.id, mark.cites, mark.location, mark.sources);
            self.line(format!("    {item}{comma}"));
        }
        self.line(close);
    }
}

struct Mark<'a> {
    item: &'static str,
    id: String,
    cites: Vec<&'a str>,
    location: Location,
    sources: &'a [Quotation],
    comment: Option<String>,
}

fn at(d: &Declaration, span: Span) -> Location {
    Location {
        module: d.location.module.clone(),
        span,
    }
}

/// The formula of a premise, commitment or claim.
pub(super) fn stated(d: &Declaration) -> &Formula {
    match &d.role {
        Role::Premise { formula } | Role::Commitment { formula } | Role::Claim { formula, .. } => {
            formula
        }
        _ => unreachable!("{} is not a proposition", d.name),
    }
}

type Items<'a> = Vec<(Mark<'a>, String)>;

/// The definition of the evidence: how it opens, its items, and how it closes.
struct Body<'a> {
    parts: Vec<(&'static str, Items<'a>, &'static str)>,
    finding: &'static str,
    judgement: &'static str,
    theorem: &'static str,
}

fn body<'a>(
    lowering: &mut Lowering<'a, '_>,
    evidence: &'a Declaration,
) -> Result<Body<'a>, TooLarge> {
    let mark = |item, id: String, cites, span| Mark {
        item,
        id,
        cites,
        location: at(evidence, span),
        sources: &[],
        comment: None,
    };
    Ok(match &evidence.role {
        Role::Derivation { steps, .. } => {
            let mut lines = vec![];
            for step in steps {
                let concludes = lowering.closed(&step.concludes)?;
                let reason = lowering.reason(&step.reason);
                let line = format!("⟨\"{}\", {concludes}, {reason}⟩", step.id);
                let cites = cites(&step.reason);
                lines.push((mark("step", step.id.clone(), cites, step.span), line));
            }
            Body {
                parts: vec![("def evidence : List Step := [", lines, "  ]")],
                finding: "derivationFinding",
                judgement: "Derivable",
                theorem: "derivable",
            }
        }
        Role::Countermodel {
            things,
            denotations,
            facts,
            ..
        } => {
            // The checker wants the things of each type together.
            let mut by_type: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
            for thing in things {
                by_type.entry(&thing.kind).or_default().push(&thing.name);
            }
            let things = by_type.into_iter().map(|(kind, names)| {
                let line = format!("(\"{kind}\", {})", list(names.iter().copied()));
                let id = names.join(", ");
                (mark("thing", id, vec![], evidence.location.span), line)
            });
            let subjects = denotations.iter().map(|d| {
                let line = format!("(\"{}\", \"{}\")", d.subject, d.thing);
                (mark("denotation", d.subject.clone(), vec![], d.span), line)
            });
            let facts = facts.iter().map(|fact| {
                lowering.primitive(&fact.predicate);
                let things = fact.things.iter().map(String::as_str);
                let line = format!("(\"{}\", {})", fact.predicate, list(things));
                let id = format!("{}({})", fact.predicate, fact.things.join(", "));
                (mark("fact", id, vec![], fact.span), line)
            });
            Body {
                parts: vec![
                    (
                        "def evidence : Countermodel where\n  things := [",
                        things.collect(),
                        "  ]",
                    ),
                    ("  subjects := [", subjects.collect(), "  ]"),
                    ("  facts := [", facts.collect(), "  ]"),
                ],
                finding: "countermodelFinding",
                judgement: "Unwarranted",
                theorem: "unwarranted",
            }
        }
        _ => unreachable!("{} is not evidence", evidence.name),
    })
}

fn cites(reason: &Reason) -> Vec<&str> {
    match reason {
        Reason::Ground { ground } => vec![ground],
        Reason::Suppose => vec![],
        Reason::Rule { steps, .. } => steps.iter().map(String::as_str).collect(),
    }
}

/// Without evidence, the file states the move and gives no verdict.
pub(super) fn obligation<'a>(
    index: &Index<'a>,
    statement: &Statement<'a, '_>,
    evidence: Option<&'a Declaration>,
    file: String,
) -> Result<Lowered<'a>, TooLarge> {
    let witnesses: &[Variable] = match evidence.map(|e| &e.role) {
        Some(Role::Derivation { witnesses, .. }) => witnesses,
        _ => &[],
    };
    let mut lowering = Lowering::new(index, witnesses);
    let claim = statement.claim;
    let target = lowering.closed(stated(claim))?;
    let mut restate_target = BTreeSet::new();
    let mut grounds = vec![];
    for name in statement.scope.iter().chain(statement.uncited) {
        let d = index[name];
        let formula = lowering.closed(stated(d))?;
        if formula == target {
            restate_target.insert(*name);
        }
        let mark = Mark {
            item: "ground",
            id: d.name.clone(),
            cites: vec![],
            location: d.location.clone(),
            sources: &d.sources,
            comment: Some(text::formula(stated(d))),
        };
        grounds.push((mark, format!("⟨\"{name}\", {formula}⟩")));
    }
    let body = evidence.map(|e| body(&mut lowering, e)).transpose()?;

    let mut out = File::default();
    out.line(match evidence {
        Some(e) => format!(
            "-- Generated by hermeneia. {} is offered for {}.",
            e.name, claim.name
        ),
        None => format!(
            "-- Generated by hermeneia. {} is open. This file states it and proves nothing.",
            claim.name
        ),
    });
    out.line("import Hermeneia.Check\nopen Hermeneia\n\ndef move : Move where");
    out.line("  signature := {");
    out.line(format!("    types := {}", list(lowering.types.clone())));
    let mut predicates = String::new();
    for (i, (name, parameters)) in lowering.predicates.iter().enumerate() {
        let comma = if i > 0 { ", " } else { "" };
        let types = list(parameters.iter().map(|p| p.kind.as_str()));
        let _ = write!(predicates, "{comma}(\"{name}\", {types})");
    }
    out.line(format!("    predicates := [{predicates}]"));
    let subjects: Vec<_> = lowering.subjects.iter().map(|(s, t)| pair(s, t)).collect();
    out.line(format!("    subjects := [{}] }}", subjects.join(", ")));
    let rules: Vec<_> = statement.rules.iter().map(|r| format!(".{r}")).collect();
    out.line(format!("  rules := [{}]", rules.join(", ")));
    out.items("  available := [", grounds, "  ]");
    out.line(format!(
        "  cites := {}",
        list(statement.scope.iter().copied())
    ));
    out.line(format!("  -- {}", text::formula(stated(claim))));
    let location = claim.location.clone();
    out.mark("target", &claim.name, vec![], location, &claim.sources);
    out.line(format!("  target := {target}"));
    if let Some(body) = body {
        out.line("");
        for (open, items, close) in body.parts {
            out.items(open, items, close);
        }
        out.line(format!(
            "\n#eval IO.println (move.{} evidence)\n",
            body.finding
        ));
        out.line(format!(
            "theorem verdict : move.{} := Move.{} evidence (by decide +kernel)",
            body.judgement, body.theorem
        ));
    }
    Ok(Lowered {
        obligation: Obligation {
            file,
            lean: out.text,
            map: out.map,
        },
        definitions: lowering.definitions,
        restate_target,
    })
}
