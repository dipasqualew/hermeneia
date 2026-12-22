//! A hand-written, line-oriented parser for narration programs (the current grammar).
//!
//! See `docs/language.md` for the grammar. The parser stops at the first error and returns only
//! that diagnostic, never a partly built program.

use std::collections::HashMap;
use std::fmt;

use super::ast::{Arg, Atom, Expression, Program, Span};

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
/// Returns the first syntax error in the text. No partial program is returned.
pub fn parse(text: &str) -> Result<Program, SyntaxDiagnostic> {
    let mut atoms = Vec::new();
    // The last atom, kept back while annotation lines may still follow it.
    let mut pending: Option<Atom> = None;
    // Atom ID -> the line it was first defined on.
    let mut seen: HashMap<String, usize> = HashMap::new();

    for (index, raw) in text.split('\n').enumerate() {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        let mut cur = Cursor::new(raw, index + 1);
        let indent = cur.skip_ws();

        if cur.at_end() || cur.peek() == Some('#') {
            // Blank and comment lines end an atom: annotations must follow it directly.
            atoms.extend(pending.take());
        } else if indent > 0 {
            let annotation = parse_annotation_keyword(&mut cur)?;
            let keyword = annotation.keyword();
            let keyword_error =
                |code, message| Err(cur.error_at(code, message, indent, indent + keyword.len()));
            let Some(atom) = pending.as_mut() else {
                return keyword_error(
                    DiagnosticCode::AnnotationWithoutAtom,
                    format!("`{keyword}` line does not directly follow an atom"),
                );
            };
            match annotation {
                Annotation::Source if atom.source.is_some() => {
                    return keyword_error(
                        DiagnosticCode::RepeatedAnnotation,
                        format!("atom `{}` already has a `source` line", atom.id),
                    );
                }
                Annotation::Source => {
                    atom.source = Some(parse_annotation_string(&mut cur, keyword)?);
                }
                Annotation::Marker => {
                    atom.markers
                        .push(parse_annotation_string(&mut cur, keyword)?);
                }
            }
            atom.span.end_line = cur.line;
            atom.span.end_column = cur.column();
        } else {
            atoms.extend(pending.take());
            let atom = parse_atom_line(&mut cur)?;
            if let Some(first) = seen.get(&atom.id) {
                return Err(cur.error_at(
                    DiagnosticCode::UnexpectedToken,
                    format!(
                        "duplicate atom ID `{}` (first defined on line {first})",
                        atom.id
                    ),
                    0,
                    atom.id.chars().count(),
                ));
            }
            seen.insert(atom.id.clone(), cur.line);
            pending = Some(atom);
        }
    }
    atoms.extend(pending);
    Ok(Program { atoms })
}

/// `atom_id ws expression`, with the cursor at the start of the line.
fn parse_atom_line(cur: &mut Cursor) -> Result<Atom, SyntaxDiagnostic> {
    if cur.peek() != Some('A') {
        return Err(cur.unexpected("an atom ID such as `A1`"));
    }
    cur.bump();
    let digits = cur.take_while(|c| c.is_ascii_digit());
    if digits.is_empty() {
        return Err(cur.unexpected("a digit in the atom ID"));
    }
    let id = format!("A{digits}");
    if cur.skip_ws() == 0 {
        return Err(cur.unexpected("whitespace after the atom ID"));
    }
    let expression = parse_expression(cur)?;
    let end_column = cur.column();
    cur.skip_ws();
    if !cur.at_end() {
        return Err(cur.unexpected("the end of the line after the expression"));
    }
    Ok(Atom {
        id,
        expression,
        source: None,
        markers: vec![],
        span: Span {
            line: cur.line,
            column: 1,
            end_line: cur.line,
            end_column,
        },
    })
}

/// `predicate "(" [ argument { "," argument } ] ")"`, allowing whitespace around arguments.
fn parse_expression(cur: &mut Cursor) -> Result<Expression, SyntaxDiagnostic> {
    if !cur.peek().is_some_and(|c| c.is_ascii_lowercase()) {
        return Err(cur.unexpected("a predicate name starting with a lowercase letter"));
    }
    let predicate = cur.take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if cur.peek() != Some('(') {
        return Err(cur.unexpected("`(` after the predicate name"));
    }
    let open_column = cur.column();
    cur.bump();

    let mut args = Vec::new();
    cur.skip_ws();
    if cur.peek() == Some(')') {
        cur.bump();
        return Ok(Expression { predicate, args });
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
                return Ok(Expression { predicate, args });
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
}

impl Annotation {
    const fn keyword(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Marker => "marker",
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
        _ => {
            cur.pos = start;
            Err(cur.unexpected("`source` or `marker` on an indented line"))
        }
    }
}

/// `ws string` after an annotation's keyword. Leaves the cursor just after the closing quote.
fn parse_annotation_string(cur: &mut Cursor, keyword: &str) -> Result<String, SyntaxDiagnostic> {
    if cur.skip_ws() == 0 {
        return Err(cur.unexpected(&format!("whitespace after `{keyword}`")));
    }
    if cur.peek() != Some('"') {
        return Err(cur.unexpected(&format!("a quoted string after `{keyword}`")));
    }
    let value = parse_string(cur)?;
    let end = cur.pos;
    cur.skip_ws();
    if !cur.at_end() {
        return Err(cur.unexpected(&format!("the end of the line after the {keyword} string")));
    }
    cur.pos = end;
    Ok(value)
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

    fn span(line: usize, column: usize, end_line: usize, end_column: usize) -> Span {
        Span {
            line,
            column,
            end_line,
            end_column,
        }
    }

    fn error(text: &str) -> SyntaxDiagnostic {
        parse(text).expect_err("expected a syntax error")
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
                expression: Expression {
                    predicate: "loses_again".to_owned(),
                    args: vec![constant("Orpheus"), constant("Eurydice")],
                },
                source: None,
                markers: vec![],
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
    fn empty_argument_list_and_whitespace_around_arguments() {
        let program = parse("A1 p()\nA2 q( X ,Y )\nA3 r( )").unwrap();
        assert_eq!(program.atoms[0].expression.args, []);
        assert_eq!(
            program.atoms[1].expression.args,
            [constant("X"), constant("Y")]
        );
        assert_eq!(program.atoms[2].expression.args, []);
    }

    #[test]
    fn string_arguments_unescape_quotes_and_backslashes() {
        let program = parse(r#"A1 says(Orpheus, "she said \"wait\" \\ twice")"#).unwrap();
        assert_eq!(
            program.atoms[0].expression.args,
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
    fn e001_duplicate_atom_id() {
        let diagnostic = error("A1 p(X)\nA1 q(Y)");
        assert_eq!(diagnostic.code, DiagnosticCode::UnexpectedToken);
        assert_eq!(diagnostic.span, span(2, 1, 2, 3));
        assert!(diagnostic.message.contains("line 1"), "{diagnostic}");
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
    fn display_shows_location_code_and_message() {
        let diagnostic = error("A1 looks_back(Orpheus, Eurydice");
        assert_eq!(
            diagnostic.to_string(),
            "1:32: E003: missing `)` to close the argument list opened at column 14"
        );
    }
}
