# Hermeneia

A language and compiler for computational hermeneutics. See [`brief.md`](brief.md) for the product brief and [`docs/issues/`](docs/issues/README.md) for the backlog.

**Current goal** · [Translate and visualise all of Spinoza’s *Ethics* Part I](docs/issues/pending/E19-ethics-in-lean.md). Start with [P1–P3](docs/issues/pending/E19-01-first-propositions.md). The [existing P1–P15 reading](fixtures/ethics/README.md) runs in the Rust checker. The planned Lean reading will show how the arguments depend on one another, which inference rules they use and where to find the shared definitions.

**Completed milestone** · [Check ancient arguments under one declared classical logic](brief.md#milestone-requirements). [One command replays all seven checks](docs/demo/E14.md), and the same page reviews the results. [Aristotle's five conversions](fixtures/aristotle/README.md) and [Plato's two moves about the dog](fixtures/euthydemus/README.md) run from `.hn` through Lean to a report, and [a walkthrough](docs/demo/E13.md) follows two of them. Their shared vocabulary [can be looked up and reused](docs/typed-modules.md#shared-vocabulary). A broken step is [traced through later conclusions](fixtures/broken-steps/README.md).

## Setup

Requires a stable Rust toolchain (1.100 or newer), installed with [rustup](https://rustup.rs/).

```sh
cargo build
```

The `verify` command and the tests run [Lean](https://lean-lang.org/), in the version that `lean-toolchain` pins. Install [elan](https://github.com/leanprover/elan), then download that version once. After that no network is needed. No other command uses Lean.

```sh
elan toolchain install "$(cat lean-toolchain)"
```

To run `hermeneia` from any directory, link an optimised build into `~/.local/bin`, which must be on your `PATH`:

```sh
make link    # or `make build` to build without linking
```

## Usage

Try [three short passages under six readings](docs/demo/reference-passages.md) to compare an exchange in Plato, a blessing in Job and an argument about agency in Nietzsche.

```sh
cargo run -- compile fixtures/backward-glance/program.hn --hermeneutic orpheus
```

This prints a JSON report to stdout. Use `-o REPORT.json` to write it to a file instead. Messages for people go to stderr.

`--hermeneutic` takes the built-in name `orpheus` or the path of a reading, a `.hn` module that you can write or edit without rebuilding:

```sh
cargo run -- compile fixtures/icarus/program.hn --hermeneutic fixtures/icarus/Readings.Excess.hn
```

`hermeneutics list` shows the readings you can select and how. `-I DIR` adds those in a directory:

```sh
cargo run -- hermeneutics list -I fixtures/icarus
```

`hermeneutics show` describes one reading: its vocabulary, its rules, and which rules have the same condition. `--json` prints it as it appears in a report:

```sh
cargo run -- hermeneutics show fixtures/three-readings/Readings.Motive.hn
```

`packet` prints Markdown instructions for translating a passage with a language model. Paste them into a separate chat with your passage, review the `program.hn` that comes back, and compile it with the same `--hermeneutic`. Hermeneia itself never contacts a model:

```sh
cargo run -- packet --hermeneutic orpheus > packet.md
```

With `--typed` the packet asks for a [typed reconstruction](docs/typed-modules.md#asking-a-model-for-one) instead, which `resolve` and `verify` read. Name the calculus, and give a directory of senses to offer:

```sh
cargo run -- packet --typed --hermeneutic classical -I library > packet.md
```

`check-translation` checks a program's quotations, spans and markers against the passage. It cannot tell whether an atom says what its quotation says, so [`docs/translation-review.md`](docs/translation-review.md) describes how to review that by hand:

```sh
cargo run -- check-translation fixtures/job/program.hn --passage fixtures/job/passage.txt
```

`check-sources` does the same for the quotations of a typed reconstruction and its imports. Give it your own copy of each edition, because nothing is fetched. [The guide](docs/translation-review.md#4-reviewing-typed-modules) has the questions for a reviewer:

```sh
cargo run -- check-sources fixtures/aristotle/WithExistence.hn --edition Jenkinson=fixtures/aristotle/passage.txt
```

[`docs/demo/E5.md`](docs/demo/E5.md) follows two model translations from the reply to the reviewed result. Replay both without a model:

```sh
cargo test --offline --test e5_acceptance
```

[`docs/demo/E15.md`](docs/demo/E15.md) goes from a passage to a typed reconstruction that a model wrote and a reviewer checked, compares its two runs in the reader, and counts who supplied what. Replay it without a model:

```sh
cargo test --offline --test e15_acceptance
```

[`docs/demo/E16.md`](docs/demo/E16.md) compares two independent reconstructions of each of four unfamiliar passages, made under frozen rules.

[`docs/demo/E12.md`](docs/demo/E12.md) removes premises from narrations and claims, and shows what each kind of result leaves unsaid.

`check` checks the explicit steps of a formal reconstruction. `-I DIR` adds a second directory for imports to `check` or `compile`:

```sh
cargo run -- check fixtures/ethics/WithPriority.hn -I library
```

`compare` takes two saved reports from `check` and shows which [proof paths differ](docs/modules.md#comparing-two-readings) between the two readings:

```sh
cargo run -- check fixtures/ethics/WithPriority.hn -I library -o before.json
cargo run -- check fixtures/ethics/ReplacePriority.hn -I library -o after.json
cargo run -- compare before.json after.json
```

`resolve` reads a [typed reconstruction](docs/typed-modules.md) and settles its names, types, permissions and grounds. It gives no verdict on the claims:

```sh
cargo run -- resolve fixtures/aristotle/WithExistence.hn
```

`verify` has Lean judge those claims by the evidence offered for them. It prints JSON. `--text` also writes a report for people, `--html` a page to read in a browser, and `--obligations` saves the Lean files that were checked. [`docs/demo/E13.md`](docs/demo/E13.md) walks through both runs of the pair:

```sh
cargo run -- verify fixtures/aristotle/WithExistence.hn -o report.json --text report.txt --html report.html --obligations obligations
```

`replay` verifies several entries in one run. Each gets a folder in a new directory, with both reports, the page and the Lean files. A summary is printed, and saved as text and JSON:

```sh
cargo run -- replay fixtures/aristotle/WithExistence.hn fixtures/euthydemus/YourFather.hn -I library -o target/replay
```

[`docs/demo/E14.md`](docs/demo/E14.md) has the command for the whole corpus.

`vocabulary` looks up the senses that typed modules declare, by name or by the words that describe them. It shows what each means, where it is permitted and [what uses it](docs/typed-modules.md#looking-up-a-sense):

```sh
cargo run -- vocabulary possessive -I library -I fixtures/euthydemus
```

`view` turns a report saved by `compile`, `check` or `verify` into one HTML page. Open the page in any browser:

```sh
cargo run -- view fixtures/translations/backward-glance/report.json -o reading.html
open reading.html    # macOS; use xdg-open on Linux
```

The page gives the status, the reading or entry module, and the diagnostics. Below them it lists the atoms and moves, or the claims, with their outcomes. Select one to jump to it, and use **Back to the list** or the browser's Back button to return. A move shows the words, the translator's choices, and each warrant or the reason there is none. Pairs outside the scope are listed as unassessed. A claim shows its source, note and citations, then its hypotheses, target and outcome, the warrants with the assumptions they use, and what came of each written step. From a warrant, follow the proof fact by fact: each required premise lists its alternative supports, and an application of an earlier claim leads into that claim and back. A proposition links to its demonstrations and has no outcome of its own. The page needs only the saved report: no source files, network or running service. A report of an error can be opened too. `view` never changes the report.

Give `view` two reports from `check` to compare two readings of one work on one page:

```sh
cargo run -- view before.json after.json -o comparison.html
```

It lists the assumptions that only one reading enables and the claims whose outcome or supports differ, including those with the same outcome on changed grounds. **Follow the change** leads from a support through earlier claims to the assumption responsible. Both reports follow in full, and each claim has a link that switches to the same claim on the other side. `view` refuses the same pairs that `compare` does.

For a report from `verify`, the page also draws each derivation from its grounds to the claim, and shows each countermodel as its things and what is true of them. It is the page that `verify --html` writes, and making it does not run Lean:

```sh
cargo run -- view report.json -o verdict.html
```

Two reports from `verify` can share a page too, such as [Aristotle's conversion with and without existence](docs/demo/E13.md#3-what-changed):

```sh
cargo run -- view target/without.json target/with.json -o comparison.html
```

For each claim that both reports have, the page first says whether it is the same question: the same calculus, formula, quoted words and senses. Then it compares the outcomes, the grounds assumed and used, and the evidence, with links into both reports. It says what differs and not what caused it. A claim that Lean did not judge has nothing to compare.

[`docs/demo/E11.md`](docs/demo/E11.md) is a walkthrough of these pages: from words to an assessment, back from P15 of the *Ethics*, and through two results from Lean. Check every step of it offline:

```sh
cargo test --offline --test e11_acceptance
```

[`fixtures/ethics/README.md`](fixtures/ethics/README.md) shows how far P1–P15 are supported under different selections. [`fixtures/ethics/source/`](fixtures/ethics/source/README.md) has the text of the *Ethics* that these modules reconstruct, with the references it prints.

If claims, definitions or imports are circular, `check` exits with `1` but still reports every claim, and rejects only the [circular evidence](docs/modules.md#circular-evidence).

[Following a proof path](docs/modules.md#following-a-proof-path) explains how to trace a result in the report back to its grounds. [`docs/modules.md`](docs/modules.md) describes how to write modules, and [`docs/language.md`](docs/language.md) how to write narrations.

`--disable-rule NAME` switches off one of the hermeneutic's rules, and can be repeated. It exists for control experiments and tests: it shows which moves depend on a rule. The report lists the rule under `hermeneutic.disabled_rules`. [`docs/modules.md`](docs/modules.md#the-reading-in-a-report) explains the rest of `hermeneutic`, which describes the reading that was used.

```sh
cargo run -- compile fixtures/backward-glance/program.hn --hermeneutic orpheus --disable-rule return_condition
```

[`docs/demo/E1.md`](docs/demo/E1.md) shows the two `orpheus` commands with their output and explains how to read it. [`docs/demo/E8.md`](docs/demo/E8.md) does the same for readings and reconstructions, and [`docs/demo/E7.md`](docs/demo/E7.md) compares three readings of one passage. [`docs/demo/E3.md`](docs/demo/E3.md) goes from choosing and inspecting a reading to a warrant, and then disables its rule. [`docs/demo/E9.md`](docs/demo/E9.md) walks back from P15 of the *Ethics* and changes a principle upstream, and [`docs/accounts.md`](docs/accounts.md) reviews the distinctions that the argument relies on. [`docs/demo/E10.md`](docs/demo/E10.md) follows two rival accounts of the ship of Theseus, edits one of them without rebuilding, and finds what the ship shares with the *Ethics*.

| Exit code | Meaning |
| - | - |
| `0` | The program compiled, even if every move is a leap or `indeterminate`. `verify` or `replay` judged the claims, whatever it found. |
| `1` | The program, reading or reconstruction has an error. The report gives its location. Its `status` is `syntax_error` for a narration, `hermeneutic_mismatch` for a narration whose header names another hermeneutic or version, `hermeneutic_error` for a reading given to `compile`, and `syntax_error` or `declaration_error` for `check`, `check-sources`, `resolve` and `verify`. After a cycle, the `check` report still has the claims. `vocabulary` exits with `1` if a module in its directories is faulty, and still shows the senses of the others. `hermeneutics list`, `hermeneutics show` and `packet` have no report: they name the faulty reading or module on stderr. `check-translation` and `check-sources` also exit with `1` when the evidence does not agree with the passage, with the status `defects_found`. |
| `2` | Usage error, a file that could not be read or written, an edition without a text for `check-sources`, two reports that cannot be compared, or a file that `view` cannot show. `view` exits with `0` for any report it can show, including one of an error. |
| `3` | `verify` or `replay` could not run Lean, or Lean failed. The report has `status: backend_error`, and the claims concerned are `not_judged`. |
| `70` | Internal compiler error. The report has `status: internal_error`. |

`replay` goes on after a faulty entry, and exits with the highest code of them all.

## Development

```sh
cargo test                                  # run the tests
cargo clippy --all-targets -- -D warnings   # lint
cargo fmt                                   # format
```
