//! The data that makes up a hermeneutic.
//!
//! These are plain value types with no matching logic. Applying rules to atoms is the
//! compiler's job.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// A named, versioned interpretive system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hermeneutic {
    pub id: String,
    pub version: String,
    pub description: String,
    /// The name of the entry module, which has the `reading` line.
    pub module: String,
    /// The modules that the entry imports directly, in the order written.
    pub imports: Vec<String>,
    /// The forms of expression it recognises.
    pub predicates: Vec<PredicateSig>,
    /// Every rule the reading selects, in declaration order. It includes the disabled ones, so that
    /// they can still be inspected. Only [`Hermeneutic::active_rules`] license relationships.
    pub rules: Vec<Rule>,
    /// The names of rules switched off by [`Hermeneutic::without_rule`]. Empty for a normal reading.
    pub disabled_rules: BTreeSet<String>,
}

/// A predicate that a hermeneutic recognises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PredicateSig {
    pub name: String,
    /// The name of the module that declares it.
    pub module: String,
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
    /// The name of the module that declares it.
    pub module: String,
    pub premise: Pattern,
    pub conclusion: Pattern,
    /// The kind of relationship the rule licenses, such as `narrative_consequence`.
    pub kind: String,
    pub gloss: String,
}

/// A rule's premise and conclusion, without the names of its variables.
type Condition<'a> = [(&'a str, Vec<Slot<'a>>); 2];

/// An argument of a [`Condition`].
#[derive(Debug, PartialEq, Eq)]
enum Slot<'a> {
    /// A variable, numbered by its first appearance in the rule.
    Var(usize),
    Constant(&'a str),
}

impl Rule {
    /// What the rule matches. Two rules license the same moves exactly when these are equal.
    fn condition(&self) -> Condition<'_> {
        let mut variables: Vec<&str> = vec![];
        [&self.premise, &self.conclusion].map(|pattern| {
            let slots = pattern.args.iter().map(|arg| match arg {
                PatternArg::Constant(name) => Slot::Constant(name),
                PatternArg::Var(name) => Slot::Var(
                    variables
                        .iter()
                        .position(|seen| seen == name)
                        .unwrap_or_else(|| {
                            variables.push(name);
                            variables.len() - 1
                        }),
                ),
            });
            (pattern.predicate.as_str(), slots.collect())
        })
    }
}

/// A hermeneutic whose own definition is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidHermeneutic {
    /// Two predicates have the same name, whatever their arities.
    DuplicatePredicate { predicate: String },
    /// A predicate's arity differs from the number of roles it names.
    RoleCount {
        predicate: String,
        arity: usize,
        roles: usize,
    },
    /// Two rules have the same name.
    DuplicateRule { rule: String },
    /// A rule uses a predicate that the vocabulary does not declare.
    UndeclaredPredicate { rule: String, predicate: String },
    /// A rule gives a predicate another number of arguments than the vocabulary declares.
    WrongArity {
        rule: String,
        predicate: String,
        expected: usize,
        actual: usize,
    },
    /// A rule's conclusion uses a variable that its premise does not bind.
    UnboundConclusionVariable { rule: String, variable: String },
}

impl fmt::Display for InvalidHermeneutic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicatePredicate { predicate } => {
                write!(f, "predicate `{predicate}` is declared more than once")
            }
            Self::RoleCount {
                predicate,
                arity,
                roles,
            } => write!(
                f,
                "predicate `{predicate}`: the arity is {arity}, but the number of roles is {roles}"
            ),
            Self::DuplicateRule { rule } => {
                write!(f, "rule `{rule}` is declared more than once")
            }
            Self::UndeclaredPredicate { rule, predicate } => {
                write!(f, "rule `{rule}`: predicate `{predicate}` is not declared")
            }
            Self::WrongArity {
                rule,
                predicate,
                expected,
                actual,
            } => write!(
                f,
                "rule `{rule}`: the arity of `{predicate}` is {expected}, but it is given {actual}"
            ),
            Self::UnboundConclusionVariable { rule, variable } => write!(
                f,
                "rule `{rule}`: conclusion variable `{variable}` does not appear in the premise"
            ),
        }
    }
}

impl std::error::Error for InvalidHermeneutic {}

impl Hermeneutic {
    /// Whether `rule` can license relationships, because it has not been switched off.
    #[must_use]
    pub fn is_active(&self, rule: &Rule) -> bool {
        !self.disabled_rules.contains(&rule.name)
    }

    /// The rules that license relationships, in declaration order.
    pub fn active_rules(&self) -> impl Iterator<Item = &Rule> {
        self.rules.iter().filter(|rule| self.is_active(rule))
    }

    /// A copy of this hermeneutic with the rule called `name` switched off.
    ///
    /// The ID, version and definitions stay the same, and the name is added to `disabled_rules` so
    /// that the variant can be told apart. If there is no such rule, the copy is identical.
    #[must_use]
    pub fn without_rule(&self, name: &str) -> Self {
        let mut variant = self.clone();
        if self.rules.iter().any(|rule| rule.name == name) {
            variant.disabled_rules.insert(name.to_owned());
        }
        variant
    }

    /// The groups of active rules that license exactly the same moves, because their patterns are
    /// the same up to the names of the variables. Their kinds and notes may differ.
    ///
    /// Groups, and the rules in each, are in declaration order. A rule that shares its condition
    /// with no other is left out. This is for inspection only: every rule still gives its own
    /// relationship (AS-17).
    #[must_use]
    pub fn shared_conditions(&self) -> Vec<Vec<&Rule>> {
        let mut groups: Vec<(Condition<'_>, Vec<&Rule>)> = vec![];
        for rule in self.active_rules() {
            let condition = rule.condition();
            match groups.iter_mut().find(|(other, _)| *other == condition) {
                Some((_, rules)) => rules.push(rule),
                None => groups.push((condition, vec![rule])),
            }
        }
        groups
            .into_iter()
            .map(|(_, rules)| rules)
            .filter(|rules| rules.len() > 1)
            .collect()
    }

    /// Checks that the definition is usable.
    ///
    /// Predicate names and rule names must be unique, each predicate must have as many roles as
    /// arguments, and each rule must use declared predicates with the right number of arguments and
    /// bind every variable of its conclusion in its premise. Rules with different names may have
    /// identical patterns.
    ///
    /// # Errors
    ///
    /// Returns the first fault, looking at the vocabulary before the rules.
    pub fn validate(&self) -> Result<(), InvalidHermeneutic> {
        let mut arities = BTreeMap::new();
        for predicate in &self.predicates {
            if arities.insert(&predicate.name, predicate.arity).is_some() {
                return Err(InvalidHermeneutic::DuplicatePredicate {
                    predicate: predicate.name.clone(),
                });
            }
            if predicate.arity != predicate.roles.len() {
                return Err(InvalidHermeneutic::RoleCount {
                    predicate: predicate.name.clone(),
                    arity: predicate.arity,
                    roles: predicate.roles.len(),
                });
            }
        }

        let mut names = BTreeSet::new();
        for rule in &self.rules {
            if !names.insert(&rule.name) {
                return Err(InvalidHermeneutic::DuplicateRule {
                    rule: rule.name.clone(),
                });
            }
            for pattern in [&rule.premise, &rule.conclusion] {
                let Some(&expected) = arities.get(&pattern.predicate) else {
                    return Err(InvalidHermeneutic::UndeclaredPredicate {
                        rule: rule.name.clone(),
                        predicate: pattern.predicate.clone(),
                    });
                };
                if expected != pattern.args.len() {
                    return Err(InvalidHermeneutic::WrongArity {
                        rule: rule.name.clone(),
                        predicate: pattern.predicate.clone(),
                        expected,
                        actual: pattern.args.len(),
                    });
                }
            }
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
            module: "Test".to_owned(),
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

    fn signature(name: &str, arity: usize) -> PredicateSig {
        PredicateSig {
            name: name.to_owned(),
            module: "Test".to_owned(),
            arity,
            roles: (1..=arity).map(|n| format!("role{n}")).collect(),
            gloss: String::new(),
        }
    }

    /// A hermeneutic that declares `p` and `q` with the given arities.
    fn hermeneutic(p: usize, q: usize, rules: Vec<Rule>) -> Hermeneutic {
        Hermeneutic {
            id: "test".to_owned(),
            version: "1".to_owned(),
            description: String::new(),
            module: "Test".to_owned(),
            imports: vec![],
            predicates: vec![signature("p", p), signature("q", q)],
            rules,
            disabled_rules: BTreeSet::new(),
        }
    }

    #[test]
    fn without_rule_switches_off_only_the_named_rule() {
        let original = hermeneutic(
            0,
            0,
            vec![rule("a", vec![], vec![]), rule("b", vec![], vec![])],
        );
        let before = original.clone();

        let variant = original.without_rule("a");
        let active: Vec<_> = variant.active_rules().collect();
        assert_eq!(active, [&rule("b", vec![], vec![])]);
        assert_eq!(variant.rules, original.rules);
        assert_eq!(variant.without_rule("a"), variant);
        assert_eq!(variant.disabled_rules, BTreeSet::from(["a".to_owned()]));
        assert_eq!(original, before);
        assert_eq!(original.without_rule("missing"), original);
    }

    /// The names in each group of rules with the same condition.
    fn shared(hermeneutic: &Hermeneutic) -> Vec<Vec<&str>> {
        let groups = hermeneutic.shared_conditions().into_iter();
        groups
            .map(|rules| rules.iter().map(|rule| rule.name.as_str()).collect())
            .collect()
    }

    #[test]
    fn a_condition_is_shared_when_only_names_and_kinds_differ() {
        let mut renamed = rule("renamed", vec![var("a"), var("b")], vec![var("a")]);
        renamed.kind = "motive".to_owned();
        let all = hermeneutic(
            2,
            1,
            vec![
                rule("second", vec![var("x"), var("y")], vec![var("y")]),
                rule("first", vec![var("x"), var("y")], vec![var("x")]),
                rule("same", vec![var("x"), var("x")], vec![var("x")]),
                renamed,
                rule("swapped", vec![var("y"), var("x")], vec![var("x")]),
                rule("named", vec![constant("x"), var("y")], vec![constant("x")]),
                rule("other", vec![constant("z"), var("y")], vec![constant("z")]),
            ],
        );
        assert_eq!(
            shared(&all),
            [vec!["second", "swapped"], vec!["first", "renamed"]]
        );
        assert_eq!(shared(&all.without_rule("first")), [["second", "swapped"]]);
    }

    #[test]
    fn the_same_arguments_of_other_predicates_are_another_condition() {
        let mut back = rule("back", vec![var("x")], vec![var("x")]);
        std::mem::swap(&mut back.premise, &mut back.conclusion);
        let there = rule("there", vec![var("x")], vec![var("x")]);
        let both = hermeneutic(1, 1, vec![there, back]);
        assert_eq!(shared(&both), Vec::<Vec<&str>>::new());
    }

    #[test]
    fn validate_rejects_an_unbound_conclusion_variable() {
        let bad = hermeneutic(
            1,
            2,
            vec![
                rule("good", vec![var("x")], vec![var("x"), var("x")]),
                rule("bad", vec![var("x")], vec![var("x"), var("z")]),
            ],
        );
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
        let bad = hermeneutic(1, 1, vec![rule("r", vec![constant("X")], vec![var("X")])]);
        assert_eq!(
            bad.validate(),
            Err(InvalidHermeneutic::UnboundConclusionVariable {
                rule: "r".to_owned(),
                variable: "X".to_owned(),
            })
        );
    }

    #[test]
    fn validate_accepts_conclusion_constants_and_unused_premise_variables() {
        let good = hermeneutic(
            2,
            2,
            vec![rule(
                "r",
                vec![var("x"), var("y")],
                vec![constant("Hades"), var("x")],
            )],
        );
        assert_eq!(good.validate(), Ok(()));
    }

    /// A valid hermeneutic, so that a test can break one thing at a time.
    fn valid() -> Hermeneutic {
        let pair = || vec![var("x"), var("y")];
        let valid = hermeneutic(
            2,
            1,
            vec![
                rule("first", pair(), vec![var("x")]),
                rule("second", pair(), vec![var("x")]),
            ],
        );
        assert_eq!(valid.validate(), Ok(()), "identical patterns are allowed");
        valid
    }

    #[test]
    fn validate_names_each_fault_in_the_vocabulary() {
        let mut duplicate = valid();
        duplicate.predicates.push(signature("p", 3));
        let mut roles = valid();
        roles.predicates[0].roles.pop();
        for (bad, message) in [
            (duplicate, "predicate `p` is declared more than once"),
            (
                roles,
                "predicate `p`: the arity is 2, but the number of roles is 1",
            ),
        ] {
            assert_eq!(bad.validate().unwrap_err().to_string(), message);
        }
    }

    #[test]
    fn validate_names_each_fault_in_a_rule() {
        let broken = |change: fn(&mut Rule)| {
            let mut bad = valid();
            change(&mut bad.rules[1]);
            bad.validate().unwrap_err().to_string()
        };
        assert_eq!(
            broken(|r| r.name = "first".to_owned()),
            "rule `first` is declared more than once"
        );
        assert_eq!(
            broken(|r| r.premise.predicate = "s".to_owned()),
            "rule `second`: predicate `s` is not declared"
        );
        assert_eq!(
            broken(|r| r.conclusion.predicate = "s".to_owned()),
            "rule `second`: predicate `s` is not declared"
        );
        assert_eq!(
            broken(|r| r.premise.args.truncate(1)),
            "rule `second`: the arity of `p` is 2, but it is given 1"
        );
        assert_eq!(
            broken(|r| r.conclusion.args.push(var("y"))),
            "rule `second`: the arity of `q` is 1, but it is given 2"
        );
    }
}
