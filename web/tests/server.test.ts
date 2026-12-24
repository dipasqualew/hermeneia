// Runs the real binary, so `cargo build` comes first.
import { execFile } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { request, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, test } from "vitest";
import { examples } from "../server/examples.ts";
import type { RunOptions } from "../server/run.ts";
import { createApp } from "../server/server.ts";
import { Workspace } from "../server/workspace.ts";
import type { Lookup, RunDetail, Settings } from "../src/api.ts";

const root = join(import.meta.dirname, "../..");
const binary = join(root, "target/debug/hermeneia");
const env = { ...process.env, HERMENEIA_NO_CACHE: "1" };
const example = (id: string) => examples.find((candidate) => candidate.id === id)!.settings;
const narration = example("backward-glance");
const dialogue = example("your-father");

let folder: string;
let server: Server | undefined;
let port: number;

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), "hermeneia-web-"));
  mkdirSync(join(folder, "page"));
  writeFileSync(join(folder, "page/index.html"), "page");
});
afterEach(() => {
  server?.close();
  server = undefined;
  rmSync(folder, { recursive: true });
});

async function start(options: Partial<RunOptions> = {}) {
  const workspace = new Workspace(join(folder, "workspace"));
  const all = { binary, env, timeoutMs: 60_000, ...options };
  server = createApp(join(folder, "page"), root, workspace, all);
  await new Promise<void>((done) => server!.listen(0, "127.0.0.1", done));
  port = (server.address() as AddressInfo).port;
}

function send(method: string, path: string, body = "", headers?: Record<string, string>) {
  headers ??= { origin: `http://127.0.0.1:${port}` };
  return new Promise<{ status: number; body: string }>((resolve, reject) => {
    request({ host: "127.0.0.1", port, method, path, headers }, (response) => {
      let text = "";
      response.setEncoding("utf8").on("data", (chunk) => (text += chunk));
      response.on("end", () => resolve({ status: response.statusCode!, body: text }));
    })
      .on("error", reject)
      .end(body);
  });
}

const file = (path: string) => `/api/file?path=${encodeURIComponent(path)}`;

async function ok(method: string, path: string, body?: string): Promise<string> {
  const reply = await send(method, path, body);
  expect(reply).toMatchObject({ status: 200 });
  return reply.body;
}

const copy = (id: string) => ok("POST", `/api/examples/${id}`);
const run = async (settings: Settings): Promise<RunDetail> =>
  JSON.parse(await ok("POST", "/api/runs", JSON.stringify(settings)));
const detail = async (id: string): Promise<RunDetail> =>
  JSON.parse(await ok("GET", `/api/runs/${id}`));

async function edit(path: string, from: string, to: string) {
  const text = await ok("GET", file(path));
  expect(text).toContain(from);
  await ok("PUT", file(path), text.replace(from, to));
}

function report({ result }: RunDetail) {
  if (result?.kind !== "finished") throw new Error(`not finished: ${JSON.stringify(result)}`);
  return JSON.parse(result.stdout);
}

function script(text: string) {
  const path = join(folder, "fake");
  writeFileSync(path, `#!/bin/sh\n${text}\n`);
  chmodSync(path, 0o755);
  return path;
}

test("gives the same Lean report as the CLI, and keeps every form of it", async () => {
  await start();
  await copy("your-father");
  const cli = new Promise<string>((resolve, reject) => {
    const args = ["verify", "fixtures/euthydemus/YourFather.hn", "-I", "library"];
    execFile(binary, args, { cwd: root, env }, (error, out) => (error ? reject(error) : resolve(out)));
  });
  const [first, expected] = await Promise.all([run(dialogue), cli]);
  expect(first.result).toMatchObject({ kind: "finished", exitCode: 0, stdout: expected });
  expect(report(first).moves.map(({ outcome }: { outcome: string }) => outcome)).toEqual([
    "verified",
    "unwarranted_in_scope",
  ]);
  expect(first.outputs).toEqual(
    expect.arrayContaining(["report.html", "report.json", "report.txt"]),
  );
  expect(first.outputs.some((path) => /^lean\/.*\.lean$/.test(path))).toBe(true);

  const saved = () =>
    Promise.all(
      first.outputs.map((path) => ok("GET", `/api/runs/${first.id}${file(`outputs/${path}`).slice(4)}`)),
    );
  const before = await saved();
  await edit(dialogue.entry, "derivation", "derivatio");
  expect((await run(dialogue)).result).toMatchObject({ exitCode: 1 });
  expect(await saved()).toEqual(before);
});

test("reports missing Lean as a checker result", async () => {
  await start({ env: { ...env, PATH: folder } });
  await copy("your-father");
  const missing = await run(dialogue);
  expect(missing.result).toMatchObject({ kind: "finished", exitCode: 3 });
  expect(report(missing).status).toBe("backend_error");
});

test("keeps both runs when a rule is disabled", async () => {
  await start();
  await copy("backward-glance");
  const first = await run(narration);
  const second = await run({ ...narration, disabledRules: ["return_condition"] });
  const kinds = async ({ id }: RunDetail) =>
    report(await detail(id)).relationships.map(({ kind }: { kind: string }) => kind);
  expect(await kinds(first)).toEqual(["narrative_consequence", "hermeneutical_leap"]);
  expect(await kinds(second)).toEqual(["hermeneutical_leap", "hermeneutical_leap"]);
  expect((await detail(second.id)).settings.disabledRules).toEqual(["return_condition"]);
  expect(JSON.parse(await ok("GET", "/api/runs"))).toHaveLength(2);
});

test("a changed quotation is a source defect, and the judgement stays", async () => {
  await start();
  await copy("your-father");
  const sources: Settings = { ...dialogue, command: "check-sources" };
  expect(report(await run(sources)).status).toBe("passed");
  expect(report(await run({ ...dialogue, command: "resolve" })).status).toBe("resolved");
  const judged = await run(dialogue);

  await edit("fixtures/euthydemus/passage.txt", "he has puppies", "he has kittens");
  const defective = await run(sources);
  expect(defective.result).toMatchObject({ exitCode: 1 });
  expect(report(defective).status).toBe("defects_found");
  expect((await detail(judged.id)).changed).toEqual([]);
  expect(report(await run(dialogue))).toEqual(report(judged));
});

test("checks the Ethics, and marks its result when an import changes", async () => {
  await start();
  await copy("ethics");
  const { id, result, inputs } = await run(example("ethics"));
  expect(result).toMatchObject({ kind: "finished", exitCode: 0 });
  expect(Object.keys(inputs)).toContain("library/Std.Identity.hn");
  expect(Object.keys(inputs)).not.toContain("fixtures/ethics/Reverse.hn");
  await ok("PUT", file("fixtures/ethics/Reverse.hn"), "unrelated");
  expect((await detail(id)).changed).toEqual([]);
  await ok("PUT", file("library/Std.Identity.hn"), "changed");
  expect((await detail(id)).changed).toEqual(["library/Std.Identity.hn"]);
});

test("a run in flight keeps the inputs that it began with", async () => {
  await start({ binary: script(`touch '${folder}/begun'; sleep 1; cat "$2"`) });
  await copy("backward-glance");
  const text = await ok("GET", file(narration.entry));
  const going = run(narration);
  await expect.poll(() => existsSync(join(folder, "begun"))).toBe(true);
  await ok("PUT", file(narration.entry), "edited");
  const done = await going;
  expect(done.result).toMatchObject({ stdout: text });
  expect(done.changed).toEqual([narration.entry]);
});

test("distinguishes a missing executable from a run that takes too long", async () => {
  await start({ binary: join(folder, "fake"), timeoutMs: 500 });
  await copy("backward-glance");
  expect((await run(narration)).result).toMatchObject({ kind: "not_started" });
  script("echo begun; sleep 30");
  const expected = { kind: "not_finished", message: "stopped after 0.5 seconds" };
  expect((await run(narration)).result).toMatchObject(expected);
});

test("starts nothing for a refused request", async () => {
  const marker = join(folder, "started");
  await start({ binary: script(`touch '${marker}'`) });
  await copy("backward-glance");
  const body = JSON.stringify(narration);
  const strangers: Record<string, string>[] = [
    { origin: "http://evil.example" },
    { origin: "null" },
    {},
    { host: `evil.example:${port}`, origin: `http://evil.example:${port}` },
  ];
  for (const headers of strangers) {
    expect((await send("POST", "/api/runs", body, headers)).status).toBe(403);
    expect((await send("PUT", file("new.hn"), "", headers)).status).toBe(403);
  }
  const refused: Partial<Record<keyof Settings, unknown>>[] = [
    { command: "vocabulary" },
    { entry: "--help" },
    { entry: "../../outside.hn" },
    { entry: join(root, narration.entry) },
    { entry: "absent.hn" },
    { hermeneutic: "--help" },
    { hermeneutic: "" },
    { hermeneutic: "../reading.hn" },
    { disabledRules: ["-o"] },
    { library: "../.." },
    { command: "check-translation", passage: "" },
    { command: "check-sources", editions: [{ name: "--help", path: narration.passage }] },
    { command: "check-sources", editions: [{ name: "Jowett", path: "/etc/hosts" }] },
  ];
  for (const change of refused) {
    const { status } = await send("POST", "/api/runs", JSON.stringify({ ...narration, ...change }));
    expect([400, 404], JSON.stringify(change)).toContain(status);
  }
  expect((await send("POST", "/api/runs", "not JSON")).status).toBe(400);
  expect(existsSync(marker)).toBe(false);

  // The same script does leave its mark when a run is allowed.
  await run(narration);
  expect(existsSync(marker)).toBe(true);
});

test("reads and writes only inside the workspace", async () => {
  await start();
  const original = join(root, narration.entry);
  const text = readFileSync(original, "utf8");
  symlinkSync(join(root, "fixtures"), join(folder, "workspace/files/linked"));
  symlinkSync(original, join(folder, "workspace/files/program.hn"));

  const paths = [
    original,
    `../../../${narration.entry}`,
    "linked/backward-glance/program.hn",
    "program.hn",
    "-o",
    "a//b.hn",
    "",
  ];
  for (const path of paths) {
    expect((await send("PUT", file(path), "overwritten")).status, path).toBe(400);
    expect((await send("GET", file(path))).status, path).toBe(400);
  }
  expect((await send("GET", "/api/runs/none/file?path=inputs/../run.json")).status).toBe(400);
  expect(JSON.parse(await ok("GET", "/api/files"))).toEqual([]);

  // Only the copy can change, and opening the example again keeps the change.
  await copy("backward-glance");
  await ok("PUT", file(narration.entry), "mine");
  await copy("backward-glance");
  expect(await ok("GET", file(narration.entry))).toBe("mine");
  expect((await send("PUT", `${file(narration.entry)}&create`, "other")).status).toBe(409);
  expect(readFileSync(original, "utf8")).toBe(text);
});

test("looks things up without a run, and leaves an original alone", async () => {
  await start();
  await copy("climb");
  const ask = async (question: Lookup) =>
    JSON.parse(await ok("POST", "/api/lookup", JSON.stringify(question)));
  const folders = ["fixtures/three-readings"];
  const { result } = await ask({ command: "hermeneutics list", folders });
  expect(result).toMatchObject({ exitCode: 1 });
  expect(result.stdout).toContain("motive 1");
  expect(result.stderr).toContain("Limits.JointPremises.hn");
  const hermeneutic = "fixtures/three-readings/Readings.Motive.hn";
  const packet = await ask({ command: "packet", folders: [], hermeneutic, disabledRules: ["grief"] });
  expect(packet.args).toEqual(["packet", "--hermeneutic", hermeneutic, "--disable-rule", "grief"]);
  expect(packet.result).toMatchObject({ exitCode: 0 });
  expect(JSON.parse(await ok("GET", "/api/runs"))).toEqual([]);

  for (const bad of [
    { command: "replay", folders: [] },
    { command: "vocabulary", folders: ["../.."] },
    { command: "vocabulary", folders, words: ["-o"] },
    { command: "packet", folders: [], hermeneutic: "--typed" },
  ]) {
    expect((await send("POST", "/api/lookup", JSON.stringify(bad))).status).toBe(400);
  }

  await ok("PUT", `${file("work/original/a.hn")}&create`, "as it arrived");
  expect((await send("PUT", file("work/original/a.hn"), "changed")).status).toBe(403);
  expect(await ok("GET", file("work/original/a.hn"))).toBe("as it arrived");
});

test("replays entries in a fresh folder, and keeps the others when one is faulty", async () => {
  await start();
  await copy("seven-checks");
  const settings = {
    ...example("seven-checks"),
    others: ["fixtures/aristotle/WithoutExistence.hn", "fixtures/euthydemus/YourFather.hn"],
  };
  await edit("fixtures/euthydemus/YourFather.hn", "typed module", "faulty module");
  const first = await run(settings);
  expect(first.result).toMatchObject({ kind: "finished", exitCode: 1 });
  expect(first.outputs).toEqual(
    expect.arrayContaining(["summary.txt", "WithExistence/report.html", "WithoutExistence/report.json"]),
  );
  // Each entry finds the imports beside it.
  expect(Object.keys(first.inputs)).toContain("fixtures/aristotle/Aristotle.Terms.hn");
  const second = await run({ ...settings, others: [] });
  expect(second.result).toMatchObject({ exitCode: 0 });
  expect(second.outputs).not.toContain("WithoutExistence/report.json");
});

test("compares saved reports without Lean, and passes on why a pair is refused", async () => {
  await start({ env: { ...env, PATH: "/nonexistent" } });
  await copy("ethics");
  const ethics = example("ethics");
  const keep = async (entry: string, path: string) => {
    const { result } = await run({ ...ethics, entry });
    await ok("PUT", `${file(path)}&create`, (result as { stdout: string }).stdout);
    return path;
  };
  const before = await keep("fixtures/ethics/WithPriority.hn", "before.json");
  const after = await keep("fixtures/ethics/ReplacePriority.hn", "after.json");
  const pair = { ...ethics, entry: before, others: [after] };

  const difference = await run({ ...pair, command: "compare" });
  expect(difference.outputs).toEqual(["comparison.json"]);
  const expected = readFileSync(join(root, "fixtures/ethics/expected.replace-priority.comparison.json"));
  expect((difference.result as { stdout: string }).stdout).toBe(expected.toString());
  expect((await run({ ...pair, command: "view" })).outputs).toEqual(["page.html"]);

  await copy("climb");
  const narrated = "fixtures/three-readings/expected.motive.report.json";
  const refused = await run({ ...pair, command: "view", others: [narrated] });
  expect(refused.result).toMatchObject({ exitCode: 2, stderr: expect.stringContaining("cannot compare") });
  expect(refused.outputs).toEqual([]);
});

test("reuses successful runs until a setting or an imported module changes", async () => {
  await start({ env: { ...env, HERMENEIA_NO_CACHE: undefined } });
  await copy("ethics");
  const entry = example("ethics");
  const first = await run(entry);
  expect((await run(entry))).toMatchObject({ id: first.id, cached: true, outputs: first.outputs });
  expect(JSON.parse(await ok("GET", "/api/runs"))).toHaveLength(1);
  const other = await run({ ...entry, library: "" });
  expect(other.id).not.toBe(first.id);
  expect((await run(entry)).id).toBe(first.id);
  await ok("PUT", file("library/Std.Identity.hn"), "invalid");
  const broken = await run(entry);
  expect(broken.id).not.toBe(first.id);
  expect(broken.result).toMatchObject({ exitCode: 1 });
  expect((await run(entry)).id).not.toBe(broken.id);
});

test("skips binary Finder metadata when copying an example", () => {
  const workspace = new Workspace(join(folder, "workspace"));
  const source = join(folder, "fixtures/ethics");
  mkdirSync(source, { recursive: true });
  writeFileSync(join(source, ".DS_Store"), Buffer.from([255]));
  writeFileSync(join(source, "._Test.hn"), Buffer.from([255]));
  writeFileSync(join(source, "Test.hn"), "module Test");
  workspace.copy({ ...examples[0]!, folders: ["fixtures"] }, folder);
  expect(workspace.list()).toEqual(["fixtures/ethics/Test.hn"]);
});

test("finds the text that an edition names, and the text of a bundled narration", async () => {
  await start();
  await send("POST", "/api/examples/part-one");
  const settings = { ...example("part-one"), command: "check-sources", editions: [] };
  const run: RunDetail = JSON.parse((await send("POST", "/api/runs", JSON.stringify(settings))).body);
  expect(run.settings.editions).toEqual([{ name: "Elwes", path: "fixtures/ethics/source/part-1.txt" }]);
  expect(run.result).toMatchObject({ kind: "finished", exitCode: 0 });

  const program = readFileSync(join(root, narration.entry), "utf8");
  const found = await send("POST", "/api/module?path=program.hn", program);
  expect(JSON.parse(found.body)).toBe(narration.entry);
  expect(JSON.parse((await send("GET", "/api/files")).body)).toContain(narration.passage);
  const other = await send("POST", "/api/module?path=program.hn", `${program}# mine\n`);
  expect(JSON.parse(other.body)).toBeNull();
});
