//! Checks the ship narrative, where its atoms are in the passage, and the predictions (E10-01).

use std::path::Path;
use std::{env, fs, process};

use hermeneia::compile::{AdjacentForward, compile};
use hermeneia::modules::Library;
use hermeneia::report::{to_json, to_report};
use hermeneia::syntax::{Arg, Program, parse};
use serde_json::Value;

const PASSAGE: &str = include_str!("../fixtures/ship/passage.txt");
const PROGRAM: &str = include_str!("../fixtures/ship/program.hn");
const VOCABULARY: &str = include_str!("../fixtures/ship/Stories.Ship.hn");
const INTENDED: &str = include_str!("../fixtures/ship/intended.md");
const SENTENCES: usize = 11;

/// The locator, text and character offsets of each sentence.
fn sentences(passage: &str) -> Vec<(&str, &str, usize, usize)> {
    let mut start = 0;
    let mut found = Vec::new();
    for line in passage.lines() {
        let (locator, text) = line
            .strip_prefix('[')
            .and_then(|rest| rest.split_once("] "))
            .unwrap_or(("", line));
        let end = start + line.chars().count();
        found.push((locator, text, end - text.chars().count(), end));
        start = end + 1;
    }
    found
}

/// Everything that is wrong with the evidence, one message each.
fn problems(passage: &str, program: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let sentences = sentences(passage);
    let locators: Vec<_> = sentences.iter().map(|s| s.0).collect();
    for n in 1..=SENTENCES {
        let name = format!("S{n}");
        match locators.iter().filter(|l| **l == name).count() {
            0 => problems.push(format!("missing locator {name}")),
            1 => {}
            _ => problems.push(format!("duplicate locator {name}")),
        }
    }
    let expected: Vec<_> = (1..=SENTENCES).map(|n| format!("S{n}")).collect();
    if problems.is_empty() && locators != expected {
        problems.push("the locators are out of order or unknown".into());
    }

    let mut quotations = vec![Vec::new(); sentences.len()];
    let mut previous = 0;
    for atom in parse(program).unwrap().atoms {
        let (Some(source), Some(span)) = (atom.source, atom.source_span) else {
            problems.push(format!("{} has no quotation or no span", atom.id));
            continue;
        };
        let (start, end) = (span.start as usize, span.end as usize);
        let quoted: String = passage.chars().skip(start).take(end - start).collect();
        if quoted != source {
            problems.push(format!("{}: the span does not select its words", atom.id));
        }
        if start < previous {
            problems.push(format!("{} is out of order", atom.id));
        }
        previous = end;
        match sentences.iter().position(|s| s.2 <= start && end <= s.3) {
            Some(i) => quotations[i].push(source),
            None => problems.push(format!("{} is not within one sentence", atom.id)),
        }
    }
    for ((locator, text, ..), quoted) in sentences.iter().zip(quotations) {
        if quoted.join(" ") != *text {
            problems.push(format!("{locator} is not quoted in full"));
        }
    }
    problems
}

fn narration() -> Program {
    parse(PROGRAM).unwrap()
}

fn args(program: &Program, index: usize) -> Vec<&str> {
    program.atoms[index]
        .expression
        .as_plain()
        .map_or(Vec::new(), |plain| {
            plain
                .args
                .iter()
                .map(|arg| match arg {
                    Arg::Constant(text) | Arg::String(text) => text.as_str(),
                })
                .collect()
        })
}

/// The cells of each table row in `intended.md` whose first cell satisfies `wanted`.
fn rows(wanted: impl Fn(&str) -> bool) -> Vec<Vec<&'static str>> {
    INTENDED
        .lines()
        .filter_map(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|row| row.split(" | ").collect::<Vec<_>>())
        .filter(|cells| wanted(cells[0]))
        .collect()
}

#[test]
fn the_passage_can_be_recovered_and_every_atom_located() {
    assert_eq!(problems(PASSAGE, PROGRAM), Vec::<String>::new());
}

#[test]
fn a_faulty_record_is_detected() {
    let has = |passage: &str, program: &str, message: &str| {
        let found = problems(passage, program);
        assert!(found.iter().any(|p| p == message), "{message}: {found:?}");
    };
    has(
        &PASSAGE.replace("[S7] It bore the same name.\n", ""),
        PROGRAM,
        "missing locator S7",
    );
    has(
        &PASSAGE.replace("[S7]", "[S6]"),
        PROGRAM,
        "duplicate locator S6",
    );
    has(
        &PASSAGE.replace("[S7]", "[]"),
        PROGRAM,
        "missing locator S7",
    );
    has(
        &PASSAGE
            .replace("[S7]", "[S0]")
            .replace("[S6]", "[S7]")
            .replace("[S0]", "[S6]"),
        PROGRAM,
        "the locators are out of order or unknown",
    );
    has(
        PASSAGE,
        &PROGRAM.replace("at 5..43", "at 6..43"),
        "A1: the span does not select its words",
    );
    has(
        PASSAGE,
        &PROGRAM.replace(" at 5..43", ""),
        "A1 has no quotation or no span",
    );
    let (before, last) = PROGRAM.split_once("A15 ").unwrap();
    assert_ne!(last, "");
    has(PASSAGE, before, "S11 is not quoted in full");
}

#[test]
fn the_narration_fits_the_vocabulary_and_no_reading_is_built_in() {
    assert!(narration().header.is_none());
    for line in VOCABULARY.lines().filter(|l| !l.is_empty()) {
        let word = line.split_whitespace().next().unwrap();
        assert!(["module", "primitive", "note"].contains(&word), "{line}");
    }

    // A reading that enables nothing, to load the vocabulary.
    let dir = env::temp_dir().join(format!("hermeneia-ship-{}", process::id()));
    fs::create_dir_all(&dir).unwrap();
    let entry = dir.join("Empty.hn");
    fs::write(
        &entry,
        "module Empty\nimport Stories.Ship\nreading empty 1\n",
    )
    .unwrap();
    let ship = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/ship");
    let library = Library::load(&entry, Some(&ship));
    fs::remove_dir_all(&dir).unwrap();

    let reading = library.unwrap_or_else(|e| panic!("{}", e[0].message));
    let reading = reading.reading().unwrap();
    let program = narration();
    let result = compile(&program, &reading, &AdjacentForward);
    let report: Value = serde_json::from_str(&to_json(&to_report(&result, &reading))).unwrap();
    assert_eq!(report["diagnostics"], serde_json::json!([]));
    for (i, relationship) in report["relationships"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let kind = if i == 13 {
            "indeterminate"
        } else {
            "hermeneutical_leap"
        };
        assert_eq!(relationship["kind"], kind, "{relationship}");
    }
}

#[test]
fn the_predictions_cover_every_move_and_name_its_new_participants() {
    let program = narration();
    let moves = rows(|cell| cell.contains(" → "));
    assert_eq!(moves.len(), program.atoms.len() - 1);
    for (i, row) in moves.iter().enumerate() {
        assert_eq!(row[0], format!("A{} → A{}", i + 1, i + 2));
        let known = args(&program, i);
        let new: Vec<_> = args(&program, i + 1)
            .into_iter()
            .filter(|arg| !known.contains(arg))
            .collect();
        let new = if new.is_empty() {
            "–".to_owned()
        } else {
            new.join(", ")
        };
        assert_eq!(row[1].replace('"', ""), new, "{}", row[0]);
    }
}

#[test]
fn the_accounts_are_predicted_to_pick_different_successors() {
    let supported = |column: usize| -> Vec<_> {
        rows(|cell| cell.ends_with(" is Original"))
            .iter()
            .filter(|row| row[column].starts_with("Supported"))
            .map(|row| row[0])
            .collect()
    };
    assert_eq!(supported(1), ["Repaired is Original"]);
    assert_eq!(supported(2), ["Reassembled is Original"]);
}
