---
id: E18-01
title: "Run Hermeneia from a local web page"
type: issue
epic: E18
priority: 1
requirements: [R2, R4, R5]
depends_on: [E11-07, E15-02, E19-05]
---

# E18-01 · Run Hermeneia from a local web page

## Goal

Start one local process, open its URL and press Run to see the result of an actual Hermeneia invocation.

## Tasks

- [x] Set up Vite with TypeScript and React. Use Material UI components for example selection, the Run button and the result panel.
- [x] Document one launch command after [setup](../../../README.md#setup). Serve a page and its API on loopback only. Reject requests from other origins and unexpected hosts.
- [x] Offer two named examples. Map each on the server to a fixed executable and argument list. Run without a shell. Accept no command strings, arbitrary flags or file paths.
- [x] Show the chosen invocation, a running state, exit code, stdout and stderr. Display output as inert text, including JSON on failure. Handle failure to start or finish and allow another run.
- [x] Set up Playwright and document how to run the first happy-path end-to-end test. Select the backward glance, press Run and inspect the result from the real binary through the local server.
- [x] Cover failure states with component and server integration tests. Check that refused requests spawn no process.

## Acceptance criteria

- The React app type-checks and builds with Vite. The Playwright test confirms that `compile fixtures/backward-glance/program.hn --hermeneutic orpheus` shows three atoms, one licensed relationship and one leap. It works without Lean.
- Running `verify fixtures/euthydemus/YourFather.hn -I library` shows the same two claim results as the local CLI. Both occur in one successful process. Missing Lean gives exit 3 and a visible backend error.
- A missing executable is distinguishable from a checker result. An unknown example or a cross-origin request cannot start a run. No example reads a saved answer.

## Notes

Ship this page on its own. The passage view, editing and full command selection come later.

- The server is plain `node:http` in `web/server`, run directly by Node 24, which strips the types. It adds no server framework. The page lives in `web/src`.
- New packages: React, Material UI with Emotion, Vite, TypeScript, Vitest with jsdom and Testing Library, and Playwright. The Rust crate is unchanged.
- A request names an example by its id in the path. The server reads no body, and needs its own `Host` and, for a run, its own `Origin`.
- Runs set `HERMENEIA_NO_CACHE=1`, so Lean checks each one afresh. A run is stopped, Lean included, after two minutes.
- The page waits for a run to end before showing its output.
