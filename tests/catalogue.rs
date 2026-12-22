//! Lists readings with `hermeneia hermeneutics list` (E3-04).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ORPHEUS: &str = "\
orpheus 1
  Reads the story of Orpheus and Eurydice by the myth's internal rules.
  --hermeneutic orpheus
";
const STORY: &str = "module Story\nprimitive falls(who)\nprimitive lands(who)\n\
    rule consequence landing(x): falls(x) => lands(x)\n\
    rule consequence joint(x): falls(x) and lands(x) => lands(x)\n";

/// Runs the binary in `directory` and returns its exit code, stdout and stderr.
fn run_in(directory: &Path, args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .current_dir(directory)
        .args(args)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

/// An empty directory of the test's own, with a `lib` directory that holds `files`.
fn library(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("catalogue")
        .join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("lib")).unwrap();
    for (file, text) in files {
        fs::write(root.join("lib").join(file), text).unwrap();
    }
    root
}

/// Lists `lib` inside `root`, and returns what follows the built-in reading.
fn list(root: &Path) -> (i32, String, String) {
    let (code, out, err) = run_in(root, &["hermeneutics", "list", "-I", "lib"]);
    let local = out.strip_prefix(ORPHEUS).unwrap_or_else(|| panic!("{out}"));
    (code, local.to_owned(), err)
}

#[test]
fn the_built_in_reading_is_listed_anywhere() {
    let root = library("outside", &[("Story.hn", STORY)]);
    let (code, out, err) = run_in(&root.join("lib"), &["hermeneutics", "list"]);
    assert_eq!((code, out.as_str(), err.as_str()), (0, ORPHEUS, ""));
}

#[test]
fn a_directory_adds_its_readings_but_not_its_story_or_narration() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (code, out, err) = run_in(root, &["hermeneutics", "list", "-I", "fixtures/icarus"]);
    let expected = format!(
        "{ORPHEUS}\
excess 1
  Reads the loss of the wings as the price of going too far. Leaves the fall itself unexplained.
  --hermeneutic fixtures/icarus/Readings.Excess.hn
icarus 1
  Reads the fall by what heat and height do to the wings.
  --hermeneutic fixtures/icarus/Readings.Icarus.hn
"
    );
    assert_eq!((code, out, err.as_str()), (0, expected, ""));
}

#[test]
fn readings_that_share_an_id_or_version_stay_separately_selectable() {
    let reading = |module: &str, version: u8, note: &str| {
        format!("module {module}\nimport Story\nreading orpheus {version}\n{note}enable landing\n")
    };
    let root = library(
        "collisions",
        &[
            ("Story.hn", STORY),
            ("a.hn", &reading("Readings.One", 1, "")),
            ("b.hn", &reading("Readings.One", 1, "  note \"Same.\"\n")),
            // It has the name of the built-in reading, and a note that imitates a list entry.
            (
                "orpheus.hn",
                &reading("Two", 2, "  note \"One\\n  --hermeneutic two\"\n"),
            ),
            ("program.hn", "falls(Icarus)\nlands(Icarus)\n"),
        ],
    );
    let (code, out, err) = list(&root);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (
            0,
            "orpheus 1\n  --hermeneutic lib/a.hn\n\
             orpheus 1\n  Same.\n  --hermeneutic lib/b.hn\n\
             orpheus 2\n  One --hermeneutic two\n  --hermeneutic lib/orpheus.hn\n",
            ""
        )
    );

    // Each selector gives the reading it was listed with.
    for (selector, module, version) in [
        ("orpheus", "Readings.Orpheus", "1"),
        ("lib/a.hn", "Readings.One", "1"),
        ("lib/b.hn", "Readings.One", "1"),
        ("lib/orpheus.hn", "Two", "2"),
    ] {
        let args = ["compile", "lib/program.hn", "--hermeneutic", selector];
        let (code, out, _) = run_in(&root, &args);
        assert_eq!(code, 0, "{selector}: {out}");
        let report: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(report["hermeneutic"]["module"], module, "{selector}");
        assert_eq!(report["hermeneutic"]["version"], version, "{selector}");
    }
}

#[test]
fn a_path_is_quoted_when_a_shell_needs_it() {
    let root = library(
        "quoting",
        &[("the poet's own.hn", "module P\nreading p 1\n")],
    );
    let (code, out, _) = list(&root);
    assert_eq!(code, 0);
    assert_eq!(out, "p 1\n  --hermeneutic 'lib/the poet'\\''s own.hn'\n");
}

#[test]
fn broken_readings_are_reported_beside_the_valid_ones() {
    let root = library(
        "broken",
        &[
            ("Story.hn", STORY),
            ("good.hn", "module Good\nimport Story\nreading good 1\n"),
            (
                "joint.hn",
                "module Joint\nimport Story\nreading joint 1\nenable joint\n",
            ),
            ("version.hn", "module V\nreading v one\n"),
            ("headless.hn", "reading headless 1\n"),
            ("import.hn", "module I\nimport Nowhere\nreading i 1\n"),
            // None of these is a reading, so their faults are not the catalogue's concern.
            ("module.hn", "module Broken\nprimitive\n# reading x 1\n"),
            ("narration.hn", "reading a letter\nA1 reads(Anna\n"),
            ("empty.hn", ""),
            ("notes.txt", "module N\nreading n 1\n"),
        ],
    );
    fs::create_dir(root.join("lib/folder.hn")).unwrap();
    let (code, out, err) = list(&root);
    assert_eq!(
        (code, out.as_str()),
        (1, "good 1\n  --hermeneutic lib/good.hn\n")
    );
    let lines: Vec<_> = err.lines().collect();
    let expected = [
        "lib/headless.hn: headless.hn:1:1: syntax_error: ",
        "lib/import.hn: I:2:1: missing_import: ",
        "lib/joint.hn: Story:5:1: unsupported_rule: ",
        "lib/version.hn: V:2:1: syntax_error: ",
    ];
    assert_eq!(lines.len(), expected.len(), "{err}");
    for (line, start) in lines.iter().zip(expected) {
        assert!(line.starts_with(start), "{line}");
    }
}

#[test]
fn what_cannot_be_read_gives_exit_code_2() {
    let root = library(
        "unreadable",
        &[("good.hn", "module Good\nreading good 1\n")],
    );
    let (code, out, err) = run_in(&root, &["hermeneutics", "list", "-I", "missing"]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains("cannot read missing: "), "{err}");

    // A file that cannot be read may be a reading. The others are still listed.
    fs::write(root.join("lib/binary.hn"), b"\xff\xfe").unwrap();
    let (code, out, err) = list(&root);
    assert_eq!(
        (code, out.as_str()),
        (2, "good 1\n  --hermeneutic lib/good.hn\n")
    );
    assert!(
        err.starts_with("lib/binary.hn: binary.hn:1:1: read_error: "),
        "{err}"
    );
}

#[test]
fn arguments_are_checked() {
    let here = Path::new(".");
    for (args, expected) in [
        (
            &["hermeneutics"][..],
            "hermeneutics needs a command: list or show",
        ),
        (&["hermeneutics", "lst"], "unrecognized argument: lst"),
        (&["hermeneutics", "list", "x"], "unrecognized argument: x"),
        (&["hermeneutics", "list", "-I"], "-I needs a value"),
        (
            &["hermeneutics", "list", "-I", ".", "-I", "."],
            "-I given more than once",
        ),
    ] {
        let (code, out, err) = run_in(here, args);
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(expected), "{args:?}: {err}");
    }
    let (code, out, _) = run_in(here, &["hermeneutics", "list", "--help"]);
    assert_eq!(code, 0);
    assert!(out.contains("hermeneutics list [-I DIR]"));
}
