import { expect, test } from "vitest";
import type { Reading } from "../src/client.ts";
import type { Item, Range } from "../src/passage.ts";
import { carry, type Shown } from "../src/Passages.tsx";

const item = (id: string, at: Range): Item => ({
  id,
  short: id,
  role: "atom",
  module: "",
  notes: [],
  uncertainties: [],
  quotes: [{ edition: "p", words: "w", state: "explicit span", at, candidates: [] }],
  uses: [],
  defects: [],
});
const shown = (id: string, text: string, items: Item[], selected?: string): Shown => ({
  id,
  trail: [{ edition: "p", item: selected }],
  reading: {
    runs: [],
    report: {},
    texts: { p: text },
    review: {
      editions: [{ name: "p", file: "p", status: "read", attribution: [] }],
      items,
      inferences: { links: [], unassessed: [], basis: "" },
    },
  } satisfies Reading,
});

const at = { start: 0, end: 3 };
const from = shown("one", "One two", [item("A1", at)], "A1");

test("keeps an item only where its name, words and place agree", () => {
  const same = carry(from, shown("two", "One two", [item("A1", at)]));
  expect(same.trail.at(-1)).toEqual({ edition: "p", item: "A1" });
  expect(same.note?.uncertain).toBe(false);

  const moved = carry(from, shown("two", "One two", [item("A1", { start: 4, end: 7 })]));
  expect(moved.trail.at(-1)).toEqual({ edition: "p", range: at });
  expect(moved.note?.uncertain).toBe(true);
});

test("keeps no selection when the text of the edition differs", () => {
  const other = carry(from, shown("two", "Another", [item("A1", at)]));
  expect(other.trail.at(-1)).toEqual({ edition: "p" });
  expect(other.note?.uncertain).toBe(true);
});
