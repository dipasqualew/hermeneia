//! Resolve in the declaring module, never in the caller's namespace.
use std::collections::{BTreeMap, BTreeSet};

use super::cycles::{Cycles, Graph, reject};
use super::{Declaration, Diagnostic, Library, Literal, Location, Module, Operation, Role};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Primitive,
    Proposition,
    Definition,
    Claim,
    /// A claim with no formula, so there is nothing to apply.
    Untranslated,
    Assumption,
    Rule,
}

struct Symbol {
    name: String,
    kind: Kind,
    arity: usize,
    line: usize,
    module: String,
}
type Symbols = BTreeMap<String, Symbol>;

fn symbols(modules: &mut BTreeMap<String, Module>) -> Result<Symbols, Diagnostic> {
    let mut all = Symbols::new();
    for m in modules.values_mut() {
        for d in &mut m.declarations {
            let kind = match d.role {
                Role::Primitive => Kind::Primitive,
                Role::Proposition => Kind::Proposition,
                Role::Definition { .. } => Kind::Definition,
                Role::Assumption { .. } => Kind::Assumption,
                Role::Rule { .. } => Kind::Rule,
                Role::Claim {
                    conclusion: None, ..
                } => Kind::Untranslated,
                Role::Claim { .. } => Kind::Claim,
            };
            let local = d.name.clone();
            d.name = format!("{}.{local}", m.name);
            for alias in std::iter::once(&local).chain(&d.label) {
                let key = format!("{}.{alias}", m.name);
                let symbol = Symbol {
                    name: d.name.clone(),
                    kind,
                    arity: d.parameters.len(),
                    line: d.location.span.line,
                    module: m.name.clone(),
                };
                if all.insert(key.clone(), symbol).is_some() {
                    return Err(d.location.error("duplicate_name", key));
                }
            }
        }
    }
    Ok(all)
}

struct Scope<'a> {
    all: &'a Symbols,
    visible: Vec<&'a str>,
}

impl Scope<'_> {
    fn resolve(&self, name: &mut String, at: &Location) -> Result<&Symbol, Diagnostic> {
        let mut found = None;
        for module in &self.visible {
            let symbol = if name.contains('.') {
                self.all.get(name).filter(|s| s.module == *module)
            } else {
                self.all.get(&format!("{module}.{name}"))
            };
            if let Some(symbol) = symbol {
                if found.is_some() {
                    return Err(at.error("ambiguous_name", format!("qualify {name}")));
                }
                found = Some(symbol);
            }
        }
        let symbol = found.ok_or_else(|| at.error("unbound_name", name.clone()))?;
        name.clone_from(&symbol.name);
        Ok(symbol)
    }

    fn literal(
        &self,
        literal: &mut Literal,
        vars: &[String],
        at: &Location,
    ) -> Result<Kind, Diagnostic> {
        let s = self.resolve(&mut literal.predicate, at)?;
        if !matches!(s.kind, Kind::Primitive | Kind::Definition) {
            return Err(at.error("expected_predicate", &s.name));
        }
        if s.arity != literal.args.len() {
            return Err(at.error("arity", format!("{} expects {} arguments", s.name, s.arity)));
        }
        for v in &literal.args {
            if !vars.contains(v) {
                return Err(at.error("unbound_variable", v));
            }
        }
        Ok(s.kind)
    }

    fn declaration(
        &self,
        d: &mut Declaration,
        edges: &mut Vec<(String, Location)>,
    ) -> Result<(), Diagnostic> {
        let at = &d.location;
        let vars = &d.parameters;
        if vars.iter().collect::<BTreeSet<_>>().len() != vars.len() {
            return Err(at.error("duplicate_variable", &d.name));
        }
        for citation in &mut d.cited_grounds {
            self.resolve(citation, at)?;
        }
        if let Role::Claim {
            demonstrates: Some(target),
            ..
        } = &mut d.role
            && self.resolve(target, at)?.kind != Kind::Proposition
        {
            return Err(at.error("expected_proposition", target.as_str()));
        }
        match &mut d.role {
            Role::Primitive | Role::Proposition => return Ok(()),
            Role::Claim {
                conclusion: None,
                steps,
                ..
            } => {
                if steps.is_empty() {
                    return Err(at.error(
                        "missing_reason",
                        "a claim with no formula needs an opaque or unsupported step",
                    ));
                }
                return Ok(());
            }
            Role::Definition { expansion } => {
                for term in expansion {
                    if self.literal(term, vars, at)? == Kind::Definition {
                        edges.push((term.predicate.clone(), at.clone()));
                    }
                }
                return Ok(());
            }
            Role::Assumption {
                premises,
                conclusion,
            }
            | Role::Rule {
                premises,
                conclusion,
                ..
            }
            | Role::Claim {
                premises,
                conclusion: Some(conclusion),
                ..
            } => {
                for term in &mut *premises {
                    self.literal(term, vars, at)?;
                }
                self.literal(conclusion, vars, at)?;
                for v in vars {
                    if !premises.iter().any(|p| p.args.contains(v)) {
                        return Err(at.error("unbound_premise_variable", v));
                    }
                }
            }
        }
        if let Role::Claim { steps, .. } = &mut d.role {
            for step in steps {
                let at = Location {
                    module: at.module.clone(),
                    span: step.span,
                };
                self.step(&mut step.operation, vars, at, edges)?;
            }
        }
        Ok(())
    }

    fn step(
        &self,
        operation: &mut Operation,
        vars: &[String],
        at: Location,
        edges: &mut Vec<(String, Location)>,
    ) -> Result<(), Diagnostic> {
        let unsupported = |message: String| Err(at.error("unsupported_inference", message));
        match operation {
            Operation::Unfold { input } => {
                if self.literal(input, vars, &at)? != Kind::Definition || input.negative {
                    return unsupported("only a positive definition can unfold".into());
                }
            }
            Operation::Apply { rule, inputs } => {
                for term in inputs {
                    self.literal(term, vars, &at)?;
                }
                if rule != "*" {
                    match self.resolve(rule, &at)?.kind {
                        Kind::Claim => edges.push((rule.clone(), at)),
                        Kind::Assumption => (),
                        Kind::Proposition => {
                            return unsupported(format!(
                                "{rule} is a proposition. Apply a claim that demonstrates it"
                            ));
                        }
                        Kind::Untranslated => {
                            return unsupported(format!("{rule} has no formula to apply"));
                        }
                        _ => return unsupported("expected an assumption or claim".into()),
                    }
                }
            }
            Operation::Opaque { .. } | Operation::Unsupported { .. } => (),
        }
        Ok(())
    }
}

/// Resolves every name in `modules`, in the order of `names`. A cycle is no obstacle, because a name
/// means the same whatever its evidence is worth. Returns what each definition and claim relies on.
fn names(
    names: &[String],
    all: &Symbols,
    modules: &mut BTreeMap<String, Module>,
) -> Result<(Vec<Module>, Graph), Diagnostic> {
    let mut deps = Graph::new();
    let mut sorted = Vec::new();
    for name in names {
        let mut m = modules.remove(name).unwrap();
        let mut visible = vec![name.as_str()];
        for import in &m.imports {
            if !visible.contains(&import.name.as_str()) {
                visible.push(&import.name);
            }
        }
        let scope = Scope { all, visible };
        let mut enabled = BTreeSet::new();
        for r in &mut m.enable {
            let at = Location {
                module: name.clone(),
                span: r.span,
            };
            if !matches!(
                scope.resolve(&mut r.name, &at)?.kind,
                Kind::Assumption | Kind::Rule
            ) {
                return Err(at.error("invalid_selection", &r.name));
            }
            if !enabled.insert(r.name.clone()) {
                return Err(at.error("duplicate_selection", &r.name));
            }
        }
        for d in &mut m.declarations {
            scope.declaration(d, deps.entry(d.name.clone()).or_default())?;
        }
        sorted.push(m);
    }
    Ok((sorted, deps))
}

/// Resolves the modules and marks the evidence that cycles take away.
pub(super) fn library(
    entry: String,
    mut modules: BTreeMap<String, Module>,
) -> Result<Library, Vec<Diagnostic>> {
    let imports = modules
        .iter()
        .map(|(name, m)| {
            let edges = m
                .imports
                .iter()
                .map(|r| {
                    (
                        r.name.clone(),
                        Location {
                            module: name.clone(),
                            span: r.span,
                        },
                    )
                })
                .collect();
            (name.clone(), edges)
        })
        .collect();
    let mut imports = Cycles::find(&imports, "circular_import");
    let mut diagnostics = std::mem::take(&mut imports.diagnostics);
    let resolved = symbols(&mut modules)
        .and_then(|all| names(&imports.order, &all, &mut modules).map(|found| (all, found)));
    let (all, (mut modules, deps)) = match resolved {
        Ok(resolved) => resolved,
        Err(error) => {
            diagnostics.push(error);
            return Err(diagnostics);
        }
    };
    let mut justifications = Cycles::find(&deps, "circular_justification");
    diagnostics.append(&mut justifications.diagnostics);
    for (d, edges) in deps {
        for (target, at) in edges {
            let s = &all[&target];
            if s.kind == Kind::Claim
                && s.module == at.module
                && s.line >= all[&d].line
                && !justifications.rejects(&d, &target)
            {
                diagnostics.push(at.error("forward_reference", target));
                return Err(diagnostics);
            }
        }
    }
    if !diagnostics.is_empty() {
        diagnostics.extend(reject(&entry, &mut modules, &imports, &justifications));
    }
    Ok(Library {
        entry,
        modules,
        diagnostics,
    })
}
