import { Alert, Box, Button, Link, Paper, Stack, Typography } from "@mui/material";
import { useEffect, useState, type ReactNode } from "react";
import type { RunDetail } from "./api.ts";
import { loadText, runFileUrl } from "./client.ts";
import type { Attempt, Entry, Evidence } from "./evidence.ts";
import { shorten } from "./inferences.ts";
import type { Place } from "./passage.ts";

/** One part of one attempt. */
export type Focus = { attempt: string; key: string };

export type Source = { path: string; line: number; code: string[] };

const focusColour = "#ffcc80";

const outcomes: Record<string, string> = {
  accepted: "accepted by Lean",
  rejected: "rejected by Lean. This alone does not show that the claim lacks a warrant",
  waiting: "not checked. It waits for a claim that is not verified",
  backend_error: "not judged, because Lean failed",
};

type Props = {
  evidence: Evidence;
  /** The run that made the report. Only its own files are ever shown. */
  run: Pick<RunDetail, "id" | "outputs">;
  focus?: Focus;
  onFocus: (focus: Focus) => void;
  /** Shows items as buttons that select them. */
  links: (ids: string[]) => ReactNode;
  sourceOf: (module: string, place?: Place) => Source | undefined;
  onOpen: (path: string, line: number) => void;
};

/** What the report says was checked for a claim, part by part. */
export function EvidenceView(props: Props) {
  const { evidence, links } = props;
  const { claim, outcome, reason, settledBy, lean, calculus, enabledRules, attempts, open } = evidence;
  return (
    <Stack spacing={1} component="section" aria-label="Evidence">
      <Typography variant="subtitle1" component="h4">
        Evidence · {outcome}
      </Typography>
      <Typography variant="body2">
        {reason}
        {settledBy && ` Settled by ${shorten(settledBy)}.`}
      </Typography>
      <Typography variant="body2">
        Calculus {calculus}, with {enabledRules.join(", ") || "no rules"} · {lean}
      </Typography>
      <Row title="Target">{links([claim])}</Row>
      {attempts.length === 0 && (
        <Typography variant="body2">No derivation or countermodel is offered.</Typography>
      )}
      {attempts.map((attempt) => (
        <AttemptView key={attempt.name} {...props} attempt={attempt} />
      ))}
      {open && (
        <Paper variant="outlined" sx={{ p: 1 }}>
          <Typography variant="body2">The target as Lean would be given it, without evidence</Typography>
          <LeanFile {...props} attempt="" file={open.file} entries={open.entries} />
        </Paper>
      )}
    </Stack>
  );
}

function Row({ title, children }: { title: string; children: ReactNode }) {
  return (
    <Stack
      role="group"
      aria-label={title}
      direction="row"
      spacing={0.5}
      useFlexGap
      sx={{ flexWrap: "wrap", alignItems: "center" }}
    >
      <Typography variant="body2">{title}</Typography>
      {children}
    </Stack>
  );
}

function AttemptView(props: Props & { attempt: Attempt }) {
  const { attempt, evidence, focus, onFocus, links, sourceOf, onOpen } = props;
  const { name, role, result, reason, problem, available, used, entries, file } = attempt;
  const against = role === "countermodel";
  const steps = entries.filter(({ kind }) => kind === "step");
  const at = steps.findIndex(({ key }) => focus?.attempt === name && focus.key === key);
  const go = (entry?: Entry) => entry && onFocus({ attempt: name, key: entry.key });
  const row = (title: string, ids: string[]) =>
    ids.length > 0 && <Row title={title}>{links(ids)}</Row>;

  const part = (entry: Entry) => {
    const { key, kind, id, module, place, line, items, rule } = entry;
    const focused = focus?.attempt === name && focus.key === key;
    const source = kind === "thing" ? undefined : sourceOf(module, place);
    const refused = kind === "step" && problem?.step === id;
    return (
      <Box
        key={key}
        role="listitem"
        aria-current={focused || undefined}
        sx={{ pl: 1, borderLeft: 4, borderColor: focused ? focusColour : "transparent" }}
      >
        <Link component="button" sx={{ textAlign: "left" }} onClick={() => go(entry)}>
          <code>{source?.code.map((text) => text.trim()).join(" ") ?? `${kind} ${id}`}</code>
        </Link>
        {refused && " · rejected here"}
        {focused && (
          <Stack spacing={0.5} sx={{ py: 0.5 }}>
            {rule && (
              <Typography variant="body2">
                {{ ground: "Cites a ground", suppose: "A temporary supposition" }[rule] ??
                  `Applies ${rule}`}
              </Typography>
            )}
            {entry.steps.length > 0 && (
              <Box role="list" aria-label="Inputs">
                {entry.steps.map((input) => {
                  const cited = steps.find((step) => step.id === input);
                  const written = cited && sourceOf(cited.module, cited.place);
                  return (
                    <Box key={input} role="listitem">
                      Input{" "}
                      <Link component="button" onClick={() => go(cited)}>
                        <code>{written?.code.map((text) => text.trim()).join(" ") ?? input}</code>
                      </Link>
                    </Box>
                  );
                })}
              </Box>
            )}
            {row(kind === "step" ? "Grounds behind it" : "At issue", items)}
            <Typography variant="body2">
              {source && (
                <Link component="button" onClick={() => onOpen(source.path, source.line)}>
                  {source.path}:{source.line}
                </Link>
              )}
              {source && " · "}
              {line ? `Lean line ${line}` : "The report maps it to no Lean line."}
            </Typography>
          </Stack>
        )}
      </Box>
    );
  };
  const listed = (title: string, ...kinds: Entry["kind"][]) => {
    const found = entries.filter(({ kind }) => kinds.includes(kind));
    return (
      found.length > 0 && (
        <Box role="list" aria-label={title}>
          <Typography variant="subtitle2">{title}</Typography>
          {found.map(part)}
        </Box>
      )
    );
  };

  return (
    <Paper variant="outlined" component="section" aria-label={shorten(name)} sx={{ p: 1 }}>
      <Stack spacing={1}>
        <Typography variant="body2">
          <strong>
            {role} {shorten(name)}
          </strong>{" "}
          · {outcomes[result] ?? result.replaceAll("_", " ")}
        </Typography>
        {reason && <Alert severity="error">{reason}</Alert>}
        {problem && (
          <Alert severity="warning">
            {problem.step && `Step ${problem.step}: `}
            {problem.message}
            {problem.expected && <div>Expected {problem.expected}</div>}
            {problem.actual && <div>Found {problem.actual}</div>}
          </Alert>
        )}
        {row("Waits for", attempt.waitingFor)}
        {row(against ? "Grounds granted" : "Grounds available", available)}
        {used && row("Grounds used", used)}
        {!used && !against && (
          <Typography variant="body2">The report names no ground as used.</Typography>
        )}
        {row("Commitments added", attempt.added)}
        {row("Definitions", attempt.definitions)}
        {attempt.rules.length > 0 && (
          <Typography variant="body2">Rules used: {attempt.rules.join(", ")}</Typography>
        )}
        {steps.length > 0 && (
          <Stack direction="row" spacing={1}>
            <Button size="small" disabled={at === 0} onClick={() => go(steps[Math.max(at - 1, 0)])}>
              Previous step
            </Button>
            <Button size="small" disabled={at === steps.length - 1} onClick={() => go(steps[at + 1])}>
              Next step
            </Button>
          </Stack>
        )}
        {listed("Steps", "step")}
        {listed("Domain", "thing")}
        {listed("Denotations", "denotation")}
        {listed("Facts", "fact")}
        {against && result === "accepted" && (
          <Row title="Here the granted grounds hold and this is false, within that scope only:">
            {links([evidence.claim])}
          </Row>
        )}
        {file ? (
          <LeanFile {...props} attempt={name} file={file} entries={entries} />
        ) : (
          <Typography variant="body2">No Lean file was written for this attempt.</Typography>
        )}
      </Stack>
    </Paper>
  );
}

type FileProps = Pick<Props, "run" | "focus" | "onFocus"> & {
  attempt: string;
  file: string;
  entries: Entry[];
};

/** The Lean file that this run saved, never one from another run. */
function LeanFile({ run, focus, onFocus, attempt, file, entries }: FileProps) {
  const path = `lean/${file}`;
  const saved = run.outputs.includes(path);
  const [shown, setShown] = useState(false);
  const [text, setText] = useState<string>();
  const [error, setError] = useState<string>();
  useEffect(() => {
    if (!shown || !saved) return;
    let current = true;
    loadText(runFileUrl(run.id, `outputs/${path}`)).then(
      (loaded) => current && setText(loaded),
      (cause: Error) => current && setError(cause.message),
    );
    return () => void (current = false);
  }, [shown, saved, run.id, path]);

  if (!saved || error) {
    return (
      <Alert severity="info">
        The Lean file {file} of this run is unavailable{error && ` (${error})`}. The judgement above
        is the one that the report gives.
      </Alert>
    );
  }
  const focused = focus?.attempt === attempt && entries.find(({ key }) => key === focus.key);
  return (
    <>
      <Button size="small" sx={{ alignSelf: "start" }} onClick={() => setShown(!shown)}>
        {shown ? "Hide" : "Show"} {file}
      </Button>
      {shown && text !== undefined && (
        <Box
          role="list"
          aria-label={file}
          sx={{ fontFamily: "monospace", fontSize: 12, maxHeight: 400, overflow: "auto" }}
        >
          {text.trimEnd().split("\n").map((code, index) => {
            const line = index + 1;
            const here = entries.filter((entry) => entry.line === line);
            const lit = focused && focused.line === line;
            return (
              <Box
                key={line}
                role="listitem"
                aria-current={lit || undefined}
                aria-label={lit ? `Current Lean line ${line}` : undefined}
                sx={{ display: "flex", bgcolor: lit ? focusColour : undefined }}
              >
                <Box sx={{ width: 40, flexShrink: 0 }}>
                  {here[0] ? (
                    <Link
                      component="button"
                      aria-label={`Lean line ${line}`}
                      title={here.map(({ kind, id }) => `${kind} ${id}`).join(", ")}
                      onClick={() => onFocus({ attempt, key: here[0]!.key })}
                    >
                      {line}
                    </Link>
                  ) : (
                    line
                  )}
                </Box>
                <Box component="code" sx={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere" }}>
                  {code}
                </Box>
              </Box>
            );
          })}
        </Box>
      )}
    </>
  );
}
