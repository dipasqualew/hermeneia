//! The recorded walk through the ship of Theseus and its comparison with the *Ethics*, through the
//! built binary (E10-07).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

const DEMO: &str = include_str!("../docs/demo/E10.md");
const BINARY: &str = "target/debug/hermeneia ";
const LEAP: &str = "hermeneutical_leap";

/// An exit code, stdout and stderr.
type Output = (i32, String, String);

/// Runs shell commands from the root of the repository, with `target/` replaced by `dir`.
fn shell(commands: &str, dir: &Path) -> Output {
    let commands = commands
        .replace(BINARY, "\"$BINARY\" ")
        .replace("target/", "\"$OUT\"/");
    let output = Command::new("sh")
        .args(["-ec", &commands])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("BINARY", env!("CARGO_BIN_EXE_hermeneia"))
        .env("OUT", dir)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// An empty directory for the files that the page saves under `target/`.
fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The commands of the page in order, each with the text up to the next one.
fn commands() -> Vec<(&'static str, &'static str)> {
    let parts = DEMO.split("```sh\n").skip(1);
    parts.map(|p| p.split_once("\n```\n").unwrap()).collect()
}

/// The report of a command, from the file it saves or from stdout.
fn report(command: &str, stdout: &str, dir: &Path) -> String {
    match command.split_once(" -o target/") {
        Some((_, name)) => {
            assert_eq!(stdout, "", "{command}");
            fs::read_to_string(dir.join(name)).unwrap()
        }
        None => stdout.to_owned(),
    }
}

/// Runs every command of the page up to the one that contains `last`, and returns its report.
fn replay(last: &str, dir: &Path) -> Value {
    for (command, _) in commands() {
        let (_, out, err) = shell(command, dir);
        assert_eq!(err, "", "{command}");
        if command.contains(last) {
            return parse(&report(command, &out, dir));
        }
    }
    panic!("no command has {last}");
}

fn succeed(command: &str, dir: &Path) -> Value {
    let (code, out, err) = shell(command, dir);
    assert_eq!((code, err.as_str()), (0, ""), "{command}");
    parse(&out)
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// The path of an entry module that a table names.
fn entry(name: &str) -> String {
    let paths = ["ship", "ethics"].map(|dir| format!("fixtures/{dir}/{name}.hn"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = paths.into_iter().find(|path| root.join(path).exists());
    path.unwrap_or_else(|| panic!("no entry module {name}"))
}

fn check(name: &str) -> Value {
    let command = format!("{BINARY}check {} -I library", entry(name));
    succeed(&command, Path::new(""))
}

fn compile(name: &str) -> Value {
    let program = "fixtures/ship/program.hn";
    let entry = entry(name);
    let command = format!("{BINARY}compile {program} --hermeneutic {entry} -I library");
    succeed(&command, Path::new(""))
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

fn local(name: &Value) -> &str {
    name.as_str().unwrap().rsplit('.').next().unwrap()
}

fn claim<'a>(report: &'a Value, name: &str) -> &'a Value {
    let mut claims = array(&report["claims"]).iter();
    let found = claims.find(|c| local(&c["claim"]) == name);
    found.unwrap_or_else(|| panic!("no claim {name}"))
}

/// The moves that have a warrant, each with the kinds of all its relationships.
fn licensed(report: &Value) -> Vec<(String, Vec<&str>)> {
    let mut moves: Vec<(String, Vec<&str>)> = Vec::new();
    for relationship in array(&report["relationships"]) {
        let end = |name: &str| relationship[name].as_str().unwrap();
        let name = format!("{} → {}", end("from"), end("to"));
        let kind = end("kind");
        match moves.last_mut() {
            Some((last, kinds)) if *last == name => kinds.push(kind),
            _ => moves.push((name, vec![kind])),
        }
    }
    moves.retain(|(_, kinds)| *kinds != [LEAP] && *kinds != ["indeterminate"]);
    moves
}

/// The tables of the page as rows of cells, headings first.
fn tables() -> Vec<Vec<Vec<&'static str>>> {
    let mut tables = Vec::new();
    let mut open = false;
    for line in DEMO.lines() {
        let Some(row) = line.strip_prefix("| ").and_then(|l| l.strip_suffix(" |")) else {
            open = false;
            continue;
        };
        if !open {
            tables.push(Vec::new());
            open = true;
        }
        let cells: Vec<_> = row.split(" | ").collect();
        if cells.iter().any(|c| *c != "-") {
            tables.last_mut().unwrap().push(cells);
        }
    }
    tables
}

/// The names in backticks in a cell.
fn names(cell: &str) -> Vec<&str> {
    cell.split('`').skip(1).step_by(2).collect()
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
                let keys = ["claim", "id", "declaration", "name", "from", "rule"];
                let keys = keys.map(|k| (k, item.get(k)));
                let same = |a: &&Value| keys.iter().all(|(k, v)| v.is_none_or(|v| a[*k] == *v));
                assert!(keys.iter().any(|(_, v)| v.is_some()), "{at}: {item}");
                let mut found = array(actual).iter().filter(same);
                let at = format!("{at}[{item}]");
                let one = found.next().unwrap_or_else(|| panic!("{at} is missing"));
                assert!(found.next().is_none(), "{at} is ambiguous");
                agrees(item, one, &at);
            }
        }
        _ => assert_eq!(shown, actual, "{at}"),
    }
}

/// Runs each command in the demo twice, in order. The page gives what `diff` prints (`text`) and
/// excerpts of the reports (`json`).
#[test]
fn the_recorded_demo_matches_real_output() {
    let dir = scratch("e10_demo");
    let (mut reports, mut excerpts, mut others) = (0, 0, 0);
    for (command, rest) in commands() {
        let first = shell(command, &dir);
        let (code, out, err) = &first;
        assert_eq!(err, "", "{command}");
        assert_eq!(*code, i32::from(command.starts_with("diff ")), "{command}");
        let blocks: Vec<_> = rest.split("```").skip(1).step_by(2).collect();
        if command.starts_with(BINARY) {
            let text = report(command, out, &dir);
            assert_eq!(shell(command, &dir), first, "{command}");
            assert_eq!(report(command, out, &dir), text, "{command}");
            for block in blocks {
                let shown = parse(block.strip_prefix("json\n").unwrap());
                agrees(&shown, &parse(&text), command);
                excerpts += 1;
            }
            reports += 1;
        } else {
            let shown: String = blocks
                .iter()
                .map(|b| b.strip_prefix("text\n").unwrap())
                .collect();
            assert_eq!(*out, shown, "{command}");
            others += 1;
        }
    }
    assert_eq!((reports, excerpts, others), (10, 8, 3));
}

/// In a table, a column headed by an entry module gives the results under it.
#[test]
fn every_result_in_the_tables_is_current() {
    let mut outcomes = BTreeSet::new();
    let mut cells = 0;
    for table in tables() {
        for (column, heading) in table[0].iter().enumerate().skip(1) {
            let [name] = names(heading)[..] else {
                continue;
            };
            if table[0][0] == "Move" {
                let report = compile(name);
                let expected: Vec<_> = table[1..]
                    .iter()
                    .filter(|row| row[column] != "leap")
                    .map(|row| (row[0].to_owned(), names(row[column])))
                    .collect();
                // No other move is licensed.
                assert_eq!(licensed(&report), expected, "{name}");
                cells += table.len() - 1;
                continue;
            }
            let report = check(name);
            for row in table[1..].iter().filter(|row| row[column] != "-") {
                let [outcome] = names(row[column])[..] else {
                    panic!("{row:?}")
                };
                let claim = claim(&report, names(row[0])[0]);
                assert_eq!(claim["outcome"], outcome, "{name}: {}", row[0]);
                outcomes.insert(outcome);
                cells += 1;
            }
        }
    }
    assert_eq!(cells, 2 * 3 + 8 * 3 + 3 * 2 + 4 * 4 + 4);
    assert_eq!(
        outcomes,
        BTreeSet::from(["conditional", LEAP, "indeterminate", "verified"])
    );
}

#[test]
fn editing_only_the_selection_changes_only_the_predicted_support() {
    let dir = scratch("e10_selection");
    let comparison = replay("compare ", &dir);
    let changed: Vec<_> = array(&comparison["claims"])
        .iter()
        .map(|c| local(&c["claim"]))
        .collect();
    assert_eq!(changed, ["RepairedIsOriginal", "SailedInRepaired"]);

    // Every other module in the copy is the original.
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/ship");
    let mut differing = Vec::new();
    for file in fs::read_dir(dir.join("e10-ship")).unwrap() {
        let file = file.unwrap();
        let original = fs::read(fixtures.join(file.file_name())).unwrap();
        if fs::read(file.path()).unwrap() != original {
            differing.push(file.file_name());
        }
    }
    assert_eq!(differing, ["ServiceAccount.hn"]);

    // A principle does not affect the moves.
    let compile_copy = "target/debug/hermeneia compile fixtures/ship/program.hn \
                        --hermeneutic target/e10-ship/ServiceAccount.hn -I library";
    assert_eq!(succeed(compile_copy, &dir), compile("ServiceAccount"));

    // A narrative rule does not affect the claims.
    let one_warrant = replay(
        "compile fixtures/ship/program.hn --hermeneutic target/",
        &dir,
    );
    let expected = ("A9 → A10".to_owned(), vec!["continuity_of_service"]);
    assert_eq!(licensed(&one_warrant), [expected]);
    let check_copy = "target/debug/hermeneia check target/e10-ship/ServiceAccount.hn -I library";
    let claims = &succeed(check_copy, &dir)["claims"];
    assert_eq!(*claims, check("ServiceAccount")["claims"]);
}

/// The last table names the shared declarations that each claim uses, in either work.
#[test]
fn each_shared_declaration_can_be_followed_into_both_works() {
    let tables = tables();
    let table = tables.last().unwrap();
    let mut uses = BTreeSet::new();
    for row in &table[1..] {
        let column = (1..4).find(|c| row[*c] != "-").unwrap();
        let entry_name = names(table[0][column])[0];
        let report = check(entry_name);
        let claim = claim(&report, names(row[0])[0]);
        let shared: BTreeSet<_> = array(&claim["facts"])
            .iter()
            .map(|f| &f["result"]["predicate"])
            .chain([&claim["target"]["predicate"]])
            .filter_map(|p| p.as_str().unwrap().strip_prefix("Std.Identity."))
            .collect();
        assert_eq!(shared, names(row[4]).into_iter().collect(), "{}", row[0]);
        let work = entry(entry_name).starts_with("fixtures/ship");
        uses.extend(shared.into_iter().map(|d| (d.to_owned(), work)));
    }
    assert_eq!(uses.len(), 4, "{uses:?}");
}
