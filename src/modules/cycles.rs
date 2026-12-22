//! Finds circular imports and circular justifications, and marks the evidence they take away.
//!
//! Every link between two members of a cycle is rejected, not only the one that closes the loop.
//! What survives then depends neither on names nor on the order of the text.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::{Declaration, Diagnostic, Link, Literal, Location, Module, Operation, Role};

pub(super) type Graph = BTreeMap<String, Vec<(String, Location)>>;

/// The strongly connected components of a graph. All walks are iterative, so a long chain consumes
/// no Rust call stack.
pub(super) struct Cycles {
    /// Each node after those it leads to, except around a cycle.
    pub order: Vec<String>,
    component: BTreeMap<String, usize>,
    /// One for each component with a cycle.
    pub diagnostics: Vec<Diagnostic>,
}

impl Cycles {
    pub fn find(graph: &Graph, code: &'static str) -> Self {
        let order = postorder(graph);
        let component = components(graph, &order);
        let mut rejected: BTreeMap<usize, Vec<Link>> = BTreeMap::new();
        for (from, edges) in graph {
            for (to, location) in edges {
                if component[from] == component[to] {
                    rejected.entry(component[from]).or_default().push(Link {
                        from: from.clone(),
                        to: to.clone(),
                        location: location.clone(),
                    });
                }
            }
        }
        let mut diagnostics: Vec<_> = rejected
            .into_values()
            .map(|links| diagnostic(links, code))
            .collect();
        diagnostics.sort_by(|a, b| place(&a.location).cmp(&place(&b.location)));
        Self {
            order,
            component,
            diagnostics,
        }
    }

    /// Whether a link between the two, if there is one, is part of a cycle.
    pub fn rejects(&self, from: &str, to: &str) -> bool {
        self.component[from] == self.component[to]
    }
}

fn place(at: &Location) -> (&str, usize) {
    (&at.module, at.span.line)
}

fn postorder(graph: &Graph) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut result = vec![];
    for start in graph.keys() {
        if !seen.insert(start) {
            continue;
        }
        let mut stack = vec![(start, graph[start].iter())];
        while let Some((name, children)) = stack.last_mut() {
            if let Some((child, _)) = children.next() {
                if seen.insert(child) {
                    stack.push((child, graph[child].iter()));
                }
            } else {
                result.push((*name).clone());
                stack.pop();
            }
        }
    }
    result
}

/// Kosaraju's algorithm: walk the reversed links, starting from the nodes that finished last.
fn components(graph: &Graph, order: &[String]) -> BTreeMap<String, usize> {
    let mut reversed: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (from, edges) in graph {
        for (to, _) in edges {
            reversed.entry(to).or_default().push(from);
        }
    }
    let mut component = BTreeMap::new();
    for (number, start) in order.iter().rev().enumerate() {
        let mut stack = vec![start.as_str()];
        while let Some(name) = stack.pop() {
            if !component.contains_key(name) {
                component.insert(name.to_owned(), number);
                stack.extend(reversed.get(name).into_iter().flatten());
            }
        }
    }
    component
}

/// Names one shortest loop, from the first link in the text, and lists every rejected link.
fn diagnostic(mut links: Vec<Link>, code: &'static str) -> Diagnostic {
    links.sort_by(|a, b| (place(&a.location), &a.to).cmp(&(place(&b.location), &b.to)));
    links.dedup_by(|a, b| a.to == b.to && place(&a.location) == place(&b.location));
    let mut outgoing: BTreeMap<&str, Vec<&Link>> = BTreeMap::new();
    for link in &links {
        outgoing.entry(&link.from).or_default().push(link);
    }
    let start = links[0].from.as_str();
    let mut reached: BTreeMap<&str, &Link> = BTreeMap::new();
    let mut queue = VecDeque::from([start]);
    while let Some(name) = queue.pop_front().filter(|_| !reached.contains_key(start)) {
        for link in &outgoing[name] {
            if !reached.contains_key(link.to.as_str()) {
                reached.insert(&link.to, link);
                queue.push_back(&link.to);
            }
        }
    }
    let mut names = vec![start];
    let mut first = reached[start];
    while first.from != start {
        names.push(&first.from);
        first = reached[first.from.as_str()];
    }
    names.push(start);
    names.reverse();
    let mut found = first.location.error(code, names.join(" -> "));
    found.rejected = links;
    found
}

/// The module part of a full name.
fn module(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(module, _)| module)
}

/// Marks what cannot be used because of a cycle, and returns a diagnostic for each mark that no
/// claim will report: those on definitions, principles and the entry's selections.
pub(super) fn reject(
    entry: &str,
    modules: &mut [Module],
    imports: &Cycles,
    justifications: &Cycles,
) -> Vec<Diagnostic> {
    // Definitions first, because any formula can name one.
    let mut circular = Definitions::new();
    let definitions: BTreeMap<_, _> = modules
        .iter()
        .flat_map(|m| &m.declarations)
        .filter_map(|d| match &d.role {
            Role::Definition { expansion } => Some((d.name.as_str(), expansion)),
            _ => None,
        })
        .collect();
    for name in &justifications.order {
        let Some(expansion) = definitions.get(name.as_str()) else {
            continue;
        };
        let is_member = expansion.iter().any(|term| {
            definitions.contains_key(term.predicate.as_str())
                && justifications.rejects(name, &term.predicate)
        });
        let reason = if is_member {
            Some(format!("{name} has a circular definition"))
        } else {
            formula(expansion, module(name), imports, &circular)
        };
        if let Some(reason) = reason {
            circular.insert(name.clone(), Circular { reason, is_member });
        }
    }

    let mut diagnostics = vec![];
    for m in modules {
        for d in &mut m.declarations {
            mark(d, &m.name, imports, justifications, &circular);
            let reported = matches!(d.role, Role::Claim { .. })
                || circular.get(&d.name).is_some_and(|c| c.is_member);
            if let Some(reason) = d.rejected.as_ref().filter(|_| !reported) {
                let message = format!("{} cannot be used: {reason}", d.name);
                diagnostics.push(d.location.error("rejected_evidence", message));
            }
        }
        if m.name == entry {
            for selection in &mut m.enable {
                selection.rejected = across(&selection.name, entry, imports);
                if let Some(reason) = &selection.rejected {
                    let at = Location {
                        module: m.name.clone(),
                        span: selection.span,
                    };
                    diagnostics.push(at.error("rejected_evidence", reason));
                }
            }
        }
    }
    diagnostics
}

/// Why `name` cannot be used in the module `from`, if it comes through a circular import.
fn across(name: &str, from: &str, imports: &Cycles) -> Option<String> {
    let target = module(name);
    (target != from && imports.rejects(from, target))
        .then(|| format!("{name} comes through a circular import"))
}

/// A definition that is part of a cycle or built on one.
struct Circular {
    /// What is wrong at the root, however many definitions lie between.
    reason: String,
    is_member: bool,
}
type Definitions = BTreeMap<String, Circular>;

fn formula(
    literals: &[Literal],
    from: &str,
    imports: &Cycles,
    circular: &Definitions,
) -> Option<String> {
    literals.iter().find_map(|literal| {
        let name = &literal.predicate;
        across(name, from, imports).or_else(|| circular.get(name).map(|c| c.reason.clone()))
    })
}

fn mark(
    d: &mut Declaration,
    from: &str,
    imports: &Cycles,
    justifications: &Cycles,
    circular: &Definitions,
) {
    let formula = |literals: &[Literal]| formula(literals, from, imports, circular);
    d.rejected = match &d.role {
        Role::Primitive | Role::Proposition => None,
        Role::Definition { .. } => circular.get(&d.name).map(|c| c.reason.clone()),
        Role::Assumption {
            premises,
            conclusion,
        }
        | Role::Rule {
            premises,
            conclusion,
            ..
        } => formula(premises).or_else(|| formula(std::slice::from_ref(conclusion))),
        Role::Claim {
            premises,
            conclusion,
            ..
        } => formula(premises).or_else(|| formula(conclusion.as_slice())),
    };
    let Role::Claim { steps, .. } = &mut d.role else {
        return;
    };
    for step in steps {
        step.rejected = match &step.operation {
            Operation::Unfold { input } => formula(std::slice::from_ref(input)),
            Operation::Apply { rule, inputs } => {
                let used = if rule == "*" {
                    None
                } else if justifications.rejects(&d.name, rule) {
                    Some(if *rule == d.name {
                        format!("{rule} relies on itself")
                    } else {
                        format!("{rule} relies on {} in turn", d.name)
                    })
                } else {
                    across(rule, from, imports)
                };
                used.or_else(|| formula(inputs))
            }
            Operation::Opaque { .. } | Operation::Unsupported { .. } => None,
        };
    }
}
