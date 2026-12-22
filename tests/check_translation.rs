//! Checks narrations against their passages, and what the check leaves to a reviewer (E5-03).

use std::fs;
use std::process::Command;

use serde_json::{Value, json};

const DIR: &str = "fixtures/translation-review";
const JOB: &str = "fixtures/job/passage.txt";
const ECHO: &str = "fixtures/translation-review/echo.txt";

/// Runs the binary from the root of the repository. Returns its exit code, stdout and stderr.
fn run(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Checks `program` against `passage`, both given as text. Returns the exit code, the result and
/// its defects as `(code, atom)`.
fn check(name: &str, program: &str, passage: &str) -> (i32, Value, Vec<(String, String)>) {
    let directory = format!("{}/check_translation", env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&directory).unwrap();
    let (program_path, passage_path) = (
        format!("{directory}/{name}.hn"),
        format!("{directory}/{name}.txt"),
    );
    fs::write(&program_path, program).unwrap();
    fs::write(&passage_path, passage).unwrap();
    let (code, out, _) = run(&[
        "check-translation",
        &program_path,
        "--passage",
        &passage_path,
    ]);
    let result: Value = serde_json::from_str(&out).unwrap();
    let defects = defects(&result);
    (code, result, defects)
}

fn defects(result: &Value) -> Vec<(String, String)> {
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    result["defects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|defect| (text(&defect["code"]), text(&defect["atom"])))
        .collect()
}

/// Runs a saved control. Its result is the saved one, and stderr has these lines.
fn control(name: &str, passage: &str, expected: &[&str]) {
    let program = format!("{DIR}/{name}.hn");
    let (code, out, err) = run(&["check-translation", &program, "--passage", passage]);
    assert_eq!(out, read(&format!("{DIR}/expected.{name}.check.json")));
    let lines: Vec<_> = expected
        .iter()
        .map(|line| format!("{program}:{line}"))
        .collect();
    assert_eq!(err.lines().collect::<Vec<_>>(), lines);
    assert_eq!(code, i32::from(!expected.is_empty()));
}

#[test]
fn each_control_locates_its_defects_by_atom() {
    control(
        "bad-quotation",
        JOB,
        &[
            "4:1: T002: A2: the passage does not have “and the Lord has taken away;”",
            "6:1: T005: A3: the quotation does not have the marker “therefore”",
        ],
    );
    control(
        "missing-evidence",
        JOB,
        &["4:1: T001: A2: no `source` line"],
    );
    control(
        "wrong-spans",
        ECHO,
        &[
            "2:1: T003: A1: span 0..13 is \"Écho called. \", but the quotation is at 0..12, 26..38",
            "4:1: T003: A2: span 13..25 is \"No one came.\", but the quotation is at 0..12, 26..38",
            "6:1: T004: A3: span 41..60 goes past the end of the passage, which has 58 characters",
        ],
    );
    control("echo", ECHO, &[]);
}

#[test]
fn an_invented_reason_passes_and_compiles() {
    control("invented-reason", JOB, &[]);

    let relationships = |program: &str| {
        let reading = "fixtures/job/Readings.Parallel.hn";
        let (code, out, _) = run(&["compile", program, "--hermeneutic", reading]);
        assert_eq!(code, 0);
        let report: Value = serde_json::from_str(&out).unwrap();
        (out, report["relationships"].clone())
    };
    let (report, invented) = relationships(&format!("{DIR}/invented-reason.hn"));
    assert_eq!(
        report,
        read(&format!("{DIR}/expected.invented-reason.report.json"))
    );
    // So nothing in the classifications gives the invention away.
    let (_, reviewed) = relationships("fixtures/job/program.hn");
    assert_eq!(invented, reviewed);
}

#[test]
fn the_reference_narrations_pass() {
    for name in ["plato", "job", "nietzsche", "backward-glance", "opaque"] {
        let program = format!("fixtures/{name}/program.hn");
        let passage = format!("fixtures/{name}/passage.txt");
        let (code, _, err) = run(&["check-translation", &program, "--passage", &passage]);
        assert_eq!((code, err.as_str()), (0, ""), "{name}");
    }
}

#[test]
fn the_comparison_is_exact() {
    let (code, _, found) = check(
        "exact",
        concat!(
            "A1 a()\n   source \"the end\"\n",
            "A2 a()\n   source \"The  end\"\n",
            // The passage has the accent as a character of its own.
            "A3 a()\n   source \"caf\u{e9}\"\n",
            "A4 a()\n   source \"cafe\u{301}\" at 8..13\n",
            "A5 a()\n   source \"The end\"\n   marker \"the\"\n",
        ),
        "The end\ncafe\u{301}\r\n",
    );
    let expected = [
        ("T002", "A1"),
        ("T002", "A2"),
        ("T002", "A3"),
        ("T005", "A5"),
    ];
    assert_eq!(code, 1);
    assert_eq!(found, expected.map(|(a, b)| (a.to_owned(), b.to_owned())));
}

#[test]
fn blank_evidence_is_missing_evidence() {
    let (_, result, found) = check(
        "blank",
        "A1 a()\n   source \" \" at 1..2\nA2 a()\n   marker \"so\"\nA3 a()\n   source \"b\"\n   marker \"\"\n",
        "a b",
    );
    let expected = [
        ("T001", "A1"),
        ("T001", "A2"),
        ("T005", "A2"),
        ("T005", "A3"),
    ];
    assert_eq!(found, expected.map(|(a, b)| (a.to_owned(), b.to_owned())));
    assert_eq!(result["atoms"][0]["occurrences"], json!([]));
}

#[test]
fn spans_reach_the_end_and_occurrences_can_overlap() {
    let (code, result, _) = check("end", "A1 a()\n   source \"🌙🌙\" at 1..3\n", "🌙🌙🌙");
    assert_eq!(code, 0);
    assert_eq!(result["passage_length"], 3);
    assert_eq!(
        result["atoms"][0]["occurrences"],
        json!([{"start": 0, "end": 2}, {"start": 1, "end": 3}])
    );
    // A bad quotation does not hide a span that is out of range.
    let (_, _, found) = check("both", "A1 a()\n   source \"x\" at 3..4\n", "🌙🌙🌙");
    assert_eq!(
        found
            .iter()
            .map(|(code, _)| code.as_str())
            .collect::<Vec<_>>(),
        ["T002", "T004"]
    );
}

#[test]
fn a_program_that_does_not_parse_is_not_checked() {
    let program = "fixtures/backward-glance/malformed.hn";
    let passage = "fixtures/backward-glance/passage.txt";
    let (code, out, err) = run(&["check-translation", program, "--passage", passage]);
    let result: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(code, 1);
    assert_eq!(result["status"], "syntax_error");
    assert!(result.get("atoms").is_none());
    assert!(err.starts_with(&format!("{program}:")), "{err}");
}

#[test]
fn usage_errors_print_no_result() {
    let program = "fixtures/job/program.hn";
    for (args, expected) in [
        (vec![program], "--passage is required"),
        (vec!["--passage", JOB], "PROGRAM.hn is required"),
        (vec![program, "--passage"], "--passage needs a value"),
        (
            vec![program, "--passage", "none.txt"],
            "cannot read none.txt",
        ),
        (vec!["none.hn", "--passage", JOB], "cannot read none.hn"),
        (vec![program, "--hermeneutic", "x"], "unrecognized argument"),
    ] {
        let (code, out, err) = run(&[&["check-translation"], args.as_slice()].concat());
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(expected), "{args:?}: {err}");
    }
}
