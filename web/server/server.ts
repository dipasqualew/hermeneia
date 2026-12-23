import { readdirSync, readFileSync } from "node:fs";
import { createServer, type Server } from "node:http";
import { extname, join, relative } from "node:path";
import { examples, run, type RunOptions } from "./run.ts";

const types: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
};

/** The built page, read once, so that no request ever names a path on disk. */
function readPage(folder: string) {
  const files = readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name));
  const page = new Map(
    files.map((file) => [
      `/${relative(folder, file)}`,
      { type: types[extname(file)] ?? "application/octet-stream", body: readFileSync(file) },
    ]),
  );
  const index = page.get("/index.html");
  if (index) page.set("/", index);
  return page;
}

export function createApp(pageFolder: string, options: RunOptions): Server {
  const page = readPage(pageFolder);

  return createServer(async (request, response) => {
    const json = (status: number, body: unknown) => {
      response.writeHead(status, { "content-type": "application/json" });
      response.end(JSON.stringify(body));
    };
    response.setHeader("x-content-type-options", "nosniff");
    response.setHeader(
      "content-security-policy",
      "default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'",
    );

    // A foreign host name means DNS rebinding, a foreign origin means another site.
    const { host, origin } = request.headers;
    const port = request.socket.localPort;
    if (host !== `127.0.0.1:${port}` && host !== `localhost:${port}`) {
      return json(403, { error: "unexpected host" });
    }
    // Browsers always send an origin with a POST.
    if (origin !== `http://${host}` && (origin !== undefined || request.method !== "GET")) {
      return json(403, { error: "unexpected origin" });
    }

    const path = request.url ?? "/";
    if (request.method === "GET") {
      if (path === "/api/examples") return json(200, examples);
      const file = page.get(path);
      if (file) {
        response.writeHead(200, { "content-type": file.type });
        return response.end(file.body);
      }
    }
    if (request.method === "POST") {
      const example = examples.find(({ id }) => path === `/api/run/${id}`);
      if (example) return json(200, await run(example.args, options));
    }
    return json(404, { error: "not found" });
  });
}
