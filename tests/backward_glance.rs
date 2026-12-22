//! The acceptance tests of E1, run end to end through the built binary (E1-08).

use std::process::Command;

use serde_json::{Value, json};

const PROGRAM: &str = "fixtures/backward-glance/program.hn";
const MALFORMED: &str = "fixtures/backward-glance/malformed.hn";
const DISABLE_RULE: [&str; 2] = ["--disable-rule", "return_condition"];

/// What one run of the binary produced.
#[derive(Debug, PartialEq, Eq)]
struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Run {
    fn report(&self) -> Value {
        serde_json::from_str(&self.stdout).unwrap()
    }
}

/// Compiles `program` under `orpheus`, from the root of the repository.
fn compile(program: &str, options: &[&str]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["compile", program, "--hermeneutic", "orpheus"])
        .args(options)
        .output()
        .unwrap();
    Run {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn reference() -> Run {
    compile(PROGRAM, &[])
}

fn control() -> Run {
    compile(PROGRAM, &DISABLE_RULE)
}

fn assert_compiled(run: &Run) {
    assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
    assert_eq!(run.report()["status"], "compiled");
}

/// The text of the `atoms` array, exactly as printed.
fn atoms_text(report: &str) -> &str {
    let start = report.find("\n  \"atoms\": [").unwrap();
    let end = report.find("\n  \"relationships\": [").unwrap();
    &report[start..end]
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
fn reference_has_one_licensed_move_and_one_leap() {
    let run = reference();
    assert_compiled(&run);

    let report = run.report();
    let atoms = report["atoms"].as_array().unwrap();
    let ids: Vec<_> = atoms.iter().map(|atom| &atom["id"]).collect();
    assert_eq!(ids, ["A1", "A2", "A3"]);
    assert_eq!(
        report["relationships"],
        json!([
            {
                "from": "A1",
                "to": "A2",
                "kind": "narrative_consequence",
                "rule": "return_condition",
                "bindings": { "x": "Orpheus", "y": "Eurydice" },
                "supporting_atoms": ["A1"],
            },
            leap("A2", "A3"),
        ])
    );
}

#[test]
fn control_has_two_leaps_and_the_same_atoms() {
    let run = control();
    assert_compiled(&run);

    let report = run.report();
    assert_eq!(
        report["relationships"],
        json!([leap("A1", "A2"), leap("A2", "A3")])
    );
    assert_eq!(
        report["hermeneutic"]["disabled_rules"],
        json!(["return_condition"])
    );
    assert_eq!(atoms_text(&run.stdout), atoms_text(&reference().stdout));
}

#[test]
fn a1_to_a3_is_unassessed_and_never_a_leap() {
    for run in [reference(), control()] {
        let report = run.report();
        assert_eq!(report["scope"], "adjacent_forward");
        assert_eq!(report["unassessed"], json!([{ "from": "A1", "to": "A3" }]));
        let relationships = report["relationships"].as_array().unwrap();
        assert!(
            !relationships
                .iter()
                .any(|r| r["from"] == "A1" && r["to"] == "A3")
        );
    }
}

#[test]
fn malformed_program_has_a_located_diagnostic_and_no_relationships() {
    let run = compile(MALFORMED, &[]);
    assert_eq!(run.code, Some(1));
    assert!(
        run.stderr.starts_with(&format!("{MALFORMED}:4:33: E003: ")),
        "{}",
        run.stderr
    );

    let report = run.report();
    assert_eq!(report["status"], "syntax_error");
    assert_eq!(report["atoms"], json!([]));
    assert_eq!(report["relationships"], json!([]));
    let diagnostics = report["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["code"], "E003");
    assert_eq!(diagnostics[0]["span"]["line"], 4);
    assert_eq!(diagnostics[0]["span"]["column"], 33);
}

#[test]
fn compiling_twice_gives_identical_output() {
    assert_eq!(reference(), reference());
    assert_eq!(control(), control());
    assert_eq!(compile(MALFORMED, &[]), compile(MALFORMED, &[]));
}

/// Keeps the recorded demo true: what it shows must be what the binary prints today.
#[test]
fn recorded_demo_matches_real_output() {
    let demo = include_str!("../docs/demo/E1.md");
    let malformed = compile(MALFORMED, &[]);
    for output in [
        &reference().stdout,
        &control().stdout,
        &malformed.stdout,
        &malformed.stderr,
    ] {
        assert!(demo.contains(output.as_str()), "not in the demo:\n{output}");
    }
}
