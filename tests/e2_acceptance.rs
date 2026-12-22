//! The acceptance tests of epic E2, through the built binary (E2-08).

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const REFERENCE: &str = include_str!("../fixtures/backward-glance/program.hn");
const MARKED: &str = include_str!("../fixtures/inference-marker/program.hn");
const FAULT_VARIABLE: &str = "HERMENEIA_TEST_FAULT";

/// What one run of the binary gave.
struct Run {
    code: i32,
    report: Value,
    stderr: String,
}

/// Compiles `text`, saved as `name`, under `orpheus`. `fault` is the value of the fault variable.
fn compile_with_fault(name: &str, text: &str, fault: Option<&str>) -> Run {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_hermeneia"));
    command.arg("compile").arg(&path);
    command.args(["--hermeneutic", "orpheus"]);
    command.env_remove(FAULT_VARIABLE);
    if let Some(fault) = fault {
        command.env(FAULT_VARIABLE, fault);
    }
    let output = command.output().unwrap();
    Run {
        code: output.status.code().unwrap(),
        report: serde_json::from_slice(&output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn compile(name: &str, text: &str) -> Run {
    compile_with_fault(name, text, None)
}

fn compiled(name: &str, text: &str) -> Value {
    let run = compile(name, text);
    assert_eq!(run.code, 0);
    assert_eq!(run.report["status"], "compiled");
    // Some of the programs use predicates outside the vocabulary, which gives warnings (E3-02).
    let warnings = run.report["diagnostics"].as_array().unwrap();
    assert!(warnings.iter().all(|w| w["severity"] == "warning"));
    assert_eq!(run.stderr.lines().count(), warnings.len());
    run.report
}

/// The `(code, line, column)` of each diagnostic of a program with syntax errors.
fn syntax_errors(name: &str, text: &str) -> Vec<(String, u64, u64)> {
    let run = compile(name, text);
    assert_eq!(run.code, 1);
    assert_eq!(run.report["status"], "syntax_error");
    assert_eq!(run.report["atoms"], json!([]));
    assert_eq!(run.report["relationships"], json!([]));
    let diagnostics = run.report["diagnostics"].as_array().unwrap();
    diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic["code"].as_str().unwrap().to_owned(),
                diagnostic["span"]["line"].as_u64().unwrap(),
                diagnostic["span"]["column"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn malformed_syntax_gives_located_diagnostics_and_no_relationships() {
    let text = "\
A1 looks_back_before_daylight(Orpheus, Eurydice
A2 loses_again(Orpheus, Eurydice)
   source \"He lost her again.
";
    assert_eq!(
        syntax_errors("e2-malformed.hn", text),
        [("E003".to_owned(), 1, 48), ("E002".to_owned(), 3, 11)]
    );
}

#[test]
fn a_duplicate_atom_id_gives_a_located_diagnostic() {
    let text = "\
A1 looks_back_before_daylight(Orpheus, Eurydice)
A1 loses_again(Orpheus, Eurydice)
";
    assert_eq!(
        syntax_errors("e2-duplicate-id.hn", text),
        [("E006".to_owned(), 2, 1)]
    );
}

#[test]
fn an_opaque_atom_survives_and_its_moves_are_indeterminate_even_under_wrappers() {
    for (name, expression, expected) in [
        (
            "e2-opaque.hn",
            "opaque(\"the dark closed\")",
            json!({ "opaque": "the dark closed" }),
        ),
        (
            "e2-opaque-wrapped.hn",
            "not(possibly(opaque(\"the dark closed\")))",
            json!({ "not": { "possibly": { "opaque": "the dark closed" } } }),
        ),
    ] {
        let text = format!(
            "\
A1 looks_back_before_daylight(Orpheus, Eurydice)
A2 {expression}
   source \"The dark closed like water.\"
A3 loses_again(Orpheus, Eurydice)
"
        );
        let report = compiled(name, &text);
        assert_eq!(report["atoms"][1]["expression"], expected);
        assert_eq!(report["atoms"][1]["source"], "The dark closed like water.");
        let indeterminate = |from: &str, to: &str| {
            json!({
                "from": from,
                "to": to,
                "kind": "indeterminate",
                "rule": null,
                "opaque_atoms": ["A2"],
                "reason": "Cannot be assessed: A2 contains opaque text",
            })
        };
        assert_eq!(
            report["relationships"],
            json!([indeterminate("A1", "A2"), indeterminate("A2", "A3")])
        );
    }
}

#[test]
fn an_inference_marker_is_evidence_and_changes_no_classification() {
    let plain = compiled("e2-unmarked.hn", REFERENCE);
    let marked = compiled("e2-marked.hn", MARKED);
    assert_eq!(marked["atoms"][2]["id"], "A3");
    assert_eq!(marked["atoms"][2]["markers"], json!(["Therefore"]));
    assert_eq!(marked["relationships"][1]["from"], "A2");
    assert_eq!(marked["relationships"][1]["kind"], "hermeneutical_leap");
    assert_eq!(marked["relationships"], plain["relationships"]);
}

#[test]
fn negation_modality_and_attribution_reach_the_report() {
    let text = "\
not(leaves(Orpheus))
possibly(leaves(Orpheus))
must(leaves(Orpheus))
says(Eurydice, leaves(Orpheus))
says(\"a voice\", not(possibly(leaves(Orpheus))))
";
    let report = compiled("e2-wrappers.hn", text);
    let expressions: Vec<_> = report["atoms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|atom| &atom["expression"])
        .collect();
    let leaves = json!({ "predicate": "leaves", "args": [{ "constant": "Orpheus" }] });
    assert_eq!(
        json!(expressions),
        json!([
            { "not": leaves },
            { "possibly": leaves },
            { "must": leaves },
            { "says": { "speaker": { "constant": "Eurydice" }, "content": leaves } },
            {
                "says": {
                    "speaker": { "string": "a voice" },
                    "content": { "not": { "possibly": leaves } },
                },
            },
        ])
    );
}

#[test]
fn an_injected_fault_is_an_internal_error_and_never_a_leap() {
    // Without the fault, this program has a licensed move and a leap.
    let run = compile_with_fault("e2-fault.hn", REFERENCE, Some("panic-after-assessment"));
    assert_eq!(run.code, 70);
    assert_eq!(
        run.report,
        json!({
            "status": "internal_error",
            "atoms": [],
            "relationships": [],
            "diagnostics": [{
                "code": "I001",
                "severity": "error",
                "message": "fault injected by HERMENEIA_TEST_FAULT",
                "span": null,
            }],
        })
    );
    assert!(
        run.stderr
            .contains("hermeneia: internal error: fault injected by HERMENEIA_TEST_FAULT"),
        "{}",
        run.stderr
    );
}

#[test]
fn only_the_exact_value_injects_a_fault() {
    for value in ["", "1", "true", "panic"] {
        let run = compile_with_fault("e2-no-fault.hn", REFERENCE, Some(value));
        assert_eq!((run.code, run.stderr.as_str()), (0, ""), "{value:?}");
        assert_eq!(run.report["status"], "compiled", "{value:?}");
    }
}

#[test]
fn an_opaque_move_and_an_unsupported_move_stay_distinct_in_one_program() {
    let text = "\
A1 opaque(\"the dark closed like water\")
A2 loses_again(Orpheus, Eurydice)
A3 universal_claim(\"love always destroys what it loves\")
";
    let report = compiled("e2-opaque-and-leap.hn", text);
    let moves: Vec<_> = report["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| json!([r["from"], r["to"], r["kind"]]))
        .collect();
    assert_eq!(
        json!(moves),
        json!([
            ["A1", "A2", "indeterminate"],
            ["A2", "A3", "hermeneutical_leap"],
        ])
    );
}
