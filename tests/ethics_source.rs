//! Checks the saved text of Ethics I and its citations (E9-01).
use serde_json::{Value, json};
use std::{collections::HashSet, process::Command};

const TEXT: &str = include_str!("../fixtures/ethics/source/part-1.txt");
const CITATIONS: &str = include_str!("../fixtures/ethics/source/citations.json");
const ROMAN: [&str; 36] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV",
    "XVI", "XVII", "XVIII", "XIX", "XX", "XXI", "XXII", "XXIII", "XXIV", "XXV", "XXVI", "XXVII",
    "XXVIII", "XXIX", "XXX", "XXXI", "XXXII", "XXXIII", "XXXIV", "XXXV", "XXXVI",
];

struct Passage<'a> {
    locator: &'a str,
    heading: &'a str,
    body: String,
}

fn passages(text: &str) -> Vec<Passage<'_>> {
    let mut found: Vec<Passage> = Vec::new();
    for line in text.lines() {
        if let Some((locator, heading)) =
            line.strip_prefix('[').and_then(|rest| rest.split_once(']'))
        {
            found.push(Passage {
                locator,
                heading: heading.trim(),
                body: String::new(),
            });
        } else {
            let body = &mut found.last_mut().expect("text before a locator").body;
            body.push_str(line);
            body.push('\n');
        }
    }
    found
}

fn index() -> Value {
    serde_json::from_str(CITATIONS).unwrap()
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().map_or(&[], Vec::as_slice)
}

/// Words in `text` that look like a reference to a numbered part of the work.
fn references(text: &str) -> Vec<&str> {
    text.split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|word| {
            let named = [
                "Prop",
                "Props",
                "Def",
                "Deff",
                "Ax",
                "Axiom",
                "Coroll",
                "Corollary",
            ]
            .contains(word);
            named || (!word.is_empty() && word.chars().all(|c| "ivx".contains(c)))
        })
        .collect()
}

/// Everything that is wrong with the record, one message each.
fn problems(text: &str, index: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let texts = passages(text);
    let entries = list(index, "passages");
    let locators: Vec<&str> = entries
        .iter()
        .map(|e| e["locator"].as_str().unwrap())
        .collect();
    let printed: Vec<&str> = texts.iter().map(|p| p.locator).collect();

    for (file, names) in [("citations", &locators), ("text", &printed)] {
        let mut seen = HashSet::new();
        for name in names {
            if !seen.insert(name) {
                problems.push(format!("duplicate locator in the {file}: {name}"));
            }
        }
        let propositions: Vec<&str> = names
            .iter()
            .copied()
            .filter(|name| {
                name.strip_prefix("I P")
                    .is_some_and(|n| n.parse::<u8>().is_ok())
            })
            .collect();
        for n in 1..=36 {
            let name = format!("I P{n}");
            if !propositions.contains(&name.as_str()) {
                problems.push(format!("missing proposition in the {file}: {name}"));
            }
        }
    }
    if locators != printed {
        problems.push("the text and the citations list different passages".into());
    }

    for entry in entries {
        let locator = entry["locator"].as_str().unwrap();
        let known = |target: &Value| locators.contains(&target.as_str().unwrap());
        if entry["kind"] == "proposition" {
            let proved = entries
                .iter()
                .any(|e| e["kind"] == "demonstration" && e["of"] == locator);
            if proved == entry["no_demonstration"].is_string() {
                problems.push(format!("{locator}: demonstration missing or unexplained"));
            }
        }
        if !entry["of"].is_null() && !known(&entry["of"]) {
            problems.push(format!("{locator}: belongs to unknown {}", entry["of"]));
        }
        if !entry["citations"].is_array() {
            problems.push(format!("{locator}: no list of citations"));
        }
        let Some(passage) = texts.iter().find(|p| p.locator == locator) else {
            continue;
        };
        if passage.body.trim().is_empty() {
            problems.push(format!("{locator}: no text"));
        }

        // Take each citation out of the text in turn. No reference may be left.
        let mut rest = passage.body.as_str();
        for citation in list(entry, "citations") {
            let words = citation["printed"].as_str().unwrap();
            let Some((before, after)) = rest.split_once(words) else {
                problems.push(format!("{locator}: \"{words}\" is not in the text"));
                continue;
            };
            for word in references(before) {
                problems.push(format!("{locator}: unaccounted-for reference: {word}"));
            }
            rest = after;
            if list(citation, "to").is_empty() && !citation["elsewhere"].is_string() {
                problems.push(format!("{locator}: \"{words}\" leads nowhere"));
            }
            for target in list(citation, "to").iter().filter(|t| !known(t)) {
                problems.push(format!("{locator}: broken link to {target}"));
            }
        }
        for word in references(rest) {
            problems.push(format!("{locator}: unaccounted-for reference: {word}"));
        }

        for flag in list(entry, "flags") {
            for target in list(flag, "suggested").iter().filter(|t| !known(t)) {
                problems.push(format!("{locator}: broken suggestion {target}"));
            }
            if let Some(words) = flag.get("printed")
                && !list(entry, "citations")
                    .iter()
                    .any(|c| &c["printed"] == words)
            {
                problems.push(format!("{locator}: flag on unknown citation {words}"));
            }
        }
    }
    problems
}

fn entry<'a>(index: &'a mut Value, locator: &str) -> &'a mut Value {
    index["passages"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["locator"] == locator)
        .unwrap()
}

/// Every destination of a passage's citations, in order.
fn grounds(locator: &str) -> Vec<String> {
    list(entry(&mut index(), locator), "citations")
        .iter()
        .flat_map(|c| list(c, "to"))
        .map(|t| t.as_str().unwrap().to_owned())
        .collect()
}

fn body(locator: &str) -> String {
    let all = passages(TEXT);
    let passage = all.iter().find(|p| p.locator == locator).unwrap();
    passage.body.trim().to_owned()
}

#[test]
fn the_record_is_complete() {
    assert_eq!(problems(TEXT, &index()), Vec::<String>::new());
    let headings: Vec<String> = passages(TEXT)
        .iter()
        .filter(|p| p.heading.starts_with("Prop. "))
        .map(|p| p.heading.to_owned())
        .collect();
    assert_eq!(headings, ROMAN.map(|n| format!("Prop. {n}.")));
}

#[test]
fn grounds_can_be_followed_offline() {
    assert_eq!(grounds("I P1 dem"), ["I D3", "I D5"]);
    assert!(body("I D3").starts_with("By substance, I mean that which is in itself"));
    assert!(body("I D5").starts_with("By mode, I mean the modifications of substance"));

    assert_eq!(grounds("I P7 dem"), ["I P6 C"]);
    assert_eq!(
        body("I P6 C"),
        "Hence it follows that a substance cannot be produced by anything external to itself."
    );
    assert_eq!(grounds("I P6 C dem 2"), ["I A4", "I D3"]);

    assert_eq!(grounds("I P11 dem 1"), ["I P7"]);
    assert_eq!(grounds("I P11 dem 2"), ["I P7", "I P2"]);
    assert_eq!(grounds("I P11 dem 3"), ["I A1", "I P7", "I D6"]);
    assert!(body("I P11 dem 1").starts_with("If this be denied"));
    assert!(body("I P11 dem 2").starts_with("Of everything whatsoever a cause or reason"));
    assert!(body("I P11 dem 3").starts_with("The potentiality of non-existence"));
}

#[test]
fn a_missing_proposition_is_detected() {
    let start = TEXT.find("[I P9]").unwrap();
    let end = TEXT.find("[I P10]").unwrap();
    let text = format!("{}{}", &TEXT[..start], &TEXT[end..]);
    let found = problems(&text, &index());
    assert!(found.contains(&"missing proposition in the text: I P9".into()));

    let mut index = index();
    index["passages"]
        .as_array_mut()
        .unwrap()
        .retain(|e| e["locator"] != "I P9");
    // With both gone, the files agree with each other but not with the work.
    assert_eq!(
        problems(&text, &index),
        [
            "missing proposition in the citations: I P9",
            "missing proposition in the text: I P9"
        ]
    );
}

#[test]
fn a_duplicate_demonstration_is_detected() {
    let text = TEXT.replace("[I P11 dem 2]", "[I P11 dem 1]");
    let mut index = index();
    entry(&mut index, "I P11 dem 2")["locator"] = json!("I P11 dem 1");
    let found = problems(&text, &index);
    assert!(found.contains(&"duplicate locator in the text: I P11 dem 1".into()));
    assert!(found.contains(&"duplicate locator in the citations: I P11 dem 1".into()));
}

#[test]
fn a_missing_demonstration_is_detected() {
    let text = TEXT.replace("[I P7 dem]", "[I P7 n]");
    let mut index = index();
    let demonstration = entry(&mut index, "I P7 dem");
    demonstration["locator"] = json!("I P7 n");
    demonstration["kind"] = json!("note");
    assert_eq!(
        problems(&text, &index),
        ["I P7: demonstration missing or unexplained"]
    );
}

#[test]
fn an_unaccounted_for_reference_is_detected() {
    // Dropping any one citation with a number leaves its words in the text.
    let complete = index();
    for (p, passage) in list(&complete, "passages").iter().enumerate() {
        for (c, citation) in list(passage, "citations").iter().enumerate() {
            if references(citation["printed"].as_str().unwrap()).is_empty() {
                continue;
            }
            let mut index = complete.clone();
            index["passages"][p]["citations"]
                .as_array_mut()
                .unwrap()
                .remove(c);
            assert!(
                problems(TEXT, &index)
                    .iter()
                    .any(|m| m.contains("unaccounted-for reference")),
                "{citation} in {}",
                passage["locator"]
            );
        }
    }
}

#[test]
fn a_broken_link_is_detected() {
    let mut index = index();
    entry(&mut index, "I P7 dem")["citations"][0]["to"] = json!(["I P6 C3"]);
    assert_eq!(
        problems(TEXT, &index),
        ["I P7 dem: broken link to \"I P6 C3\""]
    );
}

#[test]
fn quotations_in_the_modules_match_the_text() {
    let mut checked = Vec::new();
    for module in [
        "Ethics.I.Definitions",
        "Ethics.I.Axioms",
        "Ethics.I.Propositions",
        "Ethics.I.Substance",
        "Ethics.I.Existence",
        "Ethics.I.Unity",
    ] {
        let path = format!("fixtures/ethics/{module}.hn");
        for line in std::fs::read_to_string(path).unwrap().lines() {
            let Some(source) = line.trim().strip_prefix("source ") else {
                continue;
            };
            let source: String = serde_json::from_str(source).unwrap();
            let (locator, words) = source.split_once(" — ").unwrap();
            assert!(body(locator).contains(words), "{source}");
            checked.push(locator.to_owned());
        }
    }
    for locator in [
        "I D3",
        "I D5",
        "I A5",
        "I P1",
        "I P6 C dem 2",
        "I P11 dem 3",
        "I P15 dem",
    ] {
        assert!(checked.iter().any(|c| c == locator), "{locator}");
    }
}

#[test]
fn a_recorded_citation_supplies_no_step() {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .args(["check", "fixtures/ethics/Ethics.I.Propositions.hn"])
        .args(["-I", "library"])
        .output()
        .unwrap();
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    // The record leads from P1 to D3 and D5, and P1 is still unsupported.
    assert_eq!(grounds("I P1 dem"), ["I D3", "I D5"]);
    assert_eq!(report["claims"][0]["outcome"], "hermeneutical_leap");
}
