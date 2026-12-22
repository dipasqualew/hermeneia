//! A program without atom IDs compiles as if they had been written (E2-02).

use hermeneia::compile::{AdjacentForward, compile};
use hermeneia::hermeneutic::registry;
use hermeneia::report::{to_json, to_report};
use hermeneia::syntax::parse;
use serde_json::Value;

const PROGRAM: &str = include_str!("../fixtures/backward-glance/program.hn");
const REPORT: &str = include_str!("../fixtures/backward-glance/expected.report.json");

/// The report without the atoms' spans, which depend on whether IDs are written.
fn without_spans(report: &str) -> Value {
    let mut report: Value = serde_json::from_str(report).unwrap();
    for atom in report["atoms"].as_array_mut().unwrap() {
        atom.as_object_mut().unwrap().remove("span").unwrap();
    }
    report
}

#[test]
fn the_reference_program_without_ids_gives_the_reference_report() {
    let mut text = PROGRAM.to_owned();
    for id in ["A1", "A2", "A3"] {
        assert!(text.contains(&format!("\n{id} ")));
        text = text.replace(&format!("\n{id} "), "\n");
    }

    let hermeneutic = registry::get("orpheus").unwrap();
    let program = parse(&text).unwrap();
    let result = compile(&program, &hermeneutic, &AdjacentForward);
    let report = to_json(&to_report(&result, &hermeneutic));
    assert_eq!(without_spans(&report), without_spans(REPORT));
}
