# Hermeneia

Hermeneia is a language and compiler for computational hermeneutics. Write a reading in `.hn`, check its steps against the grounds and rules you supply, then open the result as a self-contained HTML page.

**The first complete work** · [Spinoza’s *Ethics* Part I through Lean](docs/issues/completed/E19-ethics-in-lean.md). [All of Part I](fixtures/ethics-lean/README.md) runs, with some claims still open. The earlier [Rust reading](fixtures/ethics/README.md) covers P1–P15.

[Project brief](brief.md) · [Backlog](docs/issues/README.md) · [Past experiments](docs/issues/history.md)

## Setup

Install [Rust](https://rustup.rs/) 1.100 or newer. For Lean checks and the full test suite, install [elan](https://github.com/leanprover/elan) and fetch the pinned toolchain once.

```sh
cargo build
elan toolchain install "$(cat lean-toolchain)"
```

After setup you can work offline. Optionally run `make link` to put an optimised build in `~/.local/bin` on your `PATH`, or `make build` to build it without linking.

## Usage

From the repository root, check the quotations and run all of Part I through Lean. This works offline and writes the page, the reports and the generated Lean.

```sh
make ethics
```

Open [`target/ethics.html`](target/ethics.html). [Follow P3 into the generated Lean](fixtures/ethics-lean/README.md#see-it), or [start from a word and reuse its sense](fixtures/ethics-lean/README.md#from-a-word-to-a-checked-step). For an example using Rust alone, run `cargo run -- compile fixtures/backward-glance/program.hn --hermeneutic orpheus`.

### Run it from a web page

With [Node](https://nodejs.org/) 24 or newer, install the page's packages once with `npm --prefix web ci`. Then start the page and open <http://127.0.0.1:4518>. Set `PORT` to use another port.

```sh
make web
```

Import a `.hn` file, with its original text if you have it, and press **Compile**. The text opens as a book. Underlined words carry a note. Select them to see what they rest on and where they lead. The panel on the right follows the page, with counts and details for the whole text. The library keeps your place.

To edit a program or use the other commands, open the **Workbench**. Choose **Import file** or drop a `.hn` file into the editor. You can also paste a program or open **Examples**. Edit the text and press **Run**. Hermeneia saves the workspace copy and shows results beside the editor. Select a diagnostic to edit the line that caused it.

Try either [Rust](fixtures/ethics/Ethics.I.Propositions.hn) or [Lean](fixtures/ethics-lean/Ethics.I.Propositions.hn) version of `Ethics.I.Propositions.hn`. The app brings in the matching example and library. The Lean version checks `PartOne.hn` and shows the nine outcomes for this file first. For your own multi-file project, use **Files → Import folder**. The button beside **Run** opens the checker and entry settings. Use **More tools → Prepare a translation** for prose.

**History** reopens earlier results. The server reuses successful runs while the checker, settings and all input files match. Lean also caches individual checks across restarts. Start with `HERMENEIA_NO_CACHE=1 make web` to bypass both caches.

The [browser walkthrough](docs/demo/E18.md) covers reading a passage, following the evidence and comparing results. Your files are kept in `workspace/files` and each run with its inputs and reports in `workspace/runs`. Set `HERMENEIA_WORKSPACE` to use another folder. Press Ctrl-C in the terminal to stop the server.

[Walk through a complete review in the browser](docs/demo/E18.md), from the words of a passage to Lean and back.

### Choose a workflow

| Input | Commands | Guide |
| - | - | - |
| Typed argument (`typed module`) | `resolve` checks declarations, `verify` runs Lean, `replay` checks several entries | [Typed modules](docs/typed-modules.md) · [Seven examples](docs/demo/E14.md) |
| Shared senses | `vocabulary` searches names and meanings and shows uses | [Lookup](docs/typed-modules.md#looking-up-a-sense) |
| Rust reconstruction (`module`) | `check` follows explicit steps, `compare` traces changes between two reports | [Modules](docs/modules.md) · [Ethics walkthrough](docs/demo/E9.md) |
| Narration (ordered atoms) | `compile` assesses moves under a reading, `hermeneutics list` and `hermeneutics show` inspect readings | [Language](docs/language.md) · [Choose a reading](docs/demo/E3.md) |
| Translation | `packet` or `packet --typed` prints instructions for a separate chat. `check-translation` or `check-sources` checks quotations locally | [Review meaning by hand](docs/translation-review.md) |
| Saved JSON | `view` renders one report or compares two from the same checker (`check` or `verify`) | [Offline reader](docs/demo/E11.md) |

Run `cargo run -- --help` for all command forms. Use `-I DIR` for additional imports and `-o FILE` to save a report instead of printing it. Diagnostics for people go to stderr.

### Exit codes

| Exit code | Meaning |
| - | - |
| `0` | The program compiled, even if every move is a leap or `indeterminate`. `verify` or `replay` judged the claims, whatever it found. |
| `1` | Faulty program, reading or reconstruction, or evidence that disagrees with the passage (`defects_found`). See the report or stderr. `check` still reports claims after a cycle and `vocabulary` still lists senses from valid modules. |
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

The web page has its own checks. After setup, `make web-test` runs them all offline. To run them apart, use these from `web/`, after `cargo build`.

```sh
npm test                                          # component and server tests, needs Lean
npx playwright install chromium --only-shell      # once, fetches the browser
npm run e2e                                       # the happy paths in a browser, needs Lean
```

`verify` and `replay` keep what Lean found for each generated file in
`~/.cache/hermeneia/lean` (or under `$XDG_CACHE_HOME`), and ask Lean again only if the
file, the checker or the pinned toolchain changes. Failures of Lean are never kept. Set
`HERMENEIA_NO_CACHE=1` to check everything afresh, as you should for a result that
matters: anyone who can write to that folder could forge a finding. Delete the folder
to clear it.

Integration tests keep theirs in `target/tmp/hermeneia/lean`. Run
`HERMENEIA_NO_CACHE=1 cargo test --offline` to bypass it. Tests of the checker and of
failures of Lean never use it.
