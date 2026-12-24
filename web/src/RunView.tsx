import { Alert, Button, Link, List, ListItem, Stack, Typography } from "@mui/material";
import { useEffect, useState, type ReactNode } from "react";
import type { RunDetail, RunResult } from "./api.ts";
import { loadText, runFileUrl } from "./client.ts";
import { Output } from "./Output.tsx";

const exitMeanings: Record<number, string> = {
  0: "the run completed",
  1: "faults found in the input",
  2: "usage error or unreadable file",
  3: "backend error, Lean could not run or failed",
  70: "internal compiler error",
};

/** The input that a diagnostic is about. It gives a path, a file name or a module's name. */
export function findInput(label: string, { inputs, settings }: RunDetail): string {
  const paths = Object.keys(inputs);
  const named = (path: string) => [label, `${label}.hn`].includes(path.split("/").at(-1)!);
  // An entry can have another name than its file.
  return paths.find((path) => path === label) ?? paths.find(named) ?? settings.entry;
}

/** The file of a module, if the run read it. A built-in module has none. */
export function findModule(name: string, run: RunDetail): string | undefined {
  const { inputs, settings } = run;
  if (!name) return settings.entry;
  const file = Object.keys(inputs).find((path) => path.split("/").at(-1) === `${name}.hn`);
  if (file || settings.command === "compile") return file;
  return settings.entry;
}

type Finished = Extract<RunResult, { kind: "finished" }>;

/** Reads the report without mixing what each kind of check says. */
export function summarise(command: string, { exitCode, stdout }: Finished): [string, string][] {
  // These print a summary, a difference or nothing.
  if (["replay", "compare", "view"].includes(command)) return [];
  let report;
  try {
    report = JSON.parse(stdout);
  } catch {
    return [];
  }
  const status = String(report?.status);
  if (status === "backend_error" || status === "internal_error") return [["Report", status]];
  const sources = command.startsWith("check-");
  if (/^(syntax|declaration|read)_error$/.test(status) || (exitCode === 1 && !sources)) {
    return [["Well-formedness", status]];
  }
  if (sources) return [["Source fidelity", status]];
  if (command === "resolve") return [["Well-formedness", status]];

  const counts = new Map<string, number>();
  const judged: { outcome?: string; kind?: string }[] =
    report.moves ?? report.claims ?? report.relationships ?? [];
  for (const { outcome, kind } of judged) {
    const name = outcome ?? kind ?? "unknown";
    counts.set(name, (counts.get(name) ?? 0) + 1);
  }
  const outcomes = [...counts].map(([name, count]) => `${count} ${name}`).join(", ");
  return [
    ["Well-formedness", "no fault reported"],
    ["Logical outcomes", outcomes || "none"],
  ];
}

type Props = {
  run: RunDetail;
  onOpen: (path: string, line?: number) => void;
  onReuse: () => void;
  /** Copies a JSON report into the workspace. */
  onKeep: (output: string) => void;
};

export function RunView({ run, onOpen, onReuse, onKeep }: Props) {
  const { id, settings, args, inputs, outputs, changed, result } = run;
  const [page, setPage] = useState<string | undefined>(outputs.find((path) => path === "page.html"));
  return (
    <Stack spacing={2} component="section" aria-label="Run">
      <Typography variant="h6" component="h2">
        Run {id}
      </Typography>
      {changed.length > 0 && (
        <Alert severity="warning">
          Older result. These inputs have changed since: {changed.join(", ")}
        </Alert>
      )}
      <Output label="Command" text={["hermeneia", ...args].join(" ")} />
      {!result && <Alert severity="info">Still running</Alert>}
      {result?.kind === "not_started" && (
        <Alert severity="error">Hermeneia did not start: {result.message}</Alert>
      )}
      {result?.kind === "not_finished" && (
        <Alert severity="error">Hermeneia did not finish: {result.message}</Alert>
      )}
      {result?.kind === "finished" && (
        <>
          <Alert severity={result.exitCode === 0 ? "success" : "error"}>
            Exit code {result.exitCode}: {exitMeanings[result.exitCode] ?? "unknown"}
          </Alert>
          {summarise(settings.command, result).map(([name, value]) => (
            <Typography key={name}>
              <strong>{name}:</strong> {value}
            </Typography>
          ))}
        </>
      )}
      {result && result.kind !== "not_started" && (
        <>
          <Diagnostics run={run} text={result.stderr} onOpen={onOpen} />
          <Output label="stderr" text={result.stderr} />
          <Output label="stdout" text={result.stdout} />
        </>
      )}
      <FileLinks title="Reports" id={id} folder="outputs" paths={outputs}>
        {(path) => (
          <>
            {path.endsWith(".html") && (
              <Button size="small" aria-label={`Open ${path}`} onClick={() => setPage(path)}>
                Open
              </Button>
            )}
            {path.endsWith(".json") && (
              <Button size="small" aria-label={`Keep ${path}`} onClick={() => onKeep(path)}>
                Keep in workspace
              </Button>
            )}
          </>
        )}
      </FileLinks>
      {page && <Page key={page} id={id} path={page} />}
      <FileLinks title="Inputs of this run" id={id} folder="inputs" paths={Object.keys(inputs)} />
      <Button onClick={onReuse}>Use these settings again</Button>
    </Stack>
  );
}

function Diagnostics({ run, text, onOpen }: Pick<Props, "run" | "onOpen"> & { text: string }) {
  const located = [...text.matchAll(/^(.+?):(\d+):(\d+): (.*)$/gm)];
  if (located.length === 0) return null;
  return (
    <List dense aria-label="Diagnostics">
      {located.map(([whole, label, line, column, message], index) => {
        const path = findInput(label!, run);
        return (
          <ListItem key={`${index} ${whole}`} disableGutters>
            <Link component="button" onClick={() => onOpen(path, Number(line))}>
              {path}:{line}:{column}
            </Link>
            &nbsp;{message}
          </ListItem>
        );
      })}
    </List>
  );
}

/** A page of the offline reader. It has no scripts, and could not run any here. */
function Page({ id, path }: { id: string; path: string }) {
  const [html, setHtml] = useState<string>();
  const [error, setError] = useState<string>();
  useEffect(() => {
    loadText(runFileUrl(id, `outputs/${path}`)).then(setHtml, (cause) => setError(cause.message));
  }, [id, path]);
  if (error) return <Alert severity="error">{error}</Alert>;
  if (html === undefined) return null;
  return (
    <iframe
      title={`Page ${path}`}
      aria-label={`Page ${path}`}
      sandbox=""
      srcDoc={html}
      style={{ width: "100%", height: 640, border: "1px solid #ccc" }}
    />
  );
}

type Links = {
  title: string;
  id: string;
  folder: string;
  paths: string[];
  children?: (path: string) => ReactNode;
};

function FileLinks({ title, id, folder, paths, children }: Links) {
  if (paths.length === 0) return null;
  return (
    <section aria-label={title}>
      <Typography variant="overline">{title}</Typography>
      {paths.map((path) => (
        <div key={path}>
          <Link href={runFileUrl(id, `${folder}/${path}`)} download>
            {path}
          </Link>
          {children?.(path)}
        </div>
      ))}
    </section>
  );
}
