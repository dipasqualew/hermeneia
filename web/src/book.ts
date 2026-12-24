/** Arranges a reading as a book: paragraphs, notes on them and how the notes connect.
 * It puts the checkers' words in plain ones, and judges nothing itself. */

import type { Reading } from "./client.ts";
import { relying, shorten, supporting, type Link } from "./inferences.ts";
import { cut, overlap, type Edition, type Item, type Range } from "./passage.ts";

/** How a note is marked beside the words. */
export type Tone = "follows" | "leap" | "broken" | "open" | "waiting" | "given" | "term";

export type Note = { item: Item; tone: Tone; label: string; spans: Range[] };

export type Paragraph = Range & {
  /** A place in the work, as in `[I P5 dem]`. It is set in the margin. */
  label?: string;
  heading: boolean;
};

/** Some words with one set of notes, the most telling first. */
export type Piece = Range & { notes: string[] };

export type Book = {
  edition?: Edition;
  /** Why the words are not those of a source text, if they are not. */
  assembled?: string;
  chars: string[];
  paragraphs: Paragraph[];
  pieces: Piece[][];
  notes: Map<string, Note>;
  /** The notes with words in the text, in the order of the words. Terms are left out. */
  order: string[];
};

export const tones: Record<Exclude<Tone, "term">, string> = {
  follows: "Follows",
  leap: "Leap",
  broken: "Broken proof",
  open: "Open",
  waiting: "Being checked",
  given: "Taken as given",
};

const givens: Record<string, string> = {
  premise: "Taken as given",
  definition: "Definition",
  commitment: "Added by the interpreter",
  assumption: "Added by the interpreter",
};

/** `no_partial_negation` and `P4_dem` as words. */
export const plain = (name: string) => shorten(name).replaceAll("_", " ").trim();

function judge(item: Item, links: Link[], checking: boolean): Pick<Note, "tone" | "label"> {
  const { role, outcome } = item;
  if (role === "atom") {
    const kinds = supporting(links, item.id).map(({ kind }) => kind);
    if (kinds.includes("warrant")) return { tone: "follows", label: "Follows" };
    if (kinds.includes("leap")) return { tone: "leap", label: "Leap" };
    if (kinds.length) return { tone: "open", label: "Cannot be assessed" };
    return { tone: "given", label: "Stated" };
  }
  if (role === "claim") {
    if (!outcome) {
      return checking
        ? { tone: "waiting", label: tones.waiting }
        : { tone: "open", label: "Not checked" };
    }
    if (outcome === "verified") return { tone: "follows", label: "Follows" };
    if (outcome === "rejected_step") return { tone: "broken", label: tones.broken };
    if (["unwarranted_in_scope", "hermeneutical_leap"].includes(outcome)) {
      return { tone: "leap", label: "Leap" };
    }
    return { tone: "open", label: outcome === "conditional" ? "Depends on an open claim" : "Open" };
  }
  const given = givens[role];
  return given ? { tone: "given", label: given } : { tone: "term", label: "Term" };
}

/** Lines are paragraphs, unless the text was wrapped to a fixed width. */
export function paragraphsOf(chars: string[]): Paragraph[] {
  const lines: Range[] = [];
  let start = 0;
  for (let at = 0; at <= chars.length; at++) {
    if (at < chars.length && chars[at] !== "\n") continue;
    lines.push({ start, end: at });
    start = at + 1;
  }
  const isBlank = ({ start, end }: Range) => !chars.slice(start, end).join("").trim();
  const filled = lines.filter((line) => !isBlank(line));
  const lengths = filled.map(({ start, end }) => end - start);
  const wrapped =
    filled.length > 4 &&
    lengths.every((length) => length <= 100) &&
    lengths.filter((length) => length > 50).length > filled.length / 2 &&
    lines.slice(0, -1).some(isBlank);

  const blocks: Range[] = [];
  let open = false;
  for (const line of lines) {
    if (isBlank(line)) open = false;
    else if (wrapped && open) blocks.at(-1)!.end = line.end;
    else {
      blocks.push({ ...line });
      open = true;
    }
  }
  return blocks.map(({ start, end }) => {
    const text = chars.slice(start, end).join("");
    const [marker, label] = /^\[([^\]\n]{1,24})\]\s*/.exec(text) ?? [];
    if (!marker) return { start, end, heading: false };
    const from = start + [...marker].length;
    // `[I P1] Prop. I.` stands over a paragraph, `[S1] Theseus came home` is one.
    return { start: from, end, label, heading: end - from <= 40 && /[^\s[]/.test(chars[end + 1] ?? "") };
  });
}

/** Without a source text, the quoted words are the text. Without those, the names of the claims are. */
export function assemble({ review }: Reading): { text: string; items: Item[]; why: string } {
  const quoted = review.items.some(({ quotes }) => quotes.some(({ words }) => words));
  const modules = [...new Set(review.items.map(({ module }) => module))];
  const parts = review.items
    .flatMap((item) => {
      const [quote] = item.quotes;
      const words = quoted ? quote?.words : item.role === "claim" || givens[item.role] ? `${plain(item.id)}.` : "";
      return words ? [{ item, words, locator: quote?.locator }] : [];
    })
    .sort(
      (a, b) =>
        modules.indexOf(a.item.module) - modules.indexOf(b.item.module) ||
        (a.locator ?? "").localeCompare(b.locator ?? "", "en", { numeric: true }),
    );
  let text = "";
  const places = new Map<string, Range>();
  for (const { item, words, locator } of parts) {
    text += locator ? `[${locator}] ` : "";
    const start = [...text].length;
    places.set(item.id, { start, end: start + [...words].length });
    text += words + (item.role === "atom" ? " " : "\n");
  }
  const items = review.items.map((item) => {
    const at = places.get(item.id);
    if (!at) return item;
    const quote = item.quotes[0] ?? { edition: "", words: "", state: "no edition" as const };
    return { ...item, quotes: [{ ...quote, at, candidates: [] }] };
  });
  const why = quoted
    ? "The original text is not here, so these are the words that the file quotes from it."
    : "This file quotes no text, so these are the names that it gives to its claims.";
  return { text, items, why };
}

/** Lays out one edition. `checking` says that judgements are still to come. */
export function makeBook(reading: Reading, checking = false, chosen?: string): Book {
  const { editions, inferences } = reading.review;
  let { items } = reading.review;
  const placed = (name: string) =>
    items.flatMap(({ quotes }) => quotes).filter((quote) => quote.edition === name && quote.at).length;
  const usable = editions
    .filter(({ name, file }) => file !== undefined && reading.texts[file] !== undefined && placed(name))
    .sort((a, b) => placed(b.name) - placed(a.name));
  const edition = usable.find(({ name }) => name === chosen) ?? usable[0];

  let assembled: string | undefined;
  let text = edition ? reading.texts[edition.file!]! : "";
  if (!edition) ({ text, items, why: assembled } = assemble(reading));

  const chars = [...text];
  const notes = new Map<string, Note>();
  for (const item of items) {
    const spans = item.quotes
      .filter((quote) => !edition || quote.edition === edition.name)
      .flatMap(({ at }) => at ?? [])
      .sort((a, b) => a.start - b.start);
    notes.set(item.id, { item, spans, ...judge(item, inferences.links, checking) });
  }

  const paragraphs = paragraphsOf(chars);
  const marked = [...notes.values()].flatMap(({ item, tone, spans }) =>
    spans.map((span) => ({ ...span, id: item.id, tone })),
  );
  const size = ({ start, end }: Range) => end - start;
  // A claim says more than the terms in it, and a short quotation more than one around it.
  marked.sort((a, b) => Number(a.tone === "term") - Number(b.tone === "term") || size(a) - size(b));
  return {
    edition,
    assembled,
    chars,
    paragraphs,
    pieces: paragraphs.map((paragraph) => {
      const here = marked.filter((span) => overlap(span, paragraph));
      return cut(paragraph, here).map((piece) => ({
        ...piece,
        notes: [...new Set(here.filter((span) => overlap(span, piece)).map(({ id }) => id))],
      }));
    }),
    notes,
    order: [...notes.values()]
      .filter(({ tone, spans }) => tone !== "term" && spans.length)
      .sort((a, b) => a.spans[0]!.start - b.spans[0]!.start)
      .map(({ item }) => item.id),
  };
}

/** One end of an inference, as it is shown beside the text. */
export type Connection = { id: string; via?: string; why?: string; kind: Link["kind"] };

export type Connections = {
  /** What the text itself appeals to, or the sentence before in a narration. */
  grounds: Connection[];
  /** What the accepted proof needs besides. */
  added: Connection[];
  results: Connection[];
};

const once = (found: Connection[]) => {
  const seen = new Set<string>();
  return found.filter(({ id, via }) => {
    const key = `${id} ${via ?? ""}`;
    return !seen.has(key) && seen.add(key);
  });
};

export function connect(links: Link[], id: string): Connections {
  const narrated = (kind: Link["kind"]) => ["warrant", "leap", "indeterminate"].includes(kind);
  // A rule and its gloss say how one sentence leads to the next. The other links name evidence.
  const tell = (link: Link, end: string): Connection => ({
    id: end,
    kind: link.kind,
    ...(narrated(link.kind) && {
      via: link.kind === "warrant" ? plain(link.label) : undefined,
      why: link.details[0],
    }),
  });
  const into = supporting(links, id);
  const direct = into.filter(({ kind }) => kind === "cited" || kind === "demonstration" || narrated(kind));
  const grounds = once(direct.flatMap((link) => link.from.map((from) => tell(link, from))));
  const proofs = into.filter(({ kind, outcome }) => kind === "proof" && outcome !== "rejected");
  const added = once(
    proofs.flatMap((link) => [...link.from, ...link.added].map((from) => tell(link, from))),
  ).filter((one) => !grounds.some((ground) => ground.id === one.id));
  const results = once(relying(links, id).map((link) => tell(link, link.to)));
  return { grounds, added, results };
}

export const wordsOf = ({ chars, notes }: Book, id: string) =>
  (notes.get(id)?.spans ?? [])
    .map(({ start, end }) => chars.slice(start, end).join("").trim())
    .join(" … ");

/** A bare numeral says too little away from its place, so the label stands in for it. */
function titleOf(chars: string[], { start, end }: Range) {
  const title = chars.slice(start, end).join("").trim();
  return /^[IVXLC\d]+\.?$/.test(title) ? "" : title;
}

/** Why a note is marked as it is, for someone who has not met the checkers. */
export function explain({ item }: Note, { grounds, added }: Connections, notes: Book["notes"], reason?: string) {
  const extra = added.some(({ id }) => ["commitment", "assumption"].includes(notes.get(id)?.item.role ?? ""));
  if (item.outcome === "verified") {
    return extra
      ? "This follows only with help. The interpreter added what the text leaves unsaid."
      : "This follows from what it rests on.";
  }
  if (item.outcome === "unwarranted_in_scope") {
    return "This does not follow. There is a case where everything it rests on is true and this is false.";
  }
  return reason ?? grounds.find(({ why }) => why)?.why;
}

/** The nearest place in the work at or before a paragraph. */
export function placeAt({ paragraphs, chars }: Book, index: number) {
  for (let at = index; at >= 0; at--) {
    const { label, heading, start, end } = paragraphs[at]!;
    if (label) return { label, title: heading ? titleOf(chars, { start, end }) : "" };
  }
  return undefined;
}

/** The main places of the work. `I P1 dem` belongs to `I P1`. */
export function contentsOf({ paragraphs, chars }: Book) {
  const labels = new Set<string>();
  return paragraphs.flatMap(({ label, heading, start, end }, index) => {
    if (!label || !heading) return [];
    const inside = label.split(" ").some((_, n, all) => n > 0 && labels.has(all.slice(0, n).join(" ")));
    labels.add(label);
    if (inside) return [];
    const next = paragraphs[index + 1];
    const words = next ? chars.slice(next.start, Math.min(next.end, next.start + 90)).join("") : "";
    return [{ index, label, title: titleOf(chars, { start, end }), words }];
  });
}
