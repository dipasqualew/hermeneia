import {
  Alert,
  Button,
  Container,
  CssBaseline,
  LinearProgress,
  MenuItem,
  Paper,
  Stack,
  TextField,
  Typography,
} from "@mui/material";
import { useEffect, useState } from "react";
import type { Example, RunResult } from "./api.ts";

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(path, init);
  if (!response.ok) throw new Error(`the server answered ${response.status}`);
  return response.json();
}

const exitMeanings: Record<number, string> = {
  0: "the run completed",
  1: "faults found in the input",
  2: "usage error or unreadable file",
  3: "backend error, Lean could not run or failed",
  70: "internal compiler error",
};

export function App() {
  const [examples, setExamples] = useState<Example[]>([]);
  const [id, setId] = useState("");
  const [running, setRunning] = useState(false);
  const [result, setResult] = useState<RunResult>();
  const [error, setError] = useState<string>();
  const example = examples.find((candidate) => candidate.id === id);

  useEffect(() => {
    request<Example[]>("/api/examples").then(
      (loaded) => {
        setExamples(loaded);
        setId(loaded[0]?.id ?? "");
      },
      (cause: Error) => setError(cause.message),
    );
  }, []);

  function clear() {
    setResult(undefined);
    setError(undefined);
  }

  async function run() {
    clear();
    setRunning(true);
    try {
      setResult(await request<RunResult>(`/api/run/${id}`, { method: "POST" }));
    } catch (cause) {
      setError((cause as Error).message);
    } finally {
      setRunning(false);
    }
  }

  return (
    <Container maxWidth="md" sx={{ py: 4 }}>
      <CssBaseline />
      <Stack spacing={3}>
        <Typography variant="h4" component="h1">
          Hermeneia
        </Typography>
        <TextField
          select
          label="Example"
          value={id}
          disabled={running}
          onChange={(event) => {
            setId(event.target.value);
            clear();
          }}
        >
          {examples.map(({ id, title }) => (
            <MenuItem key={id} value={id}>
              {title}
            </MenuItem>
          ))}
        </TextField>
        {example && <Output label="Command" text={["hermeneia", ...example.args].join(" ")} />}
        <Button variant="contained" disabled={!example || running} onClick={run}>
          {running ? "Running…" : "Run"}
        </Button>
        {running && <LinearProgress aria-label="Running" />}
        {error && <Alert severity="error">Could not reach Hermeneia: {error}</Alert>}
        {result && <Result result={result} />}
      </Stack>
    </Container>
  );
}

function Result({ result }: { result: RunResult }) {
  if (result.kind === "not_started") {
    return <Alert severity="error">Hermeneia did not start: {result.message}</Alert>;
  }
  return (
    <>
      {result.kind === "finished" ? (
        <Alert severity={result.exitCode === 0 ? "success" : "error"}>
          Exit code {result.exitCode}: {exitMeanings[result.exitCode] ?? "unknown"}
        </Alert>
      ) : (
        <Alert severity="error">Hermeneia did not finish: {result.message}</Alert>
      )}
      <Output label="stderr" text={result.stderr} />
      <Output label="stdout" text={result.stdout} />
    </>
  );
}

function Output({ label, text }: { label: string; text: string }) {
  return (
    <section aria-label={label}>
      <Typography variant="overline">{label}</Typography>
      <Paper
        variant="outlined"
        component="pre"
        sx={{ m: 0, p: 2, maxHeight: 480, overflow: "auto", fontSize: 13 }}
      >
        {text || "(empty)"}
      </Paper>
    </section>
  );
}
