//! Opens saved reports as a page with `hermeneia view` (E11-01).

use std::fs;
use std::path::Path;

use hermeneia::cli::{EXIT_OK, EXIT_SYNTAX, EXIT_USAGE, run};
use serde_json::{Value, json};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const GLANCE: &str = "fixtures/translations/backward-glance";

/// Runs `hermeneia` and returns the exit code, stdout and stderr.
fn hermeneia(args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let (mut out, mut err) = (vec![], vec![]);
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn fixture(path: &str) -> String {
    format!("{ROOT}/{path}")
}

/// A file of the test's own, alone in its directory. Each test uses a different `name`.
fn alone(name: &str, contents: impl AsRef<[u8]>) -> String {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("view")
        .join(name);
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("report.json");
    fs::write(&path, contents).unwrap();
    path.to_str().unwrap().to_owned()
}

/// The page for the report at `path`, after checking what holds for every page.
fn view(path: &str) -> String {
    let before = fs::read(path).unwrap();
    let (code, page, err) = hermeneia(&["view", path]);
    assert_eq!((code, err.as_str()), (EXIT_OK, ""), "{path}");
    assert_eq!(fs::read(path).unwrap(), before, "{path} changed");

    assert!(page.contains("default-src 'none'"));
    for active in [
        "<script", "<img", "<link", "<iframe", "http://", "https://", "src=",
    ] {
        assert!(!page.contains(active), "{path}: {active}");
    }
    for link in page.split("href=\"").skip(1) {
        let target = link.split('"').next().unwrap();
        let id = target.strip_prefix('#').expect("links stay in the page");
        assert_eq!(page.matches(&format!("id=\"{id}\"")).count(), 1, "{target}");
    }
    page
}

/// The page for a report that is not saved in the repository.
fn view_value(name: &str, report: &Value) -> String {
    view(&alone(name, report.to_string()))
}

/// Follows the link called `name` in a list, checks that its item leads back there, and returns the
/// row and the item.
fn select<'a>(page: &'a str, name: &str) -> (&'a str, &'a str) {
    let end = format!("\">{name}</a>");
    let row = page
        .lines()
        .find(|line| line.starts_with("<li id=") && line.contains(&end))
        .unwrap_or_else(|| panic!("no row for {name}"));
    let id = between(row, "href=\"#", "\"");
    let item = between(
        page,
        &format!("<section class=\"item\" id=\"{id}\">"),
        "</section>",
    );
    let back = between(item, "<p><a href=\"#", "\">Back to the list");
    let back = back.rsplit("href=\"#").next().unwrap();
    assert!(row.starts_with(&format!("<li id=\"{back}\">")), "{name}");
    (row, item)
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = text
        .split_once(start)
        .unwrap_or_else(|| panic!("no {start}"));
    rest.split_once(end).unwrap().0
}

/// The value of a field, as HTML.
fn field<'a>(part: &'a str, name: &str) -> &'a str {
    between(part, &format!("<dt>{name}</dt>\n<dd>"), "</dd>")
}

/// Checks that `path` is refused with a message that names it, and returns the message.
fn refused(path: &str) -> String {
    let (code, out, err) = hermeneia(&["view", path]);
    assert_eq!((code, out.as_str()), (EXIT_USAGE, ""), "{path}");
    let message = err.split_once("hermeneia: error: ").unwrap().1.trim_end();
    assert!(message.contains(path), "{message}");
    message.to_owned()
}

#[test]
fn the_leap_can_be_selected_in_the_narration() {
    // A copy with nothing beside it, so the page can only come from the report.
    let report = fs::read(fixture(&format!("{GLANCE}/report.json"))).unwrap();
    let page = view(&alone("narration", report));
    assert!(field(&page, "Status").starts_with("<code>compiled</code>"));
    assert!(field(&page, "Reading").starts_with("<code>orpheus</code>"));
    assert_eq!(field(&page, "Version"), "<code>1</code>");
    assert_eq!(field(&page, "Disabled rules"), "None");
    assert!(field(&page, "Scope").starts_with("<code>adjacent_forward</code>"));
    assert!(page.contains("<h2>Diagnostics</h2>\n<p>None.</p>"));

    let (row, item) = select(&page, "A2 → A3");
    assert!(row.contains("hermeneutical_leap"));
    assert!(item.contains("He lost her again."));
    assert!(item.contains("Therefore love always destroys what it loves."));
    assert_eq!(field(item, "Outcome"), "<code>hermeneutical_leap</code>");
    assert_eq!(field(item, "Reason"), "No matching rule in orpheus v1");

    let (_, licensed) = select(&page, "A1 → A2");
    assert_eq!(field(licensed, "Rule"), "<code>return_condition</code>");
    assert!(!page.contains("A1 → A3"));

    let (_, atom) = select(&page, "A3");
    assert_eq!(
        field(atom, "Expression"),
        "<code>universal_claim(&quot;love always destroys what it loves&quot;)</code>"
    );
    assert_eq!(field(atom, "In the program"), "line 8, column 1");
}

#[test]
fn the_claim_can_be_selected_in_the_reconstruction() {
    let claim = "LoveDestroys.Argument.LoveAlwaysDestroys";
    for (entry, enabled, outcome) in [
        ("Argument", "None", "hermeneutical_leap"),
        (
            "WithProposal",
            "<code>LoveDestroys.WithProposal.LossCountsAsDestruction</code>, \
             <code>LoveDestroys.WithProposal.OneCaseShowsAll</code>",
            "verified",
        ),
    ] {
        let page = view(&fixture(&format!("{GLANCE}/expected.{entry}.check.json")));
        assert_eq!(
            field(&page, "Entry module"),
            format!("<code>LoveDestroys.{entry}</code>")
        );
        assert_eq!(field(&page, "Enabled assumptions"), enabled);
        assert!(field(&page, "Scope").starts_with("<code>explicit_steps</code>"));
        let (row, item) = select(&page, claim);
        assert!(row.contains(outcome), "{row}");
        assert_eq!(field(item, "Outcome"), format!("<code>{outcome}</code>"));
        assert_eq!(
            field(item, "Target"),
            "<code>LoveDestroys.Terms.LoveDestroys(x, y)</code>"
        );
    }
}

#[test]
fn a_disabled_rule_is_named() {
    let page = view(&fixture(
        "fixtures/backward-glance/expected.no-return-rule.report.json",
    ));
    assert_eq!(
        field(&page, "Disabled rules"),
        "<code>return_condition</code>"
    );
    assert!(select(&page, "A1 → A2").0.contains("hermeneutical_leap"));
}

#[test]
fn a_move_with_two_warrants_is_one_item() {
    let page = view(&fixture("fixtures/ship/expected.service.report.json"));
    let (_, item) = select(&page, "A9 → A10");
    assert_eq!(item.matches("<dt>Rule</dt>").count(), 2);
    assert_eq!(page.matches(">A9 → A10</a>").count(), 1);
}

#[test]
fn a_single_atom_can_be_inspected_without_moves() {
    let program = alone("one-atom-program", "A1 loses_again(Orpheus, Eurydice)\n");
    let (code, report, _) = hermeneia(&["compile", &program, "--hermeneutic", "orpheus"]);
    assert_eq!(code, EXIT_OK);
    let page = view(&alone("one-atom", report));
    assert!(page.contains("The report has no moves."));
    let (_, atom) = select(&page, "A1");
    assert_eq!(
        field(atom, "Expression"),
        "<code>loses_again(Orpheus, Eurydice)</code>"
    );
    assert!(atom.contains("quotes no words"));
}

#[test]
fn a_syntax_error_is_shown_without_an_assessment() {
    let program = fixture("fixtures/backward-glance/malformed.hn");
    let (code, report, _) = hermeneia(&["compile", &program, "--hermeneutic", "orpheus"]);
    assert_eq!(code, EXIT_SYNTAX);
    let page = view(&alone("syntax-error", report));
    assert!(field(&page, "Status").starts_with("<code>syntax_error</code>"));
    assert_eq!(field(&page, "Version"), "<code>1</code>");
    assert_eq!(field(&page, "Scope"), "None. Nothing was assessed.");
    assert!(page.contains(
        "<li>error <code>E003</code> at line 4, column 33: \
         missing `)` to close the argument list opened at column 15</li>"
    ));
    for absent in ["<h2>Moves", "<h2>Atoms", "<h2>Claims", "leap"] {
        assert!(!page.contains(absent), "{absent}");
    }
}

#[test]
fn every_other_failure_can_be_opened() {
    let entry = fixture(&format!("{GLANCE}/LoveDestroys.Argument.hn"));
    let (_, missing_import, _) = hermeneia(&["check", &entry]);
    let page = view(&alone("missing-import", missing_import));
    assert!(field(&page, "Status").starts_with("<code>declaration_error</code>"));
    assert!(page.contains(
        "<code>missing_import</code> at <code>LoveDestroys.Argument</code> line 2, column 1"
    ));

    let (_, unread, _) = hermeneia(&["check", "no-such-file.hn"]);
    let page = view(&alone("read-error", unread));
    assert!(field(&page, "Status").starts_with("<code>read_error</code>"));

    let program = alone("mismatch-program", "hermeneutic orpheus 2\nA1 p(X)\n");
    let (_, mismatch, _) = hermeneia(&["compile", &program, "--hermeneutic", "orpheus"]);
    let page = view(&alone("mismatch", mismatch));
    assert!(page.contains("<code>H001</code> at line 1, column 1"));

    let reading = fixture("fixtures/circular-evidence/SelfReference.hn");
    let (_, faulty, _) = hermeneia(&["compile", &program, "--hermeneutic", &reading]);
    let page = view(&alone("hermeneutic-error", faulty));
    assert_eq!(field(&page, "Reading"), "Not named in the report.");

    let page = view_value(
        "internal-error",
        &json!({"status": "internal_error", "atoms": [], "relationships": [], "diagnostics": [
            {"code": "I001", "severity": "error", "message": "broken", "span": null}
        ]}),
    );
    assert!(page.contains("<li>error <code>I001</code> with no location: broken</li>"));
}

#[test]
fn a_partial_report_says_so_and_keeps_its_claims() {
    let entry = fixture("fixtures/circular-evidence/MutualClaims.hn");
    let (code, report, _) = hermeneia(&["check", &entry]);
    assert_eq!(code, EXIT_SYNTAX);
    let page = view(&alone("partial", report));
    assert!(field(&page, "Status").contains("This report is partial."));
    assert!(page.contains(
        "<li>Rejected: <code>MutualClaims.Baker</code> → <code>MutualClaims.Miller</code>"
    ));
    let (row, item) = select(&page, "MutualClaims.Guard");
    assert!(row.contains("verified"));
    assert!(field(item, "Diagnostics").contains("rejected_evidence"));
}

#[test]
fn files_that_are_not_reports_are_refused_by_name() {
    let missing = refused("no-such-report.json");
    assert!(missing.starts_with("cannot read no-such-report.json: "));
    assert!(refused(&alone("not-text", b"\xff\xfe")).contains("UTF-8"));
    for (name, text) in [("empty", ""), ("cut", "{\"status\": \"compiled\",")] {
        assert!(refused(&alone(name, text)).contains("not valid JSON"));
    }
    for (name, text, found) in [
        ("list", "[1]", "it has no `status`"),
        ("package", "{\"name\": \"left-pad\"}", "it has no `status`"),
        (
            "source-check",
            "{\"status\": \"passed\", \"atoms\": []}",
            "its status is `passed`",
        ),
        (
            "source-check-error",
            "{\"status\": \"syntax_error\", \"diagnostics\": []}",
            "its status is `syntax_error`",
        ),
        (
            "later-scope",
            "{\"status\": \"compiled\", \"scope\": \"all_pairs\"}",
            "its scope `all_pairs`",
        ),
    ] {
        let message = refused(&alone(name, text));
        assert!(message.contains(found), "{message}");
        assert!(message.contains("saved by `compile` or `check`"));
    }
    let comparison = fixture("fixtures/reading-comparison/expected.comparison.json");
    assert!(refused(&comparison).contains("its status is `compared`"));

    let incomplete = json!({"status": "compiled", "scope": "adjacent_forward", "atoms": []});
    let message = refused(&alone("incomplete", incomplete.to_string()));
    assert!(message.contains("missing field `hermeneutic`"), "{message}");
}

#[test]
fn text_from_a_report_stays_text() {
    const HOSTILE: &str = "\"'></code></title><script>alert(1)</script>&lt;\u{1b}[2J\u{202e}";
    const SHOWN: &str = "&quot;&#39;&gt;&lt;/code&gt;&lt;/title&gt;&lt;script&gt;alert(1)\
                         &lt;/script&gt;&amp;lt;\\u{1b}[2J\\u{202e}";
    /// Puts [`HOSTILE`] in place of every string, except those that say what the report is.
    fn poison(value: &mut Value) {
        match value {
            Value::String(text) => HOSTILE.clone_into(text),
            Value::Array(values) => values.iter_mut().for_each(poison),
            Value::Object(fields) => {
                for (key, value) in fields {
                    if key != "status" && key != "scope" {
                        poison(value);
                    }
                }
            }
            _ => {}
        }
    }

    let (_, partial, _) = hermeneia(&[
        "check",
        &fixture("fixtures/circular-evidence/MutualClaims.hn"),
    ]);
    let read = |path: &str| fs::read_to_string(fixture(path)).unwrap();
    for (name, text) in [
        (
            "hostile-narration",
            read("fixtures/opaque/expected.report.json"),
        ),
        (
            "hostile-warnings",
            read("fixtures/translations/encheiridion/report.json"),
        ),
        (
            "hostile-check",
            read(&format!("{GLANCE}/expected.WithProposal.check.json")),
        ),
        ("hostile-partial", partial),
    ] {
        let mut report: Value = serde_json::from_str(&text).unwrap();
        poison(&mut report);
        let page = view_value(name, &report);
        assert!(page.contains(SHOWN), "{name}");
        assert!(!page.contains(['\u{1b}', '\u{202e}']), "{name}");
        assert_eq!(page.matches("</title>").count(), 1, "{name}");
    }

    // The message about a refused file goes to a terminal.
    let message = refused(&alone(
        "hostile-status",
        json!({"status": HOSTILE}).to_string(),
    ));
    assert!(!message.contains(['\u{1b}', '\u{202e}']), "{message}");
}

#[test]
fn the_page_goes_to_a_file_but_never_over_the_report() {
    let text = fs::read_to_string(fixture(&format!("{GLANCE}/report.json"))).unwrap();
    let report = alone("output", &text);
    let page = report.replace("report.json", "page.html");
    let (code, out, err) = hermeneia(&["view", &report, "-o", &page]);
    assert_eq!((code, out.as_str(), err.as_str()), (EXIT_OK, "", ""));
    assert_eq!(fs::read_to_string(&page).unwrap(), view(&report));

    let same = report.replace("report.json", "./report.json");
    let (code, _, err) = hermeneia(&["view", &report, "-o", &same]);
    assert_eq!(code, EXIT_USAGE);
    assert!(err.contains("would overwrite the report"), "{err}");
    assert_eq!(fs::read_to_string(&report).unwrap(), text);
}

#[test]
fn arguments_are_checked() {
    for (args, expected) in [
        (&["view"][..], "REPORT.json is required"),
        (&["view", "a", "b"], "REPORT.json given more than once"),
        (&["view", "a", "--json"], "unrecognized argument: --json"),
        (&["view", "a", "-o"], "-o needs a value"),
    ] {
        let (code, _, err) = hermeneia(args);
        assert_eq!(code, EXIT_USAGE);
        assert!(err.contains(expected), "{err}");
    }
}
