//! Readings loaded by path, with the story, its rules and the reading all in `.hn` files (E8-03).

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const ICARUS: &str = "fixtures/icarus/program.hn";
const GLANCE: &str = "fixtures/backward-glance/program.hn";

/// Runs the binary from the root of the repository and returns its exit code, stdout and stderr.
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

/// Compiles `program` under the reading at `reading`, which must succeed.
fn compile(program: &str, reading: &str, options: &[&str]) -> String {
    let args = [&["compile", program, "--hermeneutic", reading], options].concat();
    let (code, out, err) = run(&args);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    out
}

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// Each relationship as `from kind rule`.
fn outcomes(report: &Value) -> Vec<String> {
    let text = |value: &Value| value.as_str().unwrap_or("-").to_owned();
    report["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            format!(
                "{} {} {}",
                text(&r["from"]),
                text(&r["kind"]),
                text(&r["rule"])
            )
        })
        .collect()
}

/// Writes a module to a directory of the test's own and returns its path.
fn module(directory: &str, name: &str, text: &str) -> String {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(directory);
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join(format!("{name}.hn"));
    fs::write(&path, format!("module {name}\n{text}")).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn the_orpheus_module_gives_both_golden_reports() {
    let reading = "library/Readings.Orpheus.hn";
    assert_eq!(
        compile(GLANCE, reading, &[]),
        include_str!("../fixtures/backward-glance/expected.report.json")
    );
    assert_eq!(
        compile(GLANCE, reading, &["--disable-rule", "return_condition"]),
        include_str!("../fixtures/backward-glance/expected.no-return-rule.report.json")
    );
}

#[test]
fn a_new_story_and_a_rival_reading_need_only_modules() {
    let icarus = compile(ICARUS, "fixtures/icarus/Readings.Icarus.hn", &[]);
    let excess = compile(ICARUS, "fixtures/icarus/Readings.Excess.hn", &[]);
    assert_eq!(
        icarus,
        include_str!("../fixtures/icarus/expected.icarus.report.json")
    );
    assert_eq!(
        excess,
        include_str!("../fixtures/icarus/expected.excess.report.json")
    );

    let (icarus, excess) = (json(&icarus), json(&excess));
    assert_eq!(
        outcomes(&icarus),
        [
            "A1 narrative_consequence melting",
            "A2 narrative_consequence falling",
            "A3 hermeneutical_leap -",
        ]
    );
    assert_eq!(
        outcomes(&excess),
        [
            "A1 moral_consequence price_of_excess",
            "A2 hermeneutical_leap -",
            "A3 hermeneutical_leap -",
        ]
    );
    for key in ["atoms", "scope", "unassessed"] {
        assert_eq!(icarus[key], excess[key], "{key}");
    }
}

#[test]
fn editing_a_reading_changes_the_relationship_with_the_same_binary() {
    let source = |body: &str| format!("import Stories.BackwardGlance\nreading test 1\n{body}");
    let library = ["-I", "library"];
    let outcome = |body: &str| {
        let path = module("edited", "Edited", &source(body));
        outcomes(&json(&compile(GLANCE, &path, &library))).remove(0)
    };
    assert_eq!(
        outcome(""),
        "A1 hermeneutical_leap -",
        "importing a story enables none of its rules"
    );
    assert_eq!(
        outcome("enable return_condition"),
        "A1 narrative_consequence return_condition"
    );
    assert_eq!(
        outcome(
            "rule psychological_motive doubt(a, b): \
             looks_back_before_daylight(a, b) => loses_again(a, b)\nenable doubt"
        ),
        "A1 psychological_motive doubt"
    );
}

#[test]
fn narrative_rules_and_formal_assumptions_do_not_stand_in_for_each_other() {
    let story = "primitive falls(x)\nprimitive lands(x)\n\
                 rule consequence told(x): falls(x) => lands(x)\n\
                 assumption Proved(x): falls(x) => lands(x)\nreading test 1\n";
    let claim = "claim C(x): falls(x) => lands(x)\n";
    let program = module("formal", "Program", "");
    fs::write(&program, "falls(Icarus)\nlands(Icarus)\n").unwrap();

    // The enabled rule licenses the narration. A claim gets nothing from it.
    let path = module(
        "formal",
        "Told",
        &format!("{story}enable told\n{claim}  apply * from falls(x)"),
    );
    assert_eq!(
        outcomes(&json(&compile(&program, &path, &[]))),
        ["A1 consequence told"]
    );
    let (code, out, _) = run(&["check", &path]);
    assert_eq!(code, 0);
    assert_eq!(json(&out)["claims"][0]["outcome"], "hermeneutical_leap");
    assert_eq!(json(&out)["enabled_assumptions"], json!([]));

    // Naming the rule in a proof is refused outright.
    let named = module(
        "formal",
        "Named",
        &format!("{story}enable told\n{claim}  apply told from falls(x)"),
    );
    let (code, out, _) = run(&["check", &named]);
    assert_eq!(code, 1);
    assert_eq!(
        json(&out)["diagnostics"][0]["code"],
        "unsupported_inference"
    );

    // The enabled assumption verifies the claim. The narration gets nothing from it.
    let path = module(
        "formal",
        "Proven",
        &format!("{story}enable Proved\n{claim}  apply * from falls(x)"),
    );
    assert_eq!(
        outcomes(&json(&compile(&program, &path, &[]))),
        ["A1 hermeneutical_leap -"]
    );
    let (_, out, _) = run(&["check", &path]);
    assert_eq!(json(&out)["claims"][0]["outcome"], "verified");
}

#[test]
fn a_faulty_reading_is_an_error_and_never_a_leap() {
    for (name, body, code) in [
        ("NoReading", "primitive falls(x)", "missing_reading"),
        ("Undeclared", "reading r 1\nenable nothing", "unbound_name"),
        ("Malformed", "reading r", "syntax_error"),
    ] {
        let path = module("faulty", name, body);
        let (exit, out, err) = run(&["compile", GLANCE, "--hermeneutic", &path]);
        assert_eq!(exit, 1, "{name}");
        assert!(err.starts_with(&format!("{name}:")), "{err}");
        let report = json(&out);
        assert_eq!(report["status"], "hermeneutic_error");
        assert_eq!(report["relationships"], json!([]));
        assert_eq!(report["diagnostics"][0]["code"], code);
        assert_eq!(report["diagnostics"][0]["module"], name);
    }
}

#[test]
fn unusable_arguments_are_usage_errors() {
    for (args, expected) in [
        (
            vec!["--hermeneutic", "no-such-reading.hn"],
            "cannot read no-such-reading.hn",
        ),
        (
            vec!["--hermeneutic", "orpheus", "-I", "library"],
            "-I needs --hermeneutic READING.hn",
        ),
        (
            vec![
                "--hermeneutic",
                "fixtures/icarus/Readings.Icarus.hn",
                "--disable-rule",
                "nope",
            ],
            "hermeneutic `icarus` has no rule `nope` (rules: melting, falling)",
        ),
    ] {
        let (code, out, err) = run(&[&["compile", ICARUS], &args[..]].concat());
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(expected), "{args:?}: {err}");
    }
}
