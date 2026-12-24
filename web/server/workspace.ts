import { isUtf8 } from "node:buffer";
import { createHash, randomBytes } from "node:crypto";
import {
  type Stats,
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, posix } from "node:path";
import { applicable, commands, isMetadata, isOriginal } from "../src/api.ts";
import type {
  Command,
  Example,
  Lookup,
  LookupAnswer,
  Run,
  RunDetail,
  RunSummary,
  Settings,
} from "../src/api.ts";
import { run, type RunOptions } from "./run.ts";

/** A request that the server will not carry out. */
export class Refusal extends Error {
  status: number;
  constructor(message: string, status = 400) {
    super(message);
    this.status = status;
  }
}

const stat = (path: string): Stats | undefined => lstatSync(path, { throwIfNoEntry: false });

/** The place of a relative path under `base`. Refuses to leave it, by name or through a link. */
function locate(base: string, path: unknown): string {
  if (typeof path !== "string" || path === "") throw new Refusal("a file must be named");
  const parts = path.split("/");
  if (
    path.startsWith("-") ||
    /[\\\p{Cc}]/u.test(path) ||
    parts.some((part) => part === "" || part === "." || part === "..")
  ) {
    throw new Refusal(`not a path in the workspace: ${path}`);
  }
  let place = base;
  for (const part of parts) {
    place = join(place, part);
    if (stat(place)?.isSymbolicLink()) throw new Refusal(`${path} goes through a link`);
  }
  return place;
}

function read(base: string, path: unknown): Buffer {
  const place = locate(base, path);
  if (!stat(place)?.isFile()) throw new Refusal(`no such file: ${path}`, 404);
  return readFileSync(place);
}

function write(base: string, path: string, body: Buffer, create: boolean) {
  const place = locate(base, path);
  const found = stat(place);
  if (found && !found.isFile()) throw new Refusal(`${path} is not a file`);
  if (found && create) throw new Refusal(`${path} already exists`, 409);
  try {
    mkdirSync(dirname(place), { recursive: true });
  } catch {
    throw new Refusal(`cannot make the folder of ${path}`);
  }
  writeFileSync(place, body);
}

/** The files under `base`, leaving out links, which Node's own recursive listing follows. */
function list(base: string): string[] {
  if (!existsSync(base)) return [];
  return readdirSync(base, { withFileTypes: true })
    .flatMap((entry) => {
      if (isMetadata(entry.name)) return [];
      if (entry.isFile()) return [entry.name];
      if (!entry.isDirectory()) return [];
      return list(join(base, entry.name)).map((path) => `${entry.name}/${path}`);
    })
    .sort();
}

function parse(body: Buffer): Record<string, unknown> {
  try {
    return Object(JSON.parse(body.toString()));
  } catch {
    throw new Refusal("the settings are not JSON");
  }
}

function checkName(value: unknown, what: string): string {
  if (typeof value !== "string" || !/^[\p{L}\p{N}_][\p{L}\p{N}_.' -]*$/u.test(value)) {
    throw new Refusal(`not the name of ${what}: ${value}`);
  }
  return value;
}

const lookups: Lookup["command"][] = [
  "hermeneutics list",
  "hermeneutics show",
  "vocabulary",
  "packet",
  "--help",
  "--version",
];

function readLookup(body: Buffer): Required<Lookup> {
  const given = parse(body);
  const command = given.command as Lookup["command"];
  if (!lookups.includes(command)) throw new Refusal("unknown command");
  const texts = (key: keyof Lookup): string[] => {
    const value = given[key] ?? [];
    if (!Array.isArray(value) || value.some((item) => typeof item !== "string")) {
      throw new Refusal(`${key} must be a list of text`);
    }
    return value;
  };
  const words = texts("words");
  if (words.some((word) => word.startsWith("-"))) throw new Refusal("a word starts with a dash");
  const hermeneutic = given.hermeneutic ?? "";
  if (typeof hermeneutic !== "string") throw new Refusal("hermeneutic must be text");
  const selects = command === "hermeneutics show" || command === "packet";
  if (selects && !hermeneutic.endsWith(".hn")) checkName(hermeneutic, "a reading");
  return {
    command,
    folders: texts("folders"),
    hermeneutic: selects ? hermeneutic : "",
    disabledRules: selects ? texts("disabledRules").map((rule) => checkName(rule, "a rule")) : [],
    words: command === "vocabulary" ? words : [],
    json: given.json === true && (command === "hermeneutics show" || command === "vocabulary"),
    typed: given.typed === true && command === "packet",
  };
}

/** Checks the settings, and keeps only those that the command has. */
function readSettings(body: Buffer): Settings {
  const given = parse(body);
  const command = given.command as Command;
  if (!commands.includes(command)) throw new Refusal("unknown command");
  const has = (key: keyof Settings) => applicable[command].includes(key);
  const text = (key: keyof Settings) => {
    const value = (has(key) || key === "entry" ? given[key] : "") ?? "";
    if (typeof value !== "string") throw new Refusal(`${key} must be text`);
    return value;
  };
  const items = (key: keyof Settings): unknown[] => {
    const value = (has(key) ? given[key] : []) ?? [];
    if (!Array.isArray(value)) throw new Refusal(`${key} must be a list`);
    return value;
  };

  const settings: Settings = {
    command,
    entry: text("entry"),
    others: items("others").map((path) => {
      if (typeof path !== "string") throw new Refusal("others must be a list of text");
      return path;
    }),
    hermeneutic: text("hermeneutic"),
    disabledRules: items("disabledRules").map((rule) => checkName(rule, "a rule")),
    library: text("library"),
    passage: text("passage"),
    editions: items("editions").map((item) => {
      const edition = Object(item);
      return { name: checkName(edition.name, "an edition"), path: edition.path };
    }),
  };
  if (has("hermeneutic") && !settings.hermeneutic.endsWith(".hn")) {
    checkName(settings.hermeneutic, "a reading");
  }
  return settings;
}

/** The files that the settings name. */
function chosen({ command, entry, others, hermeneutic, passage, editions }: Settings): string[] {
  return [
    entry,
    ...others,
    ...(hermeneutic.endsWith(".hn") ? [hermeneutic] : []),
    ...(command === "check-translation" ? [passage] : []),
    ...editions.map(({ path }) => path),
  ];
}

function buildArgs(settings: Settings): string[] {
  const { command, entry, others, hermeneutic, disabledRules, library, passage, editions } =
    settings;
  return [
    command,
    entry,
    ...others,
    ...(hermeneutic ? ["--hermeneutic", hermeneutic] : []),
    ...disabledRules.flatMap((rule) => ["--disable-rule", rule]),
    ...(library ? ["-I", library] : []),
    ...(passage ? ["--passage", passage] : []),
    ...editions.flatMap(({ name, path }) => ["--edition", `${name}=${path}`]),
    ...(command === "verify"
      ? [
          ...["--text", "../outputs/report.txt"],
          ...["--html", "../outputs/report.html"],
          ...["--obligations", "../outputs/lean"],
        ]
      : []),
    // The folder of a new run is empty, as `replay` requires.
    ...(command === "replay" ? ["-o", "../outputs"] : []),
    ...(command === "view" ? ["-o", "../outputs/page.html"] : []),
  ];
}

const checksum = (body: Buffer) => createHash("sha256").update(body).digest("hex");

/** Editable files in `files/`, and one folder in `runs/` for each run. */
export class Workspace {
  private files: string;
  private runs: string;
  private cachedRuns = new Map<string, string>();
  private going = new Set<string>();

  constructor(folder: string) {
    this.files = join(folder, "files");
    this.runs = join(folder, "runs");
    mkdirSync(this.files, { recursive: true });
    mkdirSync(this.runs, { recursive: true });
  }

  list = () => list(this.files);
  read = (path: unknown) => read(this.files, path);

  write(path: string, body: Buffer, create: boolean) {
    if (!isUtf8(body)) throw new Refusal(`${path} is not UTF-8 text`);
    if (!create && isOriginal(path)) {
      throw new Refusal(`${path} is part of an original. Edit a copy of it.`, 403);
    }
    write(this.files, path, body, create);
  }

  /** Copies the folders of an example. A file that is already there stays as it is. */
  copy(example: Example, root: string) {
    for (const folder of example.folders) {
      for (const file of list(join(root, folder))) {
        const path = posix.join(folder, file);
        if (!stat(locate(this.files, path))) this.write(path, read(root, path), true);
      }
    }
  }

  /** A browser sends only the selected file. Find its siblings among the bundled examples.
   * The two Ethics readings use the same filenames but different module declarations. */
  importModule(name: string, body: Buffer, root: string, examples: Example[]): string | null {
    if (posix.basename(name) !== name || !name.endsWith(".hn")) return null;
    const declaration = (text: Buffer) => text.toString().match(/^(?:typed\s+)?module\s+\S+/m)?.[0];
    const header = declaration(body);
    if (!header) {
      // A narration does not name itself, so only an exact copy of an example is recognised.
      const example = examples.find(({ settings }) => {
        const { command, entry } = settings;
        if (command !== "compile" || posix.basename(entry) !== name) return false;
        const copy = locate(this.files, entry);
        return read(root, entry).equals(body) && (!stat(copy) || readFileSync(copy).equals(body));
      });
      if (example) this.copy(example, root);
      return example?.settings.entry ?? null;
    }
    for (const example of examples) {
      const folder = posix.dirname(example.settings.entry);
      // Only read names from the example, never a client-supplied path outside it.
      if (!list(join(root, folder)).includes(name)) continue;
      const path = posix.join(folder, name);
      if (declaration(read(root, path)) !== header) continue;

      // Keep the basename so another module can import it. Never replace a previous edit.
      let target = path;
      for (let n = 2; stat(locate(this.files, target)); n++) {
        if (this.read(target).equals(body)) break;
        target = `imports/${n}/${path}`;
      }
      if (!stat(locate(this.files, target))) this.write(target, body, true);
      this.copy(example, root);
      if (target !== path) {
        for (const sibling of list(join(root, folder)).filter((file) => file.endsWith(".hn"))) {
          const copy = posix.join(posix.dirname(target), sibling);
          if (!stat(locate(this.files, copy))) this.write(copy, read(root, posix.join(folder, sibling)), true);
        }
      }
      return target;
    }
    return null;
  }

  /** Adds the editions that nobody chose a file for, if the modules name one that is here. */
  private withEditions(settings: Settings): Settings {
    if (settings.command !== "check-sources") return settings;
    const editions = [...settings.editions];
    for (const [path, body] of this.inputs(settings)) {
      if (!path.endsWith(".hn")) continue;
      const declared = /^edition\s+(\S+)[^\n]*\n(?:[ \t]+[^\n]*\n)*?[ \t]+passage\s+"([^"\n]+)"/gm;
      for (const [, name, passage] of body.toString().matchAll(declared)) {
        const known = editions.some((edition) => edition.name.split(".").at(-1) === name);
        if (known || !/^[\p{L}\p{N}_]+$/u.test(name!)) continue;
        // A file picked in the browser arrives without the folders around it.
        const place = [passage!, posix.basename(passage!)]
          .map((file) => posix.join(posix.dirname(path), file))
          .find((file) => !file.startsWith("..") && this.list().includes(file));
        if (place) editions.push({ name: name!, path: place });
      }
    }
    return { ...settings, editions };
  }

  /** The files named by the settings and, for modules, everything that they import. */
  private inputs(settings: Settings): Map<string, Buffer> {
    if (settings.command === "replay") {
      // Each entry has its own folder to import from.
      const { entry, others } = settings;
      const alone = { ...settings, command: "verify" as const, others: [] };
      return new Map([entry, ...others].flatMap((path) => [...this.inputs({ ...alone, entry: path })]));
    }
    const found = new Map<string, Buffer>();
    const { command, entry, hermeneutic, library } = settings;
    // Like Hermeneia, look beside the module that starts the imports, then in the library.
    const beside = posix.dirname(command === "compile" ? hermeneutic : entry);
    const folders = library ? [beside, library] : [beside];
    const waiting = chosen(settings);
    for (let path = waiting.pop(); path !== undefined; path = waiting.pop()) {
      if (found.has(path)) continue;
      let body;
      try {
        body = this.read(path);
      } catch (error) {
        // Hermeneia itself reports a missing import.
        if (error instanceof Refusal) continue;
        throw error;
      }
      found.set(path, body);
      if (!path.endsWith(".hn")) continue;
      for (const [, name] of body.toString().matchAll(/^\s*import\s+(\S+)/gm)) {
        const places = folders.map((folder) => posix.join(folder, `${name}.hn`));
        const place = places.find((candidate) => stat(join(this.files, candidate)));
        if (place) waiting.push(place);
      }
    }
    return found;
  }

  /** Answers from a copy of the modules in the chosen folders, which leaves out links. */
  async lookup(body: Buffer, options: RunOptions): Promise<LookupAnswer> {
    const { command, folders, hermeneutic, disabledRules, words, json, typed } = readLookup(body);
    const cwd = mkdtempSync(join(tmpdir(), "hermeneia-lookup-"));
    try {
      if (hermeneutic.endsWith(".hn")) this.read(hermeneutic);
      const beside = hermeneutic.endsWith(".hn") ? [posix.dirname(hermeneutic)] : [];
      const all = this.list();
      for (const folder of new Set([...beside, ...folders])) {
        const place = folder === "." ? this.files : locate(this.files, folder);
        if (!stat(place)?.isDirectory()) throw new Refusal(`no such folder: ${folder}`, 404);
        mkdirSync(join(cwd, folder), { recursive: true });
        for (const path of all) {
          if (posix.dirname(path) !== folder || !path.endsWith(".hn")) continue;
          write(cwd, path, this.read(path), false);
        }
      }
      const args = [
        ...command.split(" "),
        ...(command === "hermeneutics show" ? [hermeneutic] : []),
        ...words,
        ...(typed ? ["--typed"] : []),
        ...(command === "packet" ? ["--hermeneutic", hermeneutic] : []),
        ...folders.flatMap((folder) => ["-I", folder]),
        ...disabledRules.flatMap((rule) => ["--disable-rule", rule]),
        ...(json ? ["--json"] : []),
      ];
      return { args, result: await run(args, cwd, options) };
    } finally {
      rmSync(cwd, { recursive: true, force: true });
    }
  }

  /** Runs on a copy of the inputs, so that later edits cannot reach the run. */
  async start(body: Buffer, options: RunOptions): Promise<RunDetail> {
    const settings = this.withEditions(readSettings(body));
    for (const path of chosen(settings)) this.read(path);
    const { command, library } = settings;
    if (library && library !== "." && !stat(locate(this.files, library))?.isDirectory()) {
      throw new Refusal(`no such folder: ${library}`, 404);
    }

    // Reuse the immutable snapshot, including its downloads, for this server session.
    const inputs = this.inputs(settings);
    const hashes = Object.fromEntries([...inputs].map(([path, copy]) => [path, checksum(copy)]));
    const binary = stat(options.binary);
    const key = binary && options.env.HERMENEIA_NO_CACHE === undefined
      ? JSON.stringify([options.binary, binary.mtimeMs, settings, hashes])
      : undefined;
    const hit = key && this.cachedRuns.get(key);
    if (hit && existsSync(join(this.runs, hit, "run.json"))) {
      return { ...this.detail(hit), cached: true };
    }

    const id = `${new Date().toISOString().replace(/\D/g, "-")}${randomBytes(3).toString("hex")}`;
    const folder = join(this.runs, id);
    const cwd = join(folder, "inputs");
    mkdirSync(join(cwd, library), { recursive: true });
    mkdirSync(join(folder, "outputs"));
    for (const [path, copy] of inputs) write(cwd, path, copy, true);

    const record: Run = {
      id,
      settings,
      args: buildArgs(settings),
      inputs: hashes,
    };
    const save = () => writeFileSync(join(folder, "run.json"), JSON.stringify(record, null, 2));
    save();
    this.going.add(id);
    try {
      const timeoutMs = options.timeoutMs * (command === "replay" ? 1 + settings.others.length : 1);
      record.result = await run(record.args, cwd, { ...options, timeoutMs });
      // The others write their own files.
      if (command !== "replay" && record.result.kind === "finished" && record.result.stdout) {
        const name = command === "compare" ? "comparison.json" : "report.json";
        writeFileSync(join(folder, "outputs", name), record.result.stdout);
      }
      save();
      if (key && record.result.kind === "finished" && record.result.exitCode === 0) {
        this.cachedRuns.set(key, id);
      }
    } finally {
      this.going.delete(id);
    }
    return this.detail(id);
  }

  private changed({ settings, inputs }: Run): string[] {
    const now = this.inputs(settings);
    return [...new Set([...Object.keys(inputs), ...now.keys()])].filter((path) => {
      const body = now.get(path);
      return !body || checksum(body) !== inputs[path];
    });
  }

  private record(id: string): Run {
    const record: Run = JSON.parse(read(this.runs, `${id}/run.json`).toString());
    // Runs from before `replay` could be started here have no such list.
    record.settings.others ??= [];
    if (!record.result && !this.going.has(id)) {
      const message = "the server stopped during the run";
      record.result = { kind: "not_finished", message, stdout: "", stderr: "" };
    }
    return record;
  }

  detail(id: string): RunDetail {
    const record = this.record(id);
    const outputs = list(join(this.runs, id, "outputs"));
    return { ...record, changed: this.changed(record), outputs };
  }

  /** Every run, the latest first. */
  history(): RunSummary[] {
    return readdirSync(this.runs)
      .filter((id) => existsSync(join(this.runs, id, "run.json")))
      .sort()
      .reverse()
      .map((id) => {
        const record = this.record(id);
        const { result, args } = record;
        const state = !result
          ? "running"
          : result.kind === "finished"
            ? `exit ${result.exitCode}`
            : result.kind.replace("_", " ");
        return { id, args, state, changed: this.changed(record) };
      });
  }

  /** A file that a run read or wrote, as `inputs/…` or `outputs/…`. */
  runFile(id: string, path: string | null): Buffer {
    if (!path?.startsWith("inputs/") && !path?.startsWith("outputs/")) {
      throw new Refusal("not a file of a run");
    }
    return read(this.runs, `${id}/${path}`);
  }
}
