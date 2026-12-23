/** What the local server and the page say to each other. */

export type Example = { id: string; title: string; args: string[] };

export type RunResult =
  | { kind: "finished"; exitCode: number; stdout: string; stderr: string }
  | { kind: "not_started"; message: string }
  | { kind: "not_finished"; message: string; stdout: string; stderr: string };
