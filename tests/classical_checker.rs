//! Gives obligations directly to the Lean checker of the classical fragment (E13-02).
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

const WITH: &str = include_str!("lean/WithExistence.lean");
const WITHOUT: &str = include_str!("lean/WithoutExistence.lean");
const READER: &str = include_str!("lean/Reader.lean");
const REFERENCE: &str = include_str!("../fixtures/aristotle/reference/Conversion.lean");
const LIBRARY: [(&str, &str); 2] = [
    (
        "Classical",
        include_str!("../lean/Hermeneia/Classical.lean"),
    ),
    ("Check", include_str!("../lean/Hermeneia/Check.lean")),
];

/// Runs the pinned Lean. Returns its exit code, stdout and stderr.
fn lean(library: &Path, args: &[&str]) -> (i32, String, String) {
    let output = Command::new("lean")
        // The `lean-toolchain` file here selects the version.
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("LEAN_PATH", library)
        .args(args)
        .output()
        .expect("cannot run `lean`: see Setup in README.md");
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// The folder with the compiled checker, and the reference that no obligation may import.
fn library() -> &'static Path {
    static LIBRARY_PATH: OnceLock<PathBuf> = OnceLock::new();
    LIBRARY_PATH.get_or_init(|| {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("classical_checker");
        fs::create_dir_all(folder.join("Hermeneia")).unwrap();
        let sources = LIBRARY
            .map(|(name, _)| ("lean", format!("Hermeneia/{name}")))
            .into_iter()
            .chain([("fixtures/aristotle/reference", "Conversion".to_owned())]);
        for (root, module) in sources {
            let olean = folder.join(format!("{module}.olean"));
            let source = format!("{root}/{module}.lean");
            let strict = "-DwarningAsError=true";
            let args = [strict, "-R", root, "-o", olean.to_str().unwrap(), &source];
            let (code, printed, errors) = lean(&folder, &args);
            assert_eq!(code, 0, "{printed}{errors}");
        }
        folder
    })
}

/// What Lean printed for an obligation, and the audit of it: the verdict, or why there is none.
struct Outcome {
    printed: String,
    audit: Result<String, String>,
}

fn judge(name: &str, source: &str) -> Outcome {
    let library = library();
    let folder = library.join("obligations");
    fs::create_dir_all(&folder).unwrap();
    let file = folder.join(format!("{name}.lean"));
    let olean = folder.join(format!("{name}.olean"));
    fs::write(&file, source).unwrap();
    // A result of an earlier run must not pass for this one.
    if olean.exists() {
        fs::remove_file(&olean).unwrap();
    }
    let [file, root, olean] = [&file, &folder, &olean].map(|path| path.to_str().unwrap());
    let (_, printed, errors) = lean(library, &["-R", root, "-o", olean, file]);
    let (code, verdict, reason) = lean(library, &["--run", "lean/Hermeneia/Audit.lean", olean]);
    let audit = match code {
        0 => Ok(verdict.trim().to_owned()),
        1 | 2 => Err(reason),
        _ => panic!("{verdict}{reason}"),
    };
    Outcome {
        printed: printed + &errors,
        audit,
    }
}

/// `source` with each passage replaced. Each must occur exactly once.
fn altered(source: &str, changes: &[(&str, &str)]) -> String {
    let mut source = source.to_owned();
    for (from, to) in changes {
        assert_eq!(source.matches(from).count(), 1, "{from}");
        source = source.replace(from, to);
    }
    source
}

#[track_caller]
fn accepts(name: &str, source: &str, verdict: &str) {
    let outcome = judge(name, source);
    assert_eq!(outcome.audit.as_deref(), Ok(verdict), "{}", outcome.printed);
}

/// The checker gives this reason, and there is no verdict.
#[track_caller]
fn rejects(name: &str, source: &str, changes: &[(&str, &str)], reason: &str) {
    let outcome = judge(name, &altered(source, changes));
    let expected = format!("Except.error (Hermeneia.Problem.{reason}");
    let printed: Vec<&str> = outcome.printed.split_whitespace().collect();
    let printed = printed.join(" ");
    assert!(printed.contains(&expected), "{name}: {printed}");
    assert!(outcome.audit.is_err(), "{name}");
}

/// Lean compiles the file without an error, but the audit refuses it for this reason.
#[track_caller]
fn audit_rejects(name: &str, source: &str, reason: &str) {
    let outcome = judge(name, source);
    assert!(!outcome.printed.contains("error"), "{}", outcome.printed);
    let refusal = outcome.audit.unwrap_err();
    assert!(refusal.starts_with("rejected: "), "{name}: {refusal}");
    assert!(refusal.contains(reason), "{name}: {refusal}");
}

const WITH_PROOF: &str = "Move.derivable evidence (by decide +kernel)";
const WITHOUT_PROOF: &str = "Move.unwarranted evidence (by decide +kernel)";

#[test]
fn the_pair_checks() {
    accepts("with", WITH, "derivable");
    accepts("without", WITHOUT, "unwarranted");

    // Only the grounds differ between the two moves.
    let statement = |source: &str| {
        let start = source.find("def move").unwrap();
        let end = source.find("def evidence").unwrap();
        source[start..end].to_owned()
    };
    let existence = ",\n    ⟨\"some_B_exists\", .some \"Thing\" (B (.bound 0))⟩";
    let removed = altered(
        &statement(WITH),
        &[(existence, ""), (", \"some_B_exists\"", "")],
    );
    assert_eq!(removed, statement(WITHOUT));
}

#[test]
fn unrelated_arguments_check() {
    let renamed = WITH
        .replace("Aristotle.A", "Harbour.Afloat")
        .replace("Aristotle.B", "Harbour.Ship")
        .replace("\"Thing\"", "\"Vessel\"");
    accepts("renamed", &renamed, "derivable");
    accepts("reader", READER, "derivable");

    // Without the second ground, nobody need read anything.
    let start = READER.find("def evidence").unwrap();
    let nobody_reads = altered(&READER[..start], &[(", \"diotima_reads\"]", "]")])
        + "def evidence : Countermodel where
  things := [(\"Person\", [\"p\"]), (\"Book\", [\"k\"])]
  subjects := [(\"diotima\", \"p\")]
  facts := []
theorem verdict : move.Unwarranted := Move.unwarranted evidence (by decide +kernel)
";
    accepts("nobody_reads", &nobody_reads, "unwarranted");
}

#[test]
fn a_wrong_witness_fails() {
    let another = "⟨\"c\", \"Thing\"⟩";
    rejects(
        "witness_claimed",
        WITH,
        &[(
            ".someIntro \"both\" b",
            &format!(".someIntro \"both\" {another}"),
        )],
        "mismatch \"some_A_is_B\"",
    );
    rejects(
        "witness_applied",
        WITH,
        &[(
            ".everyElim \"every\" b",
            &format!(".everyElim \"every\" {another}"),
        )],
        "mismatch \"if_b\"",
    );
    rejects(
        "witness_type",
        READER,
        &[(".everyElim \"she\" book", ".everyElim \"she\" diotima")],
        "wrongType \"she_and_it\" \"Book\" \"Person\"",
    );
    // The witness may not leave the step that introduces it, or be a thing that a ground describes.
    rejects(
        "witness_escapes",
        WITH,
        &[
            (
                "⟨\"converts\", .some \"Thing\" (.and (A (.bound 0)) (B (.bound 0)))",
                "⟨\"converts\", A (.subject b)",
            ),
            ("\"b_is_B\" \"some_A_is_B\"", "\"b_is_B\" \"b_is_A\""),
        ],
        "witnessNotFresh \"converts\"",
    );
    // Some B exists and `b` is A, but the B that exists need not be `b`.
    rejects(
        "witness_known",
        WITH,
        &[
            ("subjects := []", "subjects := [b]"),
            (
                "  available := [",
                "  available := [\n    ⟨\"b_given\", A (.subject b)⟩,",
            ),
            ("cites := [", "cites := [\"b_given\", "),
            (".impliesElim \"if_b\" \"b_is_B\"", ".ground \"b_given\""),
        ],
        "witnessNotFresh \"converts\"",
    );
}

#[test]
fn an_unavailable_ground_or_step_fails() {
    rejects(
        "uncited",
        WITH,
        &[(", \"some_B_exists\"]", "]")],
        "groundNotCited \"exists\" \"some_B_exists\"",
    );
    rejects(
        "undeclared",
        WITH,
        &[(".ground \"some_B_exists\"", ".ground \"some_A_exists\"")],
        "unknownGround \"some_A_exists\"",
    );
    rejects(
        "supports_itself",
        WITH,
        &[("\"if_b\" \"b_is_B\"", "\"if_b\" \"b_is_A\"")],
        "stepNotAvailable \"b_is_A\" \"b_is_A\"",
    );
    rejects(
        "supported_by_a_later_step",
        WITH,
        &[("\"b_is_A\" \"b_is_B\"⟩", "\"b_is_A\" \"converts\"⟩")],
        "stepNotAvailable \"both\" \"converts\"",
    );
}

#[test]
fn a_supposition_is_no_ground() {
    let start = WITH.find("def evidence").unwrap();
    let target = ".some \"Thing\" (.and (A (.bound 0)) (B (.bound 0)))";
    let supposed = format!(
        "{}def evidence : List Step := [⟨\"wish\", {target}, .suppose⟩]\n{}",
        &WITH[..start],
        &WITH[WITH.find("#eval").unwrap()..]
    );
    rejects(
        "supposed",
        &supposed,
        &[],
        "assumptionNotDischarged \"wish\"",
    );
}

#[test]
fn a_proof_of_something_else_fails() {
    let existence = ".some \"Thing\" (B (.bound 0)), .ground";
    rejects(
        "misquoted_ground",
        WITH,
        &[(existence, ".some \"Thing\" (A (.bound 0)), .ground")],
        "mismatch \"exists\"",
    );
    rejects(
        "other_target",
        WITH,
        &[(
            "target := .some \"Thing\" (.and (A (.bound 0)) (B (.bound 0)))",
            "target := .some \"Thing\" (.and (B (.bound 0)) (A (.bound 0)))",
        )],
        "wrongConclusion \"converts\"",
    );
    rejects(
        "unbound_variable",
        WITH,
        &[(
            "target := .some \"Thing\" (.and (A (.bound 0)) (B (.bound 0)))",
            "target := .some \"Thing\" (.and (A (.bound 0)) (B (.bound 1)))",
        )],
        "illTyped \"target\"",
    );
}

/// Lean can prove that the conclusion follows. That does not enable the rule.
#[test]
fn a_disabled_rule_fails_even_if_lean_proves_the_conclusion() {
    let disabled = (
        ".everyElim, .someIntro, .someElim]",
        ".everyElim, .someElim]",
    );
    rejects(
        "disabled_rule",
        WITH,
        &[disabled],
        "ruleNotEnabled \"some_A_is_B\" (Hermeneia.Rule.someIntro)",
    );
    let anyway = "theorem verdict : Follows move.premises move.target :=
  (Move.derivable (m := { move with rules := .someIntro :: move.rules }) evidence
    (by decide +kernel)).2.sound";
    let theorem = &WITH[WITH.find("theorem verdict").unwrap()..];
    audit_rejects(
        "proved_anyway",
        &altered(
            WITH,
            &[disabled, (theorem, anyway), ("#eval move", "-- move")],
        ),
        "not a judgement about `move`",
    );
}

#[test]
fn a_bad_countermodel_fails() {
    // The commitment that nothing is B falsifies.
    let universal = "(A (.bound 0)))⟩]";
    rejects(
        "existence_added",
        WITHOUT,
        &[
            (
                universal,
                "(A (.bound 0)))⟩,\n    ⟨\"some_B_exists\", .some \"Thing\" (B (.bound 0))⟩]",
            ),
            (
                "[\"every_B_is_A\"]",
                "[\"every_B_is_A\", \"some_B_exists\"]",
            ),
        ],
        "groundFalse \"some_B_exists\"",
    );
    let facts = "facts := [(\"Aristotle.A\", [\"a\"])]";
    for (name, replacement, reason) in [
        (
            "universal_false",
            "facts := [(\"Aristotle.B\", [\"a\"])]",
            "groundFalse \"every_B_is_A\"",
        ),
        (
            "target_true",
            "facts := [(\"Aristotle.A\", [\"a\"]), (\"Aristotle.B\", [\"a\"])]",
            "targetTrue",
        ),
        (
            "undeclared_predicate",
            "facts := [(\"Aristotle.C\", [\"a\"])]",
            "badFact \"Aristotle.C\" [\"a\"]",
        ),
        (
            "undeclared_thing",
            "facts := [(\"Aristotle.A\", [\"z\"])]",
            "badFact \"Aristotle.A\" [\"z\"]",
        ),
    ] {
        // `targetTrue` has no arguments, so it is printed without brackets.
        let outcome = judge(name, &altered(WITHOUT, &[(facts, replacement)]));
        let expected = format!("Hermeneia.Problem.{reason}");
        assert!(outcome.printed.contains(&expected), "{}", outcome.printed);
        assert!(outcome.audit.is_err(), "{name}");
    }
    rejects(
        "empty_domain",
        WITHOUT,
        &[
            ("(\"Thing\", [\"a\"])]\n", "(\"Thing\", [])]\n"),
            (facts, "facts := []"),
        ],
        "emptyType \"Thing\"",
    );
}

#[test]
fn the_audit_refuses_an_unfounded_proof() {
    let with = |proof: &str| altered(WITH, &[(WITH_PROOF, proof)]);
    audit_rejects("placeholder", &with("sorry"), "sorryAx");
    audit_rejects(
        "compiled_code",
        &with("Move.derivable evidence (by native_decide)"),
        "depends on",
    );
    // The axiom is two lemmas away from the verdict.
    let transitive = altered(
        &with("second"),
        &[(
            "theorem verdict",
            "axiom invented : move.Derivable
theorem first : move.Derivable := invented
theorem second : move.Derivable := first
theorem verdict",
        )],
    );
    audit_rejects("fabricated_axiom", &transitive, "depends on invented");
    let countermodel = altered(WITHOUT, &[(WITHOUT_PROOF, "sorry")]);
    audit_rejects("placeholder_countermodel", &countermodel, "sorryAx");
    audit_rejects(
        "no_verdict",
        &WITH.replace("theorem verdict", "theorem other"),
        "no theorem `verdict`",
    );
}

/// An obligation can switch the kernel off for itself. The audit checks every declaration again.
#[test]
fn the_audit_checks_with_the_kernel_again() {
    let unchecked = altered(
        WITH,
        &[
            ("[.andIntro, .impliesElim,", "[.impliesElim,"),
            (
                "theorem verdict",
                "set_option debug.skipKernelTC true in\ntheorem verdict",
            ),
            ("#eval move", "-- move"),
        ],
    );
    audit_rejects("unchecked", &unchecked, "the kernel rejects it");
}

#[test]
fn references_stay_outside_the_checker() {
    let importing = altered(
        WITH,
        &[(
            "import Hermeneia.Check",
            "import Hermeneia.Check\nimport Conversion",
        )],
    );
    audit_rejects("imports_reference", &importing, "imports Conversion");

    // The checker is defined without the examples, and the references without the checker.
    for (name, source) in LIBRARY {
        let imports: Vec<&str> = source.lines().filter(|l| l.starts_with("import")).collect();
        let expected: &[&str] = match name {
            "Check" => &["import Hermeneia.Classical"],
            _ => &[],
        };
        assert_eq!(imports, expected, "{name}");
        assert!(!source.contains("Aristotle"), "{name}");
    }
    assert!(!REFERENCE.lines().any(|line| line.starts_with("import")));
}
