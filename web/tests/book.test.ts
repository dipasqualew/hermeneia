import { expect, test } from "vitest";
import { connect, contentsOf, makeBook, paragraphsOf, placeAt } from "../src/book.ts";
import type { Reading } from "../src/client.ts";
import type { Link } from "../src/inferences.ts";
import type { Item, Quote, Range } from "../src/passage.ts";
import { chooseEntry, defaults } from "../src/settings.ts";

const item = (id: string, role: string, quotes: Partial<Quote>[], outcome?: string): Item => ({
  id, short: id, role, outcome, module: "M", notes: [], uncertainties: [], uses: [], defects: [],
  quotes: quotes.map((quote) => ({ edition: "e", words: "w", state: "unique match", candidates: [], ...quote })),
});
const reading = (text: string | undefined, items: Item[], links: Link[] = []): Reading => ({
  runs: [],
  report: {},
  texts: text === undefined ? {} : { "e.txt": text },
  review: {
    editions: text === undefined ? [] : [{ name: "e", file: "e.txt", status: "read", attribution: [] }],
    items,
    inferences: { links, unassessed: [], basis: "" },
  },
});
const words = (text: string, { start, end }: Range) => [...text].slice(start, end).join("");

test("keeps every offset while setting headings, labels and wrapped lines apart", () => {
  const text = "[I P1] Prop. I.\n🐕 is prior.\n\n[I P1 dem] Proof.\nClear.\n\n[S1] It sailed.\n[S2] It sank.";
  const found = paragraphsOf([...text]);
  expect(found.map((one) => [one.label, one.heading, words(text, one)])).toEqual([
    ["I P1", true, "Prop. I."],
    [undefined, false, "🐕 is prior."],
    ["I P1 dem", true, "Proof."],
    [undefined, false, "Clear."],
    ["S1", false, "It sailed."],
    ["S2", false, "It sank."],
  ]);
  const book = makeBook(reading(text, [item("a", "claim", [{ at: { start: 16, end: 17 } }])]));
  expect(contentsOf(book).map(({ label }) => label)).toEqual(["I P1"]);
  expect(placeAt(book, 3)).toEqual({ label: "I P1 dem", title: "Proof." });

  const line = "a line that a printer has broken at sixty characters or so";
  const wrapped = [line, line, "end.", "", line, line, "end."].join("\n");
  expect(paragraphsOf([...wrapped])).toHaveLength(2);
});

test("marks claims by their judgement, and prefers them to the terms inside them", () => {
  const items = [
    item("term", "primitive", [{ at: { start: 0, end: 3 } }]),
    item("claim", "claim", [{ at: { start: 0, end: 7 } }], "verified"),
    item("gap", "claim", [{ at: { start: 8, end: 11 } }], "unwarranted_in_scope"),
    item("later", "claim", []),
  ];
  const book = makeBook(reading("one two gap", items), true);
  expect(book.pieces[0]!.map(({ notes }) => notes)).toEqual([["claim", "term"], ["claim"], [], ["gap"]]);
  expect(["term", "claim", "gap", "later"].map((id) => book.notes.get(id)!.tone)).toEqual([
    "term", "follows", "leap", "waiting",
  ]);
  expect(book.order).toEqual(["claim", "gap"]);
});

test("makes a text from the quotations when there is no source", () => {
  const items = [
    item("P2", "claim", [{ edition: "", locator: "I P2", words: "Second." }]),
    item("P1", "claim", [{ edition: "", locator: "I P1", words: "First." }]),
  ];
  const book = makeBook(reading(undefined, items));
  expect(book.chars.join("")).toBe("[I P1] First.\n[I P2] Second.\n");
  expect(book.order).toEqual(["P1", "P2"]);
  expect(book.assembled).toMatch(/original text is not here/);
  expect(makeBook(reading(undefined, [item("no_one_left", "claim", [])])).chars.join("")).toBe("no one left.\n");
});

test("keeps what the text cites apart from what the proof adds", () => {
  const link = (kind: Link["kind"], from: string[], added: string[] = []): Link =>
    ({ kind, from, added, to: "c", label: kind, checker: "Lean", details: [], outcome: "accepted" });
  const links = [link("cited", ["a"]), link("proof", ["a", "b"], ["extra"])];
  const { grounds, added } = connect(links, "c");
  expect(grounds.map(({ id }) => id)).toEqual(["a"]);
  expect(added.map(({ id }) => id)).toEqual(["b", "extra"]);
  expect(connect(links, "extra").results.map(({ id }) => id)).toEqual(["c"]);
});

test("finds where to start, and the text beside a narration", () => {
  const texts = {
    "a/Terms.hn": "typed module Terms",
    "a/Entry.hn": "typed module Entry\nimport Terms\nhermeneutic classical",
  };
  expect(chooseEntry(texts)).toBe("a/Entry.hn");
  expect(chooseEntry({ ...texts, "a/story.hn": '# Story\nA1 lost(A)\n  source "x"' })).toBe("a/story.hn");
  expect(defaults("a/story.hn", "A1 lost(A)", ["a/story.hn", "a/old.txt"], []).passage).toBe("a/old.txt");
  expect(defaults("a/story.hn", "A1 lost(A)", ["a/x.txt", "a/y.txt"], []).passage).toBe("");
});
