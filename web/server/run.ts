import { spawn } from "node:child_process";
import type { RunResult } from "../src/api.ts";

export type RunOptions = {
  binary: string;
  env: NodeJS.ProcessEnv;
  timeoutMs: number;
};

export function run(args: string[], cwd: string, options: RunOptions): Promise<RunResult> {
  return new Promise((resolve) => {
    // In a process group of its own, so that a timeout also stops Lean.
    const child = spawn(options.binary, args, {
      cwd,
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
