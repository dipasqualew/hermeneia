//! Replays the seven checks with one command, and edits copies of them (E14-05).

mod lean_cache;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

const REVIEW: &str = include_str!("../docs/demo/E14.md");
const ENTRIES: [&str; 6] = [
    "aristotle/WithExistence",
    "aristotle/WithoutExistence",
    "aristotle/UniversalNegative",
    "aristotle/ParticularAffirmative",
    "aristotle/ParticularNegative",
    "euthydemus/YourFather",
];

/// A copy of the corpus with only its `.hn` files, so that no reference or expected result is in
/// reach. `out` is made inside it.
struct Corpus(PathBuf);

impl Corpus {
    fn new(test: &str) -> Self {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("corpus")
            .join(test);
        let _ = fs::remove_dir_all(&dir);
        for folder in ["fixtures/aristotle", "fixtures/euthydemus", "library"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
            for file in fs::read_dir(folder).unwrap() {
                let path = file.unwrap().path();
                if path.extension().is_some_and(|e| e == "hn") {
                    fs::copy(&path, dir.join(&path)).unwrap();
                }
            }
        }
        Self(dir)
    }

    /// Replaces a passage that occurs exactly once.
    fn edit(&self, file: &str, from: &str, to: &str) {
        let path = self.0.join("fixtures").join(file);
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches(from).count(), 1, "{from}");
        fs::write(path, text.replace(from, to)).unwrap();
    }

    /// Runs `hermeneia` here. Returns the exit code, stdout and stderr.
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        let output = lean_cache::hermeneia()
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        (
            output.status.code().unwrap(),
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap(),
        )
    }

    fn replay(&self, entries: &[&str], out: &str) -> (i32, String, String) {
        let paths: Vec<_> = entries.iter().map(|e| format!("fixtures/{e}.hn")).collect();
        let mut args = vec!["replay"];
        args.extend(paths.iter().map(String::as_str));
        args.extend(["-I", "library", "-o", out]);
        self.run(&args)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap()
    }

    fn json(&self, file: &str) -> Value {
        serde_json::from_str(&self.read(file)).unwrap()
    }
}

fn array(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

/// Each run's name with its outcomes.
fn outcomes(summary: &Value) -> Vec<(&str, Vec<&str>)> {
    let runs = array(&summary["runs"]).iter();
    runs.map(|run| {
        let moves = array(&run["moves"]).iter();
        let outcomes = moves.map(|m| m["outcome"].as_str().unwrap()).collect();
        (run["name"].as_str().unwrap(), outcomes)
    })
    .collect()
}

/// The text with each full name, such as `A.B.c`, cut to its last part.
fn short(text: &str) -> String {
    let words = text.split(' ').map(|word| {
        let name = word.trim_end_matches('.');
        let start = name.rfind('.').map_or(0, |dot| dot + 1);
        let quote = if start > 0 && word.starts_with('`') {
            "`"
        } else {
            ""
        };
        format!("{quote}{}", &word[start..])
    });
    words.collect::<Vec<_>>().join(" ")
}

/// The outcomes that the editions and the references lead us to expect.
fn expected() -> Vec<&'static str> {
    let read =
        |file: &str| -> Value { serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap() };
    let aristotle = read("fixtures/aristotle/expected.json");
    let plato = read("fixtures/euthydemus/expected.json");
    let cases = array(&aristotle["runs"])
        .iter()
        .chain(array(&plato["moves"]));
    cases
        .map(|case| match case["expected"].as_str().unwrap() {
            "derivation" => "verified",
            "countermodel" => "unwarranted_in_scope",
            other => panic!("{other}"),
        })
        .collect()
}

/// The command in the review, run as it is written.
#[test]
fn the_documented_command_replays_all_seven() {
    let corpus = Corpus::new("documented");
    let block = REVIEW.split("```sh\n").nth(1).unwrap();
    let command = block.split("```").next().unwrap().replace("\\\n", " ");
    let mut words = command.split_whitespace();
    assert_eq!(words.next(), Some("target/debug/hermeneia"));
    let words: Vec<_> = words.collect();
    let out = *words.last().unwrap();
    let (code, stdout, stderr) = corpus.run(&words);
    assert_eq!((code, stderr.as_str()), (0, ""));

    assert!(
        REVIEW.contains(&format!("```text\n{stdout}```")),
        "{stdout}"
    );
    assert_eq!(corpus.read(&format!("{out}/summary.txt")), stdout);
    let summary = corpus.json(&format!("{out}/summary.json"));
    let found: Vec<_> = outcomes(&summary).into_iter().flat_map(|r| r.1).collect();
    assert_eq!(found, expected());
    assert_eq!(
        summary["outcomes"],
        json!({"unwarranted_in_scope": 3, "verified": 4})
    );
}

/// The two formats and the saved obligations of each run say the same.
#[test]
fn both_formats_agree_and_the_obligations_are_kept() {
    let corpus = Corpus::new("formats");
    assert_eq!(corpus.replay(&ENTRIES, "out").0, 0);
    let mut obligations = 0;
    for entry in ENTRIES {
        let folder = format!("out/{}", entry.split('/').nth(1).unwrap());
        let report = corpus.json(&format!("{folder}/report.json"));
        let text = corpus.read(&format!("{folder}/report.txt"));
        let mut page = corpus.read(&format!("{folder}/report.html"));
        let (_, viewed, _) = corpus.run(&["view", &format!("{folder}/report.json")]);
        for m in array(&report["moves"]) {
            let claim = m["claim"].as_str().unwrap().rsplit('.').next().unwrap();
            let outcome = m["outcome"].as_str().unwrap();
            let outcome = outcome.replace('_', " ").to_uppercase();
            assert!(text.contains(&format!("Claim {claim}: {outcome}")));
            let evidence = &m["evidence"][0];
            assert_eq!(evidence["name"], m["settled_by"]);
            let file = evidence["obligation"]["file"].as_str().unwrap();
            assert!(text.contains(&format!("Lean file: {file}")));
            let lean = corpus.read(&format!("{folder}/obligations/{file}"));
            assert_ne!(array(&evidence["obligation"]["map"]).len(), 0);
            // It imports the checker and nothing else.
            let imports = lean.lines().filter(|l| l.contains("import"));
            assert_eq!(imports.collect::<Vec<_>>(), ["import Hermeneia.Check"]);
            obligations += 1;
            // Only the page saved with the files links to them.
            let name = format!("<code>{file}</code>");
            let link = format!("<a href=\"./obligations/{file}\">{name}</a>");
            assert!(page.contains(&link));
            page = page.replace(&link, &name);
        }
        assert_eq!(page, viewed);
    }
    assert_eq!(obligations, 7);
}

/// One binary, three states of the source. Only the run whose source changed is affected, and
/// undoing the edit restores every byte.
#[test]
fn editing_a_premise_or_a_rule_changes_the_outcome_and_undoing_it_restores_it() {
    let corpus = Corpus::new("edits");
    let entries = [ENTRIES[2], ENTRIES[4], ENTRIES[5]];
    let replay = |out: &str| {
        assert_eq!(corpus.replay(&entries, out).0, 0);
        corpus.json(&format!("{out}/summary.json"))
    };
    let first = replay("first");
    let (yes, gap) = ("verified", "unwarranted_in_scope");
    let original = [
        ("UniversalNegative", vec![yes]),
        ("ParticularNegative", vec![gap]),
        ("YourFather", vec![yes, gap]),
    ];
    assert_eq!(outcomes(&first), original);

    let edits = [
        // Premises. The first no longer says what the derivation cites. The second is false in
        // the countermodel, where every man is an animal.
        (
            "aristotle/Aristotle.UniversalNegative.hn",
            "premise no_B_is_A: not some x: Thing, B(x) and A(x)",
            "premise no_B_is_A: not some x: Thing, B(x) and not A(x)",
            0,
            vec!["rejected_step"],
            "mismatch",
        ),
        (
            "aristotle/Aristotle.ParticularNegative.hn",
            "premise some_B_is_not_A: some x: Thing, B(x) and not A(x)",
            "premise some_B_is_not_A: some x: Thing, A(x) and not B(x)",
            1,
            vec!["unresolved"],
            "ground_false",
        ),
        // Cited rules. One is the wrong rule, and the other is not enabled.
        (
            "euthydemus/YourFather.hn",
            "by andElimRight a_puppy",
            "by andElimLeft a_puppy",
            2,
            vec!["rejected_step", gap],
            "mismatch",
        ),
        (
            "aristotle/UniversalNegative.hn",
            "enable notIntro\n",
            "",
            0,
            vec!["rejected_step"],
            "rule_not_enabled",
        ),
    ];
    for (i, (file, from, to, run, changed, code)) in edits.into_iter().enumerate() {
        corpus.edit(file, from, to);
        let out = format!("edit-{i}");
        let summary = replay(&out);
        let mut wanted = original.clone();
        wanted[run].1 = changed;
        assert_eq!(outcomes(&summary), wanted, "{file}");
        let folder = format!("{out}/{}", original[run].0);
        let report = corpus.json(&format!("{folder}/report.json"));
        let problem = &report["moves"][0]["evidence"][0]["problem"];
        assert_eq!(problem["code"], code, "{problem}");
        let text = corpus.read(&format!("{folder}/report.txt"));
        // The text leaves the module out of a name.
        let message = short(problem["message"].as_str().unwrap());
        assert!(text.contains(&message), "{message}");
        let original_path = Path::new("fixtures").join(file);
        fs::copy(&original_path, corpus.0.join(&original_path)).unwrap();
    }

    assert_eq!(replay("last"), first);
    for (name, _) in original {
        for file in ["report.json", "report.txt", "report.html"] {
            let [before, after] =
                ["first", "last"].map(|out| corpus.read(&format!("{out}/{name}/{file}")));
            assert_eq!(before, after, "{name} {file}");
        }
    }
}

#[test]
fn a_faulty_entry_does_not_stop_the_others() {
    let corpus = Corpus::new("faulty");
    corpus.edit(
        "euthydemus/YourFather.hn",
        "assume dog_is_yours",
        "assume cat",
    );
    let (code, stdout, stderr) = corpus.replay(&[ENTRIES[5], ENTRIES[4]], "out");
    assert_eq!(code, 1);
    assert!(stderr.contains("unbound_name"), "{stderr}");
    assert!(stdout.starts_with("YourFather (declaration_error)\n"));
    assert!(stdout.ends_with("unwarranted_in_scope: 1\nentries with a failure: 1\n"));
    let summary = corpus.json("out/summary.json");
    assert_eq!(summary["failed"], 1);
    assert_eq!(
        outcomes(&summary),
        [
            ("YourFather", vec![]),
            ("ParticularNegative", vec!["unwarranted_in_scope"])
        ]
    );
    assert!(
        corpus
            .read("out/YourFather/report.txt")
            .starts_with("No claim was judged.")
    );
}

#[test]
fn results_never_mix_with_others() {
    let corpus = Corpus::new("mix");
    fs::create_dir(corpus.0.join("used")).unwrap();
    fs::write(corpus.0.join("used/notes.txt"), "mine").unwrap();
    for (entries, out, message) in [
        (vec![ENTRIES[0]], "used", "used is not empty"),
        (
            vec![ENTRIES[0], ENTRIES[0]],
            "twice",
            "two entries are called WithExistence",
        ),
        (vec![], "none", "ENTRY.hn is required"),
    ] {
        let (code, stdout, stderr) = corpus.replay(&entries, out);
        assert_eq!((code, stdout.as_str()), (2, ""));
        assert!(stderr.contains(message), "{stderr}");
    }
    assert_eq!(corpus.read("used/notes.txt"), "mine");
    assert_eq!(fs::read_dir(corpus.0.join("used")).unwrap().count(), 1);
    assert!(!corpus.0.join("twice").exists());
    let (code, _, stderr) = corpus.run(&["replay", "fixtures/aristotle/WithExistence.hn"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("-o DIR"));
}
