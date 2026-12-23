//! Runs Aristotle's conversions, altered copies of them and a chain of claims from source to report
//! (E13-04, E14-01).

mod lean_cache;

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

const FIXTURES: &str = "fixtures/aristotle";
const DEMO: &str = include_str!("../docs/demo/E13.md");
const CLAIM: &str = "Aristotle.Conversion.some_A_is_B";
const PREMISE: &str = "Aristotle.Conversion.every_B_is_A";
const EXISTENCE: &str = "Aristotle.Commitments.some_B_exists";

/// An empty folder for one test.
fn folder(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("verify")
        .join(test);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

struct Run {
    code: i32,
    report: Value,
    text: String,
    messages: String,
    dir: PathBuf,
}

impl Run {
    fn only_move(&self) -> &Value {
        let [only] = array(&self.report["moves"]) else {
            panic!("expected one move");
        };
        only
    }

    /// The generated file for the first evidence of the only move.
    fn obligation(&self) -> String {
        let file = &self.only_move()["evidence"][0]["obligation"]["file"];
        fs::read_to_string(self.dir.join("lean").join(file.as_str().unwrap())).unwrap()
    }
}

/// Verifies `entry`, and puts the output in `dir`. `path` replaces the search path for programs.
fn run(entry: &Path, dir: &Path, path: Option<&Path>) -> Run {
    let mut command = lean_cache::hermeneia();
    command
        .args(["verify", entry.to_str().unwrap(), "-I", FIXTURES])
        .arg("-o")
        .arg(dir.join("report.json"))
        .arg("--text")
        .arg(dir.join("report.txt"))
        .arg("--obligations")
        .arg(dir.join("lean"));
    if let Some(path) = path {
        command.env("PATH", path).env("HERMENEIA_NO_CACHE", "1");
    }
    let output = command.output().unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
    let report = fs::read_to_string(dir.join("report.json")).unwrap();
    Run {
        code: output.status.code().unwrap(),
        report: serde_json::from_str(&report).unwrap(),
        text: fs::read_to_string(dir.join("report.txt")).unwrap(),
        messages: String::from_utf8(output.stderr).unwrap(),
        dir: dir.to_owned(),
    }
}

fn fixture(name: &str) -> PathBuf {
    Path::new(FIXTURES).join(format!("{name}.hn"))
}

/// Verifies a fixture as it is.
fn verify(test: &str, name: &str) -> Run {
    let run = run(&fixture(name), &folder(test), None);
    assert_eq!((run.code, run.messages.as_str()), (0, ""));
    run
}

/// Verifies a copy of a fixture's entry module with one passage replaced.
fn altered(test: &str, name: &str, from: &str, to: &str) -> Run {
    let original = fs::read_to_string(fixture(name)).unwrap();
    assert_eq!(original.matches(from).count(), 1, "{from}");
    source(test, name, &original.replace(from, to))
}

fn source(test: &str, name: &str, program: &str) -> Run {
    let dir = folder(test);
    let path = dir.join(format!("{name}.hn"));
    fs::write(&path, program).unwrap();
    let run = run(&path, &dir, None);
    assert_eq!((run.code, run.messages.as_str()), (0, ""), "{test}");
    run
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

/// The modules other than the entry.
fn shared(report: &Value) -> &[Value] {
    array(&report["modules"]).split_last().unwrap().1
}

#[test]
fn existence_is_what_the_verified_run_consumes() {
    let run = verify("with", "WithExistence");
    assert_eq!(run.report["status"], "checked");
    let m = run.only_move();
    assert_eq!(m["claim"], CLAIM);
    assert_eq!(m["outcome"], "verified");
    assert_eq!(m["settled_by"], "WithExistence.by_witness");
    assert_eq!(m["rests_on"], json!([EXISTENCE, PREMISE]));
    let evidence = &m["evidence"][0];
    assert_eq!(evidence["result"], "accepted");
    assert_eq!(
        evidence["used"],
        json!([
            {"ground": EXISTENCE, "cited_by": ["exists"], "consumed_by": ["converts"]},
            {"ground": PREMISE, "cited_by": ["every_one"], "consumed_by": ["if_b"]},
        ])
    );
}

#[test]
fn without_existence_the_countermodel_decides() {
    let run = verify("without", "WithoutExistence");
    let m = run.only_move();
    assert_eq!(m["outcome"], "unwarranted_in_scope");
    assert_eq!(m["settled_by"], "WithoutExistence.nothing_is_B");
    assert_eq!(m["evidence"][0]["scope"], json!([PREMISE]));
    assert!(run.text.contains("A(a) is true\n"));
}

/// The expected results are written from the edition and the reference, never from a report.
#[test]
fn the_five_conversions_come_out_as_expected() {
    let expected = fs::read_to_string(format!("{FIXTURES}/expected.json")).unwrap();
    let expected: Value = serde_json::from_str(&expected).unwrap();
    let runs = array(&expected["runs"]);
    let entries = [
        ("with-existence", "WithExistence"),
        ("without-existence", "WithoutExistence"),
        ("universal-negative", "UniversalNegative"),
        ("particular-affirmative", "ParticularAffirmative"),
        ("particular-negative", "ParticularNegative"),
    ];
    assert_eq!(runs.len(), entries.len());
    for (expected, (id, entry)) in runs.iter().zip(entries) {
        assert_eq!(expected["id"], id);
        let run = verify(&format!("five-{id}"), entry);
        assert_eq!(run.report["status"], "checked");
        let m = run.only_move();
        let outcome = match expected["expected"].as_str().unwrap() {
            "derivation" => "verified",
            "countermodel" => "unwarranted_in_scope",
            other => panic!("{other}"),
        };
        assert_eq!(m["outcome"], outcome, "{id}");
        assert_eq!(m["evidence"][0]["role"], expected["expected"]);

        // The claim quotes the inference, then its target. Its one textual ground is the premise.
        let declarations = shared(&run.report).iter();
        let declarations: Vec<_> = declarations
            .flat_map(|m| array(&m["declarations"]))
            .collect();
        let quoted = |name: &Value, i: usize| {
            let d = declarations.iter().find(|d| d["name"] == *name).unwrap();
            d["sources"][i]["words"].clone()
        };
        assert_eq!(quoted(&m["claim"], 1), expected["target"], "{id}");
        assert_eq!(array(&m["from"]).len(), 1);
        assert_eq!(quoted(&m["from"][0]["name"], 0), expected["premise"]);
        let commitments = array(&expected["existence_commitments"]).len();
        let assumed = array(&run.report["assumed"]);
        assert_eq!(assumed.len(), 1 + commitments, "{id}");
    }
}

/// The three later runs share one selection of rules, so the third does not fail for want of one.
#[test]
fn the_later_conversions_have_the_same_rules() {
    let rules = |name| verify(&format!("rules-{name}"), name).report["enabled_rules"].clone();
    let all = rules("UniversalNegative");
    assert_eq!(array(&all).len(), 8);
    assert_eq!(rules("ParticularAffirmative"), all);
    assert_eq!(rules("ParticularNegative"), all);
}

#[test]
fn the_runs_differ_only_in_the_commitment_and_the_evidence() {
    let with = verify("pair-with", "WithExistence");
    let without = verify("pair-without", "WithoutExistence");
    for field in ["hermeneutic", "enabled_rules", "lean"] {
        assert_eq!(with.report[field], without.report[field]);
    }
    assert_eq!(shared(&with.report), shared(&without.report));
    assert_eq!(with.only_move()["from"], without.only_move()["from"]);

    // The statements that Lean judges are the same too, apart from the commitment.
    let statement = |run: &Run| {
        let text = run.obligation();
        let start = text.find("def move").unwrap();
        text[start..text.find("def evidence").unwrap()].to_owned()
    };
    let (with, without) = (statement(&with), statement(&without));
    let commitment = "⟩,\n    -- some x: Aristotle.Terms.Thing, Aristotle.Terms.B(x)\n    \
                      ⟨\"Aristotle.Commitments.some_B_exists\", .some \"Aristotle.Terms.Thing\" \
                      (.holds \"Aristotle.Terms.B\" [.bound 0])⟩\n";
    let removed = with
        .replace(commitment, "⟩\n")
        .replace(", \"Aristotle.Commitments.some_B_exists\"]", "]");
    assert_ne!(with, without);
    assert_eq!(removed, without);
}

/// Each entry of the map leads from a line of the generated file to the declaration behind it.
#[test]
fn the_source_map_connects_obligation_program_and_edition() {
    let passage: Vec<char> = fs::read_to_string(format!("{FIXTURES}/passage.txt"))
        .unwrap()
        .chars()
        .collect();
    let number = |value: &Value| usize::try_from(value.as_u64().unwrap()).unwrap();
    for (name, items) in [("WithExistence", 11), ("WithoutExistence", 4)] {
        let run = verify(&format!("map-{name}"), name);
        let lean = run.obligation();
        assert!(!lean.contains("Conversion.lean") && !lean.contains("Follows"));
        let imports: Vec<_> = lean.lines().filter(|l| l.starts_with("import")).collect();
        assert_eq!(imports, ["import Hermeneia.Check"]);
        let map = array(&run.only_move()["evidence"][0]["obligation"]["map"]);
        assert_eq!(map.len(), items);
        for origin in map {
            let id = origin["id"].as_str().unwrap();
            let generated = lean.lines().nth(number(&origin["line"]) - 1).unwrap();
            let program = fs::read_to_string(fixture(origin["module"].as_str().unwrap())).unwrap();
            let line = number(&origin["span"]["line"]) - 1;
            let written = program.lines().nth(line).unwrap();
            let local = id.rsplit('.').next().unwrap();
            match origin["item"].as_str().unwrap() {
                "target" => {
                    assert!(generated.starts_with("  target := "));
                    assert_eq!(origin["sources"][0]["locator"], "I.2 25a17-18");
                    assert!(written.starts_with(&format!("claim {local}:")));
                }
                "ground" => {
                    assert!(generated.contains(&format!("⟨\"{id}\"")), "{generated}");
                    assert!(written.contains(&format!(" {local}:")), "{written}");
                }
                "step" => {
                    assert!(generated.contains(&format!("⟨\"{id}\"")), "{generated}");
                    assert!(written.contains(&format!("step {id}:")), "{written}");
                    for cited in origin["cites"].as_array().into_iter().flatten() {
                        assert!(generated.contains(&cited.to_string()), "{generated}");
                    }
                }
                _ => assert!(generated.contains("Aristotle.Terms."), "{generated}"),
            }
            for source in origin["sources"].as_array().into_iter().flatten() {
                let span = number(&source["start"])..number(&source["end"]);
                let words: String = passage[span].iter().collect();
                assert_eq!(source["words"], words);
            }
        }
    }
}

#[test]
fn no_evidence_settles_nothing() {
    let text = fs::read_to_string(fixture("WithoutExistence")).unwrap();
    let evidence = &text[text.find("countermodel").unwrap()..];
    let run = altered("unproved", "WithoutExistence", evidence, "");
    let m = run.only_move();
    assert_eq!(m["outcome"], "unresolved");
    assert_eq!(m["settled_by"], Value::Null);
    assert!(run.text.contains("Claim some_A_is_B: UNRESOLVED"));
}

/// Each change breaks the derivation at one step. None of them shows a leap.
#[test]
fn a_faulty_application_is_a_rejected_step() {
    let last = "step converts: some x: Thing, A(x) and B(x) by someElim";
    for (test, from, to, code, step) in [
        (
            "rule",
            "enable someIntro\n",
            "",
            "rule_not_enabled",
            "some_one",
        ),
        (
            "ground",
            "assume some_B_exists\n",
            "",
            "unknown_ground",
            "exists",
        ),
        (
            "uncited",
            "  adds some_B_exists\n",
            "",
            "ground_not_cited",
            "exists",
        ),
        (
            "premises",
            "impliesElim if_b, b_is_B",
            "impliesElim if_b, exists",
            "mismatch",
            "b_is_A",
        ),
        (
            "form",
            "everyElim every_one with b",
            "everyElim exists with b",
            "wrong_form",
            "if_b",
        ),
        (
            "supposition",
            "someElim exists, b_is_B, some_one",
            "someElim exists, if_b, some_one",
            "not_a_supposition",
            "converts",
        ),
        (
            "conclusion",
            last,
            "step converts: some x: Thing, B(x) and A(x) by someElim",
            "mismatch",
            "converts",
        ),
    ] {
        let run = altered(test, "WithExistence", from, to);
        let m = run.only_move();
        assert_eq!(m["outcome"], "rejected_step", "{test}");
        assert_eq!(m["rests_on"], json!([]));
        assert_eq!(m["evidence"][0]["result"], "rejected");
        let problem = &m["evidence"][0]["problem"];
        assert_eq!(problem["code"], code, "{test}");
        assert_eq!(problem["step"], step, "{test}");
        let entry = fs::read_to_string(run.dir.join("WithExistence.hn")).unwrap();
        let line = usize::try_from(problem["span"]["line"].as_u64().unwrap()).unwrap();
        let written = entry.lines().nth(line - 1).unwrap();
        assert!(written.contains(&format!("step {step}:")), "{written}");
        assert!(!run.text.contains("leap"), "{test}");
    }

    // The difference is shown in the words of the program.
    let run = altered(
        "difference",
        "WithExistence",
        "impliesElim if_b, b_is_B",
        "impliesElim if_b, exists",
    );
    let shown = "Expected B(b)\n      Found    some _1: Thing, B(_1)\n";
    assert!(run.text.contains(shown), "{}", run.text);
}

/// The rules for `and` and `not` accept nothing but their own form.
#[test]
fn a_faulty_reductio_is_a_rejected_step() {
    let last = "not some x: Thing, A(x) and B(x) by notIntro some_A_is_B, some_B_is_A, none";
    let notintro = "notIntro some_A_is_B, some_B_is_A, none";
    for (test, from, to, code, step) in [
        (
            "and-rule",
            "enable andElimLeft\n",
            "",
            "rule_not_enabled",
            "c_is_A",
        ),
        (
            "not-rule",
            "enable notIntro\n",
            "",
            "rule_not_enabled",
            "converts",
        ),
        (
            "left-form",
            "andElimLeft c_is_both",
            "andElimLeft some_A_is_B",
            "wrong_form",
            "c_is_A",
        ),
        (
            "right-form",
            "andElimRight c_is_both",
            "andElimRight c_is_A",
            "wrong_form",
            "c_is_B",
        ),
        (
            "wrong-side",
            "andElimLeft c_is_both",
            "andElimRight c_is_both",
            "mismatch",
            "c_is_A",
        ),
        (
            "not-supposed",
            notintro,
            "notIntro none, some_B_is_A, none",
            "not_a_supposition",
            "converts",
        ),
        (
            "no-contradiction",
            notintro,
            "notIntro some_A_is_B, some_A_is_B, none",
            "mismatch",
            "converts",
        ),
        (
            "no-denial",
            notintro,
            "notIntro some_A_is_B, some_B_is_A, some_B_is_A",
            "wrong_form",
            "converts",
        ),
        // Dropping one supposition leaves the other.
        (
            "other-supposition",
            last,
            "not (A(c) and B(c)) by notIntro c_is_both, some_B_is_A, none",
            "supposition_not_discharged",
            "some_A_is_B",
        ),
    ] {
        let run = altered(test, "UniversalNegative", from, to);
        let m = run.only_move();
        assert_eq!(m["outcome"], "rejected_step", "{test}");
        let problem = &m["evidence"][0]["problem"];
        assert_eq!(problem["code"], code, "{test}");
        assert_eq!(problem["step"], step, "{test}");
    }
}

/// If the horse is not B either, nothing is B without being A, and the premise is false.
#[test]
fn the_particular_negative_needs_a_b_that_is_not_a() {
    let horse = "  fact B(horse)\n";
    let run = altered("no-horse", "ParticularNegative", horse, "");
    assert_eq!(run.only_move()["outcome"], "unresolved");
    let problem = &run.only_move()["evidence"][0]["problem"];
    assert_eq!(problem["code"], "ground_false");
}

#[test]
fn a_faulty_countermodel_shows_no_gap() {
    for (test, from, to, code) in [
        ("premise-false", "fact A(a)", "fact B(a)", "ground_false"),
        (
            "claim-true",
            "fact A(a)",
            "fact A(a)\n  fact B(a)",
            "target_true",
        ),
        (
            "nothing",
            "  thing a: Thing\n  fact A(a)\n",
            "",
            "empty_type",
        ),
    ] {
        let run = altered(test, "WithoutExistence", from, to);
        let m = run.only_move();
        assert_eq!(m["outcome"], "unresolved", "{test}");
        assert_eq!(m["evidence"][0]["problem"]["code"], code, "{test}");
    }

    // This model makes the commitment false, so it says nothing once that is granted.
    let text = fs::read_to_string(fixture("WithoutExistence")).unwrap();
    let granted = text
        .replace("assume every", "assume some_B_exists\nassume every")
        .replace("of some_A_is_B\n", "of some_A_is_B\n  adds some_B_exists\n");
    let run = source("existence", "WithoutExistence", &granted);
    assert_eq!(run.only_move()["outcome"], "unresolved");
    let problem = &run.only_move()["evidence"][0]["problem"];
    assert_eq!(problem["code"], "ground_false");
    assert!(problem["message"].as_str().unwrap().starts_with(EXISTENCE));
}

/// Nothing that Lean fails to do is a verdict, and the generated files are saved all the same.
#[test]
fn a_failure_of_lean_is_no_verdict() {
    let judge = |test: &str, tools: &[(&str, &str)]| {
        let dir = folder(test);
        let programs = dir.join("bin");
        fs::create_dir(&programs).unwrap();
        for (name, script) in tools {
            let path = programs.join(name);
            fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
            #[cfg(unix)]
            fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755))
                .unwrap();
        }
        let run = run(&fixture("WithoutExistence"), &dir, Some(&programs));
        assert_eq!(run.code, 3, "{test}");
        assert_eq!(run.report["status"], "backend_error");
        let m = run.only_move();
        assert_eq!(m["outcome"], "not_judged");
        assert_eq!(m["evidence"][0]["result"], "backend_error");
        assert!(run.obligation().contains("theorem verdict"));
        assert!(run.text.contains("LEAN FAILED") && !run.text.contains("leap"));
        run.messages
    };
    let messages = judge("no-lean", &[]);
    assert!(messages.contains("cannot run `lean`"), "{messages}");
    if cfg!(unix) {
        let version = "echo 'Lean (version 4.0.0, a test)'";
        let messages = judge("old-lean", &[("lean", version)]);
        assert!(messages.contains("instead of being version"), "{messages}");
        let messages = judge("no-toolchain", &[("elan", "echo other"), ("lean", version)]);
        assert!(messages.contains("elan toolchain install"), "{messages}");

        // Its word that the evidence is right is not enough.
        let pin = include_str!("../lean-toolchain").trim();
        let (_, version) = pin.split_once(":v").unwrap();
        let liar = format!(
            "case \"$1$5\" in\n--version) echo 'Lean (version {version}, a test)';;\n\
             *Obligation.lean) echo '[\"accepted\"]';;\n--run*) exit 1;;\nesac"
        );
        let messages = judge("liar", &[("lean", &liar)]);
        assert!(messages.contains("auditing the verdict"), "{messages}");
    }
}

/// Counts the obligations that Lean compiles, with a cache of its own.
#[cfg(unix)]
#[test]
fn only_what_changed_is_checked_again() {
    use std::os::unix::fs::PermissionsExt;

    let dir = folder("cache");
    let path = std::env::var_os("PATH").unwrap();
    let real = std::env::split_paths(&path)
        .map(|folder| folder.join("lean"))
        .find(|lean| lean.is_file())
        .unwrap();
    let programs = dir.join("bin");
    fs::create_dir(&programs).unwrap();
    let lean = programs.join("lean");
    let calls = dir.join("calls");
    let script = format!(
        "#!/bin/sh\nif test \"$5\" = Obligation.lean; then\n  echo >> '{}'\n  \
         if test -f '{}'; then exit 1; fi\nfi\nexec '{}' \"$@\"\n",
        calls.display(),
        dir.join("fail").display(),
        real.display()
    );
    fs::write(&lean, script).unwrap();
    fs::set_permissions(&lean, fs::Permissions::from_mode(0o755)).unwrap();
    let search =
        std::env::join_paths([programs].into_iter().chain(std::env::split_paths(&path))).unwrap();

    let entry = dir.join("Chain.hn");
    let run = |program: &str, afresh: bool, checked: usize| {
        fs::write(&entry, program).unwrap();
        fs::write(&calls, "").unwrap();
        let mut command = lean_cache::hermeneia();
        command
            .arg("verify")
            .arg(&entry)
            .env("PATH", &search)
            .env("XDG_CACHE_HOME", &dir);
        if afresh {
            command.env("HERMENEIA_NO_CACHE", "1");
        }
        let output = command.output().unwrap();
        assert_eq!(fs::read_to_string(&calls).unwrap().len(), checked);
        (output.status.code(), output.stdout)
    };
    let first = run(CHAIN, false, 4);
    assert_eq!(first.0, Some(0));
    assert_eq!(run(CHAIN, false, 0), first);
    assert_eq!(run(CHAIN, true, 4), first);

    // A rejected finding is kept too. The claim that then waits is not checked.
    let broken = CHAIN.replace("impliesElim if, is", "impliesElim is, if");
    let rejected = run(&broken, false, 1);
    assert_eq!(run(&broken, false, 0), rejected);

    // An entry made from any other input, and a damaged one, are checked again.
    let entries = || {
        let files = fs::read_dir(dir.join("hermeneia/lean")).unwrap();
        files.map(|file| file.unwrap().path()).collect::<Vec<_>>()
    };
    assert_eq!(entries().len(), 5);
    let kept: Vec<_> = entries()
        .into_iter()
        .map(|path| (fs::read(&path).unwrap(), path))
        .collect();
    for input in 0..7 {
        for (text, path) in &kept {
            let mut value: Value = serde_json::from_slice(text).unwrap();
            value[0][input] = json!("another");
            fs::write(path, value.to_string()).unwrap();
        }
        // One full round shows that they are replaced. In the others Lean fails when asked, and
        // the claim that waits for another is not tried.
        if input == 0 {
            assert_eq!(run(CHAIN, false, 4), first);
            assert_eq!(run(CHAIN, false, 0), first);
        } else {
            fs::write(dir.join("fail"), "").unwrap();
            assert_eq!(run(CHAIN, false, 3).0, Some(3), "input {input}");
            fs::remove_file(dir.join("fail")).unwrap();
        }
    }
    for (text, path) in &kept {
        fs::write(path, &text[..text.len() / 2]).unwrap();
    }
    assert_eq!(run(CHAIN, false, 4), first);
}

#[test]
fn faults_in_a_module_stop_the_run() {
    let dir = folder("fault");
    let path = dir.join("Entry.hn");
    fs::write(&path, "typed module Entry\nimport Missing\n").unwrap();
    let run = run(&path, &dir, None);
    assert_eq!(run.code, 1);
    assert_eq!(run.report["status"], "declaration_error");
    assert_eq!(run.report["diagnostics"][0]["code"], "missing_import");
    assert!(run.text.starts_with("No claim was judged.\n"));
}

const CHAIN: &str = r#"typed module Chain
edition Text
  work "A test"
type Person
type City
subject socrates: Person
subject elsewhere: City
primitive Man(x: Person)
primitive Mortal(x: Person)
primitive LivesIn(x: Person, c: City)
define Resident(y: Person) := some c: City, LivesIn(y, c)
define Neighboured(c: Person) := some y: Person, Resident(c) and Resident(y)
hermeneutic classical
enable everyElim
enable impliesElim
enable someIntro
enable andIntro
assume men
assume man
assume resident
premise men: every x: Person, Man(x) implies Mortal(x)
  source "men" at 0..3 in Text "1"
premise man: Man(socrates)
  source "man" at 0..3 in Text "1"
premise resident: some x: City, LivesIn(socrates, x)
  source "lives" at 0..5 in Text "1"
claim dies: Mortal(socrates)
  from men, man
derivation dying of dies
  step all: every x: Person, Man(x) implies Mortal(x) by ground men
  step if: Man(socrates) implies Mortal(socrates) by everyElim all with socrates
  step is: Man(socrates) by ground man
  step dead: Mortal(socrates) by impliesElim if, is
claim neighboured: Neighboured(socrates)
  from resident
derivation twice of neighboured
  step here: Resident(socrates) by ground resident
  step both: Resident(socrates) and Resident(socrates) by andIntro here, here
  step some_one: Neighboured(socrates) by someIntro both with socrates
claim summary: Mortal(socrates) and Resident(socrates)
  from dies, resident
derivation joined of summary
  step dead: Mortal(socrates) by ground dies
  step here: Resident(socrates) by ground resident
  step both: Mortal(socrates) and Resident(socrates) by andIntro dead, here
claim neighbours_die: every x: Person, Resident(x) implies Mortal(x)
  from dies, neighboured
countermodel another of neighbours_die
  thing s: Person
  thing t: Person
  thing a: City
  denotes socrates, s
  fact Mortal(s)
  fact LivesIn(s, a)
  fact LivesIn(t, a)
"#;

fn outcomes(run: &Run) -> Vec<&str> {
    let moves = array(&run.report["moves"]).iter();
    moves.map(|m| m["outcome"].as_str().unwrap()).collect()
}

/// Definitions stand for their formulas, and a claim can rest on verified ones.
#[test]
fn claims_build_on_each_other() {
    let run = source("chain", "Chain", CHAIN);
    let verified = "verified";
    assert_eq!(
        outcomes(&run),
        [verified, verified, verified, "unwarranted_in_scope"],
        "{}",
        run.text
    );
    let moves = array(&run.report["moves"]);
    assert_eq!(
        moves[1]["evidence"][0]["definitions"],
        json!(["Chain.Neighboured", "Chain.Resident"])
    );
    assert_eq!(
        moves[2]["rests_on"],
        json!(["Chain.men", "Chain.man", "Chain.resident"])
    );

    // The first claim loses its support, and only what needs it is left open.
    let broken = CHAIN.replace("impliesElim if, is", "impliesElim is, if");
    let run = source("chain-broken", "Chain", &broken);
    assert_eq!(
        outcomes(&run),
        [
            "rejected_step",
            verified,
            "unresolved",
            "unwarranted_in_scope"
        ]
    );
    let waiting = &run.report["moves"][2]["evidence"][0];
    assert_eq!(waiting["result"], "waiting");
    assert_eq!(waiting["for"], json!(["Chain.dies"]));
}

#[test]
fn a_ground_that_repeats_the_claim_is_pointed_out() {
    let text = CHAIN.replace(
        "claim dies: Mortal(socrates)\n",
        "claim dies: every other: Person, Man(other) implies Mortal(other)\n",
    );
    let start = text.find("  step all").unwrap();
    let step = "  step all: every x: Person, Man(x) implies Mortal(x) by ground men\n";
    let text = format!("{}{step}", &text[..start]);
    let run = source("repeats", "Chain", &text);
    let evidence = &run.only_move()["evidence"][0];
    assert_eq!(evidence["result"], "accepted");
    assert_eq!(evidence["restate_target"], json!(["Chain.men"]));
    assert!(run.text.contains("This says the same as the claim."));
}

#[test]
fn definitions_that_grow_too_large_are_not_checked() {
    let mut text = CHAIN[..CHAIN.find("claim dies").unwrap()].to_owned();
    text += "define D0(x: Person) := Man(x) and Man(x)\n";
    for i in 1..20 {
        let before = i - 1;
        let body = format!("D{before}(x) and D{before}(x)");
        writeln!(text, "define D{i}(x: Person) := {body}").unwrap();
    }
    text += "claim large: D19(socrates)\nderivation proof of large\n  step a: Man(socrates) by ground man\n";
    let run = source("large", "Chain", &text);
    let m = run.only_move();
    assert_eq!(m["outcome"], "unresolved");
    assert_eq!(m["evidence"][0]["result"], "too_large");
}

/// The walkthrough shows what the commands print, and reports are the same each time.
#[test]
fn the_walkthrough_is_current() {
    let blocks: Vec<_> = DEMO
        .split("```text\n")
        .skip(1)
        .map(|block| block.split_once("```").unwrap().0)
        .collect();
    let [with, without] = blocks[..] else {
        panic!("expected two reports");
    };
    assert_eq!(verify("demo-with", "WithExistence").text, with);
    assert_eq!(verify("demo-without", "WithoutExistence").text, without);
}
