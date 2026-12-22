//! Uncertainty notes and source spans are reported and never change a classification (E2-05).

use hermeneia::cli::{EXIT_OK, EXIT_SYNTAX, run};
use hermeneia::compile::{AdjacentForward, compile};
use hermeneia::hermeneutic::registry;
use hermeneia::report::{to_json, to_report};
use hermeneia::syntax::parse;
use serde_json::{Value, json};

const PASSAGE: &str = include_str!("../fixtures/uncertainty/passage.txt");
const PROGRAM: &str = include_str!("../fixtures/uncertainty/program.hn");
const EXPECTED: &str = include_str!("../fixtures/uncertainty/expected.report.json");

fn report(text: &str) -> Value {
    let hermeneutic = registry::get("orpheus").unwrap();
    let program = parse(text).unwrap();
    let result = compile(&program, &hermeneutic, &AdjacentForward);
    serde_json::from_str(&to_json(&to_report(&result, &hermeneutic))).unwrap()
}

/// Runs `compile` on the program at `path`. Returns the exit code, stdout and stderr.
fn run_compile(path: &str) -> (u8, String, String) {
    let args = ["compile", path, "--hermeneutic", "orpheus"].map(ToOwned::to_owned);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn the_report_has_every_uncertainty_and_source_span() {
    let program = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/uncertainty/program.hn"
    );
    assert_eq!(
        run_compile(program),
        (
            EXIT_OK,
            EXPECTED.to_owned(),
            format!(
                "{program}:9:1: W001: predicate `forgives` is not in the vocabulary of orpheus v1\n"
            )
        )
    );

    let report: Value = serde_json::from_str(EXPECTED).unwrap();
    assert_eq!(
        report["atoms"][0]["source_span"],
        json!({ "start": 0, "end": 61 })
    );
    assert_eq!(
        report["atoms"][0]["uncertainties"],
        json!([{
            "about": "segmentation",
            "note": "looking back and not yet reaching daylight could be two atoms",
        }])
    );
    assert_eq!(
        report["atoms"][1]["uncertainties"],
        json!([
            { "about": "reference", "note": "\"her\" is taken to be Eurydice" },
            { "about": "meaning", "note": "\"again\" is taken to recall her first death" },
        ])
    );
}

/// The compiler does not read the passage, so this only keeps the fixture honest.
#[test]
fn the_fixture_spans_select_the_quotations() {
    for atom in parse(PROGRAM).unwrap().atoms {
        let span = atom.source_span.unwrap();
        let (start, end) = (span.start as usize, span.end as usize);
        let quoted: String = PASSAGE.chars().skip(start).take(end - start).collect();
        assert_eq!(Some(quoted), atom.source, "{}", atom.id);
    }
}

#[test]
fn neither_annotation_changes_a_classification() {
    let bare: String = PROGRAM
        .lines()
        .filter(|line| !line.starts_with(' '))
        .flat_map(|line| [line, "\n"])
        .collect();
    let (bare, annotated) = (report(&bare), report(PROGRAM));
    assert_eq!(annotated["relationships"], bare["relationships"]);
    assert_eq!(annotated["unassessed"], bare["unassessed"]);
    for report in [&annotated, &bare] {
        let [warning] = report["diagnostics"].as_array().unwrap().as_slice() else {
            panic!("only A3 is outside the vocabulary: {report}");
        };
        assert_eq!(warning["code"], "W001");
    }
    assert_eq!(
        annotated["relationships"][0]["kind"],
        "narrative_consequence"
    );
    assert_eq!(annotated["relationships"][1]["kind"], "hermeneutical_leap");

    for atom in bare["atoms"].as_array().unwrap() {
        assert_eq!(atom.get("source_span"), None);
        assert_eq!(atom.get("uncertainties"), None);
    }
}

#[test]
fn a_span_that_ends_before_it_starts_is_a_located_error() {
    let path = std::env::temp_dir().join(format!("hermeneia-span-{}.hn", std::process::id()));
    std::fs::write(&path, "A1 p(X)\n   source \"x\" at 61..0\n").unwrap();
    let (code, out, err) = run_compile(path.to_str().unwrap());
    std::fs::remove_file(&path).unwrap();

    assert_eq!(code, EXIT_SYNTAX);
    assert!(err.contains("2:18: E009"), "{err}");
    let report: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(report["status"], "syntax_error");
    assert_eq!(report["relationships"], json!([]));
    assert_eq!(report["diagnostics"][0]["code"], "E009");
    assert_eq!(
        report["diagnostics"][0]["span"],
        json!({ "line": 2, "column": 18, "end_line": 2, "end_column": 23 })
    );
}
