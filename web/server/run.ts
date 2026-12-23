import { spawn } from "node:child_process";
import type { Example, RunResult } from "../src/api.ts";

/** The only invocations the page can start. A request names one by its id. */
export const examples: Example[] = [
  {
    id: "backward-glance",
    title: "The backward glance (narration)",
    args: ["compile", "fixtures/backward-glance/program.hn", "--hermeneutic", "orpheus"],
  },
  {
    id: "your-father",
    title: "Euthydemus: he is your father (Lean)",
    args: ["verify", "fixtures/euthydemus/YourFather.hn", "-I", "library"],
  },
];

export type RunOptions = {
  binary: string;
  root: string;
  env: NodeJS.ProcessEnv;
  timeoutMs: number;
};

export function run(args: string[], options: RunOptions): Promise<RunResult> {
  return new Promise((resolve) => {
    // In a process group of its own, so that a timeout also stops Lean.
    const child = spawn(options.binary, args, {
      cwd: options.root,
      env: options.env,
      stdio: ["ignore", "pipe", "pipe"],
      detached: true,
    });
    let stdout = "";
    let stderr = "";
    let timedOut = false;
    child.stdout.setEncoding("utf8").on("data", (text) => (stdout += text));
    child.stderr.setEncoding("utf8").on("data", (text) => (stderr += text));

    const timer = setTimeout(() => {
      timedOut = true;
      if (child.pid) process.kill(-child.pid, "SIGKILL");
    }, options.timeoutMs);

    child.on("error", (error) => {
      clearTimeout(timer);
      resolve({ kind: "not_started", message: error.message });
    });
    child.on("close", (exitCode, signal) => {
      clearTimeout(timer);
      if (timedOut) {
        const message = `stopped after ${options.timeoutMs / 1000} seconds`;
        resolve({ kind: "not_finished", message, stdout, stderr });
      } else if (exitCode === null) {
        resolve({ kind: "not_finished", message: `ended by ${signal}`, stdout, stderr });
      } else {
        resolve({ kind: "finished", exitCode, stdout, stderr });
      }
    });
  });
}
