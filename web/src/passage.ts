/** Joins a source check with a report on the same inputs. It only arranges what the two say. */

import { narrated, reconstructed, shorten, type Inferences } from "./inferences.ts";

/** Unicode scalar values from 0, with an exclusive end, as in every passage offset. */
export type Range = { start: number; end: number };

/** Lines and columns of a module or program, counted from 1. */
export type Place = { line: number; end_line: number };

export type QuoteState =
  | "explicit span"
  | "unique match"
  | "ambiguous"
  | "wrong span"
  | "not found"
  | "not checked"
  | "no edition";

export type Quote = {
  /** The full name of the edition. Empty when nothing says which text it is from. */
  edition: string;
  words: string;
  locator?: string;
  state: QuoteState;
  /** Where the words are, if that is settled. */
  at?: Range;
  /** Where they could be, if it is not. */
  candidates: Range[];
};

export type Item = {
  /** The stable ID: a full name, or the ID of an atom. */
  id: string;
  short: string;
  role: string;
  module: string;
  place?: Place;
  notes: string[];
  uncertainties: string[];
  quotes: Quote[];
  outcome?: string;
  /** What it refers to: senses, subjects, types and grounds. */
  uses: string[];
  defects: string[];
};

export type Edition = {
  name: string;
  /** The file that the source check read. */
  file?: string;
  status: string;
  attribution: string[];
  work?: string;
  translator?: string;
  url?: string;
};

export type Review = { editions: Edition[]; items: Item[]; inferences: Inferences };

// Reports are read loosely, because each command has its own shape.
type Json = any;

function settle(occurrences: Range[], given?: Range): Pick<Quote, "state" | "at" | "candidates"> {
  if (given) {
    return occurrences.some(({ start, end }) => start === given.start && end === given.end)
      ? { state: "explicit span", at: given, candidates: [] }
      : { state: occurrences.length ? "wrong span" : "not found", candidates: occurrences };
  }
  if (occurrences.length === 1) {
    return { state: "unique match", at: occurrences[0], candidates: [] };
  }
  return { state: occurrences.length ? "ambiguous" : "not found", candidates: occurrences };
}

/** The names that a formula, a type or a list of grounds refers to. */
function references(value: Json, found = new Set<string>()): Set<string> {
  if (Array.isArray(value)) value.forEach((part) => references(part, found));
  else if (value && typeof value === "object") {
    for (const [key, part] of Object.entries(value)) {
      if (typeof part !== "string") references(part, found);
      else if (["predicate", "subject", "type", "name", "of", "ground"].includes(key)) {
        found.add(part);
      }
    }
  }
  return found;
}

const defectsOf = (check: Json, id: string): string[] =>
  (check?.defects ?? [])
    .filter((defect: Json) => (defect.declaration ?? defect.atom) === id)
    .map(({ code, message }: Json) => `${code}: ${message}`);

/** The atoms of a narration, and the vocabulary of its reading. */
function narration(report: Json, check: Json, passage: string): Review {
  const checked: Json[] = check?.atoms ?? [];
  const vocabulary: Json[] = report?.hermeneutic?.vocabulary ?? [];
  const senses = new Map(vocabulary.map(({ name, module }) => [name, `${module}.${name}`]));
  const atoms: Json[] = report?.atoms ?? checked;
  return {
    inferences: narrated(report),
    editions: [{ name: passage, file: passage, status: check?.atoms ? "read" : "not read", attribution: [] }],
    items: [
      ...atoms.map((atom): Item => {
        const evidence = checked.find(({ id }) => id === atom.id);
        const quote = (): Quote => ({
          edition: passage,
          words: atom.source,
          ...(evidence
            ? settle(evidence.occurrences, evidence.source_span)
            : { state: "not checked", candidates: [] }),
        });
        return {
          id: atom.id,
          short: atom.id,
          role: "atom",
          module: "",
          place: atom.span,
          notes: (atom.markers ?? []).map(
            (marker: string) => `Marker: “${marker}”. It is evidence of a claimed inference, not a warrant.`,
          ),
          uncertainties: (atom.uncertainties ?? []).map(
            (doubt: Json) => `${doubt.about}: ${doubt.note}`,
          ),
          quotes: atom.source ? [quote()] : [],
          uses: [...references(atom.expression)].flatMap((name) => senses.get(name) ?? []),
          defects: defectsOf(check, atom.id),
        };
      }),
      ...vocabulary.map(
        ({ name, module, gloss }): Item => ({
          id: `${module}.${name}`,
          short: name,
          role: "predicate",
          module,
          notes: gloss ? [gloss] : [],
          uncertainties: [],
          quotes: [],
          uses: [],
          defects: [],
        }),
      ),
    ],
  };
}

/** The declarations of modules, whether `resolve`, `verify` or `check` reported them. */
function reconstruction(report: Json, check: Json): Review {
  const declared: Json[] = (report?.modules ?? report?.library?.modules ?? []).flatMap(
    (module: Json) => module.declarations,
  );
  const quotations: Json[] = check?.quotations ?? [];
  const known = new Set(declared.map(({ name }) => name));
  // The source check also works on modules that the other commands refuse.
  for (const { declaration, role, module, span } of quotations) {
    if (known.has(declaration)) continue;
    known.add(declaration);
    declared.push({ name: declaration, role, module, span });
  }

  const read = new Map<string, Json>((check?.editions ?? []).map((e: Json) => [e.name, e]));
  const cited: Json[] = declared.filter(({ role }) => role === "edition");
  const names = new Set([...cited.map(({ name }) => name), ...read.keys()]);
  const judged: Json[] = report?.moves ?? report?.claims ?? [];

  const quotesOf = (declaration: Json): Quote[] => {
    // `check` keeps one line that starts with a place in the work, and names no edition.
    if (typeof declaration.source === "string") {
      const [locator, ...words] = declaration.source.split(" — ");
      return [
        words.length
          ? { edition: "", locator, words: words.join(" — "), state: "no edition", candidates: [] }
          : { edition: "", words: locator, state: "no edition", candidates: [] },
      ];
    }
    const own = quotations.filter((quotation) => quotation.declaration === declaration.name);
    return (own.length ? own : (declaration.sources ?? [])).map((quotation: Json): Quote => {
      const { edition, words, locator, occurrences, start, end } = quotation;
      const checked = occurrences && read.get(edition)?.status === "read";
      return {
        edition,
        words,
        locator,
        ...(checked
          ? settle(occurrences, start === undefined ? undefined : { start, end })
          : { state: "not checked", candidates: [] }),
      };
    });
  };

  return {
    inferences: reconstructed(report, declared),
    editions: [...names].map((name) => {
      const about = cited.find((edition) => edition.name === name);
      return {
        name,
        file: read.get(name)?.status === "read" ? read.get(name).file : undefined,
        status: read.get(name)?.status ?? "not checked",
        attribution: [
          about?.work,
          about?.translator && `translated by ${about.translator}`,
          about?.note,
        ].filter(Boolean),
        work: about?.work ?? undefined,
        translator: about?.translator ?? undefined,
        url: /^https?:\/\//.test(about?.url) ? about.url : undefined,
      };
    }),
    items: declared
      .filter(({ role }) => role !== "edition")
      .map((declaration): Item => {
        const { name, role, module, span, note, label } = declaration;
        return {
          id: name,
          short: shorten(name),
          role,
          module,
          place: span,
          notes: [label, note].filter(Boolean),
          uncertainties: [],
          quotes: quotesOf(declaration),
          outcome: judged.find(({ claim }) => claim === name)?.outcome,
          uses: [...references(declaration)].filter((other) => other !== name && known.has(other)),
          defects: defectsOf(check, name),
        };
      }),
  };
}

/** `passage` is the text of a narration, and is absent for modules. */
export const buildReview = (report: Json, check: Json, passage?: string): Review =>
  passage === undefined ? reconstruction(report, check) : narration(report, check, passage);

const overlap = (a: Range, b: Range) => a.start < b.end && b.start < a.end;

/** Everything that quotes some of these words. An unsettled quotation only might. */
export function quoting(items: Item[], edition: string, range: Range) {
  const here = (item: Item) => item.quotes.filter((quote) => quote.edition === edition);
  const certain = items.filter((item) => here(item).some(({ at }) => at && overlap(at, range)));
  const possible = items.filter(
    (item) =>
      !certain.includes(item) &&
      here(item).some(({ candidates }) => candidates.some((candidate) => overlap(candidate, range))),
  );
  return { certain, possible };
}

/** The words in a range that no settled quotation covers. */
export function unquoted(chars: string[], items: Item[], edition: string, range: Range): string[] {
  const settled = items
    .flatMap(({ quotes }) => quotes)
    .flatMap((quote) => (quote.edition === edition && quote.at ? [quote.at] : []))
    .sort((a, b) => a.start - b.start);
  const gaps: string[] = [];
  let from = range.start;
  for (const { start, end } of [...settled, { start: range.end, end: range.end }]) {
    if (start > from) gaps.push(chars.slice(from, Math.min(start, range.end)).join("").trim());
    from = Math.max(from, end);
    if (from >= range.end) break;
  }
  return gaps.filter((gap) => /[\p{L}\p{N}]/u.test(gap));
}

/** Sentences only help to navigate. They decide nothing about what a quotation covers. */
export function sentences(text: string): Range[] {
  let start = 0;
  return [...new Intl.Segmenter("en", { granularity: "sentence" }).segment(text)].map((part) => {
    const range = { start, end: start + [...part.segment].length };
    start = range.end;
    return range;
  });
}

/** Cuts a range wherever one of the others starts or ends. */
export function cut(range: Range, others: Range[]): Range[] {
  const inside = others
    .flatMap(({ start, end }) => [start, end])
    .filter((point) => point > range.start && point < range.end);
  const points = [...new Set([range.start, ...inside, range.end])].sort((a, b) => a - b);
  return points.slice(1).map((end, index) => ({ start: points[index]!, end }));
}

export { overlap };
