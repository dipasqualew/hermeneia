//! The recorded walk through Ethics I, P1–P15, and the review of its distinctions, through the
//! built binary (E9-10).
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use serde_json::{Value, json};

const DEMO: &str = include_str!("../docs/demo/E9.md");
const ACCOUNTS: &str = include_str!("../docs/accounts.md");
const CITATIONS: &str = include_str!("../fixtures/ethics/source/citations.json");
const BINARY: &str = "target/debug/hermeneia";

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

/// Checks an entry module twice. Both runs must give the same report, with every step on the same
/// grounds.
fn check(path: &str) -> Value {
    let args = ["check", path, "-I", "library"];
    let first = run(&args);
    assert_eq!(first, run(&args), "{path}");
    parse(&first.1)
}

/// The report for an entry module that a table names.
fn entry(name: &str) -> Value {
    let paths = ["ethics", "circular-evidence"].map(|dir| format!("fixtures/{dir}/{name}.hn"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = paths.iter().find(|path| root.join(path).exists());
    check(path.unwrap_or_else(|| panic!("no entry module {name}")))
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn local(name: &Value) -> &str {
    name.as_str().unwrap().rsplit('.').next().unwrap()
}

fn outcome<'a>(report: &'a Value, claim: &str) -> &'a str {
    let mut claims = array(&report["claims"]).iter();
    let found = claims.find(|c| local(&c["claim"]) == claim);
    let found = found.unwrap_or_else(|| panic!("no claim {claim}"));
    found["outcome"].as_str().unwrap()
}

/// The tables of a page as rows of cells, headings first, without backticks around a whole cell.
fn tables(page: &str) -> Vec<Vec<Vec<&str>>> {
    let mut tables = Vec::new();
    let mut open = false;
    for line in page.lines() {
        let Some(row) = line.strip_prefix("| ").and_then(|l| l.strip_suffix(" |")) else {
            open = false;
            continue;
        };
        if !open {
            tables.push(Vec::new());
            open = true;
        }
        let cells: Vec<_> = row.split(" | ").map(|c| c.trim_matches('`')).collect();
        if cells.iter().any(|c| *c != "-") {
            tables.last_mut().unwrap().push(cells);
        }
    }
    tables
}

/// The section of the demo with this number.
fn section(number: u8) -> &'static str {
    let start = DEMO.find(&format!("\n## {number}. ")).unwrap() + 1;
    let rest = &DEMO[start..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

/// Requires `shown`, an excerpt, to agree with `actual`. An object may leave out fields. A list of
/// objects may leave out entries, and each is found by what identifies it. Any other list is whole.
fn agrees(shown: &Value, actual: &Value, at: &str) {
    match shown {
        Value::Object(fields) => {
            for (name, value) in fields {
                agrees(value, &actual[name], &format!("{at}.{name}"));
            }
        }
        Value::Array(items) if items.iter().any(Value::is_object) => {
            for item in items {
                let keys = ["claim", "id", "declaration", "code"];
                let key = keys.into_iter().find(|k| !item[*k].is_null()).unwrap();
                let mut found = array(actual).iter().filter(|a| a[key] == item[key]);
                let at = format!("{at}[{}]", item[key]);
                agrees(item, found.next().unwrap_or(&Value::Null), &at);
                assert!(found.next().is_none(), "{at} is ambiguous");
            }
        }
        _ => assert_eq!(shown, actual, "{at}"),
    }
}

/// Runs each command in the demo, in order. The page gives its exit code, everything on stderr
/// (`text`) and excerpts of its report (`json`).
#[test]
fn the_recorded_demo_matches_real_output() {
    // The page saves reports under `target/`. The test keeps its own copies.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("e9_demo");
    fs::create_dir_all(&dir).unwrap();
    let moved = |arg: &str| match arg.strip_prefix("target/") {
        Some(name) => dir.join(name).to_str().unwrap().to_owned(),
        None => arg.to_owned(),
    };

    let (mut commands, mut others) = (0, Vec::new());
    let (mut excerpts, mut messages) = (0, 0);
    for part in DEMO.split("```sh\n").skip(1) {
        let (command, rest) = part.split_once("\n```\n").unwrap();
        let Some(args) = command.strip_prefix(BINARY) else {
            others.push(command);
            continue;
        };
        let args: Vec<_> = args.split_whitespace().map(moved).collect();
        let args: Vec<_> = args.iter().map(String::as_str).collect();
        let (code, out, err) = run(&args);
        assert!(rest.contains(&format!("Exit code `{code}`")), "{command}");
        let report = match args.iter().position(|a| *a == "-o") {
            Some(at) => {
                assert_eq!(out, "", "{command}");
                fs::read_to_string(args[at + 1]).unwrap()
            }
            None => out,
        };
        let report = parse(&report);
        let mut shown = "";
        for block in rest.split("```").skip(1).step_by(2) {
            if let Some(text) = block.strip_prefix("text\n") {
                shown = text;
                messages += 1;
            } else if let Some(text) = block.strip_prefix("json\n") {
                // The excerpt under the second command is from the first report.
                let named = "In `target/e9-with.json`:";
                if rest.contains(named) {
                    let saved = fs::read_to_string(dir.join("e9-with.json")).unwrap();
                    agrees(&parse(text), &parse(&saved), command);
                } else {
                    agrees(&parse(text), &report, command);
                }
                excerpts += 1;
            }
        }
        assert_eq!(err, shown, "{command}");
        commands += 1;
    }
    assert_eq!((commands, excerpts, messages), (5, 4, 1));
    // This one is a test of its own.
    assert_eq!(others, ["cargo test --offline --test long_chain"]);
    assert!(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/long_chain.rs")
            .exists()
    );
}

/// In a table of claims, a column headed by an entry module gives the outcomes under it.
#[test]
fn every_outcome_in_the_demo_is_current() {
    let mut seen = BTreeSet::new();
    let mut cells = 0;
    for table in tables(DEMO) {
        assert_eq!(table[0][0], "Claim");
        for (column, name) in table[0].iter().enumerate().skip(1) {
            if ["Text", "Go on to", "Why"].contains(name) {
                continue;
            }
            let report = entry(name);
            for row in &table[1..] {
                assert_eq!(outcome(&report, row[0]), row[column], "{name}: {}", row[0]);
                seen.insert(row[column]);
                cells += 1;
            }
        }
    }
    assert_eq!(cells, 23 * 2 + 6 + 4 + 9 * 2 + 5 + 4);
    assert_eq!(
        seen,
        BTreeSet::from([
            "conditional",
            "hermeneutical_leap",
            "indeterminate",
            "verified"
        ])
    );
}

#[test]
fn the_demo_covers_every_demonstration_of_all_fifteen_propositions() {
    let report = entry("WithUnity");
    let table = &tables(section(1))[0][1..];

    // P1 is one claim for both the statement and its demonstration.
    let demonstrations = array(&report["propositions"])
        .iter()
        .flat_map(|p| array(&p["demonstrations"]))
        .map(local);
    let expected: Vec<_> = ["P1"].into_iter().chain(demonstrations).collect();
    let listed: Vec<_> = table.iter().map(|row| row[0]).collect();
    assert_eq!(listed, expected);

    let declarations: Vec<_> = array(&report["library"]["modules"])
        .iter()
        .flat_map(|m| array(&m["declarations"]))
        .collect();
    for row in table {
        let mut found = declarations.iter().filter(|d| local(&d["name"]) == row[0]);
        let source = found.next().unwrap()["source"].as_str().unwrap();
        assert_eq!(source.split_once(" — ").unwrap().0, row[1], "{}", row[0]);
    }
    for n in 1..=15 {
        let locator = format!("I P{n}");
        let covers = |at: &str| at == locator || at.starts_with(&format!("{locator} "));
        assert!(table.iter().any(|row| covers(row[1])), "{locator}");
    }
}

#[test]
fn the_demo_lists_exactly_the_claims_that_change() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("e9_changes");
    fs::create_dir_all(&dir).unwrap();
    let reports = ["WithUnity", "UnityWithoutNecessity"].map(|name| {
        let path = dir.join(format!("{name}.json"));
        fs::write(&path, entry(name).to_string()).unwrap();
        path.to_str().unwrap().to_owned()
    });
    let (code, out, err) = run(&["compare", &reports[0], &reports[1]]);
    assert_eq!((code, err.as_str()), (0, ""));
    let comparison = parse(&out);
    let changed: Vec<_> = array(&comparison["claims"])
        .iter()
        .map(|c| local(&c["claim"]))
        .collect();
    let table = &tables(section(4))[0][1..];
    assert_eq!(changed, table.iter().map(|row| row[0]).collect::<Vec<_>>());
}

/// Each row of the first table in the review names a principle and a claim that uses it.
#[test]
fn each_distinction_in_the_review_carries_weight() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("e9_accounts");
    fs::create_dir_all(&dir).unwrap();
    // The variants are entry modules beside a copy of the work.
    let ethics = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/ethics");
    for file in fs::read_dir(&ethics).unwrap() {
        let file = file.unwrap();
        if file.path().extension().is_some_and(|e| e == "hn") {
            fs::copy(file.path(), dir.join(file.file_name())).unwrap();
        }
    }
    let source = fs::read_to_string(ethics.join("WithUnity.hn")).unwrap();
    let with = entry("WithUnity");

    let table = &tables(ACCOUNTS)[0];
    assert_eq!(
        table[0],
        [
            "Topic",
            "Kept apart",
            "Text",
            "Link",
            "Claim",
            "With",
            "Without"
        ]
    );
    let mut topics = BTreeSet::new();
    for row in &table[1..] {
        let [topic, _, _, link, claim, before, after] = row[..] else {
            panic!("{row:?}")
        };
        let kept: Vec<_> = source
            .lines()
            .filter(|line| *line != format!("enable {link}"))
            .collect();
        assert_eq!(kept.len() + 1, source.lines().count(), "{link}");
        let path = dir.join(format!("Without{link}.hn"));
        let text = kept
            .join("\n")
            .replacen("WithUnity", &format!("Without{link}"), 1);
        fs::write(&path, text).unwrap();
        let without = check(path.to_str().unwrap());
        assert_eq!(outcome(&with, claim), before, "{claim}");
        assert_eq!(outcome(&without, claim), after, "{claim} without {link}");
        topics.insert(topic);
    }
    assert_eq!(
        topics,
        BTreeSet::from(["Causation", "Existence", "Sameness"])
    );

    // The controls that the review describes.
    let outcomes = |name: &str| -> Vec<String> {
        let report = entry(name);
        let claims = array(&report["claims"]).iter();
        let own = claims.filter(|c| c["claim"].as_str().unwrap().starts_with(name));
        own.map(|c| c["outcome"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(outcomes("SharedAttribute"), ["hermeneutical_leap"; 2]);
    let senses = outcomes("SensesOfExistence");
    assert_eq!(
        senses.iter().filter(|o| *o == "hermeneutical_leap").count(),
        5
    );
    assert_eq!(senses.len(), 6);
}

#[test]
fn the_review_refers_to_passages_and_declarations_that_exist() {
    let record = parse(CITATIONS);
    let locators: BTreeSet<_> = array(&record["passages"])
        .iter()
        .map(|p| p["locator"].as_str().unwrap())
        .collect();
    let mut references = 0;
    for name in ACCOUNTS.split('`').skip(1).step_by(2) {
        if name.starts_with("I ") {
            assert!(locators.contains(name), "{name}");
            references += 1;
        }
    }
    assert!(references > 11);

    let report = entry("WithUnity");
    let candidates = &tables(ACCOUNTS)[2];
    assert_eq!(candidates[0][1], "Declared in");
    for row in &candidates[1..] {
        let mut modules = array(&report["library"]["modules"]).iter();
        let module = modules.find(|m| m["name"] == row[1]).unwrap();
        // The first cell may start or end with a backtick that the table reader removed.
        for name in row[0].split(['`', ' ', ',', '(', ')']) {
            if name.starts_with(char::is_uppercase) && name != "Principles" {
                let full = json!(format!("{}.{name}", row[1]));
                let declared = array(&module["declarations"]);
                assert!(declared.iter().any(|d| d["name"] == full), "{full}");
            }
        }
    }
}
