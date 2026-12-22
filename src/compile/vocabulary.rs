//! Compares the atoms of a narration with the vocabulary of a hermeneutic.

use super::compiler::{Diagnostic, Severity};
use crate::hermeneutic::Hermeneutic;
use crate::syntax::Atom;

/// Warns about each atom whose predicate `hermeneutic` does not declare (`W001`) or declares with
/// another number of arguments (`W002`), in narrative order.
///
/// Wrappers are looked through, and opaque text has no predicate to check. A warning has the span
/// of its atom. It never affects how a move is assessed (AS-28).
#[must_use]
pub fn check_vocabulary(atoms: &[Atom], hermeneutic: &Hermeneutic) -> Vec<Diagnostic> {
    atoms
        .iter()
        .filter_map(|atom| {
            let (code, message) = fault(atom, hermeneutic)?;
            Some(Diagnostic {
                code: code.to_owned(),
                severity: Severity::Warning,
                message,
                span: atom.span,
            })
        })
        .collect()
}

/// The code and message of the warning for `atom`, if its predicate is not used as declared.
fn fault(atom: &Atom, hermeneutic: &Hermeneutic) -> Option<(&'static str, String)> {
    let Hermeneutic { id, version, .. } = hermeneutic;
    let predication = atom.expression.predication()?;
    let name = &predication.predicate;
    let actual = predication.args.len();
    match hermeneutic.predicates.iter().find(|p| p.name == *name) {
        None => Some((
            "W001",
            format!("predicate `{name}` is not in the vocabulary of {id} v{version}"),
        )),
        Some(declared) if declared.arity != actual => {
            let noun = if actual == 1 { "argument" } else { "arguments" };
            Some((
                "W002",
                format!(
                    "predicate `{name}` is given {actual} {noun}, but {id} v{version} expects {}",
                    declared.arity
                ),
            ))
        }
        Some(_) => None,
    }
}
