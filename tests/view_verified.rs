//! Opens reports from `verify` as a page with `hermeneia view` (E11-07).

mod lean_cache;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

const FIXTURES: &str = "fixtures/aristotle";
const CLAIM: &str = "Aristotle.Conversion.some_A_is_B";

/// Two claims and a definition. The second claim relies on the first.
const CHAIN: &str = r#"typed module Chain
edition Text
  work "A test"
type Person
type City
subject socrates: Person
primitive Man(x: Person)
primitive Mortal(x: Person)
primitive LivesIn(x: Person, c: City)
define Resident(y: Person) := some c: City, LivesIn(y, c)
hermeneutic classical
enable everyElim
enable impliesElim
enable andIntro
assume men
assume man
premise men: every x: Person, Man(x) implies Mortal(x)
  source "men" at 0..3 in Text "1"
premise man: Man(socrates)
  source "man" at 0..3 in Text "1"
premise resident: Resident(socrates)
  source "lives" at 0..5 in Text "1"
claim dies: Mortal(socrates)
  from men, man
derivation dying of dies
  step all: every x: Person, Man(x) implies Mortal(x) by ground men
  step if: Man(socrates) implies Mortal(socrates) by everyElim all with socrates
  step is: Man(socrates) by ground man
  step dead: Mortal(socrates) by impliesElim if, is
claim twice: Mortal(socrates) and Mortal(socrates)
  from dies
derivation joined of twice
  step dead: Mortal(socrates) by ground dies
  step both: Mortal(socrates) and Mortal(socrates) by andIntro dead, dead
claim neighbours_die: every x: Person, Resident(x) implies Mortal(x)
  from dies, resident
countermodel another of neighbours_die
  thing s: Person
  thing t: Person
  thing a: City
  denotes socrates, s
  fact Mortal(s)
  fact LivesIn(t, a)
"#;

fn folder(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("view-verified")
        .join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Verifies a program and returns its report with the page. `path` replaces the search path.
fn verified(test: &str, name: &str, program: &str, path: Option<&str>) -> (Value, String) {
    let dir = folder(test);
    let entry = dir.join(format!("{name}.hn"));
    fs::write(&entry, program).unwrap();
    let mut command = lean_cache::hermeneia();
    command.arg("verify").arg(&entry).args(["-I", FIXTURES]);
    if let Some(path) = path {
        command.env("PATH", path);
    }
    let report = String::from_utf8(command.output().unwrap().stdout).unwrap();
    (serde_json::from_str(&report).unwrap(), view(test, &report))
}

/// The page for a report that is alone in its folder, after checking what holds for every page.
fn view(test: &str, report: &str) -> String {
    let (code, page, err) = open(test, report);
    assert_eq!((code, err.as_str()), (0, ""), "{test}");
    assert!(page.contains("default-src 'none'"));
    for active in ["<script", "<img", "<link", "<iframe", "src=", "url("] {
        assert!(!page.contains(active), "{test}: {active}");
    }
    for link in page.split("href=\"").skip(1) {
        let target = link.split('"').next().unwrap();
        let id = target.strip_prefix('#').expect("links stay in the page");
        assert_eq!(page.matches(&format!("id=\"{id}\"")).count(), 1, "{target}");
    }
    page
}

/// Runs `view` without any other program in reach.
fn open(test: &str, report: &str) -> (i32, String, String) {
    let dir = folder(&format!("{test}-page"));
    let path = dir.join("report.json");
    fs::write(&path, report).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .arg("view")
        .arg(&path)
        .env("PATH", "")
        .output()
        .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), report);
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

fn fixture(name: &str) -> String {
    fs::read_to_string(format!("{FIXTURES}/{name}.hn")).unwrap()
}

fn replaced(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = text
        .split_once(start)
        .unwrap_or_else(|| panic!("no {start}"));
    rest.split_once(end).unwrap().0
}

fn claim<'a>(page: &'a str, name: &str) -> &'a str {
    between(page, &format!("<h3>Claim {name}</h3>"), "</section>")
}

/// `html` without its tags.
fn words(html: &str) -> String {
    let parts = html.split('<');
    let text = parts.map(|part| part.split_once('>').map_or(part, |(_, text)| text));
    text.collect::<String>()
}

/// The words of the only step with this ID in the list.
fn step(part: &str, id: &str) -> String {
    let mut rows = part.lines().skip_while(|line| {
        !(line.starts_with("<li id=\"step-") && line.contains(&format!("<code>{id}</code>:")))
    });
    let row: Vec<_> = rows.by_ref().take(3).collect();
    words(&row.join(" "))
}

/// Checks that everything the report says in words is on the page.
fn has_every_fact(report: &Value, page: &str) {
    fn check(key: &str, value: &Value, page: &str) {
        match value {
            // Shown in other words: `premise of the text`, `A supposition`.
            Value::String(_) if ["role", "standing", "by"].contains(&key) => {}
            Value::String(text) => {
                let shown = |text: &str| page.contains(&text.replace('\'', "&#39;"));
                let short = text.rsplit('.').next().unwrap();
                // A fact has full names in the map of the Lean file.
                let is_fact = key == "id" && text.contains('(');
                assert!(shown(text) || shown(short) || is_fact, "{key}: {text}");
            }
            Value::Array(values) => values.iter().for_each(|v| check(key, v, page)),
            Value::Object(fields) => fields.iter().for_each(|(k, v)| check(k, v, page)),
            _ => {}
        }
    }
    check("", report, page);
}

#[test]
fn existence_can_be_followed_to_the_verified_claim() {
    let (report, page) = verified("with", "WithExistence", &fixture("WithExistence"), None);
    has_every_fact(&report, &page);
    let about = words(page.split_once("<h2>Claims").unwrap().0);
    for fact in [
        "leanprover/lean4:",
        "classical",
        "someElim",
        "some_B_exists, every_B_is_A",
    ] {
        assert!(about.contains(fact), "{fact}");
    }
    let part = claim(&page, CLAIM);
    let text = words(part);
    assert!(text.contains("if every B is A then some A is B"));
    assert!(text.contains("some_B_exists (commitment, added by the editor."));
    assert!(text.contains("Cited by step exists, consumed by step converts."));
    assert!(!page.contains("leap"));

    // The graph, and the same in words.
    let graph = between(part, "<svg", "</svg>");
    for class in ["premise", "commitment", "supposition", "target"] {
        let nodes = graph.matches(&format!("class=\"node {class}\"")).count();
        assert_eq!(nodes, 1, "{class}");
    }
    assert_eq!(graph.matches("class=\"node").count(), 2 + 8 + 1);
    // Two grounds, nine citations of steps, and the claim.
    assert_eq!(graph.matches("class=\"edge").count(), 12);
    assert_eq!(graph.matches("class=\"edge drops\"").count(), 1);
    assert!(
        step(part, "exists").contains("Repeats some_B_exists (commitment, added by the editor)")
    );
    let last = step(part, "converts");
    assert!(last.contains("exists as the existential, b_is_B as the supposition"));
    assert!(last.contains("At WithExistence line 27, column 3, line 29 of the Lean file"));

    // The link to the Lean file leads to the row for that line, which leads back.
    let link = between(part, "<a href=\"#lean-1-11\">", "</a>");
    assert_eq!(link, "line 29 of the Lean file");
    let row = between(part, "<tr id=\"lean-1-11\">", "</tr>");
    assert!(row.starts_with("<td>29</td>") && row.contains("href=\"#step-1-8\""));
}

#[test]
fn without_existence_one_thing_shows_the_leap() {
    let name = "WithoutExistence";
    let (report, page) = verified("without", name, &fixture(name), None);
    has_every_fact(&report, &page);
    let part = claim(&page, CLAIM);
    assert!(part.contains("<code>unwarranted_in_scope</code>. A hermeneutical leap"));
    assert_eq!(part.matches("<div class=\"ground ").count(), 1);
    assert!(part.contains("<div class=\"ground premise\">"));
    assert_eq!(part.matches("<div class=\"thing\">").count(), 1);
    let thing = words(between(part, "<div class=\"thing\">", "</div>"));
    assert!(thing.contains("A(a) is true") && thing.contains("B(a) is false"));
    let truths = words(between(part, "<table>", "</table>"));
    assert!(truths.contains("Ground every_B_is_Aevery x: Thing, B(x) implies A(x)true"));
    assert!(truths.contains("Claim some_A_is_Bsome x: Thing, A(x) and B(x)false"));
}

#[test]
fn a_rejected_step_is_marked_with_what_was_expected() {
    let program = replaced(
        &fixture("WithExistence"),
        "impliesElim if_b, b_is_B",
        "impliesElim if_b, exists",
    );
    let (report, page) = verified("rejected", "WithExistence", &program, None);
    has_every_fact(&report, &page);
    assert!(!page.contains("leap"));
    let part = claim(&page, CLAIM);
    assert!(part.contains("<code>rejected_step</code>"));
    let problem = words(between(part, "<p class=\"problem\">", "</p>"));
    assert!(problem.starts_with("Problem in step b_is_A mismatch at WithExistence line 24"));
    assert!(problem.contains("Expected: B(b)"));
    assert!(problem.contains("Found: some _1: Thing, B(_1)"));
    let graph = between(part, "<svg", "</svg>");
    assert_eq!(graph.matches("class=\"node problem\"").count(), 1);
    assert!(graph.contains("claim, not reached"));
    assert!(step(part, "b_is_A").contains("This step has the problem"));
}

#[test]
fn a_ground_outside_the_scope_is_said_to_be_missing() {
    let program = replaced(&fixture("WithExistence"), "assume some_B_exists\n", "");
    let (_, page) = verified("missing", "WithExistence", &program, None);
    let part = claim(&page, CLAIM);
    assert!(words(part).contains("Cited, but not assumed by the entry module: some_B_exists"));
    assert!(step(part, "exists").contains("which is not in the scope"));
    assert!(!page.contains("leap"));
}

#[test]
fn a_rejected_countermodel_shows_nothing() {
    let name = "WithoutExistence";
    let program = replaced(&fixture(name), "fact A(a)", "fact B(a)");
    let (report, page) = verified("not-a-model", name, &program, None);
    has_every_fact(&report, &page);
    let part = claim(&page, CLAIM);
    assert!(part.contains("<code>unresolved</code>"));
    assert!(words(part).contains("every_B_is_A is false in this model"));
    assert!(part.contains("It was not accepted, so it shows nothing about the claim."));
    assert!(!part.contains("In this model</th>"));
    assert!(!page.contains("leap"));
}

#[test]
fn a_claim_without_evidence_is_unresolved() {
    let text = fixture("WithoutExistence");
    let program = &text[..text.find("countermodel").unwrap()];
    let (_, page) = verified("no-evidence", "WithoutExistence", program, None);
    let part = claim(&page, CLAIM);
    assert!(part.contains("<code>unresolved</code>"));
    assert!(part.contains("<p>None is offered.</p>"));
    assert!(!page.contains("leap"));
}

#[test]
fn claims_that_build_on_each_other_are_linked() {
    let (report, page) = verified("chain", "Chain", CHAIN, None);
    has_every_fact(&report, &page);
    let part = claim(&page, "Chain.twice");
    assert!(part.contains("<code>verified</code>"));
    let graph = between(part, "<svg", "</svg>");
    assert!(graph.contains("<a href=\"#claim-1\"><g class=\"node earlier\">"));

    // A relation is shown with each thing in it, and a ground can be cited but not assumed.
    let part = claim(&page, "Chain.neighbours_die");
    assert!(words(part).contains("resident (not assumed by the entry module)"));
    let things: Vec<_> = part
        .split("<div class=\"thing\">")
        .skip(1)
        .map(words)
        .collect();
    assert!(things[0].contains("It is socrates") && things[0].contains("Mortal(s) is true"));
    assert!(things[1].contains("LivesIn(t, a) is true"));
    assert!(things[1].contains("Mortal(t) is false"));
    assert!(things[2].contains("LivesIn(t, a) is true"));

    let broken = replaced(CHAIN, "impliesElim if, is", "impliesElim is, if");
    let (report, page) = verified("waiting", "Chain", &broken, None);
    has_every_fact(&report, &page);
    let part = claim(&page, "Chain.twice");
    assert!(part.contains("<code>unresolved</code>") && !part.contains("leap"));
    assert!(part.contains("<dt>Open claims</dt>\n<dd><a href=\"#claim-1\">"));
    assert!(part.contains("claim, not checked"));

    // The rejected and the waiting attempt are not in the totals, and one rule is not used at all.
    for (rule, other) in [("everyElim", 1), ("impliesElim", 1), ("andIntro", 1)] {
        let section = between(
            &page,
            &format!("<h3>Rule <code>{rule}</code></h3>"),
            "</section>",
        );
        assert!(section.contains("accepted derivations: 0</p>"), "{rule}");
        assert!(
            section.contains(&format!("not in the total: {other}</p>")),
            "{rule}"
        );
    }
    let unused = replaced(CHAIN, "enable andIntro", "enable andIntro\nenable notIntro");
    let (_, page) = verified("unused", "Chain", &unused, None);
    let section = between(&page, "<h3>Rule <code>notIntro</code></h3>", "</section>");
    assert!(
        section.contains("accepted derivations: 0</p>") && !section.contains("not in the total")
    );
}

#[test]
fn a_failure_of_lean_is_no_verdict() {
    for name in ["WithExistence", "WithoutExistence"] {
        let test = format!("no-lean-{name}");
        let (report, page) = verified(&test, name, &fixture(name), Some("/nowhere"));
        assert_eq!(report["status"], "backend_error");
        has_every_fact(&report, &page);
        let part = claim(&page, CLAIM);
        assert!(part.contains("<code>not_judged</code>. No verdict"));
        assert!(page.contains("<dt>Failure of Lean</dt>"));
        for verdict in ["leap", "claim, reached", "In this model</th>"] {
            assert!(!page.contains(verdict), "{verdict}");
        }
    }
}

#[test]
fn text_from_a_report_stays_text() {
    let (report, _) = verified("hostile", "WithExistence", &fixture("WithExistence"), None);
    let hostile = "</text></svg><script>alert(1)</script>\\u001b\\u202e";
    let mut text = report.to_string();
    for word in [
        "some_B_exists",
        "b_is_A",
        "Nothing in the passage",
        "I.2 25a17",
        "Prior",
    ] {
        text = text.replace(word, hostile);
    }
    let page = view("hostile", &text);
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;\\u{1b}\\u{202e}"));
    assert!(!page.contains(['\u{1b}', '\u{202e}']));
    assert_eq!(page.matches("</svg>").count(), 2);
}

#[test]
fn incomplete_reports_are_refused() {
    let name = "WithoutExistence";
    let (report, _) = verified("incomplete", name, &fixture(name), None);
    let mut undeclared = report.clone();
    undeclared["modules"] = Value::Array(vec![]);
    let mut unknown = report.clone();
    unknown["moves"][0]["outcome"] = "plausible".into();
    let mut twice = report.clone();
    let again = twice["moves"][0].clone();
    twice["moves"].as_array_mut().unwrap().push(again);
    for (report, message) in [
        (undeclared, "it does not say what"),
        (unknown, "unknown variant `plausible`"),
        (twice, "twice"),
    ] {
        let (code, page, err) = open("incomplete", &report.to_string());
        assert_eq!((code, page.as_str()), (2, ""));
        assert!(err.contains(message), "{err}");
    }
}

/// `verify --html` writes the page that `view` makes from the saved report, whatever happened.
#[test]
fn verify_writes_the_page_itself() {
    for (name, program, code, shown) in [
        (
            "WithExistence",
            fixture("WithExistence"),
            0,
            "claim, reached",
        ),
        (
            "Entry",
            "typed module Entry\nimport Missing\n".to_owned(),
            1,
            "missing_import",
        ),
        (
            "Entry",
            "typed module Entry\nnonsense\n".to_owned(),
            1,
            "syntax_error",
        ),
    ] {
        let dir = folder("html");
        let entry = dir.join(format!("{name}.hn"));
        fs::write(&entry, program).unwrap();
        let (json, html) = (dir.join("report.json"), dir.join("page.html"));
        fs::write(&html, "an earlier page").unwrap();
        let output = lean_cache::hermeneia()
            .arg("verify")
            .arg(&entry)
            .args(["-I", FIXTURES, "-o"])
            .arg(&json)
            .arg("--html")
            .arg(&html)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code));
        let page = fs::read_to_string(&html).unwrap();
        assert!(page.contains(shown), "{shown}");
        assert_eq!(page, view("html", &fs::read_to_string(&json).unwrap()));
    }
}
