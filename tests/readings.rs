//! Readings loaded by path, with the story, its rules and the reading all in `.hn` files (E8-03).

use std::fs;
use std::path::Path;
use std::process::Command;

use hermeneia::hermeneutic::registry;
use hermeneia::modules::Library;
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

/// Compiles under the reading at `path`, which must fail with one diagnostic at `module:line`.
/// Disabling the rule `bad` must change nothing.
fn assert_rule_fault(path: &str, module: &str, line: u32, code: &str, message: &str) {
    let args = ["compile", GLANCE, "--hermeneutic", path];
    let result = run(&args);
    let (exit, out, err) = &result;
    assert_eq!(*exit, 1, "{path}");
    assert_eq!(
        err.trim_end(),
        format!("{module}:{line}:1: {code}: {message}")
    );
    let report = json(out);
    assert_eq!(report["status"], "hermeneutic_error", "{path}");
    assert_eq!(report["atoms"], json!([]), "{path}");
    assert_eq!(report["relationships"], json!([]), "{path}");
    let [diagnostic] = report["diagnostics"].as_array().unwrap().as_slice() else {
        panic!("{path}: expected one diagnostic: {report}");
    };
    assert_eq!(diagnostic["code"], code, "{path}");
    assert_eq!(diagnostic["message"], message, "{path}");
    assert_eq!(diagnostic["module"], module, "{path}");
    assert_eq!(diagnostic["span"]["line"], line, "{path}");

    let disabled = run(&[&args[..], &["--disable-rule", "bad"]].concat());
    assert_eq!(disabled, result, "{path}: disabling the rule");
}

#[test]
fn a_faulty_rule_is_an_error_that_disabling_it_does_not_hide() {
    for (name, rules, line, code, message) in [
        (
            "UndeclaredPremise",
            "rule k bad(x): lands(x) => falls(x)\nenable bad",
            5,
            "unbound_name",
            "lands",
        ),
        (
            "UndeclaredConclusion",
            "rule k bad(x): falls(x) => lands(x)\nenable bad",
            5,
            "unbound_name",
            "lands",
        ),
        (
            "NotEnabled",
            "rule k bad(x): falls(x) => lands(x)",
            5,
            "unbound_name",
            "lands",
        ),
        (
            "PremiseArity",
            "rule k bad(x): meets(x) => falls(x)\nenable bad",
            5,
            "arity",
            "PremiseArity.meets expects 2 arguments",
        ),
        (
            "ConclusionArity",
            "rule k bad(x): falls(x) => meets(x)\nenable bad",
            5,
            "arity",
            "ConclusionArity.meets expects 2 arguments",
        ),
        (
            "ConclusionOnlyParameter",
            "rule k bad(x, z): falls(x) => meets(x, z)\nenable bad",
            5,
            "unbound_premise_variable",
            "z",
        ),
        (
            "ConclusionOnlyVariable",
            "rule k bad(x): falls(x) => meets(x, z)\nenable bad",
            5,
            "unbound_variable",
            "z",
        ),
        (
            "DuplicateRule",
            "rule k bad(x): falls(x) => falls(x)\n\
             rule k bad(x): meets(x, x) => falls(x)\nenable bad",
            6,
            "duplicate_name",
            "DuplicateRule.bad",
        ),
    ] {
        let vocabulary = "reading r 1\nprimitive falls(x)\nprimitive meets(x, y)";
        let path = module("faulty-rules", name, &format!("{vocabulary}\n{rules}"));
        assert_rule_fault(&path, name, line, code, message);
    }
}

#[test]
fn enabled_rules_from_two_modules_cannot_share_a_name() {
    let directory = "same-local-name";
    let rule = "rule k bad(x): falls(x) => lands(x)";
    module(
        directory,
        "First",
        &format!("primitive falls(x)\nprimitive lands(x)\n{rule}"),
    );
    module(directory, "Second", &format!("import First\n{rule}"));
    let source = "import First\nimport Second\nreading r 1\nenable First.bad";

    let path = module(directory, "Both", &format!("{source}\nenable Second.bad"));
    let message = "two selected rules are called `bad`";
    assert_rule_fault(&path, "Second", 3, "ambiguous_name", message);

    // The names clash only when both rules are enabled.
    let path = module(directory, "One", source);
    let (code, out, _) = run(&["compile", GLANCE, "--hermeneutic", &path]);
    assert_eq!((code, &json(&out)["status"]), (0, &json!("compiled")));
}

#[test]
fn every_reading_in_the_repository_is_valid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let load = |path: &str| {
        let reading = Library::load(&root.join(path), None)
            .and_then(|library| library.reading())
            .unwrap_or_else(|error| panic!("{path}: {error:?}"));
        assert_eq!(reading.validate(), Ok(()), "{path}");
        reading
    };
    for path in [
        "fixtures/icarus/Readings.Icarus.hn",
        "fixtures/icarus/Readings.Excess.hn",
        "fixtures/reading-versions/Readings.SongV1.hn",
        "fixtures/reading-versions/Readings.SongV2.hn",
        "fixtures/three-readings/Readings.Cause.hn",
        "fixtures/three-readings/Readings.Motive.hn",
        "fixtures/three-readings/Readings.Symbol.hn",
    ] {
        load(path);
    }
    assert_eq!(
        load("library/Readings.Orpheus.hn"),
        registry::get("orpheus").unwrap(),
        "the file and the embedded copy are the same reading"
    );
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
            "-I needs a reading given as READING.hn",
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
