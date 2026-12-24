# Web app E2E tests

Run `npm run e2e` from `web/` with Chromium and the pinned Lean installed.
Playwright builds the app and CLI and starts a local server with a fresh workspace.

1. Keep all locators in page object models under `pages/`. Specs call actions and
   assertions on the page objects. Keep the expected results in the spec.
2. Find elements by accessible role and name (`getByRole`) or control label
   (`getByLabel`). Scope repeated controls to named groups or lists. If a target
   is ambiguous or inaccessible, fix the app's semantics. Avoid CSS, XPath,
   test IDs, text searches and DOM traversal.
3. Extend a journey when it already opens the example you need. Use `test.step`
   to name distinct parts. Start a new test for an independent setup.
4. Mock LLM calls. For the manual translation handoff, import the recorded
   `raw_response.txt` as the model reply. Never use live providers or API keys.
5. Reuse Lean findings for identical inputs. Playwright keeps the CLI cache
   in `target/e2e-cache/hermeneia/lean` across workspace resets. Changed inputs
   go back to Lean. Set `HERMENEIA_NO_CACHE=1` to force a fresh check.
