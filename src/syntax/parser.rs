//! A hand-written, line-oriented parser for narration programs (the current grammar).
//!
//! See `docs/language.md` for the grammar. After an error the parser goes on at the next line,
//! so it reports every broken line. It then returns only the diagnostics, never a partly built
//! program.

use std::collections::HashMap;
use std::fmt;

use super::ast::{
    Arg, Atom, Expression, Header, Predication, Program, SourceSpan, Span, UncertainAspect,
    Uncertainty,
};

/// How many wrappers, such as `not(…)`, can be inside one another.
///
/// Far more than prose needs. Without a limit, a hostile line could overflow the stack, which
/// would end the process with no report.
pub const MAX_WRAPPERS: usize = 32;

/// The kind of syntax error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
    /// `E001`: a character, or the end of a line, that the grammar does not allow there.
    UnexpectedToken,
    /// `E002`: a string with no closing quote on its line.
    UnterminatedString,
    /// `E003`: an argument list that reaches the end of its line without a `)`.
    MissingClosingParen,
    /// `E004`: an annotation line that does not belong to an atom.
    AnnotationWithoutAtom,
    /// `E005`: a second annotation of a kind that an atom can have only once.
    RepeatedAnnotation,
    /// `E006`: an atom ID that an earlier atom already has.
    DuplicateAtomId,
    /// `E007`: an atom without an ID in a program that writes them, or the other way round.
    MixedAtomIds,
    /// `E008`: more than [`MAX_WRAPPERS`] wrappers inside one another.
    NestedTooDeeply,
    /// `E009`: a source span that ends before it starts, or an offset too large to record.
    InvalidSourceSpan,
    /// `E010`: a header after an atom, or a second header.
    MisplacedHeader,
}

impl DiagnosticCode {
    /// The code as it appears in diagnostics, such as `E001`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnexpectedToken => "E001",
            Self::UnterminatedString => "E002",
            Self::MissingClosingParen => "E003",
            Self::AnnotationWithoutAtom => "E004",
            Self::RepeatedAnnotation => "E005",
            Self::DuplicateAtomId => "E006",
            Self::MixedAtomIds => "E007",
            Self::NestedTooDeeply => "E008",
            Self::InvalidSourceSpan => "E009",
            Self::MisplacedHeader => "E010",
        }
    }
}

impl fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A located syntax error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxDiagnostic {
    pub code: DiagnosticCode,
    pub message: String,
    pub span: Span,
}

impl fmt::Display for SyntaxDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}: {}",
            self.span.line, self.span.column, self.code, self.message
        )
    }
}

impl std::error::Error for SyntaxDiagnostic {}

/// Parses a narration program.
///
/// # Errors
///
/// Returns every syntax error it finds, in textual order and at most one for each line. There is
/// always at least one. No partial program is returned.
pub fn parse(text: &str) -> Result<Program, Vec<SyntaxDiagnostic>> {
    let mut parser = Parser::default();
    let mut errors = Vec::new();
    for (index, raw) in text.split('\n').enumerate() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        errors.extend(parser.line(&mut Cursor::new(raw, index + 1)).err());
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    parser.close_atom();
    Ok(Program {
        header: parser.header,
        atoms: parser.atoms,
    })
}

/// What the lines read so far have in common.
///
/// After an error, this is what keeps one mistake from being reported again on later lines. When a
/// broken line leaves something unknown, later lines get the benefit of the doubt.
#[derive(Default)]
struct Parser {
    header: Option<Header>,
    /// The line of the first header that was in the right place, even if it is malformed.
    header_line: Option<usize>,
    atoms: Vec<Atom>,
    /// What an annotation line would belong to now.
    open: Option<OpenAtom>,
    ids: AtomIds,
}

/// The last atom, kept back while annotation lines may still follow it.
#[derive(Default)]
struct OpenAtom {
    /// `None` after a broken line that annotation lines may have been meant for. They are still
    /// checked, but have nothing to belong to.
    atom: Option<Atom>,
    /// The line of its `source`, even if that line is malformed.
    source_line: Option<usize>,
}

impl Parser {
    /// Parses one line. After an error, the parser is ready for the next one.
    fn line(&mut self, cur: &mut Cursor) -> Result<(), SyntaxDiagnostic> {
        let indent = cur.skip_ws();
        if cur.at_end() || cur.peek() == Some('#') {
            // Blank and comment lines end an atom: annotations must follow it directly.
            self.close_atom();
            Ok(())
        } else if indent > 0 {
            self.annotation_line(cur)
        } else if at_header(cur) {
            self.header_line(cur)
        } else {
            self.atom_line(cur)
        }
    }

    fn close_atom(&mut self) {
        self.atoms
            .extend(self.open.take().and_then(|open| open.atom));
    }

    /// An annotation line, with the cursor after the indentation.
    fn annotation_line(&mut self, cur: &mut Cursor) -> Result<(), SyntaxDiagnostic> {
        let start = cur.pos;
        let annotation = parse_annotation_keyword(cur).inspect_err(|_| {
            // This may be an atom line indented by mistake, so the lines after it may be its own.
            self.open = Some(OpenAtom::default());
        })?;
        let keyword = annotation.keyword();
        let is_source = matches!(annotation, Annotation::Source);
        let end = cur.pos;

        let Some(open) = &mut self.open else {
            // The lines directly after this one are misplaced for the same reason.
            self.open = Some(OpenAtom {
                atom: None,
                source_line: is_source.then_some(cur.line),
            });
            return Err(cur.error_at(
                DiagnosticCode::AnnotationWithoutAtom,
                format!("`{keyword}` line does not directly follow an atom"),
                start,
                end,
            ));
        };
        if is_source {
            if let Some(first) = open.source_line {
                return Err(cur.error_at(
                    DiagnosticCode::RepeatedAnnotation,
                    format!("second `{keyword}` line on one atom (the first is on line {first})"),
                    start,
                    end,
                ));
            }
            open.source_line = Some(cur.line);
        }

        let atom = open.atom.as_mut();
        match annotation {
            Annotation::Source => {
                let source = parse_annotation_string(cur, keyword)?;
                let source_span = parse_source_span(cur)?;
                finish_annotation(cur, keyword)?;
                if let Some(atom) = atom {
                    atom.source = Some(source);
                    atom.source_span = source_span;
                    atom.end_at(cur);
                }
            }
            Annotation::Marker => {
                let marker = parse_annotation_string(cur, keyword)?;
                finish_annotation(cur, keyword)?;
                if let Some(atom) = atom {
                    atom.markers.push(marker);
                    atom.end_at(cur);
                }
            }
            Annotation::Uncertain => {
                let uncertainty = parse_uncertainty(cur)?;
                finish_annotation(cur, keyword)?;
                if let Some(atom) = atom {
                    atom.uncertainties.push(uncertainty);
                    atom.end_at(cur);
                }
            }
        }
        Ok(())
    }

    /// A header line, with the cursor at its start.
    fn header_line(&mut self, cur: &mut Cursor) -> Result<(), SyntaxDiagnostic> {
        let misplaced = if let Some(first) = self.header_line {
            format!("second `{HEADER}` line (the first is on line {first})")
        } else if self.ids.style.is_some() {
            format!("`{HEADER}` line must come before the first atom")
        } else {
            self.header_line = Some(cur.line);
            self.open = None;
            self.header = Some(parse_header(cur)?);
            return Ok(());
        };
        // The atom stays open: without this line, annotations after it would belong to the atom.
        Err(cur.error_at(DiagnosticCode::MisplacedHeader, misplaced, 0, HEADER.len()))
    }

    /// An atom line, with the cursor at its start.
    fn atom_line(&mut self, cur: &mut Cursor) -> Result<(), SyntaxDiagnostic> {
        self.close_atom();
        // Until the whole line is known to be right, annotations after it belong to a broken atom.
        let open = self.open.insert(OpenAtom::default());

        let written = parse_atom_start(cur)?;
        let is_atom = written.is_some() || starts_with_call(cur);
        let expression = match parse_atom_expression(cur) {
            // Such as `a1 p(X)` or a line of prose. It says nothing about the IDs of other atoms.
            Err(error) if !is_atom => return Err(error),
            expression => expression,
        };
        // A broken expression does not hide the ID from later lines, but is reported first.
        let id = self
            .ids
            .resolve(cur, written.as_deref(), self.atoms.len() + 1);
        let expression = expression?;
        open.atom = Some(Atom {
            id: id?,
            expression,
            source: None,
            source_span: None,
            markers: vec![],
            uncertainties: vec![],
            span: Span {
                line: cur.line,
                column: 1,
                end_line: cur.line,
                end_column: cur.column(),
            },
        });
        Ok(())
    }
}

impl Atom {
    /// Extends the span to the cursor.
    fn end_at(&mut self, cur: &Cursor) {
        self.span.end_line = cur.line;
        self.span.end_column = cur.column();
    }
}

/// The word that starts a header line.
const HEADER: &str = "hermeneutic";

/// Whether the line starts with the word `hermeneutic`, with the cursor at its start.
///
/// `hermeneutic(…)` is an expression: only the parenthesis tells the two apart.
fn at_header(cur: &Cursor) -> bool {
    let mut rest = cur.chars.iter().copied();
    HEADER.chars().all(|c| rest.next() == Some(c))
        && rest
            .next()
            .is_none_or(|c| c != '(' && c != '_' && !c.is_ascii_alphanumeric())
}

/// `"hermeneutic" ws hermeneutic_id ws version`, with the cursor at the start of the line.
fn parse_header(cur: &mut Cursor) -> Result<Header, SyntaxDiagnostic> {
    cur.pos += HEADER.len();
    if cur.skip_ws() == 0 {
        return Err(cur.unexpected(&format!("whitespace after `{HEADER}`")));
    }
    if !cur.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
        return Err(cur.unexpected("the ID of a hermeneutic, such as `orpheus`"));
    }
    let id = cur.take_while(|c| c.is_ascii_alphanumeric() || c == '_');
    if cur.skip_ws() == 0 {
        return Err(cur.unexpected("whitespace and a version after the ID"));
    }
    let version = cur.take_while(|c| c.is_ascii_digit());
    if version.is_empty() {
        return Err(cur.unexpected("a whole-number version such as `1`"));
    }
    let end_column = cur.column();
    cur.skip_ws();
    if !cur.at_end() {
        return Err(cur.unexpected("the end of the line after the version"));
    }
    Ok(Header {
        id,
        version,
        span: Span {
            line: cur.line,
            column: 1,
            end_line: cur.line,
            end_column,
        },
    })
}

/// Settles atom IDs: either every atom has a written one, or the compiler assigns them all.
#[derive(Default)]
struct AtomIds {
    /// Whether the first atom has a written ID, and its line. Every other atom must agree. `None`
    /// until there is an atom.
    style: Option<(bool, usize)>,
    /// Written atom ID -> the line it was first defined on.
    seen: HashMap<String, usize>,
}

impl AtomIds {
    /// The ID of the atom on the cursor's line, given the `id` written there and the 1-based
    /// `position` of the atom in the program.
    fn resolve(
        &mut self,
        cur: &Cursor,
        id: Option<&str>,
        position: usize,
    ) -> Result<String, SyntaxDiagnostic> {
        let (written, first) = *self.style.get_or_insert((id.is_some(), cur.line));
        match id {
            Some(id) if !written => Err(cur.error_at(
                DiagnosticCode::MixedAtomIds,
                format!(
                    "atom has the ID `{id}`, but the atom on line {first} has none; \
                     give every atom an ID, or none"
                ),
                0,
                id.len(),
            )),
            Some(id) => {
                let first = *self.seen.entry(id.to_owned()).or_insert(cur.line);
                if first != cur.line {
                    return Err(cur.error_at(
                        DiagnosticCode::DuplicateAtomId,
                        format!("duplicate atom ID `{id}` (first defined on line {first})"),
                        0,
                        id.len(),
                    ));
                }
                Ok(id.to_owned())
            }
            None if written => Err(cur.error_at(
                DiagnosticCode::MixedAtomIds,
                format!(
                    "atom has no ID, but the atom on line {first} has one; \
                     give every atom an ID, or none"
                ),
                0,
                cur.chars.iter().take_while(|c| is_word(**c)).count(),
            )),
            None => Ok(format!("A{position}")),
        }
    }
}

/// `[ atom_id ws ]`, with the cursor at the start of an atom line.
fn parse_atom_start(cur: &mut Cursor) -> Result<Option<String>, SyntaxDiagnostic> {
    match cur.peek() {
        Some('A') => parse_atom_id(cur).map(Some),
        Some(c) if c.is_ascii_lowercase() => Ok(None),
        _ => Err(cur.unexpected("an atom ID such as `A1`, or a predicate name")),
    }
}

/// Whether what follows the cursor starts like an expression: a word, then `(`.
fn starts_with_call(cur: &Cursor) -> bool {
    cur.chars[cur.pos..].iter().find(|c| !is_word(**c)) == Some(&'(')
}

/// The expression of an atom line. Only whitespace can follow it, and the cursor is left before
/// that.
fn parse_atom_expression(cur: &mut Cursor) -> Result<Expression, SyntaxDiagnostic> {
    let expression = parse_expression(cur, 0)?;
    let end = cur.pos;
    cur.skip_ws();
    if !cur.at_end() {
        return Err(cur.unexpected("the end of the line after the expression"));
    }
    cur.pos = end;
    Ok(expression)
}

/// Whether `c` can be part of a predicate, wrapper or `opaque`.
fn is_word(c: char) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'
}

/// `atom_id ws`, with the cursor on the `A`.
fn parse_atom_id(cur: &mut Cursor) -> Result<String, SyntaxDiagnostic> {
    cur.bump();
    let digits = cur.take_while(|c| c.is_ascii_digit());
    if digits.is_empty() {
        return Err(cur.unexpected("a digit in the atom ID"));
    }
    if cur.skip_ws() == 0 {
        return Err(cur.unexpected("whitespace after the atom ID"));
    }
    Ok(format!("A{digits}"))
}

/// `plain | wrapped | opaque`, with the cursor at its first word.
///
/// `depth` is the number of wrappers already open around this expression.
fn parse_expression(cur: &mut Cursor, depth: usize) -> Result<Expression, SyntaxDiagnostic> {
    if !cur.peek().is_some_and(|c| c.is_ascii_lowercase()) {
        return Err(cur.unexpected(if depth == 0 {
            "a predicate name starting with a lowercase letter"
        } else {
            "an expression such as `leaves(Orpheus)`"
        }));
    }
    let start = cur.pos;
    let word = cur.take_while(is_word);
    if cur.peek() != Some('(') {
        return Err(cur.unexpected(&format!("`(` after `{word}`")));
    }
    let open_column = cur.column();
    cur.bump();

    let wrapper: fn(Box<Expression>) -> Expression = match word.as_str() {
        "not" => Expression::Not,
        "possibly" => Expression::Possibly,
        "must" => Expression::Must,
        "opaque" => return parse_opaque_text(cur, open_column).map(Expression::Opaque),
        "says" => {
            check_depth(cur, depth, start)?;
            let speaker = parse_speaker(cur, open_column)?;
            let content = Box::new(parse_wrapped_expression(cur, depth, open_column)?);
            return Ok(Expression::Says { speaker, content });
        }
        _ => {
            return Ok(Expression::Plain(Predication {
                predicate: word,
                args: parse_arguments(cur, open_column)?,
            }));
        }
    };
    check_depth(cur, depth, start)?;
    parse_wrapped_expression(cur, depth, open_column)
        .map(Box::new)
        .map(wrapper)
}

/// Rejects a wrapper that has `MAX_WRAPPERS` around it already. Its name starts at `start`, and
/// the cursor is just after its `(`.
fn check_depth(cur: &Cursor, depth: usize, start: usize) -> Result<(), SyntaxDiagnostic> {
    if depth < MAX_WRAPPERS {
        return Ok(());
    }
    Err(cur.error_at(
        DiagnosticCode::NestedTooDeeply,
        format!("expression has more than {MAX_WRAPPERS} wrappers inside one another"),
        start,
        cur.pos - 1,
    ))
}

/// `string ")"`, with the cursor just after the `(` of `opaque`.
fn parse_opaque_text(cur: &mut Cursor, open_column: usize) -> Result<String, SyntaxDiagnostic> {
    cur.skip_ws();
    match cur.peek() {
        Some('"') => {}
        None => return Err(cur.missing_paren(open_column)),
        Some(_) => return Err(cur.unexpected("a quoted string in `opaque`")),
    }
    let text = parse_string(cur)?;
    cur.skip_ws();
    match cur.peek() {
        Some(')') => {
            cur.bump();
            Ok(text)
        }
        None => Err(cur.missing_paren(open_column)),
        Some(_) => Err(cur.unexpected("`)` after the opaque text")),
    }
}

/// `argument ","`, with the cursor just after the `(` of `says`.
fn parse_speaker(cur: &mut Cursor, open_column: usize) -> Result<Arg, SyntaxDiagnostic> {
    cur.skip_ws();
    if cur.at_end() {
        return Err(cur.missing_paren(open_column));
    }
    let speaker = parse_argument(cur)?;
    cur.skip_ws();
    match cur.peek() {
        Some(',') => {
            cur.bump();
            Ok(speaker)
        }
        None => Err(cur.missing_paren(open_column)),
        Some(_) => Err(cur.unexpected("`,` and what the speaker says")),
    }
}

/// `expression ")"`, the last part of a wrapper that has `depth` others around it.
fn parse_wrapped_expression(
    cur: &mut Cursor,
    depth: usize,
    open_column: usize,
) -> Result<Expression, SyntaxDiagnostic> {
    cur.skip_ws();
    if cur.at_end() {
        return Err(cur.missing_paren(open_column));
    }
    let expression = parse_expression(cur, depth + 1)?;
    cur.skip_ws();
    match cur.peek() {
        Some(')') => {
            cur.bump();
            Ok(expression)
        }
        None => Err(cur.missing_paren(open_column)),
        Some(_) => Err(cur.unexpected("`)` after the wrapped expression")),
    }
}

/// `[ argument { "," argument } ] ")"`, allowing whitespace around arguments.
fn parse_arguments(cur: &mut Cursor, open_column: usize) -> Result<Vec<Arg>, SyntaxDiagnostic> {
    let mut args = Vec::new();
    cur.skip_ws();
    if cur.peek() == Some(')') {
        cur.bump();
        return Ok(args);
    }
    loop {
        cur.skip_ws();
        if cur.at_end() {
            return Err(cur.missing_paren(open_column));
        }
        args.push(parse_argument(cur)?);
        cur.skip_ws();
        match cur.peek() {
            Some(',') => cur.bump(),
            Some(')') => {
                cur.bump();
                return Ok(args);
            }
            None => return Err(cur.missing_paren(open_column)),
            Some(_) => return Err(cur.unexpected("`,` or `)`")),
        }
    }
}

/// `constant | string`.
fn parse_argument(cur: &mut Cursor) -> Result<Arg, SyntaxDiagnostic> {
    match cur.peek() {
        Some('"') => parse_string(cur).map(Arg::String),
        Some(c) if c.is_ascii_uppercase() => Ok(Arg::Constant(
            cur.take_while(|c| c.is_ascii_alphanumeric() || c == '_'),
        )),
        _ => Err(cur.unexpected("a constant (starting with an uppercase letter) or a string")),
    }
}

/// The kinds of annotation line.
#[derive(Debug, Clone, Copy)]
enum Annotation {
    Source,
    Marker,
    Uncertain,
}

impl Annotation {
    const fn keyword(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Marker => "marker",
            Self::Uncertain => "uncertain",
        }
    }
}

/// The keyword that starts an annotation line, with the cursor after the indentation.
fn parse_annotation_keyword(cur: &mut Cursor) -> Result<Annotation, SyntaxDiagnostic> {
    let start = cur.pos;
    let word = cur.take_while(|c| c.is_ascii_alphanumeric() || c == '_');
    match word.as_str() {
        "source" => Ok(Annotation::Source),
        "marker" => Ok(Annotation::Marker),
        "uncertain" => Ok(Annotation::Uncertain),
        _ => {
            cur.pos = start;
            Err(cur.unexpected("`source`, `marker` or `uncertain` on an indented line"))
        }
    }
}

/// `ws string` after `after`, the word before the string. Leaves the cursor just after the
/// closing quote.
fn parse_annotation_string(cur: &mut Cursor, after: &str) -> Result<String, SyntaxDiagnostic> {
    if cur.skip_ws() == 0 {
        return Err(cur.unexpected(&format!("whitespace after `{after}`")));
    }
    if cur.peek() != Some('"') {
        return Err(cur.unexpected(&format!("a quoted string after `{after}`")));
    }
    parse_string(cur)
}

/// `[ ws "at" ws offset ".." offset ]`, with the cursor just after the `source` string.
fn parse_source_span(cur: &mut Cursor) -> Result<Option<SourceSpan>, SyntaxDiagnostic> {
    let string_end = cur.pos;
    let gap = cur.skip_ws();
    if cur.at_end() {
        cur.pos = string_end;
        return Ok(None);
    }
    let word_start = cur.pos;
    if gap == 0 || cur.take_while(|c| c.is_ascii_alphanumeric() || c == '_') != "at" {
        cur.pos = word_start;
        return Err(
            cur.unexpected("` at START..END` or the end of the line after the source string")
        );
    }
    if cur.skip_ws() == 0 {
        return Err(cur.unexpected("whitespace after `at`"));
    }
    let span_start = cur.pos;
    let start = parse_offset(cur)?;
    for _ in 0..2 {
        if cur.peek() != Some('.') {
            return Err(cur.unexpected("`..` between the offsets"));
        }
        cur.bump();
    }
    let end = parse_offset(cur)?;
    if end < start {
        return Err(cur.error_at(
            DiagnosticCode::InvalidSourceSpan,
            format!("source span ends at {end}, before it starts at {start}"),
            span_start,
            cur.pos,
        ));
    }
    Ok(Some(SourceSpan { start, end }))
}

/// `digit { digit }`.
fn parse_offset(cur: &mut Cursor) -> Result<u32, SyntaxDiagnostic> {
    let start = cur.pos;
    let digits = cur.take_while(|c| c.is_ascii_digit());
    if digits.is_empty() {
        return Err(cur.unexpected("a character offset such as `0`"));
    }
    // Only digits, so the one way to fail is to be too large.
    digits.parse().map_err(|_| {
        cur.error_at(
            DiagnosticCode::InvalidSourceSpan,
            format!("source offset is larger than {}", u32::MAX),
            start,
            cur.pos,
        )
    })
}

/// `ws aspect ws string`, with the cursor just after `uncertain`.
fn parse_uncertainty(cur: &mut Cursor) -> Result<Uncertainty, SyntaxDiagnostic> {
    if cur.skip_ws() == 0 {
        return Err(cur.unexpected("whitespace after `uncertain`"));
    }
    let start = cur.pos;
    let word = cur.take_while(|c| c.is_ascii_alphanumeric() || c == '_');
    let about = match word.as_str() {
        "segmentation" => UncertainAspect::Segmentation,
        "reference" => UncertainAspect::Reference,
        "meaning" => UncertainAspect::Meaning,
        _ => {
            cur.pos = start;
            return Err(
                cur.unexpected("`segmentation`, `reference` or `meaning` after `uncertain`")
            );
        }
    };
    let note = parse_annotation_string(cur, &word)?;
    Ok(Uncertainty { about, note })
}

/// Checks that only whitespace is left on an annotation line, and leaves the cursor before it.
fn finish_annotation(cur: &mut Cursor, keyword: &str) -> Result<(), SyntaxDiagnostic> {
    let end = cur.pos;
    cur.skip_ws();
    if !cur.at_end() {
        return Err(cur.unexpected(&format!("the end of the `{keyword}` line")));
    }
    cur.pos = end;
    Ok(())
}

/// A double-quoted string on one line. `\"` and `\\` are the only escapes.
fn parse_string(cur: &mut Cursor) -> Result<String, SyntaxDiagnostic> {
    let open = cur.pos;
    cur.bump();
    let mut value = String::new();
    loop {
        match cur.peek() {
            None => {
                return Err(cur.error_at(
                    DiagnosticCode::UnterminatedString,
                    "string has no closing `\"` on this line".to_owned(),
                    open,
                    cur.chars.len(),
                ));
            }
            Some('"') => {
                cur.bump();
                return Ok(value);
            }
            Some('\\') => {
                cur.bump();
                match cur.peek() {
                    Some(c @ ('"' | '\\')) => {
                        value.push(c);
                        cur.bump();
                    }
                    // A lone backslash at the end of the line leaves the string unclosed.
                    None => {}
                    Some(_) => return Err(cur.unexpected("`\"` or `\\` after `\\` in a string")),
                }
            }
            Some(c) => {
                value.push(c);
                cur.bump();
            }
        }
    }
}

/// A position within one line of the program.
struct Cursor {
    chars: Vec<char>,
    /// 0-based index into `chars`.
    pos: usize,
    /// 1-based line number.
    line: usize,
}

impl Cursor {
    fn new(text: &str, line: usize) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
            line,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn at_end(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn bump(&mut self) {
        self.pos += 1;
    }

    /// The 1-based column of the cursor.
    fn column(&self) -> usize {
        self.pos + 1
    }

    /// Skips spaces and tabs and returns how many were skipped.
    fn skip_ws(&mut self) -> usize {
        self.take_while(|c| c == ' ' || c == '\t').chars().count()
    }

    fn take_while(&mut self, keep: impl Fn(char) -> bool) -> String {
        let start = self.pos;
        while self.peek().is_some_and(&keep) {
            self.bump();
        }
        self.chars[start..self.pos].iter().collect()
    }

    /// A diagnostic for the 0-based character range `start..end` of this line.
    fn error_at(
        &self,
        code: DiagnosticCode,
        message: String,
        start: usize,
        end: usize,
    ) -> SyntaxDiagnostic {
        SyntaxDiagnostic {
            code,
            message,
            span: Span {
                line: self.line,
                column: start + 1,
                end_line: self.line,
                end_column: end + 1,
            },
        }
    }

    /// `E001` at the cursor: one character, or zero width at the end of the line.
    fn unexpected(&self, expected: &str) -> SyntaxDiagnostic {
        match self.peek() {
            Some(c) => self.error_at(
                DiagnosticCode::UnexpectedToken,
                format!("unexpected `{c}`; expected {expected}"),
                self.pos,
                self.pos + 1,
            ),
            None => self.error_at(
                DiagnosticCode::UnexpectedToken,
                format!("unexpected end of line; expected {expected}"),
                self.pos,
                self.pos,
            ),
        }
    }

    /// `E003`, zero width at the end of the line, where the `)` is missing.
    fn missing_paren(&self, open_column: usize) -> SyntaxDiagnostic {
        let end = self.chars.len();
        self.error_at(
            DiagnosticCode::MissingClosingParen,
            format!("missing `)` to close the argument list opened at column {open_column}"),
            end,
            end,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn constant(name: &str) -> Arg {
        Arg::Constant(name.to_owned())
    }

    fn string(value: &str) -> Arg {
        Arg::String(value.to_owned())
    }

    fn plain(predicate: &str, args: Vec<Arg>) -> Expression {
        Expression::Plain(Predication {
            predicate: predicate.to_owned(),
            args,
        })
    }

    fn args(atom: &Atom) -> &[Arg] {
        &atom.expression.as_plain().unwrap().args
    }

    /// The expression of the one-atom program `A1 <text>`.
    fn expression(text: &str) -> Expression {
        parse(&format!("A1 {text}"))
            .unwrap()
            .atoms
            .remove(0)
            .expression
    }

    fn span(line: usize, column: usize, end_line: usize, end_column: usize) -> Span {
        Span {
            line,
            column,
            end_line,
            end_column,
        }
    }

    /// The only syntax error in `text`.
    fn error(text: &str) -> SyntaxDiagnostic {
        let mut errors = parse(text).expect_err("expected a syntax error");
        assert_eq!(errors.len(), 1, "{text:?}: {errors:?}");
        errors.remove(0)
    }

    /// The line and code of every syntax error in `text`.
    fn errors(text: &str) -> Vec<(usize, &'static str)> {
        parse(text)
            .expect_err("expected a syntax error")
            .iter()
            .map(|e| (e.span.line, e.code.as_str()))
            .collect()
    }

    #[test]
    fn empty_program_has_no_atoms() {
        assert_eq!(parse("").unwrap().atoms, []);
        assert_eq!(parse("\n\n   \n").unwrap().atoms, []);
    }

    #[test]
    fn single_atom_without_source() {
        let program = parse("A1 loses_again(Orpheus, Eurydice)").unwrap();
        assert_eq!(
            program.atoms,
            [Atom {
                id: "A1".to_owned(),
                expression: plain(
                    "loses_again",
                    vec![constant("Orpheus"), constant("Eurydice")]
                ),
                source: None,
                source_span: None,
                markers: vec![],
                uncertainties: vec![],
                span: span(1, 1, 1, 34),
            }]
        );
    }

    #[test]
    fn atom_with_source_spans_both_lines() {
        let program = parse("A1 p(X)\n  source \"Quote.\"\n").unwrap();
        let atom = &program.atoms[0];
        assert_eq!(atom.source.as_deref(), Some("Quote."));
        assert_eq!(atom.span, span(1, 1, 2, 18));
    }

    #[test]
    fn annotations_come_in_any_order_and_markers_repeat() {
        let text = "A1 p(X)\n  marker \"So\"\n  source \"So, then.\"\n  marker \"then\"\nA2 q(Y)";
        let program = parse(text).unwrap();
        let atom = &program.atoms[0];
        assert_eq!(atom.source.as_deref(), Some("So, then."));
        assert_eq!(atom.markers, ["So", "then"]);
        assert_eq!(atom.span, span(1, 1, 4, 16));
        assert_eq!(program.atoms[1].markers, [""; 0]);
    }

    #[test]
    fn a_marker_does_not_need_a_source() {
        let program = parse("A1 p(X)\n  marker \"Therefore\"").unwrap();
        assert_eq!(program.atoms[0].source, None);
        assert_eq!(program.atoms[0].markers, ["Therefore"]);
    }

    #[test]
    fn a_source_line_can_say_where_the_quotation_is() {
        let program = parse("A1 p(X)\n  source \"x\"\t at  3..12  ").unwrap();
        let atom = &program.atoms[0];
        assert_eq!(atom.source.as_deref(), Some("x"));
        assert_eq!(atom.source_span, Some(SourceSpan { start: 3, end: 12 }));
        assert_eq!(atom.span, span(1, 1, 2, 24));

        for (offsets, start, end) in [("4..4", 4, 4), ("0..4294967295", 0, u32::MAX)] {
            let program = parse(&format!("A1 p(X)\n  source \"x\" at {offsets}")).unwrap();
            assert_eq!(
                program.atoms[0].source_span,
                Some(SourceSpan { start, end })
            );
        }
    }

    #[test]
    fn uncertainties_repeat_and_keep_their_order() {
        let text = "A1 p(X)\n  uncertain meaning \"a \\\"b\\\"\"\n  source \"x\"\n  \
                    uncertain segmentation \"c\"\n  uncertain reference \"d\"\n  \
                    uncertain meaning \"e\"";
        let program = parse(text).unwrap();
        let atom = &program.atoms[0];
        let found: Vec<_> = atom
            .uncertainties
            .iter()
            .map(|u| (u.about, u.note.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                (UncertainAspect::Meaning, "a \"b\""),
                (UncertainAspect::Segmentation, "c"),
                (UncertainAspect::Reference, "d"),
                (UncertainAspect::Meaning, "e"),
            ]
        );
        assert_eq!(atom.span, span(1, 1, 6, 24));
    }

    #[test]
    fn malformed_source_spans_and_uncertainties_are_located() {
        use DiagnosticCode::{InvalidSourceSpan, UnexpectedToken, UnterminatedString};
        let cases = [
            ("source \"x\" at 12..3", InvalidSourceSpan, 17, 22), // ends before it starts
            ("source \"x\" at 0..4294967296", InvalidSourceSpan, 20, 30), // too large
            ("source \"x\"at 0..3", UnexpectedToken, 13, 14),     // no whitespace before `at`
            ("source \"x\" to 0..3", UnexpectedToken, 14, 15),    // not `at`
            ("source \"x\" at", UnexpectedToken, 16, 16),         // no span
            ("source \"x\" at -1..3", UnexpectedToken, 17, 18),   // not a digit
            ("source \"x\" at 0.3", UnexpectedToken, 19, 20),     // one dot
            ("source \"x\" at 0 ..3", UnexpectedToken, 18, 19),   // a space inside the span
            ("source \"x\" at 0..", UnexpectedToken, 20, 20),     // no end
            ("source \"x\" at 0..3 4", UnexpectedToken, 22, 23),  // trailing text
            ("marker \"x\" at 0..3", UnexpectedToken, 14, 15),    // only `source` has a span
            ("uncertain \"x\"", UnexpectedToken, 13, 14),         // no aspect
            ("uncertain tone \"x\"", UnexpectedToken, 13, 14),    // unknown aspect
            ("uncertain meaning", UnexpectedToken, 20, 20),       // no note
            ("uncertain meaning x", UnexpectedToken, 21, 22),     // not a string
            ("uncertain meaning \"x", UnterminatedString, 21, 23),
        ];
        for (line, code, column, end_column) in cases {
            let diagnostic = error(&format!("A1 p(X)\n  {line}"));
            assert_eq!(diagnostic.code, code, "{line:?}: {diagnostic}");
            assert_eq!(
                diagnostic.span,
                span(2, column, 2, end_column),
                "{line:?}: {diagnostic}"
            );
        }
    }

    #[test]
    fn empty_argument_list_and_whitespace_around_arguments() {
        let program = parse("A1 p()\nA2 q( X ,Y )\nA3 r( )").unwrap();
        assert_eq!(args(&program.atoms[0]), []);
        assert_eq!(args(&program.atoms[1]), [constant("X"), constant("Y")]);
        assert_eq!(args(&program.atoms[2]), []);
    }

    #[test]
    fn string_arguments_unescape_quotes_and_backslashes() {
        let program = parse(r#"A1 p(Orpheus, "she said \"wait\" \\ twice")"#).unwrap();
        assert_eq!(
            args(&program.atoms[0]),
            [constant("Orpheus"), string(r#"she said "wait" \ twice"#)]
        );
    }

    #[test]
    fn comments_and_blank_lines_are_skipped() {
        let text = "# heading\n\nA1 p(X)\n   # indented comment\n\nA2 q(Y)\n  source \"y\"\n";
        let program = parse(text).unwrap();
        let ids: Vec<_> = program.atoms.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["A1", "A2"]);
        assert_eq!(program.atoms[0].source, None);
        assert_eq!(program.atoms[1].span, span(6, 1, 7, 13));
    }

    #[test]
    fn crlf_line_endings_are_accepted() {
        let program = parse("A1 p(X)\r\n  source \"x\"\r\n").unwrap();
        assert_eq!(program.atoms[0].span, span(1, 1, 2, 13));
    }

    #[test]
    fn columns_count_characters_not_bytes() {
        let source_line = "  source \"Εὐρυδίκη\"";
        let program = parse(&format!("A1 p(\"Eurydikē\")\n{source_line}")).unwrap();
        assert!(source_line.len() > source_line.chars().count());
        assert_eq!(
            program.atoms[0].span,
            span(1, 1, 2, source_line.chars().count() + 1)
        );
    }

    #[test]
    fn e001_unexpected_token() {
        let cases = [
            ("B1 p(X)", 1, 2),                 // not an atom ID
            ("a1 p(X)", 3, 4),                 // lowercase, so read as a predicate
            ("A p(X)", 2, 3),                  // no digits
            ("A1p(X)", 3, 4),                  // no whitespace after the ID
            ("A1 P(X)", 4, 5),                 // uppercase predicate
            ("A1 p X", 5, 6),                  // no `(`
            ("A1 p(x)", 6, 7),                 // lowercase argument
            ("A1 p(X Y)", 8, 9),               // missing comma
            ("A1 p(X) extra", 9, 10),          // trailing text
            ("A1", 3, 3),                      // end of line after the ID
            ("A1 p(\"a\\n\")", 9, 10),         // unknown escape
            ("A1 p(X)\n  sauce \"x\"", 3, 4),  // not an annotation
            ("A1 p(X)\n  source x", 10, 11),   // source without a string
            ("A1 p(X)\n  marker x", 10, 11),   // marker without a string
            ("A1 p(X)\n  marker\"x\"", 9, 10), // no whitespace after the keyword
        ];
        for (text, column, end_column) in cases {
            let diagnostic = error(text);
            assert_eq!(diagnostic.code, DiagnosticCode::UnexpectedToken, "{text:?}");
            assert_eq!(
                (diagnostic.span.column, diagnostic.span.end_column),
                (column, end_column),
                "{text:?}: {diagnostic}"
            );
        }
    }

    #[test]
    fn e002_unterminated_string() {
        let diagnostic = error("A1 p(\"open)");
        assert_eq!(diagnostic.code, DiagnosticCode::UnterminatedString);
        assert_eq!(diagnostic.span, span(1, 6, 1, 12));

        let diagnostic = error("A1 p(X)\n  source \"open");
        assert_eq!(diagnostic.code, DiagnosticCode::UnterminatedString);
        assert_eq!(diagnostic.span, span(2, 10, 2, 15));

        let diagnostic = error("A1 p(\"ends in backslash\\");
        assert_eq!(diagnostic.code, DiagnosticCode::UnterminatedString);
    }

    #[test]
    fn e003_missing_closing_paren_points_to_end_of_line() {
        let text = "A1 looks_back(Orpheus, Eurydice";
        let diagnostic = error(text);
        assert_eq!(diagnostic.code, DiagnosticCode::MissingClosingParen);
        assert_eq!(diagnostic.span, span(1, 32, 1, 32));
        assert_eq!(diagnostic.span.column, text.len() + 1);

        for text in ["A1 p(", "A1 p(X,", "A1 p(X, "] {
            assert_eq!(
                error(text).code,
                DiagnosticCode::MissingClosingParen,
                "{text:?}"
            );
        }
    }

    #[test]
    fn e004_annotation_line_without_atom() {
        let cases = [
            ("  source \"x\"", 1),                            // first line
            ("A1 p(X)\n\n  source \"x\"", 3),                 // after a blank line
            ("A1 p(X)\n# c\n  source \"x\"", 3),              // after a comment
            ("  source \"unterminated", 1),                   // reported before the string is read
            ("A1 p(X)\n  source \"x\"\n\n  marker \"y\"", 4), // after an annotated atom
        ];
        for (text, line) in cases {
            let diagnostic = error(text);
            assert_eq!(
                diagnostic.code,
                DiagnosticCode::AnnotationWithoutAtom,
                "{text:?}"
            );
            assert_eq!(diagnostic.span, span(line, 3, line, 9), "{text:?}");
        }
    }

    #[test]
    fn e005_second_source_line() {
        for between in ["", "  marker \"m\"\n"] {
            let text = format!("A1 p(X)\n  source \"x\"\n{between}  source \"y\"");
            let line = text.lines().count();
            let diagnostic = error(&text);
            assert_eq!(diagnostic.code, DiagnosticCode::RepeatedAnnotation);
            assert_eq!(diagnostic.span, span(line, 3, line, 9), "{text:?}");
        }
    }

    #[test]
    fn e006_duplicate_atom_id() {
        let diagnostic = error("# c\nA1 p(X)\nA10 r(Z)\nA10 q(Y)");
        assert_eq!(diagnostic.code, DiagnosticCode::DuplicateAtomId);
        assert_eq!(diagnostic.span, span(4, 1, 4, 4));
        assert!(diagnostic.message.contains("line 3"), "{diagnostic}");
    }

    #[test]
    fn e007_mixed_atom_ids() {
        let cases = [
            ("A1 p(X)\nA2 q(Y)\nloses(Z)", span(3, 1, 3, 6)), // the predicate
            ("p(X)\nq(Y)\nA3 r(Z)", span(3, 1, 3, 3)),        // the ID
            ("p(X)\nA1 q(Y)", span(2, 1, 2, 3)),              // not a duplicate of an assigned ID
        ];
        for (text, expected) in cases {
            let diagnostic = error(text);
            assert_eq!(diagnostic.code, DiagnosticCode::MixedAtomIds, "{text:?}");
            assert_eq!(diagnostic.span, expected, "{text:?}");
            assert!(diagnostic.message.contains("line 1"), "{diagnostic}");
        }
    }

    #[test]
    fn wrappers_nest_in_the_order_written() {
        let p = || Box::new(plain("p", vec![constant("X")]));
        assert_eq!(expression("not(p(X))"), Expression::Not(p()));
        assert_eq!(expression("possibly( p(X) )"), Expression::Possibly(p()));
        assert_eq!(expression("must(p(X))"), Expression::Must(p()));
        assert_eq!(
            expression("says(\"a voice\" , p(X))"),
            Expression::Says {
                speaker: string("a voice"),
                content: p(),
            }
        );
        assert_eq!(
            expression("says(Y, not(possibly(p(X))))"),
            Expression::Says {
                speaker: constant("Y"),
                content: Box::new(Expression::Not(Box::new(Expression::Possibly(p())))),
            }
        );
        assert_ne!(
            expression("not(possibly(p(X)))"),
            expression("possibly(not(p(X)))")
        );
    }

    #[test]
    fn only_the_whole_word_is_reserved() {
        assert_eq!(expression("not_yet()"), plain("not_yet", vec![]));
        assert_eq!(expression("must2()"), plain("must2", vec![]));
        assert_eq!(expression("opaque_glass()"), plain("opaque_glass", vec![]));
    }

    #[test]
    fn opaque_text_is_kept_alone_and_inside_wrappers() {
        let opaque = |text: &str| Expression::Opaque(text.to_owned());
        assert_eq!(
            expression(r#"opaque( "a \"dark\" sea" )"#),
            opaque(r#"a "dark" sea"#)
        );
        assert_eq!(
            expression(r#"says(Y, not(opaque("words")))"#),
            Expression::Says {
                speaker: constant("Y"),
                content: Box::new(Expression::Not(Box::new(opaque("words")))),
            }
        );
    }

    #[test]
    fn malformed_opaque_expressions_are_located() {
        use DiagnosticCode::{MissingClosingParen, UnexpectedToken, UnterminatedString};
        let cases = [
            ("opaque()", UnexpectedToken, 8),              // no text
            ("opaque(X)", UnexpectedToken, 8),             // a constant
            ("opaque(p(X))", UnexpectedToken, 8),          // an expression
            ("opaque(\"a\", \"b\")", UnexpectedToken, 11), // one string only
            ("opaque \"a\"", UnexpectedToken, 7),          // no `(`
            ("p(opaque(\"a\"))", UnexpectedToken, 3),      // not an argument
            ("not(opaque(\"a\") X)", UnexpectedToken, 17), // trailing text in a wrapper
            ("opaque(\"a)", UnterminatedString, 8),
            ("opaque(", MissingClosingParen, 8),
            ("opaque(\"a\"", MissingClosingParen, 11),
        ];
        for (text, code, column) in cases {
            let diagnostic = error(text);
            assert_eq!(diagnostic.code, code, "{text:?}: {diagnostic}");
            assert_eq!(diagnostic.span.column, column, "{text:?}: {diagnostic}");
        }
    }

    #[test]
    fn an_atom_without_an_id_can_start_with_a_wrapper() {
        let program = parse("not(p(X))\nq(Y)").unwrap();
        assert_eq!(program.atoms[0].id, "A1");
        let diagnostic = error("A1 p(X)\nnot(q(Y))");
        assert_eq!(diagnostic.code, DiagnosticCode::MixedAtomIds);
        assert_eq!(diagnostic.span, span(2, 1, 2, 4));
    }

    #[test]
    fn malformed_wrappers_are_located() {
        use DiagnosticCode::{MissingClosingParen, UnexpectedToken};
        let cases = [
            ("not()", UnexpectedToken, 5),                // nothing inside
            ("not(X)", UnexpectedToken, 5),               // an argument, not an expression
            ("not(p(X), q(Y))", UnexpectedToken, 9),      // one expression only
            ("says(Y)", UnexpectedToken, 7),              // nothing said
            ("says(p(X))", UnexpectedToken, 6),           // no speaker
            ("says(Y, \"words\")", UnexpectedToken, 9),   // a bare string
            ("says(Y, p(X), q(X))", UnexpectedToken, 13), // two things said
            ("p(not(q(X)))", UnexpectedToken, 3),         // a wrapper is not an argument
            ("not(", MissingClosingParen, 5),
            ("not(p(X)", MissingClosingParen, 9),
            ("says(", MissingClosingParen, 6),
            ("says(Y", MissingClosingParen, 7),
            ("says(Y,", MissingClosingParen, 8),
        ];
        for (text, code, column) in cases {
            let diagnostic = error(text);
            assert_eq!(diagnostic.code, code, "{text:?}: {diagnostic}");
            assert_eq!(diagnostic.span.column, column, "{text:?}: {diagnostic}");
        }
    }

    #[test]
    fn e008_too_many_wrappers() {
        let nested = |n: usize| format!("{}p(X){}", "not(".repeat(n), ")".repeat(n));
        assert!(parse(&nested(MAX_WRAPPERS)).is_ok());

        let column = MAX_WRAPPERS * 4 + 1;
        for n in [MAX_WRAPPERS + 1, 100_000] {
            let diagnostic = error(&nested(n));
            assert_eq!(diagnostic.code, DiagnosticCode::NestedTooDeeply);
            assert_eq!(diagnostic.span, span(1, column, 1, column + 3));
        }
    }

    #[test]
    fn omitted_ids_are_assigned_by_position() {
        let text = "# c\np(X)\n  source \"x\"\n\nq(Y)\nr(Z)";
        let program = parse(text).unwrap();
        let ids: Vec<_> = program.atoms.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["A1", "A2", "A3"]);
        assert_eq!(program.atoms[0].span, span(2, 1, 3, 13));
        assert_eq!(program.atoms[1].span, span(5, 1, 5, 5));
    }

    #[test]
    fn written_ids_need_not_follow_position() {
        let program = parse("A7 p(X)\nA2 q(Y)").unwrap();
        let ids: Vec<_> = program.atoms.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["A7", "A2"]);
    }

    #[test]
    fn a_header_can_come_before_the_first_atom() {
        let program = parse("# c\n\nhermeneutic  Late_2\t07 \r\n\nA1 p(X)").unwrap();
        assert_eq!(
            program.header,
            Some(Header {
                id: "Late_2".to_owned(),
                version: "07".to_owned(),
                span: span(3, 1, 3, 23),
            })
        );
        assert_eq!(program.atoms.len(), 1);

        assert_eq!(parse("A1 p(X)").unwrap().header, None);
        assert_eq!(parse("hermeneutic orpheus 1").unwrap().atoms, []);
    }

    #[test]
    fn hermeneutic_can_still_be_a_predicate() {
        for text in ["hermeneutic(X)", "hermeneutic_2(X)", "A1 hermeneutic(X)"] {
            let program = parse(text).unwrap();
            assert_eq!(program.header, None, "{text:?}");
            assert_eq!(program.atoms.len(), 1, "{text:?}");
        }
    }

    #[test]
    fn malformed_headers_are_located() {
        let cases = [
            ("hermeneutic", 12),
            ("hermeneutic: orpheus 1", 12),
            ("hermeneutic ", 13),
            ("hermeneutic 1", 13),
            ("hermeneutic orpheus", 20),
            ("hermeneutic Readings.Orpheus 1", 21),
            ("hermeneutic orpheus v1", 21),
            ("hermeneutic orpheus 1.0", 22),
            ("hermeneutic orpheus 1 # c", 23),
        ];
        for (text, column) in cases {
            let diagnostic = error(text);
            assert_eq!(
                diagnostic.code,
                DiagnosticCode::UnexpectedToken,
                "{text:?}: {diagnostic}"
            );
            assert_eq!(diagnostic.span.column, column, "{text:?}: {diagnostic}");
        }
        // A header is not an atom, so an annotation cannot follow it.
        let diagnostic = error("hermeneutic orpheus 1\n  marker \"x\"");
        assert_eq!(diagnostic.code, DiagnosticCode::AnnotationWithoutAtom);
    }

    #[test]
    fn e010_misplaced_header() {
        let cases = [
            ("A1 p(X)\nhermeneutic orpheus 1", 2, "before the first atom"),
            ("p(X)\n\nhermeneutic orpheus 1", 3, "before the first atom"),
            (
                "hermeneutic orpheus 1\nhermeneutic orpheus 1",
                2,
                "the first is on line 1",
            ),
            (
                "hermeneutic orpheus 1\nA1 p(X)\nhermeneutic orpheus 1",
                3,
                "the first is on line 1",
            ),
        ];
        for (text, line, message) in cases {
            let diagnostic = error(text);
            assert_eq!(diagnostic.code, DiagnosticCode::MisplacedHeader, "{text:?}");
            assert_eq!(diagnostic.span, span(line, 1, line, 12), "{text:?}");
            assert!(diagnostic.message.contains(message), "{diagnostic}");
        }
    }

    #[test]
    fn every_broken_line_is_reported_in_order() {
        let text = "hermeneutic orpheus\nA1 p(X\n  source \"open\n  marker x\nA2 q(Y)\n\
                    A2 r(Z)\n  source \"a\" at 2..1\n\n  marker \"b\"\ns(X)\nA3 t(\"open)";
        assert_eq!(
            errors(text),
            [
                (1, "E001"),
                (2, "E003"),
                (3, "E002"),
                (4, "E001"),
                (6, "E006"),
                (7, "E009"),
                (9, "E004"),
                (10, "E007"),
                (11, "E002"),
            ]
        );
    }

    #[test]
    fn annotations_of_a_broken_line_are_not_errors() {
        let annotations = "  source \"x\" at 0..1\n  marker \"y\"\n  uncertain meaning \"z\"";
        for line in [
            "A1 p(X",
            "A1 p(x)",
            "A1",
            "B1 p(X)",
            "p(X",
            "  A1 p(X)",                          // an atom line indented by mistake
            "A1 p(X)\n  source \"x\"\n  A2 q(Y)", // the same, after an annotated atom
            "A1 p(X)\nA1 q(Y)",                   // a duplicate
            "A1 p(X)\nq(Y)",                      // no ID
            "A1 p(X)\nhermeneutic orpheus 1",     // without the header, they belong to A1
        ] {
            error(&format!("{line}\n{annotations}"));
        }
    }

    #[test]
    fn a_blank_line_ends_a_broken_atom_too() {
        assert_eq!(
            errors("A1 p(X\n\n  source \"x\""),
            [(1, "E003"), (3, "E004")]
        );
    }

    #[test]
    fn misplaced_annotation_lines_are_reported_once_for_each_group() {
        assert_eq!(
            errors("A1 p(X)\n\n  source \"x\"\n  marker \"y\"\n  marker z\n# c\n  marker \"y\""),
            [(3, "E004"), (5, "E001"), (7, "E004")]
        );
    }

    #[test]
    fn a_broken_source_line_is_still_the_first() {
        let found = parse("A1 p(X\n  source x\n  source \"y\"").unwrap_err();
        assert_eq!(found.len(), 3);
        assert_eq!(found[2].code, DiagnosticCode::RepeatedAnnotation);
        assert!(found[2].message.contains("line 2"), "{}", found[2]);
    }

    #[test]
    fn a_broken_atom_keeps_its_id() {
        let found = parse("A1 p(X\nA1 q(Y)\nA1 r(Z)\ns(X)").unwrap_err();
        let codes: Vec<_> = found.iter().map(|e| e.code.as_str()).collect();
        assert_eq!(codes, ["E003", "E006", "E006", "E007"]);
        for diagnostic in &found[1..] {
            assert!(diagnostic.message.contains("line 1"), "{diagnostic}");
        }
        assert_eq!(errors("p(X\nA2 q(Y)"), [(1, "E003"), (2, "E007")]);
    }

    #[test]
    fn a_line_that_may_not_be_an_atom_says_nothing_about_later_lines() {
        // A mistyped ID, and a title without its `#`.
        for text in [
            "a1 p(X)\nA2 q(Y)\nA3 r(Z)",
            "The backward glance\nhermeneutic orpheus 1\nA1 p(X)",
            "the backward glance\nhermeneutic orpheus 1\nA1 p(X)",
        ] {
            assert_eq!(error(text).span.line, 1, "{text:?}");
        }
    }

    #[test]
    fn a_header_after_a_broken_header_or_atom_is_misplaced() {
        for first in ["hermeneutic orpheus", "A1 p(X", "p(X"] {
            let found = errors(&format!("{first}\nhermeneutic orpheus 1"));
            assert_eq!(found.len(), 2, "{first:?}");
            assert_eq!(found[1], (2, "E010"), "{first:?}");
        }
    }

    #[test]
    fn display_shows_location_code_and_message() {
        let diagnostic = error("A1 looks_back(Orpheus, Eurydice");
        assert_eq!(
            diagnostic.to_string(),
            "1:32: E003: missing `)` to close the argument list opened at column 14"
        );
    }
}
