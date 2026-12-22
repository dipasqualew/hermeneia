//! One-way matching of rule patterns against ground expressions (AS-5).

use std::collections::BTreeMap;

use crate::hermeneutic::{Pattern, PatternArg};
use crate::syntax::{Arg, Expression};

/// What each pattern variable stands for, ordered by variable name.
pub type Bindings = BTreeMap<String, Arg>;

/// Matches `pattern` against `expression`, starting with no bindings.
#[must_use]
pub fn match_pattern(pattern: &Pattern, expression: &Expression) -> Option<Bindings> {
    match_with(pattern, expression, Bindings::new())
}

/// Matches `pattern` against `expression`, extending `bindings`.
///
/// A variable that is already bound matches only an equal argument. A pattern constant matches
/// only a constant: the string `"Orpheus"` is not the entity `Orpheus`. A pattern is always plain,
/// so it never matches a wrapped expression such as `not(…)` (AS-13), nor an opaque one.
pub(super) fn match_with(
    pattern: &Pattern,
    expression: &Expression,
    mut bindings: Bindings,
) -> Option<Bindings> {
    let predication = expression.as_plain()?;
    if pattern.predicate != predication.predicate || pattern.args.len() != predication.args.len() {
        return None;
    }
    for (pattern_arg, arg) in pattern.args.iter().zip(&predication.args) {
        let matches = match pattern_arg {
            PatternArg::Constant(name) => matches!(arg, Arg::Constant(value) if value == name),
            PatternArg::Var(name) => {
                bindings.entry(name.clone()).or_insert_with(|| arg.clone()) == arg
            }
        };
        if !matches {
            return None;
        }
    }
    Some(bindings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::Predication;

    fn var(name: &str) -> PatternArg {
        PatternArg::Var(name.to_owned())
    }

    fn named(name: &str) -> PatternArg {
        PatternArg::Constant(name.to_owned())
    }

    fn constant(name: &str) -> Arg {
        Arg::Constant(name.to_owned())
    }

    fn string(text: &str) -> Arg {
        Arg::String(text.to_owned())
    }

    /// Matches `p(pattern…)` against `p(args…)`.
    fn match_args(pattern: Vec<PatternArg>, args: Vec<Arg>) -> Option<Bindings> {
        let pattern = Pattern {
            predicate: "p".to_owned(),
            args: pattern,
        };
        let expression = Expression::Plain(Predication {
            predicate: "p".to_owned(),
            args,
        });
        match_pattern(&pattern, &expression)
    }

    #[test]
    fn variables_bind_to_constants_and_strings() {
        assert_eq!(
            match_args(vec![var("x"), var("y")], vec![constant("A"), string("b")]),
            Some(Bindings::from([
                ("x".to_owned(), constant("A")),
                ("y".to_owned(), string("b")),
            ]))
        );
    }

    #[test]
    fn repeated_variables_bind_consistently() {
        let twice = || vec![var("x"), var("x")];
        assert!(match_args(twice(), vec![constant("A"), constant("A")]).is_some());
        assert_eq!(
            match_args(twice(), vec![constant("A"), constant("B")]),
            None
        );
        assert_eq!(match_args(twice(), vec![constant("A"), string("A")]), None);
    }

    #[test]
    fn constants_match_only_the_same_constant() {
        assert_eq!(
            match_args(vec![named("A")], vec![constant("A")]),
            Some(Bindings::new())
        );
        assert_eq!(match_args(vec![named("A")], vec![constant("B")]), None);
        assert_eq!(match_args(vec![named("A")], vec![string("A")]), None);
    }

    #[test]
    fn predicate_and_arity_must_match() {
        assert_eq!(match_args(vec![var("x")], vec![]), None);
        assert_eq!(match_args(vec![], vec![constant("A")]), None);

        let pattern = Pattern {
            predicate: "p".to_owned(),
            args: vec![],
        };
        let expression = Expression::Plain(Predication {
            predicate: "q".to_owned(),
            args: vec![],
        });
        assert_eq!(match_pattern(&pattern, &expression), None);
    }
}
