//! Rule assessment: finds every warrant a hermeneutic has for one move.

use super::matching::{Bindings, match_pattern, match_with};
use super::scope::Move;
use crate::hermeneutic::{Hermeneutic, Rule};

/// The kind of a relationship that no rule licenses.
pub const HERMENEUTICAL_LEAP: &str = "hermeneutical_leap";

/// One classification of an assessed move, and its grounds.
///
/// A move has one relationship for each rule that licenses it, or a single leap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relationship {
    /// The ID of the atom the move starts from.
    pub from: String,
    /// The ID of the atom the move arrives at.
    pub to: String,
    /// The licensing rule's kind, or [`HERMENEUTICAL_LEAP`].
    pub kind: String,
    /// The name of the licensing rule. `None` for a leap.
    pub rule: Option<String>,
    /// What the licensing rule's variables stand for. Empty for a leap.
    pub bindings: Bindings,
    /// The IDs of the atoms that satisfy the rule's premise. Empty for a leap.
    pub supporting_atoms: Vec<String>,
    /// Why the move is a leap. `None` when a rule licenses it.
    pub reason: Option<String>,
}

/// Classifies `mv` under every rule of `hermeneutic`.
///
/// Each rule that matches licenses its own relationship, in declaration order, with bindings that
/// owe nothing to the other rules. The order is only for display: no rule takes priority (AS-17).
/// When no rule matches, the result is exactly one leap, so it is never empty.
///
/// Only the two expressions count. Textual order and words such as "Therefore", in the source or
/// as a marker, are not a warrant (FL-3).
#[must_use]
pub fn assess(mv: Move<'_>, hermeneutic: &Hermeneutic) -> Vec<Relationship> {
    let warrants: Vec<_> = hermeneutic
        .rules
        .iter()
        .filter_map(|rule| license(mv, rule))
        .collect();
    if warrants.is_empty() {
        vec![leap(mv, hermeneutic)]
    } else {
        warrants
    }
}

/// The relationship that `rule` licenses for `mv`, if it matches.
fn license(mv: Move<'_>, rule: &Rule) -> Option<Relationship> {
    let bindings = match_pattern(&rule.premise, &mv.from.expression)?;
    let bindings = match_with(&rule.conclusion, &mv.to.expression, bindings)?;
    Some(Relationship {
        from: mv.from.id.clone(),
        to: mv.to.id.clone(),
        kind: rule.kind.clone(),
        rule: Some(rule.name.clone()),
        bindings,
        supporting_atoms: vec![mv.from.id.clone()],
        reason: None,
    })
}

fn leap(mv: Move<'_>, hermeneutic: &Hermeneutic) -> Relationship {
    Relationship {
        from: mv.from.id.clone(),
        to: mv.to.id.clone(),
        kind: HERMENEUTICAL_LEAP.to_owned(),
        rule: None,
        bindings: Bindings::new(),
        supporting_atoms: vec![],
        reason: Some(format!(
            "No matching rule in {} v{}",
            hermeneutic.id, hermeneutic.version
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hermeneutic::PatternArg;
    use crate::hermeneutic::registry;
    use crate::syntax::{Arg, parse};

    /// Assesses the move between the two atoms of `text`.
    fn assess_pair(text: &str, hermeneutic: &Hermeneutic) -> Vec<Relationship> {
        let program = parse(text).unwrap();
        let [from, to] = program.atoms.as_slice() else {
            panic!("expected exactly two atoms");
        };
        assess(Move { from, to }, hermeneutic)
    }

    fn assert_leap(relationships: &[Relationship]) {
        assert_eq!(
            relationships,
            [Relationship {
                from: "A1".to_owned(),
                to: "A2".to_owned(),
                kind: "hermeneutical_leap".to_owned(),
                rule: None,
                bindings: Bindings::new(),
                supporting_atoms: vec![],
                reason: Some("No matching rule in orpheus v1".to_owned()),
            }]
        );
    }

    #[test]
    fn a_matching_rule_licenses_the_move() {
        let relationships = assess_pair(
            "A1 looks_back_before_daylight(Orpheus, Eurydice)\nA2 loses_again(Orpheus, Eurydice)",
            &registry::get("orpheus").unwrap(),
        );
        assert_eq!(
            relationships,
            [Relationship {
                from: "A1".to_owned(),
                to: "A2".to_owned(),
                kind: "narrative_consequence".to_owned(),
                rule: Some("return_condition".to_owned()),
                bindings: Bindings::from([
                    ("x".to_owned(), Arg::Constant("Orpheus".to_owned())),
                    ("y".to_owned(), Arg::Constant("Eurydice".to_owned())),
                ]),
                supporting_atoms: vec!["A1".to_owned()],
                reason: None,
            }]
        );
    }

    #[test]
    fn a_participant_mismatch_is_a_leap() {
        for loss in [
            "loses_again(Orpheus, Persephone)",
            "loses_again(Eurydice, Orpheus)",
        ] {
            let text = format!("A1 looks_back_before_daylight(Orpheus, Eurydice)\nA2 {loss}");
            assert_leap(&assess_pair(&text, &registry::get("orpheus").unwrap()));
        }
    }

    #[test]
    fn a_rule_does_not_license_the_reverse_move() {
        assert_leap(&assess_pair(
            "A1 loses_again(Orpheus, Eurydice)\nA2 looks_back_before_daylight(Orpheus, Eurydice)",
            &registry::get("orpheus").unwrap(),
        ));
    }

    #[test]
    fn an_inference_marker_in_the_source_is_not_a_warrant() {
        assert_leap(&assess_pair(
            "A1 loses_again(Orpheus, Eurydice)\nA2 universal_claim(\"love destroys\")\n   \
             source \"Therefore love destroys.\"\n   marker \"Therefore\"",
            &registry::get("orpheus").unwrap(),
        ));
    }

    #[test]
    fn every_matching_rule_licenses_the_move_with_its_own_bindings() {
        let var = |name: &str| PatternArg::Var(name.to_owned());
        let mut hermeneutic = registry::get("orpheus").unwrap();
        // Uses the same variable names for the opposite roles, so shared bindings would clash.
        let mut swapped = hermeneutic.rules[0].clone();
        swapped.name = "swapped".to_owned();
        swapped.premise.args = vec![var("y"), var("x")];
        swapped.conclusion.args = vec![var("y"), var("x")];
        // Matches the premise and then fails, so it must leave nothing behind.
        let mut failing = hermeneutic.rules[0].clone();
        failing.name = "failing".to_owned();
        failing.conclusion.args = vec![var("y"), var("x")];
        hermeneutic.rules.extend([failing, swapped]);

        let relationships = assess_pair(
            "A1 looks_back_before_daylight(Orpheus, Eurydice)\nA2 loses_again(Orpheus, Eurydice)",
            &hermeneutic,
        );
        let bindings = |x: &str, y: &str| {
            Bindings::from([
                ("x".to_owned(), Arg::Constant(x.to_owned())),
                ("y".to_owned(), Arg::Constant(y.to_owned())),
            ])
        };
        let found: Vec<_> = relationships
            .into_iter()
            .map(|r| (r.rule.unwrap(), r.bindings))
            .collect();
        assert_eq!(
            found,
            [
                (
                    "return_condition".to_owned(),
                    bindings("Orpheus", "Eurydice")
                ),
                ("swapped".to_owned(), bindings("Eurydice", "Orpheus")),
            ]
        );
    }
}
