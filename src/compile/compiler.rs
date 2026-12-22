//! Compiles a parsed narration under a hermeneutic.

use super::assess::{Relationship, assess};
use super::scope::{Move, ScopePolicy};
use super::vocabulary::check_vocabulary;
use crate::hermeneutic::Hermeneutic;
use crate::syntax::{Atom, Program, Span};

/// The outcome of compiling a program. It borrows the program's atoms, which never change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileResult<'a> {
    pub atoms: &'a [Atom],
    /// Every relationship of each move in scope: one per licensing rule, a single leap, or a single
    /// indeterminate result. Moves are in scope order, and the rules of one move are in declaration
    /// order (AS-17), so the same pair of atoms can appear several times.
    pub relationships: Vec<Relationship>,
    /// The moves outside the scope. These are not leaps.
    pub unassessed: Vec<Move<'a>>,
    /// The name of the scope policy.
    pub scope: &'static str,
    /// Warnings about atoms outside the vocabulary, in narrative order.
    pub diagnostics: Vec<Diagnostic>,
}

/// An observation about a program that did not stop it from compiling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub span: Span,
}

/// How serious a [`Diagnostic`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// Checks that `hermeneutic` is the one that the program's header names, if it has a header.
///
/// The ID and the version must both be the same text. Rules that were switched off do not matter,
/// because they change neither (AS-23).
///
/// # Errors
///
/// Returns `H001`, located at the header, when they differ. The program should not be compiled
/// under `hermeneutic` then.
pub fn check_header(program: &Program, hermeneutic: &Hermeneutic) -> Result<(), Diagnostic> {
    match &program.header {
        Some(header) if header.id != hermeneutic.id || header.version != hermeneutic.version => {
            Err(Diagnostic {
                code: "H001".to_owned(),
                severity: Severity::Error,
                message: format!(
                    "program is written for {} v{}, but the hermeneutic given is {} v{}",
                    header.id, header.version, hermeneutic.id, hermeneutic.version
                ),
                span: header.span,
            })
        }
        _ => Ok(()),
    }
}

/// Compiles `program` under `hermeneutic`, assessing the moves that `scope` selects.
///
/// Every valid program compiles, even when every move is a leap or indeterminate, or its predicates
/// are outside the vocabulary. The hermeneutic is
/// expected to pass [`Hermeneutic::validate`], and the program to pass [`check_header`].
#[must_use]
pub fn compile<'a>(
    program: &'a Program,
    hermeneutic: &Hermeneutic,
    scope: &dyn ScopePolicy,
) -> CompileResult<'a> {
    let atoms = program.atoms.as_slice();
    CompileResult {
        atoms,
        relationships: scope
            .moves(atoms)
            .into_iter()
            .flat_map(|mv| assess(mv, hermeneutic))
            .collect(),
        unassessed: scope.unassessed(atoms),
        scope: scope.name(),
        diagnostics: check_vocabulary(atoms, hermeneutic),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::AdjacentForward;
    use crate::hermeneutic::registry;
    use crate::syntax::parse;

    const REFERENCE: &str = include_str!("../../fixtures/backward-glance/program.hn");

    /// Each relationship as `(from, to, kind)`.
    fn kinds<'r>(result: &'r CompileResult) -> Vec<(&'r str, &'r str, &'r str)> {
        result
            .relationships
            .iter()
            .map(|r| (r.from.as_str(), r.to.as_str(), r.kind.as_str()))
            .collect()
    }

    #[test]
    fn the_reference_has_one_consequence_and_one_leap() {
        let program = parse(REFERENCE).unwrap();
        let result = compile(
            &program,
            &registry::get("orpheus").unwrap(),
            &AdjacentForward,
        );

        assert_eq!(result.atoms, program.atoms);
        assert_eq!(result.scope, "adjacent_forward");
        assert_eq!(result.diagnostics, []);
        assert_eq!(
            kinds(&result),
            [
                ("A1", "A2", "narrative_consequence"),
                ("A2", "A3", "hermeneutical_leap"),
            ]
        );
        assert_eq!(
            result.unassessed,
            [Move {
                from: &program.atoms[0],
                to: &program.atoms[2],
            }]
        );
    }

    #[test]
    fn without_the_return_rule_both_moves_are_leaps() {
        let program = parse(REFERENCE).unwrap();
        let reference = compile(
            &program,
            &registry::get("orpheus").unwrap(),
            &AdjacentForward,
        );
        let control = compile(
            &program,
            &registry::get("orpheus")
                .unwrap()
                .without_rule("return_condition"),
            &AdjacentForward,
        );

        assert_eq!(
            kinds(&control),
            [
                ("A1", "A2", "hermeneutical_leap"),
                ("A2", "A3", "hermeneutical_leap"),
            ]
        );
        assert_eq!(control.atoms, reference.atoms);
        assert_eq!(control.unassessed, reference.unassessed);
    }

    #[test]
    fn programs_without_moves_compile() {
        for text in ["", "A1 loses_again(Orpheus, Eurydice)"] {
            let program = parse(text).unwrap();
            let result = compile(
                &program,
                &registry::get("orpheus").unwrap(),
                &AdjacentForward,
            );
            assert_eq!(result.atoms, program.atoms);
            assert_eq!(result.relationships, []);
            assert_eq!(result.unassessed, []);
        }
    }
}
