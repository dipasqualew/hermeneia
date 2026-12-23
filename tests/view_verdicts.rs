//! Compares two saved reports from `verify` on one page with `hermeneia view` (E11-08).

mod lean_cache;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;

use serde_json::Value;

const FIXTURES: &str = "fixtures/aristotle";
const CLAIM: &str = "Aristotle.Conversion.some_A_is_B";

/// The second claim relies on the first. Nothing relies on `idle`.
const ORACLE: &str = r#"typed module Delphi
type Person
subject socrates: Person
primitive Wise(x: Person)
  note "Knows what is worth knowing."
primitive Man(x: Person)
hermeneutic classical
enable andIntro
assume oracle
commitment oracle: Wise(socrates)
commitment friend: Wise(socrates)
commitment idle: Man(socrates)
claim wise: Wise(socrates)
derivation told of wise
  adds oracle
  step said: Wise(socrates) by ground oracle
claim twice: Wise(socrates) and Wise(socrates)
  from wise
derivation joined of twice
  step first: Wise(socrates) by ground wise
  step both: Wise(socrates) and Wise(socrates) by andIntro first, first
"#;

fn folder(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("view-verdicts")
        .join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The report on a program. `path` replaces the search path.
fn verified(test: &str, name: &str, program: &str, path: Option<&str>) -> Value {
    let entry = folder(&format!("{test}-program")).join(format!("{name}.hn"));
    fs::write(&entry, program).unwrap();
    let mut command = lean_cache::hermeneia();
    command.arg("verify").arg(&entry).args(["-I", FIXTURES]);
    if let Some(path) = path {
        command.env("PATH", path).env("HERMENEIA_NO_CACHE", "1");
    }
    serde_json::from_slice(&command.output().unwrap().stdout).unwrap()
}

/// Runs `view` on two reports, without any other program in reach.
fn open(test: &str, reports: [&Value; 2]) -> (i32, String, String) {
    let dir = folder(test);
    let paths = ["before.json", "after.json"].map(|name| dir.join(name));
    for (path, report) in paths.iter().zip(reports) {
        fs::write(path, report.to_string()).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .arg("view")
        .args(&paths)
        .env("PATH", "")
        .output()
        .unwrap();
    for (path, report) in paths.iter().zip(reports) {
        assert_eq!(fs::read_to_string(path).unwrap(), report.to_string());
    }
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// The page, after checking what holds for every page.
fn view(test: &str, reports: [&Value; 2]) -> String {
    let (code, page, err) = open(test, reports);
    assert_eq!((code, err.as_str()), (0, ""), "{test}");
    assert!(page.contains("default-src 'none'"));
    for active in ["<script", "<img", "<link", "<iframe", "src=", "url("] {
        assert!(!page.contains(active), "{test}: {active}");
    }
    let ids = page.split(" id=\"").skip(1);
    let mut ids: Vec<_> = ids.map(|id| id.split('"').next().unwrap()).collect();
    ids.sort_unstable();
    assert!(ids.windows(2).all(|two| two[0] != two[1]), "{test}");
    for link in page.split("href=\"").skip(1) {
        let target = link.split('"').next().unwrap();
        let id = target.strip_prefix('#').expect("links stay in the page");
        assert!(ids.binary_search(&id).is_ok(), "{test}: {target}");
    }
    page
}

fn fixture(name: &str) -> String {
    fs::read_to_string(format!("{FIXTURES}/{name}.hn")).unwrap()
}

/// The reports on the conversion without and with the commitment that some B exists.
static CONVERSIONS: LazyLock<[Value; 2]> = LazyLock::new(|| {
    ["WithoutExistence", "WithExistence"].map(|name| verified(name, name, &fixture(name), None))
});

/// The report on [`ORACLE`].
static DELPHI: LazyLock<Value> = LazyLock::new(|| verified("oracle", "Delphi", ORACLE, None));

fn replaced(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

/// The same program, whose first claim another commitment supports. It also assumes `idle`.
fn on_the_word_of_a_friend() -> String {
    let program = replaced(ORACLE, "assume oracle", "assume friend\nassume idle");
    let program = replaced(&program, "adds oracle", "adds friend");
    replaced(&program, "by ground oracle", "by ground friend")
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = text
        .split_once(start)
        .unwrap_or_else(|| panic!("no {start}"));
    rest.split_once(end).unwrap().0
}

fn field<'a>(part: &'a str, name: &str) -> &'a str {
    between(part, &format!("<dt>{name}</dt>\n<dd>"), "</dd>")
}

fn words(html: &str) -> String {
    let parts = html.split('<');
    let text = parts.map(|part| part.split_once('>').map_or(part, |(_, text)| text));
    text.collect::<String>()
}

/// What the list says of a claim, and its comparison.
fn compared<'a>(page: &'a str, claim: &str) -> (String, &'a str) {
    let rows = between(page, "<h2>Claims in both reports</h2>", "</ol>");
    let row = rows.lines().find(|row| row.contains(&format!(">{claim}<")));
    let part = between(
        page,
        &format!("<h3>Comparison of {claim}</h3>"),
        "</section>",
    );
    let row = words(row.unwrap());
    (row.strip_prefix(claim).unwrap().trim().to_owned(), part)
}

/// The box of a ground.
fn ground<'a>(part: &'a str, name: &str) -> &'a str {
    let grounds = between(part, "<h4>Grounds</h4>", "<h4>Evidence</h4>");
    between(grounds, &format!("\n<code>{name}</code> ("), "</div>")
}

/// Follows the first link in `part` with this text.
fn go<'a>(page: &'a str, part: &str, text: &str) -> &'a str {
    let (before, _) = part
        .split_once(&format!("\"><code>{text}</code></a>"))
        .unwrap_or_else(|| panic!("no link to {text}"));
    let id = before.rsplit("href=\"#").next().unwrap();
    let (_, rest) = page.split_once(&format!(" id=\"{id}\">")).unwrap();
    let end = if id.contains("step-") {
        "</li>"
    } else {
        "</section>"
    };
    rest.split_once(end).unwrap().0
}

const YES: &str = "Yes. The calculus, the formula, the quoted words";

#[test]
fn existence_is_added_to_a_fixed_question_and_premise() {
    let [without, with] = &*CONVERSIONS;
    let page = view("pair", [without, with]);
    assert!(!page.contains("No differences."));
    let added = words(field(&page, "Grounds assumed only after"));
    assert!(added.contains("some_B_exists (commitment, added by the editor)"));
    assert!(added.contains(&format!("Accepted evidence relies on it for {CLAIM}.")));
    for none in [
        "Grounds assumed only before",
        "Rules enabled only before",
        "Rules enabled only after",
    ] {
        assert_eq!(field(&page, none), "None", "{none}");
    }

    let (row, part) = compared(&page, CLAIM);
    assert_eq!(row, "unwarranted_in_scope → verified");
    assert!(field(part, "The same question?").starts_with(YES));
    assert!(words(part).contains("if every B is A then some A is B"));
    assert_eq!(
        field(part, "Changes in what was supplied"),
        "the assumed grounds, the evidence offered. Several changed, so no difference can be put \
         down to one of them."
    );

    let premise = ground(part, "Aristotle.Conversion.every_B_is_A");
    assert_eq!(
        field(premise, "Compared"),
        "The same formula, words and note in both reports. Assumed in both."
    );
    assert!(words(field(premise, "Before")).contains("true in the countermodel nothing_is_B"));
    assert!(words(field(premise, "After")).contains("used in by_witness: cited by step every_one"));
    let existence = ground(part, "Aristotle.Commitments.some_B_exists");
    assert!(field(existence, "Compared").ends_with("Assumed only after."));
    assert!(
        words(field(existence, "Before"))
            .ends_with("not assumed by the entry module; no accepted evidence uses it.")
    );
    let used = field(existence, "After");
    assert!(words(used).contains("cited by step exists, consumed by step converts"));
    assert!(go(&page, used, "exists").contains("by the editor"));

    // The witness on one side, and the empty class on the other.
    let (_, evidence) = part.split_once("<h4>Evidence</h4>").unwrap();
    let after = field(evidence, "After");
    assert!(words(after).contains("Witnesses: b: Thing"));
    let witness = words(go(&page, after, "converts"));
    assert!(witness.contains("exists as the existential") && witness.contains("for b"));
    let before = field(evidence, "Before");
    assert!(words(before).contains("Things: a: Thing"));
    let model = go(&page, before, "nothing_is_B");
    assert!(words(model).contains("B(a) is false"));

    // The same claim on either side, and back to the comparison.
    let verdicts = between(part, "<h4>Verdicts</h4>", "<h4>");
    let before = go(&page, field(verdicts, "Before"), "some_A_is_B");
    assert!(before.starts_with(&format!("\n<h3>Before · Claim {CLAIM}</h3>")));
    let after = go(&page, before, "some_A_is_B");
    assert!(after.starts_with(&format!("\n<h3>After · Claim {CLAIM}</h3>")));
    assert_eq!(go(&page, after, "some_A_is_B"), before);
    assert!(go(&page, after, CLAIM).ends_with(&part[part.len() - 40..]));
}

#[test]
fn one_verdict_can_have_other_support() {
    let oracle = &*DELPHI;
    let friend = verified("friend", "Delphi", &on_the_word_of_a_friend(), None);
    let page = view("support", [oracle, &friend]);
    assert!(!page.contains("No differences."));
    let (row, wise) = compared(&page, "Delphi.wise");
    assert_eq!(row, "verified in both, on changed support");
    let changes = words(field(wise, "Changes in support"));
    assert!(changes.contains("The grounds that it uses, only before: oracle; only after: friend"));
    assert!(changes.contains("The derivation itself: told before, told after"));

    // The other claim has the same steps and rests on other grounds.
    let (row, twice) = compared(&page, "Delphi.twice");
    assert_eq!(row, "verified in both, on changed support");
    let changes = words(field(twice, "Changes in support"));
    assert_eq!(
        changes.trim(),
        "What it rests on in the end, only before: oracle; only after: friend"
    );
    assert_eq!(
        words(field(twice, "Earlier claims that differ")),
        "Delphi.wise"
    );
    assert!(words(twice).contains("behind the claim through an earlier claim"));

    // A selection that nothing uses is not credited.
    let added = words(field(&page, "Grounds assumed only after"));
    let idle = added.lines().find(|line| line.starts_with("idle")).unwrap();
    assert!(idle.ends_with("No accepted evidence relies on it, so it supports nothing here."));
    let idle = words(field(ground(wise, "Delphi.idle"), "After"));
    assert_eq!(idle, "idle: assumed; no accepted evidence uses it.");
}

/// The selection differs, so the page cannot say that nothing does.
#[test]
fn an_unused_selection_leaves_the_support_alone() {
    let plain = &*DELPHI;
    let more = replaced(ORACLE, "assume oracle", "assume oracle\nassume idle");
    let more = replaced(
        &more,
        "enable andIntro",
        "enable andIntro\nenable impliesElim",
    );
    let more = verified("more", "Delphi", &more, None);
    let page = view("unused", [plain, &more]);
    assert!(!page.contains("No differences."));
    for title in ["Rules enabled only after", "Grounds assumed only after"] {
        let effect = words(field(&page, title));
        assert!(effect.contains("No accepted evidence relies on it"));
    }
    for claim in ["Delphi.wise", "Delphi.twice"] {
        let (row, part) = compared(&page, claim);
        assert_eq!(row, "verified in both, on the same support");
        assert_eq!(field(part, "Changes in support"), "None");
        assert!(
            field(part, "Changes in what was supplied")
                .starts_with("the enabled rules, the assumed grounds. Several changed")
        );
    }
}

#[test]
fn identical_reports_show_no_differences() {
    let oracle = &*DELPHI;
    let [without, _] = &*CONVERSIONS;
    for report in [oracle, without] {
        let page = view("identical", [report, report]);
        assert_eq!(page.matches("<p>No differences. ").count(), 1);
        assert!(page.contains("in both, on the same support</li>"));
        assert!(!page.contains("changed support"));
    }

    // Without evidence there is still a verdict on what was offered, but no support.
    let text = fixture("WithoutExistence");
    let program = &text[..text.find("countermodel").unwrap()];
    let open = verified("no-evidence", "WithoutExistence", program, None);
    let page = view("identical-open", [&open, &open]);
    let (row, _) = compared(&page, CLAIM);
    assert_eq!(row, "unresolved in both, after the same attempts");
    let page = view("one-open", [&open, without]);
    let (row, _) = compared(&page, CLAIM);
    assert_eq!(row, "unresolved → unwarranted_in_scope");
}

#[test]
fn a_changed_question_is_not_compared_as_one() {
    let same = &*DELPHI;
    let target = ORACLE
        .replace("claim wise: Wise", "claim wise: Man")
        .replace(
            "adds oracle\n  step said: Wise",
            "adds idle\n  step said: Man",
        )
        .replace("by ground oracle", "by ground idle")
        .replace("assume oracle", "assume idle")
        .replace(
            "Wise(socrates) and Wise(socrates)",
            "Man(socrates) and Man(socrates)",
        )
        .replace("step first: Wise", "step first: Man");
    let target = verified("target", "Delphi", &target, None);
    let meaning = replaced(ORACLE, "Knows what is worth knowing.", "Has seen Delphi.");
    let meaning = verified("meaning", "Delphi", &meaning, None);
    let mut calculus = same.clone();
    calculus["hermeneutic"] = "intuitionistic".into();
    for (test, other, reason) in [
        ("target", &target, "The formula is written differently"),
        ("meaning", &meaning, "What Delphi.Wise stands for: its note"),
        (
            "calculus",
            &calculus,
            "The calculus: classical before, intuitionistic after",
        ),
    ] {
        assert_eq!(other["moves"][0]["outcome"], "verified", "{test}");
        let page = view(&format!("question-{test}"), [same, other]);
        assert!(!page.contains("No differences."), "{test}");
        for claim in ["Delphi.wise", "Delphi.twice"] {
            let (row, part) = compared(&page, claim);
            assert_eq!(
                row,
                "not the same question, so the outcomes do not compare: verified in both"
            );
            assert!(!part.contains(YES));
            assert!(
                words(field(part, "What differs in the question")).contains(reason),
                "{test}"
            );
        }
    }

    // The quoted words, and the edition that they come from.
    let [without, with] = &*CONVERSIONS;
    let quoted = with.to_string().replace("some A is B", "no A is B");
    let edition = with.to_string().replace("A. J. Jenkinson", "Robin Smith");
    for (test, other, reason) in [
        ("quoted", quoted, "The quoted words. Before: "),
        ("edition", edition, "The edition Aristotle.Terms.Jenkinson"),
    ] {
        let other = serde_json::from_str(&other).unwrap();
        let page = view(test, [without, &other]);
        let (row, part) = compared(&page, CLAIM);
        assert!(row.starts_with("not the same question"), "{test}");
        let differs = between(part, "What differs in the question", "What it speaks of");
        assert!(words(differs).contains(reason), "{test}");
    }
}

/// Removes a declaration. The report still names it.
fn without_declaration(report: &Value, name: &str) -> Value {
    let mut report = report.clone();
    for module in report["modules"].as_array_mut().unwrap() {
        let declarations = module["declarations"].as_array_mut().unwrap();
        declarations.retain(|d| d["name"] != name);
    }
    report
}

#[test]
fn what_a_report_leaves_out_leaves_the_question_open() {
    let [without, with] = &*CONVERSIONS;
    for name in ["Aristotle.Terms.B", "Aristotle.Terms.Jenkinson"] {
        let less = without_declaration(with, name);
        assert_ne!(less, *with);
        let page = view("gaps", [without, &less]);
        let (row, part) = compared(&page, CLAIM);
        assert!(
            row.starts_with("the reports do not show whether this is the same question: "),
            "{row}"
        );
        assert!(words(field(part, "What is missing")).contains(name));
        assert!(!part.contains(YES));
        // Two reports with the same gap agree on nothing more.
        let page = view("same-gap", [&less, &less]);
        assert!(!page.contains("No differences."), "{name}");
    }
}

#[test]
fn a_ground_can_change_under_its_name() {
    let before = &*DELPHI;
    let program = replaced(
        ORACLE,
        "commitment oracle: Wise(socrates)",
        "commitment oracle: Wise(socrates) and Man(socrates)",
    );
    let program = replaced(
        &program,
        "  step said: Wise(socrates) by ground oracle",
        "  step all: Wise(socrates) and Man(socrates) by ground oracle\n  \
         step said: Wise(socrates) by andElimLeft all",
    );
    let program = replaced(
        &program,
        "enable andIntro",
        "enable andIntro\nenable andElimLeft",
    );
    let after = verified("reworded", "Delphi", &program, None);
    assert_eq!(after["moves"][0]["outcome"], "verified");
    let page = view("ground", [before, &after]);
    let (row, part) = compared(&page, "Delphi.wise");
    assert_eq!(row, "verified in both, on changed support");
    let changes = words(field(part, "Changes in support"));
    assert!(changes.contains("What a ground says, or how the report describes it: oracle"));
    let oracle = words(field(ground(part, "Delphi.oracle"), "Compared"));
    assert!(oracle.contains("The formula is written differently"));

    // The second claim has the same evidence and rests on the same name.
    let (row, part) = compared(&page, "Delphi.twice");
    assert_eq!(row, "verified in both, on changed support");
    assert!(field(part, "Earlier claims that differ").contains("Delphi.wise"));
}

#[test]
fn a_failed_attempt_is_no_verdict_and_no_cause() {
    let before = &*DELPHI;
    let broken = replaced(ORACLE, "by ground oracle", "by suppose");
    let after = verified("broken", "Delphi", &broken, None);
    let page = view("broken", [before, &after]);
    let (row, part) = compared(&page, "Delphi.wise");
    assert_eq!(row, "verified → rejected_step");
    let (_, evidence) = part.split_once("<h4>Evidence</h4>").unwrap();
    let evidence = words(field(evidence, "After"));
    assert!(evidence.contains("This settles nothing by itself.") && evidence.contains("Problem"));
    let (row, part) = compared(&page, "Delphi.twice");
    assert_eq!(row, "verified → unresolved");
    assert!(words(part).contains("Open claims: wise"));
    assert!(!page.contains("hermeneutical leap"));
}

#[test]
fn a_failure_of_lean_is_never_agreement() {
    let judged = &*DELPHI;
    let failed = verified("failed", "Delphi", ORACLE, Some("/nowhere"));
    assert_eq!(failed["status"], "backend_error");
    for (test, reports, start) in [
        (
            "failed-after",
            [judged, &failed],
            "no verdict in the report after, so there is nothing to compare: verified → not_judged",
        ),
        (
            "failed-before",
            [&failed, judged],
            "no verdict in the report before, so there is nothing to compare: not_judged → \
             verified",
        ),
        (
            "failed-both",
            [&failed, &failed],
            "no verdict in either report, so there is nothing to compare: not_judged in both",
        ),
    ] {
        let page = view(test, reports);
        assert!(!page.contains("No differences."), "{test}");
        assert!(!page.contains("same support"), "{test}");
        let (row, _) = compared(&page, "Delphi.wise");
        assert_eq!(row, start);
        assert!(page.contains("Lean could not be run or failed"));
    }
}

#[test]
fn a_claim_that_one_report_lacks_is_listed_apart() {
    let both = &*DELPHI;
    let less = &ORACLE[..ORACLE.find("claim twice").unwrap()];
    let less = verified("less", "Delphi", less, None);
    let page = view("alone", [both, &less]);
    assert!(!page.contains("No differences."));
    let alone = words(between(
        &page,
        "<h2>Claims in one report only</h2>",
        "<section",
    ));
    assert!(alone.contains("Only before: twice verified"));
    assert!(!page.contains("Comparison of Delphi.twice"));
    assert!(page.contains("The other report does not have this claim."));
}

#[test]
fn reports_with_nothing_to_compare_have_no_page() {
    let lean = &*DELPHI;
    let [aristotle, _] = &*CONVERSIONS;
    let broken = verified(
        "refused-broken",
        "Delphi",
        "typed module Delphi\nnonsense\n",
        None,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(["check", "fixtures/reading-comparison/WellOnly.hn"])
        .args(["-I", "library"])
        .output()
        .unwrap();
    let check: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(check["status"], "compiled");
    for (other, reason) in [
        (&check, "only one of them is from `verify`"),
        (aristotle, "they have no claim in common"),
        (&broken, "its run stopped with `syntax_error`"),
        (&Value::Null, "it is not a report"),
    ] {
        for reports in [[lean, other], [other, lean]] {
            let (code, page, err) = open("refused", reports);
            assert_eq!((code, page.as_str()), (2, ""), "{reason}");
            assert!(err.contains(reason), "{err}");
        }
    }
}

#[test]
fn text_in_compared_reports_stays_text() {
    let hostile = "</text></svg><script>alert(1)</script>\\u001b\\u202e";
    let reports = CONVERSIONS.each_ref().map(|report| {
        let mut text = report.to_string();
        for word in ["every_B_is_A", "Nothing in the passage", "Prior", "b_is_A"] {
            text = text.replace(word, hostile);
        }
        serde_json::from_str::<Value>(&text).unwrap()
    });
    let page = view("hostile", [&reports[0], &reports[1]]);
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;\\u{1b}\\u{202e}"));
    assert!(!page.contains(['\u{1b}', '\u{202e}']));
}
