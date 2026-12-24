import { Alert, Button, IconButton, LinearProgress } from "@mui/material";
import { useState } from "react";
import type { Example } from "./api.ts";
import * as client from "./client.ts";
import { ImportButton, importFiles } from "./Files.tsx";
import { Icon } from "./Icon.tsx";
import { Masthead } from "./Masthead.tsx";
import { chooseEntry } from "./settings.ts";
import * as shelf from "./shelf.ts";

type Props = {
  examples?: Example[];
  error?: string;
  onExample: (example: Example) => Promise<void>;
  onImported: (path: string) => void;
};

export function Library({ examples, error: failure, onExample, onImported }: Props) {
  const [volumes, setVolumes] = useState(shelf.loadShelf);
  const [busy, setBusy] = useState(false);
  const [over, setOver] = useState(false);
  const [error, setError] = useState<string>();

  async function attempt(work: () => Promise<void>) {
    setBusy(true);
    setError(undefined);
    try {
      await work();
    } catch (cause) {
      setError((cause as Error).message);
    } finally {
      setBusy(false);
    }
  }

  const add = (chosen: File[]) =>
    attempt(async () => {
      const { imported, refused } = await importFiles(chosen, await client.loadFiles());
      if (refused.length) throw new Error(refused.join(" · "));
      const texts: Record<string, string> = {};
      for (const path of imported.filter((path) => path.endsWith(".hn")))
        texts[path] = await client.loadText(client.fileUrl(path));
      const path = chooseEntry(texts) ?? imported[0];
      if (path) onImported(path);
    });

  // Once opened, an example is on the shelf above with its bookmark.
  const fresh = (examples ?? []).filter(
    (example) => !volumes.some(({ settings }) => settings.entry === example.settings.entry),
  );
  return (
    <div className="paper">
      <Masthead>
        <Button href="#/workbench">Workbench</Button>
      </Masthead>
      {busy && <LinearProgress aria-label="Opening" />}
      <main className="library">
        <h1>Read an argument closely</h1>
        <p className="lead">
          Open a text and its reading. Where one sentence is said to follow from another, you can
          see whether it does, and why.
        </p>
        <div
          className={over ? "drop over" : "drop"}
          onDragOver={(event) => {
            event.preventDefault();
            setOver(true);
          }}
          onDragLeave={() => setOver(false)}
          onDrop={(event) => {
            event.preventDefault();
            setOver(false);
            if (!busy && event.dataTransfer.files.length) void add([...event.dataTransfer.files]);
          }}
        >
          <p>Drop a <code>.hn</code> file here, with its original text if you have it</p>
          <div>
            <ImportButton onImport={add} disabled={busy} />
            <ImportButton folder onImport={add} disabled={busy} />
          </div>
        </div>
        {(error ?? failure) && <Alert severity="error">{error ?? failure}</Alert>}

        {volumes.length > 0 && (
          <section aria-labelledby="continue">
            <h2 id="continue">Continue reading</h2>
            <ul className="volumes" aria-labelledby="continue">
              {volumes.map(({ settings: { entry }, title, author, progress }) => (
                <li key={entry}>
                  <a href={`#/read/${encodeURIComponent(entry)}`}>
                    <strong>{title}</strong>
                    <span>{author || entry}</span>
                    <small>{progress > 0.98 ? "Read to the end" : `${Math.round(progress * 100)}% read`}</small>
                  </a>
                  <IconButton
                    size="small"
                    aria-label={`Take ${title} off the shelf`}
                    onClick={() => {
                      shelf.remove(entry);
                      setVolumes(shelf.loadShelf());
                    }}
                  >
                    <Icon name="close" />
                  </IconButton>
                </li>
              ))}
            </ul>
          </section>
        )}

        {fresh.length > 0 && <section aria-labelledby="examples">
          <h2 id="examples">Texts to begin with</h2>
          <ul className="volumes" aria-labelledby="examples">
            {fresh.map((example) => (
              <li key={example.id}>
                <button disabled={busy} onClick={() => attempt(() => onExample(example))}>
                  <strong>{example.book?.title ?? example.title}</strong>
                  <span>{example.book?.author}</span>
                  <small>{example.book?.about}</small>
                </button>
              </li>
            ))}
          </ul>
        </section>}
      </main>
    </div>
  );
}
