//! Negation, modality and attribution reach the report, and no rule mistakes them for the plain
//! statement (E2-03).

use hermeneia::compile::{AdjacentForward, compile};
use hermeneia::hermeneutic::registry;
use hermeneia::report::{to_json, to_report};
use hermeneia::syntax::parse;
use serde_json::{Value, json};

const GLANCE: &str = "looks_back_before_daylight(Orpheus, Eurydice)";
const LOSS: &str = "loses_again(Orpheus, Eurydice)";

fn report(text: &str) -> Value {
    let hermeneutic = registry::get("orpheus").unwrap();
    let program = parse(text).unwrap();
    let result = compile(&program, &hermeneutic, &AdjacentForward);
    serde_json::from_str(&to_json(&to_report(&result, &hermeneutic))).unwrap()
}

/// Writes an expression from the report back as program text.
fn to_text(expression: &Value) -> String {
    let arg = |arg: &Value| match arg.get("constant") {
        Some(name) => name.as_str().unwrap().to_owned(),
        None => format!("\"{}\"", arg["string"].as_str().unwrap()),
    };
    let object = expression.as_object().unwrap();
    if let Some(predicate) = object.get("predicate") {
        let args: Vec<_> = object["args"].as_array().unwrap().iter().map(arg).collect();
        return format!("{}({})", predicate.as_str().unwrap(), args.join(", "));
    }
    assert_eq!(object.len(), 1, "a wrapper has one key: {expression}");
    let (wrapper, inner) = object.iter().next().unwrap();
    if wrapper == "says" {
        let (speaker, content) = (arg(&inner["speaker"]), to_text(&inner["content"]));
        return format!("says({speaker}, {content})");
    }
    format!("{wrapper}({})", to_text(inner))
}

#[test]
fn every_wrapper_survives_the_round_trip() {
    for text in [
        "leaves(Orpheus, \"at dawn\")",
        "not(leaves(Orpheus))",
        "possibly(leaves(Orpheus))",
        "must(leaves(Orpheus))",
        "says(Eurydice, leaves(Orpheus))",
        "says(\"a voice\", leaves(Orpheus))",
        "says(Eurydice, not(possibly(forgives(Eurydice, Orpheus))))",
        "possibly(not(says(Orpheus, says(Eurydice, must(leaves(Orpheus))))))",
    ] {
        assert_eq!(to_text(&report(text)["atoms"][0]["expression"]), text);
    }
}

#[test]
fn a_nested_expression_has_the_documented_shape() {
    let report = report("says(Eurydice, not(possibly(forgives(Eurydice, Orpheus))))");
    assert_eq!(
        report["atoms"][0]["expression"],
        json!({
            "says": {
                "speaker": { "constant": "Eurydice" },
                "content": {
                    "not": {
                        "possibly": {
                            "predicate": "forgives",
                            "args": [{ "constant": "Eurydice" }, { "constant": "Orpheus" }],
                        },
                    },
                },
            },
        })
    );
}

#[test]
fn a_rule_does_not_apply_to_a_wrapped_premise_or_conclusion() {
    let kind = |from: &str, to: &str| {
        let report = report(&format!("{from}\n{to}"));
        report["relationships"][0]["kind"].clone()
    };
    assert_eq!(kind(GLANCE, LOSS), "narrative_consequence");

    for wrap in [
        |e: &str| format!("not({e})"),
        |e: &str| format!("possibly({e})"),
        |e: &str| format!("must({e})"),
        |e: &str| format!("says(Eurydice, {e})"),
        |e: &str| format!("not(not({e}))"),
    ] {
        assert_eq!(kind(GLANCE, &wrap(LOSS)), "hermeneutical_leap");
        assert_eq!(kind(&wrap(GLANCE), LOSS), "hermeneutical_leap");
        assert_eq!(kind(&wrap(GLANCE), &wrap(LOSS)), "hermeneutical_leap");
    }
}
