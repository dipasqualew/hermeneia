//! An atom outside the reading's vocabulary gives a warning and nothing else changes (E3-02).

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const GLANCE: &str = "looks_back_before_daylight(Orpheus, Eurydice)";
const LOSS: &str = "loses_again(Orpheus, Eurydice)";

struct Run {
    code: i32,
    report: Value,
    /// Without the directory of the program.
    stderr: String,
}

/// Writes a file to this test's own directory and returns its path.
fn save(name: &str, text: &str) -> String {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("vocabulary");
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join(name);
    fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

/// Compiles `text`, saved as `name`, with the built binary.
fn compile(name: &str, text: &str, options: &[&str]) -> Run {
    let path = save(name, text);
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(["compile", &path, "--hermeneutic"])
        .args(options)
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    Run {
        code: output.status.code().unwrap(),
        report: serde_json::from_slice(&output.stdout).unwrap(),
        stderr: stderr.replace(path.strip_suffix(name).unwrap(), ""),
    }
}

/// Compiles under `orpheus`, which must succeed, and returns the report.
fn compiled(name: &str, lines: &[&str]) -> Value {
    let run = compile(name, &lines.join("\n"), &["orpheus"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(run.report["status"], "compiled");
    run.report
}

/// The `field` of each item of a list.
fn each<'r>(list: &'r Value, field: &str) -> Vec<&'r str> {
    let list = list.as_array().unwrap();
    list.iter().map(|x| x[field].as_str().unwrap()).collect()
}

#[test]
fn both_warnings_are_ordered_and_the_atoms_and_the_leap_survive() {
    let text = "\
A1 says(Eurydice, not(leaves(Orpheus)))
   source \"He has not left, she said.\"
A2 loses_again(Orpheus)
   source \"He lost her again.\"
   marker \"again\"
";
    let run = compile("both.hn", text, &["orpheus"]);
    let unknown = "predicate `leaves` is not in the vocabulary of orpheus v1";
    let arity = "predicate `loses_again` is given 1 argument, but orpheus v1 expects 2";
    let first = json!({ "line": 1, "column": 1, "end_line": 2, "end_column": 39 });
    let second = json!({ "line": 3, "column": 1, "end_line": 5, "end_column": 18 });

    assert_eq!(run.code, 0);
    assert_eq!(
        run.stderr,
        format!("both.hn:1:1: W001: {unknown}\nboth.hn:3:1: W002: {arity}\n")
    );
    assert_eq!(
        run.report,
        json!({
            "status": "compiled",
            "hermeneutic": { "id": "orpheus", "version": "1" },
            "scope": "adjacent_forward",
            "atoms": [
                {
                    "id": "A1",
                    "source": "He has not left, she said.",
                    "expression": {
                        "says": {
                            "speaker": { "constant": "Eurydice" },
                            "content": {
                                "not": {
                                    "predicate": "leaves",
                                    "args": [{ "constant": "Orpheus" }],
                                },
                            },
                        },
                    },
                    "span": first,
                },
                {
                    "id": "A2",
                    "source": "He lost her again.",
                    "markers": ["again"],
                    "expression": {
                        "predicate": "loses_again",
                        "args": [{ "constant": "Orpheus" }],
                    },
                    "span": second,
                },
            ],
            "relationships": [{
                "from": "A1",
                "to": "A2",
                "kind": "hermeneutical_leap",
                "rule": null,
                "reason": "No matching rule in orpheus v1",
            }],
            "unassessed": [],
            "diagnostics": [
                { "code": "W001", "severity": "warning", "message": unknown, "span": first },
                { "code": "W002", "severity": "warning", "message": arity, "span": second },
            ],
        })
    );
}

#[test]
fn each_atom_is_checked_once_whatever_its_moves() {
    let alone = compiled("alone.hn", &["leaves(Orpheus)"]);
    assert_eq!(alone["relationships"], json!([]));
    assert_eq!(each(&alone["diagnostics"], "code"), ["W001"]);

    let middle = compiled("middle.hn", &[GLANCE, "leaves(Orpheus)", LOSS]);
    let leap = "hermeneutical_leap";
    assert_eq!(each(&middle["relationships"], "kind"), [leap, leap]);
    assert_eq!(each(&middle["diagnostics"], "code"), ["W001"]);
    assert_eq!(middle["diagnostics"][0]["span"]["line"], 2);
}

#[test]
fn opaque_text_gives_no_warning_and_stays_indeterminate() {
    let opaque = "says(\"a voice\", not(opaque(\"the dark closed\")))";
    let report = compiled("opaque.hn", &["leaves(Orpheus)", opaque]);
    assert_eq!(each(&report["relationships"], "kind"), ["indeterminate"]);
    assert_eq!(report["relationships"][0]["opaque_atoms"], json!(["A2"]));
    assert_eq!(each(&report["diagnostics"], "code"), ["W001"]);
    assert_eq!(report["diagnostics"][0]["span"]["line"], 1);
}

#[test]
fn every_wrapper_is_looked_through_and_still_blocks_a_rule() {
    for (index, (open, close)) in [
        ("not(", ")"),
        ("possibly(", ")"),
        ("must(", ")"),
        ("says(Eurydice, ", ")"),
        ("says(\"a voice\", not(possibly(must(", "))))"),
    ]
    .into_iter()
    .enumerate()
    {
        let codes = |kind: &str, inner: &str| {
            let wrapped = format!("{open}{inner}{close}");
            let report = compiled(&format!("wrapped-{index}-{kind}.hn"), &[GLANCE, &wrapped]);
            assert_eq!(
                each(&report["relationships"], "kind"),
                ["hermeneutical_leap"],
                "{wrapped}"
            );
            json!(each(&report["diagnostics"], "code"))
        };
        assert_eq!(codes("known", LOSS), json!([]));
        assert_eq!(codes("unknown", "leaves(Orpheus)"), json!(["W001"]));
        assert_eq!(codes("arity", "loses_again()"), json!(["W002"]));
    }
}

#[test]
fn declaring_the_matching_signature_clears_the_warning() {
    let text = "leaves(Orpheus)";
    for (name, declaration, codes) in [
        ("Undeclared", "", json!(["W001"])),
        ("Other", "primitive leaves(who, whom)", json!(["W002"])),
        ("Matching", "primitive leaves(who)", json!([])),
    ] {
        let source = format!("module {name}\nreading r 1\n{declaration}\n");
        let reading = save(&format!("{name}.hn"), &source);
        let run = compile(&format!("under-{name}.hn"), text, &[&reading]);
        assert_eq!(run.code, 0, "{name}: {}", run.stderr);
        assert_eq!(json!(each(&run.report["diagnostics"], "code")), codes);
        assert_eq!(run.stderr.is_empty(), codes == json!([]), "{name}");
    }
}

#[test]
fn disabling_a_rule_leaves_the_warnings_unchanged() {
    let text = [GLANCE, LOSS, "leaves(Orpheus)", "loses_again(Orpheus)"].join("\n");
    let all = compile("rule-on.hn", &text, &["orpheus"]);
    let options = ["orpheus", "--disable-rule", "return_condition"];
    let control = compile("rule-off.hn", &text, &options);
    assert_eq!(
        all.report["relationships"][0]["kind"],
        "narrative_consequence"
    );
    assert_eq!(
        control.report["relationships"][0]["kind"],
        "hermeneutical_leap"
    );
    assert_eq!(each(&all.report["diagnostics"], "code"), ["W001", "W002"]);
    assert_eq!(all.report["diagnostics"], control.report["diagnostics"]);
}

#[test]
fn a_program_that_is_not_compiled_gets_no_warnings() {
    for (name, text, status, code) in [
        (
            "broken.hn",
            "leaves(Orpheus)\nleaves(Orpheus",
            "syntax_error",
            "E003",
        ),
        (
            "mismatch.hn",
            "hermeneutic orpheus 2\nleaves(Orpheus)",
            "hermeneutic_mismatch",
            "H001",
        ),
    ] {
        let run = compile(name, text, &["orpheus"]);
        assert_eq!(run.code, 1, "{name}");
        assert_eq!(run.report["status"], status);
        assert_eq!(each(&run.report["diagnostics"], "code"), [code]);
        assert_eq!(run.stderr.lines().count(), 1, "{}", run.stderr);
    }
}
