// Runs the real binary, so `cargo build` comes first.
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, expect, test } from "vitest";
import { Workspace } from "../server/workspace.ts";
import type { Command, Lookup, Settings } from "../src/api.ts";

const root = join(import.meta.dirname, "../..");
const binary = join(root, "target/debug/hermeneia");
const environment = { ...process.env, HERMENEIA_NO_CACHE: "1" };

/** Where the browser offers each option of a command, by the label of its control. */
const covered: Record<string, Record<string, string>> = {
  "": { "-h": "Help and version", "--version": "Help and version" },
  compile: {
    "--hermeneutic": "Reading",
    "-I": "Import folder (-I)",
    "--disable-rule": "Disabled rules",
    "-o": "Reports",
  },
  check: { "-I": "Import folder (-I)", "-o": "Reports" },
  resolve: { "-I": "Import folder (-I)", "-o": "Reports" },
  verify: {
    "-I": "Import folder (-I)",
    "-o": "Reports",
    "--text": "Reports",
    "--html": "Reports",
    "--obligations": "Reports",
  },
  replay: { "-o": "Reports", "-I": "Import folder (-I)" },
  vocabulary: { "-I": "Folders of modules", "--json": "JSON", "-o": "Download" },
  compare: { "-o": "Reports" },
  "hermeneutics list": { "-I": "Folder to search" },
  "hermeneutics show": {
    "-I": "Import folder (-I)",
    "--disable-rule": "Clear a rule",
    "--json": "Show JSON",
  },
  packet: {
    "--hermeneutic": "Reading, or Calculus",
    "-I": "Import folder (-I), or Library of senses",
    "--disable-rule": "Disabled rules, or Rules to leave out",
    "--typed": "Ask for typed modules, for Lean",
  },
  "check-translation": { "--passage": "Passage", "-o": "Reports" },
  "check-sources": { "--edition": "Add an edition", "-I": "Import folder (-I)", "-o": "Reports" },
  view: { "-o": "Reports" },
};

test("every command and option in the help has a place in the browser", () => {
  const help = spawnSync(binary, ["--help"], { encoding: "utf8" }).stdout;
  const usage = help.slice("usage: ".length, help.indexOf("\n\n"));
  const offered: Record<string, Set<string>> = {};
  for (const form of usage.split(/^\s*hermeneia /m).slice(1)) {
    const command = form.match(/^(hermeneutics )?[a-z][a-z-]*/)?.[0] ?? "";
    const options = (offered[command] ??= new Set());
    for (const [option] of form.matchAll(/(?<=[\s[])--?[a-zA-Z][a-z-]*/g)) options.add(option);
  }
  const sorted = (options: Iterable<string>) => [...options].sort();
  const names = (all: Record<string, Iterable<string>>) =>
    Object.fromEntries(Object.entries(all).map(([name, options]) => [name, sorted(options)]));
  // A difference here means that the CLI has grown, and the browser has not.
  expect(names(offered)).toEqual(
    names(Object.fromEntries(Object.entries(covered).map(([name, all]) => [name, Object.keys(all)]))),
  );
  // Each of these labels is written somewhere in the page.
  const source = readdirSync(join(root, "web/src"))
    .map((name) => readFileSync(join(root, "web/src", name), "utf8"))
    .join("\n");
  for (const label of Object.values(covered).flatMap((options) => Object.values(options))) {
    for (const part of label.split(", or ")) expect(source).toContain(part);
  }
});

let folder: string;
let files: string;
let workspace: Workspace;

beforeAll(() => {
  folder = mkdtempSync(join(tmpdir(), "hermeneia-cli-"));
  workspace = new Workspace(folder);
  files = join(folder, "files");
  cpSync(join(root, "fixtures"), join(files, "fixtures"), { recursive: true });
  cpSync(join(root, "library"), join(files, "library"), { recursive: true });
  const quoted = readFileSync(join(files, "fixtures/euthydemus/YourFather.hn"), "utf8");
  writeFileSync(join(files, "Faulty.hn"), quoted.replace("typed module", "faulty module"));
  writeFileSync(join(files, "changed.txt"), "Someone else was lost.");
  for (const name of ["WithPriority", "ReplacePriority"]) {
    const args = ["check", `fixtures/ethics/${name}.hn`, "-I", "library", "-o", `${name}.json`];
    expect(direct(args).exitCode).toBe(0);
  }
});
afterAll(() => rmSync(folder, { recursive: true }));

function direct(args: string[], env: NodeJS.ProcessEnv = environment) {
  const { status, stdout, stderr } = spawnSync(binary, args, { cwd: files, env, encoding: "utf8" });
  return { kind: "finished", exitCode: status, stdout, stderr };
}

const readAll = (from: string) =>
  Object.fromEntries(
    readdirSync(from, { recursive: true, withFileTypes: true })
      .filter((entry) => entry.isFile())
      .map((entry) => join(entry.parentPath, entry.name))
      .map((path) => [path.slice(from.length + 1), readFileSync(path, "utf8")]),
  );

const none = { others: [], hermeneutic: "", disabledRules: [], library: "", passage: "", editions: [] };
const climb = "fixtures/three-readings/program.hn";
const motive = "fixtures/three-readings/Readings.Motive.hn";
const father = "fixtures/euthydemus/YourFather.hn";
const glance = "fixtures/backward-glance";

type Case = {
  /** Written by hand, without the paths for reports. */
  args: string;
  exit: number;
  settings: Omit<Partial<Settings>, "command"> & { command: Command; entry: string };
  /** The options that the server adds to save reports in `../outputs`. */
  saves?: string;
  env?: NodeJS.ProcessEnv;
};
const formats =
  "--text ../outputs/report.txt --html ../outputs/report.html --obligations ../outputs/lean";
const cases: Case[] = [
  {
    args: `compile ${climb} --hermeneutic ${motive} --disable-rule need_to_see --disable-rule grief`,
    exit: 0,
    settings: {
      command: "compile",
      entry: climb,
      hermeneutic: motive,
      disabledRules: ["need_to_see", "grief"],
    },
  },
  {
    args: `compile ${glance}/malformed.hn --hermeneutic orpheus`,
    exit: 1,
    settings: { command: "compile", entry: `${glance}/malformed.hn`, hermeneutic: "orpheus" },
  },
  {
    args: `compile ${glance}/program.hn --hermeneutic orpheus`,
    exit: 70,
    settings: { command: "compile", entry: `${glance}/program.hn`, hermeneutic: "orpheus" },
    env: { ...environment, HERMENEIA_TEST_FAULT: "panic-after-assessment" },
  },
  {
    args: "check fixtures/ethics/WithPriority.hn -I library",
    exit: 0,
    settings: { command: "check", entry: "fixtures/ethics/WithPriority.hn", library: "library" },
  },
  {
    args: `resolve ${father} -I library`,
    exit: 0,
    settings: { command: "resolve", entry: father, library: "library" },
  },
  {
    args: `verify ${father} -I library`,
    exit: 0,
    settings: { command: "verify", entry: father, library: "library" },
    saves: formats,
  },
  {
    args: `verify ${father} -I library`,
    exit: 3,
    settings: { command: "verify", entry: father, library: "library" },
    saves: formats,
    env: { ...environment, PATH: "/nowhere" },
  },
  {
    args: `check-translation ${glance}/program.hn --passage changed.txt`,
    exit: 1,
    settings: {
      command: "check-translation",
      entry: `${glance}/program.hn`,
      passage: "changed.txt",
    },
  },
  {
    args:
      "check-sources fixtures/typed-review/Faulty.hn -I fixtures/aristotle " +
      "--edition Jenkinson=fixtures/aristotle/passage.txt " +
      "--edition Summary=fixtures/typed-review/summary.txt",
    // It finds defects, and one cited edition has no file.
    exit: 2,
    settings: {
      command: "check-sources",
      entry: "fixtures/typed-review/Faulty.hn",
      library: "fixtures/aristotle",
      editions: [
        { name: "Jenkinson", path: "fixtures/aristotle/passage.txt" },
        { name: "Summary", path: "fixtures/typed-review/summary.txt" },
      ],
    },
  },
  {
    args: "replay fixtures/aristotle/WithoutExistence.hn Faulty.hn -I library",
    exit: 1,
    settings: {
      command: "replay",
      entry: "fixtures/aristotle/WithoutExistence.hn",
      others: ["Faulty.hn"],
      library: "library",
    },
    saves: "-o ../outputs",
  },
  {
    args: "view WithPriority.json ReplacePriority.json",
    exit: 0,
    settings: { command: "view", entry: "WithPriority.json", others: ["ReplacePriority.json"] },
    saves: "-o ../outputs/page.html",
  },
  {
    args: "compare WithPriority.json ReplacePriority.json",
    exit: 0,
    settings: { command: "compare", entry: "WithPriority.json", others: ["ReplacePriority.json"] },
  },
  {
    args: "compare WithPriority.json fixtures/three-readings/expected.motive.report.json",
    exit: 2,
    settings: {
      command: "compare",
      entry: "WithPriority.json",
      others: ["fixtures/three-readings/expected.motive.report.json"],
    },
  },
];

test.each(cases)("exits $exit like `$args`", async ({ args, exit, settings, saves, env }) => {
  const options = { binary, env: env ?? environment, timeoutMs: 60_000 };
  const body = Buffer.from(JSON.stringify({ ...none, ...settings }));
  const { id, result } = workspace.detail(await workspace.start(body, options));

  const outputs = join(folder, "outputs");
  rmSync(outputs, { recursive: true, force: true });
  mkdirSync(outputs);
  const expected = direct([...args.split(" "), ...(saves?.split(" ") ?? [])], env);
  // A panic names its thread by a number that differs between runs.
  const settled = (text: string) => text.replace(/thread 'main' \(\d+\)/, "thread 'main'");
  if (result?.kind !== "finished") throw new Error(result?.message ?? "still running");
  expect({ ...result, stderr: settled(result.stderr) }).toEqual({
    ...expected,
    stderr: settled(expected.stderr),
  });
  expect(expected.exitCode).toBe(exit);

  const saved = readAll(join(folder, "runs", id, "outputs"));
  const printed = settings.command === "compare" ? "comparison.json" : "report.json";
  if (settings.command !== "replay" && expected.stdout) {
    expect(saved[printed]).toBe(expected.stdout);
    delete saved[printed];
  }
  expect(saved).toEqual(readAll(outputs));
  if (settings.command === "replay") {
    // The faulty entry leaves the result of the other.
    expect(Object.keys(saved)).toContain("WithoutExistence/report.json");
  }
});

const readings = "fixtures/three-readings";
test.each<[string, Lookup]>([
  ["--help", { command: "--help", folders: [] }],
  ["--version", { command: "--version", folders: [] }],
  [`hermeneutics list -I ${readings}`, { command: "hermeneutics list", folders: [readings] }],
  [
    `hermeneutics show ${motive} -I library --disable-rule grief --json`,
    {
      command: "hermeneutics show",
      hermeneutic: motive,
      folders: ["library"],
      disabledRules: ["grief"],
      json: true,
    },
  ],
  [
    "vocabulary possessive -I library -I fixtures/euthydemus --json",
    {
      command: "vocabulary",
      words: ["possessive"],
      folders: ["library", "fixtures/euthydemus"],
      json: true,
    },
  ],
  [
    `packet --hermeneutic ${motive} --disable-rule grief`,
    { command: "packet", hermeneutic: motive, folders: [], disabledRules: ["grief"] },
  ],
  [
    "packet --typed --hermeneutic classical -I library --disable-rule andIntro",
    {
      command: "packet",
      typed: true,
      hermeneutic: "classical",
      folders: ["library"],
      disabledRules: ["andIntro"],
    },
  ],
])("answers like `%s`", async (args, question) => {
  const options = { binary, env: environment, timeoutMs: 60_000 };
  const { result } = await workspace.lookup(Buffer.from(JSON.stringify(question)), options);
  expect(result).toEqual(direct(args.split(" ")));
});
