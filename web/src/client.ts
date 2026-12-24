import type {
  Command,
  Example,
  Lookup,
  LookupAnswer,
  RunDetail,
  RunSummary,
  Settings,
} from "./api.ts";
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
export const importModule = (file: File) =>
  json<string | null>(`/api/module${query(file.name)}`, { method: "POST", body: file });
export const loadFiles = () => json<string[]>("/api/files");
export const loadRuns = () => json<RunSummary[]>("/api/runs");
export const loadRun = (id: string) => json<RunDetail>(`/api/runs/${id}`);
export const startRun = (settings: Settings) =>
  json<RunDetail>("/api/runs", { method: "POST", body: JSON.stringify(settings) });

/** A command that finished, even if it found faults. */
export type Found = { args: string[]; exitCode: number; stdout: string; stderr: string };

export async function lookup(question: Lookup): Promise<Found> {
  const init = { method: "POST", body: JSON.stringify(question) };
  const { args, result } = await json<LookupAnswer>("/api/lookup", init);
  if (result.kind !== "finished") throw new Error(`Hermeneia did not finish: ${result.message}`);
  // Faults leave the valid entries on stdout. Without any output there is nothing to show.
  if (result.exitCode !== 0 && !result.stdout) {
    throw new Error(result.stderr.trim().split("\n").at(-1) || `exit code ${result.exitCode}`);
  }
  return { args, ...result };
}

/** Keeps a byte order mark, since `Response.text` would drop it. */
export async function loadText(url: string): Promise<string> {
  const bytes = await (await send(url)).arrayBuffer();
  return new TextDecoder("utf-8", { ignoreBOM: true }).decode(bytes);
}

export const saveFile = (path: string, body: BodyInit) =>
  send(fileUrl(path), { method: "PUT", body });
export const createFile = (path: string, body: BodyInit) =>
  send(`${fileUrl(path)}&create`, { method: "PUT", body });

/** Copies a report of a run into the workspace, where `view` and `compare` can read it. */
export async function keepReport(id: string, output: string): Promise<string> {
  const path = `reports/original/${id}/${output}`;
  // A copy that is there already is the same, since neither it nor the run ever changes.
  if (!(await loadFiles()).includes(path)) {
    await createFile(path, await loadText(runFileUrl(id, `outputs/${output}`)));
  }
  return path;
}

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
    ? passage
      ? ["compile", "check-translation"]
      : ["compile"]
    : command === "check"
      ? ["check"]
      : [command === "verify" || command === "replay" ? "verify" : "resolve", "check-sources"];
  const runs = await Promise.all(commands.map((command) => startRun({ ...settings, others: [], command })));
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
