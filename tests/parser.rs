//! Parses the reference program and checks it against the expected report (E1-03).

use std::fs;
use std::path::PathBuf;

use hermeneia::syntax::{Arg, parse};
use serde_json::{Value, json};

fn fixture(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/backward-glance")
        .join(name);
    fs::read_to_string(path).unwrap()
}

#[test]
fn reference_program_has_three_atoms() {
    let program = parse(&fixture("program.hn")).unwrap();
    let ids: Vec<_> = program.atoms.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["A1", "A2", "A3"]);

    let predicates: Vec<_> = program
        .atoms
        .iter()
        .map(|a| a.expression.first_word())
        .collect();
    assert_eq!(
        predicates,
        [
            "looks_back_before_daylight",
            "loses_again",
            "universal_claim"
        ]
    );
    assert_eq!(
        program.atoms[2].source.as_deref(),
        Some("Therefore love always destroys what it loves.")
    );
}

/// Every field the parser produces must agree with the expected report's `atoms`.
#[test]
fn reference_program_matches_expected_atoms() {
    let program = parse(&fixture("program.hn")).unwrap();
    let expected: Value = serde_json::from_str(&fixture("expected.report.json")).unwrap();

    let actual: Vec<Value> = program
        .atoms
        .iter()
        .map(|atom| {
            let expression = atom.expression.as_plain().unwrap();
            let args: Vec<Value> = expression
                .args
                .iter()
                .map(|arg| match arg {
                    Arg::Constant(name) => json!({ "constant": name }),
                    Arg::String(value) => json!({ "string": value }),
                })
                .collect();
            json!({
                "id": atom.id,
                "source": atom.source,
                "expression": { "predicate": expression.predicate, "args": args },
                "span": {
                    "line": atom.span.line,
                    "column": atom.span.column,
                    "end_line": atom.span.end_line,
                    "end_column": atom.span.end_column,
                },
            })
        })
        .collect();
    assert_eq!(Value::Array(actual), expected["atoms"]);
}
