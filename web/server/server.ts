import { readdirSync, readFileSync } from "node:fs";
import { createServer, type IncomingMessage, type Server } from "node:http";
import { basename, extname, join, relative } from "node:path";
import { examples } from "./examples.ts";
import type { RunOptions } from "./run.ts";
import { Refusal, type Workspace } from "./workspace.ts";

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

const maxBody = 10_000_000;

async function readBody(request: IncomingMessage): Promise<Buffer> {
  const chunks: Buffer[] = [];
  let length = 0;
  for await (const chunk of request) {
    length += chunk.length;
    if (length <= maxBody) chunks.push(chunk);
  }
  if (length > maxBody) throw new Refusal("the file is over 10 MB", 413);
  return Buffer.concat(chunks);
}

/** `root` holds the examples, which are only ever read. */
export function createApp(
  pageFolder: string,
  root: string,
  workspace: Workspace,
  options: RunOptions,
): Server {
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

    // Always plain text to save, so that a report never runs as a page of this server.
    const download = (name: string, body: Buffer) => {
      response.writeHead(200, {
        "content-type": "text/plain; charset=utf-8",
        "content-disposition": `attachment; filename*=UTF-8''${encodeURIComponent(basename(name))}`,
      });
      response.end(body);
    };

    try {
      const url = new URL(request.url ?? "/", `http://${host}`);
      const file = url.searchParams.get("path");
      const [, api, kind, id, rest, ...more] = url.pathname.split("/");
      if (api !== "api") {
        const asset = request.method === "GET" && page.get(url.pathname);
        if (!asset) return json(404, { error: "not found" });
        response.writeHead(200, { "content-type": asset.type });
        return response.end(asset.body);
      }
      if (more.length > 0) return json(404, { error: "not found" });
      switch (`${request.method} ${kind}${id ? "/ID" : ""}${rest ? `/${rest}` : ""}`) {
        case "GET examples":
          return json(200, examples);
        case "POST examples/ID": {
          const example = examples.find((candidate) => candidate.id === id);
          if (!example) return json(404, { error: "no such example" });
          workspace.copy(example, root);
          return json(200, {});
        }
        case "POST module":
          return json(200, workspace.importModule(file ?? "", await readBody(request), root, examples));
        case "GET files":
          return json(200, workspace.list());
        case "GET file":
          return download(file ?? "", workspace.read(file));
        case "PUT file":
          workspace.write(file ?? "", await readBody(request), url.searchParams.has("create"));
          return json(200, {});
        case "POST lookup":
          return json(200, await workspace.lookup(await readBody(request), options));
        case "GET runs":
          return json(200, workspace.history());
        case "POST runs":
          return json(200, await workspace.start(await readBody(request), options));
        case "GET runs/ID":
          return json(200, workspace.detail(id!));
        case "GET runs/ID/file":
          return download(file ?? "", workspace.runFile(id!, file));
        default:
          return json(404, { error: "not found" });
      }
    } catch (error) {
      const status = error instanceof Refusal ? error.status : 500;
      return json(status, { error: (error as Error).message });
    }
  });
}
