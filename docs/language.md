# Narration language

This is a stub that covers the minimal E1 grammar. E2 expands it with opaque expressions, uncertainty, negation, modality, speaker attribution and richer diagnostics.

A narration program is a `.hn` file (AS-2). Each atom is one line, an ID followed by an expression. A `source` line may follow it directly, indented, quoting the passage:

```text
# The backward glance
A1 looks_back_before_daylight(Orpheus, Eurydice)
   source "Orpheus looked back at Eurydice before they reached daylight."
```

## Grammar (E1)

```ebnf
program     = { blank | comment | atom } ;
atom        = atom_id ws expression newline [ indent "source" ws string newline ] ;
atom_id     = "A" digit { digit } ;
expression  = predicate "(" [ argument { "," argument } ] ")" ;
predicate   = lower { lower | digit | "_" } ;
argument    = constant | string ;
constant    = upper { letter | digit | "_" } ;
string      = '"' { char | '\"' } '"' ;
comment     = "#" { any } newline ;
```

Details the grammar leaves open:

- `ws` and `indent` are one or more spaces or tabs. Spaces and tabs are also allowed around arguments, after `(`, before `)` and around commas. None are allowed between the predicate and `(`. Trailing whitespace on a line is ignored.
- Letters and digits are ASCII. Strings may contain any character except a newline.
- In a string, `\"` stands for `"` and `\\` stands for `\`. Any other backslash sequence is an error.
- A comment line may be indented. A comment ends at the end of its line. There are no comments after an expression on the same line.
- A `source` line must come **directly** after its atom line. A blank line or comment in between ends the atom.
- Atom IDs must be unique.
- Lines end in `\n` or `\r\n`.

## Positions

Lines and columns are 1-based. A column counts Unicode characters (scalar values), not bytes. `end_column` is exclusive (AS-9). An atom's span runs from column 1 of its ID line to just past the last non-whitespace character of its last line, which is the closing quote of its `source` line when it has one.

## Syntax diagnostics (E1)

The parser stops at the first error and never returns a partial program.

| Code | Meaning | Where the span points |
| - | - | - |
| `E001` | Unexpected token: a character, or the end of a line, that the grammar does not allow there. Also used for a duplicate atom ID. | The offending character, or zero width at the end of the line. For a duplicate, the second ID. |
| `E002` | Unterminated string: no closing `"` on the line. | From the opening `"` to the end of the line. |
| `E003` | Missing closing parenthesis: the argument list reaches the end of the line. | Zero width at the end of the line, where the `)` should be. |
| `E004` | A `source` line that does not directly follow an atom line. | The `source` keyword. |

For example, `A1 looks_back(Orpheus, Eurydice` (31 characters) gives:

```text
1:32: E003: missing `)` to close the argument list opened at column 14
```
