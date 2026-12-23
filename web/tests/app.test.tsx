// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { App } from "../src/App.tsx";
import type { RunResult } from "../src/api.ts";

const examples = [{ id: "one", title: "One", args: ["verify", "One.hn"] }];
const reply = (body: unknown) => Promise.resolve(Response.json(body));

function serve(run: () => Promise<Response>) {
  vi.stubGlobal("fetch", (path: string) => (path === "/api/examples" ? reply(examples) : run()));
  render(<App />);
}

async function press() {
  await screen.findByText("hermeneia verify One.hn");
  fireEvent.click(screen.getByRole("button", { name: "Run" }));
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

test.each<[RunResult, string]>([
  [{ kind: "finished", exitCode: 3, stdout: "{}", stderr: "no lean" }, "Exit code 3: backend error"],
  [{ kind: "not_started", message: "ENOENT" }, "did not start: ENOENT"],
  [{ kind: "not_finished", message: "too slow", stdout: "", stderr: "" }, "did not finish: too slow"],
])("shows %o", async (result, expected) => {
  serve(() => reply(result));
  await press();
  expect((await screen.findByRole("alert")).textContent).toContain(expected);
});

test("shows output as text, never as markup", async () => {
  const stdout = '{"status":"error","text":"<img src=x>"}';
  serve(() => reply({ kind: "finished", exitCode: 1, stdout, stderr: "" }));
  await press();
  expect(await screen.findByText(stdout)).toBeTruthy();
  expect(document.querySelector("img")).toBeNull();
});

test("shows a running state, and can run again after a failure", async () => {
  let fail!: (cause: Error) => void;
  const run = vi.fn(() => new Promise<Response>((_, reject) => (fail = reject)));
  serve(run);
  await press();
  expect(screen.getByRole("button", { name: "Running…" })).toHaveProperty("disabled", true);
  fail(new Error("connection lost"));
  expect((await screen.findByRole("alert")).textContent).toContain("connection lost");
  await press();
  expect(run).toHaveBeenCalledTimes(2);
});
