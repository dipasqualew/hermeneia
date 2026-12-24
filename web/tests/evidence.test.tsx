// @vitest-environment jsdom
// Runs the real binary, so `cargo build` comes first.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import { evidenceFor } from "../src/evidence.ts";
import { EvidenceView } from "../src/EvidenceView.tsx";

const cwd = join(import.meta.dirname, "../..");
const verify = (entry: string, env = process.env) =>
  JSON.parse(
    spawnSync("target/debug/hermeneia", ["verify", `fixtures/${entry}`, "-I", "library"], {
      cwd,
      env,
      encoding: "utf8",
    }).stdout,
  );
const show = (report: unknown, claim: string) =>
  render(
    <EvidenceView
      evidence={evidenceFor(report, claim)!}
      run={{ id: "run-1", outputs: [] }}
      onFocus={() => {}}
      links={(ids) => ids.join(", ")}
      sourceOf={() => undefined}
      onOpen={() => {}}
    />,
  ).container.textContent!;

afterEach(cleanup);

test("follows a derivation back to its grounds and its Lean lines", () => {
  const report = verify("euthydemus/YourFather.hn");
  const [attempt] = evidenceFor(report, "Euthydemus.Dog.a_father_and_yours")!.attempts;
  expect(attempt!.entries.at(-1)).toMatchObject({
    key: "step both",
    rule: "andIntro",
    steps: ["a_father", "yours"],
    items: ["Euthydemus.Dog.father_of_puppies", "Euthydemus.Dog.dog_is_yours"],
    line: 28,
  });
  // Without the saved files the judgement stays, and the missing one is named.
  const text = show(report, "Euthydemus.Dog.your_father");
  expect(text).toContain("unwarranted_in_scope");
  expect(text).toContain("2-YourFather.an_ordinary_household.lean of this run is unavailable");
});

test("tells rejected, waiting and accepted attempts apart", () => {
  const report = verify("broken-steps/Voyage.hn");
  const results = (claim: string) =>
    evidenceFor(report, claim)!.attempts.map(({ name, result }) => [name, result]);
  expect(results("Voyage.sung")).toEqual([
    ["Voyage.by_search", "waiting"],
    ["Voyage.by_sailing", "accepted"],
  ]);
  const text = show(report, "Voyage.Departure.away");
  expect(text).toContain("step gone · rejected here");
  expect(text).toContain("Found Voyage.Terms.HasAShip(Voyage.Terms.odysseus)");
  expect(text).toContain("does not show that the claim lacks a warrant");
  expect(text).not.toMatch(/unwarranted|leap/);
});

test("leaves a claim not judged when Lean cannot run", () => {
  const report = verify("broken-steps/Voyage.hn", { PATH: "/nowhere", HERMENEIA_NO_CACHE: "1" });
  show(report, "Voyage.Departure.equipped");
  expect(screen.getByRole("heading", { level: 4 }).textContent).toBe("Evidence · not_judged");
  expect(screen.getByText(/because Lean failed/)).toBeTruthy();
});
