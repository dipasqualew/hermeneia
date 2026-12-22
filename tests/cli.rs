//! Runs `hermeneia compile` through `cli::run` (E1-07).

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use hermeneia::cli::{EXIT_OK, EXIT_SYNTAX, EXIT_USAGE, run};
use serde_json::{Value, json};

const PROGRAM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/fixtures/backward-glance/program.hn"
);
const REFERENCE: &str = include_str!("../fixtures/backward-glance/expected.report.json");
const CONTROL: &str =
    include_str!("../fixtures/backward-glance/expected.no-return-rule.report.json");

/// Runs `hermeneia compile` with `args` and returns the exit code, stdout and stderr.
fn compile(args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = ["compile"]
        .iter()
        .chain(args)
        .map(ToString::to_string)
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// A path for a test's own file. Each test uses a different `name`.
fn temp_path(name: &str) -> String {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    path.to_str().unwrap().to_owned()
}

fn temp_file(name: &str, contents: &[u8]) -> String {
    let path = temp_path(name);
    fs::write(&path, contents).unwrap();
    path
}

/// Checks that `args` are a usage error with no report, and that stderr mentions `expected`.
fn assert_usage_error(args: &[&str], expected: &str) {
    let (code, out, err) = compile(args);
    assert_eq!(code, EXIT_USAGE, "{args:?}");
    assert_eq!(out, "", "{args:?}");
    assert!(err.contains(expected), "{args:?}: {err}");
}

#[test]
fn the_reference_prints_the_expected_report() {
    let (code, out, err) = compile(&[PROGRAM, "--hermeneutic", "orpheus"]);
    assert_eq!((code, out.as_str(), err.as_str()), (EXIT_OK, REFERENCE, ""));
}

#[test]
fn the_control_prints_the_control_report() {
    let once = ["--disable-rule", "return_condition"];
    for disable in [once.to_vec(), once.repeat(2)] {
        let args = [&["--hermeneutic", "orpheus"], &disable[..], &[PROGRAM]].concat();
        let (code, out, err) = compile(&args);
        assert_eq!((code, out.as_str(), err.as_str()), (EXIT_OK, CONTROL, ""));
    }
}

#[test]
fn a_malformed_program_gives_a_located_diagnostic_and_no_relationships() {
    let path = temp_file("malformed.hn", b"A1 looks_back(Orpheus, Eurydice");
    let (code, out, err) = compile(&[
        &path,
        "--hermeneutic",
        "orpheus",
        "--disable-rule",
        "return_condition",
    ]);
    assert_eq!(code, EXIT_SYNTAX);
    assert!(err.starts_with(&format!("{path}:1:32: E003: ")), "{err}");

    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["status"], "syntax_error");
    assert_eq!(report["relationships"], json!([]));
    assert_eq!(report["diagnostics"][0]["code"], "E003");
    assert_eq!(report["diagnostics"][0]["span"]["column"], 32);
    assert_eq!(
        report["hermeneutic"]["disabled_rules"],
        json!(["return_condition"])
    );
}

#[test]
fn output_goes_to_a_file_with_o() {
    let path = temp_path("output.report.json");
    let (code, out, err) = compile(&[PROGRAM, "--hermeneutic", "orpheus", "-o", &path]);
    assert_eq!((code, out.as_str(), err.as_str()), (EXIT_OK, "", ""));
    assert_eq!(fs::read_to_string(path).unwrap(), REFERENCE);
}

#[test]
fn unknown_names_are_usage_errors_that_list_the_known_ones() {
    assert_usage_error(
        &[PROGRAM, "--hermeneutic", "freud"],
        "unknown hermeneutic `freud` (known: orpheus)",
    );
    assert_usage_error(
        &[
            PROGRAM,
            "--hermeneutic",
            "orpheus",
            "--disable-rule",
            "nope",
        ],
        "hermeneutic `orpheus` has no rule `nope` (rules: return_condition)",
    );
}

#[test]
fn bad_arguments_are_usage_errors() {
    assert_usage_error(&[PROGRAM], "--hermeneutic is required");
    assert_usage_error(&["--hermeneutic", "orpheus"], "PROGRAM.hn is required");
    assert_usage_error(&[PROGRAM, "--hermeneutic"], "--hermeneutic needs a value");
    assert_usage_error(
        &[PROGRAM, "-o", "--hermeneutic", "orpheus"],
        "-o needs a value",
    );
    assert_usage_error(&[PROGRAM, "--bogus"], "unrecognized argument: --bogus");
    assert_usage_error(&[PROGRAM, PROGRAM], "PROGRAM.hn given more than once");
}

#[test]
fn unreadable_programs_are_usage_errors() {
    let missing = temp_path("missing.hn");
    let binary = temp_file("binary.hn", b"\xff\xfe");
    for path in [missing, binary] {
        assert_usage_error(
            &[&path, "--hermeneutic", "orpheus"],
            &format!("cannot read {path}"),
        );
    }
}

#[test]
fn a_report_that_cannot_be_written_is_an_error() {
    struct Closed;
    impl Write for Closed {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let args = ["compile", PROGRAM, "--hermeneutic", "orpheus"].map(ToOwned::to_owned);
    let mut err = Vec::new();
    assert_eq!(run(&args, &mut Closed, &mut err), EXIT_USAGE);
    assert!(
        String::from_utf8(err)
            .unwrap()
            .contains("cannot write to stdout")
    );

    let path = temp_path("no-such-directory/report.json");
    assert_usage_error(
        &[PROGRAM, "--hermeneutic", "orpheus", "-o", &path],
        &format!("cannot write to {path}"),
    );
}

#[test]
fn compile_help_prints_usage() {
    let (code, out, _) = compile(&["--help"]);
    assert_eq!(code, EXIT_OK);
    assert!(out.contains("--disable-rule NAME"));
}
