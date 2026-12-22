//! Several rules can license the same move, and each one keeps its own grounds (E7-01).

use hermeneia::compile::{AdjacentForward, compile};
use hermeneia::hermeneutic::Hermeneutic;
use hermeneia::hermeneutic::registry;
use hermeneia::report::{to_json, to_report};
use hermeneia::syntax::parse;
use serde_json::{Value, json};

const PROGRAM: &str = include_str!("../fixtures/backward-glance/program.hn");

/// `orpheus` with two more rules for the glance and the loss. `broken_vow` has the same kind as
/// `return_condition`, and `fear_of_loss` has another.
fn overlapping() -> Hermeneutic {
    let mut hermeneutic = registry::get("orpheus").unwrap();
    for (name, kind) in [
        ("broken_vow", "narrative_consequence"),
        ("fear_of_loss", "psychological_motive"),
    ] {
        let mut rule = hermeneutic.rules[0].clone();
        rule.name = name.to_owned();
        rule.kind = kind.to_owned();
        hermeneutic.rules.push(rule);
    }
    assert_eq!(hermeneutic.validate(), Ok(()));
    hermeneutic
}

fn report_text(hermeneutic: &Hermeneutic) -> String {
    let program = parse(PROGRAM).unwrap();
    let result = compile(&program, hermeneutic, &AdjacentForward);
    to_json(&to_report(&result, hermeneutic))
}

fn report(hermeneutic: &Hermeneutic) -> Value {
    serde_json::from_str(&report_text(hermeneutic)).unwrap()
}

fn licensed(rule: &str, kind: &str) -> Value {
    json!({
        "from": "A1",
        "to": "A2",
        "kind": kind,
        "rule": rule,
        "bindings": { "x": "Orpheus", "y": "Eurydice" },
        "supporting_atoms": ["A1"],
    })
}

fn leap(from: &str, to: &str) -> Value {
    json!({
        "from": from,
        "to": to,
        "kind": "hermeneutical_leap",
        "rule": null,
        "reason": "No matching rule in orpheus v1",
    })
}

#[test]
fn every_matching_rule_is_reported_even_when_kinds_coincide() {
    assert_eq!(
        report(&overlapping())["relationships"],
        json!([
            licensed("return_condition", "narrative_consequence"),
            licensed("broken_vow", "narrative_consequence"),
            licensed("fear_of_loss", "psychological_motive"),
            leap("A2", "A3"),
        ])
    );
}

#[test]
fn reversing_the_rules_changes_only_the_order_within_a_move() {
    let mut reversed = overlapping();
    reversed.rules.reverse();
    assert_eq!(
        report(&reversed)["relationships"],
        json!([
            licensed("fear_of_loss", "psychological_motive"),
            licensed("broken_vow", "narrative_consequence"),
            licensed("return_condition", "narrative_consequence"),
            leap("A2", "A3"),
        ])
    );
}

#[test]
fn disabling_rules_removes_only_their_warrants_until_a_leap_is_left() {
    let two = overlapping().without_rule("fear_of_loss");
    let without_first = two.without_rule("return_condition");
    let without_second = two.without_rule("broken_vow");
    let without_either = without_first.without_rule("broken_vow");

    for (hermeneutic, expected) in [
        (
            &without_first,
            licensed("broken_vow", "narrative_consequence"),
        ),
        (
            &without_second,
            licensed("return_condition", "narrative_consequence"),
        ),
        (&without_either, leap("A1", "A2")),
    ] {
        assert_eq!(
            report(hermeneutic)["relationships"],
            json!([expected, leap("A2", "A3")])
        );
    }
}

#[test]
fn extra_warrants_leave_the_atoms_and_scope_unchanged() {
    let (one, many) = (
        report(&registry::get("orpheus").unwrap()),
        report(&overlapping()),
    );
    for key in ["atoms", "scope", "unassessed", "diagnostics"] {
        assert_eq!(one[key], many[key], "{key}");
    }
}

#[test]
fn compiling_twice_gives_identical_text() {
    assert_eq!(report_text(&overlapping()), report_text(&overlapping()));
}
