import {
  Accordion,
  AccordionDetails,
  AccordionSummary,
  Alert,
  Button,
  Container,
  CssBaseline,
  LinearProgress,
  List,
  ListItemButton,
  MenuItem,
  Paper,
  Stack,
  TextField,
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
import { Files } from "./Files.tsx";
import { Help } from "./Help.tsx";
import { carry, Passages, type Shown } from "./Passages.tsx";
import { startOf } from "./PassageView.tsx";
import { Readings } from "./Readings.tsx";
import { RunView } from "./RunView.tsx";
import { SettingsForm } from "./SettingsForm.tsx";
import { Translation } from "./Translation.tsx";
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

export function App() {
  const [examples, setExamples] = useState<Example[]>([]);
  const [exampleId, setExampleId] = useState("");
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
  }

  useEffect(() => {
    void attempt(async () => {
      const loaded = await client.loadExamples();
      setExamples(loaded);
      setExampleId(loaded[0]?.id ?? "");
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
    await client.saveFile(path, text);
    // Whatever was typed while saving is still unsaved.
    setOpened((now) => (now?.path === path && !now.readOnly ? { ...now, saved: text } : now));
    await refresh();
  }

  /** Opens a file, after saving the one being edited. */
  async function open(path: string, line?: number, runId?: string) {
    await save();
    const url = runId ? client.runFileUrl(runId, `inputs/${path}`) : client.fileUrl(path);
    const text = await client.loadText(url);
    const readOnly = runId !== undefined || isOriginal(path);
    setOpened({ opening: Date.now(), path, text, saved: text, url, readOnly, line });
  }

  async function copyExample() {
    const example = examples.find(({ id }) => id === exampleId);
    if (!example) return;
    await client.copyExample(example.id);
    setSettings(example.settings);
    await refresh();
    await open(example.settings.entry);
  }

  /** Takes over what the command used, and leaves the other settings alone. */
  function reuse(used: Settings) {
    const keys: (keyof Settings)[] = ["command", "entry", ...applicable[used.command]];
    setSettings({ ...settings, ...Object.fromEntries(keys.map((key) => [key, used[key]])) });
  }

  async function start() {
    setRunning(true);
    setRun(undefined);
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
    setShownId(undefined);
    const before = readings.find(({ id }) => id === shownId);
    try {
      await save();
      const disabledRules = settings.disabledRules.filter(Boolean);
      const reading = await client.readPassage({ ...settings, disabledRules });
      const added = { id: reading.runs[0]!.id, reading, trail: [startOf(reading.review)] };
      const next = before ? carry(before, added) : added;
      setReadings([...readings, next]);
      setShownId(next.id);
    } catch (cause) {
      setShownId(shownId);
      if (!before) throw cause;
      throw new Error(`${(cause as Error).message}. The passage below still shows an earlier reading.`);
    } finally {
      setRunning(false);
    }
    await refresh();
  }

  /** Keeps the reports of two readings, the earlier one first, and opens the reader's comparison. */
  async function compare(ids: string[]) {
    const pair = readings.filter(({ id }) => ids.includes(id));
    const paths: string[] = [];
    for (const { id } of pair) paths.push(await client.keepReport(id, "report.json"));
    const next: Settings = { ...settings, command: "view", entry: paths[0]!, others: paths.slice(1) };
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
  const openFile = (path: string, line?: number) => attempt(() => open(path, line));
  const panels = {
    "Choose a reading": (
      <Readings
        files={files}
        settings={settings}
        onChange={setSettings}
        step={step}
        onOpen={openFile}
      />
    ),
    "Look up a sense": <Vocabulary files={files} step={step} onOpen={openFile} />,
    "Prepare a translation": (
      <Translation
        files={files}
        settings={settings}
        onChange={setSettings}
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
    attempt(() => open(path, line, changedIn(from).includes(path) ? from.id : undefined));

  return (
    <Container maxWidth="md" sx={{ py: 4 }}>
      <CssBaseline />
      <Stack spacing={3}>
        <Typography variant="h4" component="h1">
          Hermeneia
        </Typography>
        <Stack direction="row" spacing={2}>
          <TextField
            select
            fullWidth
            label="Example"
            value={exampleId}
            onChange={(event) => setExampleId(event.target.value)}
          >
            {examples.map(({ id, title }) => (
              <MenuItem key={id} value={id}>
                {title}
              </MenuItem>
            ))}
          </TextField>
          <Button variant="outlined" disabled={!exampleId} onClick={() => attempt(copyExample)}>
            Open a copy
          </Button>
        </Stack>

        <Files
          files={files}
          selected={opened?.readOnly ? undefined : opened?.path}
          onOpen={(path) => attempt(() => open(path))}
          onAdded={(message) => {
            void attempt(refresh);
            setNotice(message);
          }}
          onError={fail}
        />
        {opened && (
          <Editor
            key={opened.opening}
            file={opened}
            onChange={(text) => setOpened({ ...opened, text })}
            onSave={() => attempt(save)}
          />
        )}

        <div>
          {Object.entries(panels).map(([title, panel]) => (
            <Accordion key={title} variant="outlined" disableGutters>
              <AccordionSummary>{title}</AccordionSummary>
              <AccordionDetails>{panel}</AccordionDetails>
            </Accordion>
          ))}
        </div>

        <SettingsForm settings={settings} files={files} onChange={setSettings} />
        <Stack direction="row" spacing={2}>
          <Button
            fullWidth
            variant="contained"
            disabled={!settings.entry || running}
            onClick={() => attempt(start)}
          >
            {running ? "Running…" : "Run"}
          </Button>
          <Button
            fullWidth
            variant="outlined"
            disabled={!settings.entry || running || readsReports(settings.command)}
            onClick={() => attempt(read)}
          >
            Read the passage
          </Button>
        </Stack>
        {running && <LinearProgress aria-label="Running" />}
        {notice && <Alert severity="info" role="status" aria-label="Workspace notice">{notice}</Alert>}
        {error && <Alert severity="error">{error}</Alert>}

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
        {run && (
          <RunView
            key={run.id}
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
        )}
        {runs.length > 0 && (
          <section>
            <Typography variant="h6" component="h2">
              Runs
            </Typography>
            <Paper variant="outlined" sx={{ maxHeight: 240, overflow: "auto" }}>
              <List dense disablePadding aria-label="Runs">
                {runs.map(({ id, args, state, changed }) => (
                  <ListItemButton
                    key={id}
                    selected={id === run?.id}
                    onClick={() => attempt(async () => setRun(await client.loadRun(id)))}
                  >
                    {id} · {state}
                    {changed.length > 0 && " · older inputs"} · {args.slice(0, 2).join(" ")}
                  </ListItemButton>
                ))}
              </List>
            </Paper>
          </section>
        )}
      </Stack>
    </Container>
  );
}
