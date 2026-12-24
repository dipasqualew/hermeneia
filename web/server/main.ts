import { join } from "node:path";
import { createApp } from "./server.ts";
import { Workspace } from "./workspace.ts";

const web = join(import.meta.dirname, "..");
const root = join(web, "..");
const port = Number(process.env.PORT ?? 4518);

const workspace = new Workspace(process.env.HERMENEIA_WORKSPACE ?? join(root, "workspace"));
// Playwright keeps its Lean findings separate from the local user’s cache.
const cache = process.env.HERMENEIA_E2E_CACHE;

createApp(join(web, "dist"), root, workspace, {
  binary: join(root, "target/debug/hermeneia"),
  env: cache
    ? { ...process.env, XDG_CACHE_HOME: cache }
    : process.env,
  // A cold verification of all of Part I can take several minutes.
  timeoutMs: 300_000,
}).listen(port, "127.0.0.1", () => console.log(`Open http://127.0.0.1:${port}`));
