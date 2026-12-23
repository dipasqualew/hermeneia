//! Checks typed modules against local editions, and what the check leaves to a reviewer (E15-02).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

const DIR: &str = "fixtures/typed-review";
const JENKINSON: &str = "Jenkinson=fixtures/aristotle/passage.txt";
const SUMMARY: &str = "Summary=fixtures/typed-review/summary.txt";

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

/// Checks `entry`, with its imports from `library`, against `editions`.
fn check(entry: &str, library: &str, editions: &[&str]) -> (i32, Value, String) {
    let mut args = vec!["check-sources", entry, "-I", library];
    for edition in editions {
        args.extend(["--edition", edition]);
    }
    let (code, out, err) = run(&args);
    let result = serde_json::from_str(&out).unwrap_or_else(|_| panic!("{args:?}: {err}"));
    (code, result, err)
}

fn control(name: &str, editions: &[&str]) -> (i32, Value, String) {
    check(&format!("{DIR}/{name}.hn"), "fixtures/aristotle", editions)
}

fn saved(name: &str) -> Value {
    let path = format!("{}/{DIR}/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// A module and a passage of its own for one test. Returns the module's path and `E=PASSAGE`.
fn write(name: &str, module: &str, passage: &str) -> (String, String) {
    let directory: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join("check_sources");
    fs::create_dir_all(&directory).unwrap();
    let path = |file: String| directory.join(file).to_string_lossy().into_owned();
    let (entry, text) = (path(format!("{name}.hn")), path(format!("{name}.txt")));
    fs::write(&entry, module).unwrap();
    fs::write(&text, passage).unwrap();
    (entry, format!("E={text}"))
}

fn outcomes(entry: &str) -> Vec<Value> {
    let (code, out, err) = run(&["verify", entry, "-I", "fixtures/aristotle"]);
    assert_eq!((code, err.as_str()), (0, ""));
    let report: Value = serde_json::from_str(&out).unwrap();
    let moves = report["moves"].as_array().unwrap();
    moves.iter().map(|m| m["outcome"].clone()).collect()
}

#[test]
fn each_fault_is_located_by_declaration_and_span() {
    let (code, result, err) = control("Faulty", &[JENKINSON, SUMMARY]);
    assert_eq!(code, 2, "the text of one edition is missing");
    assert_eq!(result, saved("expected.Faulty.check.json"));
    let expected = [
        "13:3: T003: Faulty.Argument.every_B_is_A: span 1070..1082 is \"very B is A \", but the quotation is at 1069..1081, 1162..1174",
        "14:3: T006: Faulty.Argument.every_B_is_A: not checked: no file was given for Faulty.Argument.Unsaved",
        "18:3: T002: Faulty.Argument.some_A_is_B: Faulty.Argument.Summary does not have “if every B is A then some A is B”, but Aristotle.Terms.Jenkinson has it at 1066..1098",
        "18:3: T004: Faulty.Argument.some_A_is_B: span 1066..1098 goes past the end of the passage, which has 66 characters",
        "22:1: T001: Faulty.Argument.some_thing_is_A: the claim has no `source` line",
    ];
    let expected = expected.map(|line| format!("Faulty.Argument:{line}"));
    assert_eq!(err.lines().collect::<Vec<_>>(), expected);
}

#[test]
fn a_formally_valid_argument_can_have_false_quotations() {
    // The second claim is the one that is quoted from nowhere and has no evidence.
    assert_eq!(
        outcomes(&format!("{DIR}/Faulty.hn")),
        ["verified", "unresolved"]
    );
}

#[test]
fn a_reversed_relation_passes_and_is_verified() {
    let (code, result, err) = control("Reversed", &[JENKINSON]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(result, saved("expected.Reversed.check.json"));
    // So only a person can find it.
    assert_eq!(outcomes(&format!("{DIR}/Reversed.hn")), ["verified"]);
    let faithful = "fixtures/aristotle/WithExistence.hn";
    assert_eq!(outcomes(faithful), ["verified"]);
}

#[test]
fn a_missing_file_is_not_a_mismatch() {
    let codes = |result: &Value| {
        let defects = result["defects"].as_array().unwrap().iter();
        let codes: Vec<_> = defects.map(|d| d["code"].clone()).collect();
        codes
    };
    // Four quotations cite the edition, and none is compared.
    let (code, result, _) = control("Reversed", &[]);
    assert_eq!((code, &result["status"]), (2, &json!("incomplete")));
    assert_eq!(codes(&result), ["T006"; 4]);
    assert_eq!(result["quotations"][0]["occurrences"], Value::Null);

    let (code, result, err) = control("Reversed", &["Jenkinson=none.txt"]);
    assert_eq!((code, &result["status"]), (2, &json!("incomplete")));
    assert_eq!(codes(&result), ["T007"; 4]);
    assert_eq!(result["editions"][0]["status"], "unreadable");
    assert!(err.contains("cannot read none.txt for Aristotle.Terms.Jenkinson"));

    // The wrong text is there to compare with, so this is a mismatch.
    let (code, result, _) = control(
        "Reversed",
        &["Aristotle.Terms.Jenkinson=fixtures/euthydemus/passage.txt"],
    );
    assert_eq!((code, &result["status"]), (1, &json!("defects_found")));
    // It is too short for the spans too.
    assert_eq!(codes(&result), ["T002", "T004"].repeat(4));

    // An edition that nothing quotes needs no file, but one that is given has to be readable.
    let module = "typed module Unquoted\nedition E\n";
    let (entry, _) = write("Unquoted", module, "");
    let (code, result, _) = check(&entry, ".", &[]);
    assert_eq!((code, &result["editions"]), (0, &json!([])));
    let (code, result, err) = check(&entry, ".", &["E=none.txt"]);
    assert_eq!((code, &result["status"]), (2, &json!("incomplete")));
    assert!(err.starts_with("cannot read none.txt for Unquoted.E"));
}

#[test]
fn the_reference_reconstructions_pass() {
    for (entry, library, edition) in [
        ("aristotle/WithExistence", "library", JENKINSON),
        ("aristotle/WithoutExistence", "library", JENKINSON),
        ("aristotle/UniversalNegative", "library", JENKINSON),
        ("aristotle/ParticularAffirmative", "library", JENKINSON),
        ("aristotle/ParticularNegative", "library", JENKINSON),
        (
            "euthydemus/YourFather",
            "library",
            "Jowett=fixtures/euthydemus/passage.txt",
        ),
    ] {
        let (code, _, err) = check(&format!("fixtures/{entry}.hn"), library, &[edition]);
        assert_eq!((code, err.as_str()), (0, ""), "{entry}");
    }
}

#[test]
fn the_comparison_is_exact_and_counts_characters() {
    let module = |source: &str| {
        format!("typed module Exact\nedition E\ntype T\n  source {source} in E \"line 1\"\n")
    };
    for (source, expected) in [
        (r#""🌙é" at 1..3"#, None),
        (r#""b\r\n" at 4..7"#, None),
        (r#""É" at 2..3"#, Some("T002")),
        (r#""a  b" at 0..4"#, Some("T002")),
        (r#""🌙" at 4..8"#, Some("T004")),
        (r#""🌙" at 0..1"#, Some("T003")),
    ] {
        let (entry, edition) = write("Exact", &module(source), "a🌙é b\r\n");
        let (code, result, _) = check(&entry, ".", &[&edition]);
        let found = result["defects"][0]["code"].as_str();
        assert_eq!(found, expected, "{source}");
        assert_eq!(code, i32::from(expected.is_some()), "{source}");
    }
}

#[test]
fn a_faulty_argument_does_not_hide_its_quotations() {
    // No hermeneutic, an undeclared predicate and an unknown rule: `resolve` refuses all three.
    let module = "typed module Broken\nedition E\npremise p: Missing()\n  source \"so\" at 0..2 in E \"1\"\n\
                  claim c: Missing()\n  source \"no\" at 3..5 in E \"1\"\nderivation d of c\n  step a: Missing() by magic a\n";
    let (entry, edition) = write("Broken", module, "so it is");
    assert_eq!(run(&["resolve", &entry]).0, 1);
    let (code, result, _) = check(&entry, ".", &[&edition]);
    assert_eq!(code, 1);
    let defects = result["defects"].as_array().unwrap();
    assert_eq!(defects.len(), 1);
    assert_eq!(defects[0]["declaration"], "Broken.c");

    // A premise without a source is refused by `resolve`, and missing evidence here.
    let module = "typed module Bare\nedition E\npremise p: P()\n";
    let (entry, edition) = write("Bare", module, "so it is");
    let (code, result, _) = check(&entry, ".", &[&edition]);
    assert_eq!((code, &result["defects"][0]["code"]), (1, &json!("T001")));
}

#[test]
fn modules_that_cannot_be_read_are_not_checked() {
    for (body, status, code) in [
        ("type", "syntax_error", "syntax_error"),
        ("import Nowhere", "declaration_error", "missing_import"),
        (
            "type T\n  source \"a\" at 0..1 in T \"1\"",
            "declaration_error",
            "expected_edition",
        ),
        (
            "type T\n  source \"a\" at 0..1 in Lost \"1\"",
            "declaration_error",
            "unbound_name",
        ),
    ] {
        let (entry, _) = write("Unread", &format!("typed module Unread\n{body}\n"), "a");
        let (exit, result, err) = check(&entry, ".", &[]);
        assert_eq!((exit, &result["status"]), (1, &json!(status)), "{body}");
        assert_eq!(result["diagnostics"][0]["code"], code, "{body}");
        assert!(err.contains(code), "{body}");
        assert!(result.get("quotations").is_none(), "{body}");
    }
}

#[test]
fn usage_errors_print_no_result() {
    let entry = format!("{DIR}/Reversed.hn");
    let entry = entry.as_str();
    let (module, _) = write(
        "Twice",
        "typed module Twice\nimport Aristotle.Terms\nedition Jenkinson\n",
        "",
    );
    let again = "Aristotle.Terms.Jenkinson=x.txt";
    for (args, expected) in [
        (vec!["--edition", JENKINSON], "PROGRAM.hn is required"),
        (vec![entry, "--edition"], "--edition needs a value"),
        (
            vec![entry, "--edition", "Jenkinson"],
            "--edition needs NAME=PASSAGE.txt",
        ),
        (
            vec![entry, "--edition", "Owen=x.txt"],
            "the modules declare no edition Owen",
        ),
        (
            vec![entry, "--edition", JENKINSON, "--edition", again],
            "--edition Aristotle.Terms.Jenkinson given more than once",
        ),
        (
            vec![&module, "--edition", JENKINSON],
            "qualify Jenkinson: Aristotle.Terms.Jenkinson or Twice.Jenkinson",
        ),
        (vec![entry, "--passage", "x"], "unrecognized argument"),
    ] {
        let imports = ["-I", "fixtures/aristotle"];
        let (code, out, err) = run(&[&["check-sources"], args.as_slice(), &imports].concat());
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(expected), "{args:?}: {err}");
    }
}
