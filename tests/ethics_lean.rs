//! Checks the typed reading of *Ethics* I, P1–P3 (E19-01): its quotations and its results in Lean.
use std::process::Command;

use serde_json::{Value, json};

const ENTRY: &str = "fixtures/ethics-lean/P1toP3.hn";

fn run(args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(args)
        .output()
        .unwrap();
    let messages = String::from_utf8(output.stderr).unwrap();
    assert_eq!((output.status.code(), messages.as_str()), (Some(0), ""));
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn the_quotations_are_in_the_edition() {
    let edition = "Elwes=fixtures/ethics/source/part-1.txt";
    let report = run(&["check-sources", ENTRY, "--edition", edition]);
    assert_eq!(report["status"], "passed");
}

#[test]
fn only_p3_rests_on_the_text_alone() {
    let report = run(&["verify", ENTRY]);
    let results: Vec<Value> = report["moves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|claim| json!([claim["claim"], claim["outcome"], claim["rests_on"]]))
        .collect();
    assert_eq!(
        json!(results),
        json!([
            [
                "Ethics.I.Propositions.P1",
                "verified",
                ["Readings.Commitments.ground_is_prior"]
            ],
            [
                "Ethics.I.Propositions.P2",
                "verified",
                ["Readings.Commitments.nothing_else_shared"]
            ],
            [
                "Ethics.I.Propositions.P3",
                "verified",
                ["Ethics.I.Axioms.A5", "Ethics.I.Axioms.A4"]
            ],
        ])
    );
}
