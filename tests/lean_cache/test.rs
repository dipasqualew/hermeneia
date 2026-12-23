//! Count actual invocations in an isolated cache with a stand-in for Lean.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn only_changed_lean_inputs_run_again() {
    let dir = super::folder("cache");
    let launcher = dir.join("proxy");
    fs::copy(super::lean_cache::launcher().join("lean"), &launcher).unwrap();
    let lean = dir.join("lean");
    fs::write(
        &lean,
        r#"#!/bin/sh
echo "$1" >> calls
if test -f fail; then exit 1; fi
case "$1" in
  --version) echo "$VERSION";;
  -R) echo compiled > "$4"; echo checked;;
  --run) echo audited;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(lean, fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir(dir.join("Hermeneia")).unwrap();
    for name in [
        "Hermeneia/Classical",
        "Hermeneia/Check",
        "Obligation",
        "Audit",
    ] {
        fs::write(dir.join(format!("{name}.lean")), name).unwrap();
    }
    let run = |version: &str, args: &[&str]| {
        Command::new(&launcher)
            .current_dir(&dir)
            .env("ELAN_TOOLCHAIN", "test")
            .env("VERSION", version)
            .env("HERMENEIA_TEST_PATH", &dir)
            .args(args)
            .output()
            .unwrap()
    };
    let compile = ["-R", ".", "-o", "Obligation.olean", "Obligation.lean"];
    let audit = ["--run", "Audit.lean", "Obligation.olean"];
    let check = |version, expected| {
        fs::write(dir.join("calls"), "").unwrap();
        assert!(run(version, &["--version"]).status.success());
        assert_eq!(run(version, &compile).stdout, b"checked\n");
        assert_eq!(
            fs::read(dir.join("Obligation.olean")).unwrap(),
            b"compiled\n"
        );
        assert_eq!(run(version, &audit).stdout, b"audited\n");
        fs::remove_file(dir.join("Obligation.olean")).unwrap();
        assert_eq!(fs::read_to_string(dir.join("calls")).unwrap(), expected);
    };
    let all = "--version\n-R\n--run\n";
    check("one", all);
    check("one", "--version\n");
    fs::write(dir.join("Audit.lean"), "changed").unwrap();
    check("one", "--version\n--run\n");
    for source in ["Obligation", "Hermeneia/Check", "Hermeneia/Classical"] {
        fs::write(dir.join(format!("{source}.lean")), "changed").unwrap();
        check("one", all);
    }
    check("two", all);
    fs::write(dir.join("Obligation.lean"), "retry").unwrap();
    fs::write(dir.join("fail"), "").unwrap();
    assert!(!run("two", &compile).status.success());
    fs::remove_file(dir.join("fail")).unwrap();
    check("two", all);
}
