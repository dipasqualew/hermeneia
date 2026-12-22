//! Opaque text survives, and a move that touches it is indeterminate, never a leap (E2-04).

use hermeneia::cli::{EXIT_OK, EXIT_SYNTAX, run};
use hermeneia::compile::{AdjacentForward, compile};
use hermeneia::hermeneutic::registry;
use hermeneia::report::{to_json, to_report};
use hermeneia::syntax::parse;
use serde_json::{Value, json};

const EXPECTED: &str = include_str!("../fixtures/opaque/expected.report.json");
const GLANCE: &str = "looks_back_before_daylight(Orpheus, Eurydice)";
const LOSS: &str = "loses_again(Orpheus, Eurydice)";
const OPAQUE: &str = "opaque(\"the dark closed like water\")";

fn report(lines: &[&str]) -> Value {
    let hermeneutic = registry::get("orpheus").unwrap();
    let program = parse(&lines.join("\n")).unwrap();
    let result = compile(&program, &hermeneutic, &AdjacentForward);
    serde_json::from_str(&to_json(&to_report(&result, &hermeneutic))).unwrap()
}

/// The whole relationship expected for an indeterminate move, so that nothing else is in it.
fn indeterminate(from: &str, to: &str, opaque_atoms: &[&str], reason: &str) -> Value {
    json!({
        "from": from,
        "to": to,
        "kind": "indeterminate",
        "rule": null,
        "opaque_atoms": opaque_atoms,
        "reason": reason,
    })
}

#[test]
fn an_opaque_middle_atom_leaves_both_adjacent_moves_indeterminate() {
    let program = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/opaque/program.hn");
    let args = ["compile", program, "--hermeneutic", "orpheus"].map(ToOwned::to_owned);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run(&args, &mut out, &mut err), EXIT_OK);
    assert_eq!(String::from_utf8(out).unwrap(), EXPECTED);
    assert_eq!(String::from_utf8(err).unwrap(), "");

    let report: Value = serde_json::from_str(EXPECTED).unwrap();
    assert_eq!(report["status"], "compiled");
    assert_eq!(
        report["atoms"][1]["expression"],
        json!({ "opaque": "the dark closed like water" })
    );
    assert_eq!(report["atoms"][1]["source"], "The dark closed like water.");
    let reason = "Cannot be assessed: A2 contains opaque text";
    let relationships = report["relationships"].as_array().unwrap();
    assert_eq!(relationships.len(), 3);
    assert_eq!(
        relationships[..2],
        [
            indeterminate("A1", "A2", &["A2"], reason),
            indeterminate("A2", "A3", &["A2"], reason),
        ]
    );
    assert_eq!(relationships[2]["kind"], "hermeneutical_leap");
    assert_eq!(relationships[2].get("opaque_atoms"), None);
    assert_eq!(
        report["unassessed"],
        json!([
            { "from": "A1", "to": "A3" },
            { "from": "A1", "to": "A4" },
            { "from": "A2", "to": "A4" },
        ])
    );
}

#[test]
fn two_opaque_endpoints_give_one_result_that_names_both() {
    assert_eq!(
        report(&[OPAQUE, OPAQUE])["relationships"],
        json!([indeterminate(
            "A1",
            "A2",
            &["A1", "A2"],
            "Cannot be assessed: A1 and A2 contain opaque text"
        )])
    );
}

#[test]
fn a_wrapper_does_not_hide_opaque_text() {
    for wrapped in [
        "not(opaque(\"x\"))",
        "possibly(opaque(\"x\"))",
        "must(opaque(\"x\"))",
        "says(Eurydice, opaque(\"x\"))",
        "says(Eurydice, not(possibly(opaque(\"x\"))))",
    ] {
        for (lines, opaque_atom) in [([GLANCE, wrapped], "A2"), ([wrapped, LOSS], "A1")] {
            let relationships = &report(&lines)["relationships"];
            assert_eq!(relationships.as_array().unwrap().len(), 1, "{lines:?}");
            assert_eq!(relationships[0]["kind"], "indeterminate", "{lines:?}");
            assert_eq!(
                relationships[0]["opaque_atoms"],
                json!([opaque_atom]),
                "{lines:?}"
            );
        }
    }
    assert_eq!(
        report(&["says(Eurydice, not(opaque(\"x\")))"])["atoms"][0]["expression"],
        json!({
            "says": {
                "speaker": { "constant": "Eurydice" },
                "content": { "not": { "opaque": "x" } },
            },
        })
    );
}

#[test]
fn an_unfamiliar_predicate_is_still_a_leap() {
    for unfamiliar in ["closes_like_water(Dark)", "opaque_glass(\"dark\")"] {
        let report = report(&[GLANCE, unfamiliar]);
        assert_eq!(report["relationships"][0]["kind"], "hermeneutical_leap");
    }
}

#[test]
fn malformed_opaque_syntax_is_a_located_error_with_no_relationships() {
    let path = std::env::temp_dir().join(format!("hermeneia-opaque-{}.hn", std::process::id()));
    std::fs::write(&path, format!("{GLANCE}\nopaque(Dark)\n")).unwrap();
    let args = [
        "compile",
        path.to_str().unwrap(),
        "--hermeneutic",
        "orpheus",
    ]
    .map(ToOwned::to_owned);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    std::fs::remove_file(&path).unwrap();

    assert_eq!(code, EXIT_SYNTAX);
    let report: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(report["status"], "syntax_error");
    assert_eq!(report["relationships"], json!([]));
    assert_eq!(report["diagnostics"][0]["code"], "E001");
    assert_eq!(
        report["diagnostics"][0]["span"],
        json!({ "line": 2, "column": 8, "end_line": 2, "end_column": 9 })
    );
}
