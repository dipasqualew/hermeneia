import { join } from "node:path";
import { createApp } from "./server.ts";
import { Workspace } from "./workspace.ts";

const web = join(import.meta.dirname, "..");
const root = join(web, "..");
const port = Number(process.env.PORT ?? 4518);

const workspace = new Workspace(process.env.HERMENEIA_WORKSPACE ?? join(root, "workspace"));

createApp(join(web, "dist"), root, workspace, {
  binary: join(root, "target/debug/hermeneia"),
  // Every run asks Lean afresh rather than reusing a saved finding.
  env: { ...process.env, HERMENEIA_NO_CACHE: "1" },
  timeoutMs: 120_000,
}).listen(port, "127.0.0.1", () => console.log(`Open http://127.0.0.1:${port}`));
