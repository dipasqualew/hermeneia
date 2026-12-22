//! A program can name the hermeneutic it was written for, and is not compiled under another (E2-06).

use std::fs;
use std::path::Path;

use hermeneia::cli::{EXIT_OK, EXIT_SYNTAX, run};
use serde_json::{Value, json};

const PROGRAM: &str = include_str!("../fixtures/backward-glance/program.hn");
const REFERENCE: &str = include_str!("../fixtures/backward-glance/expected.report.json");
const CONTROL: &str =
    include_str!("../fixtures/backward-glance/expected.no-return-rule.report.json");
const EXCESS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/fixtures/icarus/Readings.Excess.hn"
);

/// The reference program with `header` in place of its first line, a comment, so that no atom moves.
fn with_header(header: &str) -> String {
    let (comment, atoms) = PROGRAM.split_once('\n').unwrap();
    assert!(comment.starts_with('#'));
    format!("{header}\n{atoms}")
}

/// Compiles `text`, saved as `name`. Returns the path, exit code, stdout and stderr.
fn compile(name: &str, text: &str, options: &[&str]) -> (String, u8, String, String) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let args: Vec<String> = [&["compile", path.as_str()], options]
        .concat()
        .into_iter()
        .map(ToOwned::to_owned)
        .collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        path,
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn an_agreeing_header_changes_nothing() {
    let text = with_header("hermeneutic orpheus 1");
    let flag = ["--hermeneutic", "orpheus"];
    let (_, code, out, err) = compile("header-agrees.hn", &text, &flag);
    assert_eq!((code, out.as_str(), err.as_str()), (EXIT_OK, REFERENCE, ""));

    let control = [&flag[..], &["--disable-rule", "return_condition"]].concat();
    let (_, code, out, err) = compile("header-agrees-control.hn", &text, &control);
    assert_eq!((code, out.as_str(), err.as_str()), (EXIT_OK, CONTROL, ""));
}

#[test]
fn a_header_names_the_id_of_a_reading_not_its_file() {
    let text = with_header("hermeneutic excess 1");
    let (_, code, out, _) = compile("header-reading.hn", &text, &["--hermeneutic", EXCESS]);
    assert_eq!(code, EXIT_OK);
    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["status"], "compiled");
}

#[test]
fn a_mismatch_is_located_and_has_no_relationships() {
    let cases = [
        ("orpheus 2", "orpheus v2", "orpheus", "orpheus", 22),
        ("orpheus 01", "orpheus v01", "orpheus", "orpheus", 23),
        ("Orpheus 1", "Orpheus v1", "orpheus", "orpheus", 22),
        ("orpheus 1", "orpheus v1", EXCESS, "excess", 22),
    ];
    for (index, (header, wanted, flag, loaded, end_column)) in cases.into_iter().enumerate() {
        let text = with_header(&format!("hermeneutic {header}"));
        let name = format!("header-mismatch-{index}.hn");
        let (path, code, out, err) = compile(&name, &text, &["--hermeneutic", flag]);

        let message =
            format!("program is written for {wanted}, but the hermeneutic given is {loaded} v1");
        assert_eq!(code, EXIT_SYNTAX, "{header}");
        assert_eq!(err, format!("{path}:1:1: H001: {message}\n"));
        assert_eq!(
            serde_json::from_str::<Value>(&out).unwrap(),
            json!({
                "status": "hermeneutic_mismatch",
                "hermeneutic": { "id": loaded, "version": "1" },
                "atoms": [],
                "relationships": [],
                "diagnostics": [{
                    "code": "H001",
                    "severity": "error",
                    "message": message,
                    "span": { "line": 1, "column": 1, "end_line": 1, "end_column": end_column },
                }],
            })
        );
    }
}

#[test]
fn a_misplaced_header_is_a_located_syntax_error() {
    let late = format!("{PROGRAM}hermeneutic orpheus 1\n");
    let twice = with_header("hermeneutic orpheus 1\nhermeneutic orpheus 1");
    for (name, text, line) in [
        ("header-late.hn", late, PROGRAM.lines().count() + 1),
        ("header-twice.hn", twice, 2),
    ] {
        let (path, code, out, err) = compile(name, &text, &["--hermeneutic", "orpheus"]);
        assert_eq!(code, EXIT_SYNTAX, "{name}");
        assert!(
            err.starts_with(&format!("{path}:{line}:1: E010: ")),
            "{err}"
        );
        let report: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(report["status"], "syntax_error");
        assert_eq!(report["relationships"], json!([]));
        assert_eq!(report["diagnostics"][0]["span"]["line"], line);
    }
}
