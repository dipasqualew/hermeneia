/** Arranges the evidence that a report from `verify` gives for one claim. It judges nothing. */

import type { Place } from "./passage.ts";

// Reports are read loosely, because each command has its own shape.
type Json = any;

/** A part of the evidence, with the line of the Lean file that it became. */
export type Entry = {
  key: string;
  kind: "ground" | "target" | "step" | "thing" | "denotation" | "fact";
  id: string;
  module: string;
  place?: Place;
  /** Absent when no Lean file was written, or its map leaves this out. */
  line?: number;
  /** Steps that a step cites. */
  steps: string[];
  /** The items at issue: a ground itself, all grounds behind a step, a subject or a sense. */
  items: string[];
  /** The rule of a step, or how else it is justified. */
  rule?: string;
};

export type Attempt = {
  name: string;
  role: "derivation" | "countermodel";
  /** What the report says of this attempt alone. */
  result: string;
  reason?: string;
  problem?: { message: string; step?: string; expected?: string; actual?: string };
  waitingFor: string[];
  available: string[];
  /** Absent when the report names none. */
  used?: string[];
  added: string[];
  definitions: string[];
  rules: string[];
  file?: string;
  entries: Entry[];
};

export type Evidence = {
  claim: string;
  outcome: string;
  reason: string;
  settledBy?: string;
  lean: string;
  calculus: string;
  enabledRules: string[];
  attempts: Attempt[];
  /** The Lean file of a claim that no attempt has a file for. */
  open?: { file: string; entries: Entry[] };
};

const mapped = (map: Json[] = []): Entry[] =>
  map.map(({ item, id, module, span, line }) => ({
    key: `${item} ${id}`,
    kind: item,
    id,
    module,
    place: span,
    line,
    steps: [],
    items: item === "ground" || item === "target" ? [id] : [],
  }));

/** The parts of a derivation or countermodel as its module declares them. */
function parts({ module, span, steps, things, denotations, facts }: Json): Entry[] {
  const entry = (kind: Entry["kind"], id: string, place: Place, items: string[]): Entry => ({
    key: `${kind} ${id}`,
    kind,
    id,
    module,
    place,
    steps: [],
    items,
  });
  // Steps come after what they cite, so one pass finds the grounds behind each.
  const behind = new Map<string, string[]>();
  return [
    ...(steps ?? []).map(({ id, reason, span }: Json): Entry => {
      const cited: string[] = reason.steps ?? [];
      const grounds = [
        ...new Set([
          ...(reason.ground ? [reason.ground] : []),
          ...cited.flatMap((step) => behind.get(step) ?? []),
        ]),
      ];
      behind.set(id, grounds);
      return { ...entry("step", id, span, grounds), steps: cited, rule: reason.rule ?? reason.by };
    }),
    ...(things ?? []).map(({ name, type }: Json) => entry("thing", name, span, [type])),
    ...(denotations ?? []).map(({ subject, span }: Json) =>
      entry("denotation", subject, span, [subject]),
    ),
    ...(facts ?? []).map(({ predicate, things, span }: Json) =>
      entry("fact", `${predicate}(${things.join(", ")})`, span, [predicate]),
    ),
  ];
}

/** The evidence for a claim, if the report is from `verify` and judges it. */
export function evidenceFor(report: Json, claim: string): Evidence | undefined {
  const move = report?.lean && report.moves?.find((one: Json) => one.claim === claim);
  if (!move) return undefined;
  const declared: Json[] = report.modules.flatMap((module: Json) => module.declarations);
  const attempts = move.evidence.map((evidence: Json): Attempt => {
    const lines = mapped(evidence.obligation?.map);
    const own = parts(declared.find(({ name }) => name === evidence.name) ?? {});
    // The map has one line for all the things of a type.
    const lineOf = ({ key, kind, id }: Entry) =>
      lines.find((entry) =>
        kind === "thing" ? entry.kind === kind && entry.id.split(", ").includes(id) : entry.key === key,
      )?.line;
    return {
      name: evidence.name,
      role: evidence.role,
      result: evidence.result,
      reason: evidence.reason,
      problem: evidence.problem,
      waitingFor: evidence.for ?? [],
      available: evidence.scope ?? [],
      used: evidence.used?.map(({ ground }: Json) => ground),
      added: (evidence.adds ?? []).map(({ name }: Json) => name),
      definitions: evidence.definitions ?? [],
      rules: evidence.rules ?? [],
      file: evidence.obligation?.file,
      entries: [
        ...lines.filter(({ kind }) => kind === "ground" || kind === "target"),
        ...own.map((entry) => ({ ...entry, line: lineOf(entry) })),
      ],
    };
  });
  return {
    claim,
    outcome: move.outcome,
    reason: move.reason,
    settledBy: move.settled_by ?? undefined,
    lean: report.lean,
    calculus: report.hermeneutic,
    enabledRules: report.enabled_rules,
    attempts,
    open: move.open_target && {
      file: move.open_target.file,
      entries: mapped(move.open_target.map),
    },
  };
}
