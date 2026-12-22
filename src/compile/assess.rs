//! Rule assessment: classifies one move under a hermeneutic.

use super::matching::{Bindings, match_pattern, match_with};
use super::scope::Move;
use crate::hermeneutic::Hermeneutic;

/// The kind of a relationship that no rule licenses.
pub const HERMENEUTICAL_LEAP: &str = "hermeneutical_leap";

/// An assessed move and the grounds for its classification.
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

/// Classifies `mv` by the first rule, in declaration order, that licenses it.
///
/// Only the two expressions count. Textual order and words such as "Therefore", in the source or
/// as a marker, are not a warrant (FL-3).
#[must_use]
pub fn assess(mv: Move<'_>, hermeneutic: &Hermeneutic) -> Relationship {
    let from = mv.from.id.clone();
    let to = mv.to.id.clone();

    for rule in &hermeneutic.rules {
        let bindings = match_pattern(&rule.premise, &mv.from.expression)
            .and_then(|bindings| match_with(&rule.conclusion, &mv.to.expression, bindings));
        if let Some(bindings) = bindings {
            return Relationship {
                supporting_atoms: vec![from.clone()],
                from,
                to,
                kind: rule.kind.clone(),
                rule: Some(rule.name.clone()),
                bindings,
                reason: None,
            };
        }
    }

    Relationship {
        from,
        to,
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
    use crate::hermeneutic::builtin::orpheus::orpheus_v1;
    use crate::syntax::{Arg, parse};

    /// Assesses the move between the two atoms of `text`.
    fn assess_pair(text: &str, hermeneutic: &Hermeneutic) -> Relationship {
        let program = parse(text).unwrap();
        let [from, to] = program.atoms.as_slice() else {
            panic!("expected exactly two atoms");
        };
        assess(Move { from, to }, hermeneutic)
    }

    fn assert_leap(relationship: &Relationship) {
        assert_eq!(
            *relationship,
            Relationship {
                from: "A1".to_owned(),
                to: "A2".to_owned(),
                kind: "hermeneutical_leap".to_owned(),
                rule: None,
                bindings: Bindings::new(),
                supporting_atoms: vec![],
                reason: Some("No matching rule in orpheus v1".to_owned()),
            }
        );
    }

    #[test]
    fn a_matching_rule_licenses_the_move() {
        let relationship = assess_pair(
            "A1 looks_back_before_daylight(Orpheus, Eurydice)\nA2 loses_again(Orpheus, Eurydice)",
            &orpheus_v1(),
        );
        assert_eq!(
            relationship,
            Relationship {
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
            }
        );
    }

    #[test]
    fn a_participant_mismatch_is_a_leap() {
        for loss in [
            "loses_again(Orpheus, Persephone)",
            "loses_again(Eurydice, Orpheus)",
        ] {
            let text = format!("A1 looks_back_before_daylight(Orpheus, Eurydice)\nA2 {loss}");
            assert_leap(&assess_pair(&text, &orpheus_v1()));
        }
    }

    #[test]
    fn a_rule_does_not_license_the_reverse_move() {
        assert_leap(&assess_pair(
            "A1 loses_again(Orpheus, Eurydice)\nA2 looks_back_before_daylight(Orpheus, Eurydice)",
            &orpheus_v1(),
        ));
    }

    #[test]
    fn an_inference_marker_in_the_source_is_not_a_warrant() {
        assert_leap(&assess_pair(
            "A1 loses_again(Orpheus, Eurydice)\nA2 universal_claim(\"love destroys\")\n   \
             source \"Therefore love destroys.\"\n   marker \"Therefore\"",
            &orpheus_v1(),
        ));
    }

    #[test]
    fn the_first_matching_rule_wins() {
        let mut hermeneutic = orpheus_v1();
        let mut second = hermeneutic.rules[0].clone();
        second.name = "second".to_owned();
        hermeneutic.rules.push(second);
        let text =
            "A1 looks_back_before_daylight(Orpheus, Eurydice)\nA2 loses_again(Orpheus, Eurydice)";

        let rule = |h: &Hermeneutic| assess_pair(text, h).rule;
        assert_eq!(rule(&hermeneutic).as_deref(), Some("return_condition"));
        hermeneutic.rules.reverse();
        assert_eq!(rule(&hermeneutic).as_deref(), Some("second"));
    }
}
