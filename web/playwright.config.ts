import { defineConfig } from "@playwright/test";
import { resolve } from "node:path";

const port = 4519;

export default defineConfig({
  testDir: "e2e",
  // The tests share one workspace, and so one list of runs.
  workers: 1,
  timeout: 90_000,
  use: { baseURL: `http://127.0.0.1:${port}` },
  webServer: {
    command: "rm -rf ../target/e2e-workspace && cargo build --locked && npm run build && npm start",
    env: {
      PORT: String(port),
      HERMENEIA_WORKSPACE: "../target/e2e-workspace",
      HERMENEIA_E2E_CACHE: resolve(import.meta.dirname, "../target/e2e-cache"),
    },
    url: `http://127.0.0.1:${port}`,
    timeout: 300_000,
  },
});
