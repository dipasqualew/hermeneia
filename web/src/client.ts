import type { Example, RunDetail, RunSummary, Settings } from "./api.ts";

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
