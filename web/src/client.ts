import type { Command, Example, RunDetail, RunSummary, Settings } from "./api.ts";
import { buildReview, type Review } from "./passage.ts";

async function send(path: string, init?: RequestInit): Promise<Response> {
  const response = await fetch(path, init);
  if (response.ok) return response;
  const { error } = await response.json().catch(() => ({}));
  throw new Error(error ?? `the server answered ${response.status}`);
}

const query = (path: string) => `?path=${encodeURIComponent(path)}`;
const json = async <T>(path: string, init?: RequestInit): Promise<T> =>
  (await send(path, init)).json();

export const fileUrl = (path: string) => `/api/file${query(path)}`;
export const runFileUrl = (id: string, path: string) => `/api/runs/${id}/file${query(path)}`;

export const loadExamples = () => json<Example[]>("/api/examples");
export const copyExample = (id: string) => json(`/api/examples/${id}`, { method: "POST" });
export const loadFiles = () => json<string[]>("/api/files");
export const loadRuns = () => json<RunSummary[]>("/api/runs");
export const loadRun = (id: string) => json<RunDetail>(`/api/runs/${id}`);
export const startRun = (settings: Settings) =>
  json<RunDetail>("/api/runs", { method: "POST", body: JSON.stringify(settings) });

/** Keeps a byte order mark, since `Response.text` would drop it. */
export async function loadText(url: string): Promise<string> {
  const bytes = await (await send(url)).arrayBuffer();
  return new TextDecoder("utf-8", { ignoreBOM: true }).decode(bytes);
}

export const saveFile = (path: string, body: BodyInit) =>
  send(fileUrl(path), { method: "PUT", body });
export const createFile = (path: string, body: BodyInit) =>
  send(`${fileUrl(path)}&create`, { method: "PUT", body });

/** The report comes first, then the source check, which `check` does not have. */
export type Reading = {
  runs: RunDetail[];
  review: Review;
  report: unknown;
  texts: Record<string, string>;
};

/** Runs the source check beside the chosen report, and joins them if they read the same files. */
export async function readPassage(settings: Settings): Promise<Reading> {
  const { command, passage } = settings;
  const narrated = command === "compile" || command === "check-translation";
  const commands: Command[] = narrated
    ? ["compile", "check-translation"]
    : command === "check"
      ? ["check"]
      : [command === "verify" ? "verify" : "resolve", "check-sources"];
  const runs = await Promise.all(commands.map((command) => startRun({ ...settings, command })));
  const inputs: Record<string, string> = {};
  const texts: Record<string, string> = {};
  for (const run of runs) {
    for (const [path, checksum] of Object.entries(run.inputs)) {
      if (inputs[path] && inputs[path] !== checksum) {
        throw new Error(`${path} changed between the two checks. Read the passage again.`);
      }
      if (inputs[path]) continue;
      inputs[path] = checksum;
      texts[path] = await loadText(runFileUrl(run.id, `inputs/${path}`));
    }
  }
  const [report, check] = runs.map(({ result }) => {
    try {
      return result?.kind === "finished" ? JSON.parse(result.stdout) : undefined;
    } catch {
      return undefined;
    }
  });
  return { runs, texts, report, review: buildReview(report, check, narrated ? passage : undefined) };
}
