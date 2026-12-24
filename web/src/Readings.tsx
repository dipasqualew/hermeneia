import {
  Button,
  Checkbox,
  FormControlLabel,
  List,
  ListItemButton,
  ListItemText,
  MenuItem,
  Stack,
  TextField,
  Typography,
} from "@mui/material";
import { useState } from "react";
import type { Settings } from "./api.ts";
import { lookup, type Found } from "./client.ts";
import { Faults } from "./Faults.tsx";
import { Output } from "./Output.tsx";
import { moduleFolders } from "./SettingsForm.tsx";

type Entry = { title: string; description: string; hermeneutic: string };

/** Reads the text of `hermeneutics list`, which has no JSON form. */
export function parseReadings(text: string): Entry[] {
  return text.split(/\n(?=\S)/).flatMap((block) => {
    const [title, ...rest] = block.trimEnd().split("\n");
    const selects = rest.at(-1)?.match(/^ +--hermeneutic (.+)$/);
    if (!title || !selects) return [];
    const description = rest.slice(0, -1).map((line) => line.trim()).join(" ");
    return [{ title, description, hermeneutic: selects[1]! }];
  });
}

type Rule = { name: string; active: boolean; kind: string; gloss: string | null };
type Props = {
  files: string[];
  settings: Settings;
  onChange: (settings: Settings) => void;
  step: (work: () => Promise<void>) => Promise<void>;
  onOpen: (path: string, line?: number) => void;
};

export function Readings({ files, settings, onChange, step, onOpen }: Props) {
  const [folder, setFolder] = useState("");
  const [listed, setListed] = useState<Found>();
  const [shown, setShown] = useState<{ settings: Settings; text: Found; json: Found }>();
  const [asJson, setAsJson] = useState(false);
  const [busy, setBusy] = useState(false);

  const find = () =>
    step(async () => {
      setListed(undefined);
      const folders = folder ? [folder] : [];
      setListed(await lookup({ command: "hermeneutics list", folders }));
    });

  /** Shows a reading, and takes it over for packets and compilation. */
  const choose = (next: Settings) =>
    step(async () => {
      setBusy(true);
      try {
        const { hermeneutic, disabledRules, library } = next;
        const folders = library ? [library] : [];
        const question = { command: "hermeneutics show", hermeneutic, disabledRules, folders } as const;
        const [text, json] = await Promise.all([
          lookup(question),
          lookup({ ...question, json: true }),
        ]);
        setShown({ settings: next, text, json });
        onChange(next);
      } finally {
        setBusy(false);
      }
    });

  const rules: Rule[] = shown ? JSON.parse(shown.json.stdout).rules : [];
  const output = shown && (asJson ? shown.json : shown.text);
  const toggle = (name: string, active: boolean) => {
    const others = shown!.settings.disabledRules.filter((rule) => rule !== name);
    const { hermeneutic, library } = shown!.settings;
    const disabledRules = active ? others : [...others, name];
    void choose({ ...settings, command: "compile", hermeneutic, library, disabledRules });
  };

  return (
    <Stack spacing={2}>
      <Stack direction="row" spacing={2}>
        <TextField
          select
          fullWidth
          label="Folder to search"
          value={folder}
          onChange={(event) => setFolder(event.target.value)}
        >
          <MenuItem value="">(built-in only)</MenuItem>
          {moduleFolders(files).map((path) => (
            <MenuItem key={path} value={path}>
              {path}
            </MenuItem>
          ))}
        </TextField>
        <Button variant="outlined" onClick={find}>
          List
        </Button>
      </Stack>
      {listed && (
        <>
          <Faults found={listed} onOpen={onOpen} />
          <List dense disablePadding aria-label="Readings found">
            {parseReadings(listed.stdout).map(({ title, description, hermeneutic }) => (
              <ListItemButton
                key={hermeneutic}
                disabled={busy}
                selected={hermeneutic === settings.hermeneutic}
                onClick={() =>
                  choose({
                    ...settings,
                    command: "compile",
                    hermeneutic,
                    disabledRules: [],
                    library: "",
                  })
                }
              >
                <ListItemText primary={title} secondary={`${description} · ${hermeneutic}`} />
              </ListItemButton>
            ))}
          </List>
        </>
      )}
      {shown && output && (
        <section aria-label="Chosen reading">
          <Typography variant="body2">
            Packets and <code>compile</code> now use {shown.settings.hermeneutic}. Clear a rule to
            disable it.
          </Typography>
          {rules.map(({ name, active, kind, gloss }) => (
            <div key={name}>
              <FormControlLabel
                control={
                  <Checkbox
                    checked={active}
                    disabled={busy}
                    onChange={(_, checked) => toggle(name, checked)}
                  />
                }
                label={name}
              />
              <Typography variant="body2" component="span">
                {[kind, gloss].filter(Boolean).join(" · ")}
              </Typography>
            </div>
          ))}
          <Output label={`hermeneia ${output.args.join(" ")}`} text={output.stdout} />
          <Button onClick={() => setAsJson(!asJson)}>{asJson ? "Show text" : "Show JSON"}</Button>
        </section>
      )}
    </Stack>
  );
}
