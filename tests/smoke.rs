use std::process::Command;

use hermeneia::cli::{EXIT_USAGE, run};

fn run_with(args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn version_is_set() {
    assert!(!hermeneia::VERSION.is_empty());
}

#[test]
fn help_prints_usage() {
    let (code, out, _) = run_with(&["--help"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("usage: hermeneia"));
}

#[test]
fn no_arguments_is_a_usage_error() {
    let (code, _, err) = run_with(&[]);
    assert_eq!(code, EXIT_USAGE);
    assert!(err.starts_with("usage: hermeneia"));
}

#[test]
fn unknown_argument_is_a_usage_error() {
    let (code, _, err) = run_with(&["--bogus"]);
    assert_eq!(code, EXIT_USAGE);
    assert!(err.contains("--bogus"));
}

#[test]
fn binary_exits_with_usage_code() {
    let output = Command::new(env!("CARGO_BIN_EXE_hermeneia"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(i32::from(EXIT_USAGE)));
}
