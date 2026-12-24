import { CssBaseline } from "@mui/material";
import { useEffect, useState } from "react";
import type { Example, Settings } from "./api.ts";
import * as client from "./client.ts";
import { Cover } from "./Cover.tsx";
import { Library } from "./Library.tsx";
import { Reader } from "./Reader.tsx";
import { blank, toRead } from "./settings.ts";
import * as shelf from "./shelf.ts";
import { Workbench, type Request } from "./Workbench.tsx";
import "./app.css";
import "./reader.css";

/** `#/`, `#/open/FILE`, `#/read/FILE` or `#/workbench`, so that Back and reload work. */
function useRoute(): [page: string, path: string] {
  const [hash, setHash] = useState(location.hash);
  useEffect(() => {
    const change = () => setHash(location.hash);
    window.addEventListener("hashchange", change);
    return () => window.removeEventListener("hashchange", change);
  }, []);
  const [, page = "", path = ""] = /^#\/([a-z]*)\/?(.*)$/.exec(hash) ?? [];
  try {
    return [page, decodeURIComponent(path)];
  } catch {
    return ["", ""];
  }
}

const go = (page: string, path = "") => {
  location.hash = `#/${page}${path && `/${encodeURIComponent(path)}`}`;
};

export function App() {
  const [page, path] = useRoute();
  const [examples, setExamples] = useState<Example[]>();
  const [error, setError] = useState<string>();
  const [request, setRequest] = useState<Request>();
  // The workbench stays, hidden, so that leaving it loses no edit.
  const [visited, setVisited] = useState(false);
  const working = page === "workbench";
  useEffect(() => {
    if (working) setVisited(true);
  }, [working]);
  useEffect(() => {
    client.loadExamples().then(setExamples, (cause: Error) => setError(cause.message));
  }, []);

  /** Puts a text on the shelf, keeping the bookmark of an earlier reading, and opens it. */
  function read(settings: Settings, title?: string, author?: string) {
    const known = shelf.find(settings.entry);
    const book = examples?.find((example) => example.settings.entry === settings.entry)?.book;
    shelf.put({
      paragraph: 0,
      progress: 0,
      ...known,
      settings: toRead(settings),
      title: title ?? known?.title ?? book?.title ?? settings.entry.split("/").at(-1)!,
      author: author ?? known?.author ?? book?.author ?? "",
    });
    go("read", settings.entry);
  }

  async function openExample(example: Example) {
    await client.copyExample(example.id);
    read(example.settings, example.book?.title ?? example.title, example.book?.author);
  }

  return (
    <>
      <CssBaseline />
      {(working || visited) && (
        <div hidden={!working}>
          <Workbench request={request} onRead={read} />
        </div>
      )}
      {page === "read" && path ? (
        <Reader
          key={path}
          entry={path}
          settings={shelf.find(path)?.settings ?? { ...blank, entry: "" }}
          onUnknown={() => go("open", path)}
          onOpen={(settings, path, line) => {
            setRequest({ settings, path, line });
            go("workbench");
          }}
        />
      ) : page === "open" && path ? (
        <Cover key={path} path={path} examples={examples} onRead={read} />
      ) : (
        !working && (
          <Library
            examples={examples}
            error={error}
            onExample={openExample}
            onImported={(path) => go("open", path)}
          />
        )
      )}
    </>
  );
}
