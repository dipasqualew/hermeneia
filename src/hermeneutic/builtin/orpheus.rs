//! `orpheus`: a reading of the backward glance by the myth's own rules.

use std::collections::BTreeSet;

use crate::hermeneutic::model::{Hermeneutic, Pattern, PatternArg, PredicateSig, Rule};

/// Version 1 of the `orpheus` hermeneutic.
#[must_use]
pub fn orpheus_v1() -> Hermeneutic {
    Hermeneutic {
        id: "orpheus".to_owned(),
        version: "1".to_owned(),
        description: "Reads the story of Orpheus and Eurydice by the myth's internal rules."
            .to_owned(),
        predicates: vec![
            predicate(
                "looks_back_before_daylight",
                &["rescuer", "rescued"],
                "The rescuer looks back at the person being rescued before reaching daylight.",
            ),
            predicate(
                "loses_again",
                &["rescuer", "rescued"],
                "The rescuer loses the person being rescued again.",
            ),
            predicate(
                "universal_claim",
                &["text"],
                "A claim, given as text, that is said to hold in every case.",
            ),
        ],
        rules: vec![Rule {
            name: "return_condition".to_owned(),
            premise: pattern("looks_back_before_daylight", &["x", "y"]),
            conclusion: pattern("loses_again", &["x", "y"]),
            kind: "narrative_consequence".to_owned(),
            gloss: "Looking back at the person being rescued before reaching daylight causes the \
                    rescuer to lose that person again."
                .to_owned(),
        }],
        disabled_rules: BTreeSet::new(),
    }
}

fn predicate(name: &str, roles: &[&str], gloss: &str) -> PredicateSig {
    PredicateSig {
        name: name.to_owned(),
        arity: roles.len(),
        roles: roles.iter().map(ToString::to_string).collect(),
        gloss: gloss.to_owned(),
    }
}

/// A pattern whose arguments are all variables.
fn pattern(predicate: &str, vars: &[&str]) -> Pattern {
    Pattern {
        predicate: predicate.to_owned(),
        args: vars
            .iter()
            .map(|v| PatternArg::Var(v.to_string()))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_its_vocabulary() {
        let signatures: Vec<_> = orpheus_v1()
            .predicates
            .into_iter()
            .map(|p| (p.name, p.arity, p.roles.join(", ")))
            .collect();
        let expected = [
            ("looks_back_before_daylight", 2, "rescuer, rescued"),
            ("loses_again", 2, "rescuer, rescued"),
            ("universal_claim", 1, "text"),
        ]
        .map(|(name, arity, roles)| (name.to_owned(), arity, roles.to_owned()));
        assert_eq!(signatures, expected);
    }

    #[test]
    fn return_condition_links_the_glance_to_the_loss() {
        let orpheus = orpheus_v1();
        let [rule] = orpheus.rules.as_slice() else {
            panic!("expected exactly one rule");
        };
        assert_eq!(rule.name, "return_condition");
        assert_eq!(rule.kind, "narrative_consequence");
        assert_eq!(
            rule.premise,
            pattern("looks_back_before_daylight", &["x", "y"])
        );
        assert_eq!(rule.conclusion, pattern("loses_again", &["x", "y"]));
    }

    #[test]
    fn without_return_condition_leaves_the_original_unchanged() {
        let orpheus = orpheus_v1();
        assert_eq!(orpheus.without_rule("return_condition").rules, []);
        assert_eq!(orpheus, orpheus_v1());
    }
}
