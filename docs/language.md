# Narration language

This page covers narration programs. Readings, stories and formal reconstructions are [modules](modules.md), with their own grammar.

The first part of this page describes what the parser accepts today. [Planned grammar](#planned-grammar) gives the agreed syntax for the rest of E2, which is **not built yet**. Each E2 issue moves its construct from the second part to the first.

A narration program is a `.hn` file (AS-2). Each atom is one line: an optional ID, then an expression. Indented **annotation lines** may follow it directly. They say how the atom relates to the passage:

```text
# The backward glance
A1 looks_back_before_daylight(Orpheus, Eurydice)
   source "Orpheus looked back at Eurydice before they reached daylight."
A2 universal_claim("love always destroys what it loves")
   source "Therefore love always destroys what it loves."
   marker "Therefore"
```

| Annotation | Meaning | How many |
| - | - | - |
| `source "…"` | The words of the passage that the atom stands for. | At most one |
| `marker "…"` | A word or phrase that presents the atom as an inference, such as "Therefore". | Any number |

An annotation is evidence. It never licenses a move or changes how one is classified: a marker shows that the narrator presents a conclusion, not that the conclusion follows. The compiler does not check that a marker occurs in the `source` quotation.

## Atom IDs

Either every atom has an ID or none has. When none has, the compiler assigns `A1`, `A2` and so on by position. The report does not say whether an ID was written or assigned:

```text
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

```text
A1 says(Eurydice, not(possibly(forgives(Eurydice, Orpheus))))
   source "She said she could never forgive him."
```

A wrapper holds one expression, which can be another wrapper. The order is kept: `not(possibly(…))` and `possibly(not(…))` differ. What a speaker says is an expression, never a bare string.

A rule for a plain expression does not match a wrapped one. If Eurydice only *says* that Orpheus looked back, `return_condition` does not apply (AS-13).

`not`, `possibly`, `must`, `says` and `opaque` are reserved and cannot be ordinary predicates.

## Opaque text

`opaque("…")` keeps words that cannot be formalised faithfully. It can stand alone or inside a wrapper. Use it for an image, for reported words, or for a modality that neither `possibly` nor `must` fits:

```text
A2 opaque("the dark closed like water")
   source "The dark closed like water."
A3 says(Eurydice, opaque("words he could not make out"))
```

A move in scope that touches opaque text at either end, even inside a wrapper, is `indeterminate` (FL-1). No rule is tried. The report names the opaque atoms:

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

`opaque` is about the words, not the reading. When the words can be formalised but the reading has no rule or predicate for them, write the plain expression. The move is then a leap, which is the right result. See [move outcomes](assumptions.md#how-to-read-a-move).

## Grammar

```ebnf
program     = { blank | comment | atom } ;
atom        = [ atom_id ws ] expression newline { annotation } ;
annotation  = indent ( "source" | "marker" ) ws string newline ;
atom_id     = "A" digit { digit } ;
expression  = plain | wrapped | opaque ;
plain       = predicate "(" [ argument { "," argument } ] ")" ;
wrapped     = ( "not" | "possibly" | "must" ) "(" expression ")"
            | "says" "(" argument "," expression ")" ;
opaque      = "opaque" "(" string ")" ;
predicate   = lower { lower | digit | "_" } ;
argument    = constant | string ;
constant    = upper { letter | digit | "_" } ;
string      = '"' { char | '\"' } '"' ;
comment     = "#" { any } newline ;
```

Details the grammar leaves open:

- `ws` and `indent` are one or more spaces or tabs. Spaces and tabs are also allowed around arguments, wrapped expressions and opaque text, after `(`, before `)` and around commas. None are allowed between a predicate, wrapper or `opaque` and its `(`. Trailing whitespace on a line is ignored.
- At most 32 wrappers can be inside one another.
- Letters and digits are ASCII. Strings may contain any character except a newline.
- In a string, `\"` stands for `"` and `\\` stands for `\`. Any other backslash sequence is an error.
- A comment line may be indented. A comment ends at the end of its line. There are no comments after an expression on the same line.
- Annotation lines must come **directly** after their atom line, or after another of its annotation lines. A blank line or comment ends the atom.
- Annotation lines can come in any order. An atom can have only one `source` line.
- Atom IDs are all written or all left out, and are unique ([Atom IDs](#atom-ids)).
- Lines end in `\n` or `\r\n`.

## Positions

Lines and columns are 1-based. A column counts Unicode characters (scalar values), not bytes. `end_column` is exclusive (AS-9). An atom's span runs from column 1 of its first line to just past the last non-whitespace character of its last line, which is the closing quote of its last annotation line when it has any.

## Syntax diagnostics

The parser stops at the first error and never returns a partial program.

| Code | Meaning | Where the span points |
| - | - | - |
| `E001` | Unexpected token: a character, or the end of a line, that the grammar does not allow there. | The offending character, or zero width at the end of the line. |
| `E002` | Unterminated string: no closing `"` on the line. | From the opening `"` to the end of the line. |
| `E003` | Missing closing parenthesis: the argument list reaches the end of the line. | Zero width at the end of the line, where the `)` should be. |
| `E004` | An annotation line that does not belong to an atom. | The keyword, such as `source`. |
| `E005` | A second `source` line on the same atom. | The second `source` keyword. |
| `E006` | Duplicate atom ID. The message names the line of the first one. | The second ID. |
| `E007` | Mixed atom IDs: an atom without an ID in a program whose first atom has one, or the other way round. | The ID, or the first word of the expression when there is no ID. |
| `E008` | More than 32 wrappers inside one another. | The name of the first wrapper past the limit. |

For example, `A1 looks_back(Orpheus, Eurydice` (31 characters) gives:

```text
1:32: E003: missing `)` to close the argument list opened at column 14
```

## Planned grammar

This is the target for the end of E2. Everything the grammar below adds to the current one is pending.

What changes the meaning of an atom is part of its **expression**. What describes how the atom relates to the passage is an **annotation** (AS-13).

```text
hermeneutic orpheus 1

A1 looks_back_before_daylight(Orpheus, Eurydice)
   source "Orpheus looked back at Eurydice before they reached daylight." at 0..61
A2 says(Eurydice, not(possibly(forgives(Eurydice, Orpheus))))
   source "She said she could never forgive him."
   uncertain reference "\"him\" is taken to be Orpheus"
A3 opaque("the dark closed like water")
   source "The dark closed like water."
   uncertain meaning "an image, with no claim that can be stated plainly"
```

```ebnf
program     = { blank | comment } [ header ] { blank | comment | atom } ;
header      = "hermeneutic" ws hermeneutic_id ws version newline ;
atom        = [ atom_id ws ] expression newline { annotation } ;
annotation  = indent ( source | marker | uncertain ) newline ;
source      = "source" ws string [ ws "at" ws offset ".." offset ] ;
marker      = "marker" ws string ;
uncertain   = "uncertain" ws ( "segmentation" | "reference" | "meaning" ) ws string ;

hermeneutic_id = lower { lower | digit | "_" } ;
version     = digit { digit } ;
offset      = digit { digit } ;
```

| Construct | Rules | Issue |
| - | - | - |
| `uncertain` | What the translator is unsure of, with a note. An atom can have several. | E2-05 |
| `at START..END` | Where the quotation is in the passage file. Offsets count characters from 0, and `END` is exclusive. | E2-05 |
| Header | At most one, before the first atom. It must agree with `--hermeneutic`. | E2-06 |

An uncertainty note leaves the expression available for assessment. See [move outcomes](assumptions.md#how-to-read-a-move).

Links between atoms that are not neighbours, and moves with several premises, are outside the MVP. The grammar leaves room for them: they can be a new keyword at the start of a line, as the header is.
