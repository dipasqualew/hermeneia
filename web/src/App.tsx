import {
  Accordion,
  AccordionDetails,
  AccordionSummary,
  Alert,
  Button,
  CssBaseline,
  LinearProgress,
  List,
  ListItemButton,
  Typography,
} from "@mui/material";
import { useEffect, useState } from "react";
import {
  applicable,
  isOriginal,
  readsReports,
  type Example,
  type RunDetail,
  type RunSummary,
  type Settings,
} from "./api.ts";
import * as client from "./client.ts";
import { Editor, type Opened } from "./Editor.tsx";
import { Icon } from "./Icon.tsx";
import { availableName, Files, ImportButton, importFiles } from "./Files.tsx";
import { Help } from "./Help.tsx";
import { carry, Passages, type Shown } from "./Passages.tsx";
import { startOf } from "./PassageView.tsx";
import { Readings } from "./Readings.tsx";
import { RunView } from "./RunView.tsx";
import { SettingsForm } from "./SettingsForm.tsx";
import { Translation } from "./Translation.tsx";
import "./app.css";
import { Vocabulary } from "./Vocabulary.tsx";

const blank: Settings = {
  command: "compile",
  entry: "",
  others: [],
  hermeneutic: "orpheus",
  disabledRules: [],
  library: "",
  passage: "",
  editions: [],
};

function defaults(entry: string, text: string, files: string[], examples: Example[]): Settings {
  const first =
    text
      .split("\n")
      .find((line) => !/^\s*(#|$)/.test(line))
      ?.trim() ?? "";
  const command = entry.endsWith(".json")
    ? "view"
    : /^typed\s+module\b/.test(first)
      ? "verify"
      : /^module\b/.test(first)
        ? "check"
        : "compile";
  // A typed declaration file relies on its enclosing entry for rules and proofs.
  if (command === "verify" && !/^hermeneutic\s/m.test(text)) {
    const folder = entry.slice(0, entry.lastIndexOf("/") + 1);
    const project = examples.find(
      ({ settings }) =>
        settings.command === "verify" &&
        folder.endsWith(settings.entry.slice(0, settings.entry.lastIndexOf("/") + 1)),
    );
    if (project) {
      const main = folder + project.settings.entry.split("/").at(-1);
      if (files.includes(main)) return { ...project.settings, entry: main };
    }
  }
  const library =
    command !== "compile" && files.some((path) => path.startsWith("library/")) ? "library" : "";
  const passage = entry.endsWith(".hn") ? entry.replace(/[^/]+$/, "passage.txt") : entry;
  return { ...blank, entry, command, library, passage: files.includes(passage) ? passage : "" };
}

export function App() {
  const [examples, setExamples] = useState<Example[]>([]);
  const [panel, setPanel] = useState("");
  const [loading, setLoading] = useState(false);
  const [automatic, setAutomatic] = useState(true);
  const [files, setFiles] = useState<string[]>([]);
  const [opened, setOpened] = useState<Opened>();
  const [settings, setSettings] = useState(blank);
  const [runs, setRuns] = useState<RunSummary[]>([]);
  const [run, setRun] = useState<RunDetail>();
  const [readings, setReadings] = useState<Shown[]>([]);
  const [shownId, setShownId] = useState<string>();
  const [running, setRunning] = useState(false);
  const [notice, setNotice] = useState<string>();
  const [error, setError] = useState<string>();
  const busy = loading || running;
  const draftPath = availableName("Untitled.hn", files);
  const editor = opened ?? {
    opening: 0,
    draft: true,
    path: draftPath,
    url: client.fileUrl(draftPath),
    text: "",
    saved: "",
    readOnly: false,
  };
  const unsaved = opened !== undefined && opened.text !== opened.saved;

  const fail = (cause: unknown) => setError((cause as Error).message);
  /** Runs a step from a button, and shows why it failed. */
  const attempt = (step: () => Promise<void>) => {
    setError(undefined);
    setNotice(undefined);
    return step().catch(fail);
  };

  /** Loads what depends on the workspace, including which results are now older. */
  async function refresh() {
    const [files, runs] = await Promise.all([client.loadFiles(), client.loadRuns()]);
    setFiles(files);
    setRuns(runs);
    setRun((shown) => {
      const summary = runs.find(({ id }) => id === shown?.id);
      return shown && summary ? { ...shown, changed: summary.changed } : shown;
    });
    return files;
  }

  useEffect(() => {
    void attempt(async () => {
      const loaded = await client.loadExamples();
      setExamples(loaded);
      await refresh();
    });
  }, []);

  useEffect(() => {
    if (!unsaved) return;
    const warn = (event: BeforeUnloadEvent) => event.preventDefault();
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [unsaved]);

  async function save() {
    if (!opened || !unsaved) return;
    const { path, text } = opened;
    if (opened.draft) await client.createFile(path, text);
    else await client.saveFile(path, text);
    // Whatever was typed while saving is still unsaved.
    setOpened((now) =>
      now?.path === path && !now.readOnly ? { ...now, draft: false, saved: text } : now,
    );
    await refresh();
  }

  async function open(path: string, line?: number, runId?: string) {
    const url = runId ? client.runFileUrl(runId, `inputs/${path}`) : client.fileUrl(path);
    const text = await client.loadText(url);
    const readOnly = runId !== undefined || isOriginal(path);
    setOpened({ opening: Date.now(), path, text, saved: text, url, readOnly, line });
    return text;
  }

  // Save once before changing the file or adding files to the workspace.
  const switchFile = (work: () => Promise<void>) =>
    attempt(async () => {
      setLoading(true);
      try {
        await save();
        await work();
        if (panel !== "settings") setPanel("");
      } finally {
        setLoading(false);
      }
    });

  async function select(path: string, options?: Settings) {
    setPanel("");
    const paths = await refresh();
    const text = await open(path);
    setAutomatic(!options);
    setSettings(options ?? defaults(path, text, paths, examples));
    setRun(undefined);
    setShownId(undefined);
  }

  const copyExample = (example: Example) =>
    switchFile(async () => {
      await client.copyExample(example.id);
      await select(example.settings.entry, example.settings);
    });

  const add = (chosen: File[]) =>
    switchFile(async () => {
      const { imported, refused } = await importFiles(chosen, await client.loadFiles());
      const path =
        imported.find((path) => /(^|\/)program\.hn$/.test(path)) ??
        imported.find((path) => path.endsWith(".hn")) ??
        imported[0];
      if (path) await select(path);
      if (imported.length > 1)
        setNotice(`Opened ${path}. Find all ${imported.length} files under Files.`);
      if (refused.length) setError(refused.join(" · "));
    });

  function configure(next: Settings) {
    setAutomatic(false);
    if (next.entry && next.entry !== opened?.path && next.entry !== settings.entry) {
      void switchFile(async () => {
        await open(next.entry);
        setSettings(next);
        setRun(undefined);
      });
    } else {
      setSettings(next);
    }
  }

  /** Takes over what the command used, and leaves the other settings alone. */
  function reuse(used: Settings) {
    const keys: (keyof Settings)[] = ["command", "entry", ...applicable[used.command]];
    configure({ ...settings, ...Object.fromEntries(keys.map((key) => [key, used[key]])) });
  }

  async function start() {
    setRunning(true);
    setRun(undefined);
    setShownId(undefined);
    setPanel("");
    try {
      await save();
      const disabledRules = settings.disabledRules.filter(Boolean);
      setRun(await client.startRun({ ...settings, disabledRules }));
    } finally {
      setRunning(false);
    }
    await refresh();
  }

  async function read() {
    setRunning(true);
    setRun(undefined);
    setShownId(undefined);
    setPanel("");
    const before = readings.find(({ id }) => id === shownId);
    try {
      await save();
      const disabledRules = settings.disabledRules.filter(Boolean);
      const reading = await client.readPassage({ ...settings, disabledRules });
      const added = {
        id: reading.runs.map((run) => run.id).join("/"),
        reading,
        trail: [startOf(reading.review)],
      };
      const next = before ? carry(before, added) : added;
      setReadings([...readings.filter(({ id }) => id !== next.id), next]);
      setRun(reading.runs[0]);
      setShownId(next.id);
    } catch (cause) {
      setShownId(shownId);
      if (!before) throw cause;
      throw new Error(
        `${(cause as Error).message}. The passage below still shows an earlier reading.`,
      );
    } finally {
      setRunning(false);
    }
    await refresh();
  }

  /** Keeps the reports of two readings, the earlier one first, and opens the reader's comparison. */
  async function compare(ids: string[]) {
    const pair = readings.filter(({ id }) => ids.includes(id));
    const paths: string[] = [];
    for (const { reading } of pair)
      paths.push(await client.keepReport(reading.runs[0]!.id, "report.json"));
    const next: Settings = {
      ...settings,
      command: "view",
      entry: paths[0]!,
      others: paths.slice(1),
    };
    setSettings(next);
    setRun(await client.startRun(next));
    await refresh();
  }

  /** For the panels, which read the workspace: first saves the file being edited. */
  const step = (work: () => Promise<void>) =>
    attempt(async () => {
      await save();
      await work();
    });
  const openFile = (path: string, line?: number) =>
    switchFile(async () => {
      await open(path, line);
    });
  const panels = {
    "Choose a reading": (
      <Readings
        files={files}
        settings={settings}
        onChange={configure}
        step={step}
        onOpen={openFile}
      />
    ),
    "Look up a sense": <Vocabulary files={files} step={step} onOpen={openFile} />,
    "Prepare a translation": (
      <Translation
        files={files}
        settings={settings}
        onChange={configure}
        step={step}
        onOpen={openFile}
        onAdded={async (message) => {
          await refresh();
          setNotice(message);
        }}
      />
    ),
    "Help and version": <Help step={step} />,
  };

  // A run lists its changed inputs anew each time that the workspace is loaded.
  const changedIn = ({ id, changed }: RunDetail) =>
    runs.find((summary) => summary.id === id)?.changed ?? changed;
  /** Opens a line as the run read it, since it is only right in that text. */
  const openInput = (from: RunDetail, path: string, line?: number) =>
    switchFile(async () => {
      const changed = changedIn(from).includes(path) || (unsaved && opened.path === path);
      await open(path, line, changed ? from.id : undefined);
    });

  const toggle = (name: string) => ({
    "aria-expanded": panel === name,
    disabled: busy,
    onClick: () => setPanel(panel === name ? "" : name),
  });
  const canRun =
    !busy && !!settings.entry && (settings.entry !== editor.path || !!editor.text.trim());
  const keys: (keyof Settings)[] = ["command", "entry", ...applicable[settings.command]];
  const changed =
    run &&
    (unsaved ||
      keys.some((key) => JSON.stringify(settings[key]) !== JSON.stringify(run.settings[key])));

  const canRead =
    settings.command === "check" ||
    (!readsReports(settings.command) && (settings.command !== "compile" || settings.passage));

  return (
    <>
      <CssBaseline />
      <header className="top">
        <div className="shell">
          <h1>
            <Icon name="book" />
            Hermeneia
          </h1>
          <nav>
            <Button {...toggle("files")} startIcon={<Icon name="files" />}>
              Files
            </Button>
            <Button {...toggle("examples")} startIcon={<Icon name="book" />}>
              Examples
            </Button>
            <Button {...toggle("history")} startIcon={<Icon name="history" />}>
              History
            </Button>
          </nav>
        </div>
      </header>
      <main className="shell">
        {panel && panel !== "settings" && (
          <div className="drawer">
            {panel === "files" && (
              <Files
                files={files}
                selected={opened?.path}
                onImport={add}
                onOpen={(path) => switchFile(() => select(path))}
                onCreate={(path) =>
                  switchFile(async () => {
                    await client.createFile(path, "");
                    await select(path);
                  })
                }
              />
            )}
            {panel === "examples" && (
              <List dense disablePadding aria-label="Examples">
                {examples.map((example) => (
                  <ListItemButton key={example.id} onClick={() => copyExample(example)}>
                    {example.title}
                  </ListItemButton>
                ))}
              </List>
            )}
            {panel === "history" && (
              <List dense disablePadding aria-label="Runs">
                {runs.length === 0 && <li>No runs yet.</li>}
                {runs.map(({ id, args, state, changed }) => (
                  <ListItemButton
                    key={id}
                    selected={id === run?.id}
                    onClick={() =>
                      attempt(async () => {
                        setRun(await client.loadRun(id));
                        setPanel("");
                      })
                    }
                  >
                    {args.slice(0, 2).join(" ")} · {state}
                    {changed.length > 0 && " · older inputs"} · {id}
                  </ListItemButton>
                ))}
              </List>
            )}
          </div>
        )}
        <div className="toolbar">
          <ImportButton onImport={add} disabled={busy} />
          <Button
            {...toggle("settings")}
            aria-label="Run settings"
            startIcon={<Icon name="settings" />}
            endIcon={<Icon name="down" />}
          >
            {settings.command}
            {settings.command === "compile" && settings.hermeneutic && (
              <span className="reading-name"> · {settings.hermeneutic.split("/").at(-1)}</span>
            )}
          </Button>
          <Button
            variant="contained"
            startIcon={<Icon name="play" />}
            disabled={!canRun}
            onClick={() => attempt(start)}
          >
            {running ? "Running…" : "Run"}
          </Button>
        </div>
        {panel === "settings" && (
          <div className="drawer settings">
            <SettingsForm settings={settings} files={files} onChange={configure} />
          </div>
        )}
        {notice && (
          <Alert severity="info" role="status" aria-label="Workspace notice">
            {notice}
          </Alert>
        )}
        {error && <Alert severity="error">{error}</Alert>}
        {settings.entry && (settings.entry !== editor.path || editor.readOnly) && (
          <Alert severity="info" role="status">
            {automatic && !editor.readOnly
              ? `Run checks this module with ${settings.entry.split("/").at(-1)} and its imports.`
              : `Run uses the workspace file ${settings.entry}.`}
          </Alert>
        )}
        {settings.command === "compile" && settings.entry && !settings.entry.endsWith(".hn") && (
          <Alert severity="info" role="status">
            Run expects a Hermeneia program. For prose, open More tools and choose Prepare a
            translation.
          </Alert>
        )}
        <div className="workbench">
          <div
            className="editor-wrap"
            onDragOver={(event) => event.preventDefault()}
            onDrop={(event) => {
              event.preventDefault();
              if (!busy && event.dataTransfer.files.length) void add([...event.dataTransfer.files]);
            }}
          >
            <Editor
              key={editor.opening}
              file={editor}
              loading={loading}
              onChange={(text) => {
                setOpened({ ...editor, text });
                if (!opened && !automatic && !settings.entry) {
                  setSettings({ ...settings, entry: editor.path });
                } else if (automatic && (!settings.entry || editor.path === settings.entry)) {
                  setSettings(defaults(editor.path, text, files, examples));
                }
              }}
              onSave={() => attempt(save)}
            />
          </div>
          <section className="pane results" aria-label="Results" aria-live="polite">
            <div className="pane-head">
              <Icon name="results" />
              <Typography variant="subtitle2" component="h2">
                Results
              </Typography>
              {changed ? (
                <small>Earlier result</small>
              ) : (
                run?.cached && <small>Cached result</small>
              )}
            </div>
            {running && <LinearProgress aria-label="Running" />}
            <div className="result-body" key={run?.id}>
              {run ? (
                <RunView
                  key={run.id}
                  file={editor.path}
                  run={run}
                  onKeep={(output) =>
                    attempt(async () => {
                      const path = await client.keepReport(run.id, output);
                      await refresh();
                      setNotice(`Kept ${path}. Choose it under view or compare.`);
                    })
                  }
                  onOpen={(path, line) => openInput(run, path, line)}
                  onReuse={() => reuse(run.settings)}
                />
              ) : (
                <div className="empty">
                  <svg
                    viewBox="0 0 104 84"
                    width="104"
                    aria-hidden="true"
                    fill="none"
                    strokeWidth="2"
                    strokeLinejoin="round"
                    strokeLinecap="round"
                  >
                    <circle cx="52" cy="42" r="41" fill="#f0f6f3" />
                    <rect
                      x="28"
                      y="15"
                      width="39"
                      height="51"
                      rx="5"
                      transform="rotate(-12 48 40)"
                      fill="#d4e8df"
                      stroke="#75a896"
                    />
                    <rect
                      x="36"
                      y="14"
                      width="39"
                      height="51"
                      rx="5"
                      fill="white"
                      stroke="#367663"
                    />
                    <path d="M45 26h20M45 34h20M45 42h11" stroke="#75a896" />
                    <circle cx="72" cy="58" r="14" fill="#16705d" />
                    <path d="m67 58 4 4 7-8" stroke="white" />
                  </svg>
                  <h3>{running ? "Running…" : "No results yet"}</h3>
                  <p>
                    {running ? settings.entry : "Press Run to see how Hermeneia reads your file."}
                  </p>
                  {running && settings.command === "verify" && (
                    <p>
                      The first Lean check can take a few minutes. Later runs reuse unchanged
                      proofs.
                    </p>
                  )}
                  {!running && !opened && examples[0] && (
                    <Button onClick={() => copyExample(examples[0]!)}>Try an example →</Button>
                  )}
                </div>
              )}
            </div>
          </section>
        </div>
        <div className="extras">
          <details>
            <summary role="button">More tools</summary>
            {Object.entries(panels).map(([title, panel]) => (
              <Accordion key={title} variant="outlined" disableGutters>
                <AccordionSummary expandIcon={<Icon name="down" />}>{title}</AccordionSummary>
                <AccordionDetails>{panel}</AccordionDetails>
              </Accordion>
            ))}
          </details>
          {canRead && settings.entry && (
            <Button disabled={!canRun} onClick={() => attempt(read)}>
              Read the passage
            </Button>
          )}
        </div>
        {shownId && (
          <Passages
            readings={readings}
            shownId={shownId}
            onChange={(next) => {
              setReadings(readings.map((old) => (old.id === next.id ? next : old)));
              setShownId(next.id);
            }}
            changedIn={changedIn}
            onRun={setRun}
            onCompare={(ids) => attempt(() => compare(ids))}
            onOpen={openInput}
          />
        )}
      </main>
    </>
  );
}
