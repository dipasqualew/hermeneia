//! Settles what each name means in the module that uses it, then types, permissions and order.

use std::collections::{BTreeMap, BTreeSet};

use super::super::cycles::{Cycles, Graph};
use super::super::{import_graph, parse::start};
use super::{
    CLASSICAL, Citation, Declaration, Diagnostic, Evidence, Formula, Ground, Location, Module,
    Move, Reason, Reconstruction, Reference, Role, Span, Standing, Term, Variable,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Edition,
    Type,
    Subject,
    Primitive,
    Definition,
    Premise,
    Commitment,
    Claim,
    Derivation,
    Countermodel,
}

impl Kind {
    pub(super) fn of(role: &Role) -> Self {
        match role {
            Role::Edition { .. } => Self::Edition,
            Role::Type => Self::Type,
            Role::Subject { .. } => Self::Subject,
            Role::Primitive { .. } => Self::Primitive,
            Role::Definition { .. } => Self::Definition,
            Role::Premise { .. } => Self::Premise,
            Role::Commitment { .. } => Self::Commitment,
            Role::Claim { .. } => Self::Claim,
            Role::Derivation { .. } => Self::Derivation,
            Role::Countermodel { .. } => Self::Countermodel,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Edition => "edition",
            Self::Type => "type",
            Self::Subject => "subject",
            Self::Primitive => "primitive",
            Self::Definition => "definition",
            Self::Premise => "premise",
            Self::Commitment => "commitment",
            Self::Claim => "claim",
            Self::Derivation => "derivation",
            Self::Countermodel => "countermodel",
        }
    }
}

const PREDICATE: [Kind; 2] = [Kind::Primitive, Kind::Definition];
const GROUND: [Kind; 3] = [Kind::Premise, Kind::Commitment, Kind::Claim];

struct Symbol {
    name: String,
    module: String,
    line: usize,
    kind: Kind,
}

type Symbols = BTreeMap<String, Symbol>;

/// The types of each predicate's arguments, and the type of each subject.
type Signatures = BTreeMap<String, Vec<String>>;

fn symbols(modules: &mut [Module]) -> Result<Symbols, Diagnostic> {
    let mut all = Symbols::new();
    for m in modules {
        for d in &mut m.declarations {
            d.name = format!("{}.{}", m.name, d.name);
            let symbol = Symbol {
                name: d.name.clone(),
                module: m.name.clone(),
                line: d.location.span.line,
                kind: Kind::of(&d.role),
            };
            if all.insert(d.name.clone(), symbol).is_some() {
                return Err(d.location.error("duplicate_name", &d.name));
            }
        }
    }
    Ok(all)
}

/// What one module can see.
struct Scope<'a> {
    module: &'a str,
    all: &'a Symbols,
    visible: Vec<&'a str>,
}

impl<'a> Scope<'a> {
    fn new(m: &'a Module, all: &'a Symbols) -> Self {
        let mut visible = vec![m.name.as_str()];
        for import in &m.imports {
            if !visible.contains(&import.name.as_str()) {
                visible.push(&import.name);
            }
        }
        Self {
            module: &m.name,
            all,
            visible,
        }
    }

    fn at(&self, span: Span) -> Location {
        Location {
            module: self.module.to_owned(),
            span,
        }
    }

    /// Replaces `name` by the full name of what it means here, which must be of one of the `kinds`.
    fn resolve(
        &self,
        name: &mut String,
        kinds: &[Kind],
        code: &'static str,
        at: &Location,
    ) -> Result<&'a Symbol, Diagnostic> {
        let mut found = self.visible.iter().filter_map(|module| {
            if name.contains('.') {
                self.all.get(name).filter(|s| s.module == *module)
            } else {
                self.all.get(&format!("{module}.{name}"))
            }
        });
        let Some(symbol) = found.next() else {
            let hidden = self.all.values().find(|s| {
                s.name == *name || s.name.strip_prefix(&s.module) == Some(&format!(".{name}"))
            });
            let message = match hidden {
                Some(s) => format!("{name} is not visible here. Import {} to use it", s.module),
                None => format!("nothing visible here is called {name}"),
            };
            return Err(at.error("unbound_name", message));
        };
        let others: Vec<_> = found.map(|s| s.name.as_str()).collect();
        if !others.is_empty() {
            let message = format!("qualify {name}: {} or {}", symbol.name, others.join(" or "));
            return Err(at.error("ambiguous_name", message));
        }
        if !kinds.contains(&symbol.kind) {
            let expected: Vec<_> = kinds.iter().map(|k| k.name()).collect();
            let message = format!(
                "{} is a {}, expected a {}",
                symbol.name,
                symbol.kind.name(),
                expected.join(" or ")
            );
            return Err(at.error(code, message));
        }
        name.clone_from(&symbol.name);
        Ok(symbol)
    }

    /// Resolves the type of each variable. No two can have one name.
    fn variables(&self, variables: &mut [Variable], at: &Location) -> Result<(), Diagnostic> {
        let mut seen = BTreeSet::new();
        for v in variables {
            self.type_name(&mut v.kind, at)?;
            if !seen.insert(&v.name) {
                return Err(at.error("duplicate_variable", &v.name));
            }
        }
        Ok(())
    }

    fn type_name(&self, name: &mut String, at: &Location) -> Result<(), Diagnostic> {
        self.resolve(name, &[Kind::Type], "expected_type", at)?;
        Ok(())
    }

    /// Resolves the edition of each quotation.
    fn sources(&self, d: &mut Declaration) -> Result<(), Diagnostic> {
        for source in &mut d.sources {
            let at = self.at(source.at);
            let edition = &mut source.edition;
            self.resolve(edition, &[Kind::Edition], "expected_edition", &at)?;
        }
        Ok(())
    }

    fn signatures(&self, d: &mut Declaration, all: &mut Signatures) -> Result<(), Diagnostic> {
        match &mut d.role {
            Role::Subject { kind } => {
                self.type_name(kind, &d.location)?;
                all.insert(d.name.clone(), vec![kind.clone()]);
            }
            Role::Primitive { parameters } | Role::Definition { parameters, .. } => {
                self.variables(parameters, &d.location)?;
                let types = parameters.iter().map(|p| p.kind.clone()).collect();
                all.insert(d.name.clone(), types);
            }
            _ => (),
        }
        Ok(())
    }

    fn citations(
        &self,
        citations: &mut [Citation],
        cited: &mut Vec<(String, Location)>,
    ) -> Result<(), Diagnostic> {
        for c in citations {
            self.ground(&mut c.name, self.at(c.span), cited)?;
        }
        Ok(())
    }

    fn ground(
        &self,
        name: &mut String,
        at: Location,
        cited: &mut Vec<(String, Location)>,
    ) -> Result<(), Diagnostic> {
        self.resolve(name, &GROUND, "invalid_ground", &at)?;
        cited.push((name.clone(), at));
        Ok(())
    }
}

/// Resolves the formulas of one instruction, and collects the predicates they use.
struct Formulas<'a> {
    scope: &'a Scope<'a>,
    signatures: &'a Signatures,
    witnesses: &'a [Variable],
    at: Location,
    used: Vec<String>,
}

impl<'a> Formulas<'a> {
    fn new(
        scope: &'a Scope<'a>,
        signatures: &'a Signatures,
        witnesses: &'a [Variable],
        at: Location,
    ) -> Self {
        Self {
            scope,
            signatures,
            witnesses,
            at,
            used: vec![],
        }
    }

    fn check(&mut self, f: &mut Formula, bound: &mut Vec<Variable>) -> Result<(), Diagnostic> {
        match f {
            Formula::Holds { predicate, args } => {
                let types = args
                    .iter_mut()
                    .map(|t| self.term(t, bound))
                    .collect::<Result<Vec<_>, _>>()?;
                self.applies(predicate, &PREDICATE, "expected_predicate", &types)
            }
            Formula::And(a, b)
            | Formula::Implies {
                condition: a,
                result: b,
            } => {
                self.check(a, bound)?;
                self.check(b, bound)
            }
            Formula::Not(a) => self.check(a, bound),
            Formula::Every(binder) | Formula::Some(binder) => {
                let v = &mut binder.variable;
                self.scope.type_name(&mut v.kind, &self.at)?;
                if bound
                    .iter()
                    .chain(self.witnesses)
                    .any(|other| other.name == v.name)
                {
                    let message = format!("{} already has a meaning here", v.name);
                    return Err(self.at.error("duplicate_variable", message));
                }
                bound.push(v.clone());
                self.check(&mut binder.body, bound)?;
                bound.pop();
                Ok(())
            }
        }
    }

    /// Settles what a term is, and returns its type. The nearest meaning counts: a bound variable,
    /// then a witness, then a subject.
    fn term(&self, term: &mut Term, bound: &[Variable]) -> Result<String, Diagnostic> {
        let (Term::Variable(name) | Term::Witness(name) | Term::Subject(name)) = &mut *term;
        if let Some(v) = bound.iter().find(|v| v.name == *name) {
            return Ok(v.kind.clone());
        }
        if let Some(w) = self.witnesses.iter().find(|w| w.name == *name) {
            *term = Term::Witness(w.name.clone());
            return Ok(w.kind.clone());
        }
        self.scope
            .resolve(name, &[Kind::Subject], "expected_subject", &self.at)?;
        let kind = self.signatures[name.as_str()][0].clone();
        *term = Term::Subject(std::mem::take(name));
        Ok(kind)
    }

    /// Checks a predicate against the types of its arguments.
    fn applies(
        &mut self,
        predicate: &mut String,
        kinds: &[Kind],
        code: &'static str,
        types: &[String],
    ) -> Result<(), Diagnostic> {
        self.scope.resolve(predicate, kinds, code, &self.at)?;
        let expected = &self.signatures[predicate.as_str()];
        if expected.len() != types.len() {
            let message = format!("{predicate} expects {} arguments", expected.len());
            return Err(self.at.error("arity", message));
        }
        for (i, (expected, actual)) in expected.iter().zip(types).enumerate() {
            if expected != actual {
                let message = format!(
                    "argument {} of {predicate} is a {actual}, expected a {expected}",
                    i + 1
                );
                return Err(self.at.error("type_mismatch", message));
            }
        }
        self.used.push(predicate.clone());
        Ok(())
    }
}

/// What the declarations say about each other.
#[derive(Default)]
struct Relations {
    /// What each definition and claim relies on, for finding cycles.
    graph: Graph,
    /// Each claim with a ground that it or its evidence cites.
    cited: Vec<(String, String, Location)>,
    /// The predicates in each definition.
    definitions: BTreeMap<String, Vec<String>>,
    /// The predicates in propositions and evidence.
    used: Vec<(String, Location)>,
    /// The evidence for each claim, in order.
    evidence: BTreeMap<String, Vec<String>>,
}

fn declaration(
    scope: &Scope,
    signatures: &Signatures,
    d: &mut Declaration,
    relations: &mut Relations,
) -> Result<(), Diagnostic> {
    let at = d.location.clone();
    scope.sources(d)?;
    let is_premise = matches!(d.role, Role::Premise { .. });
    match &mut d.role {
        Role::Edition { .. } | Role::Type | Role::Subject { .. } | Role::Primitive { .. } => (),
        Role::Definition {
            parameters,
            formula,
        } => {
            let mut context = Formulas::new(scope, signatures, &[], at.clone());
            context.check(formula, &mut parameters.clone())?;
            let edges = relations.graph.entry(d.name.clone()).or_default();
            for name in &context.used {
                if scope.all[name].kind == Kind::Definition {
                    edges.push((name.clone(), at.clone()));
                }
            }
            relations.definitions.insert(d.name.clone(), context.used);
        }
        Role::Premise { formula } | Role::Commitment { formula } => {
            if is_premise && d.sources.is_empty() {
                let message = "a premise needs the words that assert it. Use a commitment for \
                               what the editor adds";
                return Err(at.error("missing_source", message));
            }
            let mut context = Formulas::new(scope, signatures, &[], at.clone());
            context.check(formula, &mut vec![])?;
            relations.uses(context.used, &at);
        }
        Role::Claim { formula, from } => {
            let mut context = Formulas::new(scope, signatures, &[], at.clone());
            context.check(formula, &mut vec![])?;
            relations.uses(context.used, &at);
            let mut cited = vec![];
            scope.citations(from, &mut cited)?;
            relations.graph.entry(d.name.clone()).or_default();
            relations.cites(&d.name, cited, scope.all);
        }
        Role::Derivation { .. } => derivation(scope, signatures, d, relations)?,
        Role::Countermodel { .. } => countermodel(scope, signatures, d, relations)?,
    }
    Ok(())
}

/// Resolves the steps of a derivation, and checks their shape and order.
fn derivation(
    scope: &Scope,
    signatures: &Signatures,
    d: &mut Declaration,
    relations: &mut Relations,
) -> Result<(), Diagnostic> {
    let at = d.location.clone();
    let Role::Derivation {
        of,
        adds,
        witnesses,
        steps,
    } = &mut d.role
    else {
        return Ok(());
    };
    scope.resolve(of, &[Kind::Claim], "expected_claim", &at)?;
    let mut cited = vec![];
    scope.citations(adds, &mut cited)?;
    scope.variables(witnesses, &at)?;
    let ids: Vec<String> = steps.iter().map(|s| s.id.clone()).collect();
    for (i, step) in steps.iter_mut().enumerate() {
        let at = scope.at(step.span);
        if ids[..i].contains(&step.id) {
            return Err(at.error("duplicate_name", &step.id));
        }
        let mut context = Formulas::new(scope, signatures, witnesses, at.clone());
        context.check(&mut step.concludes, &mut vec![])?;
        match &mut step.reason {
            Reason::Suppose => (),
            Reason::Ground { ground } => {
                scope.ground(ground, at.clone(), &mut cited)?;
            }
            Reason::Rule {
                rule,
                steps,
                subject,
            } => {
                application(rule, steps, subject.is_some(), &ids, i, &at)?;
                if let Some(subject) = subject {
                    context.term(subject, &[])?;
                }
            }
        }
        relations.uses(context.used, &at);
    }
    relations.offers(&d.name, of, cited, scope.all);

    Ok(())
}

/// Resolves a countermodel. Whether it is one is for the Lean checker to say.
fn countermodel(
    scope: &Scope,
    signatures: &Signatures,
    d: &mut Declaration,
    relations: &mut Relations,
) -> Result<(), Diagnostic> {
    let at = d.location.clone();
    let Role::Countermodel {
        of,
        adds,
        things,
        denotations,
        facts,
    } = &mut d.role
    else {
        return Ok(());
    };
    scope.resolve(of, &[Kind::Claim], "expected_claim", &at)?;
    let mut cited = vec![];
    scope.citations(adds, &mut cited)?;
    scope.variables(things, &at)?;
    let type_of =
        |name: &String, at: &Location| match things.iter().find(|thing| thing.name == *name) {
            Some(thing) => Ok(thing.kind.clone()),
            None => Err(at.error("unbound_name", format!("the model has no thing {name}"))),
        };
    for denotation in denotations {
        let at = scope.at(denotation.span);
        let subject = &mut denotation.subject;
        scope.resolve(subject, &[Kind::Subject], "expected_subject", &at)?;
        let expected = &signatures[subject.as_str()][0];
        let actual = type_of(&denotation.thing, &at)?;
        if *expected != actual {
            let message = format!("{subject} is a {expected}, but the thing is a {actual}");
            return Err(at.error("type_mismatch", message));
        }
    }
    for fact in facts {
        let at = scope.at(fact.span);
        let types = fact
            .things
            .iter()
            .map(|thing| type_of(thing, &at))
            .collect::<Result<Vec<_>, _>>()?;
        let mut context = Formulas::new(scope, signatures, &[], at.clone());
        let kinds = [Kind::Primitive];
        context.applies(&mut fact.predicate, &kinds, "expected_primitive", &types)?;
        relations.uses(context.used, &at);
    }
    relations.offers(&d.name, of, cited, scope.all);

    Ok(())
}

/// Checks the shape of a rule application. Whether it is right, and whether the rule is enabled, is
/// for the Lean checker to say.
fn application(
    rule: &str,
    cited: &[String],
    has_subject: bool,
    ids: &[String],
    step: usize,
    at: &Location,
) -> Result<(), Diagnostic> {
    let Some(known) = CLASSICAL.rules.iter().find(|r| r.name == rule) else {
        return Err(at.error("unknown_rule", format!("no calculus has a rule {rule}")));
    };
    if known.steps.len() != cited.len() || known.names_subject != has_subject {
        let message = format!("expected {}", known.form());
        return Err(at.error("wrong_application", message));
    }
    for id in cited {
        match ids.iter().position(|other| other == id) {
            Some(i) if i < step => (),
            Some(_) => {
                let message = format!("{id} is not an earlier step");
                return Err(at.error("forward_reference", message));
            }
            None => return Err(at.error("unbound_name", format!("no step is called {id}"))),
        }
    }
    Ok(())
}

impl Relations {
    fn uses(&mut self, predicates: Vec<String>, at: &Location) {
        self.used
            .extend(predicates.into_iter().map(|p| (p, at.clone())));
    }

    fn cites(&mut self, claim: &str, cited: Vec<(String, Location)>, all: &Symbols) {
        for (ground, at) in cited {
            if all[&ground].kind == Kind::Claim {
                // Every claim has an entry, even one whose module is still to come.
                self.graph.entry(ground.clone()).or_default();
                let edges = self.graph.entry(claim.to_owned()).or_default();
                edges.push((ground.clone(), at.clone()));
            }
            self.cited.push((claim.to_owned(), ground, at));
        }
    }

    fn offers(
        &mut self,
        evidence: &str,
        claim: &str,
        cited: Vec<(String, Location)>,
        all: &Symbols,
    ) {
        let offered = self.evidence.entry(claim.to_owned()).or_default();
        offered.push(evidence.to_owned());
        self.cites(claim, cited, all);
    }

    /// A definition passes on every restriction of what it is built from, so an alias frees nothing.
    /// `order` has each definition after those it uses.
    fn permitted(
        &self,
        modules: &[Module],
        order: &[String],
        hermeneutic: &str,
    ) -> Result<(), Diagnostic> {
        let mut barred: BTreeMap<&str, String> = BTreeMap::new();
        for d in modules.iter().flat_map(|m| &m.declarations) {
            if !d.only_under.is_empty() && !d.only_under.iter().any(|h| h == hermeneutic) {
                let allowed = d.only_under.join(" or ");
                barred.insert(&d.name, format!("{} is only for {allowed}", d.name));
            }
        }
        for name in order {
            let mut parts = self.definitions.get(name).into_iter().flatten();
            let reason = parts.find_map(|part| barred.get(part.as_str()));
            if let Some(reason) = reason.cloned() {
                barred.entry(name).or_insert(reason);
            }
        }
        for (predicate, at) in &self.used {
            if let Some(reason) = barred.get(predicate.as_str()) {
                let message =
                    format!("{predicate} cannot be used under {hermeneutic}, because {reason}");
                return Err(at.error("restricted_sense", message));
            }
        }
        Ok(())
    }

    /// A move cannot rest on what the text has not said yet. A commitment has no place in the text.
    fn in_order(&self, modules: &[Module], all: &Symbols) -> Result<(), Diagnostic> {
        let mut before: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for m in modules {
            let mut earlier = BTreeSet::new();
            for import in &m.imports {
                earlier.insert(import.name.as_str());
                earlier.extend(&before[import.name.as_str()]);
            }
            before.insert(&m.name, earlier);
        }
        for (claim, ground, at) in &self.cited {
            let (claim, ground) = (&all[claim], &all[ground]);
            let is_later = if claim.module == ground.module {
                ground.line >= claim.line
            } else {
                before[ground.module.as_str()].contains(claim.module.as_str())
            };
            if is_later && ground.kind != Kind::Commitment {
                let message = format!("{} comes after {}", ground.name, claim.name);
                return Err(at.error("forward_reference", message));
            }
        }
        Ok(())
    }
}

/// What a module selects: the hermeneutic, its rules, and the premises and commitments.
struct Selection {
    hermeneutic: &'static str,
    rules: BTreeSet<String>,
    assumed: BTreeSet<String>,
}

/// Returns `None` for a module that selects no hermeneutic.
fn selection(m: &Module, all: &Symbols) -> Result<Option<Selection>, Diagnostic> {
    let scope = Scope::new(m, all);
    let once = |names: &mut BTreeSet<String>, name: String, at: &Location| {
        if names.contains(&name) {
            return Err(at.error("duplicate_selection", name));
        }
        names.insert(name);
        Ok(())
    };
    let mut assumed = BTreeSet::new();
    for r in &m.assume {
        let at = scope.at(r.span);
        let mut name = r.name.clone();
        let kinds = [Kind::Premise, Kind::Commitment];
        scope.resolve(&mut name, &kinds, "invalid_selection", &at)?;
        once(&mut assumed, name, &at)?;
    }
    let Some(Reference { name, span, .. }) = &m.hermeneutic else {
        return match m.enable.first() {
            Some(r) => Err(scope.at(r.span).error(
                "missing_hermeneutic",
                "select a hermeneutic to enable its rules",
            )),
            None => Ok(None),
        };
    };
    if name != CLASSICAL.name {
        let message = format!("{name} is not implemented (known: {})", CLASSICAL.name);
        return Err(scope.at(*span).error("unknown_hermeneutic", message));
    }
    let mut rules = BTreeSet::new();
    for r in &m.enable {
        let at = scope.at(r.span);
        if !CLASSICAL.rules.iter().any(|rule| rule.name == r.name) {
            let message = format!("{name} has no rule {}", r.name);
            return Err(at.error("unknown_rule", message));
        }
        once(&mut rules, r.name.clone(), &at)?;
    }
    Ok(Some(Selection {
        hermeneutic: CLASSICAL.name,
        rules,
        assumed,
    }))
}

fn moves(
    modules: &[Module],
    all: &Symbols,
    selected: &Selection,
    evidence: &BTreeMap<String, Vec<String>>,
) -> Vec<Move> {
    let declarations: BTreeMap<_, _> = modules
        .iter()
        .flat_map(|m| &m.declarations)
        .map(|d| (d.name.as_str(), d))
        .collect();
    let grounds = |citations: &[Citation]| {
        let ground = |c: &Citation| {
            let kind = all[&c.name].kind;
            Ground {
                name: c.name.clone(),
                role: kind.name(),
                standing: match kind {
                    Kind::Claim => Standing::Claimed,
                    _ if selected.assumed.contains(&c.name) => Standing::Assumed,
                    _ => Standing::NotAssumed,
                },
            }
        };
        citations.iter().map(ground).collect()
    };
    let offered = |name: &String| {
        let (Role::Derivation { adds, .. } | Role::Countermodel { adds, .. }) =
            &declarations[name.as_str()].role
        else {
            unreachable!("{name} is evidence")
        };
        Evidence {
            name: name.clone(),
            role: all[name].kind.name(),
            adds: grounds(adds),
        }
    };
    let claims = modules.iter().flat_map(|m| &m.declarations);
    claims
        .filter_map(|d| match &d.role {
            Role::Claim { from, .. } => Some(Move {
                claim: d.name.clone(),
                from: grounds(from),
                evidence: evidence
                    .get(&d.name)
                    .into_iter()
                    .flatten()
                    .map(offered)
                    .collect(),
            }),
            _ => None,
        })
        .collect()
}

/// Modules whose names, types and order are settled. Permissions are not yet checked, because they
/// depend on what is selected.
struct Settled {
    modules: Vec<Module>,
    all: Symbols,
    relations: Relations,
    /// Each definition and claim after those it relies on.
    order: Vec<String>,
    /// What the entry selects.
    selected: Option<Selection>,
}

/// Puts each module after those it imports.
fn in_import_order(mut modules: BTreeMap<String, Module>) -> Result<Vec<Module>, Vec<Diagnostic>> {
    let imports = Cycles::find(&import_graph(&modules), "circular_import");
    if !imports.diagnostics.is_empty() {
        return Err(imports.diagnostics);
    }
    let order = imports.order.iter();
    Ok(order.filter_map(|name| modules.remove(name)).collect())
}

/// Settles the editions that are quoted, and nothing else.
pub(super) fn quotations(
    modules: BTreeMap<String, Module>,
) -> Result<Vec<Module>, Vec<Diagnostic>> {
    let mut modules = in_import_order(modules)?;
    let all = symbols(&mut modules)?;
    for m in &mut modules {
        let mut declarations = std::mem::take(&mut m.declarations);
        let scope = Scope::new(m, &all);
        for d in &mut declarations {
            scope.sources(d)?;
        }
        m.declarations = declarations;
    }
    Ok(modules)
}

fn settle(entry: &str, modules: BTreeMap<String, Module>) -> Result<Settled, Vec<Diagnostic>> {
    let mut modules = in_import_order(modules)?;
    let all = symbols(&mut modules)?;
    let mut signatures = Signatures::new();
    for m in &mut modules {
        let mut declarations = std::mem::take(&mut m.declarations);
        let scope = Scope::new(m, &all);
        for d in &mut declarations {
            scope.signatures(d, &mut signatures)?;
        }
        m.declarations = declarations;
    }
    let mut relations = Relations::default();
    let mut selected = None;
    for m in &mut modules {
        let mut declarations = std::mem::take(&mut m.declarations);
        let selection = selection(m, &all)?;
        if m.name == entry {
            selected = selection;
        }
        let scope = Scope::new(m, &all);
        for d in &mut declarations {
            declaration(&scope, &signatures, d, &mut relations)?;
        }
        m.declarations = declarations;
    }
    let justifications = Cycles::find(&relations.graph, "circular_justification");
    if !justifications.diagnostics.is_empty() {
        return Err(justifications.diagnostics);
    }
    relations.in_order(&modules, &all)?;
    Ok(Settled {
        modules,
        all,
        relations,
        order: justifications.order,
        selected,
    })
}

/// Settles the module `entry` alone, which need not select a hermeneutic. Its restricted senses are
/// left for whoever uses them.
pub(super) fn module(
    entry: &str,
    modules: BTreeMap<String, Module>,
) -> Result<Module, Vec<Diagnostic>> {
    let settled = settle(entry, modules)?;
    let mut modules = settled.modules.into_iter();
    Ok(modules
        .find(|m| m.name == entry)
        .expect("the entry is settled"))
}

pub(super) fn reconstruction(
    entry: String,
    modules: BTreeMap<String, Module>,
) -> Result<Reconstruction, Vec<Diagnostic>> {
    let Settled {
        modules,
        all,
        relations,
        order,
        selected,
    } = settle(&entry, modules)?;
    let selected = selected.ok_or_else(|| {
        let message = "the entry module selects none. Add a line such as `hermeneutic classical`";
        start(&entry).error("missing_hermeneutic", message)
    })?;
    relations.permitted(&modules, &order, selected.hermeneutic)?;

    let moves = moves(&modules, &all, &selected, &relations.evidence);
    let declarations = modules.iter().flat_map(|m| &m.declarations);
    Ok(Reconstruction {
        hermeneutic: selected.hermeneutic.to_owned(),
        enabled_rules: CLASSICAL
            .rules
            .iter()
            .filter(|rule| selected.rules.contains(rule.name))
            .map(|rule| rule.name.to_owned())
            .collect(),
        assumed: declarations
            .filter(|d| selected.assumed.contains(&d.name))
            .map(|d| d.name.clone())
            .collect(),
        entry,
        modules,
        moves,
    })
}
