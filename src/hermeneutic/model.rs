//! The data that makes up a hermeneutic.
//!
//! These are plain value types with no matching logic. Applying rules to atoms is the
//! compiler's job.

use std::collections::BTreeSet;
use std::fmt;

/// A named, versioned interpretive system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hermeneutic {
    pub id: String,
    pub version: String,
    pub description: String,
    /// The forms of expression it recognises.
    pub predicates: Vec<PredicateSig>,
    /// The rules that license relationships, in declaration order.
    pub rules: Vec<Rule>,
    /// The names of rules taken out by [`Hermeneutic::without_rule`]. Empty for a normal reading.
    pub disabled_rules: BTreeSet<String>,
}

/// A predicate that a hermeneutic recognises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PredicateSig {
    pub name: String,
    pub arity: usize,
    /// The role of each argument, in order.
    pub roles: Vec<String>,
    pub gloss: String,
}

/// An expression with variables, such as `loses_again(x, y)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub predicate: String,
    pub args: Vec<PatternArg>,
}

/// An argument of a [`Pattern`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternArg {
    /// Stands for any ground argument, such as `x`.
    Var(String),
    /// Stands only for the named entity, such as `Orpheus`.
    Constant(String),
}

/// A rule that licenses the move from its premise to its conclusion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub name: String,
    pub premise: Pattern,
    pub conclusion: Pattern,
    /// The kind of relationship the rule licenses, such as `narrative_consequence`.
    pub kind: String,
    pub gloss: String,
}

/// A hermeneutic whose own definition is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidHermeneutic {
    /// A rule's conclusion uses a variable that its premise does not bind.
    UnboundConclusionVariable { rule: String, variable: String },
}

impl fmt::Display for InvalidHermeneutic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnboundConclusionVariable { rule, variable } => write!(
                f,
                "rule `{rule}`: conclusion variable `{variable}` does not appear in the premise"
            ),
        }
    }
}

impl std::error::Error for InvalidHermeneutic {}

impl Hermeneutic {
    /// A copy of this hermeneutic without the rule called `name`.
    ///
    /// The ID and version stay the same, and the name is added to `disabled_rules` so that the
    /// variant can be told apart. If there is no such rule, the copy is identical.
    #[must_use]
    pub fn without_rule(&self, name: &str) -> Self {
        let mut variant = self.clone();
        variant.rules.retain(|rule| rule.name != name);
        if variant.rules.len() < self.rules.len() {
            variant.disabled_rules.insert(name.to_owned());
        }
        variant
    }

    /// Checks that the definition is usable.
    ///
    /// # Errors
    ///
    /// Returns the first rule whose conclusion has a variable that is missing from its premise.
    pub fn validate(&self) -> Result<(), InvalidHermeneutic> {
        for rule in &self.rules {
            for arg in &rule.conclusion.args {
                match arg {
                    PatternArg::Var(variable) if !rule.premise.args.contains(arg) => {
                        return Err(InvalidHermeneutic::UnboundConclusionVariable {
                            rule: rule.name.clone(),
                            variable: variable.clone(),
                        });
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn var(name: &str) -> PatternArg {
        PatternArg::Var(name.to_owned())
    }

    fn constant(name: &str) -> PatternArg {
        PatternArg::Constant(name.to_owned())
    }

    fn rule(name: &str, premise: Vec<PatternArg>, conclusion: Vec<PatternArg>) -> Rule {
        Rule {
            name: name.to_owned(),
            premise: Pattern {
                predicate: "p".to_owned(),
                args: premise,
            },
            conclusion: Pattern {
                predicate: "q".to_owned(),
                args: conclusion,
            },
            kind: "consequence".to_owned(),
            gloss: String::new(),
        }
    }

    fn hermeneutic(rules: Vec<Rule>) -> Hermeneutic {
        Hermeneutic {
            id: "test".to_owned(),
            version: "1".to_owned(),
            description: String::new(),
            predicates: vec![],
            rules,
            disabled_rules: BTreeSet::new(),
        }
    }

    #[test]
    fn without_rule_removes_only_the_named_rule() {
        let original = hermeneutic(vec![rule("a", vec![], vec![]), rule("b", vec![], vec![])]);
        let before = original.clone();

        let variant = original.without_rule("a");
        assert_eq!(variant.rules, [rule("b", vec![], vec![])]);
        assert_eq!(variant.disabled_rules, BTreeSet::from(["a".to_owned()]));
        assert_eq!(original, before);
        assert_eq!(original.without_rule("missing"), original);
    }

    #[test]
    fn validate_rejects_an_unbound_conclusion_variable() {
        let bad = hermeneutic(vec![
            rule("good", vec![var("x")], vec![var("x")]),
            rule("bad", vec![var("x")], vec![var("x"), var("z")]),
        ]);
        let error = bad.validate().unwrap_err();
        assert_eq!(
            error,
            InvalidHermeneutic::UnboundConclusionVariable {
                rule: "bad".to_owned(),
                variable: "z".to_owned(),
            }
        );
        assert_eq!(
            error.to_string(),
            "rule `bad`: conclusion variable `z` does not appear in the premise"
        );
    }

    #[test]
    fn a_premise_constant_does_not_bind_a_variable_of_the_same_name() {
        let bad = hermeneutic(vec![rule("r", vec![constant("X")], vec![var("X")])]);
        assert!(bad.validate().is_err());
    }

    #[test]
    fn validate_accepts_conclusion_constants_and_unused_premise_variables() {
        let good = hermeneutic(vec![rule(
            "r",
            vec![var("x"), var("y")],
            vec![constant("Hades"), var("x")],
        )]);
        assert_eq!(good.validate(), Ok(()));
    }
}
