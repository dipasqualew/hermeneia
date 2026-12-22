//! Generates translation packets and runs the examples they teach (E5-02).

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

const EXPECTED: &str = include_str!("../fixtures/translation-packet/expected.orpheus.md");
const LANGUAGE: &str = include_str!("../docs/language.md");
const DIALOGUE: &str = "fixtures/plato/Readings.Dialogue.hn";
const GRAMMAR: &str = "fixtures/nietzsche/Readings.Grammar.hn";
const MOTIVE: &str = "fixtures/three-readings/Readings.Motive.hn";
const LEAP: &str = "hermeneutical_leap";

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

fn packet(reading: &str, options: &[&str]) -> String {
    let (code, out, err) = run(&[&["packet", "--hermeneutic", reading], options].concat());
    assert_eq!((code, err.as_str()), (0, ""), "{reading}");
    out
}

/// Runs a command that prints JSON and succeeds, whatever it warns about.
fn json_from(args: &[&str]) -> Value {
    let (code, out, err) = run(args);
    assert_eq!(code, 0, "{args:?}: {err}");
    serde_json::from_str(&out).unwrap()
}

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// This test's own directory.
fn directory(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("packet")
        .join(name);
    fs::create_dir_all(&path).unwrap();
    path
}

fn write(directory: &Path, name: &str, text: &str) -> String {
    let path = directory.join(name);
    fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

/// The text from `heading` to the next heading of the same level.
fn section<'a>(packet: &'a str, heading: &str) -> &'a str {
    let level = heading.split(' ').next().unwrap();
    let start = packet.find(&format!("\n{heading}")).expect(heading) + 1;
    let rest = &packet[start..];
    let end = rest[1..].find(&format!("\n{level} ")).map(|end| end + 2);
    &rest[..end.unwrap_or(rest.len())]
}

/// The contents of the code blocks of `language`, in order.
fn blocks<'a>(text: &'a str, language: &str) -> Vec<&'a str> {
    text.split(&format!("```{language}\n"))
        .skip(1)
        .map(|rest| rest.split_once("```").unwrap().0)
        .collect()
}

/// Checks that the packet describes the reading as `show --json` does.
fn assert_describes(packet: &str, shown: &Value) {
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let list = |value: &Value, key: Option<&str>| {
        let names: Vec<_> = value
            .as_array()
            .unwrap()
            .iter()
            .map(|item| text(key.map_or(item, |key| &item[key])))
            .collect();
        names.join(", ")
    };
    let note = |indent: &str, note: &Value| {
        note.as_str()
            .map_or(String::new(), |note| format!("{indent}{note}\n"))
    };
    let (id, version) = (text(&shown["id"]), text(&shown["version"]));
    assert!(packet.contains(&format!("\nhermeneutic {id} {version}\n")));

    let mut expected = format!("{id} {version}\n{}", note("  ", &shown["description"]));
    writeln!(expected, "  module: {}", text(&shown["module"])).unwrap();
    writeln!(expected, "  imports: {}", list(&shown["imports"], None)).unwrap();
    if let Some(disabled) = shown.get("disabled_rules") {
        writeln!(expected, "  disabled rules: {}", list(disabled, None)).unwrap();
    }
    expected += "\nvocabulary:\n";
    for predicate in shown["vocabulary"].as_array().unwrap() {
        let roles = list(&predicate["roles"], None);
        writeln!(expected, "  {}({roles})", text(&predicate["name"])).unwrap();
        expected += &note("    ", &predicate["gloss"]);
        writeln!(expected, "    from {}", text(&predicate["module"])).unwrap();
    }
    expected += "\nselected rules:\n";
    for rule in shown["rules"].as_array().unwrap() {
        let pattern = |side: &str| {
            let args = list(&rule[side]["args"], Some("variable"));
            format!("{}({args})", text(&rule[side]["predicate"]))
        };
        let state = if rule["active"] == true {
            ""
        } else {
            " (disabled)"
        };
        writeln!(expected, "  {}{state}", text(&rule["name"])).unwrap();
        writeln!(
            expected,
            "    {} => {}",
            pattern("premise"),
            pattern("conclusion")
        )
        .unwrap();
        writeln!(expected, "    kind: {}", text(&rule["kind"])).unwrap();
        expected += &note("    ", &rule["gloss"]);
        writeln!(expected, "    from {}", text(&rule["module"])).unwrap();
    }
    if let Some(groups) = shown.get("shared_conditions") {
        expected += "\nrules with the same condition:\n";
        for group in groups.as_array().unwrap() {
            writeln!(expected, "  {}", list(group, None)).unwrap();
        }
    }
    assert!(
        packet.contains(&format!("```text\n{expected}```\n")),
        "{expected}"
    );
}

/// The rule or kind of each move, in order.
fn moves(report: &Value) -> Vec<&str> {
    report["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["rule"].as_str().unwrap_or(r["kind"].as_str().unwrap()))
        .collect()
}

#[test]
fn the_packet_is_the_one_recorded() {
    assert_eq!(packet("orpheus", &[]), EXPECTED);
    assert!(!EXPECTED.contains("{{"));
}

#[test]
fn the_packet_agrees_with_show_and_repeats_exactly() {
    for (reading, options) in [
        ("orpheus", &[][..]),
        ("orpheus", &["--disable-rule", "return_condition"]),
        (MOTIVE, &[]),
        (MOTIVE, &["--disable-rule", "fear_of_loss"]),
        ("fixtures/job/Readings.Devotion.hn", &[]),
    ] {
        let first = packet(reading, options);
        assert_eq!(first, packet(reading, options), "{reading}");
        let show = [&["hermeneutics", "show", reading, "--json"], options].concat();
        assert_describes(&first, &json_from(&show));
    }
}

#[test]
fn a_second_directory_serves_imports_and_no_path_is_printed() {
    let far = write(
        &directory("far"),
        "Far.hn",
        "module Far\nimport Stories.BackwardGlance\nreading far 2\n  note \"A fence: ``` and {{header}}\"\nenable return_condition\n",
    );
    let packet = packet(&far, &["-I", "library"]);
    assert!(packet.contains("\n````text\nfar 2\n  A fence: ``` and {{header}}\n  module: Far\n"));
    assert!(packet.contains("```text\nhermeneutic far 2\n```"));
    assert!(!packet.contains("Far.hn"));
}

#[test]
fn the_grammar_is_the_one_documented() {
    assert_eq!(blocks(EXPECTED, "ebnf"), blocks(LANGUAGE, "ebnf"));
}

#[test]
fn the_worked_programs_compile_as_described() {
    let marker = "   marker \"Therefore\"\n";
    let glance = read("fixtures/inference-marker/program.hn");
    let opaque = read("fixtures/opaque/program.hn") + marker;
    for (number, reading, header, passage, program, expected) in [
        (
            1,
            "orpheus",
            "hermeneutic orpheus 1",
            read("fixtures/backward-glance/passage.txt"),
            Some(glance),
            vec!["return_condition", LEAP],
        ),
        (
            2,
            "orpheus",
            "hermeneutic orpheus 1",
            read("fixtures/opaque/passage.txt"),
            Some(opaque),
            vec!["indeterminate", "indeterminate", LEAP],
        ),
        (
            3,
            "orpheus",
            "hermeneutic orpheus 1",
            String::new(),
            None,
            vec![LEAP; 4],
        ),
        (
            4,
            DIALOGUE,
            "hermeneutic dialogue 1",
            read("fixtures/plato/passage.txt"),
            Some(read("fixtures/plato/program.hn")),
            vec![LEAP, "reply_to_question"],
        ),
        (
            5,
            GRAMMAR,
            "hermeneutic grammar 1",
            read("fixtures/nietzsche/passage.txt"),
            Some(read("fixtures/nietzsche/program.hn")),
            vec!["added_subject", LEAP],
        ),
    ] {
        let example = section(EXPECTED, &format!("### Example {number}: "));
        let id = header.split(' ').nth(1).unwrap();
        assert!(example.contains(&format!("\nReading: `{id}` version 1")));
        let shown_passage = blocks(example, "text")[0];
        let shown_program = blocks(example, "hn")[0];
        // The fixtures have no header. Otherwise the packet shows them as they are.
        let body = shown_program
            .strip_prefix(&format!("{header}\n\n"))
            .unwrap();
        if let Some(program) = program {
            assert_eq!(shown_passage.trim_end(), passage.trim_end(), "{number}");
            assert_eq!(body, program, "{number}");
        }

        let path = write(
            &directory("examples"),
            &format!("{number}.hn"),
            shown_program,
        );
        let report = json_from(&["compile", &path, "--hermeneutic", reading]);
        assert_eq!(moves(&report), expected, "{number}");
        for atom in report["atoms"].as_array().unwrap() {
            let source = atom["source"].as_str().unwrap();
            assert!(shown_passage.contains(source), "{number}: {source}");
            for marker in atom["markers"].as_array().unwrap_or(&vec![]) {
                assert!(source.contains(marker.as_str().unwrap()));
            }
            if let Some(span) = atom.get("source_span") {
                let at = |key: &str| usize::try_from(span[key].as_u64().unwrap()).unwrap();
                let words = shown_passage.chars().skip(at("start"));
                let words: String = words.take(at("end") - at("start")).collect();
                assert_eq!(words, source, "{number}");
            }
        }
        if number <= 2 {
            let atoms = report["atoms"].as_array().unwrap();
            assert_eq!(atoms.last().unwrap()["markers"], json!(["Therefore"]));
        }
    }
}

#[test]
fn the_reconstruction_checks_with_and_without_the_proposal() {
    let directory = directory("reconstruction");
    let example = section(EXPECTED, "## A reconstruction, only when asked");
    let modules = blocks(example, "hn");
    assert_eq!(modules.len(), 3);
    let paths: Vec<_> = modules
        .iter()
        .map(|text| {
            let name = text
                .lines()
                .next()
                .unwrap()
                .strip_prefix("module ")
                .unwrap();
            assert!(example.contains(&format!("\n`{name}.hn` ")));
            write(&directory, &format!("{name}.hn"), text)
        })
        .collect();
    let [_, argument, proposal] = &paths[..] else {
        panic!("{paths:?}")
    };

    // The default files do not need the proposal, so checking them without it changes nothing.
    let with_file = json_from(&["check", argument]);
    let with_proposal = json_from(&["check", proposal]);
    fs::remove_file(proposal).unwrap();
    let default = json_from(&["check", argument]);
    assert_eq!(default, with_file);

    let outcomes = |report: &Value| -> Vec<String> {
        let claims = report["claims"].as_array().unwrap();
        claims
            .iter()
            .map(|claim| claim["outcome"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(outcomes(&default), ["verified", LEAP]);
    assert_eq!(outcomes(&with_proposal), ["verified", "verified"]);
    assert_eq!(default["claims"][0], with_proposal["claims"][0]);
    let claim = &with_proposal["claims"][1];
    let warrant = usize::try_from(claim["warrants"][0].as_u64().unwrap()).unwrap();
    assert_eq!(
        claim["facts"][warrant]["rests_on"]["assumptions"],
        json!(["Keeper.WithProposal.TendingIsFaithful"])
    );
}

#[test]
fn an_error_prints_no_packet() {
    let directory = directory("errors");
    let faulty = write(
        &directory,
        "Faulty.hn",
        "module Faulty\nreading faulty 1\nprimitive p(x)\nrule cause r(x): p(x) => q(x)\n",
    );
    let binary = write(&directory, "binary.hn", "");
    fs::write(&binary, b"\xff\xfe").unwrap();
    for (args, code, message) in [
        (
            &["--hermeneutic", &faulty][..],
            1,
            "Faulty:4:1: unbound_name: ",
        ),
        (&["--hermeneutic", &binary], 2, "cannot read "),
        (
            &["--hermeneutic", "missing.hn"],
            2,
            "cannot read missing.hn: ",
        ),
        (
            &["--hermeneutic", "freud"],
            2,
            "unknown hermeneutic `freud`",
        ),
        (
            &["--hermeneutic", "orpheus", "--disable-rule", "return"],
            2,
            "hermeneutic `orpheus` has no rule `return`",
        ),
        (
            &["--hermeneutic", "orpheus", "-I", "library"],
            2,
            "-I needs a reading given as",
        ),
        (&[], 2, "--hermeneutic is required"),
        (&["--hermeneutic"], 2, "--hermeneutic needs a value"),
        (&["orpheus"], 2, "unrecognized argument: orpheus"),
        (
            &["--hermeneutic", "orpheus", "--json"],
            2,
            "unrecognized argument: --json",
        ),
    ] {
        let (actual, out, err) = run(&[&["packet"], args].concat());
        assert_eq!((actual, out.as_str()), (code, ""), "{args:?}: {err}");
        assert!(err.contains(message), "{args:?}: {err}");
    }
}
