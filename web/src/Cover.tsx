import { Alert, Button, MenuItem, TextField } from "@mui/material";
import { useEffect, useState } from "react";
import type { Example, Settings } from "./api.ts";
import * as client from "./client.ts";
import { Icon } from "./Icon.tsx";
import { Masthead } from "./Masthead.tsx";
import { defaults, toRead } from "./settings.ts";

type Props = {
  path: string;
  examples?: Example[];
  onRead: (settings: Settings, title: string, author?: string) => void;
};

type Found = {
  settings: Settings;
  title: string;
  author?: string;
  /** The readings and texts beside a narration, to choose from. */
  readings: string[];
  texts: string[];
};

async function look(path: string, examples: Example[]): Promise<Found> {
  const files = await client.loadFiles();
  const text = await client.loadText(client.fileUrl(path));
  const example = examples.find(({ settings }) => settings.entry === path);
  const settings = toRead(example?.settings ?? defaults(path, text, files, examples));
  const folder = path.slice(0, path.lastIndexOf("/") + 1);
  const beside = files.filter((file) => file.startsWith(folder) && !file.slice(folder.length).includes("/"));
  const readings: string[] = [];
  if (settings.command === "compile") {
    for (const file of beside.filter((file) => file.endsWith(".hn") && file !== path)) {
      if (/^reading\s/m.test(await client.loadText(client.fileUrl(file)))) readings.push(file);
    }
  }
  const name = path.split("/").at(-1)!.replace(/\.[^.]+$/, "");
  // A narration often starts with its title as a comment.
  const comment = /^#+\s*([^\n]{1,80})/.exec(text)?.[1]?.replace(/[.:].*$/, "");
  return {
    settings,
    title: example?.book?.title ?? comment ?? name,
    author: example?.book?.author,
    readings,
    texts: beside.filter((file) => file.endsWith(".txt")),
  };
}

const short = (path: string) => path.split("/").at(-1)!;

/** What was imported, and the one thing to do next. */
export function Cover({ path, examples, onRead }: Props) {
  const [found, setFound] = useState<Found>();
  const [error, setError] = useState<string>();
  useEffect(() => {
    if (examples) look(path, examples).then(setFound, (cause: Error) => setError(cause.message));
  }, [path, examples]);

  const settings = found?.settings;
  const isProgram = path.endsWith(".hn");
  const change = (part: Partial<Settings>) =>
    setFound((now) => now && { ...now, settings: { ...now.settings, ...part } });

  return (
    <div className="paper">
      <Masthead title={short(path)} />
      <main className="cover">
        {error && <Alert severity="error">{error}</Alert>}
        {found && settings && (
          <>
            <h1>{found.title}</h1>
            {found.author && <p className="author">{found.author}</p>}
            {!isProgram ? (
              <>
                <p>
                  This is a text on its own. To read it with notes, Hermeneia also needs a{" "}
                  <code>.hn</code> file that says how its sentences connect.
                </p>
                <p>
                  Import the two together, or make one in the workbench under{" "}
                  <em>More tools → Prepare a translation</em>.
                </p>
                <Button variant="contained" href="#/workbench">
                  Go to the workbench
                </Button>
              </>
            ) : (
              <>
                {settings.entry !== path && (
                  <p>
                    {short(path)} is one part of {short(settings.entry)}, so they are read together.
                  </p>
                )}
                {settings.command === "compile" && (
                  <div className="choices">
                    <TextField
                      select
                      size="small"
                      label="Original text"
                      value={settings.passage}
                      onChange={(event) => change({ passage: event.target.value })}
                      slotProps={{ select: { displayEmpty: true }, inputLabel: { shrink: true } }}
                    >
                      <MenuItem value="">Use the quoted words</MenuItem>
                      {found.texts.map((file) => (
                        <MenuItem key={file} value={file}>
                          {short(file)}
                        </MenuItem>
                      ))}
                    </TextField>
                    {found.readings.length > 0 && (
                      <TextField
                        select
                        size="small"
                        label="Read it as"
                        value={settings.hermeneutic}
                        onChange={(event) => change({ hermeneutic: event.target.value })}
                      >
                        {[...new Set(["orpheus", settings.hermeneutic, ...found.readings])].map((reading) => (
                          <MenuItem key={reading} value={reading}>
                            {short(reading).replace(/^Readings\.|\.hn$/g, "")}
                          </MenuItem>
                        ))}
                      </TextField>
                    )}
                  </div>
                )}
                <Button
                  variant="contained"
                  size="large"
                  startIcon={<Icon name="book" />}
                  onClick={() => onRead(settings, found.title, found.author)}
                >
                  Compile
                </Button>
                <small>Then the text opens for reading.</small>
              </>
            )}
          </>
        )}
      </main>
    </div>
  );
}
