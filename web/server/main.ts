import { join } from "node:path";
import { createApp } from "./server.ts";

const web = join(import.meta.dirname, "..");
const root = join(web, "..");
const port = Number(process.env.PORT ?? 4518);

createApp(join(web, "dist"), {
  binary: join(root, "target/debug/hermeneia"),
  root,
  // Every run asks Lean afresh rather than reusing a saved finding.
  env: { ...process.env, HERMENEIA_NO_CACHE: "1" },
  timeoutMs: 120_000,
}).listen(port, "127.0.0.1", () => console.log(`Open http://127.0.0.1:${port}`));
