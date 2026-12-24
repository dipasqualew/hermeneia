import { defineConfig } from "@playwright/test";

const port = 4519;

export default defineConfig({
  testDir: "e2e",
  use: { baseURL: `http://127.0.0.1:${port}` },
  webServer: {
    command: "rm -rf ../target/e2e-workspace && cargo build --locked && npm run build && npm start",
    env: { PORT: String(port), HERMENEIA_WORKSPACE: "../target/e2e-workspace" },
    url: `http://127.0.0.1:${port}`,
    timeout: 300_000,
  },
});
