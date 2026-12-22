//! Runs `hermeneia compile` on programs with several broken lines (E2-07).

use std::fs;
use std::path::Path;

use hermeneia::cli::{EXIT_SYNTAX, run};
use serde_json::{Value, json};

/// Compiles `text`, which has syntax errors. Returns the `(line, column, code)` of each one, after
/// checking that the report and stderr agree on them.
fn syntax_errors(name: &str, text: &str) -> Vec<(u64, u64, String)> {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&path, text).unwrap();
    let path = path.to_str().unwrap();
    let args = ["compile", path, "--hermeneutic", "orpheus"].map(str::to_owned);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run(&args, &mut out, &mut err), EXIT_SYNTAX);

    let report: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(report["status"], "syntax_error");
    assert_eq!(report["atoms"], json!([]));
    assert_eq!(report["relationships"], json!([]));

    let mut found = Vec::new();
    let mut lines = Vec::new();
    for diagnostic in report["diagnostics"].as_array().unwrap() {
        let line = diagnostic["span"]["line"].as_u64().unwrap();
        let column = diagnostic["span"]["column"].as_u64().unwrap();
        let code = diagnostic["code"].as_str().unwrap();
        let message = diagnostic["message"].as_str().unwrap();
        lines.push(format!("{path}:{line}:{column}: {code}: {message}\n"));
        found.push((line, column, code.to_owned()));
    }
    assert_eq!(String::from_utf8(err).unwrap(), lines.concat());
    found
}

#[test]
fn errors_on_three_lines_give_three_located_diagnostics() {
    let text = "\
A1 looks_back_before_daylight(Orpheus, Eurydice
   source \"Orpheus looked back at Eurydice before they reached daylight.\"
A2 loses_again(Orpheus, Eurydice)
   source \"He lost her again.
A3 universal_claim(love)
";
    assert_eq!(
        syntax_errors("three-errors.hn", text),
        [
            (1, 48, "E003".to_owned()),
            (4, 11, "E002".to_owned()),
            (5, 20, "E001".to_owned()),
        ]
    );
}

#[test]
fn a_broken_atom_line_with_annotations_gives_one_diagnostic() {
    let text = "\
A1 loses_again(Orpheus, Eurydice
   source \"So he lost her again.\" at 0..21
   marker \"So\"
   uncertain reference \"\\\"her\\\" is taken to be Eurydice\"
A2 universal_claim(\"love always destroys what it loves\")
";
    assert_eq!(
        syntax_errors("one-error.hn", text),
        [(1, 33, "E003".to_owned())]
    );
}
