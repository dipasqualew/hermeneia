//! Compiles every example in `docs/language.md` (E2-08).
//!
//! In that page, a block marked `hn` is a whole program, a `json` block is part of the report of the
//! program before it, and a `text` block is a diagnostic.

use hermeneia::cli::{EXIT_OK, EXIT_SYNTAX, run};

const PAGE: &str = include_str!("../docs/language.md");

/// The language and the text of each fenced block, in order.
fn blocks() -> Vec<(&'static str, &'static str)> {
    let parts: Vec<_> = PAGE.split("```").collect();
    assert_eq!(parts.len() % 2, 1, "a fence is not closed");
    parts
        .iter()
        .skip(1)
        .step_by(2)
        .map(|block| block.split_once('\n').unwrap())
        .collect()
}

/// Compiles `text`, saved as `name`. Returns the exit code, stdout, and stderr without the
/// directory of the program.
fn compile(name: &str, text: &str) -> (u8, String, String) {
    let directory = env!("CARGO_TARGET_TMPDIR");
    let path = format!("{directory}/{name}");
    std::fs::write(&path, text).unwrap();
    let args = ["compile", &path, "--hermeneutic", "orpheus"].map(str::to_owned);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    let err = String::from_utf8(err).unwrap();
    (
        code,
        String::from_utf8(out).unwrap(),
        err.replace(&format!("{directory}/"), ""),
    )
}

/// Drops the indentation, which depends on how deep a fragment is in the report.
fn unindented(json: &str) -> String {
    json.lines()
        .map(|line| line.trim().to_owned() + "\n")
        .collect()
}

#[test]
fn every_example_compiles_and_gives_the_report_shown() {
    let mut report = None;
    let mut programs = 0;
    for (language, text) in blocks() {
        match language {
            "hn" => {
                programs += 1;
                let (code, out, err) = compile(&format!("language-{programs}.hn"), text);
                assert_eq!(code, EXIT_OK, "{text}");
                // Some examples use predicates outside the vocabulary, which gives warnings.
                assert!(err.lines().all(|line| line.contains(": W00")), "{err}");
                report = Some(unindented(&out));
            }
            "json" => {
                let report = report.as_ref().expect("a program comes before its report");
                // What follows the fragment, such as a comma, is not part of the example.
                let fragment = unindented(text);
                assert!(report.contains(fragment.trim_end()), "{text}\n{report}");
            }
            "text" | "ebnf" => {}
            other => panic!("unexpected block language `{other}`:\n{text}"),
        }
    }
    assert!(programs > 0);
}

#[test]
fn every_diagnostic_shown_is_the_one_printed() {
    let header_example = blocks()
        .into_iter()
        .find(|(language, text)| *language == "hn" && text.starts_with("hermeneutic orpheus 1\n"))
        .unwrap()
        .1;
    let (code, _, mismatch) = compile(
        "program.hn",
        &header_example.replace("hermeneutic orpheus 1", "hermeneutic orpheus 2"),
    );
    assert_eq!(code, EXIT_SYNTAX);

    let broken = "A1 looks_back(Orpheus, Eurydice";
    assert!(PAGE.contains(&format!("`{broken}`")));
    let (code, _, unclosed) = compile("language-broken.hn", broken);
    assert_eq!(code, EXIT_SYNTAX);

    let unfamiliar = blocks()
        .into_iter()
        .find(|(language, text)| *language == "hn" && text.contains("not(leaves(Orpheus))"))
        .unwrap()
        .1;
    let (code, _, warnings) = compile("program.hn", unfamiliar);
    assert_eq!(code, EXIT_OK);

    // All the `text` blocks, so that a program cannot be shown in one without being compiled.
    let shown: Vec<_> = blocks()
        .into_iter()
        .filter(|(language, _)| *language == "text")
        .map(|(_, text)| text)
        .collect();
    assert_eq!(
        shown,
        [
            mismatch.as_str(),
            unclosed.strip_prefix("language-broken.hn:").unwrap(),
            warnings.as_str(),
        ]
    );
}
