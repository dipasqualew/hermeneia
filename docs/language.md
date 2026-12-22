# Narration language

This page describes how to write a narration program. Readings, stories and formal reconstructions are [modules](modules.md), with their own grammar.

A narration program is a `.hn` file (AS-2) that breaks a passage into **atoms**, in the order of the narration. Each atom is one line: an optional ID, then an **expression** that says what the passage says. Indented **annotation lines** may follow it directly. They say how the atom relates to the passage:

```hn
# The backward glance
A1 looks_back_before_daylight(Orpheus, Eurydice)
   source "Orpheus looked back at Eurydice before they reached daylight."
A2 universal_claim("love always destroys what it loves")
   source "Therefore love always destroys what it loves."
   marker "Therefore"
```

The simplest expression is a **predicate** with its arguments in parentheses. A predicate starts with a lowercase letter. An argument is a constant, which starts with an uppercase letter and names someone or something, or a string in double quotes. A line that starts with `#` is a comment.

To compile a program under the built-in hermeneutic `orpheus`, run `hermeneia compile program.hn --hermeneutic orpheus`. Each move from one atom to the next is then classified. See [move outcomes](assumptions.md#how-to-read-a-move).

| Annotation | Meaning | How many |
| - | - | - |
| `source "…"` | The words of the passage that the atom stands for. | At most one |
| `marker "…"` | A word or phrase that presents the atom as an inference, such as "Therefore". | Any number |
| `uncertain … "…"` | What the translator is unsure of, with a note. See [Uncertainty](#uncertainty). | Any number |

An annotation is evidence. It never licenses a move or changes how one is classified: a marker shows that the narrator presents a conclusion, not that the conclusion follows. The compiler does not check that a marker occurs in the `source` quotation. [`check-translation`](translation-review.md) does.

## Header

A program can say which hermeneutic it was written for, and which version of it:

```hn
hermeneutic orpheus 1

A1 looks_back_before_daylight(Orpheus, Eurydice)
   source "Orpheus looked back at Eurydice before they reached daylight."
```

The header is optional. There is at most one, and it comes before the first atom. `--hermeneutic` is still required, and the header must agree with what it loads. For a reading, that is the ID and version on the module's `reading` line, not its file name. Both are compared as text, so `01` is not `1`.

When they agree, the program compiles as it would without the header. When they differ, it is not compiled. The exit code is `1`, and the report has `status: hermeneutic_mismatch`, the hermeneutic that was given and no relationships. With `hermeneutic orpheus 2` in the example, stderr has:

```text
program.hn:1:1: H001: program is written for orpheus v2, but the hermeneutic given is orpheus v1
```

`H001` is not a syntax error: the same program compiles under the hermeneutic it names. Its span is the header. `--disable-rule` does not cause a mismatch, because it changes neither the ID nor the version.

`hermeneutic` is not reserved: `hermeneutic(…)` is still an ordinary expression.

## Source spans

A `source` line can end with `at START..END`, which says where the quotation is in the passage file:

```hn
A1 looks_back_before_daylight(Orpheus, Eurydice)
   source "Orpheus looked back at Eurydice before they reached daylight." at 0..61
```

Offsets count the characters of the whole file from 0, and `END` is exclusive, so `END - START` is the length of the quotation. They are not the 1-based lines and columns that locate a place in the program. `END` cannot be less than `START`. The report gives the span as `source_span`:

```json
"source_span": {
  "start": 0,
  "end": 61
}
```

The compiler does not read the passage. It does not check that the quotation or its span is right. To check them, run [`check-translation`](translation-review.md) with the program and the passage.

## Uncertainty

An `uncertain` line names what the translator is unsure of and explains it in a note:

| Line | Unsure of |
| - | - |
| `uncertain segmentation "…"` | Where one atom ends and the next begins. |
| `uncertain reference "…"` | Who or what a word stands for. |
| `uncertain meaning "…"` | What the words say. |

```hn
A1 says(Eurydice, not(possibly(forgives(Eurydice, Orpheus))))
   source "She said she could never forgive him."
   uncertain reference "\"him\" is taken to be Orpheus"
```

The report lists them in the order written:

```json
"uncertainties": [
  {
    "about": "reference",
    "note": "\"him\" is taken to be Orpheus"
  }
]
```

The expression is still assessed as written. If the words cannot be formalised at all, use [`opaque`](#opaque-text). The [uncertainty fixture](../fixtures/uncertainty/README.md) has a full report.

## Atom IDs

Either every atom has an ID or none has. When none has, the compiler assigns `A1`, `A2` and so on by position. The report does not say whether an ID was written or assigned:

```hn
looks_back_before_daylight(Orpheus, Eurydice)
loses_again(Orpheus, Eurydice)
```

Written IDs must be unique. They can be in any order: the order of the atoms is the order of their lines.

## Negation, modality and attribution

A **wrapper** around an expression says that it is denied, possible, necessary or reported:

| Wrapper | Meaning |
| - | - |
| `not(…)` | It did not happen, or is not so. |
| `possibly(…)` | It may be so. |
| `must(…)` | It has to be so. |
| `says(speaker, …)` | Someone says it is so. The speaker is a constant, or a string when the passage does not name them. |

```hn
A1 says(Eurydice, not(possibly(forgives(Eurydice, Orpheus))))
   source "She said she could never forgive him."
```

A wrapper holds one expression, which can be another wrapper. The order is kept: `not(possibly(…))` and `possibly(not(…))` differ. What a speaker says is an expression, never a bare string.

A rule for a plain expression does not match a wrapped one. If Eurydice only *says* that Orpheus looked back, `return_condition` does not apply (AS-13).

`not`, `possibly`, `must`, `says` and `opaque` are reserved and cannot be ordinary predicates.

## Opaque text

`opaque("…")` keeps words that cannot be formalised faithfully. It can stand alone or inside a wrapper. Use it for an image, for reported words, or for a modality that neither `possibly` nor `must` fits:

```hn
A1 looks_back_before_daylight(Orpheus, Eurydice)
   source "Orpheus looked back at Eurydice before they reached daylight."
A2 opaque("the dark closed like water")
   source "The dark closed like water."
A3 says(Eurydice, opaque("words he could not make out"))
```

A move in scope that touches opaque text at either end, even inside a wrapper, is `indeterminate` (FL-1). No rule is tried. The report names the opaque atoms. This is the first move of the example:

```json
{
  "from": "A1",
  "to": "A2",
  "kind": "indeterminate",
  "rule": null,
  "opaque_atoms": [
    "A2"
  ],
  "reason": "Cannot be assessed: A2 contains opaque text"
}
```

When both ends are opaque, there is still one result, and `opaque_atoms` lists both. The [opaque fixture](../fixtures/opaque/README.md) has a full report.

`opaque` is about the words, not the reading. When the words can be formalised but the reading has no rule or predicate for them, write the plain expression. The move is then a leap, which is the right result, and a predicate that the reading does not declare also gives a [warning](#vocabulary-warnings). See [move outcomes](assumptions.md#how-to-read-a-move).

## Grammar

```ebnf
program     = { blank | comment } [ header ] { blank | comment | atom } ;
header      = "hermeneutic" ws hermeneutic_id ws version newline ;
atom        = [ atom_id ws ] expression newline { annotation } ;
annotation  = indent ( source | marker | uncertain ) newline ;
source      = "source" ws string [ ws "at" ws offset ".." offset ] ;
marker      = "marker" ws string ;
uncertain   = "uncertain" ws ( "segmentation" | "reference" | "meaning" ) ws string ;
offset      = digit { digit } ;
atom_id     = "A" digit { digit } ;
expression  = plain | wrapped | opaque ;
plain       = predicate "(" [ argument { "," argument } ] ")" ;
wrapped     = ( "not" | "possibly" | "must" ) "(" expression ")"
            | "says" "(" argument "," expression ")" ;
opaque      = "opaque" "(" string ")" ;
predicate   = lower { lower | digit | "_" } ;
argument    = constant | string ;
constant    = upper { letter | digit | "_" } ;
hermeneutic_id = letter { letter | digit | "_" } ;
version     = digit { digit } ;
string      = '"' { char | '\"' | '\\' } '"' ;
comment     = "#" { any } newline ;
```

Details the grammar leaves open:

- `ws` and `indent` are one or more spaces or tabs. Spaces and tabs are also allowed around arguments, wrapped expressions and opaque text, after `(`, before `)` and around commas. None are allowed between a predicate, wrapper or `opaque` and its `(`. None are allowed inside `START..END`. Trailing whitespace on a line is ignored.
- An offset is at most 4294967295.
- At most 32 wrappers can be inside one another.
- Letters and digits are ASCII. Strings may contain any character except a newline.
- In a string, `\"` stands for `"` and `\\` stands for `\`. Any other backslash sequence is an error.
- A comment line may be indented. A comment ends at the end of its line. There are no comments after an expression on the same line.
- Annotation lines must come **directly** after their atom line, or after another of its annotation lines. A blank line or comment ends the atom.
- Annotation lines can come in any order. An atom can have only one `source` line.
- Atom IDs are all written or all left out, and are unique ([Atom IDs](#atom-ids)).
- Lines end in `\n` or `\r\n`. The last line may end without either.
- A program with no atoms is valid.

## Positions

Lines and columns are 1-based. A column counts Unicode characters (scalar values), not bytes. `end_column` is exclusive (AS-9). An atom's span runs from column 1 of its first line to just past the last non-whitespace character of its last line, which is the end of its last annotation line when it has any.

## Syntax diagnostics

The parser reports every broken line, in order, with at most one diagnostic for each. When a line has an error, the rest of that line is skipped and parsing goes on at the next one. A program with any error is never compiled in part: the report has `status: syntax_error`, no atoms and no relationships. The same diagnostics go to stderr, one on each line.

| Code | Meaning | Where the span points |
| - | - | - |
| `E001` | Unexpected token: a character, or the end of a line, that the grammar does not allow there. | The offending character, or zero width at the end of the line. |
| `E002` | Unterminated string: no closing `"` on the line. | From the opening `"` to the end of the line. |
| `E003` | Missing closing parenthesis: the line ends inside the `(…)` of a predicate, a wrapper or `opaque`. | Zero width at the end of the line, where the `)` should be. |
| `E004` | An annotation line that does not directly follow an atom. Reported once for a group of adjacent annotation lines. | The keyword of the first one, such as `source`. |
| `E005` | A second `source` line on the same atom. The message names the line of the first one. | The second `source` keyword. |
| `E006` | Duplicate atom ID. The message names the line of the first one. | The second ID. |
| `E007` | Mixed atom IDs: an atom without an ID in a program whose first atom has one, or the other way round. | The ID, or the first word of the expression when there is no ID. |
| `E008` | More than 32 wrappers inside one another. | The name of the first wrapper past the limit. |
| `E009` | A source span that ends before it starts, or an offset that is too large. | The whole `START..END`, or the offset that is too large. |
| `E010` | A header after an atom, or a second header. | The word `hermeneutic`. |

For example, `A1 looks_back(Orpheus, Eurydice` (31 characters) gives:

```text
1:32: E003: missing `)` to close the argument list opened at column 14
```

One mistake should not be reported again on later lines:

- Annotation lines after a broken atom line are checked, but are not `E004`. The same holds after an indented line that starts with none of the annotation keywords, because it may be an atom line indented by mistake.
- A broken atom line still counts as an atom when it starts with an ID, or with a word and `(`. A later atom with the same ID is `E006`, for example. Any other broken line, such as a title without its `#`, says nothing about later lines.

An error can therefore stay hidden until the line before it is corrected. A string or an argument list that is split over several lines gives an error on each of them, because each construct must fit on its line.

`H001` is not in the table because it is not a syntax error. See [Header](#header).

## Vocabulary warnings

The reading declares the predicates it knows and how many arguments each one takes. An atom outside that vocabulary is still valid. It compiles, and the exit code stays `0`, but the report has a warning in `diagnostics`:

| Code | Meaning |
| - | - |
| `W001` | The reading does not declare the predicate. |
| `W002` | The reading declares the predicate with another number of arguments. |

```hn
A1 says(Eurydice, not(leaves(Orpheus)))
   source "He has not left, she said."
A2 loses_again(Orpheus)
   source "He lost her again."
```

The same warnings go to stderr:

```text
program.hn:1:1: W001: predicate `leaves` is not in the vocabulary of orpheus v1
program.hn:3:1: W002: predicate `loses_again` is given 1 argument, but orpheus v1 expects 2
```

- Each atom is checked once, in order, whatever moves are in scope. The warning has the span of the atom.
- The predicate inside `not`, `possibly`, `must` and `says` is checked. The speaker and opaque text are not.
- A warning never changes how a move is classified. Here A1 → A2 is a leap, because no rule matches it.
- `--disable-rule` does not change the vocabulary, so it does not change the warnings.
- A program with a syntax error or a header mismatch is not compiled, so it gets no warnings.

## Limits

A narration has no links between atoms that are not neighbours, and no moves with several premises. Every atom is on its own line, and the order of the lines is the order of the narration.
