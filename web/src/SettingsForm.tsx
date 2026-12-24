import { Autocomplete, Button, MenuItem, Stack, TextField } from "@mui/material";
import { applicable, commands, readsReports, type Command, type Settings } from "./api.ts";

type Props = { settings: Settings; files: string[]; onChange: (settings: Settings) => void };

/** The folders that hold modules, as choices for `-I`. */
export function moduleFolders(files: string[]): string[] {
  const modules = files.filter((path) => path.endsWith(".hn"));
  return [...new Set(modules.map((path) => path.split("/").slice(0, -1).join("/") || "."))];
}

export function SettingsForm({ settings, files, onChange }: Props) {
  const set = (change: Partial<Settings>) => onChange({ ...settings, ...change });
  const has = (key: keyof Settings) => applicable[settings.command].includes(key);
  const modules = files.filter((path) => path.endsWith(".hn"));
  const reports = files.filter((path) => path.endsWith(".json"));
  const saved = readsReports(settings.command);
  const texts = files.filter((path) => !path.endsWith(".hn"));
  const { editions } = settings;
  const setEdition = (index: number, change: Partial<Settings["editions"][number]>) =>
    set({ editions: editions.map((old, at) => (at === index ? { ...old, ...change } : old)) });

  const choice = (
    label: string,
    value: string,
    options: string[],
    pick: (value: string) => void,
    optional = false,
  ) => (
    <TextField
      select
      fullWidth
      label={label}
      value={value}
      onChange={(event) => pick(event.target.value)}
    >
      {optional && <MenuItem value="">(none)</MenuItem>}
      {/* A file that is gone stays visible, and the server says that it is missing. */}
      {[...new Set([...(value ? [value] : []), ...options])].map((option) => (
        <MenuItem key={option} value={option}>
          {option}
        </MenuItem>
      ))}
    </TextField>
  );

  return (
    <Stack spacing={2}>
      {choice("Checker", settings.command, [...commands], (value) => {
        const command = value as Command;
        const same = readsReports(command) === saved;
        set(same ? { command } : { command, entry: "", others: [] });
      })}
      {choice(
        saved ? "Report" : "Program or entry",
        settings.entry,
        saved ? reports : modules,
        (entry) => set({ entry }),
      )}
      {saved &&
        choice(
          "Compare with",
          settings.others[0] ?? "",
          reports,
          (path) => set({ others: path ? [path] : [] }),
          true,
        )}
      {settings.command === "replay" && (
        <Autocomplete
          multiple
          options={modules}
          value={settings.others}
          onChange={(_, others) => set({ others })}
          renderInput={(props) => <TextField {...props} label="More entries" />}
        />
      )}
      {has("hermeneutic") && (
        <Autocomplete
          freeSolo
          options={["orpheus", ...modules]}
          inputValue={settings.hermeneutic}
          onInputChange={(_, hermeneutic) => set({ hermeneutic })}
          renderInput={(props) => <TextField {...props} label="Reading" />}
        />
      )}
      {has("disabledRules") && (
        <TextField
          label="Disabled rules"
          helperText="Separate the names with spaces"
          value={settings.disabledRules.join(" ")}
          onChange={(event) =>
            set({ disabledRules: event.target.value ? event.target.value.split(" ") : [] })
          }
        />
      )}
      {has("library") &&
        choice(
          "Import folder (-I)",
          settings.library,
          moduleFolders(files),
          (library) => set({ library }),
          true,
        )}
      {has("passage") &&
        choice("Passage", settings.passage, texts, (passage) => set({ passage }))}
      {has("editions") && (
        <>
          {editions.map(({ name, path }, index) => (
            <Stack direction="row" spacing={2} key={index}>
              <TextField
                label="Edition"
                value={name}
                onChange={(event) => setEdition(index, { name: event.target.value })}
              />
              {choice("Edition text", path, texts, (path) => setEdition(index, { path }))}
              <Button onClick={() => set({ editions: editions.filter((_, at) => at !== index) })}>
                Remove
              </Button>
            </Stack>
          ))}
          <Button onClick={() => set({ editions: [...editions, { name: "", path: "" }] })}>
            Add an edition
          </Button>
        </>
      )}
    </Stack>
  );
}
