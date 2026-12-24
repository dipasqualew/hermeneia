# This is a prototype

Be nimble. The aim is a complete, complex example that works end to end, not a perfect edition or reading. Take the shortest route to the issue's goal, leave hard parts open with a one-line note, and skip scholarly checks, extra tooling and polish that nobody asked for. If something turns into a rabbit hole, drop it and move on.

# Working on an issue

Given an ID, read just its file, e.g. `cat docs/issues/pending/E19-02-*.md`.
If choosing work, see `docs/issues/README.md`. Pick the lowest priority number
with completed dependencies, first among epics, then within the epic.

Follow the issue's most specific example or test first. Otherwise choose one
row below. Use `rg -n '^##' FILE` to locate a section. Skip repository listings,
epic-wide globs, whole fixture directories, saved reports and history unless needed.

| Task | Start here |
| - | - |
| Lean (`verify`, `typed module`) | `fixtures/aristotle/WithExistence.hn`, syntax in `docs/typed-modules.md` |
| Rust reconstruction (`check`, `module`) | `docs/modules.md`, `fixtures/ethics/WithPriority.hn` |
| Narration (`compile`) | `docs/language.md`, `fixtures/backward-glance/program.hn` |
| Offline reader | `src/view/`, matching `tests/view*.rs` |
| Web app E2E tests | Follow [the Playwright standards](web/e2e/README.md) |

- Work one issue at a time. Tick tasks as you go and meet its acceptance criteria.
- Record decisions in Notes and lasting assumptions in `docs/assumptions.md`.
  If a decision would change R1–R4 in `brief.md`, put it under Flagged and ask before acting.
- Status is the folder. In the work commit, `git mv` the issue to
  `docs/issues/completed/`, move the epic too when finished, and update
  `docs/issues/README.md`.
- When starting an epic without issues, write and list its issues first. Use the backlog
  template and stable `E<n>-<nn>-<slug>.md` names.
