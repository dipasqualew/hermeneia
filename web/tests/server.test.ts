// Runs the real binary, so `cargo build` comes first.
import { execFile } from "node:child_process";
import { chmodSync, existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { request, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, test } from "vitest";
import type { RunOptions } from "../server/run.ts";
import { createApp } from "../server/server.ts";
import type { RunResult } from "../src/api.ts";

const root = join(import.meta.dirname, "../..");
const binary = join(root, "target/debug/hermeneia");
const env = { ...process.env, HERMENEIA_NO_CACHE: "1" };

let folder: string;
let server: Server | undefined;

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), "hermeneia-web-"));
  writeFileSync(join(folder, "index.html"), "page");
});
afterEach(() => {
  server?.close();
  server = undefined;
  rmSync(folder, { recursive: true });
});

async function start(options: Partial<RunOptions> = {}) {
  server = createApp(folder, { binary, root, env, timeoutMs: 60_000, ...options });
  await new Promise<void>((done) => server!.listen(0, "127.0.0.1", done));
  return (server.address() as AddressInfo).port;
}

function send(port: number, method: string, path: string, headers: Record<string, string> = {}) {
  return new Promise<{ status: number; body: string }>((resolve, reject) => {
    request({ host: "127.0.0.1", port, method, path, headers }, (response) => {
      let body = "";
      response.setEncoding("utf8").on("data", (text) => (body += text));
      response.on("end", () => resolve({ status: response.statusCode!, body }));
    })
      .on("error", reject)
      .end();
  });
}

async function run(port: number, id: string): Promise<RunResult> {
  const origin = `http://127.0.0.1:${port}`;
  const { status, body } = await send(port, "POST", `/api/run/${id}`, { origin });
  expect(status).toBe(200);
  return JSON.parse(body);
}

function script(text: string) {
  const path = join(folder, "fake");
  writeFileSync(path, `#!/bin/sh\n${text}\n`);
  chmodSync(path, 0o755);
  return path;
}

test("gives the same Lean report as the CLI", async () => {
  const cli = new Promise<string>((resolve, reject) => {
    const args = ["verify", "fixtures/euthydemus/YourFather.hn", "-I", "library"];
    execFile(binary, args, { cwd: root, env }, (error, out) => (error ? reject(error) : resolve(out)));
  });
  const [result, expected] = await Promise.all([run(await start(), "your-father"), cli]);
  expect(result).toMatchObject({ kind: "finished", exitCode: 0, stdout: expected });
  const { moves } = JSON.parse(expected) as { moves: { outcome: string }[] };
  expect(moves.map(({ outcome }) => outcome)).toEqual(["verified", "unwarranted_in_scope"]);
});

test("reports missing Lean as a checker result", async () => {
  const port = await start({ env: { ...env, PATH: folder } });
  const result = await run(port, "your-father");
  expect(result).toMatchObject({ kind: "finished", exitCode: 3 });
  if (result.kind !== "finished") return;
  expect(JSON.parse(result.stdout).status).toBe("backend_error");
  expect(result.stderr).toContain("cannot run `lean`");
});

test("distinguishes a missing executable", async () => {
  const port = await start({ binary: join(folder, "absent") });
  expect(await run(port, "backward-glance")).toMatchObject({ kind: "not_started" });
});

test("stops a run that takes too long, then runs again", async () => {
  const port = await start({ binary: script("echo begun; sleep 30"), timeoutMs: 500 });
  const expected = { kind: "not_finished", message: "stopped after 0.5 seconds" };
  expect(await run(port, "backward-glance")).toMatchObject(expected);
  expect(await run(port, "backward-glance")).toMatchObject(expected);
});

test("starts nothing for a refused request", async () => {
  const marker = join(folder, "started");
  const port = await start({ binary: script(`touch '${marker}'`) });
  const origin = `http://127.0.0.1:${port}`;
  const path = "/api/run/backward-glance";

  expect((await send(port, "POST", path, { origin: "http://evil.example" })).status).toBe(403);
  expect((await send(port, "POST", path, { origin: "null" })).status).toBe(403);
  expect((await send(port, "POST", path)).status).toBe(403);
  const rebound = { host: `evil.example:${port}`, origin: `http://evil.example:${port}` };
  expect((await send(port, "POST", path, rebound)).status).toBe(403);
  expect((await send(port, "POST", "/api/run/unknown", { origin })).status).toBe(404);
  expect((await send(port, "POST", `${path}?args=--help`, { origin })).status).toBe(404);
  expect((await send(port, "GET", path)).status).toBe(404);
  expect(existsSync(marker)).toBe(false);

  // The same script does leave its mark when a run is allowed.
  await run(port, "backward-glance");
  expect(existsSync(marker)).toBe(true);
});
