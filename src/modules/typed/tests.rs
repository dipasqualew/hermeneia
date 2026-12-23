use std::fmt::Write as _;

use super::*;

const TERMS: &str = "typed module Terms
edition Study
  passage \"passage.txt\"
type Person
type Book
subject diotima: Person
primitive Reads(x: Person, y: Book)
primitive Learned(x: Person)
primitive Ensouled(x: Person)
  only_under dialectical
define Studious(x: Person) := some y: Book, Reads(x, y)
define Alive(x: Person) := Ensouled(x)
define Living(x: Person) := not not Alive(x)
premise readers: every x: Person, Studious(x) implies Learned(x)
  source \"Readers are learned.\" at 0..20 in Study \"1\"";

fn load(body: &str) -> Result<Reconstruction, Vec<Diagnostic>> {
    let text = format!("typed module Work\nimport Terms\nhermeneutic classical\n{body}");
    Reconstruction::from_source("Work.hn", &text, |name| match name {
        "Terms" => Ok(TERMS.to_owned()),
        "Loop" => Ok("typed module Loop\nimport Work".to_owned()),
        "Later" => Ok(
            "typed module Later\nimport Terms\nimport Middle\nclaim after: Learned(diotima)"
                .to_owned(),
        ),
        "Middle" => {
            Ok("typed module Middle\nimport Terms\nclaim before: Learned(diotima)".to_owned())
        }
        "Hidden" => Ok(
            "typed module Hidden\nimport Terms\ndefine Wise(x: Person) := Learned(x)".to_owned(),
        ),
        "Through" => Ok("typed module Through\nimport Hidden".to_owned()),
        "Untyped" => Ok("module Untyped".to_owned()),
        _ => Err(std::io::ErrorKind::NotFound.into()),
    })
}

/// The formula of a claim with this statement.
fn formula(text: &str) -> Formula {
    let library = load(&format!("claim c: {text}")).unwrap();
    let mut declarations = library.modules.into_iter().flat_map(|m| m.declarations);
    match declarations.find(|d| d.name == "Work.c").unwrap().role {
        Role::Claim { formula, .. } => formula,
        _ => unreachable!(),
    }
}

type Case<'a> = (&'a str, &'static str, usize);

fn rejects(cases: &[Case]) {
    for (source, code, line) in cases {
        let errors = load(source).expect_err(source);
        assert_eq!(errors[0].code, *code, "{source}: {}", errors[0].message);
        assert_eq!(errors[0].location.span.line, *line, "{source}");
    }
}

fn steps(lines: &str) -> String {
    format!("claim c: Learned(diotima)\nderivation d of c\n{lines}")
}

fn model(lines: &str) -> String {
    format!("claim c: Learned(diotima)\ncountermodel m of c\n{lines}")
}

#[test]
fn malformed_lines_and_unknown_names_are_located() {
    rejects(&[
        // Syntax
        ("claim c: every x Person, Learned(x)", "syntax_error", 4),
        ("claim c: Learned(diotima) and", "syntax_error", 4),
        (
            "claim c: Learned(diotima) Learned(diotima)",
            "syntax_error",
            4,
        ),
        ("claim c: Learned(diotima); #eval 1", "syntax_error", 4),
        ("claim every: Learned(diotima)", "syntax_error", 4),
        ("  note \"orphan\"", "syntax_error", 4),
        ("type T\n  from readers", "syntax_error", 5),
        (
            "commitment c: Learned(diotima)\n  source \"x\" at 0..1 in Study \"1\"",
            "syntax_error",
            5,
        ),
        (
            "type T\n  source \"x\" at 1..1 in Study \"1\"",
            "syntax_error",
            5,
        ),
        ("hermeneutic classical", "syntax_error", 4),
        ("import Untyped", "syntax_error", 1),
        // Names
        ("import Missing", "missing_import", 4),
        ("import Loop", "circular_import", 2),
        ("claim c: Wise(diotima)", "unbound_name", 4),
        ("import Through\nclaim c: Wise(diotima)", "unbound_name", 5),
        (
            "import Through\nclaim c: Hidden.Wise(diotima)",
            "unbound_name",
            5,
        ),
        ("claim c: Learned(x)", "unbound_name", 4),
        ("type T\ntype T", "duplicate_name", 5),
        (
            "primitive Learned(x: Person)\nclaim c: Learned(diotima)",
            "ambiguous_name",
            5,
        ),
        ("premise p: Learned(diotima)", "missing_source", 4),
    ]);
}

#[test]
fn wrong_types_restricted_senses_and_bad_selections_are_told_apart() {
    rejects(&[
        // Kinds and types
        ("claim c: diotima(diotima)", "expected_predicate", 4),
        ("claim c: Learned(Person)", "expected_subject", 4),
        ("claim c: every x: diotima, Learned(x)", "expected_type", 4),
        (
            "type T\n  source \"x\" at 0..1 in Person \"1\"",
            "expected_edition",
            5,
        ),
        ("claim c: Reads(diotima)", "arity", 4),
        ("claim c: Reads(diotima, diotima)", "type_mismatch", 4),
        ("claim c: every x: Book, Learned(x)", "type_mismatch", 4),
        (
            "claim c: every x: Person, some x: Book, Learned(x)",
            "duplicate_variable",
            4,
        ),
        ("primitive P(x: Person, x: Book)", "duplicate_variable", 4),
        // Permission
        ("claim c: Ensouled(diotima)", "restricted_sense", 4),
        ("claim c: Terms.Living(diotima)", "restricted_sense", 4),
        (
            "define Mine(x: Person) := Living(x)\nclaim c: Mine(diotima)",
            "restricted_sense",
            5,
        ),
        (
            &model("  thing a: Person\n  fact Ensouled(a)"),
            "restricted_sense",
            7,
        ),
        // Selection
        ("enable excludedMiddle", "unknown_rule", 4),
        ("enable andIntro\nenable andIntro", "duplicate_selection", 5),
        (
            "claim c: Learned(diotima)\nassume c",
            "invalid_selection",
            5,
        ),
        (
            "assume readers\nassume Terms.readers",
            "duplicate_selection",
            5,
        ),
    ]);
}

#[test]
fn circular_and_forward_justifications_are_rejected() {
    rejects(&[
        // Order
        (
            "claim c: Learned(diotima)\n  from c",
            "circular_justification",
            5,
        ),
        (
            "claim c: Learned(diotima)\n  from d\nclaim d: Learned(diotima)\n  from c",
            "circular_justification",
            5,
        ),
        (
            "claim c: Learned(diotima)\nclaim d: Learned(diotima)\n  from c\nderivation e of c\n  adds d",
            "circular_justification",
            6,
        ),
        (
            &steps("  step s: Learned(diotima) by ground c"),
            "circular_justification",
            6,
        ),
        (
            "define P(x: Person) := Q(x)\ndefine Q(x: Person) := P(x)",
            "circular_justification",
            4,
        ),
        (
            "claim c: Learned(diotima)\n  from d\nclaim d: Learned(diotima)",
            "forward_reference",
            5,
        ),
        (
            "import Middle\nimport Later\nderivation d of before\n  adds after",
            "forward_reference",
            7,
        ),
        (
            "claim c: Learned(diotima)\n  from Learned",
            "invalid_ground",
            5,
        ),
    ]);
}

#[test]
fn malformed_evidence_is_located() {
    rejects(&[
        // Evidence
        ("derivation d of readers", "expected_claim", 4),
        (
            &steps("  step s: Learned(diotima) by magic s"),
            "unknown_rule",
            6,
        ),
        (
            &steps(
                "  step s: Learned(diotima) by suppose\n  step t: Learned(diotima) by impliesElim s",
            ),
            "wrong_application",
            7,
        ),
        (
            &steps(
                "  step s: Learned(diotima) by suppose\n  step t: Learned(diotima) by everyElim s",
            ),
            "wrong_application",
            7,
        ),
        (
            &steps(
                "  step s: Learned(diotima) by everyElim t with diotima\n  step t: Learned(diotima) by suppose",
            ),
            "forward_reference",
            6,
        ),
        (
            &steps("  step s: Learned(diotima) by everyElim t with diotima"),
            "unbound_name",
            6,
        ),
        (
            &steps("  step s: Learned(diotima) by suppose\n  step s: Learned(diotima) by suppose"),
            "duplicate_name",
            7,
        ),
        (&steps("  step s: Learned(w) by suppose"), "unbound_name", 6),
        (&model("  fact Learned(a)"), "unbound_name", 6),
        (
            &model("  thing a: Book\n  fact Learned(a)"),
            "type_mismatch",
            7,
        ),
        (
            &model("  thing a: Book\n  denotes diotima, a"),
            "type_mismatch",
            7,
        ),
        (
            &model("  thing a: Person\n  fact Studious(a)"),
            "expected_primitive",
            7,
        ),
    ]);
}

#[test]
fn an_entry_needs_a_hermeneutic_that_exists() {
    for (body, code, line) in [
        ("type T", "missing_hermeneutic", 1),
        ("enable andIntro", "missing_hermeneutic", 2),
        ("hermeneutic dialectical", "unknown_hermeneutic", 2),
    ] {
        let text = format!("typed module Work\n{body}");
        let read = |_: &str| Err(std::io::ErrorKind::NotFound.into());
        let errors = Reconstruction::from_source("Work.hn", &text, read).unwrap_err();
        assert_eq!((errors[0].code, errors[0].location.span.line), (code, line));
    }
}

#[test]
fn connectives_have_an_order_and_quantifiers_reach_to_the_end() {
    let l = "Learned(diotima)";
    for (text, same) in [
        (
            format!("{l} and {l} implies {l}"),
            format!("({l} and {l}) implies {l}"),
        ),
        (
            format!("{l} implies {l} implies {l}"),
            format!("{l} implies ({l} implies {l})"),
        ),
        (
            format!("{l} and {l} and {l}"),
            format!("({l} and {l}) and {l}"),
        ),
        (format!("not {l} and {l}"), format!("(not {l}) and {l}")),
        (
            format!("{l} and every x: Person, Learned(x) implies {l}"),
            format!("{l} and (every x: Person, (Learned(x) implies {l}))"),
        ),
    ] {
        assert_eq!(formula(&text), formula(&same), "{text}");
    }
    assert_ne!(
        formula(&format!("not ({l} and {l})")),
        formula(&format!("not {l} and {l}"))
    );
}

#[test]
fn deep_formulas_are_refused_and_never_overflow_the_stack() {
    let l = "Learned(diotima)";
    assert!(load(&format!("claim c: {}{l}", "not ".repeat(31))).is_ok());
    for text in [
        format!("{}{l}", "not ".repeat(100_000)),
        format!("{}{l}{}", "(".repeat(100_000), ")".repeat(100_000)),
        format!("{l}{}", format!(" and {l}").repeat(100_000)),
        format!("{l}{}", format!(" implies {l}").repeat(100_000)),
    ] {
        let error = &load(&format!("claim c: {text}")).unwrap_err()[0];
        assert_eq!(error.code, "syntax_error");
        assert!(error.message.contains("32 deep"), "{}", error.message);
    }
}

#[test]
fn a_name_has_the_nearest_meaning() {
    let library = load(
        "claim c: Learned(diotima)\nderivation d of c\n  witness w: Person\n  \
         step s: Learned(w) by suppose\n  step t: some x: Person, Learned(x) by someIntro s with w",
    )
    .unwrap();
    let json = serde_json::to_value(&library.modules.last().unwrap().declarations).unwrap();
    assert_eq!(
        json[0]["formula"]["holds"]["args"][0],
        serde_json::json!({"subject": "Terms.diotima"})
    );
    let steps = &json[1]["steps"];
    let witness = serde_json::json!({"witness": "w"});
    assert_eq!(steps[0]["concludes"]["holds"]["args"][0], witness);
    assert_eq!(steps[1]["reason"]["subject"], witness);
}

#[test]
fn a_restricted_sense_can_be_imported_and_left_unused() {
    let library = load("define Mine(x: Person) := Living(x)").unwrap();
    assert!(library.moves.is_empty());
}

#[test]
fn a_move_can_cite_several_earlier_grounds_across_modules() {
    let mut body = "import Middle\ncommitment studies: Studious(diotima)\n".to_owned();
    for i in 0..3 {
        writeln!(body, "claim aside{i}: Learned(diotima)").unwrap();
    }
    body += "claim c: Learned(diotima)\n  from readers, before, aside0\n\
             derivation d of c\n  adds studies\nassume readers";
    let library = load(&body).unwrap();
    assert_eq!(library.assumed, ["Terms.readers"]);
    let c = library.moves.iter().find(|m| m.claim == "Work.c").unwrap();
    let grounds = |grounds: &[Ground]| -> Vec<_> {
        grounds
            .iter()
            .map(|g| (g.name.clone(), g.role, g.standing))
            .collect()
    };
    assert_eq!(
        grounds(&c.from),
        [
            ("Terms.readers".into(), "premise", Standing::Assumed),
            ("Middle.before".into(), "claim", Standing::Claimed),
            ("Work.aside0".into(), "claim", Standing::Claimed),
        ]
    );
    // Offering a commitment does not assume it.
    assert_eq!(
        grounds(&c.evidence[0].adds),
        [("Work.studies".into(), "commitment", Standing::NotAssumed)]
    );
}

#[test]
fn only_the_entry_selects() {
    let entry = "typed module Entry\nimport Work\nhermeneutic classical\nenable someElim";
    let work =
        "typed module Work\nimport Terms\nhermeneutic classical\nenable andIntro\nassume readers";
    let library = Reconstruction::from_source("Entry.hn", entry, |name| {
        Ok(if name == "Work" { work } else { TERMS }.to_owned())
    })
    .unwrap();
    assert_eq!(library.enabled_rules, ["someElim"]);
    assert_eq!(library.assumed, [""; 0]);
}

/// Rust checks the shape of an application before Lean sees it, so the two lists must agree.
#[test]
fn the_rules_are_those_of_the_lean_checker() {
    let lean = include_str!("../../../lean/Hermeneia/Classical.lean");
    let (_, rest) = lean.split_once("inductive Rule where\n").unwrap();
    let (rules, _) = rest.split_once("deriving").unwrap();
    let rules: Vec<_> = rules
        .lines()
        .map(|line| line.trim().trim_start_matches("| "))
        .collect();
    let known: Vec<_> = CLASSICAL.rules.iter().map(|rule| rule.name).collect();
    assert_eq!(known, rules);
}
