//! The page that compares two reports from `verify`. It sets what each report says side by side. It
//! judges no claim, and does not say what caused a difference.
//!
//! Claims are matched by full name, which does not make them the same question: the calculus, the
//! formula, the words and what the words stand for have to agree too. Both reports follow in full,
//! with anchors of their own, so that each side can lead to its evidence.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::claims::{Side, joined};
use super::differences::{AFTER, BEFORE};
use super::html::{code, document, escape, field, item, list, status};
use super::saved::{Content, Saved};
use super::verdict::{
    Offered, Page, STYLE, attempt, evidence_kind, grounds, outcome, outcome_name, role,
};
use super::verified::{Attempt, Declaration, Move, Role, Verification};
use crate::modules::typed::verify::Outcome;
use crate::modules::typed::{Denotation, Fact, Formula, Step, Term, Variable};

/// The page for two reports. `files` are the names to show.
///
/// # Errors
/// Returns a message if they are not both from `verify`, or have no claim in common.
pub fn page(reports: [&Saved; 2], files: [&str; 2]) -> Result<String, String> {
    let [before, after] = [verification(reports[0])?, verification(reports[1])?];
    let mut view = Comparison {
        before: Page::new(before, Some(BEFORE)),
        after: Page::new(after, Some(AFTER)),
        pairs: vec![],
    };
    view.pairs = view.compared();
    if view.pairs.is_empty() {
        return Err("they have no claim in common".to_owned());
    }

    let mut about = String::new();
    for ((side, page), file) in view.sides().into_iter().zip(files) {
        about += &field(
            side.name,
            &format!(
                "<a href=\"#{}report\">{}</a>, entry module {}",
                side.anchor,
                escape(file),
                code(&page.report.entry)
            ),
        );
    }
    about += &field(
        "Scope",
        "What two saved reports from Lean say about the claims that both have. This page runs \
         nothing and judges nothing. It says what differs, not what caused it.",
    );
    about += &field(
        "What the reports cannot show",
        "They name the passage file but do not contain it, and a primitive sense has no meaning \
         beyond its name, note and quoted words. Two reports that agree on all of these count as \
         asking the same question. Places in files are not compared.",
    );

    let mut results = view.selections() + &view.claims();
    let notes = [
        view.switches(&view.before, &view.after, AFTER),
        view.switches(&view.after, &view.before, BEFORE),
    ];
    let Comparison { before, after, .. } = view;
    let sides = [(BEFORE, before), (AFTER, after)].into_iter().zip(notes);
    for (i, ((side, mut page), notes)) in sides.enumerate() {
        page.notes = notes;
        let _ = write!(
            results,
            "<h2 id=\"{}report\">{}: {}</h2>\n<dl>\n{}{}</dl>\n{}",
            side.anchor,
            side.name,
            escape(files[i]),
            status(reports[i]),
            page.about(),
            page.results()
        );
    }
    let title = format!("{} compared with {}", escape(files[0]), escape(files[1]));
    Ok(document(&title, STYLE, &about, &results))
}

fn verification(report: &Saved) -> Result<&Verification, String> {
    match &report.content {
        Content::Verification(verification) => Ok(verification),
        Content::Failure(_) => Err(format!(
            "one of them judged no claims, because its run stopped with `{}`",
            report.status
        )),
        _ => Err(
            "only one of them is from `verify`. The other has another checker, whose results mean \
             something else"
                .to_owned(),
        ),
    }
}

/// How far two declarations with one name say the same. All items are HTML.
#[derive(Default)]
struct Agreement {
    differs: Vec<String>,
    /// What a report leaves out, so that nothing can be said about it.
    missing: Vec<String>,
    /// Differences in what the editor says of the statement itself.
    remarks: Vec<String>,
    /// The types, subjects and predicates that the statement is made of.
    senses: Vec<String>,
}

impl Agreement {
    fn is_full(&self) -> bool {
        self.differs.is_empty() && self.missing.is_empty() && self.remarks.is_empty()
    }
}

/// A claim that both reports have. All lists but `inputs` are HTML.
struct Pair<'a> {
    before: &'a Move,
    after: &'a Move,
    question: Agreement,
    /// Differences in what settles the claim, or in the attempts if nothing does.
    support: Vec<String>,
    /// Earlier claims that this one relies on, and that differ themselves.
    earlier: Vec<&'a str>,
    /// What differs among the things that the author supplied.
    inputs: Vec<&'static str>,
}

impl Pair<'_> {
    fn moves(&self) -> [&Move; 2] {
        [self.before, self.after]
    }

    /// Whether the claim is the same question with the same verdict, reached in the same way.
    fn is_same(&self) -> bool {
        self.question.is_full()
            && self.before.outcome == self.after.outcome
            && self.before.outcome != Outcome::NotJudged
            && self.support.is_empty()
            && self.earlier.is_empty()
    }

    fn summary(&self) -> String {
        let [a, b] = self.moves().map(|m| m.outcome);
        let outcomes = if a == b {
            format!("{} in both", code(outcome_name(a)))
        } else {
            format!("{} → {}", code(outcome_name(a)), code(outcome_name(b)))
        };
        if !self.question.differs.is_empty() {
            return format!("not the same question, so the outcomes do not compare: {outcomes}");
        }
        if !self.question.missing.is_empty() {
            return format!(
                "the reports do not show whether this is the same question: {outcomes}"
            );
        }
        let absent = match [a, b].map(|o| o == Outcome::NotJudged) {
            [true, true] => Some("either report"),
            [true, false] => Some("the report before"),
            [false, true] => Some("the report after"),
            [false, false] => None,
        };
        if let Some(absent) = absent {
            return format!("no verdict in {absent}, so there is nothing to compare: {outcomes}");
        }
        if a != b {
            return outcomes;
        }
        let settled = self.before.settled_by.is_some();
        let how = if !self.support.is_empty() {
            if settled {
                "on changed support"
            } else {
                "after different attempts"
            }
        } else if !self.earlier.is_empty() {
            "through an earlier claim that differs"
        } else if settled {
            "on the same support"
        } else {
            "after the same attempts"
        };
        let remarks = if self.question.remarks.is_empty() {
            ""
        } else {
            ". The editor's note differs"
        };
        format!("{outcomes}, {how}{remarks}")
    }
}

struct Comparison<'a> {
    before: Page<'a>,
    after: Page<'a>,
    pairs: Vec<Pair<'a>>,
}

/// What `names` has that `others` does not.
fn only<'a>(names: &'a [String], others: &[String]) -> Vec<&'a str> {
    let names = names.iter().filter(|name| !others.contains(name));
    names.map(String::as_str).collect()
}

fn bullets(items: &[String]) -> String {
    format!("<ul>\n<li>{}</li>\n</ul>", items.join("</li>\n<li>"))
}

/// The types, subjects and predicates in a formula.
fn mentioned<'a>(f: &'a Formula, found: &mut Vec<&'a str>) {
    match f {
        Formula::Holds { predicate, args } => {
            found.push(predicate);
            found.extend(args.iter().filter_map(|arg| match arg {
                Term::Subject(name) => Some(name.as_str()),
                _ => None,
            }));
        }
        Formula::And(a, b)
        | Formula::Implies {
            condition: a,
            result: b,
        } => {
            mentioned(a, found);
            mentioned(b, found);
        }
        Formula::Not(a) => mentioned(a, found),
        Formula::Every(binder) | Formula::Some(binder) => {
            found.push(&binder.variable.kind);
            mentioned(&binder.body, found);
        }
    }
}

/// Everything that the meaning of the declaration depends on, through definitions.
fn senses<'a>(page: &Page<'a>, name: &str) -> BTreeSet<&'a str> {
    let direct = |d: &'a Declaration| {
        let mut found = vec![];
        match &d.role {
            Role::Subject { kind } => found.push(kind.as_str()),
            Role::Primitive { parameters } => {
                found.extend(parameters.iter().map(|p| p.kind.as_str()));
            }
            Role::Definition {
                parameters,
                formula,
            } => {
                found.extend(parameters.iter().map(|p| p.kind.as_str()));
                mentioned(formula, &mut found);
            }
            _ => {
                if let Some(formula) = d.stated() {
                    mentioned(formula, &mut found);
                }
            }
        }
        found
    };
    let mut found = BTreeSet::new();
    let mut open = page.index.get(name).map_or_default(|d| direct(d));
    while let Some(sense) = open.pop() {
        if found.insert(sense)
            && let Some(d) = page.index.get(sense)
        {
            open.extend(direct(d));
        }
    }
    found
}

/// How the formal parts of two senses differ.
fn definitions_differ(a: &Role, b: &Role) -> Option<&'static str> {
    match (a, b) {
        (Role::Type, Role::Type) => None,
        (Role::Subject { kind: a }, Role::Subject { kind: b }) => (a != b).then_some("type"),
        (Role::Primitive { parameters: a }, Role::Primitive { parameters: b }) => {
            (a != b).then_some("parameters")
        }
        (
            Role::Definition {
                parameters: a,
                formula: f,
            },
            Role::Definition {
                parameters: b,
                formula: g,
            },
        ) => (a != b || f != g).then_some("definition"),
        _ => Some("kind of declaration"),
    }
}

fn editions_agree(a: &Declaration, b: &Declaration) -> bool {
    match (&a.role, &b.role) {
        (
            Role::Edition {
                work: w1,
                translator: t1,
                url: u1,
                passage: p1,
            },
            Role::Edition {
                work: w2,
                translator: t2,
                url: u2,
                passage: p2,
            },
        ) => (w1, t1, u1, p1, &a.note) == (w2, t2, u2, p2, &b.note),
        _ => false,
    }
}

fn steps_agree(a: &[Step], b: &[Step]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            use crate::modules::typed::Reason::{Ground, Rule, Suppose};
            let reasons = match (&a.reason, &b.reason) {
                (Ground { ground: a }, Ground { ground: b }) => a == b,
                (Suppose, Suppose) => true,
                (
                    Rule {
                        rule: r1,
                        steps: s1,
                        subject: t1,
                    },
                    Rule {
                        rule: r2,
                        steps: s2,
                        subject: t2,
                    },
                ) => (r1, s1, t1) == (r2, s2, t2),
                _ => false,
            };
            a.id == b.id && a.concludes == b.concludes && reasons
        })
}

/// Whether two pieces of evidence have the same content, wherever they are written.
fn evidence_agrees(a: &Offered, b: &Offered) -> bool {
    let content = match (&a.declaration.role, &b.declaration.role) {
        (
            Role::Derivation {
                witnesses: w1,
                steps: s1,
            },
            Role::Derivation {
                witnesses: w2,
                steps: s2,
            },
        ) => w1 == w2 && steps_agree(s1, s2),
        (
            Role::Countermodel {
                things: t1,
                denotations: d1,
                facts: f1,
            },
            Role::Countermodel {
                things: t2,
                denotations: d2,
                facts: f2,
            },
        ) => {
            fn denoted(all: &[Denotation]) -> BTreeSet<(&str, &str)> {
                all.iter().map(|d| (&*d.subject, &*d.thing)).collect()
            }
            fn true_in(all: &[Fact]) -> BTreeSet<(&str, &[String])> {
                all.iter().map(|f| (&*f.predicate, &*f.things)).collect()
            }
            t1 == t2 && denoted(d1) == denoted(d2) && true_in(f1) == true_in(f2)
        }
        _ => false,
    };
    let adds = |o: &Offered| -> BTreeSet<String> {
        o.evidence.adds.iter().map(|a| a.name.clone()).collect()
    };
    content && adds(a) == adds(b)
}

/// Whether the same content also fared the same.
fn attempts_agree(a: &Offered, b: &Offered) -> bool {
    let (x, y) = (a.evidence, b.evidence);
    let problem = |o: &Offered| {
        let problem = o.evidence.problem.as_ref();
        problem.map(|p| {
            (
                p.code.clone(),
                p.step.clone(),
                p.expected.clone(),
                p.actual.clone(),
            )
        })
    };
    let set = |names: &[String]| names.iter().cloned().collect::<BTreeSet<_>>();
    evidence_agrees(a, b)
        && x.attempt == y.attempt
        && problem(a) == problem(b)
        && set(&x.scope) == set(&y.scope)
        && set(&x.waits_for) == set(&y.waits_for)
        && set(&x.not_verified) == set(&y.not_verified)
}

/// Whether each piece of evidence has one like it on the other side.
fn all_matched(a: &[Offered], b: &[Offered], agree: fn(&Offered, &Offered) -> bool) -> bool {
    a.iter().all(|x| b.iter().any(|y| agree(x, y)))
        && b.iter().all(|y| a.iter().any(|x| agree(x, y)))
}

/// The grounds that the verdict on a move relies on, or that its attempts were judged on if it has
/// none. One that is only cited is not among them.
fn relied_on(page: &Page, m: &Move) -> BTreeSet<String> {
    let mut found: BTreeSet<_> = m.rests_on.iter().cloned().collect();
    for e in &m.evidence {
        let settles = m.settled_by.as_ref() == Some(&e.name);
        let is_model = matches!(page.index[e.name.as_str()].role, Role::Countermodel { .. });
        if settles && !is_model {
            found.extend(e.used.iter().map(|u| u.ground.clone()));
        } else if settles || m.settled_by.is_none() {
            found.extend(e.scope.iter().cloned());
        }
    }
    found
}

impl<'a> Comparison<'a> {
    fn sides(&self) -> [(Side, &Page<'a>); 2] {
        [(BEFORE, &self.before), (AFTER, &self.after)]
    }

    /// `only before: …; only after: …`, with a link on the side that has each name.
    fn only_in(&self, before: &[String], after: &[String]) -> Option<String> {
        let mut parts = vec![];
        for (names, page, when) in [
            (only(before, after), &self.before, "before"),
            (only(after, before), &self.after, "after"),
        ] {
            if !names.is_empty() {
                let links = joined(names.iter().map(|name| page.link(name)));
                parts.push(format!("only {when}: {links}"));
            }
        }
        (!parts.is_empty()).then(|| parts.join("; "))
    }

    /// Whether the statement called `name` says the same in both reports.
    fn agreement(&self, name: &str) -> Agreement {
        let mut found = Agreement::default();
        let (Some(a), Some(b)) = (self.before.index.get(name), self.after.index.get(name)) else {
            let missing = "Only one of the reports declares it";
            found.missing.push(missing.to_owned());
            return found;
        };
        if role(a) != role(b) {
            found.differs.push(format!(
                "What it is: {} before, {} after",
                role(a).1,
                role(b).1
            ));
        }
        if a.stated() != b.stated() {
            found.differs.push(
                "The formula is written differently. This page does not tell whether the two \
                 mean the same"
                    .to_owned(),
            );
        }
        if a.note != b.note {
            found.remarks.push("The note on it".to_owned());
        }
        if a.only_under != b.only_under {
            found
                .differs
                .push("The hermeneutics that may use it".to_owned());
        }
        let mut editions = BTreeSet::new();
        self.compare_sources(a, b, "The quoted words", &mut editions, &mut found);

        let both = |page| senses(page, name);
        // A sense that one formula alone uses is part of the difference in the formula.
        for sense in both(&self.before).intersection(&both(&self.after)) {
            let (a, b) = (self.before.index.get(sense), self.after.index.get(sense));
            let (Some(a), Some(b)) = (a, b) else {
                let absent: Vec<_> = [(a, "before"), (b, "after")]
                    .into_iter()
                    .filter_map(|(d, side)| d.is_none().then_some(side))
                    .collect();
                found.missing.push(format!(
                    "What {} stands for. The report {} does not declare it",
                    code(sense),
                    absent.join(" and the one ")
                ));
                continue;
            };
            found.senses.push((*sense).to_owned());
            let mut parts = vec![];
            parts.extend(definitions_differ(&a.role, &b.role));
            if a.note != b.note {
                parts.push("note");
            }
            if a.only_under != b.only_under {
                parts.push("restriction to some hermeneutics");
            }
            if !parts.is_empty() {
                found.differs.push(format!(
                    "What {} stands for: its {}. See it {} and {}",
                    code(sense),
                    parts.join(" and its "),
                    self.before.linked(sense, "before"),
                    self.after.linked(sense, "after"),
                ));
            }
            let title = format!("The words quoted for {}", code(sense));
            self.compare_sources(a, b, &title, &mut editions, &mut found);
        }
        for edition in editions {
            match (
                self.before.index.get(edition),
                self.after.index.get(edition),
            ) {
                (Some(a), Some(b)) if editions_agree(a, b) => {}
                (Some(_), Some(_)) => found.differs.push(format!(
                    "The edition {}. See it {} and {}",
                    code(edition),
                    self.before.linked(edition, "before"),
                    self.after.linked(edition, "after"),
                )),
                _ => found.missing.push(format!(
                    "Which edition {} is. A report does not declare it",
                    code(edition)
                )),
            }
        }
        found
    }

    /// Compares what two declarations quote, and collects the editions that both quote.
    fn compare_sources<'d>(
        &self,
        a: &'d Declaration,
        b: &'d Declaration,
        title: &str,
        editions: &mut BTreeSet<&'d str>,
        found: &mut Agreement,
    ) {
        if a.sources == b.sources {
            editions.extend(a.sources.iter().map(|q| q.edition.as_str()));
            return;
        }
        let quoted = |page: &Page, d: &Declaration| {
            if d.sources.is_empty() {
                return "none".to_owned();
            }
            d.sources.iter().map(|q| page.quoted(q)).collect::<String>()
        };
        found.differs.push(format!(
            "{title}. Before: {}. After: {}",
            quoted(&self.before, a),
            quoted(&self.after, b)
        ));
    }

    fn compared(&self) -> Vec<Pair<'a>> {
        let mut pairs: Vec<Pair> = vec![];
        for before in &self.before.report.moves {
            let mut others = self.after.report.moves.iter();
            if let Some(after) = others.find(|m| m.claim == before.claim) {
                pairs.push(self.pair(before, after));
            }
        }
        // A difference reaches every claim that relies on the one that has it. A claim can come
        // before the one it relies on, so this repeats until nothing is added.
        loop {
            let differ: BTreeSet<_> = pairs
                .iter()
                .filter(|p| !p.is_same())
                .map(|p| p.before.claim.as_str())
                .collect();
            let mut grew = false;
            for pair in &mut pairs {
                let earlier: BTreeSet<_> = [pair.before, pair.after]
                    .into_iter()
                    .flat_map(|m| &m.evidence)
                    .flat_map(|e| e.used.iter().map(|u| &u.ground).chain(&e.waits_for))
                    .filter_map(|name| differ.get(name.as_str()).copied())
                    .collect();
                if earlier.len() > pair.earlier.len() {
                    pair.earlier = earlier.into_iter().collect();
                    grew = true;
                }
            }
            if !grew {
                return pairs;
            }
        }
    }

    fn pair(&self, before: &'a Move, after: &'a Move) -> Pair<'a> {
        let (a, b) = (self.before.report, self.after.report);
        let mut question = self.agreement(&before.claim);
        if a.hermeneutic != b.hermeneutic {
            let calculus = format!(
                "The calculus: {} before, {} after",
                code(&a.hermeneutic),
                code(&b.hermeneutic)
            );
            question.differs.insert(0, calculus);
        }
        let [offered, others] = [self.before.evidence(before), self.after.evidence(after)];
        let mut support = vec![];
        // Only a verified claim has grounds that it rests on.
        if [before, after].map(|m| m.outcome) == [Outcome::Verified; 2]
            && let Some(only) = self.only_in(&before.rests_on, &after.rests_on)
        {
            support.push(format!("What it rests on in the end, {only}"));
        }
        let settling = |m: &Move, all: &[Offered]| {
            let name = m.settled_by.as_ref()?;
            all.iter().position(|o| o.evidence.name == *name)
        };
        match (settling(before, &offered), settling(after, &others)) {
            (Some(i), Some(j)) => support.extend(self.settled(&offered[i], &others[j])),
            (None, None) => {
                if !all_matched(&offered, &others, attempts_agree) {
                    support.push("What was offered, or how it fared. See the evidence".to_owned());
                }
                if let Some(only) = self.only_in(&before.held_up_by, &after.held_up_by) {
                    support.push(format!("Where the trouble starts, {only}"));
                }
            }
            _ => support.push("Evidence settles the claim in one report only".to_owned()),
        }
        let reworded = |names: BTreeSet<String>| -> Vec<String> {
            let shared = names.into_iter().filter(|name| {
                let pages = [&self.before, &self.after];
                pages.iter().all(|p| p.index.contains_key(name.as_str()))
            });
            let changed = shared.filter(|name| !self.agreement(name).is_full());
            changed.map(|name| self.after.link(&name)).collect()
        };
        let mut relied = relied_on(&self.before, before);
        relied.extend(relied_on(&self.after, after));
        let changed = reworded(relied);
        if !changed.is_empty() {
            support.push(format!(
                "What a ground says, or how the report describes it: {}",
                joined(changed)
            ));
        }
        let mut cited_or_judged_on = BTreeSet::new();
        for m in [before, after] {
            cited_or_judged_on.extend(m.from.iter().map(|g| g.name.clone()));
            cited_or_judged_on.extend(m.rests_on.iter().cloned());
            cited_or_judged_on.extend(m.evidence.iter().flat_map(|e| e.scope.clone()));
        }

        let cited = |m: &Move| m.from.iter().map(|g| g.name.clone()).collect::<Vec<_>>();
        let inputs = [
            (
                "the question",
                !(question.differs.is_empty() && question.missing.is_empty()),
            ),
            ("the note on the claim", !question.remarks.is_empty()),
            ("the Lean toolchain", a.lean != b.lean),
            (
                "the enabled rules",
                self.only_in(&a.enabled_rules, &b.enabled_rules).is_some(),
            ),
            (
                "the assumed grounds",
                self.only_in(&a.assumed, &b.assumed).is_some(),
            ),
            (
                "the grounds that the claim cites",
                self.only_in(&cited(before), &cited(after)).is_some(),
            ),
            (
                "what a ground says",
                !reworded(cited_or_judged_on).is_empty(),
            ),
            (
                "the evidence offered",
                !all_matched(&offered, &others, evidence_agrees),
            ),
        ];
        Pair {
            before,
            after,
            question,
            support,
            earlier: vec![],
            inputs: inputs
                .into_iter()
                .filter_map(|(name, differs)| differs.then_some(name))
                .collect(),
        }
    }

    /// How the evidence that settles the claim differs.
    fn settled(&self, a: &Offered, b: &Offered) -> Vec<String> {
        let (x, y) = (a.evidence, b.evidence);
        let mut found = vec![];
        let kinds = [a, b].map(|o| evidence_kind(o.declaration).to_lowercase());
        if kinds[0] != kinds[1] {
            found.push(format!(
                "What settles it: a {} before, a {} after",
                kinds[0], kinds[1]
            ));
            return found;
        }
        let used = |o: &Offered| -> Vec<String> {
            o.evidence.used.iter().map(|u| u.ground.clone()).collect()
        };
        for (title, only) in [
            ("The grounds that it uses", self.only_in(&used(a), &used(b))),
            ("The rules that it uses", self.only_in(&x.rules, &y.rules)),
        ] {
            found.extend(only.map(|only| format!("{title}, {only}")));
        }
        if matches!(a.declaration.role, Role::Countermodel { .. }) {
            for (title, only) in [
                (
                    "The grounds that the countermodel makes true",
                    self.only_in(&x.scope, &y.scope),
                ),
                (
                    "Unverified claims that the countermodel grants",
                    self.only_in(&x.not_verified, &y.not_verified),
                ),
            ] {
                found.extend(only.map(|only| format!("{title}, {only}")));
            }
        }
        if !evidence_agrees(a, b) {
            found.push(format!(
                "The {} itself: {} before, {} after",
                kinds[0],
                self.before.link(&x.name),
                self.after.link(&y.name)
            ));
        }
        found
    }

    /// A link to the comparison of a claim, if both reports have it.
    fn difference(&self, claim: &str) -> Option<String> {
        let n = self.pairs.iter().position(|p| p.before.claim == claim)?;
        Some(format!(
            "<a href=\"#difference-{}\">{}</a>",
            n + 1,
            code(claim)
        ))
    }

    /// What the entry modules chose, which holds for every claim.
    fn selections(&self) -> String {
        let (a, b) = (self.before.report, self.after.report);
        let one = |a: &str, b: &str| {
            if a == b {
                format!("{} in both", code(a))
            } else {
                format!("{} before, {} after. They differ.", code(a), code(b))
            }
        };
        let mut body = "<h2>What was selected</h2>\n<dl>\n".to_owned();
        body += &field("Calculus", &one(&a.hermeneutic, &b.hermeneutic));
        body += &field("Lean toolchain", &one(&a.lean, &b.lean));
        for (what, when, page, names) in [
            (
                "Rules enabled",
                "before",
                &self.before,
                only(&a.enabled_rules, &b.enabled_rules),
            ),
            (
                "Rules enabled",
                "after",
                &self.after,
                only(&b.enabled_rules, &a.enabled_rules),
            ),
            (
                "Grounds assumed",
                "before",
                &self.before,
                only(&a.assumed, &b.assumed),
            ),
            (
                "Grounds assumed",
                "after",
                &self.after,
                only(&b.assumed, &a.assumed),
            ),
        ] {
            let rows: Vec<_> = names.iter().map(|name| self.effect(page, name)).collect();
            let value = if rows.is_empty() {
                "None".to_owned()
            } else {
                bullets(&rows)
            };
            body += &field(&format!("{what} only {when}"), &value);
        }
        for (title, before, after) in [
            ("Rules enabled in both", &a.enabled_rules, &b.enabled_rules),
            ("Grounds assumed in both", &a.assumed, &b.assumed),
        ] {
            let both = before.iter().filter(|name| after.contains(name));
            body += &field(title, &joined(both.map(|name| self.before.link(name))));
        }
        let changed: Vec<_> = grounds(a)
            .into_iter()
            .filter(|d| self.after.index.contains_key(d.name.as_str()))
            .filter_map(|d| {
                let agreement = self.agreement(&d.name);
                (!agreement.is_full()).then(|| self.statement(&d.name, &agreement))
            })
            .collect();
        if !changed.is_empty() {
            body += &field(
                "Grounds that the reports do not describe alike",
                &bullets(&changed),
            );
        }
        body + "</dl>\n"
    }

    /// A selected rule or ground, with the claims whose accepted evidence relies on it.
    fn effect(&self, page: &Page<'a>, name: &str) -> String {
        let relies = |m: &&Move| {
            let direct = m
                .evidence
                .iter()
                .filter(|e| e.attempt == Attempt::Accepted)
                .any(|e| {
                    let is_model =
                        matches!(page.index[e.name.as_str()].role, Role::Countermodel { .. });
                    e.used.iter().any(|u| u.ground == name)
                        || e.rules.iter().any(|rule| rule == name)
                        || (is_model && e.scope.iter().any(|ground| ground == name))
                });
            direct || m.rests_on.iter().any(|ground| ground == name)
        };
        let claims = page.report.moves.iter().filter(relies);
        let claims: Vec<_> = claims
            .map(|m| {
                self.difference(&m.claim)
                    .unwrap_or_else(|| page.link(&m.claim))
            })
            .collect();
        let what = page.index.get(name).map(|d| {
            let formula = d.stated().map_or_default(|f| page.formula(f));
            format!(" ({}): {formula}", role(d).1)
        });
        let effect = if claims.is_empty() {
            "No accepted evidence relies on it, so it supports nothing here.".to_owned()
        } else {
            format!("Accepted evidence relies on it for {}.", claims.join(", "))
        };
        format!("{}{}. {effect}", page.link(name), what.unwrap_or_default())
    }

    fn statement(&self, name: &str, agreement: &Agreement) -> String {
        let all = [&agreement.differs, &agreement.missing, &agreement.remarks];
        let all: Vec<_> = all.into_iter().flatten().cloned().collect();
        format!(
            "{}, {} and {}: {}",
            code(name),
            self.before.linked(name, "before"),
            self.after.linked(name, "after"),
            bullets(&all)
        )
    }

    /// Whether nothing that this page compares differs anywhere.
    fn is_same(&self) -> bool {
        let (a, b) = (self.before.report, self.after.report);
        let count = self.pairs.len();
        self.pairs
            .iter()
            .all(|p| p.is_same() && p.inputs.is_empty())
            && a.moves.len() == count
            && b.moves.len() == count
            && self.pairs.iter().all(|p| {
                let [x, y] = [self.before.evidence(p.before), self.after.evidence(p.after)];
                x.len() == y.len() && all_matched(&x, &y, attempts_agree)
            })
            && grounds(a)
                .iter()
                .filter(|d| self.after.index.contains_key(d.name.as_str()))
                .all(|d| self.agreement(&d.name).is_full())
    }

    fn claims(&self) -> String {
        let rows = self.pairs.iter();
        let mut body = list(
            "Claims in both reports",
            "difference",
            "None.",
            rows.map(|p| (escape(&p.before.claim), p.summary())),
        );
        if self.is_same() {
            body += "<p>No differences. Every claim asks the same question in both reports and \
                     has the same verdict, on the same grounds and evidence.</p>\n";
        }
        let mut alone = vec![];
        for (side, page) in self.sides() {
            for m in &page.report.moves {
                if self.difference(&m.claim).is_none() {
                    alone.push(format!(
                        "Only {}: {} {}",
                        side.name.to_lowercase(),
                        page.link(&m.claim),
                        code(outcome_name(m.outcome))
                    ));
                }
            }
        }
        if !alone.is_empty() {
            let _ = write!(
                body,
                "<h2>Claims in one report only</h2>\n<p>There is nothing to compare them \
                 with.</p>\n{}\n",
                bullets(&alone)
            );
        }
        for (n, pair) in self.pairs.iter().enumerate() {
            let title = format!("Comparison of {}", escape(&pair.before.claim));
            body += &item("difference", n, &title, &self.described(pair));
        }
        body
    }

    fn described(&self, pair: &Pair<'a>) -> String {
        let mut body = self.question(pair);
        body += "<h4>Verdicts</h4>\n<dl>\n";
        body += &field("Compared", &pair.summary());
        for ((side, page), m) in self.sides().into_iter().zip([pair.before, pair.after]) {
            let mut value = format!(
                "{} {}<br>\n{}",
                page.link(&m.claim),
                outcome(m.outcome),
                escape(&m.reason)
            );
            if let Some(name) = &m.settled_by {
                let _ = write!(value, "<br>\nSettled by {}", page.link(name));
            }
            body += &field(side.name, &value);
        }
        let support = if pair.support.is_empty() {
            "None".to_owned()
        } else {
            bullets(&pair.support)
        };
        body += &field("Changes in support", &support);
        if !pair.earlier.is_empty() {
            let earlier = pair.earlier.iter().filter_map(|name| self.difference(name));
            body += &field("Earlier claims that differ", &joined(earlier));
        }
        let mut inputs = if pair.inputs.is_empty() {
            "None".to_owned()
        } else {
            pair.inputs.join(", ")
        };
        inputs += match pair.inputs.len() {
            0 => "",
            1 => ". The reports do not show that this caused a difference.",
            _ => ". Several changed, so no difference can be put down to one of them.",
        };
        body += &field("Changes in what was supplied", &inputs);
        body += "</dl>\n";
        body += &self.grounds(pair);
        body + &self.evidence(pair)
    }

    fn question(&self, pair: &Pair<'a>) -> String {
        let name = &pair.before.claim;
        let mut body = "<h4>The question</h4>\n".to_owned();
        let (a, b) = (
            self.before.index[name.as_str()],
            self.after.index[name.as_str()],
        );
        if a.stated() == b.stated() {
            let f = a.stated().map_or_default(|f| self.before.formula(f));
            let _ = writeln!(body, "<p class=\"formula\">{f}</p>");
        } else {
            for (page, d, when) in [(&self.before, a, "Before"), (&self.after, b, "After")] {
                let f = d.stated().map_or_default(|f| page.formula(f));
                let _ = writeln!(body, "<p class=\"formula\">{when}: {f}</p>");
            }
        }
        if a.sources == b.sources {
            for quotation in &a.sources {
                body += &self.before.quoted(quotation);
            }
            if a.sources.is_empty() {
                body += "<p>Neither report quotes words for this claim.</p>\n";
            }
        }
        let q = &pair.question;
        body += "<dl>\n";
        let same = if !q.differs.is_empty() {
            "No. The outcomes answer different questions."
        } else if !q.missing.is_empty() {
            "The reports do not show it, because something is missing."
        } else {
            "Yes. The calculus, the formula, the quoted words and what they stand for are the same \
             in both reports."
        };
        body += &field("The same question?", same);
        for (title, items) in [
            ("What differs in the question", &q.differs),
            ("What is missing", &q.missing),
            ("What differs beside the question", &q.remarks),
        ] {
            if !items.is_empty() {
                body += &field(title, &bullets(items));
            }
        }
        let senses = q.senses.iter().map(|name| {
            let bare = [&self.before, &self.after].iter().all(|page| {
                let d = page.index[name.as_str()];
                let defined = matches!(d.role, Role::Definition { .. });
                !defined && d.note.is_none() && d.sources.is_empty()
            });
            let bare = if bare {
                " (the reports have only its name)"
            } else {
                ""
            };
            format!("{}{bare}", self.before.link(name))
        });
        body += &field("What it speaks of", &joined(senses));
        body + "</dl>\n"
    }

    /// Every ground that either side cites or uses for the claim, and what the selections changed.
    fn grounds(&self, pair: &Pair<'a>) -> String {
        let mut names: Vec<&str> = vec![];
        for m in [pair.before, pair.after] {
            let evidence = m.evidence.iter().flat_map(|e| {
                let adds = e.adds.iter().map(|a| &a.name);
                adds.chain(&e.scope).chain(e.used.iter().map(|u| &u.ground))
            });
            let from = m.from.iter().map(|g| &g.name);
            names.extend(from.chain(evidence).chain(&m.rests_on).map(String::as_str));
        }
        let (a, b) = (&self.before.report.assumed, &self.after.report.assumed);
        names.extend(only(a, b));
        names.extend(only(b, a));
        let mut seen = BTreeSet::new();
        names.retain(|name| seen.insert(*name));

        let mut body = "<h4>Grounds</h4>\n".to_owned();
        if names.is_empty() {
            body += "<p>None.</p>\n";
        }
        for name in names {
            let page = if self.before.index.contains_key(name) {
                &self.before
            } else {
                &self.after
            };
            let Some(d) = page.index.get(name) else {
                continue;
            };
            let (class, kind) = role(d);
            let _ = write!(
                body,
                "<div class=\"ground {class}\">\n{} ({kind})<br>\n{}\n<dl>\n",
                code(name),
                d.stated().map_or_default(|f| page.formula(f))
            );
            let is_claim = matches!(d.role, Role::Claim { .. });
            let agreement = self.agreement(name);
            let standing = [a, b].map(|assumed| assumed.iter().any(|ground| ground == name));
            let mut said = if agreement.is_full() {
                "The same formula, words and note in both reports. ".to_owned()
            } else {
                self.statement(name, &agreement)
            };
            if !is_claim {
                said += match standing {
                    [true, true] => "Assumed in both.",
                    [true, false] => "Assumed only before.",
                    [false, true] => "Assumed only after.",
                    [false, false] => "Assumed in neither.",
                };
            }
            body += &field("Compared", &said);
            for ((side, page), m) in self.sides().into_iter().zip([pair.before, pair.after]) {
                body += &field(side.name, &use_of(page, m, name));
            }
            body += "</dl>\n</div>\n";
        }
        body
    }

    fn evidence(&self, pair: &Pair<'a>) -> String {
        let [before, after] = [
            self.before.evidence(pair.before),
            self.after.evidence(pair.after),
        ];
        let mut body = "<h4>Evidence</h4>\n<dl>\n".to_owned();
        for (side, page, these, those, other) in [
            (BEFORE, &self.before, &before, &after, &self.after),
            (AFTER, &self.after, &after, &before, &self.before),
        ] {
            let rows: Vec<_> = these
                .iter()
                .map(|o| {
                    let same = those.iter().find(|other| evidence_agrees(o, other));
                    let same = same.map_or_else(
                        || "The other report has no evidence with this content.".to_owned(),
                        |same| {
                            format!(
                                "The other report offers the same as {}.",
                                other.link(&same.evidence.name)
                            )
                        },
                    );
                    format!("{}<br>\n{same}", offered(page, o))
                })
                .collect();
            let value = if rows.is_empty() {
                "None is offered.".to_owned()
            } else {
                bullets(&rows)
            };
            body += &field(side.name, &value);
        }
        body + "</dl>\n"
    }

    /// For each claim, how to get to the same claim in `other` and to their comparison.
    fn switches(&self, this: &Page<'a>, other: &Page<'a>, side: Side) -> BTreeMap<&'a str, String> {
        let moves = this.report.moves.iter();
        moves
            .map(|m| {
                let found = other.report.moves.iter().find(|o| o.claim == m.claim);
                let switch = match (found, self.difference(&m.claim)) {
                    (Some(found), Some(link)) => format!(
                        "<p>Switch to {}: {} {}. Comparison: {link}</p>\n",
                        side.name.to_lowercase(),
                        other.link(&m.claim),
                        code(outcome_name(found.outcome))
                    ),
                    _ => "<p>The other report does not have this claim.</p>\n".to_owned(),
                };
                (m.claim.as_str(), switch)
            })
            .collect()
    }
}

/// How one side stands to a ground of the claim. Only accepted evidence is credited with using it.
fn use_of(page: &Page, m: &Move, name: &str) -> String {
    let Some(d) = page.index.get(name) else {
        return "This report does not declare it.".to_owned();
    };
    let mut parts = vec![];
    if let Role::Claim { .. } = d.role {
        let found = page.report.moves.iter().find(|m| m.claim == name);
        parts.push(found.map_or_else(
            || "an earlier claim, which the report does not judge".to_owned(),
            |m| format!("an earlier claim, {}", code(outcome_name(m.outcome))),
        ));
    } else if page.report.assumed.iter().any(|ground| ground == name) {
        parts.push("assumed".to_owned());
    } else {
        parts.push("not assumed by the entry module".to_owned());
    }
    if m.from.iter().any(|ground| ground.name == name) {
        parts.push("cited by the claim".to_owned());
    }
    let mut uses = vec![];
    for o in page.evidence(m) {
        let e = o.evidence;
        if e.adds.iter().any(|a| a.name == name) {
            parts.push(format!("cited by the evidence {}", page.link(&e.name)));
        }
        if e.attempt != Attempt::Accepted {
            continue;
        }
        if let Some(used) = e.used.iter().find(|u| u.ground == name) {
            let consumed = if used.consumed_by.is_empty() {
                String::new()
            } else {
                format!(", consumed by {}", o.steps(&used.consumed_by))
            };
            uses.push(format!(
                "used in {}: cited by {}{consumed}",
                page.link(&e.name),
                o.steps(&used.cited_by)
            ));
        } else if matches!(o.declaration.role, Role::Countermodel { .. })
            && e.scope.iter().any(|ground| ground == name)
        {
            uses.push(format!("true in the countermodel {}", page.link(&e.name)));
        }
    }
    if uses.is_empty() {
        uses.push(if m.rests_on.iter().any(|ground| ground == name) {
            "behind the claim through an earlier claim".to_owned()
        } else {
            "no accepted evidence uses it".to_owned()
        });
    }
    parts.extend(uses);
    format!("{}: {}.", page.link(name), parts.join("; "))
}

/// A piece of evidence in brief, with links to its steps or its model in the full report.
fn offered(page: &Page, o: &Offered) -> String {
    let e = o.evidence;
    let mut shown = format!(
        "{} {}: {}",
        evidence_kind(o.declaration),
        page.link(&e.name),
        attempt(e.attempt)
    );
    if let Some(problem) = &e.problem {
        let step = problem.step.as_ref();
        let step = step.map_or_else(String::new, |id| format!(" in step {}", o.step(id)));
        let _ = write!(
            shown,
            "<br>\nProblem{step}: {} {}",
            code(&problem.code),
            escape(&page.names.short(&problem.message))
        );
    }
    if !e.waits_for.is_empty() {
        let _ = write!(shown, "<br>\nOpen claims: {}", page.links(&e.waits_for));
    }
    if !e.not_assumed.is_empty() {
        let _ = write!(
            shown,
            "<br>\nCited, but not assumed by the entry module: {}",
            page.links(&e.not_assumed)
        );
    }
    let variables = |all: &[Variable]| {
        joined(all.iter().map(|v| {
            let written = format!("{}: {}", v.name, v.kind);
            code(&page.names.short(&written))
        }))
    };
    match &o.declaration.role {
        Role::Derivation { witnesses, steps } => {
            let _ = write!(
                shown,
                "<br>\nWitnesses: {}<br>\nSteps: {}",
                variables(witnesses),
                joined(steps.iter().map(|step| o.step(&step.id)))
            );
        }
        Role::Countermodel { things, facts, .. } => {
            let _ = write!(
                shown,
                "<br>\nThings: {}<br>\nTrue of them: {}. Nothing else is.",
                variables(things),
                joined(facts.iter().map(|fact| page.fact(fact)))
            );
        }
        _ => {}
    }
    shown
}
