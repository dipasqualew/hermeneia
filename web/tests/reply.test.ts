import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "vitest";
import type { Settings } from "../src/api.ts";
import { parseReadings } from "../src/Readings.tsx";
import { extractModules, planChecks } from "../src/reply.ts";

const fixtures = join(import.meta.dirname, "../../fixtures");
const read = (path: string) => readFileSync(join(fixtures, path), "utf8");
const settings: Settings = {
  command: "compile",
  entry: "",
  others: [],
  hermeneutic: "orpheus",
  disabledRules: ["return_condition"],
  library: "library",
  passage: "passage.txt",
  editions: [],
};

test("finds the modules of the saved typed reply, unchanged", () => {
  const modules = extractModules(read("typed-translations/encheiridion/raw_response.txt"));
  expect(modules).toHaveLength(5);
  for (const { name, text } of modules) {
    expect(text).toBe(read(`typed-translations/encheiridion/original/${name}`));
  }
  const checks = planChecks("work", modules, settings);
  expect(checks.map(({ label }) => label)).toEqual([
    "check-sources original/Encheiridion5.AsWritten.hn",
    "verify original/Encheiridion5.AsWritten.hn",
    "check-sources original/Encheiridion5.WithSocrates.hn",
    "verify original/Encheiridion5.WithSocrates.hn",
    "check-sources reviewed/Encheiridion5.AsWritten.hn",
    "verify reviewed/Encheiridion5.AsWritten.hn",
    "check-sources reviewed/Encheiridion5.WithSocrates.hn",
    "verify reviewed/Encheiridion5.WithSocrates.hn",
  ]);
  expect(checks[0]!.settings.editions).toEqual([{ name: "Long", path: "passage.txt" }]);
});

test("checks a returned narration under the chosen reading", () => {
  const modules = extractModules(read("translations/encheiridion/raw_response.txt"));
  expect(modules.map(({ name }) => name)).toEqual(["program.hn"]);
  const [check, compile] = planChecks("work", modules, settings);
  expect(check!.settings).toMatchObject({ command: "check-translation", passage: "passage.txt" });
  expect(compile!.settings).toMatchObject({
    command: "compile",
    hermeneutic: "orpheus",
    disabledRules: ["return_condition"],
    library: "",
  });
});

test("reads the list of readings", () => {
  expect(parseReadings("one 1\n  Reads.\n  --hermeneutic one\ntwo 2\n  --hermeneutic a/T.hn\n")).toEqual([
    { title: "one 1", description: "Reads.", hermeneutic: "one" },
    { title: "two 2", description: "", hermeneutic: "a/T.hn" },
  ]);
});
