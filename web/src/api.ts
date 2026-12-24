/** What the local server and the page say to each other. */

export const commands = [
  "compile",
  "check",
  "resolve",
  "verify",
  "check-translation",
  "check-sources",
  "replay",
  "view",
  "compare",
] as const;
export type Command = (typeof commands)[number];

/** The paths are relative to the workspace. An empty string means that nothing is chosen. */
export type Settings = {
  command: Command;
  /** The program or module, or the report for `view` and `compare`. */
  entry: string;
  /** More entries to replay, or the report to compare with. */
  others: string[];
  hermeneutic: string;
  disabledRules: string[];
  library: string;
  passage: string;
  editions: { name: string; path: string }[];
};

/** The settings that a command has besides its entry. */
export const applicable: Record<Command, (keyof Settings)[]> = {
  compile: ["hermeneutic", "disabledRules", "library"],
  check: ["library"],
  resolve: ["library"],
  verify: ["library"],
  "check-translation": ["passage"],
  "check-sources": ["library", "editions"],
  replay: ["others", "library"],
  view: ["others"],
  compare: ["others"],
};

/** Whether a command reads saved reports instead of modules. It never starts Lean. */
export const readsReports = (command: Command) => command === "view" || command === "compare";

export type Example = {
  id: string;
  title: string;
  folders: string[];
  settings: Settings;
  /** How the library presents it to a reader. */
  book?: { title: string; author: string; about: string };
};

export type RunResult =
  | { kind: "finished"; exitCode: number; stdout: string; stderr: string }
  | { kind: "not_started"; message: string }
  | { kind: "not_finished"; message: string; stdout: string; stderr: string };

export type Run = {
  id: string;
  settings: Settings;
  args: string[];
  /** Each input with the checksum of the copy that the run read. */
  inputs: Record<string, string>;
  /** Absent while the run is going. */
  result?: RunResult;
};

/** A question to the catalogue. It reads the workspace, and no run is kept. */
export type Lookup = {
  command:
    | "hermeneutics list"
    | "hermeneutics show"
    | "vocabulary"
    | "packet"
    | "--help"
    | "--version";
  /** Where to look for modules (`-I`). Only `vocabulary` takes several. */
  folders: string[];
  hermeneutic?: string;
  disabledRules?: string[];
  words?: string[];
  json?: boolean;
  typed?: boolean;
};
export type LookupAnswer = { args: string[]; result: RunResult };

/** Whether a file is part of a reply as it arrived, or a saved report. It is never overwritten. */
export const isOriginal = (path: string) => path.split("/").slice(0, -1).includes("original");

export type RunSummary = Pick<Run, "id" | "args"> & {
  state: string;
  /** The inputs that differ in the workspace now, including files that a new run would add. */
  changed: string[];
};

export type RunDetail = Run & Pick<RunSummary, "changed"> & { outputs: string[]; cached?: boolean };

/** Finder metadata can appear anywhere in a picked folder or a local example. */
export const isMetadata = (name: string) => name === ".DS_Store" || name.startsWith("._");
