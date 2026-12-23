# The text of Ethics I

All of Part I, from the definitions to P36 and the Appendix, with every reference it prints. [`fixtures/ethics-lean/`](../../ethics-lean/README.md) translates the whole of it and has the command to check it. Claims without a proof are expected there. Everything can be read offline. The checker does not read these files, and a citation in them supports no step.

| File | Contents |
| - | - |
| `part-1.txt` | The text. Each passage starts with its locator in brackets, then the heading as printed. |
| `citations.json` | The edition, and each passage's references and where they lead. |

`tests/ethics_source.rs` checks that the two agree.

## Edition

R. H. M. Elwes's translation, from [Wikisource, revision 12611360](https://en.wikisource.org/w/index.php?title=Ethics_(Spinoza)/Part_1&oldid=12611360) of 24 September 2022. The words, spelling and punctuation are kept. Line breaks within a paragraph, italics and links are not. Definition V has a footnote on "modifications", "*Affectiones*", which is left out.

The quotations of P1, D3 and D5 in the `.hn` files agree with this text. Those of D3 and D5 are excerpts: D3 goes on to "in other words, that of which a conception can be formed independently of any other conception", and D5 also calls modes "the modifications of substance".

## Locators

| Locator | Passage |
| - | - |
| `I D3`, `I A1`, `I P6` | A definition, an axiom, the statement of a proposition |
| `I D6 exp` | The explanation of a definition |
| `I P1 dem`, `I P11 dem 2` | A demonstration, numbered when there are several |
| `I P6 C`, `I P14 C1` | A corollary |
| `I P10 n`, `I P8 n2` | A note |
| `I App 6` | A part of the Appendix. The division into fourteen is ours. |

- The corollary of P6 is printed as one paragraph. It is divided here into its statement and two demonstrations. The Latin gives the second its own heading, *Aliter*.
- P9 has no demonstration in this edition, and `no_demonstration` says so. Its statement cites D4.
- The notes to P8 and P13 also contain arguments. They keep their locators as notes.

## References

`printed` is the reference as it stands in the text, in order. `to` lists where it leads. Destinations are those of the links in the edition, except for two references it does not link: "Prop. viii" in `I P13 n`, and "the first part of this proof" in `I P14 dem`, which points into the same passage.

`flags` holds doubts about the references, found by comparing them with the [Latin](https://la.wikisource.org/wiki/Ethica/Pars_prima_-_De_Deo). They never change `printed` or `to`. `suggested` is an editorial proposal.

| Kind | Meaning |
| - | - |
| `correction` | The Latin has a different reference. |
| `omission` | The Latin has a reference that this edition leaves out. |
| `addition` | The Latin has no such reference. |
| `uncertain` | It is not clear what the reference means, or how it supports the claim. |
