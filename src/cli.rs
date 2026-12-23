//! Command-line entry point for `hermeneia`.

use std::any::Any;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use serde::Serialize;

use crate::VERSION;
use crate::compile::{self, AdjacentForward, check_header, compile};
use crate::hermeneutic::{Hermeneutic, registry};
use crate::modules::compare::{Comparison, Saved, compare};
use crate::modules::typed::vocabulary::Vocabulary;
use crate::modules::typed::{CLASSICAL, Quotations, Reconstruction, Rule};
use crate::modules::{Diagnostic, Library, catalogue};
use crate::replay::{Run, Summary};
use crate::report::{
    Reading, SourceCheck, Text, check_sources, check_typed_sources, internal_error_report,
    mismatch_report, one_line, packet, syntax_error_report, to_json, to_report, typed_packet,
    unparsed,
};
use crate::syntax::parse;
use crate::view;

// Exit codes (AS-8).

/// The program compiled, even if every move is a leap.
pub const EXIT_OK: u8 = 0;
/// The program has syntax errors, its header names another hermeneutic, or its evidence does not
/// agree with the passage.
pub const EXIT_SYNTAX: u8 = 1;
/// The command line is wrong, or a file it names cannot be read or written.
pub const EXIT_USAGE: u8 = 2;
/// Lean, which `verify` needs, could not be run or failed.
pub const EXIT_BACKEND: u8 = 3;
/// The compiler itself failed.
pub const EXIT_INTERNAL: u8 = 70;

/// An environment variable that makes `compile` fail, so that a test can follow an internal error
/// through the built binary (AS-25). Only the exact value [`FAULT_AFTER_ASSESSMENT`] has an effect.
const FAULT_VARIABLE: &str = "HERMENEIA_TEST_FAULT";
const FAULT_AFTER_ASSESSMENT: &str = "panic-after-assessment";

const USAGE: &str = "\
usage: hermeneia [-h] [--version]
       hermeneia compile PROGRAM.hn --hermeneutic ID|READING.hn [-I LIBRARY]
                         [--disable-rule NAME]... [-o REPORT.json]
       hermeneia check ENTRY.hn [-I LIBRARY] [-o REPORT.json]
       hermeneia resolve ENTRY.hn [-I LIBRARY] [-o RESOLVED.json]
       hermeneia verify ENTRY.hn [-I LIBRARY] [-o REPORT.json] [--text REPORT.txt]
                         [--html PAGE.html] [--obligations DIR]
       hermeneia replay ENTRY.hn... -o DIR [-I LIBRARY]
       hermeneia vocabulary [WORDS]... -I DIR [-I DIR]... [--json] [-o FILE]
       hermeneia compare BEFORE.json AFTER.json [-o COMPARISON.json]
       hermeneia hermeneutics list [-I DIR]
       hermeneia hermeneutics show ID|READING.hn [-I LIBRARY]
                         [--disable-rule NAME]... [--json]
       hermeneia packet --hermeneutic ID|READING.hn [-I LIBRARY]
                         [--disable-rule NAME]...
       hermeneia packet --typed --hermeneutic CALCULUS [-I LIBRARY]
                         [--disable-rule NAME]...
       hermeneia check-translation PROGRAM.hn --passage PASSAGE.txt [-o CHECK.json]
       hermeneia check-sources ENTRY.hn --edition NAME=PASSAGE.txt... [-I LIBRARY]
                         [-o CHECK.json]
       hermeneia view REPORT.json [AFTER.json] [-o PAGE.html]";

const HELP: &str = "\
Compile narration programs under a hermeneutic.

commands:
  check                check the claims imported by an entry module
  check-sources        check the quotations and spans of a typed reconstruction against local
                       copies of the editions that it cites
  check-translation    check a program's quotations, spans and markers against the passage
  compare              show which proof paths differ between two reports from check
  compile              compile a narration program and print its JSON report
  hermeneutics list    list the readings that --hermeneutic can select
  hermeneutics show    show the vocabulary and rules of one reading
  packet               print Markdown instructions that ask a model to translate a passage into
                       a narration program for one reading, or with --typed into a typed
                       reconstruction under one calculus
  replay               verify several entry modules, and save every report, the Lean files and a
                       summary in one directory
  resolve              resolve the names, types and grounds of a typed reconstruction, without
                       judging its claims
  verify               judge the claims of a typed reconstruction with Lean
  view                 turn a saved report from compile, check or verify into a page to read in a
                       browser, or two reports from check, or two from verify, into a page that
                       compares them
  vocabulary           look up the types, subjects and predicate senses of typed modules, by
                       name or by the words that describe them

options:
  -h, --help           show this help message and exit
  --version            show program's version number and exit

compile options:
  --hermeneutic ID|READING.hn
                       the hermeneutic to compile under (required): a built-in name, or the
                       path of a module with a `reading` line
  --disable-rule NAME  switch off one of its rules, for control experiments and tests;
                       can be repeated, and the report records it

options of compile, check, check-sources, resolve and verify (replay takes -I too):
  -I LIBRARY           a second directory for imports, after the entry module's own
  -o REPORT.json       write the report to a file instead of stdout

verify options:
  --text REPORT.txt    also write the report for people to a file
  --html PAGE.html     also write the page that view would make from the report
  --obligations DIR    save the generated Lean files in this directory

replay options:
  -o DIR               where to save the results (required): a new or empty directory

vocabulary options:
  -I DIR               look in the typed modules among the .hn files in this directory (required);
                       can be repeated, and imports are looked up in all of them
  --json               print JSON instead of text
  -o FILE              write the result to a file instead of stdout

compare options:
  -o COMPARISON.json   write the comparison to a file instead of stdout

hermeneutics list options:
  -I DIR               also list the readings among the .hn files in this directory

hermeneutics show options:
  -I LIBRARY, --disable-rule NAME
                       as for compile, to show the reading that it would use
  --json               print JSON instead of text: the `hermeneutic` object of the report

packet options:
  --hermeneutic ID|READING.hn, -I LIBRARY, --disable-rule NAME
                       as for compile, to describe the reading that it would use
  --typed              ask for a typed reconstruction, which resolve and verify read. Then
                       --hermeneutic names a calculus, such as classical, all of its rules are
                       enabled except those given to --disable-rule, and -I LIBRARY offers the
                       senses of the typed modules in that directory

check-translation options:
  --passage PASSAGE.txt
                       the exact text that was translated (required)
  -o CHECK.json        write the result to a file instead of stdout

check-sources options:
  --edition NAME=PASSAGE.txt
                       the saved text of an edition that the modules declare; can be repeated.
                       NAME is its full name, or the last part if no other edition has it.
                       Nothing is fetched, and an edition without a file is reported

view options:
  -o PAGE.html         write the page to a file instead of stdout

examples:
  hermeneia hermeneutics show orpheus
  hermeneia hermeneutics show READING.hn --disable-rule NAME --json
  hermeneia packet --hermeneutic orpheus > packet.md
  hermeneia packet --typed --hermeneutic classical -I library > packet.md
  hermeneia view report.json -o report.html
  hermeneia view before.json after.json -o comparison.html";

/// Runs the CLI with `args` (excluding the program name) and returns the exit code.
///
/// Output goes to `out` and `err` rather than the process streams, so tests can call it directly.
pub fn run(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    match args.first().map(String::as_str) {
        Some("-h" | "--help") => print_help(out),
        Some("--version") => {
            let _ = writeln!(out, "hermeneia {VERSION}");
            EXIT_OK
        }
        Some(command @ ("compile" | "check")) => {
            let args = &args[1..];
            if args.iter().any(|arg| arg == "-h" || arg == "--help") {
                return print_help(out);
            }
            match CompileArgs::parse(args, command == "check") {
                Ok(args) => run_compile(&args, out, err),
                Err(message) => usage_error(&message, err),
            }
        }
        Some("resolve") => run_resolve(&args[1..], out, err),
        Some("verify") => run_verify(&args[1..], out, err),
        Some("replay") => run_replay(&args[1..], out, err),
        Some("check-translation") => run_check_translation(&args[1..], out, err),
        Some("check-sources") => run_check_sources(&args[1..], out, err),
        Some("compare") => run_compare(&args[1..], out, err),
        Some("hermeneutics") => run_hermeneutics(&args[1..], out, err),
        Some("packet") => run_packet(&args[1..], out, err),
        Some("view") => run_view(&args[1..], out, err),
        Some("vocabulary") => run_vocabulary(&args[1..], out, err),
        Some(other) => usage_error(&format!("unrecognized argument: {other}"), err),
        None => {
            let _ = writeln!(err, "{USAGE}");
            EXIT_USAGE
        }
    }
}

fn print_help(out: &mut impl Write) -> u8 {
    let _ = writeln!(out, "{USAGE}\n\n{HELP}");
    EXIT_OK
}

fn usage_error(message: &str, err: &mut impl Write) -> u8 {
    let _ = writeln!(err, "{USAGE}\nhermeneia: error: {message}");
    EXIT_USAGE
}

/// The arguments of `hermeneia compile`, `check` and `resolve`.
#[derive(Debug, PartialEq, Eq)]
struct CompileArgs {
    program: String,
    hermeneutic: Option<String>,
    library: Option<String>,
    disabled_rules: Vec<String>,
    /// Where to write the report. `None` means stdout.
    output: Option<String>,
}

impl CompileArgs {
    fn parse(args: &[String], check: bool) -> Result<Self, String> {
        let (mut program, mut hermeneutic, mut output) = (None, None, None);
        let mut library = None;
        let mut disabled_rules = Vec::new();

        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let mut value = || option_value(arg, args.next());
            match arg.as_str() {
                "-I" => set_once(&mut library, value()?, arg)?,
                "--hermeneutic" if !check => set_once(&mut hermeneutic, value()?, arg)?,
                "-o" => set_once(&mut output, value()?, arg)?,
                "--disable-rule" if !check => disabled_rules.push(value()?),
                other if other.starts_with('-') => {
                    return Err(format!("unrecognized argument: {other}"));
                }
                path => set_once(&mut program, path.to_owned(), "PROGRAM.hn")?,
            }
        }

        Ok(Self {
            program: program.ok_or("PROGRAM.hn is required")?,
            hermeneutic: if check {
                None
            } else {
                Some(hermeneutic.ok_or("--hermeneutic is required")?)
            },
            library,
            disabled_rules,
            output,
        })
    }
}

fn option_value(option: &str, value: Option<&String>) -> Result<String, String> {
    match value {
        Some(value) if !value.starts_with('-') => Ok(value.clone()),
        _ => Err(format!("{option} needs a value")),
    }
}

fn set_once(slot: &mut Option<String>, value: String, name: &str) -> Result<(), String> {
    match slot.replace(value) {
        None => Ok(()),
        Some(_) => Err(format!("{name} given more than once")),
    }
}

/// What a run of the pipeline produced.
#[derive(Debug)]
struct Outcome {
    code: u8,
    /// The JSON report, or what a `hermeneutics` command prints.
    report: String,
    /// A message for people, if there is something to say beyond the report.
    message: Option<String>,
}

fn run_compile(args: &CompileArgs, out: &mut impl Write, err: &mut impl Write) -> u8 {
    let outcome = match catch_internal_errors(|| compile_file(args)) {
        Ok(outcome) => outcome,
        Err(message) => return usage_error(&message, err),
    };
    deliver(&outcome, args.output.as_deref(), out, err)
}

/// Writes the outcome to the file `output`, or to stdout, and returns the exit code.
fn deliver(
    outcome: &Outcome,
    output: Option<&str>,
    out: &mut impl Write,
    err: &mut impl Write,
) -> u8 {
    if let Some(message) = &outcome.message {
        let _ = writeln!(err, "{message}");
    }

    let (target, written) = match output {
        Some(path) => (path, fs::write(path, &outcome.report)),
        None => (
            "stdout",
            out.write_all(outcome.report.as_bytes())
                .and_then(|()| out.flush()),
        ),
    };
    match written {
        Ok(()) => outcome.code,
        Err(error) => {
            let _ = writeln!(err, "hermeneia: error: cannot write to {target}: {error}");
            // An internal error stays one, even if its report is lost.
            outcome.code.max(EXIT_USAGE)
        }
    }
}

fn run_compare(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = CompareArgs::parse(args).and_then(|args| {
        let outcome = catch_internal_errors(|| compare_files(&args))?;
        Ok((args, outcome))
    });
    match result {
        Ok((args, outcome)) => deliver(&outcome, args.output.as_deref(), out, err),
        Err(message) => usage_error(&message, err),
    }
}

/// The arguments of `hermeneia compare`.
#[derive(Debug, PartialEq, Eq)]
struct CompareArgs {
    before: String,
    after: String,
    output: Option<String>,
}

impl CompareArgs {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut reports = vec![];
        let mut output = None;
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-o" => set_once(&mut output, option_value(arg, args.next())?, arg)?,
                other if other.starts_with('-') => {
                    return Err(format!("unrecognized argument: {other}"));
                }
                path => reports.push(path.to_owned()),
            }
        }
        let [before, after] = <[String; 2]>::try_from(reports)
            .map_err(|_| "compare needs two reports: BEFORE.json and AFTER.json")?;
        Ok(Self {
            before,
            after,
            output,
        })
    }
}

/// Compares two saved reports. The error is a usage error's message.
fn compare_files(args: &CompareArgs) -> Result<Outcome, String> {
    let (before, after) = (read_text(&args.before)?, read_text(&args.after)?);
    let report = with_comparison([&args.before, &args.after], [&before, &after], |found| {
        Ok(format!(
            "{}\n",
            serde_json::to_string_pretty(found).unwrap()
        ))
    })?;
    Ok(Outcome {
        code: EXIT_OK,
        report,
        message: None,
    })
}

fn read_text(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))
}

/// Gives `write` the comparison of two saved reports, or says why there is none. The message is
/// safe to print to a terminal.
fn with_comparison(
    paths: [&str; 2],
    texts: [&str; 2],
    write: impl FnOnce(&Comparison) -> Result<String, String>,
) -> Result<String, String> {
    let load = |i: usize| {
        Saved::parse(texts[i]).map_err(|error| {
            let error = view::visible(&error);
            format!("cannot compare {}: {error}", paths[i])
        })
    };
    let (before, after) = (load(0)?, load(1)?);
    let refused = |error: String| {
        let error = view::visible(&error);
        format!("cannot compare {} with {}: {error}", paths[0], paths[1])
    };
    let comparison = compare(&before, &after).map_err(refused)?;
    write(&comparison).map_err(refused)
}

fn run_check_translation(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = TranslationArgs::parse(args).and_then(|args| {
        let outcome = catch_internal_errors(|| check_translation(&args))?;
        Ok((args, outcome))
    });
    match result {
        Ok((args, outcome)) => deliver(&outcome, args.output.as_deref(), out, err),
        Err(message) => usage_error(&message, err),
    }
}

/// The arguments of `hermeneia check-translation`.
#[derive(Debug, PartialEq, Eq)]
struct TranslationArgs {
    program: String,
    passage: String,
    output: Option<String>,
}

impl TranslationArgs {
    fn parse(args: &[String]) -> Result<Self, String> {
        let (mut program, mut passage, mut output) = (None, None, None);
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--passage" => set_once(&mut passage, option_value(arg, args.next())?, arg)?,
                "-o" => set_once(&mut output, option_value(arg, args.next())?, arg)?,
                other if other.starts_with('-') => {
                    return Err(format!("unrecognized argument: {other}"));
                }
                path => set_once(&mut program, path.to_owned(), "PROGRAM.hn")?,
            }
        }
        Ok(Self {
            program: program.ok_or("PROGRAM.hn is required")?,
            passage: passage.ok_or("--passage is required")?,
            output,
        })
    }
}

/// Checks a program's evidence against the passage. The error is a usage error's message.
fn check_translation(args: &TranslationArgs) -> Result<Outcome, String> {
    let read = |path: &str| {
        fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))
    };
    let (text, passage) = (read(&args.program)?, read(&args.passage)?);
    let program = &args.program;
    let (report, lines) = match parse(&text) {
        Ok(parsed) => {
            let check = check_sources(&parsed, &passage);
            let lines: Vec<_> = match &check {
                SourceCheck::DefectsFound(evidence) => evidence
                    .defects
                    .iter()
                    .map(|defect| {
                        format!(
                            "{program}:{}:{}: {}: {}: {}",
                            defect.span.line,
                            defect.span.column,
                            defect.code.as_str(),
                            defect.atom,
                            defect.message
                        )
                    })
                    .collect(),
                SourceCheck::Passed(_) | SourceCheck::SyntaxError { .. } => vec![],
            };
            (to_json(&check), lines)
        }
        Err(errors) => (
            to_json(&unparsed(&errors)),
            errors
                .iter()
                .map(|error| format!("{program}:{error}"))
                .collect(),
        ),
    };
    Ok(Outcome {
        code: if lines.is_empty() {
            EXIT_OK
        } else {
            EXIT_SYNTAX
        },
        report,
        message: (!lines.is_empty()).then(|| lines.join("\n")),
    })
}

/// The arguments of `hermeneia check-sources`.
#[derive(Debug, PartialEq, Eq)]
struct SourcesArgs {
    entry: CompileArgs,
    /// Each edition as it was named, with its file.
    editions: Vec<(String, String)>,
}

impl SourcesArgs {
    fn parse(args: &[String]) -> Result<Self, String> {
        let (mut editions, mut others) = (vec![], vec![]);
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            if arg == "--edition" {
                let value = option_value(arg, args.next())?;
                match value.split_once('=') {
                    Some((name, file)) if !name.is_empty() && !file.is_empty() => {
                        editions.push((name.to_owned(), file.to_owned()));
                    }
                    _ => return Err("--edition needs NAME=PASSAGE.txt".to_owned()),
                }
            } else {
                others.push(arg.clone());
            }
        }
        Ok(Self {
            entry: CompileArgs::parse(&others, true)?,
            editions,
        })
    }
}

fn run_check_sources(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = SourcesArgs::parse(args).and_then(|args| {
        let outcome = catch_internal_errors(|| check_quotations(&args))?;
        Ok((args, outcome))
    });
    match result {
        Ok((args, outcome)) => deliver(&outcome, args.entry.output.as_deref(), out, err),
        Err(message) => usage_error(&message, err),
    }
}

/// Checks the quotations of typed modules against the files given for their editions. The error is
/// a usage error's message.
fn check_quotations(args: &SourcesArgs) -> Result<Outcome, String> {
    let library = args.entry.library.as_deref().map(Path::new);
    let quoted = match Quotations::load(Path::new(&args.entry.program), library) {
        Ok(quoted) => quoted,
        Err(errors) => return Ok(module_failure(&errors)),
    };
    let mut texts = BTreeMap::new();
    for (name, file) in &args.editions {
        let edition = match quoted.editions(name)[..] {
            [edition] => edition,
            [] => return Err(format!("the modules declare no edition {name}")),
            ref several => {
                return Err(format!("qualify {name}: {}", several.join(" or ")));
            }
        };
        let file = file.clone();
        let text = match fs::read_to_string(&file) {
            Ok(text) => Text::Read { file, text },
            Err(error) => Text::Unreadable {
                file,
                error: error.to_string(),
            },
        };
        if texts.insert(edition.to_owned(), text).is_some() {
            return Err(format!("--edition {edition} given more than once"));
        }
    }

    let check = check_typed_sources(&quoted.entry, &quoted.modules, &texts);
    let mut lines: Vec<_> = check
        .defects
        .iter()
        .map(|defect| {
            let at = &defect.location;
            format!(
                "{}:{}:{}: {}: {}: {}",
                at.module,
                at.span.line,
                at.span.column,
                defect.code.as_str(),
                defect.declaration,
                defect.message
            )
        })
        .collect();
    lines.extend(check.unread_and_unquoted().map(|edition| {
        let file = edition.file.unwrap_or_default();
        format!("cannot read {file} for {}", edition.name)
    }));
    Ok(Outcome {
        // A text that could not be read is reported as such, even beside a defect.
        code: if !check.is_complete() {
            EXIT_USAGE
        } else if lines.is_empty() {
            EXIT_OK
        } else {
            EXIT_SYNTAX
        },
        report: to_json(&check),
        message: (!lines.is_empty()).then(|| lines.join("\n")),
    })
}

fn run_hermeneutics(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = match args.split_first() {
        Some((command, args)) if command == "list" => parse_list(args)
            .and_then(|directory| catch_internal_errors(|| list_readings(directory.as_deref()))),
        Some((command, args)) if command == "show" => ShowArgs::parse(args, false)
            .and_then(|args| catch_internal_errors(|| show_reading(&args))),
        Some((other, _)) => Err(format!("unrecognized argument: {other}")),
        None => Err("hermeneutics needs a command: list or show".to_owned()),
    };
    deliver_reading(result, out, err)
}

fn run_packet(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = ShowArgs::parse(args, true).and_then(|args| {
        catch_internal_errors(|| match args.format {
            Format::TypedPacket => show_calculus(&args),
            _ => show_reading(&args),
        })
    });
    deliver_reading(result, out, err)
}

/// Prints what a command says about readings. The error is a usage error's message.
fn deliver_reading(
    result: Result<Outcome, String>,
    out: &mut impl Write,
    err: &mut impl Write,
) -> u8 {
    match result {
        Ok(mut outcome) => {
            if outcome.code == EXIT_INTERNAL {
                // These commands print readings, so a report has no place in their output.
                outcome.report.clear();
            }
            deliver(&outcome, None, out, err)
        }
        Err(message) => usage_error(&message, err),
    }
}

fn run_view(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = ViewArgs::parse(args).and_then(|args| {
        let outcome = catch_internal_errors(|| view_file(&args))?;
        Ok((args, outcome))
    });
    match result {
        Ok((_, mut outcome)) if outcome.code == EXIT_INTERNAL => {
            // A JSON report has no place in a page.
            outcome.report.clear();
            deliver(&outcome, None, out, err)
        }
        Ok((args, outcome)) => deliver(&outcome, args.output.as_deref(), out, err),
        Err(message) => usage_error(&message, err),
    }
}

/// The arguments of `hermeneia view`.
#[derive(Debug, PartialEq, Eq)]
struct ViewArgs {
    report: String,
    /// A second report, to compare the first with.
    after: Option<String>,
    output: Option<String>,
}

impl ViewArgs {
    fn parse(args: &[String]) -> Result<Self, String> {
        let (mut reports, mut output) = (vec![], None);
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-o" => set_once(&mut output, option_value(arg, args.next())?, arg)?,
                other if other.starts_with('-') => {
                    return Err(format!("unrecognized argument: {other}"));
                }
                path => reports.push(path.to_owned()),
            }
        }
        if reports.len() > 2 {
            return Err("view takes one report, or two to compare".to_owned());
        }
        let mut reports = reports.into_iter();
        Ok(Self {
            report: reports.next().ok_or("REPORT.json is required")?,
            after: reports.next(),
            output,
        })
    }
}

/// Makes a page from a saved report, or from two. The error is a usage error's message.
///
/// The exit code says whether there is a page, not whether the report is of a success.
fn view_file(args: &ViewArgs) -> Result<Outcome, String> {
    let load = |path: &str| {
        let text = read_text(path)?;
        if let Some(output) = &args.output
            && let (Ok(from), Ok(to)) = (fs::canonicalize(path), fs::canonicalize(output))
            && from == to
        {
            return Err(format!("-o {output} would overwrite the report"));
        }
        Ok(text)
    };
    let parse = |path: &str, text: &str| {
        view::Saved::parse(text).map_err(|error| format!("cannot view {path}: {error}"))
    };
    let name = |path: &str| {
        let name = Path::new(path).file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    };

    let path = &args.report;
    let text = load(path)?;
    let page = if let Some(after) = &args.after {
        let after_text = load(after)?;
        let reports = [parse(path, &text), parse(after, &after_text)];
        let from_lean =
            |r: &Result<view::Saved, _>| r.as_ref().is_ok_and(view::Saved::is_verification);
        if reports.iter().any(from_lean) {
            let [before, saved_after] = reports;
            let reports = [&before?, &saved_after?];
            let page = view::verdict_comparison_page(reports, [&name(path), &name(after)]);
            return Ok(Outcome {
                code: EXIT_OK,
                report: page
                    .map_err(|error| format!("cannot compare {path} with {after}: {error}"))?,
                message: None,
            });
        }
        with_comparison([path, after], [&text, &after_text], |found| {
            let reports = [parse(path, &text)?, parse(after, &after_text)?];
            view::comparison_page(
                found,
                [&reports[0], &reports[1]],
                [&name(path), &name(after)],
            )
        })?
    } else {
        view::page(&parse(path, &text)?, &name(path), None)
    };
    Ok(Outcome {
        code: EXIT_OK,
        report: page,
        message: None,
    })
}

/// The directory given to `hermeneutics list`, if any.
fn parse_list(args: &[String]) -> Result<Option<String>, String> {
    let mut directory = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-I" => set_once(&mut directory, option_value(arg, args.next())?, arg)?,
            other => return Err(format!("unrecognized argument: {other}")),
        }
    }
    Ok(directory)
}

/// How to print a reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Text,
    Json,
    Packet,
    TypedPacket,
}

/// The arguments of `hermeneia hermeneutics show` and `hermeneia packet`.
#[derive(Debug, PartialEq, Eq)]
struct ShowArgs {
    reading: String,
    library: Option<String>,
    disabled_rules: Vec<String>,
    format: Format,
}

impl ShowArgs {
    /// `packet` takes the reading as an option, as `compile` does, and has one format.
    fn parse(args: &[String], packet: bool) -> Result<Self, String> {
        let (mut reading, mut library) = (None, None);
        let mut disabled_rules = Vec::new();
        let mut format = if packet { Format::Packet } else { Format::Text };

        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-I" => set_once(&mut library, option_value(arg, args.next())?, arg)?,
                "--disable-rule" => disabled_rules.push(option_value(arg, args.next())?),
                "--hermeneutic" if packet => {
                    set_once(&mut reading, option_value(arg, args.next())?, arg)?;
                }
                "--json" if !packet => format = Format::Json,
                "--typed" if packet => format = Format::TypedPacket,
                other if packet || other.starts_with('-') => {
                    return Err(format!("unrecognized argument: {other}"));
                }
                id => set_once(&mut reading, id.to_owned(), "ID|READING.hn")?,
            }
        }

        Ok(Self {
            reading: reading.ok_or(if packet {
                "--hermeneutic is required"
            } else {
                "ID|READING.hn is required"
            })?,
            library,
            disabled_rules,
            format,
        })
    }
}

/// Describes one reading as `compile` would use it. The error is a usage error's message.
fn show_reading(args: &ShowArgs) -> Result<Outcome, String> {
    let original = match load_hermeneutic(&args.reading, args.library.as_deref())? {
        Ok(hermeneutic) => hermeneutic,
        Err(error) => {
            return Ok(Outcome {
                code: EXIT_SYNTAX,
                report: String::new(),
                message: Some(module_message(&error)),
            });
        }
    };
    let hermeneutic = disable_rules(&original, &args.disabled_rules)?;
    let reading = Reading::from(&hermeneutic);
    Ok(Outcome {
        code: EXIT_OK,
        report: match args.format {
            Format::Text => reading.to_string(),
            Format::Json => to_json(&reading),
            Format::Packet => packet(&reading),
            Format::TypedPacket => unreachable!("a typed packet has no reading"),
        },
        message: None,
    })
}

/// The packet for typed reconstructions under a calculus. The error is a usage error's message.
fn show_calculus(args: &ShowArgs) -> Result<Outcome, String> {
    let id = &args.reading;
    if id != CLASSICAL.name {
        let known = CLASSICAL.name;
        return Err(format!("unknown calculus `{id}` (known: {known})"));
    }
    let rules = CLASSICAL.rules;
    for name in &args.disabled_rules {
        if !rules.iter().any(|rule| rule.name == name) {
            return Err(no_rule(id, name, rules.iter().map(|rule| rule.name)));
        }
    }
    let is_enabled = |rule: &&Rule| !args.disabled_rules.iter().any(|name| name == rule.name);
    let enabled: Vec<_> = rules.iter().filter(is_enabled).collect();

    let directories: Vec<_> = args.library.iter().map(Path::new).collect();
    let vocabulary = Vocabulary::load(&directories)?;
    // A packet without some of the senses would look complete to the model.
    let message = module_messages(&vocabulary.diagnostics);
    let senses = vocabulary.find(&[]).senses;
    Ok(Outcome {
        code: vocabulary_code(&vocabulary),
        report: if message.is_some() {
            String::new()
        } else {
            typed_packet(CLASSICAL.name, &enabled, &senses)
        },
        message,
    })
}

/// The exit code for what is wrong with the modules that were searched, if anything.
fn vocabulary_code(vocabulary: &Vocabulary) -> u8 {
    let codes = vocabulary.diagnostics.iter().map(|d| match d.code {
        "read_error" => EXIT_USAGE,
        _ => EXIT_SYNTAX,
    });
    codes.max().unwrap_or(EXIT_OK)
}

/// Lists the built-in readings, then those in `directory`. The error is a usage error's message.
fn list_readings(directory: Option<&str>) -> Result<Outcome, String> {
    let mut code = EXIT_OK;
    let mut report = String::new();
    let mut faults = vec![];
    for id in registry::IDS {
        let reading = registry::get(id).map_err(|error| error.to_string())?;
        report += &catalogue_entry(&reading, id);
    }
    if let Some(directory) = directory {
        let entries = catalogue::readings(Path::new(directory))
            .map_err(|error| format!("cannot read {directory}: {error}"))?;
        for entry in entries {
            let path = entry.path.to_string_lossy();
            match entry.reading {
                Ok(reading) => report += &catalogue_entry(&reading, &path),
                Err(error) => {
                    code = code.max(if error.code == "read_error" {
                        EXIT_USAGE
                    } else {
                        EXIT_SYNTAX
                    });
                    faults.push(format!("{path}: {}", module_message(&error)));
                }
            }
        }
    }
    Ok(Outcome {
        code,
        report,
        message: (!faults.is_empty()).then(|| faults.join("\n")),
    })
}

/// A reading as the catalogue shows it. `selector` is what `--hermeneutic` takes.
fn catalogue_entry(reading: &Hermeneutic, selector: &str) -> String {
    let mut text = format!("{} {}\n", reading.id, reading.version);
    let description = one_line(&reading.description);
    if !description.is_empty() {
        text = format!("{text}  {description}\n");
    }
    text + &format!("  --hermeneutic {}\n", shell_word(selector))
}

/// Quotes `text` for a POSIX shell when it needs it, so that it can be pasted into a command.
fn shell_word(text: &str) -> String {
    let is_plain = |c: char| c.is_alphanumeric() || "/._-+,:@%".contains(c);
    if !text.is_empty() && text.chars().all(is_plain) {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}

/// Reads and compiles the program. The error is a usage error's message.
fn compile_file(args: &CompileArgs) -> Result<Outcome, String> {
    let Some(id) = &args.hermeneutic else {
        return Ok(check_file(args));
    };
    let original = match load_hermeneutic(id, args.library.as_deref())? {
        Ok(hermeneutic) => hermeneutic,
        Err(error) => {
            return Ok(Outcome {
                code: EXIT_SYNTAX,
                report: format!(
                    "{:#}\n",
                    serde_json::json!({
                        "status": "hermeneutic_error",
                        "atoms": [],
                        "relationships": [],
                        "diagnostics": [error],
                    })
                ),
                message: Some(module_message(&error)),
            });
        }
    };
    let hermeneutic = disable_rules(&original, &args.disabled_rules)?;
    let text = fs::read_to_string(&args.program)
        .map_err(|error| format!("cannot read {}: {error}", args.program))?;

    Ok(match parse(&text) {
        Ok(program) => {
            if let Err(error) = check_header(&program, &hermeneutic) {
                return Ok(Outcome {
                    code: EXIT_SYNTAX,
                    report: to_json(&mismatch_report(&error, &hermeneutic)),
                    message: Some(program_message(&args.program, &error)),
                });
            }
            let result = compile(&program, &hermeneutic, &AdjacentForward);
            // The moves are classified by now, so this shows that none of them reaches the report.
            assert!(
                env::var_os(FAULT_VARIABLE).is_none_or(|fault| fault != FAULT_AFTER_ASSESSMENT),
                "fault injected by {FAULT_VARIABLE}"
            );
            let warnings: Vec<_> = result
                .diagnostics
                .iter()
                .map(|warning| program_message(&args.program, warning))
                .collect();
            Outcome {
                code: EXIT_OK,
                report: to_json(&to_report(&result, &hermeneutic)),
                message: (!warnings.is_empty()).then(|| warnings.join("\n")),
            }
        }
        Err(errors) => {
            let lines: Vec<_> = errors
                .iter()
                .map(|error| format!("{}:{error}", args.program))
                .collect();
            Outcome {
                code: EXIT_SYNTAX,
                report: to_json(&syntax_error_report(&errors, &hermeneutic)),
                message: Some(lines.join("\n")),
            }
        }
    })
}

fn check_file(args: &CompileArgs) -> Outcome {
    match Library::load(
        Path::new(&args.program),
        args.library.as_deref().map(Path::new),
    ) {
        Ok(library) => Outcome {
            code: if library.diagnostics.is_empty() {
                EXIT_OK
            } else {
                EXIT_SYNTAX
            },
            report: format!(
                "{}\n",
                serde_json::to_string_pretty(&library.check()).unwrap()
            ),
            message: module_messages(&library.diagnostics),
        },
        Err(errors) => failure(
            &errors,
            |status| serde_json::json!({"status":status,"claims":[],"diagnostics":errors}),
        ),
    }
}

fn run_resolve(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = CompileArgs::parse(args, true).and_then(|args| {
        let outcome = catch_internal_errors(|| Ok(resolve_file(&args)))?;
        Ok((args, outcome))
    });
    match result {
        Ok((args, outcome)) => deliver(&outcome, args.output.as_deref(), out, err),
        Err(message) => usage_error(&message, err),
    }
}

/// The arguments of `hermeneia verify`.
#[derive(Debug, PartialEq, Eq)]
struct VerifyArgs {
    entry: CompileArgs,
    text: Option<String>,
    html: Option<String>,
    obligations: Option<String>,
}

impl VerifyArgs {
    fn parse(args: &[String]) -> Result<Self, String> {
        let (mut text, mut html, mut obligations) = (None, None, None);
        let mut others = vec![];
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--text" => set_once(&mut text, option_value(arg, args.next())?, arg)?,
                "--html" => set_once(&mut html, option_value(arg, args.next())?, arg)?,
                "--obligations" => {
                    set_once(&mut obligations, option_value(arg, args.next())?, arg)?;
                }
                _ => others.push(arg.clone()),
            }
        }
        Ok(Self {
            entry: CompileArgs::parse(&others, true)?,
            text,
            html,
            obligations,
        })
    }
}

fn run_verify(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let args = match VerifyArgs::parse(args) {
        Ok(args) => args,
        Err(message) => return usage_error(&message, err),
    };
    match verify_and_write(&args, err) {
        Ok(outcome) => deliver(&outcome, args.entry.output.as_deref(), out, err),
        Err(message) => usage_error(&message, err),
    }
}

/// Verifies one entry and writes everything but the JSON. The error is a usage error's message.
fn verify_and_write(args: &VerifyArgs, err: &mut impl Write) -> Result<Outcome, String> {
    let mut text = None;
    let mut outcome = catch_internal_errors(|| verify_file(args, &mut text))?;
    if let Some(path) = &args.text {
        // After a failure the file says so, rather than keep the report of an earlier run.
        let message = outcome.message.clone().unwrap_or_default();
        let text = text.unwrap_or_else(|| format!("No claim was judged.\n{message}\n"));
        if let Err(error) = fs::write(path, text) {
            let _ = writeln!(err, "hermeneia: error: cannot write to {path}: {error}");
            outcome.code = outcome.code.max(EXIT_USAGE);
        }
    }
    if let Some(path) = &args.html {
        // The page is of the JSON, so it is the one that `view` makes from the saved report, except
        // that it links to the Lean files saved with it.
        let named = args.entry.output.as_ref().unwrap_or(&args.entry.program);
        let name = Path::new(named).file_name().unwrap_or_default();
        let written = view::Saved::parse(&outcome.report).and_then(|report| {
            let lean = args
                .obligations
                .as_deref()
                .and_then(|dir| beside(path, dir));
            let page = view::page(&report, &name.to_string_lossy(), lean.as_deref());
            fs::write(path, page).map_err(|error| error.to_string())
        });
        if let Err(error) = written {
            let _ = writeln!(err, "hermeneia: error: cannot write to {path}: {error}");
            outcome.code = outcome.code.max(EXIT_USAGE);
        }
    }
    Ok(outcome)
}

/// The URL of `folder` from a page, if it is under the folder of the page.
fn beside(page: &str, folder: &str) -> Option<String> {
    let base = Path::new(page).parent()?;
    let folder = Path::new(folder).strip_prefix(base).ok()?.to_str()?;
    let mut url = "./".to_owned();
    for byte in folder.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_./".contains(&byte) {
            url.push(char::from(byte));
        } else {
            let _ = std::fmt::Write::write_fmt(&mut url, format_args!("%{byte:02X}"));
        }
    }
    Some(url)
}

/// The arguments of `hermeneia replay`.
#[derive(Debug, PartialEq, Eq)]
struct ReplayArgs {
    entries: Vec<String>,
    library: Option<String>,
    directory: String,
}

impl ReplayArgs {
    fn parse(args: &[String]) -> Result<Self, String> {
        let (mut entries, mut library, mut directory) = (vec![], None, None);
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-I" => set_once(&mut library, option_value(arg, args.next())?, arg)?,
                "-o" => set_once(&mut directory, option_value(arg, args.next())?, arg)?,
                other if other.starts_with('-') => {
                    return Err(format!("unrecognized argument: {other}"));
                }
                path => entries.push(path.to_owned()),
            }
        }
        if entries.is_empty() {
            return Err("ENTRY.hn is required".to_owned());
        }
        Ok(Self {
            entries,
            library,
            directory: directory.ok_or("replay needs a directory for the results: -o DIR")?,
        })
    }
}

fn run_replay(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = ReplayArgs::parse(args).and_then(|args| replay_entries(&args, err));
    match result {
        Ok(outcome) => deliver(&outcome, None, out, err),
        Err(message) => usage_error(&message, err),
    }
}

/// Verifies each entry into a folder of its own, then writes the summary. What is wrong with one
/// entry does not stop the others. The error is a usage error's message.
fn replay_entries(args: &ReplayArgs, err: &mut impl Write) -> Result<Outcome, String> {
    let directory = Path::new(&args.directory);
    let mut names = vec![];
    for entry in &args.entries {
        let name = Path::new(entry).file_stem().unwrap_or_default();
        let name = name.to_string_lossy().into_owned();
        // Compare without case, because some file systems do.
        if names.iter().any(|n: &String| n.eq_ignore_ascii_case(&name)) {
            return Err(format!("two entries are called {name}"));
        }
        names.push(name);
    }
    let cannot_write = |path: &Path, error| format!("cannot write to {}: {error}", path.display());
    fs::create_dir_all(directory).map_err(|error| cannot_write(directory, error))?;
    // Results of an earlier run could pass for results of this one.
    let mut existing = fs::read_dir(directory).map_err(|error| cannot_write(directory, error))?;
    if existing.next().is_some() {
        return Err(format!("{} is not empty", args.directory));
    }

    let mut code = EXIT_OK;
    let mut runs = vec![];
    for (entry, name) in args.entries.iter().zip(names) {
        let folder = directory.join(&name);
        fs::create_dir(&folder).map_err(|error| cannot_write(&folder, error))?;
        let path = |file: &str| folder.join(file).to_string_lossy().into_owned();
        let verify = VerifyArgs {
            entry: CompileArgs {
                program: entry.clone(),
                hermeneutic: None,
                library: args.library.clone(),
                disabled_rules: vec![],
                output: Some(path("report.json")),
            },
            text: Some(path("report.txt")),
            html: Some(path("report.html")),
            obligations: Some(path("obligations")),
        };
        let outcome = verify_and_write(&verify, err)?;
        code = code.max(deliver(
            &outcome,
            verify.entry.output.as_deref(),
            &mut std::io::sink(),
            err,
        ));
        runs.push(Run::new(name, &outcome.report));
    }
    let summary = Summary::new(runs);
    let text = summary.to_string();
    for (file, content) in [
        ("summary.json", to_json(&summary)),
        ("summary.txt", text.clone()),
    ] {
        let path = directory.join(file);
        fs::write(&path, content).map_err(|error| cannot_write(&path, error))?;
    }
    Ok(Outcome {
        code,
        report: text,
        message: None,
    })
}

/// Judges a typed reconstruction. `text` gets the report for people. The error is a usage error's
/// message.
fn verify_file(args: &VerifyArgs, text: &mut Option<String>) -> Result<Outcome, String> {
    let library = args.entry.library.as_deref().map(Path::new);
    let reconstruction = match Reconstruction::load(Path::new(&args.entry.program), library) {
        Ok(reconstruction) => reconstruction,
        Err(errors) => return Ok(module_failure(&errors)),
    };
    let report = reconstruction.verify();
    if let Some(folder) = &args.obligations {
        let write = || {
            fs::create_dir_all(folder)?;
            report
                .obligations()
                .try_for_each(|o| fs::write(Path::new(folder).join(&o.file), &o.lean))
        };
        write().map_err(|error| format!("cannot write to {folder}: {error}"))?;
    }
    *text = Some(report.text());
    let backend = report.backend_error();
    Ok(Outcome {
        code: if backend.is_some() {
            EXIT_BACKEND
        } else {
            EXIT_OK
        },
        message: backend.map(|reason| format!("hermeneia: error: {reason}")),
        report: to_json(&report),
    })
}

/// A resolved reconstruction. The status says that it is well formed, never that a claim holds.
#[derive(Serialize)]
struct Resolved {
    status: &'static str,
    #[serde(flatten)]
    reconstruction: Reconstruction,
}

fn resolve_file(args: &CompileArgs) -> Outcome {
    let library = args.library.as_deref().map(Path::new);
    match Reconstruction::load(Path::new(&args.program), library) {
        Ok(reconstruction) => Outcome {
            code: EXIT_OK,
            report: to_json(&Resolved {
                status: "resolved",
                reconstruction,
            }),
            message: None,
        },
        Err(errors) => module_failure(&errors),
    }
}

/// The arguments of `hermeneia vocabulary`.
#[derive(Debug, PartialEq, Eq)]
struct VocabularyArgs {
    /// Everything is listed when there are none.
    words: Vec<String>,
    directories: Vec<String>,
    json: bool,
    output: Option<String>,
}

impl VocabularyArgs {
    fn parse(args: &[String]) -> Result<Self, String> {
        let (mut words, mut directories) = (vec![], vec![]);
        let (mut json, mut output) = (false, None);
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-I" => directories.push(option_value(arg, args.next())?),
                "-o" => set_once(&mut output, option_value(arg, args.next())?, arg)?,
                "--json" => json = true,
                other if other.starts_with('-') => {
                    return Err(format!("unrecognized argument: {other}"));
                }
                text => words.extend(text.split_whitespace().map(str::to_owned)),
            }
        }
        if directories.is_empty() {
            return Err("vocabulary needs a directory to look in: -I DIR".to_owned());
        }
        Ok(Self {
            words,
            directories,
            json,
            output,
        })
    }
}

fn run_vocabulary(args: &[String], out: &mut impl Write, err: &mut impl Write) -> u8 {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        return print_help(out);
    }
    let result = VocabularyArgs::parse(args).and_then(|args| {
        let outcome = catch_internal_errors(|| look_up(&args))?;
        Ok((args, outcome))
    });
    match result {
        Ok((args, outcome)) => deliver(&outcome, args.output.as_deref(), out, err),
        Err(message) => usage_error(&message, err),
    }
}

/// Looks words up in the typed modules of some directories. The error is a usage error's message.
fn look_up(args: &VocabularyArgs) -> Result<Outcome, String> {
    let directories: Vec<_> = args.directories.iter().map(Path::new).collect();
    let vocabulary = Vocabulary::load(&directories)?;
    let found = vocabulary.find(&args.words);
    // What is wrong with one module does not hide the others.
    let mut messages: Vec<_> = module_messages(&vocabulary.diagnostics)
        .into_iter()
        .collect();
    if found.senses.is_empty() {
        messages.push(format!("nothing matches: {}", args.words.join(" ")));
    }
    Ok(Outcome {
        code: vocabulary_code(&vocabulary),
        report: if args.json {
            to_json(&found)
        } else {
            found.to_string()
        },
        message: (!messages.is_empty()).then(|| messages.join("\n")),
    })
}

/// The outcome when a typed reconstruction cannot be resolved.
fn module_failure(errors: &[Diagnostic]) -> Outcome {
    failure(
        errors,
        |status| serde_json::json!({"status":status,"diagnostics":errors}),
    )
}

/// The outcome when modules cannot be used. `report` gets the status.
fn failure(errors: &[Diagnostic], report: impl FnOnce(&str) -> serde_json::Value) -> Outcome {
    // Cycles come first, and the error that stopped the run last.
    let status = match errors.last().expect("a failure has a diagnostic").code {
        "syntax_error" => "syntax_error",
        "read_error" => "read_error",
        _ => "declaration_error",
    };
    Outcome {
        code: if status == "read_error" {
            EXIT_USAGE
        } else {
            EXIT_SYNTAX
        },
        report: format!("{:#}\n", report(status)),
        message: module_messages(errors),
    }
}

fn program_message(program: &str, diagnostic: &compile::Diagnostic) -> String {
    let at = diagnostic.span;
    format!(
        "{program}:{}:{}: {}: {}",
        at.line, at.column, diagnostic.code, diagnostic.message
    )
}

fn module_message(error: &Diagnostic) -> String {
    let at = &error.location;
    format!(
        "{}:{}:{}: {}: {}",
        at.module, at.span.line, at.span.column, error.code, error.message
    )
}

fn module_messages(errors: &[Diagnostic]) -> Option<String> {
    let lines: Vec<_> = errors.iter().map(module_message).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// Loads a built-in hermeneutic by name, or a reading by path when `id` ends in `.hn`.
///
/// The outer error is a usage error's message. The inner one is a fault in the reading itself.
fn load_hermeneutic(
    id: &str,
    library: Option<&str>,
) -> Result<Result<Hermeneutic, Diagnostic>, String> {
    let path = Path::new(id);
    if !catalogue::is_source(path) {
        if library.is_some() {
            return Err("-I needs a reading given as READING.hn".to_owned());
        }
        return registry::get(id).map(Ok).map_err(|error| error.to_string());
    }
    match Library::load_reading(path, library.map(Path::new)) {
        Err(error) if error.code == "read_error" => {
            Err(format!("cannot read {id}: {}", error.message))
        }
        result => Ok(result),
    }
}

fn disable_rules(original: &Hermeneutic, disabled_rules: &[String]) -> Result<Hermeneutic, String> {
    let id = &original.id;
    let mut hermeneutic = original.clone();
    for name in disabled_rules {
        // Look in the original, so that naming the same rule twice is harmless.
        if !original.rules.iter().any(|rule| rule.name == *name) {
            return Err(no_rule(
                id,
                name,
                original.rules.iter().map(|r| r.name.as_str()),
            ));
        }
        hermeneutic = hermeneutic.without_rule(name);
    }
    Ok(hermeneutic)
}

fn no_rule<'a>(id: &str, name: &str, known: impl Iterator<Item = &'a str>) -> String {
    let known: Vec<_> = known.collect();
    format!(
        "hermeneutic `{id}` has no rule `{name}` (rules: {})",
        known.join(", ")
    )
}

/// Runs `pipeline`, turning a panic into an `internal_error` report.
fn catch_internal_errors(
    pipeline: impl FnOnce() -> Result<Outcome, String>,
) -> Result<Outcome, String> {
    // Nothing the pipeline touched is used after a panic, so it cannot be seen half-updated.
    catch_unwind(AssertUnwindSafe(pipeline)).unwrap_or_else(|panic| {
        let message = panic_message(panic.as_ref());
        Ok(Outcome {
            code: EXIT_INTERNAL,
            report: to_json(&internal_error_report(message)),
            message: Some(format!("hermeneia: internal error: {message}")),
        })
    })
}

fn panic_message(panic: &(dyn Any + Send)) -> &str {
    if let Some(message) = panic.downcast_ref::<String>() {
        message
    } else if let Some(message) = panic.downcast_ref::<&str>() {
        message
    } else {
        "unknown failure"
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn a_panic_becomes_an_internal_error_report() {
        let detail = "detail";
        for outcome in [
            catch_internal_errors(|| panic!("broken: detail")),
            catch_internal_errors(|| panic!("broken: {detail}")),
        ] {
            let outcome = outcome.unwrap();
            assert_eq!(outcome.code, EXIT_INTERNAL);
            assert_eq!(
                serde_json::from_str::<Value>(&outcome.report).unwrap(),
                json!({
                    "status": "internal_error",
                    "atoms": [],
                    "relationships": [],
                    "diagnostics": [{
                        "code": "I001",
                        "severity": "error",
                        "message": "broken: detail",
                        "span": null,
                    }],
                })
            );
        }
    }
}
