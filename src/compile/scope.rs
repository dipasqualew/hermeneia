//! Scope policies: which moves between atoms get assessed.
//!
//! A policy knows nothing about hermeneutics or rules.

use crate::syntax::Atom;

/// An ordered pair of atoms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move<'a> {
    pub from: &'a Atom,
    pub to: &'a Atom,
}

/// Chooses which moves to assess.
pub trait ScopePolicy {
    /// The policy's name, as it appears in the report.
    fn name(&self) -> &'static str;

    /// The moves to assess, in a stable order.
    fn moves<'a>(&self, atoms: &'a [Atom]) -> Vec<Move<'a>>;

    /// The forward moves that the policy leaves out, in a stable order. These are never leaps.
    fn unassessed<'a>(&self, atoms: &'a [Atom]) -> Vec<Move<'a>>;
}

/// Assesses each atom against the one that directly follows it (AS-4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AdjacentForward;

impl ScopePolicy for AdjacentForward {
    fn name(&self) -> &'static str {
        "adjacent_forward"
    }

    fn moves<'a>(&self, atoms: &'a [Atom]) -> Vec<Move<'a>> {
        atoms
            .iter()
            .zip(atoms.iter().skip(1))
            .map(|(from, to)| Move { from, to })
            .collect()
    }

    fn unassessed<'a>(&self, atoms: &'a [Atom]) -> Vec<Move<'a>> {
        atoms
            .iter()
            .enumerate()
            .flat_map(|(i, from)| atoms.iter().skip(i + 2).map(move |to| Move { from, to }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::parse;

    /// The assessed and unassessed pairs of a program with `n` atoms.
    fn pairs(n: usize) -> (Vec<String>, Vec<String>) {
        let lines: Vec<_> = (1..=n).map(|i| format!("A{i} p(X)")).collect();
        let program = parse(&lines.join("\n")).unwrap();
        let ids = |moves: Vec<Move>| {
            moves
                .iter()
                .map(|m| format!("{}-{}", m.from.id, m.to.id))
                .collect()
        };
        (
            ids(AdjacentForward.moves(&program.atoms)),
            ids(AdjacentForward.unassessed(&program.atoms)),
        )
    }

    #[test]
    fn fewer_than_two_atoms_give_no_pairs() {
        assert_eq!(pairs(0), (vec![], vec![]));
        assert_eq!(pairs(1), (vec![], vec![]));
    }

    #[test]
    fn every_forward_pair_is_either_assessed_or_unassessed() {
        let (moves, unassessed) = pairs(4);
        assert_eq!(moves, ["A1-A2", "A2-A3", "A3-A4"]);
        assert_eq!(unassessed, ["A1-A3", "A1-A4", "A2-A4"]);
    }
}
