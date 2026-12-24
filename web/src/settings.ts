/** Works out how to read a file, so that nobody has to configure a first reading. */

import type { Example, Settings } from "./api.ts";

export const blank: Settings = {
  command: "compile",
  entry: "",
  others: [],
  hermeneutic: "orpheus",
  disabledRules: [],
  library: "",
  passage: "",
  editions: [],
};

const firstLine = (text: string) =>
  text
    .split("\n")
    .find((line) => !/^\s*(#|$)/.test(line))
    ?.trim() ?? "";

const folderOf = (path: string) => path.slice(0, path.lastIndexOf("/") + 1);

/** The text that a narration retells: `passage.txt`, or else the only text in its folder. */
function passageFor(entry: string, files: string[]): string {
  if (!entry.endsWith(".hn")) return files.includes(entry) ? entry : "";
  const texts = files.filter((path) => folderOf(path) === folderOf(entry) && path.endsWith(".txt"));
  return texts.find((path) => path.endsWith("/passage.txt") || path === "passage.txt") ??
    (texts.length === 1 ? texts[0]! : "");
}

export function defaults(
  entry: string,
  text: string,
  files: string[],
  examples: Example[],
): Settings {
  const first = firstLine(text);
  const command = entry.endsWith(".json")
    ? "view"
    : /^typed\s+module\b/.test(first)
      ? "verify"
      : /^module\b/.test(first)
        ? "check"
        : "compile";
  // A typed declaration file relies on its enclosing entry for rules and proofs.
  if (command === "verify" && !/^hermeneutic\s/m.test(text)) {
    const folder = folderOf(entry);
    const project = examples.find(
      ({ settings }) =>
        settings.command === "verify" && folder.endsWith(folderOf(settings.entry)),
    );
    if (project) {
      const main = folder + project.settings.entry.split("/").at(-1);
      if (files.includes(main)) return { ...project.settings, entry: main };
    }
  }
  const library =
    command !== "compile" && files.some((path) => path.startsWith("library/")) ? "library" : "";
  return { ...blank, entry, command, library, passage: passageFor(entry, files) };
}

/** Settings for the reader, which always wants the judgements and never a summary of several. */
export const toRead = (settings: Settings): Settings => ({
  ...settings,
  others: [],
  command: ["compile", "check-translation"].includes(settings.command)
    ? "compile"
    : settings.command === "check"
      ? "check"
      : "verify",
});

/** The file that starts the reading: one that no other imports, with a narration first. */
export function chooseEntry(texts: Record<string, string>): string | undefined {
  const imported = new Set(
    Object.values(texts).flatMap((text) =>
      [...text.matchAll(/^\s*import\s+(\S+)/gm)].map(([, name]) => `${name}.hn`),
    ),
  );
  const rank = (path: string) => {
    const text = texts[path]!;
    const first = firstLine(text);
    if (imported.has(path.split("/").at(-1)!)) return 4;
    if (!/^(typed\s+)?module\b/.test(first)) return 0;
    if (/^hermeneutic\s/m.test(text)) return 1;
    // A module of rules is chosen as a reading. It is not an argument.
    return /^reading\s/m.test(text) ? 3 : 2;
  };
  return Object.keys(texts).sort((a, b) => rank(a) - rank(b))[0];
}
