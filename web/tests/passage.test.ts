// Runs the real binary, so `cargo build` comes first.
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, test } from "vitest";
import { buildReview, quoting, sentences, unquoted } from "../src/passage.ts";

const binary = join(import.meta.dirname, "../../target/debug/hermeneia");
let folder: string;

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), "hermeneia-passage-"));
});
afterEach(() => rmSync(folder, { recursive: true }));

const save = (name: string, text: string) => writeFileSync(join(folder, name), text);
const report = (...args: string[]) =>
  JSON.parse(spawnSync(binary, args, { cwd: folder, encoding: "utf8" }).stdout);
const ids = (items: { id: string }[]) => items.map(({ id }) => id);

test("places a narration's quotations, and leaves unsettled ones open", () => {
  const passage = "🐕 cat dog cat. Nobody quotes this.";
  save("p.txt", passage);
  save(
    "n.hn",
    `A1 lost(A)
  source "cat"
A2 lost(B)
  source "cat" at 10..13
A3 lost(C)
  source "dog" at 0..3
A4 lost(D)
  source "bird"
A5 lost(E)
  source "dog cat"
  uncertain meaning "which cat"
`,
  );
  const { items } = buildReview(
    report("compile", "n.hn", "--hermeneutic", "orpheus"),
    report("check-translation", "n.hn", "--passage", "p.txt"),
    "p.txt",
  );
  const atoms = items.filter(({ role }) => role === "atom");
  expect(atoms.map(({ quotes: [quote] }) => [quote!.state, quote!.at])).toEqual([
    ["ambiguous", undefined],
    ["explicit span", { start: 10, end: 13 }],
    ["wrong span", undefined],
    ["not found", undefined],
    ["unique match", { start: 6, end: 13 }],
  ]);
  expect(atoms[2]!.defects[0]).toMatch(/^T003/);
  expect(atoms[4]!.uncertainties).toEqual(["meaning: which cat"]);

  const last = quoting(items, "p.txt", { start: 10, end: 13 });
  expect(ids(last.certain)).toEqual(["A2", "A5"]);
  expect(ids(last.possible)).toEqual(["A1"]);
  const first = quoting(items, "p.txt", { start: 2, end: 5 });
  expect(ids(first.certain)).toEqual([]);
  expect(ids(first.possible)).toEqual(["A1"]);

  const [, uncited] = sentences(passage);
  expect(uncited).toEqual({ start: 15, end: 34 });
  expect(quoting(items, "p.txt", uncited!)).toEqual({ certain: [], possible: [] });
  expect(unquoted([...passage], items, "p.txt", uncited!)).toEqual(["Nobody quotes this."]);
});

test("keeps the quotations of several editions apart", () => {
  save("one.txt", "All is one.");
  save("two.txt", "Yes. All is one.");
  save(
    "T.hn",
    `typed module T
hermeneutic classical
type Thing
edition One
  work "W"
edition Two
  translator "Somebody"
edition Three
  work "Unread"
primitive One_thing(x: Thing)
premise both: every x: Thing, One_thing(x)
  source "All is one" at 0..10 in One "1"
  source "All is one" at 5..15 in Two "2"
premise unread: every x: Thing, One_thing(x)
  source "All" at 0..3 in Three "3"
`,
  );
  const editions = ["--edition", "One=one.txt", "--edition", "Two=two.txt"];
  const review = buildReview(report("resolve", "T.hn"), report("check-sources", "T.hn", ...editions));
  expect(review.editions.map(({ name, file }) => [name, file])).toEqual([
    ["T.One", "one.txt"],
    ["T.Two", "two.txt"],
    ["T.Three", undefined],
  ]);
  const start = { start: 0, end: 3 };
  expect(ids(quoting(review.items, "T.One", start).certain)).toEqual(["T.both"]);
  expect(ids(quoting(review.items, "T.Two", start).certain)).toEqual([]);
  const find = (id: string) => review.items.find((item) => item.id === id)!;
  expect(find("T.unread").quotes[0]!.state).toBe("not checked");
  expect(find("T.both").uses).toEqual(["T.Thing", "T.One_thing"]);
});
