import type { Settings } from "./api.ts";

export type Module = { name: string; text: string };

/** The modules in a reply to a packet: a heading that names a file, then its fenced text. */
export function extractModules(reply: string): Module[] {
  const block = /^#{2,6} +`?([^\s`/]+\.hn)`?[ \t]*\n\s*^```\w*[ \t]*\n(.*?)^```[ \t]*$/gmsu;
  const modules = [...reply.replaceAll("\r\n", "\n").matchAll(block)].map(([, name, text]) => ({
    name: name!,
    text: text!,
  }));
  const names = modules.map(({ name }) => name);
  const twice = names.find((name, index) => names.indexOf(name) !== index);
  if (twice) throw new Error(`the reply has ${twice} twice`);
  return modules;
}

export type Check = { label: string; settings: Settings };

/** The checks for each version of the returned modules, with the rest of `current` kept. */
export function planChecks(folder: string, modules: Module[], current: Settings): Check[] {
  const typed = modules.some(({ text }) => /^typed module\s/m.test(text));
  // In both languages, the file that is checked is the one that selects a hermeneutic.
  const entries = modules.filter(({ text }) => /^hermeneutic\s/m.test(text));
  const editions = modules
    .flatMap(({ text }) => [...text.matchAll(/^edition\s+(\S+)/gm)])
    .map(([, name]) => ({ name: name!, path: current.passage }));
  const library = typed || current.hermeneutic.endsWith(".hn") ? current.library : "";
  const commands = typed
    ? (["check-sources", "verify"] as const)
    : (["check-translation", "compile"] as const);
  return ["original", "reviewed"].flatMap((version) =>
    entries.flatMap(({ name }) =>
      commands.map((command) => ({
        label: `${command} ${version}/${name}`,
        settings: {
          ...current,
          command,
          entry: `${folder}/${version}/${name}`,
          library,
          editions: typed ? editions : [],
        },
      })),
    ),
  );
}
