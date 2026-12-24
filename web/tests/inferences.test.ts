// Runs the real binary, so `cargo build` comes first.
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { expect, test } from "vitest";
import { relying, supporting, type Link } from "../src/inferences.ts";
import { buildReview } from "../src/passage.ts";

const cwd = join(import.meta.dirname, "../..");
const report = (...args: string[]) =>
  JSON.parse(spawnSync("target/debug/hermeneia", args, { cwd, encoding: "utf8" }).stdout);
const modules = (...args: string[]) =>
  buildReview(report(...args, "-I", "library"), undefined).inferences.links;
const brief = (links: Link[]) => links.map(({ kind, label, from }) => [kind, label, from]);

function narration(folder: string, hermeneutic: string) {
  const compiled = report("compile", `fixtures/${folder}/program.hn`, "--hermeneutic", hermeneutic);
  return buildReview(compiled, undefined, "passage.txt");
}

test("shows both warrants of a move under one reading, and a leap under another", () => {
  const under = (name: string) => narration("three-readings", `fixtures/three-readings/${name}.hn`);
  const [motive, cause] = [under("Readings.Motive"), under("Readings.Cause")];
  expect(brief(supporting(motive.inferences.links, "A4"))).toEqual([
    ["warrant", "fear_of_loss", ["A3"]],
    ["warrant", "need_to_see", ["A3"]],
  ]);
  expect(brief(supporting(cause.inferences.links, "A4"))).toEqual([["leap", "leap", ["A3"]]]);
  for (const { items } of [motive, cause]) {
    expect(items.find(({ id }) => id === "A6")!.notes[0]).toContain("Therefore");
  }
});

test("keeps a leap, an unassessed pair and an opaque endpoint apart", () => {
  const { links, unassessed } = narration("backward-glance", "orpheus").inferences;
  expect(brief(supporting(links, "A3"))).toEqual([["leap", "leap", ["A2"]]]);
  expect(unassessed).toEqual([{ from: "A1", to: "A3" }]);
  const [opaque] = supporting(narration("opaque", "orpheus").inferences.links, "A2");
  expect(opaque).toMatchObject({
    kind: "indeterminate",
    details: ["Cannot be assessed: A2 contains opaque text"],
  });
});

test("follows Lean's grounds both ways without turning a citation into a proof", () => {
  const links = modules("verify", "fixtures/euthydemus/YourFather.hn");
  const step = "Euthydemus.Dog.a_father_and_yours";
  const grants = ["Euthydemus.Dog.father_of_puppies", "Euthydemus.Dog.dog_is_yours"];
  expect(supporting(links, step)).toMatchObject([
    { kind: "cited", from: grants, outcome: "verified" },
    { kind: "proof", from: grants, added: ["Std.Kinship.IsAFather"], checker: "Lean" },
  ]);
  expect(relying(links, step)).toMatchObject([
    { kind: "cited", to: "Euthydemus.Dog.your_father", outcome: "unwarranted_in_scope" },
    { kind: "countermodel", to: "Euthydemus.Dog.your_father" },
  ]);
});

test("separates the demonstrations of P11, and citations from proof inputs", () => {
  const links = modules("check", "fixtures/ethics/WithExistence.hn");
  const name = (short: string) => `Ethics.I.Existence.${short}`;
  const demonstrations = supporting(links, name("P11"));
  expect(demonstrations.length).toBeGreaterThan(2);
  expect(demonstrations.every(({ kind, from }) => kind === "demonstration" && from.length === 1)).toBe(true);
  const direct = supporting(links, name("P11_dem1_directly"));
  expect(direct[0]).toMatchObject({ kind: "cited", from: [name("P7")] });
  expect(direct[1]).toMatchObject({ kind: "proof", from: [name("P7_dem_in_general")] });
  expect(direct[1]!.added).toContain("Ethics.I.Definitions.God");
});

test("writes out each combination of alternative supports", () => {
  const routes = supporting(modules("check", "fixtures/proof-paths/Paths.hn"), "Paths.Joint").filter(
    ({ kind }) => kind === "proof",
  );
  expect(routes.map(({ from }) => from.map((id) => id.split(".").at(-1)))).toEqual([
    ["Tall"],
    ["Pending"],
    ["Gap", "Tall"],
    ["Gap", "Pending"],
  ]);
});
