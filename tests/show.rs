//! Shows one reading with `hermeneia hermeneutics show` (E3-05).

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

const GLANCE: &str = "fixtures/backward-glance/program.hn";
const CLIMB: &str = "fixtures/three-readings/program.hn";
const MOTIVE: &str = "fixtures/three-readings/Readings.Motive.hn";
const GUIDE: &str = include_str!("../docs/modules.md");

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

/// What `show` prints for a reading that it can show.
fn show(reading: &str, options: &[&str]) -> String {
    let (code, out, err) = run(&[&["hermeneutics", "show", reading], options].concat());
    assert_eq!((code, err.as_str()), (0, ""), "{reading}");
    out
}

fn show_json(reading: &str, options: &[&str]) -> Value {
    serde_json::from_str(&show(reading, &[options, &["--json"]].concat())).unwrap()
}

fn report(program: &str, reading: &str, options: &[&str]) -> Value {
    let args = [&["compile", program, "--hermeneutic", reading], options].concat();
    let (code, out, _) = run(&args);
    assert_eq!(code, 0, "{out}");
    serde_json::from_str(&out).unwrap()
}

/// Writes a file to this test's own directory and returns its path.
fn write(name: &str, text: &str) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("show")
        .join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn json_is_the_hermeneutic_of_the_report() {
    for (program, reading, options) in [
        (GLANCE, "orpheus", &[][..]),
        (GLANCE, "orpheus", &["--disable-rule", "return_condition"]),
        (CLIMB, MOTIVE, &[]),
        (CLIMB, MOTIVE, &["--disable-rule", "grief"]),
    ] {
        assert_eq!(
            show_json(reading, options),
            report(program, reading, options)["hermeneutic"],
            "{reading} {options:?}"
        );
    }
}

#[test]
fn the_guide_has_the_text_that_is_printed() {
    let control = ["--disable-rule", "return_condition"];
    let text = show("orpheus", &control);
    let example = format!(
        "```text\n$ hermeneia hermeneutics show orpheus --disable-rule return_condition\n{text}```"
    );
    assert!(GUIDE.contains(&example), "{text}");

    let reference = show("orpheus", &[]);
    assert!(!reference.contains("disabled"), "{reference}");
    assert!(!reference.contains("same condition"), "{reference}");
    assert_eq!(
        text.replace("  disabled rules: return_condition\n", "")
            .replace(" (disabled)", ""),
        reference
    );
}

#[test]
fn motive_explains_one_condition_twice() {
    let heading = "\nrules with the same condition:\n  fear_of_loss, need_to_see\n";
    assert!(show(MOTIVE, &[]).ends_with(heading));
    assert_eq!(
        show_json(MOTIVE, &[])["shared_conditions"],
        json!([["fear_of_loss", "need_to_see"]])
    );

    let fear = ["--disable-rule", "fear_of_loss"];
    let need = ["--disable-rule", "need_to_see"];
    let leap = Value::Null;
    for (options, expected) in [
        (vec![], vec![json!("fear_of_loss"), json!("need_to_see")]),
        (fear.to_vec(), vec![json!("need_to_see")]),
        (need.to_vec(), vec![json!("fear_of_loss")]),
        ([fear, need].concat(), vec![leap]),
    ] {
        if !options.is_empty() {
            assert!(!show(MOTIVE, &options).contains("same condition"));
            assert_eq!(show_json(MOTIVE, &options).get("shared_conditions"), None);
        }
        let report = report(CLIMB, MOTIVE, &options);
        let grounds: Vec<_> = report["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["from"] == "A3" && r["to"] == "A4")
            .map(|r| {
                assert_eq!(r["rule"].is_null(), r["kind"] == "hermeneutical_leap");
                r["rule"].clone()
            })
            .collect();
        assert_eq!(grounds, expected, "{options:?}");
    }
}

#[test]
fn a_shared_condition_ignores_names_and_kinds_but_not_positions() {
    let path = write(
        "Conditions.hn",
        "module Conditions\nreading conditions 1\n\
         primitive p(one, two)\nprimitive q(one)\n\
         rule cause plain(x, y): p(x, y) => q(x)\n  note \"First.\\n\\u001b[2Jrules:\"\n\
         rule cause second(x, y): p(x, y) => q(y)\n\
         rule cause same(x): p(x, x) => q(x)\n\
         rule motive renamed(b, a): p(a, b) => q(a)\n\
         enable renamed\nenable same\nenable second\nenable plain\n",
    );
    let reading = show_json(&path, &[]);
    assert_eq!(reading["shared_conditions"], json!([["plain", "renamed"]]));
    // Each rule keeps its own variables, kind and note.
    assert_eq!(
        reading["rules"][3]["premise"]["args"],
        json!([{ "variable": "a" }, { "variable": "b" }])
    );

    let text = show(&path, &[]);
    assert!(text.contains(
        "  plain\n    p(x, y) => q(x)\n    kind: cause\n    First. [2Jrules:\n    from Conditions\n"
    ));
    assert!(
        text.contains("  renamed\n    p(a, b) => q(a)\n    kind: motive\n    from Conditions\n")
    );
}

#[test]
fn a_reading_with_nothing_in_it_says_so() {
    let path = write("Empty.hn", "module Empty\nreading empty 1\n");
    assert_eq!(
        show(&path, &[]),
        "empty 1\n  module: Empty\n  imports: none\n\nvocabulary:\n  none\n\nselected rules:\n  none\n"
    );
}

#[test]
fn a_second_directory_serves_imports_as_in_compile() {
    let path = write(
        "elsewhere/Far.hn",
        "module Far\nimport Stories.BackwardGlance\nreading far 1\nenable return_condition\n",
    );
    let (code, out, err) = run(&["hermeneutics", "show", &path]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.starts_with("Far:2:1: missing_import: "), "{err}");

    let options = ["-I", "library"];
    assert_eq!(
        show_json(&path, &options),
        report(GLANCE, &path, &options)["hermeneutic"]
    );
}

#[test]
fn an_error_prints_no_reading() {
    let faulty = write(
        "Faulty.hn",
        "module Faulty\nreading faulty 1\nprimitive p(x)\nrule cause r(x): p(x) => q(x)\n",
    );
    let binary = write("binary.hn", "");
    fs::write(&binary, b"\xff\xfe").unwrap();
    for (args, code, message) in [
        (&[faulty.as_str()][..], 1, "Faulty:4:1: unbound_name: "),
        (
            &["fixtures/three-readings/Stories.Climb.hn"],
            1,
            "missing_reading: ",
        ),
        (
            &["freud"],
            2,
            "unknown hermeneutic `freud` (known: orpheus)",
        ),
        (&["missing.hn"], 2, "cannot read missing.hn: "),
        (&[&binary], 2, "cannot read "),
        (
            &[MOTIVE, "--disable-rule", "greif"],
            2,
            "hermeneutic `motive` has no rule `greif`",
        ),
        (
            &["orpheus", "-I", "library"],
            2,
            "-I needs a reading given as",
        ),
        (&[], 2, "ID|READING.hn is required"),
        (
            &["orpheus", MOTIVE],
            2,
            "ID|READING.hn given more than once",
        ),
        (
            &["orpheus", "--disable-rule"],
            2,
            "--disable-rule needs a value",
        ),
        (&["orpheus", "-o", "x"], 2, "unrecognized argument: -o"),
    ] {
        for json in [&[][..], &["--json"]] {
            let (actual, out, err) = run(&[&["hermeneutics", "show"], args, json].concat());
            assert_eq!((actual, out.as_str()), (code, ""), "{args:?}: {err}");
            assert!(err.contains(message), "{args:?}: {err}");
        }
    }
}
